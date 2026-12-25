//! # velin-midi
//!
//! **MIDI-Ein- und -Ausgabe**
//!
//! Verantwortung: Gerätewahl, MIDI-Nachrichten, Kanalzuteilung, Biegebereich, Eingabegruppierung und MIDI-Dateischnittstellen nach W09/X02.
//!
//! Grenzen: kein eigener Audiomixer. Eingaben werden über den Befehlskern wirksam. Bisher liegt hier das Lesen und Schreiben von Standard-MIDI-Dateien.

#![forbid(unsafe_code)]

mod karaoke;
pub use karaoke::{Song, Sung};

/// Ein Ereignis mit seiner Bedeutung.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Message {
    /// Kanal, Tonhöhe und Anschlag, null beendet den Ton.
    Note(u8, u8, u8),
    /// Kanal und Klangprogramm.
    Program(u8, u8),
    /// Kanal, Regler und Wert.
    Control(u8, u8, u8),
    /// Kanal und Tonhöhenbeugung von −8192 bis 8191.
    Bend(u8, i16),
    /// Mikrosekunden je Viertel.
    Tempo(u32),
    /// Zähler und Nenner.
    Meter(u8, u8),
    /// Quinten und Mollangabe.
    Key(i8, bool),
    /// Name der Spur.
    Name(String),
    /// Text und ob er gesungen wird, sonst ist es eine Bemerkung.
    Text(bool, String),
}
/// Ereignisse mit ihrer Zeit in Schritten seit Beginn.
pub type Track = Vec<(u64, Message)>;
/// Inhalt einer Standard-MIDI-Datei.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct File {
    /// Schritte je Viertel.
    pub division: u16,
    /// Spuren in Dateireihenfolge.
    pub tracks: Vec<Track>,
}

