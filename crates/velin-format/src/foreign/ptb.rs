//! Power Tab 1.7. Die Datei trägt zwei Partituren, eine für Gitarren und
//! eine für Bässe. Jede besteht aus Systemen, in denen Noten, Taktstriche
//! und Zeichen eine laufende Stelle haben.
use super::bytes::{Bytes, latin};
use super::gp::feel;
use super::song::{Bar, Beat, Bend, Jump, Lane, Line, Lost, Note, Part, Song, Value, place};
use std::collections::BTreeMap;

type Read<T> = Result<T, String>;
const BROKEN: &str = "Die Datei ist beschädigt.";
const NEW: u16 = 4;

/// Eine Note oder Pause an ihrer Stelle.
struct Hit {
    at: u8,
    staff: usize,
    voice: usize,
    beat: Beat,
    grace: bool,
    /// Zahl der Takte einer langen Pause.
    bars: u16,
}
struct Mark {
    at: u8,
    kind: u8,
    key: u8,
    meter: u8,
    sign: String,
}
#[derive(Default)]
struct System {
    marks: Vec<Mark>,
    /// Abschluss des letzten Takts.
    end: u8,
    hits: Vec<Hit>,
    slashes: Vec<Slash>,
    chords: Vec<(u8, Chord)>,
    jumps: Vec<(u8, Jump)>,
}
struct Slash {
    at: u8,
    beaming: u8,
    data: u32,
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Chord {
    key: u16,
    formula: u8,
    more: u16,
}
/// Welche Gitarren ab hier eine Zeile spielen.
struct Entry {
    system: usize,
    staff: usize,
    at: u8,
    slashes: u8,
    notes: u8,
}
#[derive(Default)]
struct Sheet {
    parts: Vec<Part>,
    grips: BTreeMap<Chord, Vec<u8>>,
    entries: Vec<Entry>,
    /// System und Stelle, dann Tempo und Text.
    tempo: Vec<(usize, u8, f64, String)>,
    /// System, Zeile, Stelle und Lautstärke.
    loud: Vec<(usize, usize, u8, u8)>,
    endings: Vec<(usize, u8, u16)>,
    systems: Vec<System>,
}

struct Reader<'a> {
    data: Bytes<'a>,
    lost: Lost,
}
impl Reader<'_> {
    fn text(&mut self) -> Read<String> {
        let long = match self.data.u8()? {
            0xff => usize::from(self.data.u16()?),
            own => usize::from(own),
        };
        Ok(latin(self.data.take(long)?).trim().to_owned())
    }
    fn u32(&mut self) -> Read<u32> {
        Ok(self.data.i32()?.cast_unsigned())
    }
    /// Eine Liste: Anzahl, einmal der Name ihrer Art, dann vor jedem weiteren
    /// Eintrag ein Verweis darauf.
    fn list<T>(&mut self, mut one: impl FnMut(&mut Self) -> Read<T>) -> Read<Vec<T>> {
        let count = self.data.u16()?;
        let mut all = Vec::new();
        for index in 0..count {
            let mark = self.data.u16()?;
            if index == 0 && mark == 0xffff {
                self.data.u16()?;
                let long = usize::from(self.data.u16()?);
                self.data.skip(long)?;
            }
            all.push(one(self)?);
        }
        Ok(all)
    }
    fn header(&mut self, song: &mut Song) -> Read<()> {
        match self.data.u8()? {
            0 => {
                self.data.skip(1)?;
                song.title = self.text()?;
                let artist = self.text()?;
                match self.data.u8()? {
                    0 => {
                        self.data.skip(1)?;
                        song.subtitle = self.text()?;
                        self.data.skip(3)?;
                    }
                    1 => {
                        song.subtitle = self.text()?;
                        self.data.skip(1)?;
                    }
                    2 => {
                        song.subtitle = self.text()?;
                        self.data.skip(6)?;
                    }
                    _ => {}
                }
                if self.data.u8()? == 0 {
                    song.composer = self.text()?;
                    song.lyricist = self.text()?;
                }
                if song.composer.is_empty() {
                    song.composer = artist;
                }
                song.arranger = self.text()?;
                self.text()?;
                self.text()?;
                song.rights = self.text()?;
                if !self.text()?.is_empty() {
                    self.lost.add("Liedtext ohne Noten");
                }
                self.text()?;
                self.text()?;
            }
            1 => {
                song.title = self.text()?;
                song.subtitle = self.text()?;
                self.data.skip(3)?;
                song.composer = self.text()?;
                self.text()?;
                song.rights = self.text()?;
            }
            _ => {}
        }
        Ok(())
    }
    fn sheet(&mut self) -> Read<Sheet> {
        let mut sheet = Sheet {
            parts: self.list(Self::guitar)?,
            ..Sheet::default()
        };
        sheet.grips = self.list(Self::grip)?.into_iter().collect();
        for _ in self.list(Self::free)? {
            self.lost.add("Freie Texte");
        }
        sheet.entries = self.list(|own| {
            Ok(Entry {
                system: usize::from(own.data.u16()?),
                staff: usize::from(own.data.u8()?),
                at: own.data.u8()?,
                slashes: own.data.u8()?,
                notes: own.data.u8()?,
            })
        })?;
        let tempo = self.list(|own| {
            let (system, at) = (usize::from(own.data.u16()?), own.data.u8()?);
            let data = own.u32()?;
            Ok((system, at, data, own.text()?))
        })?;
        for (system, at, data, text) in tempo {
            let unit = [2., 3., 1., 1.5, 0.5, 0.75, 0.25, 0.375, 0.125, 0.1875];
            let unit = unit.get((data >> 23 & 0xf) as usize).copied();
            let mut own = f64::from(data & 0xffff) * unit.unwrap_or(1.);
            let mut text = text;
            if text.is_empty() {
                text = feel((data >> 16 & 7).min(2) as u8).to_owned();
            }
            if data >> 27 & 3 > 1 {
                own = 0.;
                if text.is_empty() {
                    self.lost.add("Tempoangaben");
                }
            }
            sheet.tempo.push((system, at, own, text));
        }
        sheet.loud = self.list(|own| {
            let (system, staff) = (usize::from(own.data.u16()?), usize::from(own.data.u8()?));
            let (at, data) = (own.data.u8()?, own.data.u16()?);
            Ok((system, staff, at, (data >> 8) as u8))
        })?;
        sheet.endings = self.list(|own| {
            let (system, at) = (usize::from(own.data.u16()?), own.data.u8()?);
            // Über den acht Nummern stehen Sprünge, die ihr eigenes Zeichen
            // haben.
            Ok((system, at, (own.u32()? >> 16) as u16 & 0xff))
        })?;
        sheet.systems = self.list(Self::system)?;
        Ok(sheet)
    }
    fn guitar(&mut self) -> Read<Part> {
        self.data.skip(1)?;
        let name = self.text()?;
        let program = self.data.u8()?;
        self.data.skip(6)?;
        let capo = self.data.u8()?.min(12);
        self.text()?;
        self.data.skip(1)?;
        let mut strings = Vec::new();
        for _ in 0..self.data.u8()? {
            strings.push(self.data.u8()?.min(127));
        }
        let bass = strings.iter().max().is_some_and(|k| *k <= 50);
        Ok(Part {
            name,
            program: Some(program).filter(|p| *p < 128),
            strings,
            capo,
            sounds: -12,
            clefs: vec![if bass { ('F', 4, 0) } else { ('G', 2, 0) }],
            ..Part::default()
        })
    }
    fn chord(&mut self) -> Read<Chord> {
        let own = Chord {
            key: self.data.u16()?,
            formula: self.data.u8()?,
            more: self.data.u16()?,
        };
        self.data.skip(1)?;
        Ok(own)
    }
    fn grip(&mut self) -> Read<(Chord, Vec<u8>)> {
        let own = self.chord()?;
        self.data.skip(1)?;
        let count = usize::from(self.data.u8()?);
        Ok((own, self.data.take(count)?.to_vec()))
    }
    fn free(&mut self) -> Read<()> {
        self.text()?;
        self.data.skip(17)?;
        self.text()?;
        self.data.skip(15)
    }
    fn mark(&mut self) -> Read<Mark> {
        let (at, kind, key) = (self.data.u8()?, self.data.u8()?, self.data.u8()?);
        self.data.skip(3)?;
        let meter = self.data.u8()?;
        self.data.skip(1)?;
        let letter = self.data.u8()?;
        let text = self.text()?;
        let mut sign = String::new();
        if letter != 0x7f && letter != 0 {
            sign.push(char::from(letter));
        }
        if !sign.is_empty() && !text.is_empty() {
            sign.push(' ');
        }
        Ok(Mark {
            at,
            kind,
            key,
            meter,
            sign: sign + &text,
        })
    }
    fn system(&mut self) -> Read<System> {
        self.data.skip(16)?;
        let end = self.data.u8()?;
        self.data.skip(4)?;
        let mut system = System {
            marks: vec![self.mark()?],
            end,
            ..System::default()
        };
        let jumps = self.list(|own| {
            let at = own.data.u8()?;
            let mut all = Vec::new();
            for _ in 0..own.data.u8()? {
                all.extend(match own.data.u16()? >> 8 {
                    0 | 1 => Some((at, Jump::Coda)),
                    2 | 3 => Some((at, Jump::Segno)),
                    4 => Some((at, Jump::Fine)),
                    8 | 9 => Some((at, Jump::ToCoda)),
                    5 | 10 | 11 | 16 => Some((at, Jump::DaCapo)),
                    6 | 7 | 12..=15 | 17 | 18 => Some((at, Jump::DalSegno)),
                    _ => None,
                });
            }
            Ok(all)
        })?;
        system.jumps = jumps.into_iter().flatten().collect();
        system.chords = self.list(|own| Ok((own.data.u8()?, own.chord()?)))?;
        system.slashes = self.list(|own| {
            Ok(Slash {
                at: own.data.u8()?,
                beaming: own.data.u8()?,
                data: own.u32()?,
            })
        })?;
        let mut staff = 0;
        self.list(|own| {
            own.data.skip(5)?;
            for voice in 0..2 {
                let hits = own.list(|own| own.hit(staff, voice))?;
                system.hits.extend(hits);
            }
            staff += 1;
            Ok(())
        })?;
        let more = self.list(Self::mark)?;
        system.marks.extend(more);
        system.marks.sort_by_key(|m| m.at);
        system.marks.dedup_by_key(|m| m.at);
        Ok(system)
    }
    fn hit(&mut self, staff: usize, voice: usize) -> Read<Hit> {
        let at = self.data.u8()?;
        let group = self.data.u16()?;
        let flags = self.u32()?;
        let long = (flags >> 24) as u8;
        if !long.is_power_of_two() || long > 64 {
            return Err(BROKEN.into());
        }
        let mut beat = Beat::rest(Value::new(long.trailing_zeros() as i8));
        beat.value.dots = match flags & 3 {
            0 => 0,
            1 => 1,
            _ => 2,
        };
        let (played, over) = ((group >> 3 & 0xf) as u8 + 1, (group & 7) as u8 + 1);
        if played > 1 && played != over {
            beat.value.ratio = (played, over);
        }
        let mut bars = 1;
        for _ in 0..self.data.u8()? {
            let data = self.u32()?;
            let (kind, far) = (data >> 24, data & 0xff);
            match kind {
                // An- und Abschwellen mit der Lautstärke.
                0x61 => beat.wedge = Some((data >> 8 & 0xff) < far),
                0x63 => match data >> 16 & 0xff {
                    0 | 1 | 6 => beat.text = "w/bar".into(),
                    _ => self.lost.add("Tremolohebel"),
                },
                0x6a => bars = far.clamp(1, 255) as u16,
                _ => {}
            }
        }
        beat.notes = self.list(|own| own.note(&mut beat.ottava))?;
        if flags & 4 != 0 {
            beat.notes.clear();
        }
        if !beat.notes.is_empty() {
            bars = 1;
        }
        let has = |bit: u32| flags & bit != 0;
        for note in &mut beat.notes {
            note.shake = has(0x18);
            note.mute = has(0x2000);
            note.ring = has(0x8_0000);
        }
        if let Some(first) = beat.notes.first_mut() {
            for (bit, name) in [
                (0x200, "staccato"),
                (0x400, "accent"),
                (0x800, "strong-accent"),
            ] {
                if has(bit) {
                    first.signs.push(name);
                }
            }
        }
        beat.rolled = match flags & 0x60 {
            0x20 => Some(true),
            0x40 => Some(false),
            _ => None,
        };
        beat.stroke = match flags & 0x180 {
            0x80 => Some(false),
            0x100 => Some(true),
            _ => None,
        };
        beat.tremolo = if has(0x1000) { 3 } else { 0 };
        beat.fermata = has(0x10_0000);
        if has(0x4000) {
            beat.text = "T".into();
        }
        Ok(Hit {
            at,
            staff,
            voice,
            beat,
            grace: has(0x1_0000),
            bars,
        })
    }
    fn note(&mut self, ottava: &mut i8) -> Read<Note> {
        let own = self.data.u8()?;
        let flags = self.data.u16()?;
        let has = |bit: u16| flags & bit != 0;
        let mut note = Note {
            place: Some(((own >> 5) + 1, own & 0x1f)),
            tied: has(1),
            dead: has(2),
            hammer: has(0x18),
            ghost: has(0x80),
            ..Note::default()
        };
        if has(0x40) {
            note.signs.push("harmonic");
        }
        *ottava = match flags & 0xf00 {
            0x100 => 1,
            0x200 => 2,
            0x400 => -1,
            0x800 => -2,
            _ => *ottava,
        };
        for _ in 0..self.data.u8()? {
            let data = self.u32()?;
            match data >> 24 {
                0x64 => {
                    note.slide = matches!(data >> 8 & 0xff, 1 | 2);
                    if data >> 8 & 0xff > 2 || matches!(data >> 16 & 0xff, 1 | 2) {
                        self.lost.add("Rutscher ohne Zielton");
                    }
                }
                0x65 => {
                    // Vierteltöne im oberen halben Byte.
                    let far = f64::from(data >> 4 & 0xf) / 2.;
                    let shape = match data >> 20 & 0xf {
                        0 | 2 => Some(Bend::Up),
                        1 => Some(Bend::Return),
                        3 | 5 => Some(Bend::Held),
                        4 => Some(Bend::Fall),
                        _ => None,
                    };
                    match shape.filter(|_| far > 0.) {
                        Some(shape) => note.bend = Some((shape, far)),
                        None => self.lost.add("Lösen gezogener Saiten"),
                    }
                }
                0x66 | 0x68 => note.signs.push("harmonic"),
                0x67 => note.signs.push("trill-mark"),
                _ => {}
            }
        }
        Ok(note)
    }
}

