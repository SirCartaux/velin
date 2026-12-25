//! Overture 3 und 4. Die Datei besteht aus benannten Blöcken mit Zahlen, die
//! das höchste Byte zuerst nennen. Jeder Takt jeder Zeile ist ein Block mit
//! Einträgen, die ihre Stelle in 480 Teilen je Viertel tragen.
use super::bytes::latin;
use super::song::{Bar, Beat, Clef, Jump, Lane, Line, Note, Part, Song, Value};
use std::collections::BTreeMap;

type Read<T> = Result<T, String>;
const QUARTER: f64 = 480.;
const BROKEN: &str = "Die Datei ist beschädigt.";
const STEPS: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
/// Länge des Kopfes einer Zeile in Fassung 3, die ihn nicht nennt.
const OLD_TRACK: usize = 0x13a;

struct Data<'a> {
    data: &'a [u8],
    at: usize,
}
impl<'a> Data<'a> {
    const fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }
    fn take(&mut self, count: usize) -> Read<&'a [u8]> {
        let end = self.at.checked_add(count);
        let own = end.and_then(|end| self.data.get(self.at..end));
        self.at += count;
        own.ok_or_else(|| BROKEN.to_owned())
    }
    fn skip(&mut self, count: usize) -> Read<()> {
        self.take(count).map(|_| ())
    }
    fn rest(&self) -> &'a [u8] {
        self.data.get(self.at..).unwrap_or_default()
    }
    fn u8(&mut self) -> Read<u8> {
        Ok(self.take(1)?[0])
    }
    fn i8(&mut self) -> Read<i8> {
        Ok(self.u8()?.cast_signed())
    }
    fn u16(&mut self) -> Read<u16> {
        let own = self.take(2)?;
        Ok(u16::from_be_bytes([own[0], own[1]]))
    }
    fn i16(&mut self) -> Read<i16> {
        Ok(self.u16()?.cast_signed())
    }
    fn u32(&mut self) -> Read<u32> {
        let own = self.take(4)?;
        Ok(u32::from_be_bytes([own[0], own[1], own[2], own[3]]))
    }
    fn chunk(&mut self) -> Read<&'a [u8]> {
        let long = self.u32()?;
        self.take(usize::try_from(long).map_err(|_| BROKEN)?)
    }
    fn named(&mut self, name: &[u8]) -> Read<&'a [u8]> {
        if self.take(4)? != name {
            return Err(BROKEN.into());
        }
        self.chunk()
    }
}
/// Text bis zur ersten Null.
fn text(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    latin(&bytes[..end]).trim().to_owned()
}

#[derive(Default)]
struct File<'a> {
    new: bool,
    tracks: Vec<&'a [u8]>,
    /// Zeilen des ersten Systems.
    staves: Vec<&'a [u8]>,
    bars: Vec<(&'a [u8], &'a [u8])>,
    /// Inhalt je Zeile und Takt.
    music: Vec<&'a [u8]>,
    titles: Vec<&'a [u8]>,
    lyrics: Option<&'a [u8]>,
}
fn blocks(data: &[u8]) -> Read<File<'_>> {
    let mut file = File::default();
    let mut at = Data::new(data);
    while let Ok(name) = at.take(4) {
        match name {
            b"OVSC" => file.new = at.chunk()?.first() == Some(&4),
            b"TRKL" => {
                for _ in 0..at.u16()? {
                    file.tracks.push(if file.new {
                        at.named(b"TRAK")?
                    } else {
                        at.take(OLD_TRACK)?
                    });
                }
            }
            b"PAGL" => {
                for _ in 0..at.u16()? {
                    at.named(b"PAGE")?;
                }
            }
            b"LINL" => {
                for line in 0..at.u16()? {
                    at.named(b"LINE")?;
                    while at.rest().starts_with(b"STAF") {
                        let own = at.named(b"STAF")?;
                        if line == 0 {
                            file.staves.push(own);
                        }
                    }
                }
            }
            b"BARL" => {
                let count = at.u16()?;
                let mut heads = Vec::new();
                for _ in 0..count {
                    heads.push(at.named(b"MEAS")?);
                }
                for head in heads {
                    file.bars.push((head, at.named(b"COND")?));
                }
                for _ in 0..usize::from(count) * file.tracks.len() {
                    file.music.push(at.named(b"BDAT")?);
                }
            }
            b"TITL" => file.titles.push(at.chunk()?),
            b"LYRC" => file.lyrics = Some(at.chunk()?),
            [0xff, 0xff, 0xff, 0xff] => break,
            _ => {
                // Schriften, Drucker und Klänge braucht Vélin nicht.
                at.chunk()?;
            }
        }
    }
    Ok(file)
}

