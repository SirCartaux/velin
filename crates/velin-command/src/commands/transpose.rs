//! Transponiert alle Köpfe ausgewählter Ereignisse in einem Schritt.
//!
//! Der Plan entsteht einmal und dient als Vorschau und als Änderung. Er hält
//! je Kopf den Ausgangs- und Zielzustand. Die Anwendung prüft zuerst alle
//! Ziele und schreibt erst danach, Teiländerungen sind ausgeschlossen.

use std::collections::{HashMap, HashSet};

use velin_model::{
    Accidental, Document, Event, EventKind, MarkAnchor, MarkKind, NoteHead, ObjectId, Score,
    SoundingPitch, Transposition, WrittenPitch,
};
use velin_notation::{
    Concert, EnharmonicPreference, KeyAlterations, german_name, key_alterations, key_at, respell,
    transpose_by_interval, transpose_diatonic,
};

use crate::command::{CommandPreview, EditCommand};
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;

/// Art der Transposition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransposeOperation {
    /// Festes Intervall. Ohne `respell` folgt die Schreibweise dem Intervall.
    Interval {
        /// Gerichtete Stufen und Halbtöne.
        interval: Transposition,
        /// Ausdrücklich gewählte freie Schreibweise, auch für Handgewähltes.
        respell: Option<EnharmonicPreference>,
    },
    /// Schritte innerhalb der Tonart.
    Diatonic {
        /// Gerichtete Anzahl der Stufen.
        steps: i16,
    },
}

/// Ein Hindernis mit Ort, Ursache und Ausweg.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransposeIssue {
    /// Nullbasierter Takt, sofern zuordenbar.
    pub measure: Option<usize>,
    /// Verständliche Ursache.
    pub cause: String,
    /// Konkrete Korrekturmöglichkeit.
    pub remedy: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct HeadState {
    written: WrittenPitch,
    sounding: SoundingPitch,
    accidental: Option<Accidental>,
}

impl HeadState {
    fn of(head: &NoteHead) -> Self {
        Self {
            written: head.written,
            sounding: head.sounding,
            accidental: head.accidental,
        }
    }
}

/// Geplante Änderung eines Kopfes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PitchChange {
    /// Ereignis, zu dem der Kopf gehört.
    pub event_id: ObjectId,
    /// Betroffener Kopf.
    pub head_id: ObjectId,
    /// Nullbasierter Takt.
    pub measure: usize,
    before: HeadState,
    after: HeadState,
    shown: (WrittenPitch, WrittenPitch),
}

impl PitchChange {
    /// Tonhöhe vor und nach der Änderung, wie die klingende Partitur sie zeigt.
    #[must_use]
    pub const fn shown(&self) -> (WrittenPitch, WrittenPitch) {
        self.shown
    }
    /// Geschriebene Tonhöhe vor der Änderung.
    #[must_use]
    pub const fn before(&self) -> WrittenPitch {
        self.before.written
    }

    /// Geschriebene Tonhöhe nach der Änderung.
    #[must_use]
    pub const fn after(&self) -> WrittenPitch {
        self.after.written
    }
}

/// Transponiert eine geprüfte Auswahl als einen Verlaufsschritt.
#[derive(Debug)]
pub struct TransposeCommand {
    score_id: ObjectId,
    changes: Vec<PitchChange>,
}

fn heads(event: &Event) -> impl Iterator<Item = &NoteHead> {
    let chord = match &event.kind {
        EventKind::Chord { heads } => heads.as_slice(),
        EventKind::Rest(_) => &[],
    };
    let grace = event.grace.iter().flat_map(|group| &group.notes);
    chord.iter().chain(grace.flat_map(|note| &note.heads))
}

fn heads_mut(event: &mut Event) -> impl Iterator<Item = &mut NoteHead> {
    let chord = match &mut event.kind {
        EventKind::Chord { heads } => heads.as_mut_slice(),
        EventKind::Rest(_) => &mut [],
    };
    let grace = event.grace.iter_mut().flat_map(|group| &mut group.notes);
    chord
        .iter_mut()
        .chain(grace.flat_map(|note| &mut note.heads))
}

fn standard_accidental(pitch: WrittenPitch) -> Option<Accidental> {
    let alteration = pitch.alteration();
    Some(match (alteration.numerator(), alteration.denominator()) {
        (0, _) => Accidental::Natural,
        (1, 1) => Accidental::Sharp,
        (2, 1) => Accidental::DoubleSharp,
        (3, 1) => Accidental::TripleSharp,
        (-1, 1) => Accidental::Flat,
        (-2, 1) => Accidental::DoubleFlat,
        (-3, 1) => Accidental::TripleFlat,
        (1, 2) => Accidental::QuarterToneSharp,
        (3, 2) => Accidental::ThreeQuarterToneSharp,
        (-1, 2) => Accidental::QuarterToneFlat,
        (-3, 2) => Accidental::ThreeQuarterToneFlat,
        _ => return None,
    })
}

