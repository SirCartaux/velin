//! Papier, lokale Umbrüche und Positionsabweichungen von Sichten.

use crate::ObjectId;
use crate::anchor::TimeAnchor;
use velin_time::Rational64;

/// Papierformat einer Sicht.
///
/// Die Maße sind exakte Millimeterwerte. Ausrichtung und Seitenaufteilung
/// folgen aus Breite und Höhe; die vollständigen Satzregeln stehen in L01–L04.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Paper {
    /// Bezeichnung des Papierformats.
    pub name: String,
    /// Breite in Millimetern.
    pub width_mm: Rational64,
    /// Höhe in Millimetern.
    pub height_mm: Rational64,
}

impl Paper {
    /// Erzeugt ein Papierformat.
    #[must_use]
    pub fn new(name: impl Into<String>, width_mm: Rational64, height_mm: Rational64) -> Self {
        Self {
            name: name.into(),
            width_mm,
            height_mm,
        }
    }
}

impl Default for Paper {
    fn default() -> Self {
        Self {
            name: "A4".to_owned(),
            width_mm: Rational64::new(210, 1).expect("210 Millimeter sind darstellbar"),
            height_mm: Rational64::new(297, 1).expect("297 Millimeter sind darstellbar"),
        }
    }
}

/// Art eines lokalen Umbruchs.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ViewBreakKind {
    /// Zeilenumbruch.
    Line,
    /// Seitenumbruch.
    Page,
    /// Kein Umbruch: Der Takt bleibt beim vorherigen.
    Keep,
}

/// Ein lokaler Umbruch einer Sicht.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ViewBreak {
    id: ObjectId,
    /// Position, an der der Umbruch erfolgt.
    pub anchor: TimeAnchor,
    /// Art des Umbruchs.
    pub kind: ViewBreakKind,
}

impl ViewBreak {
    /// Erzeugt einen lokalen Umbruch.
    #[must_use]
    pub const fn new(id: ObjectId, anchor: TimeAnchor, kind: ViewBreakKind) -> Self {
        Self { id, anchor, kind }
    }

    /// Gibt die Identität des Umbruchs zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Eine lokale Positionsabweichung eines Objekts in einer Sicht.
///
/// Die Werte sind Versätze gegenüber der automatisch ermittelten Position in
/// Notenlinienabständen (sp). Nur gesetzte Abweichungen werden gespeichert.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ViewPositionOverride {
    /// Betroffenes Objekt.
    pub object_id: ObjectId,
    /// Horizontaler Versatz in sp.
    pub offset_x_sp: Rational64,
    /// Vertikaler Versatz in sp.
    pub offset_y_sp: Rational64,
}

impl ViewPositionOverride {
    /// Erzeugt eine Positionsabweichung.
    #[must_use]
    pub const fn new(
        object_id: ObjectId,
        offset_x_sp: Rational64,
        offset_y_sp: Rational64,
    ) -> Self {
        Self {
            object_id,
            offset_x_sp,
            offset_y_sp,
        }
    }
}