/// Ein Eintrag mit Art und Inhalt.
type Entry<'a> = (u8, &'a [u8]);
/// Zerlegt einen Takt einer Zeile.
fn entries(data: &[u8]) -> Read<Vec<Entry<'_>>> {
    let mut at = Data::new(data);
    let mut all = Vec::new();
    for _ in 0..at.u16()? {
        let long = usize::from(at.u16()?);
        let kind = at.u8()?;
        all.push((kind, at.take(long.checked_sub(7).ok_or(BROKEN)?)?));
    }
    Ok(all)
}
/// Was allen Einträgen gemeinsam ist: Stelle in Teilen und in Einheiten.
struct Head {
    tick: i16,
    unit: i16,
}
fn head(at: &mut Data<'_>, new: bool) -> Read<Head> {
    let own = Head {
        tick: at.i16()?,
        unit: at.i16()?,
    };
    if new {
        at.skip(2)?;
    }
    Ok(own)
}
const fn fifths(key: u8) -> i8 {
    if key > 7 {
        if key > 14 { 7 } else { key.cast_signed() - 7 }
    } else {
        -key.cast_signed()
    }
}
/// Schlüssel und Stufe der mittleren Linie ab c der Oktave 0.
fn clef(kind: u8) -> (Clef, i32) {
    let own = |step: i32, octave: i32| step + 7 * octave;
    match kind {
        1 => (('F', 4, 0), own(1, 3)),
        2 => (('C', 3, 0), own(0, 4)),
        3 => (('C', 4, 0), own(5, 3)),
        4 => (('C', 1, 0), own(4, 4)),
        5 => (('C', 2, 0), own(2, 4)),
        6 => (('C', 5, 0), own(3, 3)),
        7 => (('G', 2, 1), own(6, 5)),
        8 => (('F', 4, 1), own(1, 4)),
        9 => (('G', 2, -1), own(6, 3)),
        10 => (('F', 4, -1), own(1, 2)),
        13 => (('G', 2, -1), own(6, 3)),
        _ => (('G', 2, 0), own(6, 4)),
    }
}
/// Akkordart aus ihren Halbtönen über dem Grundton, je ein Bit.
fn quality(bits: u16) -> String {
    let has = |step: u16| bits >> step & 1 == 1;
    let (third, minor) = (has(4), has(3) && !has(4));
    let major = has(11);
    let seven = has(10);
    let mut out = String::new();
    let flat = has(6) && !has(7);
    let sharp = has(8) && !has(7);
    let dim = minor && flat && has(9) && !seven && !major;
    if dim {
        return "dim7".into();
    }
    if minor && flat && !seven && !major {
        return "dim".into();
    }
    if minor {
        out.push('m');
    }
    let sus = !third && !minor && has(5);
    // Die höchste Stufe nennt den Akkord, wenn eine Septime darunter liegt.
    let extended = if has(9) {
        "13"
    } else if has(5) && !sus && (has(2) || minor) {
        "11"
    } else if has(2) {
        "9"
    } else {
        "7"
    };
    if major {
        out += "maj";
        out += if has(5) && !has(9) { "9" } else { extended };
    } else if seven {
        out += extended;
    } else if has(9) {
        out += if has(2) { "6/9" } else { "6" };
    }
    if sus {
        out += "sus4";
    } else if !third && !minor && has(2) && !has(9) && !seven && !major {
        out += "sus2";
    } else if !third && !minor && !has(5) && has(7) && !has(2) && !has(9) && !seven && !major {
        out += "5";
    }
    if has(6) && !(minor && flat && has(8)) {
        out += match (flat && !has(8), seven || major) {
            (true, _) if !major => "b5",
            (false, false) if !flat => "add#11",
            _ => "#11",
        };
    }
    if sharp {
        out += if out.is_empty() { "aug" } else { "#5" };
    }
    if has(1) {
        out += if seven { "b9" } else { "addb9" };
    }
    if third && has(3) {
        out += "#9";
    }
    if (third || minor) && has(8) && has(7) {
        out += if major { "#5" } else { "b13" };
    }
    if minor && has(5) && !seven && !major {
        out += "add11";
    }
    if !seven && !major && !has(9) && has(2) && (third || minor) {
        out += "add9";
    }
    out
}
/// Zeichen einer Note aus ihrer Nummer.
fn sign(kind: u8, beat: &mut Beat, song: &mut Song) {
    let signs: &[&str] = match kind {
        0..=2 => &["trill-mark"],
        3 | 4 => &["mordent"],
        5 => &["inverted-mordent"],
        6 => &["turn"],
        0x0f => &["accent"],
        0x10 => &["accent", "staccato"],
        0x11 => &["accent", "tenuto"],
        0x12 | 0x15 => &["strong-accent"],
        0x13 | 0x16 => &["strong-accent", "staccato"],
        0x14 => &["strong-accent", "tenuto"],
        0x17 => &["staccatissimo"],
        0x18 => &["staccato"],
        0x19 => &["tenuto"],
        0x1a | 0x1c => &["up-bow"],
        0x1b | 0x1d => &["down-bow"],
        0x23 | 0x24 => &["harmonic"],
        0x25 => &["stopped"],
        0x2a => &["breath-mark"],
        0x2b => &["caesura"],
        0x30 => &["open"],
        0x07..=0x0b => {
            if let Some(note) = beat.notes.iter_mut().find(|n| n.finger.is_none()) {
                note.finger = Some(kind - 6);
            }
            return;
        }
        0x1e => {
            beat.rolled = Some(true);
            return;
        }
        0x1f..=0x22 => {
            beat.tremolo = kind - 0x1e;
            return;
        }
        0x26 | 0x27 => {
            beat.fermata = true;
            return;
        }
        0x28 | 0x29 => {
            song.lost.add("Pedal und gestrichelte Linien");
            return;
        }
        _ => {
            song.lost.add("Unbekannte Zeichen");
            return;
        }
    };
    if let Some(note) = beat.notes.first_mut() {
        note.signs.extend(signs);
    }
}
/// Dasselbe für einzeln gesetzte Zeichen, die andere Nummern tragen.
const fn placed_sign(kind: u8) -> u8 {
    match kind {
        0x30 => 0x30,
        0x31..=0x35 => kind - 0x2a,
        0xa0 => 1,
        0xa1 => 0,
        0xa6 => 6,
        0xa8..=0xab => kind - 0x89,
        0xb2 | 0xb3 => kind - 0x8c,
        0xb9 | 0xba => kind - 0x8f,
        0xc0 | 0xc1 => kind - 0xb1,
        0xc2 | 0xc3 => kind - 0xb0,
        0xc4 | 0xc5 => kind - 0xaf,
        0xc6..=0xc8 => kind - 0xaf,
        0xc9..=0xcb => kind - 0xa6,
        0xcc..=0xcf => kind - 0xb2,
        0xd0 | 0xd1 => kind - 0xa8,
        0xd6 => 0x11,
        0xd7 => 0x14,
        _ => 0xff,
    }
}