impl TransposeCommand {
    /// Plant die Änderung, ohne das Dokument zu verändern.
    ///
    /// Pausen und Schlagwerkköpfe bleiben unberührt.
    ///
    /// # Errors
    ///
    /// Liefert das erste [`TransposeIssue`] in Partiturreihenfolge.
    pub fn plan(
        score: &Score,
        events: &[ObjectId],
        operation: TransposeOperation,
    ) -> Result<Self, TransposeIssue> {
        let mut missing: HashSet<_> = events.iter().copied().collect();
        let mut changes = Vec::new();
        let lines = score.instruments.iter();
        let lines = lines.flat_map(|i| i.staves.iter().map(move |s| (s, i.transposition)));
        for (staff, transposition) in lines {
            let concert = Concert::new(transposition);
            for (measure, content) in staff.measures.iter().enumerate() {
                for event in content.voices.voices.iter().flatten() {
                    if !missing.remove(&event.id()) {
                        continue;
                    }
                    let issue = |cause: String, remedy: &str| TransposeIssue {
                        measure: Some(measure),
                        cause,
                        remedy: remedy.to_owned(),
                    };
                    let follows_key = !matches!(
                        operation,
                        TransposeOperation::Interval { respell: None, .. }
                    );
                    let signature = key_at(score, staff, measure, event.offset);
                    let key = signature.map_or(Some(KeyAlterations::NEUTRAL), key_alterations);
                    let key = match key {
                        Some(key) => key,
                        None if !follows_key => KeyAlterations::NEUTRAL,
                        None => {
                            return Err(issue(
                                "Die eigene Vorzeichnung enthält Mikrotöne.".into(),
                                "Wähle ein genaues Intervall mit der Schreibweise „Wie Intervall“.",
                            ));
                        }
                    };
                    for head in heads(event) {
                        if head.percussion_id.is_some() {
                            continue;
                        }
                        let shown = concert
                            .show(head.written)
                            .map_err(|e| issue(format!("{e}."), "Prüfe die Tonhöhe."))?;
                        let name = german_name(shown);
                        if head.string_fret.is_some() {
                            return Err(issue(
                                format!("{name} ist an Saite und Bund gebunden."),
                                "Entferne zuerst die Griffangabe.",
                            ));
                        }
                        let target = match operation {
                            TransposeOperation::Interval {
                                interval,
                                respell: spelling,
                            } => transpose_by_interval(shown, interval).and_then(|p| {
                                spelling.map_or(Ok(p), |preference| respell(p, key, preference))
                            }),
                            TransposeOperation::Diatonic { steps } => {
                                transpose_diatonic(shown, steps, key)
                            }
                        }
                        .and_then(|shown| Ok((shown, concert.store(shown)?)))
                        .map_err(|e| {
                            issue(
                                format!("{name} lässt sich so nicht versetzen. {e}."),
                                "Wähle ein kleineres Intervall oder die andere Richtung.",
                            )
                        })?;
                        let (after, written) = target;
                        // Der Klang wandert um denselben Abstand. Feinstimmung und
                        // eine abweichende klingende Höhe bleiben erhalten.
                        let sounding = written
                            .semitone()
                            .and_then(|to| to.checked_sub(head.written.semitone()?))
                            .and_then(|by| head.sounding.semitones().checked_add(by))
                            .map(|s| SoundingPitch::new(s, head.sounding.fine_millicents()))
                            .map_err(|_| {
                                issue(
                                    format!("Der Klang von {name} ist nicht berechenbar."),
                                    "Wähle ein kleineres Intervall.",
                                )
                            })?;
                        let accidental = match head.accidental {
                            None => None,
                            shown if shown == standard_accidental(head.written) => {
                                standard_accidental(written)
                            }
                            Some(_) => {
                                return Err(issue(
                                    format!("{name} trägt ein eigenes Versetzungszeichen."),
                                    "Setze das Zeichen zuerst auf automatisch.",
                                ));
                            }
                        };
                        changes.push(PitchChange {
                            event_id: event.id(),
                            head_id: head.id(),
                            measure,
                            before: HeadState::of(head),
                            after: HeadState {
                                written,
                                sounding,
                                accidental,
                            },
                            shown: (shown, after),
                        });
                    }
                }
            }
        }
        if !missing.is_empty() {
            return Err(TransposeIssue {
                measure: None,
                cause: "Ein ausgewählter Einsatz existiert nicht mehr.".into(),
                remedy: "Wähle den Bereich neu aus.".into(),
            });
        }
        changes.retain(|change| change.before != change.after);
        if changes.is_empty() {
            return Err(TransposeIssue {
                measure: None,
                cause: "Die Auswahl enthält keinen Ton, der sich ändern würde.".into(),
                remedy: "Wähle mindestens eine Note oder ein anderes Intervall.".into(),
            });
        }
        let plan = Self {
            score_id: score.id(),
            changes,
        };
        plan.check_ties(score)?;
        Ok(plan)
    }

