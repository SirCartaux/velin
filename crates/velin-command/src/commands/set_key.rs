//! Setzt eine Tonart für einen Taktbereich in allen Zeilen.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use velin_model::{Document, KeyChange, KeySignature, ObjectId, Score, TimeAnchor};
use velin_notation::key_at;
use velin_time::Rational64;

/// Tauscht die Tonartspuren der Zeilen aus. Die Noten bleiben unverändert.
pub struct SetKeyCommand {
    score_id: ObjectId,
    tracks: Vec<(ObjectId, Vec<KeyChange>)>,
    applied: bool,
}

fn index(score: &Score, change: &KeyChange) -> Result<usize, CommandError> {
    change
        .anchor
        .measure_id()
        .and_then(|id| score.measure_index(id))
        .ok_or(CommandError::InvalidTarget(change.id()))
}

fn plain(signature: Option<&KeySignature>) -> bool {
    matches!(
        signature,
        None | Some(KeySignature::Key {
            tonic: velin_model::PitchStep::C,
            tonic_alteration: Rational64::ZERO,
            mode: velin_model::KeyMode::Major,
        })
    )
}

impl SetKeyCommand {
    /// Plant eine Tonart ab dem Taktbeginn `first`.
    ///
    /// `signatures` ordnet jedem betroffenen Takt seine neue Tonart zu. Nach
    /// dem Bereich gilt wieder die bisherige. Wechsel ohne Wirkung entfallen.
    ///
    /// # Errors
    ///
    /// Liefert einen Fehler, wenn der Bereich außerhalb des Satzes liegt.
    pub fn plan(
        score: &Score,
        first: usize,
        signatures: &[KeySignature],
    ) -> Result<Self, CommandError> {
        let count = score.staves().count();
        Self::plan_lines(score, first, &vec![Some(signatures.to_vec()); count])
    }

    /// Plant je Zeile eine eigene Folge. `None` lässt eine Zeile unberührt.
    ///
    /// # Errors
    ///
    /// Liefert einen Fehler, wenn der Bereich außerhalb des Satzes liegt.
    pub fn plan_lines(
        score: &Score,
        first: usize,
        lines: &[Option<Vec<KeySignature>>],
    ) -> Result<Self, CommandError> {
        let mut tracks = Vec::new();
        for (line, staff) in score.staves().enumerate() {
            let Some(signatures) = lines.get(line).and_then(Option::as_ref) else {
                tracks.push((staff.id(), staff.key_track.clone()));
                continue;
            };
            let end = first + signatures.len();
            if signatures.is_empty() || end > score.measures.len() {
                return Err(CommandError::InvalidArgument(
                    "Ungültiger Taktbereich".into(),
                ));
            }
            let mut wanted: Vec<(TimeAnchor, KeySignature, Option<ObjectId>)> = Vec::new();
            for change in &staff.key_track {
                if index(score, change)? < first {
                    wanted.push((change.anchor, change.signature.clone(), Some(change.id())));
                }
            }
            let start = |bar: usize| TimeAnchor::measure_start(score.measures[bar].id());
            for (offset, signature) in signatures.iter().enumerate() {
                wanted.push((start(first + offset), signature.clone(), None));
            }
            if end < score.measures.len() {
                let after = key_at(score, staff, end, Rational64::ZERO);
                let major = KeySignature::Key {
                    tonic: velin_model::PitchStep::C,
                    tonic_alteration: Rational64::ZERO,
                    mode: velin_model::KeyMode::Major,
                };
                wanted.push((start(end), after.cloned().unwrap_or(major), None));
                for change in &staff.key_track {
                    let at_end = change.anchor == start(end);
                    if index(score, change)? >= end && !at_end {
                        wanted.push((change.anchor, change.signature.clone(), Some(change.id())));
                    }
                }
            }
            let mut track: Vec<KeyChange> = Vec::new();
            for (anchor, signature, known) in wanted {
                let previous = track.last().map(|change| &change.signature);
                if previous == Some(&signature) || (previous.is_none() && plain(Some(&signature))) {
                    continue;
                }
                let reused = staff
                    .key_track
                    .iter()
                    .find(|change| change.anchor == anchor)
                    .map(KeyChange::id);
                let id = match known.or(reused) {
                    Some(id) => id,
                    None => ObjectId::new_v4()
                        .map_err(|error| CommandError::internal(error.to_string()))?,
                };
                track.push(KeyChange::new(id, anchor, signature));
            }
            tracks.push((staff.id(), track));
        }
        Ok(Self {
            score_id: score.id(),
            tracks,
            applied: false,
        })
    }

    /// Tauscht fertige Spuren aller Zeilen in Partiturreihenfolge.
    #[must_use]
    pub const fn from_tracks(score_id: ObjectId, tracks: Vec<(ObjectId, Vec<KeyChange>)>) -> Self {
        Self {
            score_id,
            tracks,
            applied: false,
        }
    }

    /// Gibt zurück, ob die Übernahme etwas ändern würde.
    #[must_use]
    pub fn changes(&self, score: &Score) -> bool {
        let staves = score.instruments.iter().flat_map(|i| &i.staves);
        staves
            .zip(&self.tracks)
            .any(|(staff, (_, track))| staff.key_track != *track)
    }

    fn exchange(&mut self, document: &mut Document, apply: bool) -> Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal(
                "Ungültige Reihenfolge beim Tonartwechsel",
            ));
        }
        let score = document
            .scores
            .iter_mut()
            .find(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        let staves: Vec<_> = score
            .instruments
            .iter_mut()
            .flat_map(|i| &mut i.staves)
            .collect();
        if staves.len() != self.tracks.len()
            || staves.iter().zip(&self.tracks).any(|(s, t)| s.id() != t.0)
        {
            return Err(CommandError::InvalidTarget(self.score_id));
        }
        for (staff, (_, track)) in staves.into_iter().zip(&mut self.tracks) {
            std::mem::swap(&mut staff.key_track, track);
        }
        self.applied = apply;
        Ok(())
    }
}

impl EditCommand for SetKeyCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "score.key",
            name_german: "Tonart ändern",
            name_english: "Change key",
            aliases_german: &["Vorzeichnung", "Vorzeichen"],
            aliases_english: &["key signature"],
            category: CommandCategory::Structure,
            keywords: &["Tonart", "Vorzeichnung", "key"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }
    fn execute(&mut self, doc: &mut Document, _: &mut CommandContext) -> Result<(), CommandError> {
        self.exchange(doc, true)
    }
    fn undo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.exchange(doc, false)
    }
    fn redo(&mut self, doc: &mut Document) -> Result<(), CommandError> {
        self.exchange(doc, true)
    }
}