impl Chord {
    fn tone(key: u16) -> &'static str {
        const PLAIN: [&str; 12] = [
            "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B",
        ];
        const SHARP: [&str; 12] = [
            "B#", "Bx", "Cx", "D#", "Dx", "E#", "Ex", "Fx", "G#", "Gx", "A#", "Ax",
        ];
        const FLAT: [&str; 12] = [
            "Dbb", "Db", "Ebb", "Fbb", "Fb", "Gbb", "Gb", "Abb", "Ab", "Bbb", "Cbb", "Cb",
        ];
        let step = usize::from(key & 0xf).min(11);
        match key >> 4 & 3 {
            0 => SHARP[step],
            2 => FLAT[step],
            _ => PLAIN[step],
        }
    }
    fn name(self) -> String {
        if self.formula & 0x10 != 0 {
            return "N.C.".into();
        }
        let has = |bit: u16| self.more & bit != 0;
        let seven = match self.more & 7 {
            0 => "7",
            1 => "9",
            2 | 3 => "11",
            _ => "13",
        };
        let formula = match self.formula & 0xf {
            0 => String::new(),
            1 => "m".into(),
            2 => "aug".into(),
            3 => "dim".into(),
            4 => "5".into(),
            5 => "6".into(),
            6 => "m6".into(),
            7 => seven.into(),
            8 => format!("maj{seven}"),
            9 => format!("m{seven}"),
            10 => format!("aug{seven}"),
            11 => "dim7".into(),
            12 => format!("mmaj{seven}"),
            _ => format!("m{seven}b5"),
        };
        let mut own = Self::tone(self.key >> 8).to_owned() + &formula;
        for (bit, text) in [
            (0x4000, "sus2"),
            (0x8000, "sus4"),
            (0x08, "add2"),
            (0x10, "add4"),
            (0x20, "add6"),
            (0x40, "add9"),
            (0x80, "add11"),
            (0x100, "b5"),
            (0x200, "#5"),
            (0x400, "b9"),
            (0x800, "#9"),
            (0x1000, "#11"),
            (0x2000, "b13"),
        ] {
            if has(bit) {
                own += text;
            }
        }
        if self.key >> 8 & 0x3f != self.key & 0x3f {
            own.push('/');
            own += Self::tone(self.key);
        }
        own
    }
}

