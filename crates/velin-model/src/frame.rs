//! Rahmen neben der Musik: freier Raum, Textblöcke und Bilder.
use crate::ObjectId;

/// Wo ein Rahmen Platz belegt.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameKind {
    /// Feste Höhe über einem System.
    #[default]
    Above,
    /// Feste Breite vor einem Takt.
    Beside,
    /// Über einem System, so hoch wie sein Text.
    Text,
    /// Über einem System, zeigt jedes Griffbild des Stücks einmal.
    Grips,
}
/// Ausrichtung eines Texts in seinem Rahmen.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameAlign {
    /// Am linken Rand.
    Left,
    /// Jede Zeile für sich mittig.
    #[default]
    Center,
    /// Am rechten Rand.
    Right,
    /// Linksbündige Zeilen, die als Spalte in der Mitte stehen.
    Column,
}
/// Bild in einem Rahmen. Die Höhe folgt aus dem Seitenverhältnis.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FramePicture {
    /// Eingebettete Bilddatei.
    pub resource: ObjectId,
    /// Breite in Hundertsteln eines Linienabstands.
    pub width: i32,
}
/// Ein Rahmen vor einem Takt oder nach dem Ende der Musik.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Frame {
    id: ObjectId,
    /// Art des belegten Raums.
    pub kind: FrameKind,
    /// Takt, vor dem der Rahmen steht. Ohne Takt folgt er dem Ende.
    pub measure: Option<ObjectId>,
    /// Höhe oder Breite in Hundertsteln eines Linienabstands.
    pub size: i32,
    /// Text mit Auszeichnungen, Zeilen durch Umbrüche getrennt.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// Ausrichtung des Texts und des Bilds.
    #[serde(default)]
    pub align: FrameAlign,
    /// Schriftgröße in Prozent.
    pub scale: u16,
    /// Bild unter dem Text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<FramePicture>,
}
impl Frame {
    /// Leerer Rahmen.
    #[must_use]
    pub const fn new(id: ObjectId, kind: FrameKind, measure: Option<ObjectId>, size: i32) -> Self {
        Self {
            id,
            kind,
            measure,
            size,
            text: String::new(),
            align: FrameAlign::Center,
            scale: 100,
            picture: None,
        }
    }
    /// Gibt die Identität des Rahmens zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}
