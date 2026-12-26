//! Ereignisse, Akkorde, Notenköpfe, Pausen und Vorschläge.

use crate::ObjectId;
use crate::error::ModelError;
use crate::look::{EventLook, HeadLook};
use crate::mark::PlaybackMode;
use crate::pitch::{Accidental, SoundingPitch, Transposition, WrittenPitch};
use crate::rhythm::{Dots, NoteValue};
use crate::structure::VoiceNumber;
use velin_time::Rational64;

/// Ein optionales Saiten- und Bundfeld eines Notenkopfes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StringFret {
    /// Saite 1 bis 16.
    pub string: u8,
    /// Bundposition, 0 für die leere Saite.
    pub fret: u8,
}

/// Art einer Pause.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum RestKind {
    /// Reguläre Pause mit notiertem Wert.
    Normal,
    /// Zentrierte Ganztaktpause.
    WholeMeasure,
    /// Ausgeblendete Pause.
    Hidden,
    /// Manuell geformte Pause.
    Manual,
}

/// Die Nutzdaten einer Pause.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rest {
    /// Art der Pause.
    pub kind: RestKind,
}

/// Nutzdaten eines Ereignisses.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum EventKind {
    /// Ein Akkord aus mindestens einem Notenkopf.
    Chord {
        /// Die geordneten Notenköpfe.
        heads: Vec<NoteHead>,
    },
    /// Eine Pause.
    Rest(Rest),
}

/// Ausführungswerte eines Ereignisses nach D01/W06.
///
/// Nicht gesetzte Werte bedeuten „original“. Die Werte werden für die
/// Wiedergabe exakt gehalten; Zeitversatz und klingende Dauer sind nicht
/// Teil der musikalischen Zeit und verändern weder Einsatz noch Dauer in der
/// Partitur.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EventExecution {
    /// Ausdrücklicher absoluter Anschlagswert 0 bis 127.
    pub absolute_velocity: Option<u8>,
    /// Ausdrücklicher Versatz zum dynamischen Grundwert, −127 bis +127.
    pub velocity_offset: Option<i16>,
    /// Zeitversatz der Wiedergabe in Millisekunden, −500 bis +500.
    pub time_offset_milliseconds: Option<Rational64>,
    /// Klingende Dauer in Prozent, 1 bis 400; 100 ist original.
    pub sounding_duration_percent: Option<Rational64>,
    /// Feinabstimmung der Wiedergabe in Cent, −1200 bis +1200.
    pub fine_tuning_cents: Option<Rational64>,
}

/// Ein Notenkopf.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct NoteHead {
    id: ObjectId,
    /// Die ID des Akkords oder der Vorschlagsnote, zu der der Kopf gehört.
    pub chord_id: ObjectId,
    /// Geschriebene Tonhöhe mit Stammstufe, Oktave und Alteration.
    pub written: WrittenPitch,
    /// Klingende Tonhöhe einschließlich Feinstimmung.
    pub sounding: SoundingPitch,
    /// Optionales dargestelltes Versetzungszeichen.
    pub accidental: Option<Accidental>,
    /// Optionale Saite und Bundposition.
    pub string_fret: Option<StringFret>,
    /// Optionale Schlag-ID für Schlagwerk.
    pub percussion_id: Option<ObjectId>,
    /// Von Hand gewähltes Aussehen.
    #[serde(default, skip_serializing_if = "crate::look::is_default")]
    pub look: HeadLook,
    /// Stabile Erstellungsreihenfolge.
    #[serde(with = "crate::serde_u64")]
    pub creation_order: u64,
}

impl NoteHead {
    /// Erzeugt einen Notenkopf.
    #[must_use]
    pub const fn new(
        id: ObjectId,
        chord_id: ObjectId,
        written: WrittenPitch,
        sounding: SoundingPitch,
        creation_order: u64,
    ) -> Self {
        Self {
            id,
            chord_id,
            written,
            sounding,
            accidental: None,
            string_fret: None,
            percussion_id: None,
            look: HeadLook {
                shape: None,
                sign: crate::SignLook::Auto,
                color: None,
                flipped: false,
                small: false,
            },
            creation_order,
        }
    }

    /// Erzeugt einen Notenkopf, dessen klingende Höhe aus der geschriebenen
    /// Höhe und einer Transposition berechnet wird.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::Time`] bei Überlauf der rationalen Umrechnung.
    pub fn from_written(
        id: ObjectId,
        chord_id: ObjectId,
        written: WrittenPitch,
        transposition: Transposition,
        fine_millicents: i32,
        creation_order: u64,
    ) -> Result<Self, ModelError> {
        let sounding = transposition.sound(written, fine_millicents)?;
        Ok(Self::new(id, chord_id, written, sounding, creation_order))
    }