impl Sheet {
    /// Wer an einer Stelle eine Zeile spielt. Ohne Angabe gehört jede Zeile
    /// der Gitarre mit derselben Nummer.
    fn players(&self, system: usize, staff: usize, at: u8, slashes: bool) -> Vec<usize> {
        let count = self.parts.len();
        let mask = |e: &Entry| if slashes { e.slashes } else { e.notes };
        let own = self
            .entries
            .iter()
            .filter(|e| (slashes || e.staff == staff) && mask(e) != 0)
            .filter(|e| (e.system, e.at) <= (system, at))
            .max_by_key(|e| (e.system, e.at));
        let Some(own) = own else {
            return if slashes || count == 0 {
                Vec::new()
            } else {
                vec![staff.min(count - 1)]
            };
        };
        let own = mask(own);
        (0..count.min(8)).filter(|i| own >> i & 1 == 1).collect()
    }
    /// Der Rhythmus über den Zeilen als Griffe der letzten Akkorde.
    fn strum(&self, system: &System, lost: &mut Lost) -> Vec<Hit> {
        let mut last: Option<(Chord, Vec<Note>)> = None;
        let mut all = Vec::new();
        for slash in &system.slashes {
            let has = |bit: u32| slash.data & bit != 0;
            let long = (slash.data >> 21 & 7).min(4) as i8;
            let mut beat = Beat::rest(Value::new(long));
            beat.value.dots = match slash.data & 3 {
                0 => 0,
                1 => 1,
                _ => 2,
            };
            if slash.beaming & 0xe0 != 0 {
                beat.value.ratio = (3, 2);
            }
            let chord = system.chords.iter().rfind(|c| c.0 <= slash.at).map(|c| c.1);
            if !has(4) {
                let string = |string: usize, fret: u8| Note {
                    place: Some((string as u8 + 1, fret)),
                    ..Note::default()
                };
                let known = last.as_ref().filter(|l| Some(l.0) == chord);
                let notes = if has(0x40) {
                    vec![string(
                        (slash.data >> 24 & 7) as usize,
                        (slash.data >> 27) as u8,
                    )]
                } else if let Some(own) = known {
                    own.1.clone()
                } else {
                    let grip = chord.and_then(|c| self.grips.get(&c));
                    let grip = grip.map(Vec::as_slice).unwrap_or_default();
                    let frets = grip.iter().enumerate().filter(|f| *f.1 < 0x20);
                    frets.map(|(i, fret)| string(i, *fret)).collect()
                };
                if notes.is_empty() {
                    lost.add("Rhythmusschläge ohne Griff");
                }
                beat.notes.clone_from(&notes);
                if let Some(chord) = chord {
                    last = Some((chord, notes));
                }
                for note in &mut beat.notes {
                    note.tied = has(8);
                    note.dead = has(0x10);
                }
            }
            beat.stroke = match slash.data & 0x180 {
                0x80 => Some(false),
                0x100 => Some(true),
                _ => None,
            };
            if let Some(first) = beat.notes.first_mut() {
                for (bit, name) in [
                    (0x20, "staccato"),
                    (0x2000, "accent"),
                    (0x4000, "strong-accent"),
                ] {
                    if has(bit) {
                        first.signs.push(name);
                    }
                }
            }
            all.push(Hit {
                at: slash.at,
                staff: 0,
                voice: 0,
                beat,
                grace: false,
                bars: 1,
            });
        }
        all
    }
    /// Legt die Systeme als Takte hintereinander.
    fn lay(mut self, lost: &mut Lost) -> (Vec<Bar>, Vec<Part>) {
        let mut bars: Vec<Bar> = Vec::new();
        // Nummer und Stelle jedes Taktanfangs, um Zeichen zuzuordnen.
        let mut starts: Vec<(usize, u8, usize)> = Vec::new();
        let mut meter = 0x1a;
        let systems = std::mem::take(&mut self.systems);
        for (index, system) in systems.iter().enumerate() {
            let slashes = self.strum(system, lost);
            for (i, mark) in system.marks.iter().enumerate() {
                let next = system.marks.get(i + 1);
                let until = next.map_or(u8::MAX, |m| m.at);
                let end = next.map_or(system.end, |m| m.kind);
                if mark.meter != 0 {
                    meter = mark.meter;
                }
                let mut bar = Bar {
                    meter: ((meter >> 3) + 1, 1 << (meter & 7)),
                    key: match mark.key & 0xf {
                        own @ 0..=7 => own.cast_signed(),
                        own => -(own.min(14) - 7).cast_signed(),
                    },
                    minor: mark.key & 0x40 != 0,
                    open: mark.kind >> 5 == 3,
                    section: mark.sign.clone(),
                    ..Bar::default()
                };
                match end >> 5 {
                    1 => bar.line = Some(Line::Double),
                    2 => bar.line = Some(Line::Dashed),
                    4 => bar.close = (end & 0x1f).max(2),
                    5 => bar.line = Some(Line::Final),
                    _ => {}
                }
                let whole = bar.quarters();
                let first = bars.len();
                starts.push((index, mark.at, first));
                bars.push(bar);
                let inside = |h: &&Hit| (mark.at..until).contains(&h.at);
                let long = system.hits.iter().filter(inside).map(|h| h.bars);
                for _ in 1..long.max().unwrap_or(1) {
                    let mut own = bars[first].clone();
                    own.open = false;
                    own.section.clear();
                    let last = bars.last_mut().expect("eben angefügt");
                    (last.close, last.line) = (0, None);
                    bars.push(own);
                }
                for part in &mut self.parts {
                    part.bars.resize_with(bars.len(), Vec::new);
                }
                let mut groups: BTreeMap<(bool, usize, usize), Vec<&Hit>> = BTreeMap::new();
                for hit in system.hits.iter().filter(inside) {
                    groups
                        .entry((false, hit.staff, hit.voice))
                        .or_default()
                        .push(hit);
                }
                for hit in slashes.iter().filter(inside) {
                    groups.entry((true, 0, 0)).or_default().push(hit);
                }
                for ((slash, staff, voice), hits) in groups {
                    self.fill((index, first), staff, voice, slash, &hits, whole, lost);
                }
                self.chords(system, first, (mark.at, until), &mut bars[first]);
                bars[first].jumps.extend(
                    system
                        .jumps
                        .iter()
                        .filter(|j| (mark.at..until).contains(&j.0))
                        .map(|j| j.1),
                );
            }
        }
        let home = |system: usize, at: u8| {
            let own = starts.iter().rfind(|s| s.0 == system && s.1 <= at);
            own.map(|s| s.2)
        };
        for (system, at, tempo, text) in &self.tempo {
            let Some(bar) = home(*system, *at) else {
                continue;
            };
            if *tempo > 0. {
                bars[bar].tempo.push((0., *tempo, text.clone()));
            } else if !text.is_empty() {
                bars[bar].words.push(text.clone());
            }
        }
        for (system, at, bits) in &self.endings {
            let Some(first) = home(*system, *at) else {
                continue;
            };
            // Die Klammer reicht bis zur nächsten Wiederholung, die letzte
            // steht über einem Takt.
            let end = (first..bars.len())
                .take_while(|&b| b == first || !bars[b].open && bars[b].section.is_empty())
                .find(|&b| bars[b].close > 0);
            for bar in &mut bars[first..=end.unwrap_or(first)] {
                if bar.ending == 0 {
                    bar.ending = *bits;
                }
            }
        }
        (bars, self.parts)
    }
    /// Setzt eine Stimme eines Takts bei allen, die sie spielen.
    #[allow(clippy::too_many_arguments)]
    fn fill(
        &mut self,
        (system, bar): (usize, usize),
        staff: usize,
        voice: usize,
        slash: bool,
        hits: &[&Hit],
        whole: f64,
        lost: &mut Lost,
    ) {
        let mut at = 0.;
        let mut grace: Vec<Beat> = Vec::new();
        for hit in hits {
            if hit.grace {
                grace.push(hit.beat.clone());
                continue;
            }
            let mut beat = hit.beat.clone();
            beat.grace = std::mem::take(&mut grace);
            beat.slash = true;
            let rest = beat.notes.is_empty();
            if rest && at == 0. && (hit.bars > 1 || beat.value.base == 0 || hits.len() == 1) {
                beat.gap = whole;
            }
            let long = beat.quarters();
            let loud = self
                .loud
                .iter()
                .find(|l| !slash && l.0 == system && l.1 == staff && l.2 == hit.at && l.3 != 0xff);
            if let Some(own) = loud {
                beat.dynamic = match own.3 {
                    0..=19 => "ppp",
                    20..=32 => "pp",
                    33..=45 => "p",
                    46..=58 => "mp",
                    59..=71 => "mf",
                    72..=84 => "f",
                    85..=97 => "ff",
                    _ => "fff",
                };
            }
            let players = self.players(system, staff, hit.at, slash);
            if slash && players.is_empty() {
                lost.add("Rhythmusschläge ohne Griff");
            }
            for player in players {
                let part = &mut self.parts[player];
                let mut own = beat.clone();
                tune(&mut own, part);
                for grace in &mut own.grace {
                    tune(grace, part);
                }
                if rest && voice > 0 && part.bars[bar].is_empty() {
                    continue;
                }
                place(&mut part.bars[bar], 0, at, own, Some(voice));
            }
            at += long;
        }
        if !grace.is_empty() {
            lost.add("Nachschläge am Ende");
        }
    }
    /// Akkordnamen über den Noten der ersten Zeile an ihrer Stelle.
    fn chords(&mut self, system: &System, bar: usize, span: (u8, u8), own: &mut Bar) {
        let inside = |at: u8| (span.0..span.1).contains(&at);
        for (at, chord) in system.chords.iter().filter(|c| inside(c.0)) {
            // Die Zeit folgt aus den Noten davor. Hinter der letzten Note gilt
            // deren Beginn.
            let hits = system.hits.iter();
            let hits = hits.filter(|h| h.staff == 0 && h.voice == 0 && !h.grace && inside(h.at));
            let (mut time, mut now) = (0., 0.);
            for hit in hits {
                if now > 0. && hit.at <= *at || now == 0. {
                    time = now;
                }
                now += hit.beat.quarters();
            }
            let name = chord.name();
            let grip = self.grips.get(chord);
            let lanes = self.parts.first_mut().map(|p| &mut p.bars[bar]);
            let lane = lanes.and_then(|l| l.first_mut());
            let mut now = 0.;
            let beat = lane.and_then(|l: &mut Lane| {
                l.beats.iter_mut().find(|b| {
                    let own = f64::abs(now - time) < 1e-4;
                    now += b.quarters();
                    own
                })
            });
            match beat {
                Some(beat) if beat.chord.is_empty() => {
                    beat.chord = name;
                    if let Some(grip) = grip {
                        beat.grip = grip
                            .iter()
                            .map(|f| if *f < 0x20 { f.cast_signed() } else { -1 })
                            .collect();
                    }
                }
                _ => own.chords.push((time, name)),
            }
        }
    }
}
/// Rechnet Saite und Bund in den Klang um.
fn tune(beat: &mut Beat, part: &Part) {
    beat.notes.retain(|n| {
        n.place
            .is_some_and(|p| usize::from(p.0) <= part.strings.len())
    });
    for note in &mut beat.notes {
        if let Some((string, fret)) = note.place {
            let open = part.strings[usize::from(string) - 1];
            note.key = open.saturating_add(fret + part.capo).min(127);
        }
    }
}

