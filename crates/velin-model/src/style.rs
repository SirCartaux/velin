//! Stile und lokale Stilabweichungen nach D01.

use crate::ObjectId;
use velin_time::Rational64;

/// Ein typisierter Stilwert.
///
/// Die konkrete Semantik eines Schlüssels hängt vom Stilfeld des
/// jeweiligen Fachbereichs ab. Der Datenmodellkern hält die Werte verlustfrei
/// und ohne Gleitkommazahlen fest.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum StyleValue {
    /// Ein Schalter.
    Boolean(bool),
    /// Ein exakter rationaler Zahlenwert, etwa in sp oder Millimetern.
    Number(Rational64),
    /// Ein freier Text, etwa ein Farbwert oder eine Schriftfamilie.
    Text(String),
}

/// Eine gesetzte Stileigenschaft.
///
/// Das Fehlen eines Schlüssels bedeutet „vom Stil übernehmen“; ein
/// vorhandener Eintrag ist ein eigener Wert. Eine lokale Abweichung wird
/// durch Entfernen des Eintrags zurückgesetzt.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StyleSetting {
    /// Stabiler Schlüssel des Stilfelds.
    pub key: String,
    /// Gesetzter Wert.
    pub value: StyleValue,
}

impl StyleSetting {
    /// Erzeugt eine gesetzte Stileigenschaft.
    #[must_use]
    pub fn new(key: impl Into<String>, value: StyleValue) -> Self {
        Self {
            key: key.into(),
            value,
        }
    }
}

/// Ein benannter Stil mit optionaler Basis und gesetzten Feldern.
///
/// Die Auflösung von Basis, Vererbung und fachlichen Stilfeldern erfolgt in
/// den Satz- und Oberflächenetappen. Der Kern prüft Identitäten, Schlüssel
/// und die azyklische Basisbeziehung.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Style {
    id: ObjectId,
    /// Name des Stils.
    pub name: String,
    /// Optionale Basis, von der nicht gesetzte Felder übernommen werden.
    pub base: Option<ObjectId>,
    /// Gesetzte Felder dieses Stils.
    pub settings: Vec<StyleSetting>,
}

impl Style {
    /// Erzeugt einen Stil ohne Basis und ohne gesetzte Felder.
    #[must_use]
    pub fn new(id: ObjectId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            base: None,
            settings: Vec::new(),
        }
    }

    /// Gibt die Identität des Stils zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}