    /// Gibt die Identität des Kopfes zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Ein Noten- oder Pausenereignis.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Event {
    id: ObjectId,
    /// Die logische Quellzeile.
    pub staff_id: ObjectId,
    /// Der referenzierte Takt.
    pub measure_id: ObjectId,
    /// Der Einsatz relativ zum Taktbeginn in ganzen Noten.
    pub offset: Rational64,
    /// Die Stimme 1 bis 4.
    pub voice: VoiceNumber,
    /// Der Grundwert.
    pub base_value: NoteValue,
    /// Die Punktierung.
    pub dots: Dots,
    /// Die geordneten Teilungs-IDs von außen nach innen.
    pub tuplet_ids: Vec<ObjectId>,
    /// Akkord oder Pause.
    pub kind: EventKind,
    /// Optionale Vorschlagsgruppen vor oder nach dem Ereignis.
    pub grace: Vec<GraceGroup>,
    /// Wiedergabemodus.
    pub playback: PlaybackMode,
    /// Ausführungswerte.
    pub execution: EventExecution,
    /// Von Hand gewähltes Aussehen.
    #[serde(default, skip_serializing_if = "crate::look::is_default")]
    pub look: EventLook,
    /// Stabile Erstellungsreihenfolge.
    #[serde(with = "crate::serde_u64")]
    pub creation_order: u64,
}

/// Eingabedaten für ein neues Ereignis.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EventSpec {
    /// Die Identität des Ereignisses.
    pub id: ObjectId,
    /// Die logische Quellzeile.
    pub staff_id: ObjectId,
    /// Der Takt.
    pub measure_id: ObjectId,
    /// Der Einsatz relativ zum Taktbeginn.
    pub offset: Rational64,
    /// Die Stimme.
    pub voice: VoiceNumber,
    /// Der Grundwert.
    pub base_value: NoteValue,
    /// Die Punktierung.
    pub dots: Dots,
    /// Akkord oder Pause.
    pub kind: EventKind,
    /// Stabile Erstellungsreihenfolge.
    #[serde(with = "crate::serde_u64")]
    pub creation_order: u64,
}

impl Event {
    /// Erzeugt ein Ereignis aus seinen Kerndaten.
    ///
    /// Teilungs-IDs, Vorschläge, Wiedergabe und Ausführungswerte starten leer
    /// beziehungsweise mit ihren Standardwerten.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::EmptyChord`] bei einem Akkord ohne Kopf und
    /// [`ModelError::InvalidEventContent`], wenn ein Kopf eine andere
    /// Akkord-ID trägt.
    pub fn new(spec: EventSpec) -> Result<Self, ModelError> {
        if let EventKind::Chord { heads } = &spec.kind {
            if heads.is_empty() {
                return Err(ModelError::EmptyChord);
            }
            if heads.iter().any(|head| head.chord_id != spec.id) {
                return Err(ModelError::InvalidEventContent);
            }
        }
        Ok(Self {
            id: spec.id,
            staff_id: spec.staff_id,
            measure_id: spec.measure_id,
            offset: spec.offset,
            voice: spec.voice,
            base_value: spec.base_value,
            dots: spec.dots,
            tuplet_ids: Vec::new(),
            kind: spec.kind,
            grace: Vec::new(),
            playback: PlaybackMode::Auto,
            execution: EventExecution::default(),
            look: EventLook::default(),
            creation_order: spec.creation_order,
        })
    }

    /// Gibt die Identität des Ereignisses zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Ein Notenereignis mit derselben Einsatz- und Dauerregel wie ein Akkord.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GraceNote {
    id: ObjectId,
    /// Grundwert für die Zeichnung; er verbraucht keine metrische Dauer.
    pub base_value: NoteValue,
    /// Punktierung für die Zeichnung.
    pub dots: Dots,
    /// Die Köpfe der Vorschlagsnote; jeder Kopf referenziert diese ID.
    pub heads: Vec<NoteHead>,
    /// Stabile Erstellungsreihenfolge.
    #[serde(with = "crate::serde_u64")]
    pub creation_order: u64,
}

impl GraceNote {
    /// Erzeugt eine Vorschlagsnote.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::EmptyChord`] ohne Kopf und
    /// [`ModelError::InvalidEventContent`], wenn ein Kopf nicht auf diese
    /// Vorschlagsnote zeigt.
    pub fn new(
        id: ObjectId,
        base_value: NoteValue,
        dots: Dots,
        heads: Vec<NoteHead>,
        creation_order: u64,
    ) -> Result<Self, ModelError> {
        if heads.is_empty() {
            return Err(ModelError::EmptyChord);
        }
        if heads.iter().any(|head| head.chord_id != id) {
            return Err(ModelError::InvalidEventContent);
        }
        Ok(Self {
            id,
            base_value,
            dots,
            heads,
            creation_order,
        })
    }

    /// Gibt die Identität der Vorschlagsnote zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Lage einer Vorschlagsgruppe relativ zum Hauptakkord.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum GracePlacement {
    /// Vor dem Hauptakkord.
    Before,
    /// Nach dem Hauptakkord.
    After,
}

/// Eine Vorschlagsgruppe.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct GraceGroup {
    id: ObjectId,
    /// Lage vor oder nach dem Hauptakkord.
    pub placement: GracePlacement,
    /// Geordnete Vorschlagsnoten.
    pub notes: Vec<GraceNote>,
    /// Durchgestrichen und damit kurz vor dem Schlag.
    #[serde(default)]
    pub slashed: bool,
}

impl GraceGroup {
    /// Erzeugt eine leere Vorschlagsgruppe.
    #[must_use]
    pub const fn new(id: ObjectId, placement: GracePlacement) -> Self {
        Self {
            id,
            placement,
            notes: Vec::new(),
            slashed: matches!(placement, GracePlacement::Before),
        }
    }

    /// Gibt die Identität der Gruppe zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}
