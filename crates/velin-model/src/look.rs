//! Von Hand gewähltes Aussehen einzelner Noten. Klang, Dauer und Lage im
//! Takt bleiben davon unberührt; die Vorgabe schreibt nichts in die Datei.
use crate::StrokeHead;

/// Hals eines Einsatzes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StemLook {
    /// Nach Lage und Stimme.
    #[default]
    Auto,
    /// Aufwärts.
    Up,
    /// Abwärts.
    Down,
    /// Ohne Hals, Fähnchen und Balken.
    None,
}

/// Verbindung eines kurzen Werts mit dem vorigen.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BeamLook {
    /// Nach der Taktart.
    #[default]
    Auto,
    /// Hier beginnt ein neuer Balken.
    Break,
    /// Nur der erste Balken läuft weiter.
    Inner,
    /// Der Balken läuft weiter, auch über Zählzeit und Pausen.
    Join,
    /// Eigenes Fähnchen.
    Alone,
}

/// Gefächerter Balken für ein Accelerando oder Ritardando.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FanLook {
    /// Gleich viele Balken.
    #[default]
    None,
    /// Wird zum Ende hin breiter.
    Spread,
    /// Läuft zum Ende hin zusammen.
    Close,
}

/// Darstellung als Schrägstrich statt mit Tonhöhe.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SlashLook {
    /// Gewöhnliche Noten.
    #[default]
    None,
    /// Mit Hals und Balken, der Rhythmus ist verbindlich.
    Rhythm,
    /// Ohne Hals, nur der Puls.
    Beat,
}

/// Versetzungszeichen eines Kopfs.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SignLook {
    /// Nach Tonart und Takt.
    #[default]
    Auto,
    /// Immer sichtbar.
    Show,
    /// Immer sichtbar und in Klammern.
    Bracket,
    /// Nie sichtbar.
    Hide,
}

/// Aussehen eines Einsatzes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct EventLook {
    /// Hals.
    #[serde(skip_serializing_if = "is_default")]
    pub stem: StemLook,
    /// Zusätzliche Halslänge in halben Linienabständen.
    #[serde(skip_serializing_if = "is_default")]
    pub longer: i8,
    /// Balken zum vorigen Wert.
    #[serde(skip_serializing_if = "is_default")]
    pub beam: BeamLook,
    /// Anstieg des Balkens in halben Linienabständen, sonst nach den Noten.
    #[serde(skip_serializing_if = "is_default")]
    pub tilt: Option<i8>,
    /// Fächer des Balkens.
    #[serde(skip_serializing_if = "is_default")]
    pub fan: FanLook,
    /// Zeile desselben Instruments, auf der die Köpfe stehen: −1 darüber,
    /// 1 darunter.
    #[serde(skip_serializing_if = "is_default")]
    pub staff: i8,
    /// Schrägstrich statt Tonhöhe.
    #[serde(skip_serializing_if = "is_default")]
    pub slash: SlashLook,
    /// Der Schrägstrich spielt den Akkord seines Symbols nicht mit, eine
    /// Stichnote klingt nicht.
    #[serde(skip_serializing_if = "is_default")]
    pub silent: bool,
    /// Nur in der Bearbeitung blass sichtbar, nicht in der Ausgabe.
    #[serde(skip_serializing_if = "is_default")]
    pub hidden: bool,
    /// Höhe einer Pause über ihrer üblichen Lage in Linienabständen.
    #[serde(skip_serializing_if = "is_default")]
    pub raise: i8,
    /// Stichnote: Köpfe, Hals und Balken oder die Pause sind klein.
    #[serde(skip_serializing_if = "is_default")]
    pub small: bool,
}

/// Aussehen eines Kopfs.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HeadLook {
    /// Form, ohne Angabe oval oder nach dem Schlagwerkset.
    #[serde(skip_serializing_if = "is_default")]
    pub shape: Option<StrokeHead>,
    /// Versetzungszeichen.
    #[serde(skip_serializing_if = "is_default")]
    pub sign: SignLook,
    /// Farbe als Rot, Grün und Blau.
    #[serde(skip_serializing_if = "is_default")]
    pub color: Option<[u8; 3]>,
    /// Auf der anderen Seite des Halses.
    #[serde(skip_serializing_if = "is_default")]
    pub flipped: bool,
    /// Nur dieser Kopf des Akkords ist klein.
    #[serde(skip_serializing_if = "is_default")]
    pub small: bool,
}

/// Ob ein Wert der Vorgabe entspricht und nicht geschrieben werden muss.
pub(crate) fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}
