//! Guitar Pro 1 bis 5: GTP, GP3, GP4 und GP5.
use super::bytes::{Bytes, latin};
use super::song::{Bar, Beat, Bend, Jump, Lane, Line, Note, Part, Song, Value};

type Read<T> = Result<T, String>;
const DYNAMICS: [&str; 8] = ["ppp", "pp", "p", "mp", "mf", "f", "ff", "fff"];

pub(super) fn is(data: &[u8]) -> bool {
    let head = latin(data.get(1..31).unwrap_or(&[]));
    head.starts_with("FICHIER GUITAR") || head.starts_with("CLIPBOARD GUITAR")
}
struct Channel {
    program: i32,
}
struct Reader<'a> {
    data: Bytes<'a>,
    /// Fassung in Hundertsteln, etwa 510.
    version: u16,
    song: Song,
    channels: Vec<Channel>,
    /// Letzter Bund jeder Saite einer Stimme, für gebundene Töne.
    held: Vec<[u8; 8]>,
    tempo: f64,
}
pub(super) fn read(data: &[u8]) -> Read<Song> {
    let mut bytes = Bytes::new(data);
    let head = bytes.field(30)?;
    let number = head.rsplit(['v', 'V', 'L']).next().unwrap_or("");
    let number: String = number
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let version = number.parse::<f64>().ok();
    let version = version.ok_or("Die Fassung dieser Guitar-Pro-Datei ist unbekannt.")?;
    let version = (version * 100.).round() as u16;
    let mut own = Reader {
        data: bytes,
        version,
        song: Song::default(),
        channels: Vec::new(),
        held: Vec::new(),
        tempo: 120.,
    };
    match version {
        100..300 => own.early()?,
        300..600 => own.later()?,
        _ => return Err("Diese Fassung von Guitar Pro kennt Vélin nicht.".into()),
    }
    Ok(own.song)
}
fn value(code: i8, dotted: bool, ratio: (u8, u8)) -> Value {
    Value {
        base: (code + 2).clamp(-1, 8),
        dots: u8::from(dotted),
        ratio,
    }
}
const fn ratio(count: i32) -> (u8, u8) {
    match count {
        3 => (3, 2),
        5..=7 => (count as u8, 4),
        9..=15 => (count as u8, 8),
        17..=31 => (count as u8, 16),
        _ => (1, 1),
    }
}
/// Form eines Bendings aus Punkten in Hundertsteln eines Ganztons.
pub(super) fn bend(points: &[(f64, f64)], bar: bool) -> Option<(Bend, f64)> {
    let first = points.first()?.1;
    let last = points.last()?.1;
    let far = points.iter().map(|p| p.1.abs()).fold(0., f64::max);
    if far < 0.01 {
        return None;
    }
    let far = far.min(12.);
    let shape = match (bar, first.abs() > 0.01, last.abs() > 0.01) {
        (true, _, false) => Bend::Dive,
        (true, ..) => Bend::Sink,
        (false, false, false) => Bend::Return,
        (false, false, true) => Bend::Up,
        (false, true, false) => Bend::Fall,
        (false, true, true) if (first - last).abs() < 0.01 => Bend::Held,
        (false, true, true) if first > last => Bend::Fall,
        (false, true, true) => Bend::Up,
    };
    Some((shape, far))
}

