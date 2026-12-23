//! Ändert die nominelle Taktart oder die wirksame Taktlänge eines Takts.

use velin_model::{Document, ObjectId, TimeSignature};
use velin_time::Rational64;

use super::common::score_mut;
use crate::command::EditCommand;
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;

struct PreviousSignature {
    nominal: TimeSignature,
    effective_duration: Rational64,
}

/// Ändert die nominelle Taktart und optional die wirksame Länge eines Takts.
///
/// Mit `effective_duration: None` wird nur die Anzeige-/Nominaltaktart
/// verändert; die wirksame Zeit bleibt unverändert („Nur Aussehen“). Mit
/// einer Dauer werden nominale Taktart und wirksame Länge gemeinsam gesetzt.
/// Der Befehl führt keine Umverteilung von Ereignissen durch. Die Sitzung
/// validiert das Ergebnis; ragt ein Ereignis oder eine geschützte Beziehung
/// über die neue Taktgrenze, wird der Schritt vollständig zurückgenommen.
pub struct ChangeMeasureSignatureCommand {
    score_id: ObjectId,
    measure_id: ObjectId,
    nominal: TimeSignature,
    effective_duration: Option<Rational64>,
    previous: Option<PreviousSignature>,
}

impl ChangeMeasureSignatureCommand {
    /// Erzeugt einen Befehl, der Nominaltaktart und wirksame Länge setzt.
    #[must_use]
    pub fn new(
        score_id: ObjectId,
        measure_id: ObjectId,
        nominal: TimeSignature,
        effective_duration: Rational64,
    ) -> Self {
        Self {
            score_id,
            measure_id,
            nominal,
            effective_duration: Some(effective_duration),
            previous: None,
        }
    }

    /// Erzeugt einen Befehl, der nur die Nominaltaktart ändert.
    ///
    /// Die wirksame Länge und der musikalische Zeitinhalt bleiben unberührt.
    #[must_use]
    pub fn display_only(score_id: ObjectId, measure_id: ObjectId, nominal: TimeSignature) -> Self {
        Self {
            score_id,
            measure_id,
            nominal,
            effective_duration: None,
            previous: None,
        }
    }

    /// Gibt die Identität des Satzes zurück.
    #[must_use]
    pub const fn score_id(&self) -> ObjectId {
        self.score_id
    }

    /// Gibt die Identität des Takts zurück.
    #[must_use]
    pub const fn measure_id(&self) -> ObjectId {
        self.measure_id
    }

    /// Gibt die neue nominale Taktart zurück.
    #[must_use]
    pub const fn nominal(&self) -> &TimeSignature {
        &self.nominal
    }

    /// Gibt die neue wirksame Länge zurück, sofern sie gesetzt wird.
    #[must_use]
    pub const fn effective_duration(&self) -> Option<Rational64> {
        self.effective_duration
    }

    fn apply_new(&self, document: &mut Document) -> Result<(), CommandError> {
        if let Some(duration) = self.effective_duration {
            if !duration.is_positive() {
                return Err(CommandError::InvalidArgument(
                    "Wirksame Taktlänge muss positiv sein".to_owned(),
                ));
            }
        }
        let score =
            score_mut(document, self.score_id).ok_or(CommandError::InvalidTarget(self.score_id))?;
        let measure = score
            .measures
            .iter_mut()
            .find(|measure| measure.id() == self.measure_id)
            .ok_or(CommandError::InvalidTarget(self.measure_id))?;
        if let Some(duration) = self.effective_duration {
            measure
                .set_effective_duration(duration)
                .map_err(|error| CommandError::InvalidArgument(error.to_string()))?;
        }
        measure.set_nominal(self.nominal.clone());
        Ok(())
    }

    fn restore_previous(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let previous = self
            .previous
            .as_ref()
            .ok_or_else(|| CommandError::internal("Taktart wurde nicht geändert"))?;
        let score =
            score_mut(document, self.score_id).ok_or(CommandError::InvalidTarget(self.score_id))?;
        let measure = score
            .measures
            .iter_mut()
            .find(|measure| measure.id() == self.measure_id)
            .ok_or(CommandError::InvalidTarget(self.measure_id))?;
        measure
            .set_effective_duration(previous.effective_duration)
            .map_err(|error| CommandError::internal(error.to_string()))?;
        measure.set_nominal(previous.nominal.clone());
        Ok(())
    }
}

impl EditCommand for ChangeMeasureSignatureCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "measure.set_signature",
            name_german: "Taktart ändern",
            name_english: "Change time signature",
            aliases_german: &["Taktart setzen", "Taktlänge ändern", "Taktart anzeigen"],
            aliases_english: &[
                "change time signature",
                "set time signature",
                "resize measure",
            ],
            category: CommandCategory::Rhythm,
            keywords: &["taktart", "takt", "signatur", "metrum", "time", "signature"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC,
        }
    }

    fn execute(
        &mut self,
        document: &mut Document,
        _context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.previous.is_some() {
            return Err(CommandError::internal(
                "Taktart wurde bereits in diese Sitzung geändert",
            ));
        }
        let previous = {
            let score = document
                .scores
                .iter()
                .find(|score| score.id() == self.score_id)
                .ok_or(CommandError::InvalidTarget(self.score_id))?;
            let measure = score
                .measures
                .iter()
                .find(|measure| measure.id() == self.measure_id)
                .ok_or(CommandError::InvalidTarget(self.measure_id))?;
            PreviousSignature {
                nominal: measure.nominal().clone(),
                effective_duration: measure.effective_duration(),
            }
        };
        self.apply_new(document)?;
        self.previous = Some(previous);
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        self.restore_previous(document)
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if self.previous.is_none() {
            return Err(CommandError::internal("Taktart wurde nicht geändert"));
        }
        self.apply_new(document)
    }
}
