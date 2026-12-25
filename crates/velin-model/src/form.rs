//! Globale Zeitspuren und Formverbindungen nach D01.

use crate::ObjectId;
use crate::anchor::TimeAnchor;

/// Fachliche Art einer globalen Zeitspur.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum TimeTrackKind {
    /// Tempozeichen.
    Tempo,
    /// Probenzeichen.
    Rehearsal,
    /// Eine bewusst benannte weitere Spur.
    Custom(String),
}

/// Eine geordnete globale Zeitspur.
///
/// Die Spur speichert ausschließlich stabile Verweise auf Zeichen des
/// Satzes. Die musikalische Semantik der Zeichen, etwa Tempoangaben oder
/// Probenzeichen, bleibt an einer Stelle im jeweiligen Zeichen gespeichert.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TimeTrack {
    id: ObjectId,
    /// Anzeigename der Spur.
    pub name: String,
    /// Art der Spur.
    pub kind: TimeTrackKind,
    /// Geordnete Zeichen-IDs; ihre Anker müssen auf derselben Spur aufsteigen.
    pub markers: Vec<ObjectId>,
}

impl TimeTrack {
    /// Erzeugt eine leere Zeitspur.
    #[must_use]
    pub fn new(id: ObjectId, name: impl Into<String>, kind: TimeTrackKind) -> Self {
        Self {
            id,
            name: name.into(),
            kind,
            markers: Vec::new(),
        }
    }

    /// Gibt die Identität der Spur zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Fachliche Art eines Formeintrags.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum FormLinkKind {
    /// Wiederholungsblock.
    Repeat,
    /// Voltenklammer zu einem Wiederholungsblock.
    Volta,
    /// Segno-Ziel.
    Segno,
    /// Coda-Ziel.
    Coda,
    /// Fine-Ziel.
    Fine,
    /// Sprung zur Coda.
    ToCoda,
    /// Sprung an den Satzanfang (D.C.).
    DaCapo,
    /// Sprung zum Segno (D.S.).
    DalSegno,
    /// Doppeltes Segno-Ziel.
    DoubleSegno,
    /// Doppelte Coda.
    DoubleCoda,
    /// Frei benanntes Ziel am Beginn eines Takts.
    Place,
    /// Sprung zu einem frei benannten Ziel, einmal je Vortrag.
    GoTo,
}

/// Punkt, an dem der Rückweg nach D.C. oder D.S. endet.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum JumpEnd {
    /// Bis zum Fine.
    Fine,
    /// Bis „Zur Coda“, danach weiter in der Coda.
    Coda,
}

/// Ein Formeintrag beziehungsweise eine Formverbindung.
///
/// Formeinträge tragen stabile Identitäten und Zeitanker. Die spätere
/// Formanalyse (W02) interpretiert Sprungbefehle, Volten und
/// Wiederholungsdurchläufe; der Datenmodellkern prüft nur Anker, Ziele und
/// zulässige Werte.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FormLink {
    id: ObjectId,
    /// Fachliche Art.
    pub kind: FormLinkKind,
    /// Beginn beziehungsweise Position des Eintrags.
    pub start: TimeAnchor,
    /// Optionales Ende für Wiederholungs- und Voltenbereiche.
    pub end: Option<TimeAnchor>,
    /// Optionales Ziel, etwa Segno, Coda oder Wiederholungsblock.
    pub target: Option<ObjectId>,
    /// Anzahl der Durchläufe eines Wiederholungsblocks.
    pub repeat_count: Option<u8>,
    /// Durchlaufnummern einer Volte.
    pub volta_numbers: Vec<u8>,
    /// Endpunkt des Rückwegs, nur bei D.C. und D.S.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<JumpEnd>,
    /// Name eines freien Ziels oder des Ziels, das ein Sprung sucht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Ob eine Klammer rechts schließt. Ohne Angabe bleibt nur die letzte offen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<bool>,
}

impl FormLink {
    /// Erzeugt einen Formeintrag ohne Ende, Ziel und Durchlaufangaben.
    #[must_use]
    pub fn new(id: ObjectId, kind: FormLinkKind, start: TimeAnchor) -> Self {
        Self {
            id,
            kind,
            start,
            end: None,
            target: None,
            repeat_count: None,
            volta_numbers: Vec::new(),
            until: None,
            name: None,
            closed: None,
        }
    }

    /// Gibt die Identität des Formeintrags zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}