pub(super) fn is(data: &[u8]) -> bool {
    data.starts_with(b"ptab")
}
pub(super) fn read(data: &[u8]) -> Read<Song> {
    let mut reader = Reader {
        data: Bytes::new(data),
        lost: Lost::default(),
    };
    reader.data.skip(4)?;
    if reader.data.u16()? != NEW {
        return Err("Diese Fassung von Power Tab kennt Vélin nicht.".into());
    }
    let mut song = Song::default();
    reader.header(&mut song)?;
    let sheets = [reader.sheet()?, reader.sheet()?];
    let mut lost = reader.lost;
    for sheet in sheets {
        let (bars, mut parts) = sheet.lay(&mut lost);
        // Die Gitarren geben die Takte vor. Was der Bass darüber hinaus hat,
        // kommt dahinter.
        for (own, more) in song.bars.iter_mut().zip(&bars) {
            if own.section.is_empty() {
                own.section.clone_from(&more.section);
            }
        }
        song.bars.extend(bars.into_iter().skip(song.bars.len()));
        song.parts.append(&mut parts);
    }
    let count = song.bars.len();
    for part in &mut song.parts {
        part.bars.resize_with(count, Vec::new);
    }
    // Leere Vorgaben für Gitarre und Bass fallen weg, wenn andere spielen.
    let plays = |p: &Part| {
        let mut beats = p.bars.iter().flatten().flat_map(|l| &l.beats);
        beats.any(|b| !b.notes.is_empty())
    };
    if song.parts.iter().any(plays) {
        song.parts.retain(plays);
    }
    let first = song.parts.iter().filter_map(|p| p.bars.first()).flatten();
    let first = first.map(Lane::quarters).fold(0., f64::max);
    song.pickup = first > 0.
        && song
            .bars
            .first()
            .is_some_and(|b| first < b.quarters() - 1e-4);
    song.lost = lost;
    Ok(song)
}
