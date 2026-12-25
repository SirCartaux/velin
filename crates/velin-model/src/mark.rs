//! Zeichen, Anker, Linien und Wiedergabemodus.

use crate::ObjectId;
use crate::anchor::TimeAnchor;
use crate::error::ModelError;
use crate::structure::VoiceNumber;
use crate::style::StyleSetting;
use velin_time::Rational64;

/// Art der Verankerung eines Zeichens nach N01.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum MarkAnchorKind {
    /// Einzelkopf.
    Head,
    /// Ereignis (Akkord oder Pause).
    Event,
    /// Zwei Köpfe.
    TwoHeads,
    /// Bereich zweier Ereignisse.
    EventRange,
    /// Musikalische Position.
    Position,
    /// Zeitspanne.
    TimeSpan,
}

/// Fachlicher Typ eines Zeichens.
///
/// Die Notation setzt die Typen in späteren Etappen detailliert um. Der
/// Datenmodellkern unterscheidet bereits die Ankerklassen und die
/// Grundkategorien, damit Zeitanker, Bindungen und Linien stabil gehalten
/// werden können.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum MarkKind {
    /// Haltebogen zwischen Köpfen.
    Tie,
    /// Phrasierungsbogen zwischen Ereignissen.
    Slur,
    /// Glissando zwischen Köpfen.
    Glissando,
    /// Hammer-on zwischen Köpfen.
    HammerOn,
    /// Zweinotentremolo zwischen Ereignissen.
    TwoNoteTremolo,
    /// Gebrochener Akkord, vom obersten bis zum untersten beteiligten Ereignis.
    Arpeggio,
    /// Artikulation oder Spieltechnik an einem Ereignis, benannt im Text.
    Articulation,
    /// Verzierung an einem Ereignis, benannt im Text.
    Ornament,
    /// Tremolo an einem Ereignis.
    Tremolo,
    /// Liedsilbe an einem Ereignis.
    Lyric,
    /// Fingersatz an einem Kopf.
    Fingering,
    /// Dynamikzeichen an einer Position.
    Dynamic,
    /// Tempozeichen an einer Position.
    Tempo,
    /// Spielanweisung an einer Position, über der Zeile.
    Text,
    /// Ausdruckstext wie dolce, auf der Linie der Dynamik.
    Expression,
    /// Probenzeichen an einer Position.
    RehearsalMark,
    /// Akkordsymbol an einer Position.
    ChordSymbol,
    /// Harfenpedal an einer Position.
    HarpPedal,
    /// Griffbild, Bünde je Saite im Text.
    Fretboard,
    /// Fermate an einer Position.
    Fermata,
    /// Atem- oder Zäsurzeichen an einem Ereignis.
    Breath,
    /// Pedallinie.
    Pedal,
    /// Oktavierungslinie.
    OctaveLine,
    /// Techniklinie.
    TechniqueLine,
    /// Gabel (Crescendo/Decrescendo).
    Hairpin,
    /// Allmähliche Tempoänderung mit Linie.
    TempoLine,
    /// Teilt eine Mehrtaktpause im Auszug eines Instruments.
    RestBreak,
    /// Wiederholt die Takte davor. Die Zahl nennt ein, zwei oder vier Takte.
    BarRepeat,
    /// Haltebogen aus dem Stammteil in den ersten Ton einer späteren Klammer.
    TieIn,
    /// Zeichen der Musikschrift an einem Ereignis, benannt im Text.
    Symbol,
    /// Klammer um einen ganzen Akkord.
    Enclosure,
    /// Hand für einen Schlag, R oder L.
    Sticking,
    /// Finger der Zupfhand an einem Kopf.
    Pluck,
    /// Nummer der Saite an einem Kopf.
    StringNumber,
    /// Stufen- oder Funktionsbezeichnung unter dem Instrument.
    Analysis,
    /// Ziffern eines Generalbasses unter der Zeile.
    Figures,
    /// Flageolett an einem Kopf, `natural` oder `artificial`.
    Harmonic,
    /// Gezogene Saite an einem Kopf, Verlauf und Cent im Text.
    Bend,
    /// Bewegung des Tremolohebels an einem Ereignis.
    Dive,
    /// Bild an einem Ereignis: Kennung der Bilddatei und Breite im Text.
    Picture,
}

