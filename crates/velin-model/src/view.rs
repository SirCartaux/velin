//! Sichten und Stimmenauszüge als verknüpfte Darstellungen.

use crate::ObjectId;
use crate::error::ModelError;
use crate::layout::{Paper, ViewBreak, ViewPositionOverride};
use crate::structure::VoiceNumber;
use crate::style::StyleSetting;

/// Eine Maske der vier Stimmen einer Zeile.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "u8")]
pub struct VoiceMask(u8);

impl TryFrom<u8> for VoiceMask {
    type Error = ModelError;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl VoiceMask {
    /// Alle vier Stimmen.
    pub const ALL: Self = Self(0b1111);

    /// Erzeugt eine Maske aus vier Stimmenbits.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidVoiceMask`] bei leerer Maske oder Bits
    /// außerhalb der vier Stimmen.
    pub fn new(bits: u8) -> Result<Self, ModelError> {
        if bits == 0 || bits & !0b1111 != 0 {
            return Err(ModelError::InvalidVoiceMask(bits));
        }
        Ok(Self(bits))
    }

    /// Gibt die Bitmaske zurück.
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Gibt zurück, ob eine Stimme enthalten ist.
    #[must_use]
    pub const fn contains(self, voice: VoiceNumber) -> bool {
        self.0 & (1_u8 << (voice.get() - 1)) != 0
    }

    /// Erzeugt eine Maske mit genau einer Stimme.
    #[must_use]
    pub const fn only(voice: VoiceNumber) -> Self {
        Self(1_u8 << (voice.get() - 1))
    }
}

impl Default for VoiceMask {
    fn default() -> Self {
        Self::ALL
    }
}

/// Art einer Sicht.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ViewKind {
    /// Masteransicht des Dokuments.
    Master,
    /// Auszug, etwa eine Stimme oder Instrumentengruppe.
    Excerpt,
}

/// Anzeige der Tonhöhen in einer Sicht.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum PitchDisplay {
    /// Klingende Tonhöhe.
    Sounding,
    /// Geschriebene Tonhöhe.
    Written,
}

/// Eine Zeile samt Stimmmaske innerhalb einer Sichtquelle.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ViewStaff {
    /// Die referenzierte Zeile.
    pub staff_id: ObjectId,
    /// Die sichtbaren Stimmen dieser Zeile.
    pub voices: VoiceMask,
}

/// Eine Quelle einer Sicht.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ViewSource {
    /// Der referenzierte Satz.
    pub score_id: ObjectId,
    /// Geordnete Zeilen mit ihren Stimm-Masken.
    pub staves: Vec<ViewStaff>,
}

impl ViewSource {
    /// Erzeugt eine Sichtquelle mit leerer Zeilenliste.
    #[must_use]
    pub fn new(score_id: ObjectId) -> Self {
        Self {
            score_id,
            staves: Vec::new(),
        }
    }
}

/// Eine verknüpfte Sicht auf einen oder mehrere Sätze.
///
/// Die Sicht enthält keine Musik. Sie speichert Quellen, Zeilenreihenfolge und
/// Stimmmasen; die musikalischen IDs bleiben dieselben wie im Quellant.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ScoreView {
    id: ObjectId,
    /// Name der Sicht.
    pub name: String,
    /// Masteransicht oder Auszug.
    pub kind: ViewKind,
    /// Geordnete Quellen.
    pub sources: Vec<ViewSource>,
    /// Anzeige der Tonhöhen.
    pub pitch_display: PitchDisplay,
    /// Papierformat der Sicht.
    pub paper: Paper,
    /// Optionale Stilbasis der Sicht.
    pub style_base: Option<ObjectId>,
    /// Lokale Stilabweichungen der Sicht.
    pub style_overrides: Vec<StyleSetting>,
    /// Lokale Umbrüche der Sicht.
    pub local_breaks: Vec<ViewBreak>,
    /// Lokale Positionsabweichungen der Sicht.
    pub position_overrides: Vec<ViewPositionOverride>,
    /// Ausgeschlossene Objekt-IDs.
    pub excluded: Vec<ObjectId>,
    /// Von Hand versetzte Teile der Seite, etwa Titel oder Schlüssel.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub placements: Vec<Placement>,
}

/// Versatz eines gezeichneten Teils gegenüber seiner gesetzten Lage.
///
/// Titel, Schlüssel und Taktzahlen sind keine eigenen Objekte. Ihr Name setzt
/// sich deshalb aus der Art und den Kennungen zusammen, an denen sie hängen.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Placement {
    /// Name des Teils, etwa `title` oder `clef/<Zeile>/<Takt>`.
    pub part: String,
    /// Versatz nach rechts in Hundertsteln eines Linienabstands.
    pub x: i32,
    /// Versatz nach unten in Hundertsteln eines Linienabstands.
    pub y: i32,
    /// Größe in Prozent, sofern sie von der üblichen abweicht.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u16>,
}

impl Placement {
    /// Versatz in üblicher Größe.
    #[must_use]
    pub const fn new(part: String, x: i32, y: i32) -> Self {
        Self {
            part,
            x,
            y,
            size: None,
        }
    }
}

impl ScoreView {
    /// Erzeugt eine leere Sicht.
    #[must_use]
    pub fn new(
        id: ObjectId,
        name: impl Into<String>,
        kind: ViewKind,
        pitch_display: PitchDisplay,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            kind,
            sources: Vec::new(),
            pitch_display,
            paper: Paper::default(),
            style_base: None,
            style_overrides: Vec::new(),
            local_breaks: Vec::new(),
            position_overrides: Vec::new(),
            excluded: Vec::new(),
            placements: Vec::new(),
        }
    }

    /// Gibt die Identität der Sicht zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}