/// Eine Zeile der Datei und ihr Platz im Stück.
struct Row {
    part: usize,
    staff: usize,
    clef: u8,
    drums: bool,
    /// Halbtöne vom geschriebenen zum klingenden Ton.
    sounds: i8,
    /// Stimme der Datei zu Stimme des Instruments je Takt.
    lanes: Vec<BTreeMap<u8, usize>>,
    /// Zahl der Stimmen.
    wide: usize,
}
/// Stelle einer Note: Takt, Stimme, Einsatz und Platz unter seinen
/// Vorschlägen.
type Spot = (usize, usize, usize, Option<usize>);
struct Reader<'a> {
    song: Song,
    file: File<'a>,
    /// Zeile, Takt, Stelle in Einheiten und Stimme jeder Note.
    spots: BTreeMap<(usize, usize, i16, u8), Spot>,
}
/// Eine gelesene Note oder Pause.
struct Thing {
    tick: f64,
    unit: i16,
    voice: u8,
    grace: bool,
    hidden: bool,
    beat: Beat,
}

impl Reader<'_> {
    fn note(&mut self, kind: u8, data: &[u8], row: &Row, middle: i32) -> Read<Thing> {
        let new = self.file.new;
        let mut at = Data::new(data);
        let sort = at.u16()?;
        let flags = at.u8()?;
        let place = head(&mut at, new)?;
        let (tuplet, space) = (at.u8()?, at.u8()?);
        let shape = at.u8()?;
        let base = at.u8()? & 0xf;
        let grace = sort == 0x3c00;
        let mut value = Value::new(if grace { shape >> 4 } else { base }.min(9).cast_signed() - 1);
        value.dots = shape & 3;
        if tuplet > 0 && space > 0 && !grace {
            value.ratio = (tuplet, space);
        }
        let mut beat = Beat::rest(value);
        if kind == 0x80 {
            at.skip(2)?;
        } else {
            at.skip(3)?;
            for _ in 0..at.u8()? {
                let look = at.u8()?;
                let tie = at.u8()? >> 4;
                let beside = at.u8()? & 0xf;
                at.skip(2)?;
                let line = i32::from(at.i8()?);
                at.skip(1)?;
                let key = at.u8()?;
                at.skip(8)?;
                if key > 127 {
                    return Err(BROKEN.into());
                }
                let note_key = i32::from(key) + i32::from(row.sounds);
                let mut note = Note {
                    key: u8::try_from(note_key.clamp(0, 127)).unwrap_or(key),
                    tied: tie & 2 != 0,
                    holds: tie & 1 != 0,
                    dead: matches!(look & 0x7f, 3),
                    ..Note::default()
                };
                if matches!(beside, 1 | 7) {
                    self.song.lost.add("Noten auf der Nachbarzeile");
                } else if !row.drums {
                    // Die Datei nennt die geschriebene Höhe.
                    note.spelled = spelled(i32::from(key), middle + line);
                }
                if look & 0x80 != 0 || look & 0x7f == 1 {
                    self.song.lost.add("Ausgeblendete Noten");
                }
                beat.notes.push(note);
            }
        }
        if sort == 0x4b40 || sort == 0x3240 {
            self.song.lost.add("Stichnoten");
        }
        while at.rest().len() >= 4 {
            let own = at.rest();
            let long = usize::from(at.u16()?);
            sign(own[2], &mut beat, &mut self.song);
            at.skip(long.saturating_sub(2).max(1))?;
        }
        Ok(Thing {
            tick: f64::from(place.tick) / QUARTER,
            unit: place.unit,
            voice: flags & 7,
            grace,
            hidden: flags & 0xf == 8,
            beat,
        })
    }
    /// Länge eines Takts in Vierteln.
    fn long(&self, bar: usize) -> f64 {
        let own = &self.song.bars[bar];
        own.length.unwrap_or_else(|| own.quarters())
    }
    /// Setzt die Noten eines Takts in ihre Stimmen.
    fn bar(&mut self, index: usize, bar: usize, row: &mut Row, things: Vec<Thing>) {
        let whole = self.long(bar);
        let alone = things.len() == 1;
        let mut grace: BTreeMap<u8, Vec<Beat>> = BTreeMap::new();
        for mut thing in things {
            let mut lane = row.lanes[bar][&thing.voice];
            let lanes = &mut self.song.parts[row.part].bars[bar];
            let used = lanes[lane].quarters();
            let count = lanes[lane].beats.len();
            let key = (index, bar, thing.unit, thing.voice);
            if thing.grace {
                let own = grace.entry(thing.voice).or_default();
                self.spots.insert(key, (bar, lane, count, Some(own.len())));
                own.push(thing.beat);
                continue;
            }
            let mut beat = std::mem::take(&mut thing.beat);
            beat.grace = grace.remove(&thing.voice).unwrap_or_default();
            if beat.notes.is_empty() {
                if alone && beat.value.base <= 0 && beat.value.dots == 0 {
                    beat.gap = whole;
                } else if thing.hidden {
                    beat.gap = beat.quarters();
                }
                beat.blank = thing.hidden;
                let left = whole - thing.tick;
                if left < 0.01 {
                    continue;
                }
                if beat.quarters() > left + 1e-6 {
                    // Eine letzte Pause endet spätestens mit dem Takt.
                    match Value::of(left).first() {
                        Some(own) if beat.gap <= 0. => beat.value = *own,
                        _ => beat.gap = left,
                    }
                }
            } else if thing.hidden {
                self.song.lost.add("Ausgeblendete Noten");
            }
            // Noten zur selben Zeit sind ein Akkord oder brauchen Platz in
            // einer weiteren Stimme.
            if used > thing.tick + 0.03 {
                let last = lanes[lane].beats.last_mut();
                let from = used - last.as_ref().map_or(0., |b| b.quarters());
                if let Some(last) = last.filter(|b| {
                    (from - thing.tick).abs() < 0.03
                        && !b.notes.is_empty()
                        && !beat.notes.is_empty()
                        && b.value == beat.value
                }) {
                    last.notes.append(&mut beat.notes);
                    self.spots.insert(key, (bar, lane, count - 1, None));
                    continue;
                }
                let free = |l: &Lane| l.staff == row.staff && l.quarters() <= thing.tick + 0.03;
                let from = row.lanes[bar].len();
                lane = match lanes.iter().skip(from).position(free) {
                    Some(own) => own + from,
                    None => {
                        lanes.push(Lane {
                            staff: row.staff,
                            ..Lane::default()
                        });
                        lanes.len() - 1
                    }
                };
            }
            let gap = thing.tick - lanes[lane].quarters();
            if gap > 0.03 {
                lanes[lane].beats.push(Beat::space(gap));
            }
            self.spots
                .insert(key, (bar, lane, lanes[lane].beats.len(), None));
            lanes[lane].beats.push(beat);
        }
        if !grace.is_empty() {
            self.song.lost.add("Nachschläge am Ende");
        }
    }
}
/// Schreibweise einer Höhe auf einer Stufe, falls beides zusammenpasst.
fn spelled(written: i32, stage: i32) -> Option<(u8, i8, i8)> {
    let step = stage.rem_euclid(7);
    let alter = (written - STEPS[step as usize] + 6).rem_euclid(12) - 6;
    let octave = (written - alter).div_euclid(12) - 1;
    (alter.abs() <= 2).then_some((step as u8, alter as i8, octave as i8))
}