impl MarkKind {
    /// Gibt die von diesem Zeichentyp geforderte Ankerklasse zurück.
    #[must_use]
    pub const fn anchor_kind(self) -> MarkAnchorKind {
        match self {
            Self::Fingering
            | Self::TieIn
            | Self::Pluck
            | Self::StringNumber
            | Self::Harmonic
            | Self::Bend => MarkAnchorKind::Head,
            Self::Articulation
            | Self::Ornament
            | Self::Tremolo
            | Self::Lyric
            | Self::Breath
            | Self::Symbol
            | Self::Picture
            | Self::Dive
            | Self::Enclosure
            | Self::Sticking => MarkAnchorKind::Event,
            Self::Tie | Self::Glissando | Self::HammerOn => MarkAnchorKind::TwoHeads,
            Self::Slur | Self::TwoNoteTremolo | Self::Arpeggio => MarkAnchorKind::EventRange,
            Self::Dynamic
            | Self::Tempo
            | Self::Text
            | Self::Expression
            | Self::RehearsalMark
            | Self::ChordSymbol
            | Self::HarpPedal
            | Self::Fretboard
            | Self::Fermata
            | Self::RestBreak
            | Self::BarRepeat
            | Self::Analysis
            | Self::Figures => MarkAnchorKind::Position,
            Self::Pedal
            | Self::OctaveLine
            | Self::TechniqueLine
            | Self::Hairpin
            | Self::TempoLine => MarkAnchorKind::TimeSpan,
        }
    }

    /// Gibt zurück, ob der Zeichentyp eine Linie mit Geometrieangaben ist.
    #[must_use]
    pub const fn is_line(self) -> bool {
        matches!(
            self,
            Self::Pedal | Self::OctaveLine | Self::TechniqueLine | Self::Hairpin | Self::TempoLine
        )
    }
}

/// Der typgerechte Anker eines Zeichens.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum MarkAnchor {
    /// Ein einzelner Kopf.
    Head {
        /// Der Kopf.
        head_id: ObjectId,
    },
    /// Ein Ereignis (Akkord oder Pause).
    Event {
        /// Das Ereignis.
        event_id: ObjectId,
    },
    /// Zwei Köpfe, etwa bei einem Haltebogen.
    TwoHeads {
        /// Erster Kopf.
        first: ObjectId,
        /// Zweiter Kopf.
        second: ObjectId,
    },
    /// Zwei Ereignisse; der zweite Anker bezeichnet das letzte eingeschlossene
    /// Ereignis.
    EventRange {
        /// Erstes Ereignis.
        first: ObjectId,
        /// Letztes eingeschlossenes Ereignis.
        last: ObjectId,
    },
    /// Ein musikalischer Zeitpunkt.
    Position {
        /// Der Zeitanker.
        time: TimeAnchor,
    },
    /// Eine Zeitspanne.
    TimeSpan {
        /// Linker Anker.
        start: TimeAnchor,
        /// Rechter Anker.
        end: TimeAnchor,
    },
}

impl MarkAnchor {
    /// Gibt die Ankerklasse zurück.
    #[must_use]
    pub const fn kind(self) -> MarkAnchorKind {
        match self {
            Self::Head { .. } => MarkAnchorKind::Head,
            Self::Event { .. } => MarkAnchorKind::Event,
            Self::TwoHeads { .. } => MarkAnchorKind::TwoHeads,
            Self::EventRange { .. } => MarkAnchorKind::EventRange,
            Self::Position { .. } => MarkAnchorKind::Position,
            Self::TimeSpan { .. } => MarkAnchorKind::TimeSpan,
        }
    }
}

/// Geltungsbereich eines Zeichens.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum MarkScope {
    /// Werk- oder satzweiter Standard.
    Default,
    /// Auf ein Instrument begrenzt.
    Instrument {
        /// Das Instrument.
        instrument_id: ObjectId,
    },
    /// Auf eine Notenzeile begrenzt.
    Staff {
        /// Die Notenzeile.
        staff_id: ObjectId,
    },
    /// Auf eine Stimme einer Notenzeile begrenzt.
    Voice {
        /// Die Notenzeile.
        staff_id: ObjectId,
        /// Die Stimme.
        voice: VoiceNumber,
    },
}

