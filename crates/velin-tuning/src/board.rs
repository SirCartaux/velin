//! Griffbrett eines Instruments: leere Saiten, Bünde und Flageoletts.
use crate::places;
use velin_model::{Instrument, NoteHead, Score, Strings};

/// Saiten eines Instruments, eigene oder die üblichen seines Profils.
#[must_use]
pub fn strings(part: &Instrument) -> Option<Strings> {
    let usual = || usual(&part.profile_id);
    part.strings.clone().or_else(usual)
}
/// Übliche Saiten eines Profils.
#[must_use]
pub fn usual(id: &str) -> Option<Strings> {
    let open = velin_instruments::strings(id);
    (!open.is_empty()).then(|| Strings {
        open: open.to_vec(),
        frets: 24,
        capo: 0,
        fixed: false,
    })
}
/// Griffbrett in einem Takt mit dem Bund, ab dem gezählt wird.
#[derive(Clone, Debug)]
pub struct Board {
    /// Leere Saiten, ab dem gezählten Anfang.
    pub open: Vec<u8>,
    /// Bünde ab dort.
    pub frets: u8,
    /// Vom Kapodaster verdeckte Bünde, die mitgezählt werden.
    pub covered: u8,
}
impl Board {
    #[must_use]
    pub fn new(own: &Strings) -> Self {
        let from = if own.fixed { 0 } else { own.capo };
        Self {
            open: own.open.iter().map(|o| o + from).collect(),
            frets: own.frets.saturating_sub(from),
            covered: own.capo - from,
        }
    }
    /// Griffbrett einer Zeile in einem Takt, nach einem Instrumentenwechsel
    /// das des neuen Instruments.
    #[must_use]
    pub fn at(score: &Score, line: usize, bar: usize) -> Option<Self> {
        let part = score.instrument_at(line)?;
        let own = match score.change_at(part, bar) {
            Some(change) => usual(&change.profile_id),
            None => strings(part),
        };
        own.as_ref().map(Self::new)
    }
    /// Saite ab 0 und Bund je Kopf.
    #[must_use]
    pub fn places(&self, heads: &[NoteHead]) -> Vec<Option<(usize, u8)>> {
        let notes = heads.iter().map(|h| {
            let own = h.string_fret.map(|s| usize::from(s.string) - 1);
            (midi(h).unwrap_or(u8::MAX), own)
        });
        places(&self.open, self.frets, &notes.collect::<Vec<_>>())
    }
    /// Halbtöne, die ein natürliches Flageolett über dem gegriffenen Ton
    /// dieses Bunds klingt.
    #[must_use]
    pub fn natural(&self, fret: u8) -> Option<u8> {
        let fret = fret.checked_sub(self.covered)?;
        // Teilton über der leeren Saite.
        let sound = match fret {
            12 | 24 => fret,
            7 | 19 => 19,
            5 => 24,
            4 | 9 | 16 => 28,
            3 => 31,
            _ => return None,
        };
        Some(sound - fret)
    }
}
/// Klingende Höhe eines Kopfs als MIDI-Nummer.
#[must_use]
pub fn midi(head: &NoteHead) -> Option<u8> {
    let own = head.sounding.semitones();
    u8::try_from(own.numerator().div_euclid(own.denominator())).ok()
}
