//! Teilt einen Takt an einer inneren rationalen Grenze.

use velin_model::{Barline, Document, Measure, ObjectId, Score, ScoreView, StaffMeasure};
use velin_time::Rational64;

use super::measure_transform::{
    AnchorMapping, remap_context, remap_document_views, remap_score_anchors,
};
use crate::command::{CommandPreview, EditCommand};
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;

struct PreviousState {
    score: Score,
    views: Vec<ScoreView>,
}

/// Teilt einen Takt an einer inneren Grenze in zwei aufeinanderfolgende Takte.
///
/// Die Gesamtzeit bleibt erhalten: Der linke Takt erhält die wirksame Länge
/// bis zur Grenze, der rechte die verbleibende Länge. Beide tragen dieselbe
/// nominelle Taktart. Ereignisse, die die Grenze überqueren, werden vor der
/// Änderung abgelehnt; der Befehl führt keine automatische Noten- oder
/// Pausenzerlegung mit Haltebögen durch. Zeitanker, Sichtumbrüche, Auswahl
/// und Cursor werden auf den neuen Takt umgezogen.
pub struct SplitMeasureCommand {
    score_id: ObjectId,
    measure_id: ObjectId,
    split_offset: Rational64,
    new_measure_id: ObjectId,
    previous: Option<PreviousState>,
}

impl SplitMeasureCommand {
    /// Erzeugt einen Taktteilungsbefehl.
    #[must_use]
    pub const fn new(
        score_id: ObjectId,
        measure_id: ObjectId,
        split_offset: Rational64,
        new_measure_id: ObjectId,
    ) -> Self {
        Self {
            score_id,
            measure_id,
            split_offset,
            new_measure_id,
            previous: None,
        }
    }

    /// Gibt die Identität des Satzes zurück.
    #[must_use]
    pub const fn score_id(&self) -> ObjectId {
        self.score_id
    }

    /// Gibt die Identität des zu teilenden Takts zurück.
    #[must_use]
    pub const fn measure_id(&self) -> ObjectId {
        self.measure_id
    }

    /// Gibt die Teilungsgrenze relativ zum Taktanfang zurück.
    #[must_use]
    pub const fn split_offset(&self) -> Rational64 {
        self.split_offset
    }

    /// Gibt die Identität des neuen rechten Takts zurück.
    #[must_use]
    pub const fn new_measure_id(&self) -> ObjectId {
        self.new_measure_id
    }

    fn mapping(&self) -> AnchorMapping {
        AnchorMapping::Split {
            from: self.measure_id,
            to: self.new_measure_id,
            boundary: self.split_offset,
        }
    }

    fn check(&self, score: &Score) -> Result<usize, CommandError> {
        let index = score
            .measure_index(self.measure_id)
            .ok_or(CommandError::InvalidTarget(self.measure_id))?;
        if score
            .measures
            .iter()
            .any(|measure| measure.id() == self.new_measure_id)
        {
            return Err(CommandError::DuplicateIdentity(self.new_measure_id));
        }
        let duration = score.measures[index].effective_duration();
        if self.split_offset <= Rational64::ZERO || self.split_offset >= duration {
            return Err(CommandError::InvalidArgument(
                "Teilungsgrenze muss innerhalb der wirksamen Taktlänge liegen".to_owned(),
            ));
        }
        for instrument in &score.instruments {
            for staff in &instrument.staves {
                let staff_measure = staff
                    .measures
                    .iter()
                    .find(|measure| measure.measure_id == self.measure_id)
                    .ok_or(CommandError::InvalidTarget(self.measure_id))?;
                for events in &staff_measure.voices.voices {
                    for event in events {
                        let event_duration = score.event_duration(event)?;
                        let end = event.offset.checked_add(event_duration).map_err(|_| {
                            CommandError::internal("Zeitüberlauf bei der Taktteilung")
                        })?;
                        if event.offset < self.split_offset && end > self.split_offset {
                            return Err(CommandError::InvalidArgument(format!(
                                "Ereignis {} überquert die Teilungsgrenze",
                                event.id()
                            )));
                        }
                    }
                }
            }
        }
        Ok(index)
    }