const BROKEN: &str = "Die MIDI-Datei ist beschädigt.";
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], &'static str> {
        let (own, rest) = self.0.split_at_checked(n).ok_or(BROKEN)?;
        self.0 = rest;
        Ok(own)
    }
    fn byte(&mut self) -> Result<u8, &'static str> {
        Ok(self.take(1)?[0])
    }
    fn number(&mut self, n: usize) -> Result<usize, &'static str> {
        let bytes = self.take(n)?.iter();
        Ok(bytes.fold(0, |all, b| all << 8 | usize::from(*b)))
    }
    fn variable(&mut self) -> Result<usize, &'static str> {
        let mut value = 0;
        for _ in 0..4 {
            let byte = self.byte()?;
            value = value << 7 | usize::from(byte & 127);
            if byte < 128 {
                return Ok(value);
            }
        }
        Err(BROKEN)
    }
}
fn readable(text: &[u8]) -> String {
    match std::str::from_utf8(text) {
        Ok(text) => text.into(),
        // Ältere Programme schreiben ISO 8859-1.
        Err(_) => text.iter().map(|b| char::from(*b)).collect(),
    }
}
fn track(data: &[u8]) -> Result<Track, &'static str> {
    let mut data = Reader(data);
    let mut track = Track::new();
    let (mut now, mut status) = (0_u64, 0_u8);
    while !data.0.is_empty() {
        now += data.variable()? as u64;
        let first = *data.0.first().ok_or(BROKEN)?;
        if first >= 128 {
            data.byte()?;
            // Nur Kanalnachrichten gelten für folgende Ereignisse weiter.
            if first < 0xF0 {
                status = first;
            }
        } else if status == 0 {
            return Err(BROKEN);
        }
        let kind = if first >= 0xF0 { first } else { status };
        let channel = kind & 15;
        let message = match kind {
            0xFF => {
                let name = data.byte()?;
                let size = data.variable()?;
                match (name, data.take(size)?) {
                    (0x2F, _) => break,
                    (0x01, text) => Some(Message::Text(false, readable(text))),
                    (0x05, text) => Some(Message::Text(true, readable(text))),
                    (0x03, text) => Some(Message::Name(readable(text))),
                    (0x51, &[a, b, c]) => Some(Message::Tempo(u32::from_be_bytes([0, a, b, c]))),
                    (0x58, &[count, unit, ..]) if count > 0 && unit < 7 => {
                        Some(Message::Meter(count, 1 << unit))
                    }
                    (0x59, &[fifths, minor]) => {
                        Some(Message::Key(i8::from_be_bytes([fifths]), minor == 1))
                    }
                    _ => None,
                }
            }
            0xF0..=0xFE => {
                let size = data.variable()?;
                data.take(size)?;
                None
            }
            _ => {
                let one = data.byte()? & 127;
                match kind >> 4 {
                    8 => {
                        data.byte()?;
                        Some(Message::Note(channel, one, 0))
                    }
                    9 => Some(Message::Note(channel, one, data.byte()? & 127)),
                    11 => Some(Message::Control(channel, one, data.byte()? & 127)),
                    12 => Some(Message::Program(channel, one)),
                    13 => None,
                    14 => {
                        let high = data.byte()? & 127;
                        let value = i16::from(high) << 7 | i16::from(one);
                        Some(Message::Bend(channel, value - 8192))
                    }
                    _ => {
                        data.byte()?;
                        None
                    }
                }
            }
        };
        track.extend(message.map(|m| (now, m)));
    }
    Ok(track)
}
impl File {
    /// Liest eine Datei vom Typ 0 oder 1.
    ///
    /// # Errors
    ///
    /// Liefert eine Beschreibung bei beschädigten oder fremden Dateien.
    pub fn read(bytes: &[u8]) -> Result<Self, &'static str> {
        let mut data = Reader(bytes);
        if data.take(4) != Ok(b"MThd") {
            return Err("Das ist keine MIDI-Datei.");
        }
        let size = data.number(4)?;
        let mut head = Reader(data.take(size)?);
        if head.number(2)? > 1 {
            return Err("Unabhängige MIDI-Muster vom Typ 2 werden nicht unterstützt.");
        }
        let count = head.number(2)?;
        let division = u16::try_from(head.number(2)?).map_err(|_| BROKEN)?;
        if division == 0 || division >= 0x8000 {
            return Err("MIDI-Dateien mit Filmzeit werden nicht unterstützt.");
        }
        let mut tracks = Vec::new();
        while tracks.len() < count {
            let kind = data.take(4)?;
            let size = data.number(4)?;
            let own = data.take(size)?;
            if kind == b"MTrk" {
                tracks.push(track(own)?);
            }
        }
        Ok(Self { division, tracks })
    }
    /// Schreibt eine Datei vom Typ 1.
    #[must_use]
    pub fn write(&self) -> Vec<u8> {
        let mut out = b"MThd\0\0\0\x06\0\x01".to_vec();
        out.extend(
            u16::try_from(self.tracks.len())
                .unwrap_or(u16::MAX)
                .to_be_bytes(),
        );
        out.extend(self.division.to_be_bytes());
        for track in &self.tracks {
            let mut own = Vec::new();
            let mut now = 0;
            for (time, message) in track {
                variable(&mut own, time.saturating_sub(now));
                now = now.max(*time);
                match message {
                    Message::Note(channel, pitch, velocity) => {
                        own.extend([0x90 | channel, *pitch, *velocity]);
                    }
                    Message::Program(channel, program) => own.extend([0xC0 | channel, *program]),
                    Message::Control(channel, control, value) => {
                        own.extend([0xB0 | channel, *control, *value]);
                    }
                    Message::Bend(channel, value) => {
                        let value = (value + 8192).clamp(0, 16383) as u16;
                        own.extend([0xE0 | channel, value as u8 & 127, (value >> 7) as u8]);
                    }
                    Message::Tempo(tempo) => {
                        own.extend([0xFF, 0x51, 3]);
                        own.extend(&tempo.min(&0xFF_FFFF).to_be_bytes()[1..]);
                    }
                    Message::Meter(count, unit) => {
                        let unit = u8::try_from(unit.max(&1).ilog2()).unwrap_or(2);
                        own.extend([0xFF, 0x58, 4, *count, unit, 24, 8]);
                    }
                    Message::Key(fifths, minor) => {
                        own.extend([0xFF, 0x59, 2, fifths.to_be_bytes()[0], u8::from(*minor)]);
                    }
                    Message::Name(name) | Message::Text(_, name) => {
                        let kind = match message {
                            Message::Text(sung, _) => 1 + 4 * u8::from(*sung),
                            _ => 3,
                        };
                        own.extend([0xFF, kind]);
                        variable(&mut own, name.len() as u64);
                        own.extend(name.as_bytes());
                    }
                }
            }
            own.extend([0, 0xFF, 0x2F, 0]);
            out.extend(b"MTrk");
            out.extend(u32::try_from(own.len()).unwrap_or(u32::MAX).to_be_bytes());
            out.append(&mut own);
        }
        out
    }
}
fn variable(out: &mut Vec<u8>, value: u64) {
    for shift in (1..5).rev() {
        if value >> (7 * shift) > 0 {
            out.push((value >> (7 * shift)) as u8 & 127 | 128);
        }
    }
    out.push(value as u8 & 127);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_survive_a_round_trip() {
        let file = File {
            division: 960,
            tracks: vec![
                vec![
                    (0, Message::Tempo(500_000)),
                    (0, Message::Meter(6, 8)),
                    (0, Message::Key(-3, true)),
                    (3_000_000, Message::Tempo(416_667)),
                ],
                vec![
                    (0, Message::Name("Flöte".into())),
                    (0, Message::Text(true, "Licht".into())),
                    (0, Message::Text(false, "Notiz".into())),
                    (0, Message::Program(3, 73)),
                    (0, Message::Control(3, 10, 64)),
                    (127, Message::Note(3, 60, 80)),
                    (128, Message::Note(3, 60, 0)),
                    (16_384, Message::Note(3, 61, 1)),
                ],
            ],
        };
        assert_eq!(File::read(&file.write()), Ok(file));
    }
    /// Laufender Status, Systemdaten und eine fremde Spur.
    #[test]
    fn compact_files_are_understood() {
        let mut bytes = b"MThd\0\0\0\x06\0\0\0\x01\0\x60XFIH\0\0\0\x01zMTrk\0\0\0\x15".to_vec();
        bytes.extend([0, 0x90, 60, 64, 48, 62, 64, 0, 0xF0, 2, 1, 0xF7]);
        bytes.extend([48, 60, 0, 0, 62, 0, 0, 0xFF, 0x2F, 0]);
        let size = bytes.len() - 31;
        bytes[30] = u8::try_from(size).unwrap();
        let file = File::read(&bytes).unwrap();
        let notes: Vec<_> = file.tracks[0].iter().map(|e| e.0).collect();
        assert_eq!(notes, [0, 48, 96, 96]);
    }
    #[test]
    fn damaged_files_are_refused() {
        let good = File {
            division: 96,
            tracks: vec![vec![
                (0, Message::Note(0, 60, 64)),
                (96, Message::Note(0, 60, 0)),
            ]],
        }
        .write();
        for end in 0..good.len() - 4 {
            assert!(File::read(&good[..end]).is_err(), "{end}");
        }
    }
}
