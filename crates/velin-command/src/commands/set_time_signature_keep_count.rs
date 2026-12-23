//! Ändert die Taktart eines Bereichs, ohne die Taktzahl zu verändern.

use std::collections::HashSet;

use velin_model::{Document, MarkAnchor, Measure, ObjectId, Score, TimeAnchor, TimeSignature};
use velin_time::Rational64;

use crate::command::{CommandPreview, EditCommand};
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;

struct PreviousState {
    score: Score,
}

/// Wendet eine neue Taktart auf einen Taktbereich an und behält die Taktzahl.
///
/// Jeder Takt im Bereich behält seine Identität, seinen Inhalt und seine
/// Randdaten; nur die nominelle Taktart und die wirksame Länge werden auf die
/// neue Signatur gesetzt. Ein zuvor gesetztes Ausgleichstakt-Kennzeichen wird
/// entfernt. Auftakt-, ungemessene und verborgene-Dauer-Takte werden von
/// diesem konservativen Modus nicht stillschweigend umgedeutet.
///
/// Der Befehl lehnt die Änderung vor jeder Mutation ab, wenn ein Ereignis oder
/// ein Zeitanker im Bereich über die neue Taktlänge hinausragt. Freie Lücken
/// werden nicht durch synthetische Pausenereignisse gefüllt; diese Aufgabe
/// bleibt der Notations-/Eingabeschicht.
pub struct SetTimeSignatureKeepCountCommand {
    score_id: ObjectId,
    first_measure_id: ObjectId,
    last_measure_id: ObjectId,
    nominal: TimeSignature,
    previous: Option<PreviousState>,
}

impl SetTimeSignatureKeepCountCommand {
    /// Erzeugt einen Bereichsbefehl für „Taktzahl halten“.
    #[must_use]
    pub const fn new(
        score_id: ObjectId,
        first_measure_id: ObjectId,
        last_measure_id: ObjectId,
        nominal: TimeSignature,
    ) -> Self {
        Self {
            score_id,
            first_measure_id,
            last_measure_id,
            nominal,
            previous: None,
        }
    }

    /// Gibt die Identität des Satzes zurück.
    #[must_use]
    pub const fn score_id(&self) -> ObjectId {
        self.score_id
    }

    /// Gibt die Identität des ersten Takts zurück.
    #[must_use]
    pub const fn first_measure_id(&self) -> ObjectId {
        self.first_measure_id
    }

    /// Gibt die Identität des letzten Takts zurück.
    #[must_use]
    pub const fn last_measure_id(&self) -> ObjectId {
        self.last_measure_id
    }

    /// Gibt die neue nominelle Taktart zurück.
    #[must_use]
    pub const fn nominal(&self) -> &TimeSignature {
        &self.nominal
    }