    fn apply_to_document(&self, document: &mut Document) -> Result<PreviousState, CommandError> {
        let score_index = document
            .scores
            .iter()
            .position(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        let index = self.check(&document.scores[score_index])?;
        let previous_score = document.scores[score_index].clone();
        let previous_views = document.views.clone();
        let mapping = self.mapping();
        let result = (|| -> Result<(), CommandError> {
            let (old_duration, old_nominal, old_right) = {
                let measure = &document.scores[score_index].measures[index];
                (
                    measure.effective_duration(),
                    measure.nominal().clone(),
                    measure.right_barline(),
                )
            };
            let right_duration = old_duration
                .checked_sub(self.split_offset)
                .map_err(|_| CommandError::internal("Zeitüberlauf bei der Taktteilung"))?;
            let new_measure = Measure::new(
                self.new_measure_id,
                old_nominal,
                right_duration,
                Barline::Single,
                old_right,
            )
            .map_err(|error| CommandError::internal(error.to_string()))?;
            document.scores[score_index].measures[index]
                .set_effective_duration(self.split_offset)
                .map_err(|error| CommandError::internal(error.to_string()))?;
            document.scores[score_index].measures[index].set_right_barline(Barline::Single);
            document.scores[score_index]
                .measures
                .insert(index + 1, new_measure);

            let score = &mut document.scores[score_index];
            for instrument in &mut score.instruments {
                for staff in &mut instrument.staves {
                    let staff_index = staff
                        .measures
                        .iter()
                        .position(|measure| measure.measure_id == self.measure_id)
                        .ok_or(CommandError::InvalidTarget(self.measure_id))?;
                    let mut new_staff_measure = StaffMeasure::empty(self.new_measure_id);
                    {
                        let old_staff = &mut staff.measures[staff_index];
                        for voice_index in 0..4 {
                            let events = &mut old_staff.voices.voices[voice_index];
                            let mut staying = Vec::with_capacity(events.len());
                            for mut event in std::mem::take(events) {
                                if event.offset < self.split_offset {
                                    staying.push(event);
                                } else {
                                    event.measure_id = self.new_measure_id;
                                    event.offset = event
                                        .offset
                                        .checked_sub(self.split_offset)
                                        .map_err(|_| {
                                            CommandError::internal(
                                                "Zeitüberlauf bei der Taktteilung",
                                            )
                                        })?;
                                    new_staff_measure.voices.voices[voice_index].push(event);
                                }
                            }
                            *events = staying;
                        }
                    }
                    staff.measures.insert(staff_index + 1, new_staff_measure);
                }
            }
            remap_score_anchors(score, &mapping)?;
            remap_document_views(&mut document.views, &mapping)?;
            Ok(())
        })();
        if let Err(error) = result {
            document.scores[score_index] = previous_score;
            document.views = previous_views;
            return Err(error);
        }
        Ok(PreviousState {
            score: previous_score,
            views: previous_views,
        })
    }
}

impl EditCommand for SplitMeasureCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "measure.split",
            name_german: "Takt teilen",
            name_english: "Split measure",
            aliases_german: &["Takt teilen", "Takt zerlegen", "Trennstelle setzen"],
            aliases_english: &["split measure", "divide measure"],
            category: CommandCategory::Structure,
            keywords: &["takt", "teilen", "trennen", "measure", "split"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }

    fn preview(&self, document: &Document) -> Result<CommandPreview, CommandError> {
        let score = document
            .scores
            .iter()
            .find(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        self.check(score)?;
        Ok(CommandPreview {
            summary: "Takt teilen".to_owned(),
            confirmation_required: false,
            affected_objects: vec![self.measure_id, self.new_measure_id],
        })
    }

    fn execute(
        &mut self,
        document: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.previous.is_some() {
            return Err(CommandError::internal(
                "Takt wurde bereits in dieser Sitzung geteilt",
            ));
        }
        let mut context_after = context.clone();
        remap_context(&mut context_after, &self.mapping())?;
        let previous = self.apply_to_document(document)?;
        *context = context_after;
        self.previous = Some(previous);
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let previous = self
            .previous
            .as_ref()
            .ok_or_else(|| CommandError::internal("Takt wurde nicht geteilt"))?;
        let index = document
            .scores
            .iter()
            .position(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        document.scores[index] = previous.score.clone();
        document.views = previous.views.clone();
        Ok(())
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if self.previous.is_none() {
            return Err(CommandError::internal("Takt wurde nicht geteilt"));
        }
        let _ = self.apply_to_document(document)?;
        Ok(())
    }
}