pub(super) fn is(data: &[u8]) -> bool {
    data.starts_with(b"OVSC")
}
pub(super) fn read(data: &[u8]) -> Read<Song> {
    let file = blocks(data)?;
    let count = file.bars.len();
    if count == 0 || file.tracks.is_empty() || file.music.len() != count * file.tracks.len() {
        return Err(BROKEN.into());
    }
    let mut reader = Reader {
        song: Song::default(),
        file,
        spots: BTreeMap::new(),
    };
    reader.titles()?;
    reader.heads()?;
    let mut rows = reader.rows()?;
    for (index, row) in rows.iter_mut().enumerate() {
        reader.notes(index, row)?;
    }
    for (index, row) in rows.iter().enumerate() {
        reader.signs(index, row)?;
    }
    reader.words(&rows).ok();
    for part in &mut reader.song.parts {
        for bar in &mut part.bars {
            if bar.iter().all(|l| l.beats.is_empty() && l.clef.is_none()) {
                bar.clear();
            }
        }
    }
    Ok(reader.song)
}
impl Reader<'_> {
    fn titles(&mut self) -> Read<()> {
        for data in std::mem::take(&mut self.file.titles) {
            let mut at = Data::new(data);
            let kind = at.u32()?;
            if !matches!(kind, 1 | 0x1_0000 | 0x2_0002 | 0x3_0001) {
                // Kopf- und Fußzeilen setzt Vélin selbst.
                continue;
            }
            at.skip(4)?;
            let mut lines = Vec::new();
            for item in 0..4 {
                if item > 0 {
                    at.skip(6)?;
                }
                let long = usize::from(at.u16()?);
                let own = text(at.take(long)?);
                if !own.is_empty() {
                    lines.push(own);
                }
            }
            let mut lines = lines.into_iter();
            let song = &mut self.song;
            match kind {
                1 => {
                    song.title = lines.next().unwrap_or_default();
                    song.subtitle = lines.next().unwrap_or_default();
                }
                0x1_0000 if song.lyricist.is_empty() => {
                    song.lyricist = lines.next().unwrap_or_default();
                }
                0x2_0002 => {
                    song.composer = lines.next().unwrap_or_default();
                    song.arranger = lines.next().unwrap_or_default();
                }
                0x3_0001 => song.rights = lines.next().unwrap_or_default(),
                _ => {}
            }
        }
        Ok(())
    }
    /// Taktarten, Striche, Tempo und Sprünge.
    fn heads(&mut self) -> Read<()> {
        let new = self.file.new;
        let first = self.file.staves.first().and_then(|s| s.get(8)).copied();
        // Nach der ersten Zeile richtet sich die klingende Tonart.
        let up = self.file.tracks[0].get(87).copied().unwrap_or(0);
        let sounding = |key: u8| super::capella::sounding_key(fifths(key), -up.cast_signed());
        let mut key = sounding(first.unwrap_or(0));
        let mut pace = 0.;
        let mut endings: Vec<(usize, usize, u16)> = Vec::new();
        for index in 0..self.file.bars.len() {
            let (own, more) = self.file.bars[index];
            for (kind, data) in entries(self.file.music[index])? {
                if kind == 0x17 {
                    key = sounding(*data.get(if new { 9 } else { 7 }).ok_or(BROKEN)?);
                }
            }
            let mut bar = Bar {
                key,
                ..Bar::default()
            };
            let mut at = Data::new(own);
            at.skip(3)?;
            let pickup = at.u8()? == 1;
            at.skip(4)?;
            let (left, right) = (at.u8()?, at.u8()?);
            let tempo = f64::from(at.u16()?) / if new { 100. } else { 1. };
            let long = f64::from(at.u16()?) / QUARTER;
            bar.open = left == 2;
            match right {
                1 => bar.line = Some(Line::Double),
                3 => bar.close = 2,
                4 => bar.line = Some(Line::Final),
                5 => bar.line = Some(Line::Dashed),
                _ => {}
            }
            let mut at = Data::new(more);
            let count = at.u16()?;
            bar.meter = (at.u8()?, at.u8()?);
            if bar.meter.0 == 0 || !bar.meter.1.is_power_of_two() || bar.meter.1 > 64 {
                return Err(BROKEN.into());
            }
            at.skip(34)?;
            if long > 0. && (long - bar.quarters()).abs() > 1e-3 {
                bar.length = Some(long.min(16.));
            }
            if tempo > 0. && (tempo - pace).abs() > 0.01 {
                bar.tempo.push((0., tempo, String::new()));
                pace = tempo;
            }
            for _ in 0..count {
                let long = usize::from(at.u16()?);
                let kind = at.u8()?;
                match kind {
                    // Diese beiden nennen eine feste Länge ohne ihren Text.
                    0x31 | 0x32 => {
                        at.skip(3)?;
                        head(&mut at, new)?;
                        if kind == 0x31 {
                            let own = at.u8()?;
                            at.skip(32)?;
                            let long = usize::from(at.u16()?);
                            at.skip(long + usize::from(long % 2 == 0))?;
                            bar.jumps.extend(match own {
                                0 => Some(Jump::Segno),
                                1 => Some(Jump::Coda),
                                2 => Some(Jump::ToCoda),
                                3 | 4 => Some(Jump::DalSegno),
                                5 | 6 => Some(Jump::DaCapo),
                                7 => Some(Jump::Fine),
                                _ => None,
                            });
                        } else {
                            at.skip(6)?;
                            let far = usize::from(at.u16()?);
                            at.skip(22)?;
                            let long = usize::from(at.u8()?);
                            let own = text(at.take(long)?);
                            at.skip(usize::from(long % 2 == 0))?;
                            let bits = own
                                .split(|c: char| !c.is_ascii_digit())
                                .filter_map(|n| n.parse::<u32>().ok())
                                .filter(|n| (1..=16).contains(n))
                                .fold(0, |all, n| all | 1 << (n - 1));
                            endings.push((index, index + far.max(1), bits));
                        }
                    }
                    0x0a => at.skip(long.checked_sub(1).ok_or(BROKEN)?)?,
                    _ => {
                        let own = at.take(long.checked_sub(7).ok_or(BROKEN)?)?;
                        self.conductor(kind, own, &mut bar, &mut pace)?;
                    }
                }
            }
            if index == 0 && (pickup || bar.length.is_some_and(|l| l < bar.quarters())) {
                self.song.pickup = true;
            }
            self.song.bars.push(bar);
        }
        for (from, to, bits) in endings {
            for bar in self.song.bars.iter_mut().take(to).skip(from) {
                bar.ending |= bits;
            }
        }
        Ok(())
    }
    /// Ein Eintrag der Leitzeile über den Takten.
    fn conductor(&mut self, kind: u8, data: &[u8], bar: &mut Bar, pace: &mut f64) -> Read<()> {
        let new = self.file.new;
        let mut at = Data::new(data);
        match kind {
            0x1c => {
                at.skip(3)?;
                let place = head(&mut at, new)?;
                let look = at.u8()?;
                at.skip(if new { 3 } else { 1 })?;
                let mut tempo = f64::from(at.u16()?) / if new { 100. } else { 1. };
                at.skip(if new { 20 } else { 22 })?;
                let words = text(at.take(31)?);
                tempo *= 2_f64.powi(3 - i32::from((look & 0xf).min(9)));
                if look & 0x20 != 0 {
                    tempo *= 1.5;
                }
                let place = (f64::from(place.tick) / QUARTER).max(0.);
                if tempo > 0. {
                    bar.tempo.retain(|t| (t.0 - place).abs() > 1e-3);
                    let words = if look & 0x80 != 0 {
                        words
                    } else {
                        String::new()
                    };
                    bar.tempo.push((place, tempo, words));
                    *pace = tempo;
                }
            }
            0x1d => {
                let (sort, _, own) = words(data, new)?;
                if sort == 2 && bar.section.is_empty() {
                    bar.section = own;
                } else if !own.is_empty() {
                    bar.words.push(own);
                }
            }
            0x25 => {
                let own = text(data.get(if new { 35 } else { 33 }..).unwrap_or_default());
                if !own.is_empty() {
                    bar.words.push(own);
                }
            }
            0x30 => {
                at.skip(if new { 12 } else { 10 })?;
                let times = at.u8()?;
                if bar.close > 0 && times > 1 {
                    bar.close = times.min(99);
                }
            }
            _ => {}
        }
        Ok(())
    }
}
/// Art, Stelle und Inhalt eines freien Textes.
fn words(data: &[u8], new: bool) -> Read<(u8, f64, String)> {
    let mut at = Data::new(data);
    at.skip(3)?;
    let place = head(&mut at, new)?;
    let sort = at.u8()? & 0xf;
    at.skip(31)?;
    let long = usize::from(at.u16()?);
    let own = text(at.take(long)?);
    let own = own.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok((sort, f64::from(place.tick) / QUARTER, own))
}