    fn check(&self, document: &Document) -> Result<(usize, usize), CommandError> {
        let score = document
            .scores
            .iter()
            .find(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        let first_index = score
            .measure_index(self.first_measure_id)
            .ok_or(CommandError::InvalidTarget(self.first_measure_id))?;
        let last_index = score
            .measure_index(self.last_measure_id)
            .ok_or(CommandError::InvalidTarget(self.last_measure_id))?;
        if first_index > last_index {
            return Err(CommandError::InvalidArgument(
                "Erster Takt liegt nach dem letzten Takt".to_owned(),
            ));
        }
        let new_duration = self.nominal.duration();
        if !new_duration.is_positive() {
            return Err(CommandError::InvalidArgument(
                "Neue Taktlänge muss positiv sein".to_owned(),
            ));
        }
        let measure_ids: HashSet<ObjectId> = score.measures[first_index..=last_index]
            .iter()
            .map(Measure::id)
            .collect();
        for index in first_index..=last_index {
            let measure = &score.measures[index];
            if measure.is_pickup() || measure.is_unmeasured() || measure.is_hidden_duration() {
                return Err(CommandError::InvalidArgument(format!(
                    "Takt {} trägt Randdaten, die „Taktzahl halten“ nicht stillschweigend umdeutet",
                    measure.id()
                )));
            }
        }
        for instrument in &score.instruments {
            for staff in &instrument.staves {
                for staff_measure in &staff.measures {
                    if !measure_ids.contains(&staff_measure.measure_id) {
                        continue;
                    }
                    for events in &staff_measure.voices.voices {
                        for event in events {
                            let end = event
                                .offset
                                .checked_add(score.event_duration(event)?)
                                .map_err(|_| {
                                    CommandError::internal("Zeitüberlauf bei „Taktzahl halten“")
                                })?;
                            if end > new_duration {
                                return Err(CommandError::InvalidArgument(format!(
                                    "Ereignis {} ragt über die neue Taktgrenze",
                                    event.id()
                                )));
                            }
                        }
                    }
                }
            }
        }
        for mark in &score.marks {
            match &mark.anchor {
                MarkAnchor::Position { time } => {
                    check_anchor(*time, &measure_ids, new_duration)?;
                }
                MarkAnchor::TimeSpan { start, end } => {
                    check_anchor(*start, &measure_ids, new_duration)?;
                    check_anchor(*end, &measure_ids, new_duration)?;
                }
                _ => {}
            }
        }
        for tuplet in &score.tuplets {
            check_anchor(tuplet.start, &measure_ids, new_duration)?;
            check_anchor(tuplet.end, &measure_ids, new_duration)?;
        }
        for link in &score.form_links {
            check_anchor(link.start, &measure_ids, new_duration)?;
            if let Some(end) = link.end {
                check_anchor(end, &measure_ids, new_duration)?;
            }
        }
        for instrument in &score.instruments {
            for change in &instrument.change_lane {
                check_anchor(change.start, &measure_ids, new_duration)?;
                if let Some(end) = change.end {
                    check_anchor(end, &measure_ids, new_duration)?;
                }
            }
            for staff in &instrument.staves {
                for clef in &staff.clef_track {
                    check_anchor(clef.anchor, &measure_ids, new_duration)?;
                }
                for key in &staff.key_track {
                    check_anchor(key.anchor, &measure_ids, new_duration)?;
                }
            }
        }
        for view in &document.views {
            for view_break in &view.local_breaks {
                check_anchor(view_break.anchor, &measure_ids, new_duration)?;
            }
        }
        Ok((first_index, last_index))
    }

    fn apply_to_document(&self, document: &mut Document) -> Result<PreviousState, CommandError> {
        let score_index = document
            .scores
            .iter()
            .position(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        let (first_index, last_index) = self.check(document)?;
        let previous_score = document.scores[score_index].clone();
        let new_duration = self.nominal.duration();
        let result = (|| -> Result<(), CommandError> {
            let score = &mut document.scores[score_index];
            for measure in &mut score.measures[first_index..=last_index] {
                measure.set_nominal(self.nominal.clone());
                measure
                    .set_effective_duration(new_duration)
                    .map_err(|error| CommandError::internal(error.to_string()))?;
                measure.set_compensation(false);
            }
            Ok(())
        })();
        if let Err(error) = result {
            document.scores[score_index] = previous_score;
            return Err(error);
        }
        Ok(PreviousState {
            score: previous_score,
        })
    }
}

fn check_anchor(
    anchor: TimeAnchor,
    measure_ids: &HashSet<ObjectId>,
    new_duration: Rational64,
) -> Result<(), CommandError> {
    if let TimeAnchor::Measure {
        measure_id, offset, ..
    } = anchor
    {
        if measure_ids.contains(&measure_id) && offset >= new_duration {
            return Err(CommandError::InvalidArgument(
                "Ein Zeitanker ragt über die neue Taktgrenze".to_owned(),
            ));
        }
    }
    Ok(())
}

impl EditCommand for SetTimeSignatureKeepCountCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "time_signature.keep_count",
            name_german: "Taktart ändern (Taktzahl halten)",
            name_english: "Change time signature keeping measure count",
            aliases_german: &["Taktzahl halten", "Taktart setzen (Taktzahl halten)"],
            aliases_english: &["change time signature keeping count", "keep measure count"],
            category: CommandCategory::Rhythm,
            keywords: &["taktart", "taktzahl", "halten", "time", "signature"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC,
        }
    }

    fn preview(&self, document: &Document) -> Result<CommandPreview, CommandError> {
        self.check(document)?;
        Ok(CommandPreview {
            summary: "Taktart ändern (Taktzahl halten)".to_owned(),
            confirmation_required: false,
            affected_objects: vec![self.first_measure_id, self.last_measure_id],
        })
    }

    fn execute(
        &mut self,
        document: &mut Document,
        _context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.previous.is_some() {
            return Err(CommandError::internal(
                "Taktart wurde bereits in dieser Sitzung mit Taktzahl halten geändert",
            ));
        }
        let previous = self.apply_to_document(document)?;
        self.previous = Some(previous);
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let previous = self.previous.as_ref().ok_or_else(|| {
            CommandError::internal("Taktart wurde nicht mit Taktzahl halten geändert")
        })?;
        let index = document
            .scores
            .iter()
            .position(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        document.scores[index] = previous.score.clone();
        Ok(())
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if self.previous.is_none() {
            return Err(CommandError::internal(
                "Taktart wurde nicht mit Taktzahl halten geändert",
            ));
        }
        let _ = self.apply_to_document(document)?;
        Ok(())
    }
}
