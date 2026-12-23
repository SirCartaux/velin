//! Fügt einen globalen Takt samt leerer Zeilentaktspuren ein.

use velin_model::{Document, Measure, ObjectId, StaffMeasure};

use super::common::score_mut;
use crate::command::EditCommand;
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;

/// Fügt einen vorbereiteten Takt an einer Position in einem Satz ein.
///
/// Der Befehl legt zu jedem Instrument und jeder Zeile eine leere
/// [`StaffMeasure`] mit derselben Takt-ID an. Ereignisse, Markierungen und
/// andere globale Objekte werden nicht verschoben oder umgeschrieben; die
/// Sitzung prüft die Folgen unmittelbar nach der Anwendung und macht den
/// Schritt bei einer ungültigen Beziehung rückgängig. Der Befehl erzeugt
/// keine Identitäten.
pub struct InsertMeasureCommand {
    score_id: ObjectId,
    index: usize,
    measure: Measure,
    inserted: bool,
}

impl InsertMeasureCommand {
    /// Erzeugt einen Befehl für einen Takt.
    ///
    /// `index` liegt zwischen `0` und der aktuellen Taktzahl des Satzes.
    #[must_use]
    pub const fn new(score_id: ObjectId, index: usize, measure: Measure) -> Self {
        Self {
            score_id,
            index,
            measure,
            inserted: false,
        }
    }

    /// Gibt die Identität des Satzes zurück.
    #[must_use]
    pub const fn score_id(&self) -> ObjectId {
        self.score_id
    }

    /// Gibt die Identität des einzufügenden Takts zurück.
    #[must_use]
    pub const fn measure_id(&self) -> ObjectId {
        self.measure.id()
    }

    /// Gibt die Einfügeposition zurück.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }

    fn insert(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if document
            .scores
            .iter()
            .flat_map(|score| &score.measures)
            .any(|measure| measure.id() == self.measure.id())
        {
            return Err(CommandError::DuplicateIdentity(self.measure.id()));
        }
        let score_id = self.score_id;
        let index = self.index;
        let measure_id = self.measure.id();
        let score = score_mut(document, score_id).ok_or(CommandError::InvalidTarget(score_id))?;
        if index > score.measures.len() {
            return Err(CommandError::InvalidArgument(format!(
                "Taktindex {index} liegt außerhalb des Satzes"
            )));
        }
        let expected_len = score.measures.len();
        if score
            .instruments
            .iter()
            .flat_map(|instrument| &instrument.staves)
            .any(|staff| staff.measures.len() != expected_len)
        {
            return Err(CommandError::internal(
                "Zeilentaktspuren passen nicht zur Taktliste des Satzes",
            ));
        }
        score.measures.insert(index, self.measure.clone());
        for instrument in &mut score.instruments {
            for staff in &mut instrument.staves {
                staff
                    .measures
                    .insert(index, StaffMeasure::empty(measure_id));
            }
        }
        self.inserted = true;
        Ok(())
    }

    fn remove(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let score =
            score_mut(document, self.score_id).ok_or(CommandError::InvalidTarget(self.score_id))?;
        let Some(measure) = score.measures.get(self.index) else {
            return Err(CommandError::internal(
                "Einfügeposition des Takts ist nicht mehr gültig",
            ));
        };
        if measure.id() != self.measure.id() {
            return Err(CommandError::internal(
                "An der Einfügeposition steht ein anderer Takt",
            ));
        }
        for instrument in &score.instruments {
            for staff in &instrument.staves {
                let Some(staff_measure) = staff.measures.get(self.index) else {
                    return Err(CommandError::internal(
                        "Zeilentaktspur enthält die Einfügeposition nicht",
                    ));
                };
                if staff_measure.measure_id != self.measure.id() {
                    return Err(CommandError::internal(
                        "Zeilentaktspur ist gegenüber der Taktliste versetzt",
                    ));
                }
            }
        }
        score.measures.remove(self.index);
        for instrument in &mut score.instruments {
            for staff in &mut instrument.staves {
                staff.measures.remove(self.index);
            }
        }
        self.inserted = false;
        Ok(())
    }
}

impl EditCommand for InsertMeasureCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "measure.insert",
            name_german: "Takt einfügen",
            name_english: "Insert measure",
            aliases_german: &["Takt hinzufügen", "Takt anfügen", "Takt einsetzen"],
            aliases_english: &["insert measure", "add measure"],
            category: CommandCategory::Structure,
            keywords: &["takt", "einfügen", "hinzufügen", "measure", "insert"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC,
        }
    }

    fn execute(
        &mut self,
        document: &mut Document,
        _context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.inserted {
            return Err(CommandError::internal(
                "Takt wurde bereits in diese Sitzung eingefügt",
            ));
        }
        self.insert(document)
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if !self.inserted {
            return Err(CommandError::internal("Takt wurde nicht eingefügt"));
        }
        self.remove(document)
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if self.inserted {
            return Err(CommandError::internal("Takt ist bereits wieder eingefügt"));
        }
        self.insert(document)
    }
}