impl Reader<'_> {
    /// Verteilt die Zeilen auf Instrumente und liest deren Kopf.
    fn rows(&mut self) -> Read<Vec<Row>> {
        let count = self.file.bars.len();
        let mut rows: Vec<Row> = Vec::new();
        let mut joins = false;
        for (index, data) in self.file.tracks.clone().into_iter().enumerate() {
            let mut at = Data::new(data);
            let name = text(at.take(32)?);
            let short = text(at.take(32)?);
            at.skip(9)?;
            let program = at.u8()? & 0x7f;
            at.skip(13)?;
            // Halbtöne vom Klang zur Schrift.
            let up = at.i8()?;
            at.skip(2)?;
            let first = at.u8()?;
            let staff = self.file.staves.get(index).copied().unwrap_or_default();
            let clef_kind = staff.get(7).copied().unwrap_or(first);
            let drums = matches!(clef_kind, 11 | 12);
            // Eine geschweifte Klammer über zwei Zeilen ist ein Klavier.
            let far = if self.file.new { 52 } else { 44 };
            let joined = joins;
            joins = !joined && staff.get(far) == Some(&1) && staff.get(far + 1) == Some(&1);
            let sounds = if up.abs() <= 36 { -up } else { 0 };
            let joined = joined && rows.last().is_some_and(|r| r.sounds == sounds);
            let own = clef(clef_kind).0;
            let (part, staff) = if joined {
                let part = self.song.parts.len() - 1;
                self.song.parts[part].clefs.push(own);
                (part, 1)
            } else {
                self.song.parts.push(Part {
                    name,
                    short,
                    program: Some(program),
                    drums,
                    sounds: if drums { 0 } else { sounds },
                    clefs: vec![own],
                    ..Part::default()
                });
                (self.song.parts.len() - 1, 0)
            };
            let before = rows.last().filter(|_| joined).map_or(0, |r| r.wide);
            let mut lanes: Vec<BTreeMap<u8, usize>> = vec![BTreeMap::new(); count];
            for (bar, own) in lanes.iter_mut().enumerate() {
                for (kind, data) in entries(self.file.music[index * count + bar])? {
                    if matches!(kind, 0x70 | 0x80 | 0x90) {
                        own.insert(data.get(2).ok_or(BROKEN)? & 7, 0);
                    }
                }
            }
            // Bis zu vier Stimmen behalten ihren Platz im ganzen Stück, mehr
            // rücken in jedem Takt zusammen.
            let all: BTreeMap<u8, usize> = lanes.iter().flatten().map(|l| (*l.0, 0)).collect();
            if all.len() <= 4 {
                lanes.fill(all);
            }
            for own in &mut lanes {
                for (lane, own) in own.values_mut().enumerate() {
                    *own = before + lane;
                }
            }
            let wide = lanes.iter().map(BTreeMap::len).max().unwrap_or(0);
            rows.push(Row {
                part,
                staff,
                clef: clef_kind,
                drums: self.song.parts[part].drums,
                sounds: self.song.parts[part].sounds,
                lanes,
                wide,
            });
        }
        // Jeder Takt bekommt die Stimmen aller Zeilen seines Instruments.
        for (index, part) in self.song.parts.iter_mut().enumerate() {
            let lanes = rows.iter().filter(|r| r.part == index);
            let lanes: Vec<Lane> = lanes
                .flat_map(|r| std::iter::repeat_n(r.staff, r.wide))
                .map(|staff| Lane {
                    staff,
                    ..Lane::default()
                })
                .collect();
            part.bars = vec![lanes; count];
        }
        Ok(rows)
    }
    fn notes(&mut self, index: usize, row: &mut Row) -> Read<()> {
        let new = self.file.new;
        let count = self.file.bars.len();
        let mut current = row.clef;
        for bar in 0..count {
            let entries = entries(self.file.music[index * count + bar])?;
            let mut clefs = Vec::new();
            for (kind, data) in &entries {
                if *kind == 0x12 {
                    let mut at = Data::new(data);
                    at.skip(3)?;
                    let place = head(&mut at, new)?;
                    clefs.push((place.tick, at.u8()?));
                }
            }
            let mut things = Vec::new();
            for (kind, data) in entries {
                if !matches!(kind, 0x70 | 0x80 | 0x90) {
                    continue;
                }
                let mut at = Data::new(data);
                at.skip(3)?;
                let tick = head(&mut at, new)?.tick;
                let own = clefs.iter().rfind(|c| c.0 <= tick).map_or(current, |c| c.1);
                things.push(self.note(kind, data, row, clef(own).1)?);
            }
            self.bar(index, bar, row, things);
            for (tick, own) in clefs {
                // Mitten im Takt gilt der Schlüssel erst ab dem nächsten.
                let bar = if tick > 0 { bar + 1 } else { bar };
                let lanes = self.song.parts[row.part].bars.get_mut(bar);
                let lane = lanes.and_then(|l| l.iter_mut().find(|l| l.staff == row.staff));
                if let Some(lane) = lane.filter(|_| own != current) {
                    lane.clef = Some(clef(own).0);
                }
                current = own;
            }
        }
        Ok(())
    }
    /// Der Einsatz einer Zeile an oder vor einer Stelle.
    fn near(&mut self, row: &Row, bar: usize, at: f64) -> Option<&mut Beat> {
        let lanes = self.song.parts[row.part].bars.get_mut(bar)?;
        let own = |l: &Lane| l.staff == row.staff;
        if !lanes.iter().any(own) {
            lanes.push(Lane {
                staff: row.staff,
                ..Lane::default()
            });
        }
        let lane = lanes
            .iter()
            .position(|l| own(l) && !l.beats.is_empty())
            .or_else(|| lanes.iter().position(own))?;
        let beats = &mut lanes[lane].beats;
        if beats.is_empty() {
            let bar = &self.song.bars[bar];
            beats.push(Beat {
                gap: bar.length.unwrap_or_else(|| bar.quarters()),
                ..Beat::default()
            });
        }
        let mut now = 0.;
        let mut own = 0;
        for (i, beat) in beats.iter().enumerate() {
            if now > at + 0.03 {
                break;
            }
            own = i;
            now += beat.quarters();
        }
        beats.get_mut(own)
    }
    fn spot(&self, row: usize, bar: usize, unit: i16, voice: u8) -> Option<Spot> {
        let own = |voice| self.spots.get(&(row, bar, unit, voice)).copied();
        own(voice).or_else(|| (0..8).find_map(own))
    }
    /// Zeit der ersten Note ab einer Stelle auf dem Papier. Die Einheiten
    /// folgen dem Notenbild und laufen nicht gleichmäßig.
    fn time(&self, row: usize, part: usize, bar: usize, unit: i16) -> f64 {
        let range = (row, bar, unit, 0)..(row, bar, i16::MAX, 8);
        let spot = self.spots.range(range).next();
        let lanes = self.song.parts[part].bars.get(bar);
        let own = spot.and_then(|s| lanes?.get(s.1.1).map(|l| (l, s.1.2)));
        own.map_or(f64::MAX, |(lane, count)| {
            lane.beats.iter().take(count).map(Beat::quarters).sum()
        })
    }
    fn beat(&mut self, part: usize, spot: Spot) -> &mut Beat {
        let own = &mut self.song.parts[part].bars[spot.0][spot.1].beats[spot.2];
        match spot.3 {
            Some(grace) => &mut own.grace[grace],
            None => own,
        }
    }
}
fn say(beat: &mut Beat, own: &str) {
    if !own.is_empty() {
        if !beat.text.is_empty() {
            beat.text.push(' ');
        }
        beat.text += own;
    }
}
impl Reader<'_> {
    /// Alles, was an den Noten hängt oder mehrere verbindet.
    fn signs(&mut self, index: usize, row: &Row) -> Read<()> {
        let count = self.file.bars.len();
        for bar in 0..count {
            for (kind, data) in entries(self.file.music[index * count + bar])? {
                if matches!(
                    kind,
                    0x70 | 0x80 | 0x90 | 0x10 | 0x12 | 0x17 | 0x27 | 0xff | 0
                ) {
                    continue;
                }
                self.entry(index, row, bar, kind, data)?;
            }
        }
        Ok(())
    }
    fn entry(&mut self, index: usize, row: &Row, bar: usize, kind: u8, data: &[u8]) -> Read<()> {
        let new = self.file.new;
        let mut at = Data::new(data);
        at.skip(2)?;
        let voice = at.u8()? & 7;
        let place = head(&mut at, new)?;
        let tick = (f64::from(place.tick) / QUARTER).max(0.);
        match kind {
            0x11 => {
                // Am Ende des Takts gehört das Zeichen zum nächsten.
                let long = self.long(bar);
                let over = tick > long - 0.01 && bar + 1 < self.song.bars.len();
                let (bar, tick) = if over {
                    (bar + 1, tick - long)
                } else {
                    (bar, tick)
                };
                let look = at.u8()?;
                at.skip(3)?;
                let own = quality(at.u16()?);
                let alter = |bits: u8| match bits {
                    1 => "#",
                    2 => "b",
                    _ => "",
                };
                let name = |step: i8| char::from(b"CDEFGAB"[usize::from(step.unsigned_abs()) % 7]);
                let (root, bass) = (at.i8()?, at.i8()?);
                let mut own = format!("{}{}{own}", name(root), alter(look >> 3 & 3));
                if look & 0x80 != 0 {
                    let low = format!("{}{}", name(bass), alter(look & 3));
                    if low != format!("{}{}", name(root), alter(look >> 3 & 3)) {
                        own = format!("{own}/{low}");
                    }
                }
                self.chord(row, bar, tick, own);
            }
            0x13 => {
                let look = at.u8()?;
                at.skip(3)?;
                let louder = match look >> 4 {
                    2 | 6 if look & 8 == 0 => {
                        at.skip(8)?;
                        let own = text(if new {
                            at.rest().get(18..).unwrap_or_default()
                        } else {
                            &[]
                        });
                        let own = match own.as_str() {
                            "" if look >> 4 == 2 => "cresc.",
                            "" => "dim.",
                            own => own,
                        };
                        if let Some(beat) = self.near(row, bar, tick) {
                            say(beat, own);
                        }
                        return Ok(());
                    }
                    4 => false,
                    _ => true,
                };
                at.skip(4)?;
                let end = bar + usize::from(at.u16()?);
                let last = at.i16()?;
                let double = look & 8 != 0;
                // Die Gabel folgt dem Papier, ihre Zeit stimmt oft nicht.
                let tick = self.time(index, row.part, bar, place.unit);
                self.wedge(
                    row,
                    (bar, tick),
                    (end, self.time(index, row.part, end, last)),
                    louder,
                    double,
                );
            }
            0x14 => {
                at.skip(2)?;
                const NAMES: [&str; 16] = [
                    "pppp", "ppp", "pp", "p", "mp", "mf", "f", "ff", "fff", "ffff", "sf", "fz",
                    "sfz", "sffz", "fp", "sfp",
                ];
                let own = NAMES[usize::from(at.u8()? & 0xf)];
                if let Some(beat) = self.near(row, bar, tick) {
                    beat.dynamic = own;
                }
            }
            0x15 => match self.spot(index, bar, place.unit, voice) {
                Some(spot) => {
                    if let Some(note) = self.beat(row.part, spot).notes.first_mut() {
                        note.slide = true;
                    }
                }
                None => self.song.lost.add("Bindungen und Rutscher ohne Ziel"),
            },
            0x16 => {
                at.skip(6)?;
                match at.u8()? {
                    own @ (0x8d | 0x8e) => {
                        let part = &mut self.song.parts[row.part];
                        part.again.insert(bar, own - 0x8c);
                    }
                    own => {
                        let mut song = std::mem::take(&mut self.song.lost);
                        let mut scratch = Song {
                            lost: std::mem::take(&mut song),
                            ..Song::default()
                        };
                        if let Some(beat) = self.near(row, bar, tick) {
                            sign(placed_sign(own), beat, &mut scratch);
                        }
                        self.song.lost = scratch.lost;
                    }
                }
            }
            0x18 => {
                at.skip(13)?;
                let verse = usize::from(at.u8()?);
                if new {
                    at.skip(6)?;
                }
                let own = text(at.rest());
                if let Some(spot) = self.spot(index, bar, place.unit, voice) {
                    sing(self.beat(row.part, spot), verse, &own);
                }
            }
            0x19 => {
                let shape = at.u8()? & 0xf;
                at.skip(3)?;
                at.skip(4)?;
                let (long, end) = (at.u16()?, at.u16()?);
                let by = [1, -1, 2, -2][usize::from(shape & 3)];
                let _ = long;
                let from = if shape & 0xc == 4 { 0. } else { tick };
                let to = if shape & 4 != 0 {
                    f64::from(end) / QUARTER
                } else {
                    f64::MAX
                };
                self.each(row, (bar, from), (bar, to), |beat| beat.ottava = by);
            }
            0x1b => {
                at.skip(6)?;
                let (far, unit) = (usize::from(at.u16()?), at.i16()?);
                let from = self.spot(index, bar, place.unit, voice);
                let to = self.spot(index, bar + far, unit, voice);
                match (from, to) {
                    (Some(from), Some(to)) if from != to => {
                        self.beat(row.part, from).slurs.0 += 1;
                        self.beat(row.part, to).slurs.1 += 1;
                    }
                    _ => self.song.lost.add("Bögen ohne Ziel"),
                }
            }
            0x1d => {
                let (sort, _, own) = words(data, new)?;
                if sort == 2 && self.song.bars[bar].section.is_empty() {
                    self.song.bars[bar].section = own;
                } else if let Some(beat) = self.near(row, bar, tick) {
                    say(beat, &own);
                }
            }
            0x25 => {
                let own = text(data.get(if new { 35 } else { 33 }..).unwrap_or_default());
                if let Some(beat) = self.near(row, bar, tick) {
                    say(beat, &own);
                }
            }
            // Haltebögen und Teilungen stehen schon an den Noten.
            0x1e | 0x1f => {}
            0x23 => self.song.lost.add("Pedal und gestrichelte Linien"),
            0xab..=0xae => self.song.lost.add("MIDI-Steuerdaten"),
            _ => self.song.lost.add("Grafikobjekte"),
        }
        Ok(())
    }
    /// Ein Akkord an seiner Note, in der ersten Zeile auch zwischen Noten.
    fn chord(&mut self, row: &Row, bar: usize, at: f64, own: String) {
        let lanes = &self.song.parts[row.part].bars[bar];
        let mut lanes = lanes.iter().filter(|l| l.staff == row.staff);
        let exact = lanes.next().is_some_and(|lane| {
            let mut now = 0.;
            lane.beats.iter().any(|b| {
                let own = f64::abs(now - at) < 0.03;
                now += b.quarters();
                own
            })
        });
        if !exact && row.part == 0 {
            self.song.bars[bar].chords.push((at, own));
        } else if let Some(beat) = self.near(row, bar, at) {
            if beat.chord.is_empty() {
                beat.chord = own;
            } else {
                self.song.bars[bar].chords.push((at, own));
            }
        }
    }
    /// Ändert alle Einsätze der ersten Stimme zwischen zwei Stellen.
    fn each(
        &mut self,
        row: &Row,
        from: (usize, f64),
        to: (usize, f64),
        mut change: impl FnMut(&mut Beat),
    ) {
        let bars = self.song.parts[row.part].bars.iter_mut().enumerate();
        for (bar, lanes) in bars.take(to.0 + 1).skip(from.0) {
            let mut lanes = lanes.iter_mut();
            let Some(lane) = lanes.find(|l| l.staff == row.staff && !l.beats.is_empty()) else {
                continue;
            };
            let mut at = 0.;
            for beat in &mut lane.beats {
                if (bar > from.0 || at > from.1 - 0.03) && (bar < to.0 || at < to.1 - 0.03) {
                    change(beat);
                }
                at += beat.quarters();
            }
        }
    }
    fn wedge(
        &mut self,
        row: &Row,
        from: (usize, f64),
        to: (usize, f64),
        louder: bool,
        double: bool,
    ) {
        let mut all = 0;
        self.each(row, from, to, |_| all += 1);
        let mut now = 0;
        self.each(row, from, to, |beat| {
            beat.wedge = Some(if double { now * 2 < all } else { louder });
            now += 1;
        });
        if all == 0 {
            // Kürzer als eine Note: sie trägt die Gabel allein.
            if let Some(beat) = self.near(row, from.0, from.1) {
                beat.wedge = Some(louder);
            }
        }
    }
    /// Der eigene Block der Liedtexte: Wörter für die Noten einer Stimme.
    fn words(&mut self, rows: &[Row]) -> Read<()> {
        let Some(data) = self.file.lyrics else {
            return Ok(());
        };
        let mut at = Data::new(data);
        at.skip(4)?;
        for _ in 0..at.u16()? {
            at.skip(4)?;
            let (voice, verse, track) = (at.u8()?, usize::from(at.u8()?), usize::from(at.u8()?));
            at.skip(1)?;
            let bar = usize::from(at.u16()?);
            let count = usize::from(at.u16()?);
            let long = usize::from(at.u16()?);
            at.skip(38)?;
            let mut own = String::new();
            if long > 0 {
                own = text(at.take(long)?);
                at.skip(10 + 8 * count)?;
            }
            let Some(row) = rows.get(track) else {
                continue;
            };
            let from = (track, bar, i16::MIN, 0);
            let to = (track, usize::MAX, i16::MAX, 8);
            let spots: Vec<Spot> = self
                .spots
                .range(from..to)
                .filter(|(key, spot)| key.3 == voice && spot.3.is_none())
                .map(|s| *s.1)
                .collect();
            let mut words = own.split_whitespace();
            for spot in spots {
                let beat = self.beat(row.part, spot);
                if beat.lyric.len() <= verse || beat.lyric[verse].0.is_empty() {
                    continue;
                }
                let Some(word) = words.next() else {
                    break;
                };
                beat.lyric[verse].0.clear();
                sing(beat, verse, word);
            }
        }
        Ok(())
    }
}
/// Eine Silbe, ein Strich am Ende verbindet sie mit der nächsten.
fn sing(beat: &mut Beat, verse: usize, own: &str) {
    if verse > 15 || beat.notes.is_empty() {
        return;
    }
    while beat.lyric.len() <= verse {
        beat.lyric.push((String::new(), false));
    }
    let goes = own.len() > 1 && own.ends_with('-');
    let own = if goes { &own[..own.len() - 1] } else { own };
    beat.lyric[verse] = (own.to_owned(), goes);
}
