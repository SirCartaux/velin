//! Verbindet zwei unmittelbar aufeinanderfolgende Takte.

use velin_model::{Barline, Document, MeasureNumberRule, ObjectId, Score, ScoreView};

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

/// Verbindet einen Takt mit dem unmittelbar folgenden Takt.
///
/// Der linke Takt behält seine Identität und seine Eigenschaften; der rechte
/// Takt wird entfernt. Die wirksame Dauer wird addiert, Ereignisse, Zeitanker,
/// Sichtumbrüche, Auswahl und Cursor werden verschoben. Die Verbindung wird
/// abgelehnt, wenn die nominellen Taktarten abweichen, die gemeinsame Grenze
/// kein einfacher Taktstrich ist oder der rechte Takt eigene Randdaten
/// (Auftakt, ungemessen, verborgene Dauer, abweichende Nummerierung,
/// Abschnitt oder Abschnittsbeginn) trägt.
pub struct JoinMeasureCommand {
    score_id: ObjectId,
    first_measure_id: ObjectId,
    second_measure_id: ObjectId,
    previous: Option<PreviousState>,
}

impl JoinMeasureCommand {
    /// Erzeugt einen Taktverbindungsbefehl.
    #[must_use]
    pub const fn new(
        score_id: ObjectId,
        first_measure_id: ObjectId,
        second_measure_id: ObjectId,
    ) -> Self {
        Self {
            score_id,
            first_measure_id,
            second_measure_id,
            previous: None,
        }
    }

    /// Gibt die Identität des Satzes zurück.
    #[must_use]
    pub const fn score_id(&self) -> ObjectId {
        self.score_id
    }

    /// Gibt die Identität des beibehaltenden linken Takts zurück.
    #[must_use]
    pub const fn first_measure_id(&self) -> ObjectId {
        self.first_measure_id
    }

    /// Gibt die Identität des aufgehenden rechten Takts zurück.
    #[must_use]
    pub const fn second_measure_id(&self) -> ObjectId {
        self.second_measure_id
    }

    fn mapping(&self, shift: velin_time::Rational64) -> AnchorMapping {
        AnchorMapping::Join {
            from: self.second_measure_id,
            to: self.first_measure_id,
            shift,
        }
    }

    fn check(&self, score: &Score) -> Result<usize, CommandError> {
        let first_index = score
            .measure_index(self.first_measure_id)
            .ok_or(CommandError::InvalidTarget(self.first_measure_id))?;
        let second_index = score
            .measure_index(self.second_measure_id)
            .ok_or(CommandError::InvalidTarget(self.second_measure_id))?;
        if second_index != first_index + 1 {
            return Err(CommandError::InvalidArgument(
                "Takte müssen unmittelbar aufeinanderfolgen".to_owned(),
            ));
        }
        let first = &score.measures[first_index];
        let second = &score.measures[second_index];
        if first.right_barline() != Barline::Single || second.left_barline() != Barline::Single {
            return Err(CommandError::InvalidArgument(
                "Taktverbindung verlangt an der gemeinsamen Grenze einfache Taktstriche".to_owned(),
            ));
        }
        if first.nominal() != second.nominal() {
            return Err(CommandError::InvalidArgument(
                "Takte mit verschiedener nomineller Taktart können nicht verbunden werden"
                    .to_owned(),
            ));
        }
        if second.is_pickup()
            || second.is_unmeasured()
            || second.is_hidden_duration()
            || second.section().is_some()
            || second.numbering() != MeasureNumberRule::default()
        {
            return Err(CommandError::InvalidArgument(
                "Der rechte Takt trägt eigene Randdaten und kann nicht stillschweigend entfernt werden"
                    .to_owned(),
            ));
        }
        if score
            .sections
            .iter()
            .any(|section| section.start_measure == self.second_measure_id)
        {
            return Err(CommandError::InvalidArgument(
                "Am rechten Takt beginnt ein Abschnitt".to_owned(),
            ));
        }
        first
            .effective_duration()
            .checked_add(second.effective_duration())
            .map_err(|_| CommandError::internal("Zeitüberlauf bei der Taktverbindung"))?;
        for instrument in &score.instruments {
            for staff in &instrument.staves {
                let staff_first = staff
                    .measures
                    .iter()
                    .position(|measure| measure.measure_id == self.first_measure_id)
                    .ok_or(CommandError::InvalidTarget(self.first_measure_id))?;
                let staff_second = staff
                    .measures
                    .iter()
                    .position(|measure| measure.measure_id == self.second_measure_id)
                    .ok_or(CommandError::InvalidTarget(self.second_measure_id))?;
                if staff_second != staff_first + 1 {
                    return Err(CommandError::InvalidArgument(
                        "Zeilentaktspuren sind nicht ausgerichtet".to_owned(),
                    ));
                }
            }
        }
        Ok(first_index)
    }

