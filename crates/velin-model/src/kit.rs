//! Schlagwerksets: jeder Schlag mit Klang, Platz, Kopfform, Stimme und
//! Auslösern. Die Reihenfolge der Schläge ist zugleich die der Pads.
use crate::{NoteHead, ObjectId, PitchStep, SoundingPitch, VoiceNumber, WrittenPitch};
use std::collections::HashSet;
use velin_time::Rational64;

fn whole(key: u8) -> Rational64 {
    Rational64::new(i64::from(key), 1).unwrap_or(Rational64::ZERO)
}

/// Form eines Notenkopfs im Schlagwerk.
#[derive(
    Clone, Copy, Debug, Default, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum StrokeHead {
    /// Gewöhnlicher Kopf.
    #[default]
    Oval,
    /// Kreuz.
    Cross,
    /// Kreuz im Kreis.
    Circled,
    /// Raute.
    Diamond,
    /// Dreieck.
    Triangle,
    /// Schrägstrich.
    Slash,
    /// Raute oder Quadrat der weißen Mensuralnotation.
    Mensural,
    /// Kein sichtbarer Kopf.
    Empty,
}

/// Richtung der Hälse eines Schlags.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StrokeStem {
    /// Nach Lage und Stimme wie bei anderen Noten.
    Auto,
    /// Immer aufwärts.
    #[default]
    Up,
    /// Immer abwärts.
    Down,
}

/// Ein Schlag des Sets.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stroke {
    id: ObjectId,
    /// Name in der Oberfläche.
    pub name: String,
    /// Klang nach der Schlagzeugbelegung von General MIDI.
    pub key: u8,
    /// Taste oder Pad eines MIDI-Geräts, das diesen Schlag auslöst.
    pub trigger: Option<u8>,
    /// Buchstabe der Rechnertastatur.
    pub letter: Option<char>,
    /// Platz im System: oberste Linie 0, jeder halbe Abstand abwärts +1.
    pub position: i8,
    /// Kopfform.
    pub head: StrokeHead,
    /// Stimme bei der Eingabe.
    pub voice: VoiceNumber,
    /// Halsrichtung.
    pub stem: StrokeStem,
    /// Schläge derselben Gruppe dämpfen einander, 0 klingt frei aus.
    pub damping: u8,
    /// Bleibt in Noten stehen, hat aber kein Pad.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

impl Stroke {
    /// Erzeugt einen Schlag, den die Taste seines Klangs auslöst.
    #[must_use]
    pub fn new(id: ObjectId, name: impl Into<String>, key: u8, position: i8) -> Self {
        Self {
            id,
            name: name.into(),
            key,
            trigger: Some(key),
            letter: None,
            position,
            head: StrokeHead::Oval,
            voice: VoiceNumber::ONE,
            stem: StrokeStem::Up,
            damping: 0,
            hidden: false,
        }
    }
    /// Gibt die dauerhafte Kennung zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
    /// Stufe, die im Violinschlüssel auf diesem Platz steht, C4 ist 0.
    #[must_use]
    pub const fn height(&self) -> i8 {
        10 - self.position
    }
    /// Macht einen Kopf zu diesem Schlag.
    pub fn apply(&self, head: &mut NoteHead) {
        const STEPS: [PitchStep; 7] = [
            PitchStep::C,
            PitchStep::D,
            PitchStep::E,
            PitchStep::F,
            PitchStep::G,
            PitchStep::A,
            PitchStep::B,
        ];
        let height = self.height();
        let step = STEPS[usize::from(height.rem_euclid(7).unsigned_abs())];
        let octave = 4 + height.div_euclid(7);
        head.written = WrittenPitch::new(step, octave, Rational64::ZERO);
        head.sounding = SoundingPitch::new(whole(self.key), 0);
        head.accidental = None;
        head.percussion_id = Some(self.id);
    }
}

/// Überträgt den Schlag eines kopierten Kopfs in das Set seines Ziels.
///
/// # Errors
///
/// Liefert einen Hinweis, wenn Schläge und Töne sich mischen würden oder das
/// Set den Schlag nicht kennt.
pub fn rebind(copy: &mut NoteHead, from: &NoteHead, to: Option<&Kit>) -> Result<(), &'static str> {
    match (from.percussion_id, to) {
        (None, None) => Ok(()),
        (Some(_), Some(kit)) => {
            let own = kit.matching(from);
            own.ok_or("Diesen Schlag gibt es im Set nicht.")?
                .apply(copy);
            Ok(())
        }
        (None, Some(_)) => Err("Eine Schlagzeugzeile nimmt nur Schläge auf."),
        (Some(_), None) => Err("Schläge gehören in eine Schlagzeugzeile."),
    }
}

/// Ein Schlagwerkset mit der Anordnung seiner Pads.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Kit {
    /// Schläge in der Reihenfolge der Pads.
    pub strokes: Vec<Stroke>,
    /// Pads je Reihe.
    pub columns: u8,
}

impl Kit {
    /// Höchste Anzahl der Schläge.
    pub const MOST: usize = 64;

    /// Schlag nach seiner Kennung.
    #[must_use]
    pub fn stroke(&self, id: ObjectId) -> Option<&Stroke> {
        self.strokes.iter().find(|s| s.id == id)
    }
    /// Schlag eines Kopfs, nach seiner Kennung oder sonst nach dem Klang.
    #[must_use]
    pub fn matching(&self, head: &NoteHead) -> Option<&Stroke> {
        let known = head.percussion_id.and_then(|id| self.stroke(id));
        known.or_else(|| {
            let sound = head.sounding.semitones();
            self.strokes.iter().find(|s| sound == whole(s.key))
        })
    }
    /// Prüft Umfang, Werte und eindeutige Auslöser.
    ///
    /// # Errors
    ///
    /// Liefert einen Hinweis auf die erste unzulässige Angabe.
    pub fn check(&self) -> Result<(), &'static str> {
        if self.strokes.is_empty() || self.strokes.len() > Self::MOST {
            return Err("Ein Set hat 1 bis 64 Schläge.");
        }
        if !(1..=16).contains(&self.columns) {
            return Err("Eine Reihe hat 1 bis 16 Pads.");
        }
        let (mut ids, mut keys, mut letters) = (HashSet::new(), HashSet::new(), HashSet::new());
        for stroke in &self.strokes {
            let name = stroke.name.trim();
            if name.is_empty() || name.chars().count() > 40 || name.chars().any(char::is_control) {
                return Err("Ein Schlag heißt mit 1 bis 40 Zeichen.");
            }
            if stroke.key > 127 || stroke.trigger.is_some_and(|t| t > 127) {
                return Err("Klang und Taste liegen zwischen 0 und 127.");
            }
            if !(-8..=16).contains(&stroke.position) {
                return Err("Der Platz liegt zwischen −8 und 16.");
            }
            if !ids.insert(stroke.id) {
                return Err("Ein Schlag steht doppelt im Set.");
            }
            if stroke.trigger.is_some_and(|t| !keys.insert(t)) {
                return Err("Eine MIDI-Taste löst zwei Schläge aus.");
            }
            if let Some(letter) = stroke.letter {
                if !letter.is_ascii_uppercase() || letter == 'N' {
                    return Err("Als Taste gehen A bis Z außer N.");
                }
                if !letters.insert(letter) {
                    return Err("Eine Taste löst zwei Schläge aus.");
                }
            }
        }
        Ok(())
    }
}