impl Reader<'_> {
    /// Länge samt Längenbyte in vier Bytes, dann das Längenbyte und der Text.
    fn text(&mut self) -> Read<String> {
        let whole = self.data.count(1 << 20)?;
        let long = usize::from(self.data.u8()?);
        // Ohne Feldbreite gilt allein das Längenbyte.
        let own = self.data.take(if whole > 1 { whole - 1 } else { long })?;
        Ok(latin(&own[..long.min(own.len())]))
    }
    /// Dasselbe mit der Länge in einem Byte.
    fn sized(&mut self) -> Read<String> {
        let whole = usize::from(self.data.u8()?);
        if whole == 0 {
            return Ok(String::new());
        }
        let long = usize::from(self.data.u8()?);
        let own = self.data.take(whole - 1)?;
        Ok(latin(&own[..long.min(own.len())]))
    }
    /// Notiz mit Zeilen im selben Feld.
    fn lines(&mut self) -> Read<()> {
        for _ in 0..self.data.count(10_000)? {
            self.text()?;
        }
        Ok(())
    }
    fn part(&mut self, strings: Vec<u8>) -> &mut Part {
        self.held.push([0; 8]);
        self.song.parts.push(Part {
            strings,
            ..Part::default()
        });
        self.song.parts.last_mut().expect("eben angefügt")
    }
    fn dress(part: &mut Part, program: i32) {
        part.program = u8::try_from(program).ok().filter(|p| *p < 128);
        let bass = part.strings.iter().max().is_some_and(|k| *k <= 50);
        let plucked = part
            .program
            .is_none_or(|p| (24..40).contains(&p) || (104..108).contains(&p));
        part.sounds = if plucked { -12 } else { 0 };
        part.clefs = vec![if bass { ('F', 4, 0) } else { ('G', 2, 0) }];
    }

    // ---- Guitar Pro 1 und 2 ----
    fn early(&mut self) -> Read<()> {
        self.song.title = self.sized()?;
        self.song.composer = self.sized()?;
        self.sized()?;
        self.tempo = f64::from(self.data.i32()?.clamp(1, 1000));
        let swing = self.data.i32()? == 1;
        let full = self.version > 102;
        let key = if full {
            self.data.i32()?.clamp(-7, 7) as i8
        } else {
            0
        };
        let tracks = if full { 8 } else { 1 };
        for _ in 0..tracks {
            let count = if self.version > 101 {
                self.data.count(12)?
            } else {
                6
            };
            let mut strings = Vec::new();
            for _ in 0..count {
                strings.push(self.data.i32()?.clamp(0, 127) as u8);
            }
            self.part(strings);
        }
        let bars = self.data.count(5000)?;
        for track in 0..tracks {
            let program = self.data.i32()?;
            if full {
                self.data.i32()?;
                let name = self.sized()?;
                self.data.skip(1 + 16)?;
                let capo = self.data.i32()?;
                self.song.parts[track].name = name;
                self.song.parts[track].capo = capo.clamp(0, 12) as u8;
            }
            Self::dress(&mut self.song.parts[track], program);
        }
        if full {
            self.data.skip(10)?;
        }
        let mut taken = 0_u16;
        for bar in 0..bars {
            let meter = (self.data.u8()?.max(1), self.data.u8()?.max(1));
            self.data.skip(6)?;
            let mut beats = Vec::new();
            for _ in 0..tracks {
                self.data.skip(2)?;
                let count = self.data.u8()?;
                beats.push(if count > 127 { 0 } else { count });
                self.data.skip(9)?;
            }
            self.data.skip(2)?;
            let flags = self.data.u8()?;
            let mut own = Bar {
                meter,
                key,
                open: flags & 1 != 0,
                ..Bar::default()
            };
            if own.open {
                taken = 0;
            }
            if flags & 2 != 0 {
                own.close = self.data.u8()?.saturating_add(1);
            }
            if flags & 4 != 0 {
                // Genannt ist die letzte Nummer, alle freien davor gelten mit.
                let last = u32::from(self.data.u8()?.min(8));
                own.ending = ((1_u16 << last) - 1) & !taken;
                taken |= own.ending;
            }
            if bar == 0 {
                own.tempo
                    .push((0., self.tempo, feel(u8::from(swing)).into()));
            }
            self.song.bars.push(own);
            for (track, count) in beats.into_iter().enumerate() {
                let mut lane = Lane::default();
                for _ in 0..count {
                    let at = lane.beats.iter().map(|b| b.value.quarters()).sum();
                    let before = self.last(track, &lane);
                    let beat = self.early_beat(track, at, before)?;
                    lane.beats.push(beat);
                }
                self.song.parts[track].bars.push(vec![lane]);
            }
        }
        // Unbenutzte Spuren füllen die Datei nur auf.
        let used = |p: &Part| {
            let mut beats = p.bars.iter().flatten().flat_map(|l| &l.beats);
            beats.any(|b| !b.notes.is_empty())
        };
        if self.song.parts.iter().any(used) {
            self.song.parts.retain(used);
        }
        Ok(())
    }
    /// Letzter Einsatz einer Stimme.
    fn last(&self, track: usize, lane: &Lane) -> Vec<Note> {
        let own = lane.beats.last();
        let bars = self.song.parts[track].bars.iter().rev().flatten();
        let own = own.or_else(|| bars.flat_map(|l| l.beats.last()).next());
        own.map_or_else(Vec::new, |b| b.notes.clone())
    }
    fn early_beat(&mut self, track: usize, at: f64, before: Vec<Note>) -> Read<Beat> {
        self.data.i32()?;
        let code = self.data.i8()?;
        let flags = self.data.u8()?;
        let mut beat = Beat::default();
        if self.version >= 200 {
            let more = self.data.u8()?;
            if more & 2 != 0 {
                let mix = self.data.u8()?;
                if mix & 0x20 != 0 {
                    let tempo = f64::from(self.data.i32()?);
                    self.data.u8()?;
                    self.speed(at, tempo, "");
                }
                for bit in [0x10, 8, 4, 2] {
                    if mix & bit != 0 {
                        self.data.skip(2)?;
                    }
                }
                if mix & 1 != 0 {
                    self.data.u8()?;
                }
            }
            if more & 1 != 0 {
                let way = self.data.u8()?;
                self.data.u8()?;
                beat.rolled = Some(way != 1);
            }
        }
        let third = flags & 0x20 != 0;
        if third {
            self.data.u8()?;
        }
        beat.value = value(code, flags & 0x10 != 0, if third { (3, 2) } else { (1, 1) });
        let mut all = Note::default();
        if flags & 4 != 0 {
            match self.data.u8()? {
                1 | 2 => all.shake = true,
                3 => all.bend = self.early_bend(true)?,
                own @ 5..=7 => beat.text = ["T", "S", "P"][usize::from(own - 5)].into(),
                8 | 9 => all.signs.push("harmonic"),
                _ => {}
            }
        }
        if flags & 2 != 0 {
            if self.version > 103 {
                beat.chord = self.data.short()?;
                self.data.skip(1)?;
                if self.data.i32()? < 12 {
                    self.data.skip(32)?;
                }
                if self.data.i32()? != 0 {
                    for _ in 0..6 {
                        beat.grip.push(self.data.i32()?.clamp(-1, 36) as i8);
                    }
                }
            } else {
                beat.chord = self.sized()?;
            }
        }
        if flags & 1 != 0 {
            beat.text = self.data.short()?;
        }
        if flags & 0x40 != 0 {
            beat.notes = before
                .into_iter()
                .map(|n| Note {
                    key: n.key,
                    place: n.place,
                    tied: true,
                    ..Note::default()
                })
                .collect();
        } else if flags & 8 == 0 {
            let strings = self.data.u8()?;
            let effects = self.data.u8()?;
            let graces = if self.version >= 200 {
                self.data.u8()?
            } else {
                0
            };
            let count = self.song.parts[track].strings.len();
            for bit in (0..6).rev() {
                if strings >> bit & 1 != 0 {
                    let fret = self.data.u8()?;
                    let mut note = all.clone();
                    if self.version >= 200 {
                        let own = usize::from(self.data.u8()?);
                        if let Some(own) = DYNAMICS.get(own.wrapping_sub(1)) {
                            beat.dynamic = own;
                        }
                    }
                    if effects >> bit & 1 != 0 {
                        match self.data.u8()? {
                            1 | 2 => note.hammer = true,
                            3 | 4 => note.slide = true,
                            5 | 6 => note.bend = self.early_bend(false)?,
                            _ => {}
                        }
                    }
                    note.dead = fret >= 100;
                    let fret = if fret < 100 { fret } else { 0 };
                    if let Some(string) = count.checked_sub(bit) {
                        self.place(track, &mut note, string as u8, fret);
                        beat.notes.push(note);
                    }
                }
                if graces >> bit & 1 != 0 {
                    self.data.skip(3)?;
                    self.song.lost.add("Vorschläge");
                }
            }
        }
        Ok(beat)
    }
    fn early_bend(&mut self, bar: bool) -> Read<Option<(Bend, f64)>> {
        self.data.skip(6)?;
        let far = (f64::from(self.data.u8()?) / 8. - 26.).max(1.);
        self.data.skip(1)?;
        let shape = if bar { Bend::Dive } else { Bend::Up };
        Ok(Some((shape, far.min(12.))))
    }

    // ---- Guitar Pro 3 bis 5 ----
    fn speed(&mut self, at: f64, tempo: f64, text: &str) {
        if (self.tempo - tempo).abs() < 0.01 && text.is_empty() || !(1.0..=1000.).contains(&tempo) {
            return;
        }
        self.tempo = tempo;
        let now = self.now();
        let Some(bar) = self.song.bars.get_mut(now) else {
            return;
        };
        bar.tempo.push((at, tempo, text.to_owned()));
    }
    /// Takt, der gerade gelesen wird.
    fn now(&self) -> usize {
        let parts = self.song.parts.iter().map(|p| p.bars.len());
        parts.min().unwrap_or(0)
    }
    fn place(&mut self, track: usize, note: &mut Note, string: u8, fret: u8) {
        let part = &self.song.parts[track];
        let open = part.strings.get(usize::from(string).wrapping_sub(1));
        note.key = if part.drums {
            fret
        } else {
            let own = u16::from(*open.unwrap_or(&40)) + u16::from(fret) + u16::from(part.capo);
            own.min(127) as u8
        };
        if !part.drums {
            note.place = Some((string, fret));
        }
        if let Some(own) = self.held[track].get_mut(usize::from(string)) {
            *own = fret;
        }
    }
    fn later(&mut self) -> Read<()> {
        let five = self.version >= 500;
        let title = self.text()?;
        let subtitle = self.text()?;
        let artist = self.text()?;
        let album = self.text()?;
        let words = self.text()?;
        let music = if five { self.text()? } else { String::new() };
        let rights = self.text()?;
        self.text()?;
        self.text()?;
        self.lines()?;
        let song = &mut self.song;
        song.title = title;
        song.subtitle = if subtitle.is_empty() { album } else { subtitle };
        song.composer = [music, artist, words.clone()]
            .into_iter()
            .find(|t| !t.trim().is_empty())
            .unwrap_or_default();
        song.lyricist = if song.composer == words {
            String::new()
        } else {
            words
        };
        song.rights = rights;
        let mut swing = 0;
        if !five {
            swing = self.data.u8()?;
        }
        let mut verses = Vec::new();
        let mut sung = 0;
        if self.version >= 400 {
            sung = self.data.i32()?;
            for _ in 0..5 {
                let from = self.data.i32()?;
                let long = self.data.count(1 << 20)?;
                verses.push((from, latin(self.data.take(long)?)));
            }
        }
        let mut tempo_name = String::new();
        if five {
            if self.version > 500 {
                self.data.skip(19)?;
            }
            self.data.skip(30)?;
            for _ in 0..10 {
                self.text()?;
            }
            tempo_name = self.text()?;
        }
        self.tempo = f64::from(self.data.i32()?.clamp(1, 1000));
        if self.version > 500 {
            self.data.skip(1)?;
        }
        let key = if five {
            let key = self.data.i8()?;
            self.data.skip(4)?;
            i32::from(key)
        } else {
            let key = self.data.i32()?;
            if self.version >= 400 {
                self.data.skip(1)?;
            }
            key
        };
        for _ in 0..64 {
            let program = self.data.i32()?;
            self.data.skip(8)?;
            self.channels.push(Channel { program });
        }
        let mut signs = [-1_i32; 19];
        if five {
            for own in &mut signs {
                *own = i32::from(self.data.u16()?.cast_signed());
            }
            self.data.skip(4)?;
        }
        let bars = self.data.count(5000)?;
        let tracks = self.data.count(256)?;
        self.headers(bars, key.clamp(-7, 7) as i8, swing)?;
        self.signs(&signs);
        if let Some(first) = self.song.bars.first_mut() {
            let feel = feel(swing);
            let text = if tempo_name.is_empty() {
                feel.into()
            } else {
                tempo_name
            };
            first.tempo.insert(0, (0., self.tempo, text));
        }
        for track in 0..tracks {
            self.track(track)?;
        }
        if five {
            self.data.skip(if self.version == 500 { 2 } else { 1 })?;
        }
        for bar in 0..bars {
            for track in 0..tracks {
                let mut lanes = Vec::new();
                for voice in 0..if five { 2 } else { 1 } {
                    let count = self.data.count(1000)?;
                    let mut lane = Lane::default();
                    let mut at = 0.;
                    for _ in 0..count {
                        let (beat, empty) = self.beat(track, bar, at)?;
                        if voice > 0 && empty {
                            // Leere Plätze der zweiten Stimme zählen nur Zeit.
                            lane.beats.push(Beat {
                                blank: true,
                                ..beat
                            });
                        } else {
                            lane.beats.push(beat);
                        }
                        at += lane.beats.last().map_or(0., |b| b.value.quarters());
                    }
                    let played = lane.beats.iter().any(|b| !b.notes.is_empty() || !b.blank);
                    if voice == 0 || played {
                        lanes.push(lane);
                    }
                }
                // Ganz am Ende fehlt dieses Byte manchmal.
                if five && self.data.left() > 0 {
                    self.data.skip(1)?;
                }
                self.song.parts[track].bars.push(lanes);
            }
        }
        if let Some(part) = usize::try_from(sung - 1).ok()
            && let Some(part) = self.song.parts.get_mut(part)
        {
            for (verse, (from, text)) in verses.iter().enumerate() {
                sing(part, verse, usize::try_from(from - 1).unwrap_or(0), text);
            }
        }
        Ok(())
    }
    fn headers(&mut self, bars: usize, key: i8, swing: u8) -> Read<()> {
        let five = self.version >= 500;
        let mut now = Bar {
            key,
            ..Bar::default()
        };
        let mut feels = swing;
        let mut taken = 0_u16;
        for index in 0..bars {
            if five && index > 0 {
                self.data.skip(1)?;
            }
            let flags = self.data.u8()?;
            let mut own = Bar {
                meter: now.meter,
                key: now.key,
                minor: now.minor,
                open: flags & 4 != 0,
                line: (flags & 0x80 != 0).then_some(Line::Double),
                ..Bar::default()
            };
            if flags & 1 != 0 {
                own.meter.0 = self.data.u8()?.max(1);
            }
            if flags & 2 != 0 {
                own.meter.1 = self.data.u8()?.max(1);
            }
            if own.open {
                taken = 0;
            }
            if flags & 8 != 0 {
                let own_count = self.data.u8()?;
                own.close = if five {
                    own_count
                } else {
                    own_count.saturating_add(1)
                };
            }
            if !five && flags & 0x10 != 0 {
                let last = u32::from(self.data.u8()?.min(8));
                own.ending = ((1_u16 << last) - 1) & !taken;
                taken |= own.ending;
            }
            if flags & 0x20 != 0 {
                own.section = self.text()?;
                self.data.skip(4)?;
            }
            if flags & 0x40 != 0 {
                own.key = self.data.i8()?.clamp(-7, 7);
                own.minor = self.data.u8()? == 1;
            }
            if five {
                if flags & 3 != 0 {
                    self.data.skip(4)?;
                }
                let ending = self.data.u8()?;
                if flags & 0x10 != 0 {
                    own.ending = u16::from(ending);
                }
                let feel_now = self.data.u8()?;
                if feel_now != feels {
                    own.words.push(match feel_now {
                        0 => "Straight".into(),
                        own => feel(own).into(),
                    });
                    feels = feel_now;
                }
            }
            now = own.clone();
            self.song.bars.push(own);
        }
        Ok(())
    }
    /// Sprungzeichen stehen als Taktnummern in fester Reihenfolge.
    fn signs(&mut self, signs: &[i32; 19]) {
        const KINDS: [&[Jump]; 19] = [
            &[Jump::Coda],
            &[Jump::Coda],
            &[Jump::Segno],
            &[Jump::Segno],
            &[Jump::Fine],
            &[Jump::DaCapo],
            &[Jump::DaCapo],
            &[Jump::DaCapo],
            &[Jump::DaCapo],
            &[Jump::DalSegno],
            &[Jump::DalSegno],
            &[Jump::DalSegno],
            &[Jump::DalSegno],
            &[Jump::DalSegno],
            &[Jump::DalSegno],
            &[Jump::DalSegno],
            &[Jump::DalSegno],
            &[Jump::ToCoda],
            &[Jump::ToCoda],
        ];
        for (kinds, bar) in KINDS.iter().zip(signs) {
            let bar = usize::try_from(bar - 1).ok();
            if let Some(bar) = bar.and_then(|b| self.song.bars.get_mut(b)) {
                for kind in kinds
                    .iter()
                    .filter(|k| !bar.jumps.contains(k))
                    .collect::<Vec<_>>()
                {
                    bar.jumps.push(*kind);
                }
            }
        }
    }
    fn track(&mut self, track: usize) -> Read<()> {
        let five = self.version >= 500;
        if five && (track == 0 || self.version == 500) {
            self.data.skip(1)?;
        }
        let flags = self.data.u8()?;
        let name = self.data.field(40)?;
        let count = self.data.count(7)?;
        let mut strings = Vec::new();
        for i in 0..7 {
            let own = self.data.i32()?;
            if i < count {
                strings.push(own.clamp(0, 127) as u8);
            }
        }
        self.data.i32()?;
        let channel = self.data.i32()?;
        self.data.skip(8)?;
        let capo = self.data.i32()?;
        self.data.skip(4)?;
        if five {
            self.data.skip(if self.version > 500 { 49 } else { 44 })?;
            if self.version > 500 {
                self.text()?;
                self.text()?;
            }
        }
        let drums = flags & 1 != 0 || channel == 10;
        let program = usize::try_from(channel - 1).ok();
        let program = program.and_then(|c| self.channels.get(c));
        let program = program.map_or(-1, |c| c.program);
        let part = self.part(strings);
        part.name = name;
        part.drums = drums;
        part.capo = capo.clamp(0, 12) as u8;
        Self::dress(part, program);
        if drums {
            part.sounds = 0;
            part.capo = 0;
        }
        Ok(())
    }
    fn beat(&mut self, track: usize, _bar: usize, at: f64) -> Read<(Beat, bool)> {
        let five = self.version >= 500;
        let flags = self.data.u8()?;
        let mut empty = false;
        if flags & 0x40 != 0 {
            empty = self.data.u8()? & 2 == 0;
        }
        let code = self.data.i8()?;
        let third = if flags & 0x20 != 0 {
            ratio(self.data.i32()?)
        } else {
            (1, 1)
        };
        let mut beat = Beat {
            value: value(code, flags & 1 != 0, third),
            ..Beat::default()
        };
        if flags & 2 != 0 {
            self.chord(&mut beat)?;
        }
        if flags & 4 != 0 {
            beat.text = self.text()?;
        }
        let mut all = Note::default();
        if flags & 8 != 0 {
            self.beat_effects(&mut beat, &mut all)?;
        }
        if flags & 0x10 != 0 {
            self.mix(at)?;
        }
        let strings = self.data.u8()?;
        let mut graces = Beat::default();
        for bit in (0..7).rev() {
            if strings >> bit & 1 == 0 {
                continue;
            }
            let string = 7 - bit;
            let note = self.note(track, string, all.clone(), &mut beat, &mut graces)?;
            if usize::from(string) <= self.song.parts[track].strings.len() {
                beat.notes.push(note);
            }
        }
        if !graces.notes.is_empty() {
            beat.grace.push(graces);
        }
        if five {
            let first = self.data.u8()?;
            let second = self.data.u8()?;
            beat.ottava = match (first & 0x70, second & 1) {
                (0x10, _) => 1,
                (0x20, _) => -1,
                (0x40, _) => 2,
                (_, 1) => -2,
                _ => 0,
            };
            if second & 8 != 0 {
                self.data.skip(1)?;
            }
        }
        Ok((beat, empty))
    }
    fn chord(&mut self, beat: &mut Beat) -> Read<()> {
        let new = self.data.u8()? & 1 != 0;
        let mut frets = 6;
        if !new {
            beat.chord = self.text()?;
            if self.data.i32()? == 0 {
                return Ok(());
            }
        } else if self.version >= 400 {
            self.data.skip(16)?;
            beat.chord = self.data.field(21)?;
            self.data.skip(4)?;
            self.data.i32()?;
            frets = 7;
        } else {
            self.data.skip(25)?;
            beat.chord = self.data.field(34)?;
            self.data.i32()?;
        }
        for _ in 0..frets {
            beat.grip.push(self.data.i32()?.clamp(-1, 36) as i8);
        }
        if new {
            self.data.skip(if self.version >= 400 { 32 } else { 36 })?;
        }
        Ok(())
    }
    fn points(&mut self) -> Read<Vec<(f64, f64)>> {
        self.data.skip(5)?;
        let count = self.data.count(1000)?;
        let mut all = Vec::new();
        for _ in 0..count {
            let at = f64::from(self.data.i32()?) / 60.;
            // Hundert Einheiten sind ein Ganzton.
            all.push((at, f64::from(self.data.i32()?) / 50.));
            self.data.skip(1)?;
        }
        Ok(all)
    }
    fn beat_effects(&mut self, beat: &mut Beat, all: &mut Note) -> Read<()> {
        let flags = self.data.u8()?;
        let more = if self.version >= 400 {
            self.data.u8()?
        } else {
            0
        };
        all.shake = flags & if self.version >= 400 { 2 } else { 3 } != 0;
        if self.version < 400 && flags & 0xc != 0 {
            all.signs.push("harmonic");
        }
        if flags & 0x10 != 0 {
            beat.text = [beat.text.trim(), "Fade in"].join(" ").trim().to_owned();
        }
        if flags & 0x20 != 0 {
            let kind = self.data.u8()?;
            if self.version < 400 {
                let far = f64::from(self.data.i32()?) / 50.;
                if kind == 0 && far.abs() > 0.01 {
                    all.bend = Some((Bend::Dive, far.abs().min(12.)));
                }
            }
            if let Some(own) = ["T", "S", "P"].get(usize::from(kind).wrapping_sub(1)) {
                beat.text = [beat.text.trim(), own].join(" ").trim().to_owned();
            }
        }
        if more & 4 != 0 {
            all.bend = bend(&self.points()?, true);
        }
        if flags & 0x40 != 0 {
            let first = self.data.u8()?;
            let second = self.data.u8()?;
            // Bis Fassung 4 steht der Abschlag zuerst, danach der Aufschlag.
            let up = if self.version >= 500 {
                first > 0
            } else {
                second > 0
            };
            if first > 0 || second > 0 {
                beat.rolled = Some(!up);
            }
        }
        if more & 2 != 0 {
            beat.stroke = match self.data.u8()? {
                1 => Some(false),
                2 => Some(true),
                _ => None,
            };
        }
        Ok(())
    }
    fn mix(&mut self, at: f64) -> Read<()> {
        let five = self.version >= 500;
        self.data.u8()?;
        if five {
            self.data.skip(16)?;
        }
        let mut changed = 0;
        for _ in 0..6 {
            changed += usize::from(self.data.i8()? >= 0);
        }
        let name = if five { self.text()? } else { String::new() };
        let tempo = self.data.i32()?;
        self.data.skip(changed)?;
        if tempo >= 0 {
            self.speed(at, f64::from(tempo), &name);
            self.data.skip(if self.version > 500 { 2 } else { 1 })?;
        }
        if self.version >= 400 {
            self.data.skip(1)?;
        }
        if five {
            self.data.skip(1)?;
            if self.version > 500 {
                self.text()?;
                self.text()?;
            }
        }
        Ok(())
    }
    fn note(
        &mut self,
        track: usize,
        string: u8,
        mut note: Note,
        beat: &mut Beat,
        graces: &mut Beat,
    ) -> Read<Note> {
        let five = self.version >= 500;
        let flags = self.data.u8()?;
        if flags & 2 != 0 {
            note.signs.push("strong-accent");
        }
        if flags & 0x40 != 0 {
            note.signs.push("accent");
        }
        note.ghost = flags & 4 != 0;
        if flags & 0x20 != 0 {
            let kind = self.data.u8()?;
            note.tied = kind == 2;
            note.dead = kind == 3;
        }
        if flags & 1 != 0 && !five {
            self.data.skip(2)?;
        }
        if flags & 0x10 != 0 {
            let own = usize::from(self.data.u8()?);
            if let Some(own) = DYNAMICS.get(own.wrapping_sub(1)) {
                beat.dynamic = own;
            }
        }
        let mut fret = 0;
        if flags & 0x20 != 0 {
            fret = self.data.u8()?;
            if note.tied {
                fret = self.held[track][usize::from(string)];
            }
            if fret >= 100 {
                fret = 0;
            }
        }
        if flags & 0x80 != 0 {
            let left = self.data.i8()?;
            let right = self.data.i8()?;
            note.finger = u8::try_from(left).ok().filter(|f| (1..=4).contains(f));
            let right = usize::try_from(right).ok();
            note.pluck = right.and_then(|f| "pimac".chars().nth(f));
        }
        if five {
            if flags & 1 != 0 {
                self.data.skip(8)?;
            }
            self.data.skip(1)?;
        }
        self.place(track, &mut note, string, fret);
        if flags & 8 != 0 {
            self.effects(track, string, &mut note, beat, graces)?;
        }
        Ok(note)
    }
    fn effects(
        &mut self,
        track: usize,
        string: u8,
        note: &mut Note,
        beat: &mut Beat,
        graces: &mut Beat,
    ) -> Read<()> {
        let five = self.version >= 500;
        let flags = self.data.u8()?;
        let more = if self.version >= 400 {
            self.data.u8()?
        } else {
            0
        };
        note.hammer = flags & 2 != 0;
        note.ring = flags & 8 != 0;
        if flags & 1 != 0 {
            note.bend = bend(&self.points()?, false);
        }
        if flags & 0x10 != 0 {
            let fret = self.data.u8()?;
            self.data.u8()?;
            let way = self.data.u8()?;
            let long = self.data.u8()?;
            let kind = if five { self.data.u8()? } else { 0 };
            let mut own = Note {
                dead: kind & 1 != 0 || fret >= 100,
                ..Note::default()
            };
            let held = self.held[track];
            self.place(track, &mut own, string, if fret < 100 { fret } else { 0 });
            self.held[track] = held;
            own.slide = way == 1;
            own.hammer = way == 3;
            graces.notes.push(own);
            graces.value = Value::new(match long {
                1 => 5,
                2 => 4,
                _ => 3,
            });
            beat.slash = kind & 2 == 0;
        }
        if more & 4 != 0 {
            beat.tremolo = self.data.u8()?.min(3);
        }
        if self.version < 400 {
            note.slide = flags & 4 != 0;
        } else if more & 8 != 0 {
            let kind = self.data.i8()?;
            let next = if five {
                kind & 3 != 0
            } else {
                matches!(kind, 1 | 2)
            };
            note.slide = next;
            if !next {
                self.song.lost.add("Rutscher ohne Zielton");
            }
        }
        if more & 0x10 != 0 {
            let kind = self.data.u8()?;
            if five {
                match kind {
                    2 => self.data.skip(3)?,
                    3 => self.data.skip(1)?,
                    _ => {}
                }
            }
            note.signs.push("harmonic");
        }
        if more & 0x20 != 0 {
            self.data.skip(2)?;
            note.signs.push("trill-mark");
        }
        if more & 1 != 0 {
            note.signs.push("staccato");
        }
        note.mute = more & 2 != 0;
        note.shake |= more & 0x40 != 0;
        Ok(())
    }
}
pub(super) const fn feel(kind: u8) -> &'static str {
    match kind {
        1 => "Swing",
        2 => "Swing 16",
        _ => "",
    }
}
/// Verteilt einen Liedtext. Silben trennt ein Strich, Wörter ein Leerzeichen.
pub(super) fn sing(part: &mut Part, verse: usize, from: usize, text: &str) {
    let mut syllables = Vec::new();
    let mut hidden = false;
    let mut now = String::new();
    for c in text.chars() {
        match c {
            '[' => hidden = true,
            ']' => hidden = false,
            _ if hidden => {}
            ' ' | '\n' | '\r' | '\t' | '-' => {
                if !now.is_empty() || c == '-' {
                    syllables.push((std::mem::take(&mut now).replace('+', " "), c == '-'));
                }
            }
            _ => now.push(c),
        }
    }
    if !now.is_empty() {
        syllables.push((now.replace('+', " "), false));
    }
    let bars = part.bars.iter_mut().skip(from);
    let beats = bars
        .filter_map(|b| b.first_mut())
        .flat_map(|l| &mut l.beats);
    let beats = beats.filter(|b| b.notes.iter().any(|n| !n.tied));
    for (beat, own) in beats.zip(syllables) {
        beat.lyric
            .resize(beat.lyric.len().max(verse + 1), Default::default());
        beat.lyric[verse] = own;
    }
}