    fn apply_to_document(&self, document: &mut Document) -> Result<PreviousState, CommandError> {
        let score_index = document
            .scores
            .iter()
            .position(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        let first_index = self.check(&document.scores[score_index])?;
        let previous_score = document.scores[score_index].clone();
        let previous_views = document.views.clone();
        let (first_duration, second_duration) = {
            let score = &document.scores[score_index];
            (
                score.measures[first_index].effective_duration(),
                score.measures[first_index + 1].effective_duration(),
            )
        };
        let mapping = self.mapping(first_duration);
        let result = (|| -> Result<(), CommandError> {
            let second_right =
                document.scores[score_index].measures[first_index + 1].right_barline();
            let combined = first_duration
                .checked_add(second_duration)
                .map_err(|_| CommandError::internal("Zeitüberlauf bei der Taktverbindung"))?;
            {
                let score = &mut document.scores[score_index];
                for instrument in &mut score.instruments {
                    for staff in &mut instrument.staves {
                        let staff_first = staff
                            .measures
                            .iter()
                            .position(|measure| measure.measure_id == self.first_measure_id)
                            .ok_or(CommandError::InvalidTarget(self.first_measure_id))?;
                        let mut second_staff = staff.measures.remove(staff_first + 1);
                        let first_staff = &mut staff.measures[staff_first];
                        for voice_index in 0..4 {
                            for mut event in
                                std::mem::take(&mut second_staff.voices.voices[voice_index])
                            {
                                event.measure_id = self.first_measure_id;
                                event.offset =
                                    event.offset.checked_add(first_duration).map_err(|_| {
                                        CommandError::internal(
                                            "Zeitüberlauf bei der Taktverbindung",
                                        )
                                    })?;
                                first_staff.voices.voices[voice_index].push(event);
                            }
                        }
                    }
                }
                score.measures[first_index]
                    .set_effective_duration(combined)
                    .map_err(|error| CommandError::internal(error.to_string()))?;
                score.measures[first_index].set_right_barline(second_right);
                score.measures.remove(first_index + 1);
                remap_score_anchors(score, &mapping)?;
            }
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

impl EditCommand for JoinMeasureCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "measure.join",
            name_german: "Takte verbinden",
            name_english: "Join measures",
            aliases_german: &["Takte verbinden", "Takte zusammenführen", "Takt verbinden"],
            aliases_english: &["join measures", "merge measures"],
            category: CommandCategory::Structure,
            keywords: &["takt", "verbinden", "zusammenführen", "measure", "join"],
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
            summary: "Takte verbinden".to_owned(),
            confirmation_required: false,
            affected_objects: vec![self.first_measure_id, self.second_measure_id],
        })
    }

    fn execute(
        &mut self,
        document: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.previous.is_some() {
            return Err(CommandError::internal(
                "Takte wurden bereits in dieser Sitzung verbunden",
            ));
        }
        let score_index = document
            .scores
            .iter()
            .position(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        let first_index = document.scores[score_index]
            .measure_index(self.first_measure_id)
            .ok_or(CommandError::InvalidTarget(self.first_measure_id))?;
        let first_duration =
            document.scores[score_index].measures[first_index].effective_duration();
        let mut context_after = context.clone();
        remap_context(&mut context_after, &self.mapping(first_duration))?;
        let previous = self.apply_to_document(document)?;
        *context = context_after;
        self.previous = Some(previous);
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let previous = self
            .previous
            .as_ref()
            .ok_or_else(|| CommandError::internal("Takte wurden nicht verbunden"))?;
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
            return Err(CommandError::internal("Takte wurden nicht verbunden"));
        }
        let _ = self.apply_to_document(document)?;
        Ok(())
    }
}