    /// Eine Haltekette darf nur vollständig wandern (D04).
    fn check_ties(&self, score: &Score) -> Result<(), TransposeIssue> {
        let moved: HashMap<_, _> = self
            .changes
            .iter()
            .map(|change| (change.head_id, change.measure))
            .collect();
        for mark in score.marks.iter().filter(|m| m.kind == MarkKind::Tie) {
            let MarkAnchor::TwoHeads { first, second } = mark.anchor else {
                continue;
            };
            let (measure, direction) = match (moved.get(&first), moved.get(&second)) {
                (Some(&measure), None) => (measure, "nach rechts"),
                (None, Some(&measure)) => (measure, "nach links"),
                _ => continue,
            };
            return Err(TransposeIssue {
                measure: Some(measure),
                cause: "Ein Haltebogen reicht über den Rand der Auswahl hinaus.".into(),
                remedy: format!("Erweitere die Auswahl {direction} oder entferne den Bogen."),
            });
        }
        Ok(())
    }

    /// Alle Kopfänderungen in Partiturreihenfolge.
    #[must_use]
    pub fn changes(&self) -> &[PitchChange] {
        &self.changes
    }

    fn apply(&self, document: &mut Document, forward: bool) -> Result<(), CommandError> {
        let score = document
            .scores
            .iter_mut()
            .find(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        let mut open: HashMap<_, _> = self
            .changes
            .iter()
            .map(|change| (change.head_id, change))
            .collect();
        let states = |change: &PitchChange| {
            if forward {
                (change.before, change.after)
            } else {
                (change.after, change.before)
            }
        };
        let lines = || self.changes.iter().map(|change| change.measure);
        let (low, high) = (lines().min().unwrap_or(0), lines().max().unwrap_or(0));
        // Der Taktindex dient nur zur Eingrenzung, maßgeblich sind die IDs.
        for staff in score.instruments.iter().flat_map(|i| &i.staves) {
            for content in staff.measures.iter().take(high + 1).skip(low) {
                for event in content.voices.voices.iter().flatten() {
                    for head in heads(event) {
                        let Some(change) = open.get(&head.id()) else {
                            continue;
                        };
                        if change.event_id != event.id() || states(change).0 != HeadState::of(head)
                        {
                            return Err(CommandError::InvalidTarget(head.id()));
                        }
                        open.remove(&head.id());
                    }
                }
            }
        }
        if let Some(id) = open.keys().next() {
            return Err(CommandError::InvalidTarget(*id));
        }
        let targets: HashMap<_, _> = self
            .changes
            .iter()
            .map(|change| (change.head_id, states(change).1))
            .collect();
        for staff in score.instruments.iter_mut().flat_map(|i| &mut i.staves) {
            for content in staff.measures.iter_mut().take(high + 1).skip(low) {
                for event in content.voices.voices.iter_mut().flatten() {
                    for head in heads_mut(event) {
                        if let Some(state) = targets.get(&head.id()) {
                            head.written = state.written;
                            head.sounding = state.sounding;
                            head.accidental = state.accidental;
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl EditCommand for TransposeCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "pitch.transpose",
            name_german: "Transponieren",
            name_english: "Transpose",
            aliases_german: &["Transposition", "Intervall versetzen"],
            aliases_english: &["transposition", "shift by interval"],
            category: CommandCategory::Chord,
            keywords: &["transponieren", "transpose", "intervall", "tonhöhe"],
            default_shortcut: Some("Primär+Umschalt+T"),
            dirty: DirtyAreas::MUSIC,
        }
    }

    fn preview(&self, _document: &Document) -> Result<CommandPreview, CommandError> {
        let mut affected_objects: Vec<_> = self.changes.iter().map(|c| c.event_id).collect();
        affected_objects.dedup();
        Ok(CommandPreview {
            summary: format!("{} Töne transponieren", self.changes.len()),
            confirmation_required: true,
            affected_objects,
        })
    }

    fn execute(
        &mut self,
        document: &mut Document,
        _context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        self.apply(document, true)
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        self.apply(document, false)
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        self.apply(document, true)
    }
}