/// Wiedergabemodus eines Zeichens oder Ereignisses.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum PlaybackMode {
    /// Automatische Ableitung aus der Semantik.
    Auto,
    /// Ausdrücklich einschalten.
    On,
    /// Ausdrücklich ausschalten.
    Off,
}

/// Typisierte Parameter eines Zeichens.
///
/// Das vollständige Parameterverzeichnis nach N/W wird in den
/// Notation- und Oberflächenetappen ausgebaut. Der Datenmodellkern hält die
/// Parameter an der richtigen Stelle und in stabiler Form.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum MarkParameters {
    /// Keine Parameter.
    #[default]
    None,
    /// Freier Text.
    Text(String),
    /// Ein numerischer Parameter.
    Numeric(i64),
    /// Eine gesungene Silbe.
    Lyric(Syllable),
}

/// Silbe unter einer Note.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Syllable {
    /// Strophe ab 1.
    pub verse: u8,
    /// Gedruckter Text.
    pub text: String,
    /// Das Wort geht mit einem Trennstrich weiter.
    pub hyphen: bool,
    /// Die Silbe wird über folgende Töne gehalten.
    pub extend: bool,
}

/// Endsymbol einer Linie.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum LineEnd {
    /// Offenes Ende.
    Open,
    /// Haken.
    Hook,
    /// Pfeil.
    Arrow,
    /// Kreis.
    Circle,
}

/// Verlauf einer Linie.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum LineTrajectory {
    /// Gerader Verlauf.
    Straight,
    /// Gekrümmter Verlauf.
    Curved,
}

/// Optionaler Zwischenpunkt einer Linie.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LinePoint {
    /// Relative Zeitposition als rationaler Anteil.
    pub time: Rational64,
    /// Höhe in sp.
    pub height_sp: Rational64,
}

/// Geometrische Angaben einer Linie.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LineData {
    /// Linkes Endsymbol.
    pub left_end: LineEnd,
    /// Rechtes Endsymbol.
    pub right_end: LineEnd,
    /// Verlauf der Linie.
    pub trajectory: LineTrajectory,
    /// Optionale Zwischenpunkte.
    pub points: Vec<LinePoint>,
}

impl Default for LineData {
    fn default() -> Self {
        Self {
            left_end: LineEnd::Open,
            right_end: LineEnd::Open,
            trajectory: LineTrajectory::Straight,
            points: Vec::new(),
        }
    }
}

/// Ein Zeichen oder eine Linie im Satz.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    id: ObjectId,
    /// Fachlicher Typ.
    pub kind: MarkKind,
    /// Typgerechter Anker.
    pub anchor: MarkAnchor,
    /// Geltungsbereich.
    pub scope: MarkScope,
    /// Sichtbarkeit im Druck.
    pub visible: bool,
    /// Wiedergabemodus.
    pub playback: PlaybackMode,
    /// Optionale Stilreferenz.
    pub style_ref: Option<ObjectId>,
    /// Lokale Abweichungen vom Stil.
    pub style_overrides: Vec<StyleSetting>,
    /// Typisierte Parameter.
    pub parameters: MarkParameters,
    /// Liniengeometrie für Linienzeichen.
    pub line: Option<LineData>,
    /// Stabile Erstellungsreihenfolge.
    #[serde(with = "crate::serde_u64")]
    pub creation_order: u64,
}

impl Mark {
    /// Erzeugt ein Zeichen mit sichtbarem Druck und automatischer Wiedergabe.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidMarkAnchor`], wenn die Ankerklasse nicht
    /// zum Zeichentyp passt.
    pub fn new(
        id: ObjectId,
        kind: MarkKind,
        anchor: MarkAnchor,
        creation_order: u64,
    ) -> Result<Self, ModelError> {
        if kind.anchor_kind() != anchor.kind() {
            return Err(ModelError::InvalidMarkAnchor);
        }
        Ok(Self {
            id,
            kind,
            anchor,
            scope: MarkScope::Default,
            visible: true,
            playback: PlaybackMode::Auto,
            style_ref: None,
            style_overrides: Vec::new(),
            parameters: MarkParameters::None,
            line: kind.is_line().then(LineData::default),
            creation_order,
        })
    }

    /// Gibt die Identität des Zeichens zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}
