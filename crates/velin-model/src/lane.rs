use crate::{Event, Staff, StaffMeasure, VoiceNumber};
use serde::{Deserialize, Serialize};

/// Eine Stimme einer Notenzeile, beide ab null gezählt.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Lane {
    /// Notenzeile des Instruments.
    pub staff: usize,
    /// Stimme 0 bis 3.
    #[serde(default)]
    pub voice: usize,
}
impl From<usize> for Lane {
    /// Erste Stimme einer Zeile.
    fn from(staff: usize) -> Self {
        Self { staff, voice: 0 }
    }
}
impl Lane {
    /// Anzahl der Stimmen je Zeile.
    pub const VOICES: usize = 4;

    /// Stimme als Nummer des Modells.
    ///
    /// # Errors
    ///
    /// Liefert einen Hinweis außerhalb von 0 bis 3.
    pub fn number(self) -> Result<VoiceNumber, &'static str> {
        u8::try_from(self.voice + 1)
            .ok()
            .and_then(|n| VoiceNumber::new(n).ok())
            .ok_or("Es gibt die Stimmen 1 bis 4.")
    }
    /// Einsätze dieser Stimme in einem Takt der Zeile.
    ///
    /// # Errors
    ///
    /// Liefert einen Hinweis bei unbekannter Stimme.
    pub fn events(self, measure: &StaffMeasure) -> Result<&Vec<Event>, &'static str> {
        let events = measure.voices.voices.get(self.voice);
        events.ok_or("Es gibt die Stimmen 1 bis 4.")
    }
    /// Einsätze dieser Stimme in einem Takt.
    ///
    /// # Errors
    ///
    /// Liefert einen Hinweis bei unbekanntem Takt oder unbekannter Stimme.
    pub fn at(self, staff: &Staff, bar: usize) -> Result<&Vec<Event>, &'static str> {
        self.events(staff.measures.get(bar).ok_or("Der Takt fehlt.")?)
    }
}
