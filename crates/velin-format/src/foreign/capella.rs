//! Capella: die Binärfassung bis Version 3 (CAP) und CapXML (CAPX).
//!
//! Beide beschreiben Systeme mit Zeilen und Stimmen ohne eigene Takte. Die
//! Takte ergeben sich aus Taktart und ausdrücklichen Taktstrichen.
use super::bytes::{Bytes, latin};
use super::song::{Bar, Beat, Clef, Lane, Line, Note, Part, Song, Value};
use crate::xml::{Node, parse};
use std::collections::BTreeMap;
use std::io::Read as _;

type Read<T> = Result<T, String>;
const BROKEN: &str = "Die Datei ist beschädigt.";
/// Schritte je Viertel, mit denen Zeiten verglichen werden.
const STEP: f64 = 40320.;
const STEPS: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

#[derive(Default)]
struct File {
    rows: Vec<Row>,
    /// Klammern: von, bis, geschweift.
    brackets: Vec<(usize, usize, bool)>,
    page: Vec<Draw>,
    systems: Vec<System>,
    composer: String,
}
#[derive(Clone, Default)]
struct Row {
    id: String,
    name: String,
    short: String,
    program: u8,
    drums: bool,
    transpose: i8,
    /// Tasten des Schlagzeugs ab einer ersten.
    keys: (u8, Vec<u8>),
}
/// Zeile, Taktart am Anfang und Stimmen.
type Staff = (usize, (u8, u8), Vec<Vec<Thing>>);
#[derive(Default)]
struct System {
    tempo: f64,
    /// Zeile, Taktart am Anfang und Stimmen.
    staves: Vec<Staff>,
}
enum Thing {
    Beat(Box<Own>),
    Clef(Option<Clef>),
    Key(i8),
    Meter((u8, u8)),
    Line(Stroke),
}
#[derive(Clone, Copy, PartialEq)]
enum Stroke {
    Plain,
    Double,
    End,
    Close,
    Open,
    Both,
    Dashed,
}
impl Stroke {
    fn of(code: u8) -> Self {
        let all = [
            Self::Plain,
            Self::Double,
            Self::End,
            Self::Close,
            Self::Open,
            Self::Both,
            Self::Dashed,
        ];
        all.get(usize::from(code)).copied().unwrap_or(Self::Plain)
    }
}
/// Ton: Stufe und Oktave, wo sie die Datei nennt, sonst die Lage zur Zeile.
#[derive(Clone, Copy)]
enum Tone {
    Named(u8, i8),
    Placed(i32),
}
/// Eine Note oder Pause der Datei.
#[derive(Default)]
struct Own {
    value: Value,
    /// Ohne Dauer, also ein Vorschlag oder nur ein Halter für Zeichen.
    light: bool,
    hidden: bool,
    /// Pause über ganze Takte.
    bars: u32,
    tones: Vec<(Tone, i8, bool)>,
    holds: bool,
    tremolo: u8,
    articulation: u8,
    lyric: Vec<(String, bool)>,
    draws: Vec<Draw>,
    across: bool,
}
/// Zeichen an einer Note und wie viele weitere Noten es umfasst.
struct Draw {
    range: usize,
    kind: Kind,
}
enum Kind {
    Slur,
    Wedge(bool),
    Ending(u8, u8),
    Trill(bool),
    Text(Text),
    Chord(String),
    Rich(String),
    /// Klammer einer Teilung.
    Group,
    Quiet,
    Lost,
}
#[derive(Default)]
struct Text {
    font: String,
    size: f64,
    align: u8,
    high: f64,
    text: String,
}
/// Teilung nach der Zahl der Noten, der Dreiergruppe und der Verlängerung.
fn ratio(count: u8, triple: bool, longer: bool) -> (u8, u8) {
    if !(1..=15).contains(&count) {
        return (1, 1);
    }
    // Zwei gegen drei liegt unter der ersten Zweierpotenz.
    let power = match (triple, count) {
        (true, 1) => -2,
        (true, 2) => -1,
        (true, own) => (own / 3).ilog2() as i32,
        (false, own) => own.ilog2() as i32,
    };
    let normal = 1_u8 << (power + i32::from(longer)).max(0);
    (count, if triple { 3 * normal } else { normal })
}

struct Bin<'a> {
    data: Bytes<'a>,
    fonts: Vec<(String, f64)>,
}
impl Bin<'_> {
    fn u8(&mut self) -> Read<u8> {
        self.data.u8()
    }
    /// Zahl ab 0 in einem, drei oder fünf Bytes.
    fn many(&mut self) -> Read<usize> {
        Ok(match self.u8()? {
            254 => usize::from(self.data.u16()?),
            255 => usize::try_from(self.data.i32()?).map_err(|_| BROKEN)?,
            own => usize::from(own),
        })
    }
    /// Anzahl von Dingen, die noch in die Datei passen müssen.
    fn count(&mut self) -> Read<usize> {
        let own = self.many()?;
        if own > self.data.left() {
            return Err(BROKEN.into());
        }
        Ok(own)
    }
    fn int(&mut self) -> Read<i32> {
        Ok(match self.data.i8()? {
            -128 => i32::from(self.data.u16()?.cast_signed()),
            127 => self.data.i32()?,
            own => i32::from(own),
        })
    }
    fn text(&mut self) -> Read<String> {
        let long = self.count()?;
        Ok(latin(self.data.take(long)?).replace('\r', ""))
    }
    fn color(&mut self) -> Read<()> {
        match self.u8()? {
            0..16 => Ok(()),
            255 => self.data.skip(3),
            _ => Err(BROKEN.into()),
        }
    }
    fn font(&mut self) -> Read<(String, f64)> {
        let index = self.many()?;
        if index > 0 {
            return Ok(self.fonts.get(index - 1).cloned().unwrap_or_default());
        }
        let size = f64::from(self.data.i32()?) / 1000.;
        self.data.skip(4 * 4 + 8)?;
        self.color()?;
        let own = (self.text()?, size);
        self.fonts.push(own.clone());
        Ok(own)
    }
    fn extra(&mut self) -> Read<()> {
        let count = self.u8()?;
        self.data.skip(usize::from(count))
    }
    fn point(&mut self) -> Read<(i32, i32)> {
        Ok((self.int()?, self.int()?))
    }
    /// Linien einer Zeile: eine, fünf oder ein eigenes Bild.
    fn lines(&mut self) -> Read<()> {
        match self.u8()? {
            1 | 2 => Ok(()),
            _ => self.data.skip(11),
        }
    }
    fn head(&mut self) -> Read<usize> {
        self.data.skip(4)?;
        self.int()?;
        Ok(usize::from(self.data.u16()? & 0xfff))
    }
    fn stroke(&mut self) -> Read<()> {
        self.point()?;
        self.point()?;
        self.color()?;
        self.data.skip(1)
    }
    fn draws(&mut self, deep: usize) -> Read<Vec<Draw>> {
        if deep > 12 {
            return Err(BROKEN.into());
        }
        let count = self.count()?;
        let mut all = Vec::new();
        for _ in 0..count {
            let sort = self.u8()?;
            let range = self.head()?;
            let kind = match sort {
                0 => {
                    self.point()?;
                    all.extend(self.draws(deep + 1)?);
                    continue;
                }
                1 => {
                    self.point()?;
                    self.u8()?;
                    let own = self.draws(deep + 1)?;
                    self.int()?;
                    // Je Vorzeichen steht eine Fassung da, alle gleich lang.
                    Kind::Chord(chord(own.first()))
                }
                2 | 4 => {
                    self.point()?;
                    self.int()?;
                    self.int()?;
                    let long = self.count()?;
                    let own = self.data.take(long)?;
                    match sort {
                        4 => Kind::Rich(plain(&latin(own))),
                        _ => Kind::Lost,
                    }
                }
                3 => {
                    let (_, high) = self.point()?;
                    let align = self.u8()?;
                    let (font, size) = self.font()?;
                    Kind::Text(Text {
                        font,
                        size,
                        align,
                        high: f64::from(high) / 32.,
                        text: self.text()?,
                    })
                }
                5 => {
                    self.stroke()?;
                    self.int()?;
                    self.u8()?;
                    self.color()?;
                    Kind::Lost
                }
                6 => {
                    self.stroke()?;
                    Kind::Lost
                }
                7 => {
                    for _ in 0..self.count()? {
                        self.point()?;
                    }
                    self.data.skip(2)?;
                    self.color()?;
                    self.color()?;
                    Kind::Lost
                }
                8 => {
                    self.stroke()?;
                    self.data.skip(2)?;
                    Kind::Lost
                }
                9 => {
                    for _ in 0..4 {
                        self.point()?;
                    }
                    self.color()?;
                    self.data.skip(4)?;
                    Kind::Slur
                }
                10 => {
                    self.point()?;
                    self.int()?;
                    self.color()?;
                    self.lines()?;
                    Kind::Quiet
                }
                11 => {
                    self.stroke()?;
                    Kind::Wedge(self.u8()? & 0x80 == 0)
                }
                12 => {
                    self.point()?;
                    self.int()?;
                    self.color()?;
                    self.u8()?;
                    let own = self.u8()?;
                    Kind::Ending(own & 15, own >> 4)
                }
                13 => {
                    self.stroke()?;
                    self.data.skip(2)?;
                    Kind::Group
                }
                14 => {
                    self.point()?;
                    self.color()?;
                    self.data.skip(6)?;
                    Kind::Lost
                }
                15 => {
                    self.point()?;
                    self.int()?;
                    self.color()?;
                    Kind::Trill(self.u8()? != 0)
                }
                _ => return Err(BROKEN.into()),
            };
            all.push(Draw { range, kind });
        }
        Ok(all)
    }
    fn duration(&mut self) -> Read<Own> {
        let flags = self.u8()?;
        if flags & 0x40 != 0 {
            self.color()?;
        }
        let more = self.u8()?;
        let base = match more & 15 {
            own @ 0..9 => own as i8,
            9 => -1,
            _ => 0,
        };
        let mut value = Value::new(base);
        value.dots = flags & 3;
        if more & 0x10 != 0 {
            self.int()?;
        }
        if more & 0x20 != 0 {
            let own = self.u8()?;
            value.ratio = ratio(own & 15, own & 0x10 != 0, own & 0x20 != 0);
        }
        let draws = match more & 0x40 {
            0 => Vec::new(),
            _ => self.draws(0)?,
        };
        Ok(Own {
            value,
            light: flags & 4 != 0,
            hidden: flags & 0x20 != 0,
            draws,
            ..Own::default()
        })
    }
    fn rest(&mut self) -> Read<Own> {
        let mut own = self.duration()?;
        let flags = self.u8()?;
        if flags & 1 != 0 {
            own.bars = self.many()?.min(999) as u32;
        }
        if flags & 4 != 0 {
            self.int()?;
        }
        Ok(own)
    }
    fn chord(&mut self) -> Read<Own> {
        let mut own = self.duration()?;
        let flags = self.u8()?;
        if flags & 1 != 0 {
            self.u8()?;
        }
        own.across = flags & 2 != 0 && self.u8()? != 0;
        if flags & 4 != 0 {
            self.data.skip(2)?;
        }
        if flags & 8 != 0 {
            own.tremolo = self.u8()?;
            own.articulation = self.u8()?;
        }
        if flags & 0x10 != 0 {
            own.holds = self.u8()? & 2 != 0;
        }
        if flags & 0x20 != 0 {
            self.data.skip(2)?;
        }
        if flags & 0x40 != 0 {
            for _ in 0..self.count()? {
                let mut verse = (String::new(), false);
                if self.u8()? != 0 {
                    let kind = self.u8()?;
                    verse.1 = kind & 4 != 0;
                    if kind & 8 != 0 {
                        self.text()?;
                    }
                    if kind & 16 != 0 {
                        verse.0 = self.text()?;
                    }
                }
                own.lyric.push(verse);
            }
        }
        for _ in 0..self.count()? {
            let code = self.data.i8()?;
            // Ein eigenes Vorzeichen vertauscht das oberste Bit.
            let high = if (code as u8) >> 7 == (code as u8) >> 6 & 1 {
                code
            } else {
                code ^ -128
            };
            let kind = self.u8()?;
            let alter = (kind >> 3 & 7) as i8 - 2;
            let own_tone = (Tone::Placed(i32::from(high)), alter, kind & 7 == 6);
            own.tones.push(own_tone);
        }
        Ok(own)
    }
    fn row(&mut self) -> Read<Row> {
        self.u8()?;
        self.lines()?;
        self.u8()?;
        for _ in 0..3 {
            self.int()?;
        }
        self.data.skip(3)?;
        let flags = self.u8()?;
        let mut row = Row {
            drums: flags & 1 != 0,
            ..Row::default()
        };
        for bit in [2, 4] {
            if flags & bit != 0 {
                let first = self.u8()?;
                let count = usize::from(self.u8()?);
                let own = self.data.take(count)?;
                if bit == 4 {
                    row.keys = (first, own.to_vec());
                }
            }
        }
        row.program = self.int()?.clamp(0, 127) as u8;
        self.int()?;
        row.transpose = self.int()?.clamp(-36, 36) as i8;
        row.id = self.text()?;
        row.name = self.text()?;
        row.short = self.text()?;
        self.text()?;
        self.text()?;
        Ok(row)
    }
    fn meter(&mut self) -> Read<(u8, u8)> {
        let (count, unit) = (self.u8()?, self.u8()? & 0x7f);
        Ok(match unit {
            1..=8 if count > 0 => (count, 1 << (unit - 1)),
            _ => (4, 4),
        })
    }
    fn mark(&mut self, wanted: u8) -> Read<()> {
        if self.u8()? == wanted {
            Ok(())
        } else {
            Err(BROKEN.into())
        }
    }
    fn voice(&mut self) -> Read<Vec<Thing>> {
        self.mark(b'C')?;
        self.data.skip(2)?;
        self.font()?;
        self.u8()?;
        self.extra()?;
        let mut all = Vec::new();
        for _ in 0..self.count()? {
            let sort = self.u8()?;
            self.extra()?;
            if !matches!(sort, 0 | 1 | 7) {
                self.color()?;
            }
            all.push(match sort {
                0 => Thing::Beat(Box::new(self.rest()?)),
                1 => Thing::Beat(Box::new(self.chord()?)),
                2 => {
                    let own = self.u8()?;
                    let octave = 1 - (own >> 6) as i8;
                    let line = 5_u8.saturating_sub(own >> 3 & 7).max(1);
                    Thing::Clef(match own & 7 {
                        0 => Some(('G', line, octave)),
                        1 => Some(('C', line, octave)),
                        2 => Some(('F', line, octave)),
                        3 => Some(('P', 2, 0)),
                        _ => None,
                    })
                }
                3 => {
                    let own = self.u8()?;
                    if own > 14 {
                        return Err(BROKEN.into());
                    }
                    Thing::Key(own as i8 - 7)
                }
                4 => Thing::Meter(self.meter()?),
                5 => Thing::Line(Stroke::of(self.u8()? & 15)),
                7 => {
                    self.chord()?;
                    continue;
                }
                _ => return Err(BROKEN.into()),
            });
        }
        Ok(all)
    }
    fn file(&mut self) -> Read<File> {
        self.data.skip(8)?;
        let mut file = File {
            composer: self.text()?,
            ..File::default()
        };
        for _ in 0..2 {
            self.text()?;
        }
        self.many()?;
        self.many()?;
        self.u8()?;
        for _ in 0..4 {
            self.int()?;
        }
        self.data.skip(4)?;
        self.int()?;
        self.font()?;
        for _ in 0..self.count()? {
            let own = self.row()?;
            file.rows.push(own);
        }
        for _ in 0..self.count()? {
            let (from, to) = self.point()?;
            let curly = self.u8()? != 0;
            file.brackets
                .push((from.max(0) as usize, to.max(0) as usize, curly));
        }
        self.data.skip(4)?;
        self.extra()?;
        self.draws(0)?;
        for _ in 0..self.count()? {
            self.text()?;
        }
        file.page = self.chord()?.draws;
        self.data.skip(4)?;
        self.font()?;
        for _ in 0..5 {
            self.many()?;
        }
        for _ in 0..self.count()? {
            self.mark(b'S')?;
            self.int()?;
            self.data.skip(3)?;
            let tempo = self.many()? as f64;
            self.color()?;
            self.extra()?;
            self.u8()?;
            let mut system = System {
                tempo,
                ..System::default()
            };
            for _ in 0..self.count()? {
                self.mark(b'V')?;
                let meter = self.meter()?;
                let row = usize::from(self.u8()?);
                self.int()?;
                self.int()?;
                self.color()?;
                self.extra()?;
                let voices = (0..self.count()?).map(|_| self.voice());
                let voices = voices.collect::<Read<Vec<_>>>()?;
                system.staves.push((row, meter, voices));
            }
            file.systems.push(system);
        }
        Ok(file)
    }
}
/// Akkordname aus den Texten einer Fassung. Die eigene Schrift von Capella
/// zeigt Vorzeichen als Buchstaben.
fn chord(own: Option<&Draw>) -> String {
    match own.map(|d| &d.kind) {
        Some(Kind::Text(own)) => own.tones(),
        Some(Kind::Chord(own)) => own.clone(),
        _ => String::new(),
    }
}
impl Text {
    fn tones(&self) -> String {
        if !self.font.starts_with("capella") {
            return self.text.clone();
        }
        let own = self.text.chars().map(|c| match c {
            'Q' => "b".to_owned(),
            'S' => "#".to_owned(),
            'R' => String::new(),
            own => own.to_string(),
        });
        own.collect()
    }
}
/// Text ohne die Anweisungen von RTF.
fn plain(rich: &str) -> String {
    if !rich.starts_with("{\\rtf") {
        return rich.trim().to_owned();
    }
    let mut out = String::new();
    let (mut deep, mut quiet) = (0_usize, None);
    let mut all = rich.chars().peekable();
    while let Some(sign) = all.next() {
        match sign {
            '{' => deep += 1,
            '}' => {
                deep = deep.saturating_sub(1);
                if quiet.is_some_and(|q| deep < q) {
                    quiet = None;
                }
            }
            '\\' => {
                if all.peek() == Some(&'\'') {
                    all.next();
                    let code: String = all.by_ref().take(2).collect();
                    let code = u8::from_str_radix(&code, 16).unwrap_or(b' ');
                    if quiet.is_none() {
                        out += &latin(&[code]);
                    }
                    continue;
                }
                let mut word = String::new();
                while let Some(own) = all.next_if(|c| c.is_ascii_alphabetic()) {
                    word.push(own);
                }
                while all.next_if(|c| c.is_ascii_digit() || *c == '-').is_some() {}
                if word.is_empty() {
                    let own = all.next();
                    if own == Some('*') {
                        quiet.get_or_insert(deep);
                    }
                    continue;
                }
                all.next_if(|c| *c == ' ');
                match word.as_str() {
                    "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" => {
                        quiet.get_or_insert(deep);
                    }
                    "par" | "line" if quiet.is_none() => out.push('\n'),
                    _ => {}
                }
            }
            '\r' | '\n' => {}
            own if quiet.is_none() => out.push(own),
            _ => {}
        }
    }
    out.trim().to_owned()
}

fn yes(node: &Node, name: &str) -> bool {
    node.attribute(name) == Some("true")
}
fn number(node: &Node, name: &str) -> f64 {
    let own = node.attribute(name).and_then(|n| n.parse().ok());
    own.unwrap_or(0.)
}
fn named_meter(text: &str) -> Option<(u8, u8)> {
    match text {
        "C" => Some((4, 4)),
        "allaBreve" => Some((2, 2)),
        "longAllaBreve" => Some((4, 2)),
        _ => {
            let (count, unit) = text.split_once('/')?;
            let own = (count.trim().parse().ok()?, unit.trim().parse::<u8>().ok()?);
            (own.0 > 0 && own.1.is_power_of_two()).then_some(own)
        }
    }
}
fn named_clef(name: &str) -> Option<Clef> {
    let (name, octave) = match name.strip_suffix(['+', '-']) {
        Some(own) => (own, if name.ends_with('+') { 1 } else { -1 }),
        None => (name, 0),
    };
    let own = match name {
        "treble" => ('G', 2),
        "bass" => ('F', 4),
        "soprano" => ('C', 1),
        "mezzosoprano" => ('C', 2),
        "alto" => ('C', 3),
        "tenor" => ('C', 4),
        "baritone" => ('F', 3),
        "percussion" => ('P', 2),
        _ => {
            let mut all = name.chars();
            let sign = all.next().filter(|c| "GCFP".contains(*c))?;
            let line = all.next().and_then(|c| c.to_digit(10));
            (sign, line.unwrap_or(2).clamp(1, 5) as u8)
        }
    };
    Some((own.0, own.1, octave))
}
fn drawn(array: &Node) -> Vec<Draw> {
    let mut all = Vec::new();
    for object in array.all("drawObj") {
        let range = object.child("basic").map_or(0., |b| number(b, "noteRange"));
        for own in &object.children {
            let kind = match own.name.as_str() {
                "basic" => continue,
                "slur" => Kind::Slur,
                "bracket" => Kind::Group,
                "notelines" => Kind::Quiet,
                "wedge" => Kind::Wedge(!yes(own, "decrescendo")),
                "trill" => Kind::Trill(own.attribute("tr") != Some("false")),
                "volta" => Kind::Ending(
                    number(own, "firstNumber") as u8,
                    number(own, "lastNumber") as u8,
                ),
                "text" => {
                    let font = own.child("font");
                    Kind::Text(Text {
                        font: font.and_then(|f| f.attribute("face")).unwrap_or("").into(),
                        size: font.map_or(0., |f| number(f, "height")),
                        align: match own.attribute("align") {
                            Some("center") => 1,
                            Some("right") => 2,
                            _ => 0,
                        },
                        high: number(own, "y"),
                        text: own.value("content").unwrap_or("").to_owned(),
                    })
                }
                "richText" => Kind::Rich(plain(own.text())),
                "transposable" => {
                    let base = own.attribute("base");
                    let near = own.all("drawObj").find(|o| o.attribute("base") == base);
                    let near = near.or_else(|| own.child("drawObj"));
                    let group = near.map(|n| n.child("group").unwrap_or(n));
                    let text = group.map(drawn).unwrap_or_default();
                    Kind::Chord(text.iter().map(|d| chord(Some(d))).collect())
                }
                "group" => {
                    all.extend(drawn(own));
                    continue;
                }
                _ => Kind::Lost,
            };
            all.push(Draw {
                range: range as usize,
                kind,
            });
        }
    }
    all
}
fn sounding(node: &Node) -> Own {
    let mut own = Own::default();
    if let Some(length) = node.child("duration") {
        let base = length.attribute("base").unwrap_or("1/4");
        let known = [
            "2/1", "1/1", "1/2", "1/4", "1/8", "1/16", "1/32", "1/64", "1/128", "1/256",
        ];
        match known.iter().position(|k| *k == base) {
            Some(at) => own.value = Value::new(at as i8 - 1),
            None => own.bars = base.parse().unwrap_or(1).clamp(1, 999),
        }
        own.value.dots = number(length, "dots").clamp(0., 3.) as u8;
        own.light = yes(length, "noDuration");
        if let Some(split) = length.child("tuplet") {
            let count = number(split, "count") as u8;
            own.value.ratio = ratio(count, yes(split, "tripartite"), yes(split, "prolong"));
        }
    }
    own.hidden = node.child("display").is_some_and(|d| yes(d, "invisible"));
    own.draws = node.child("drawObjects").map(drawn).unwrap_or_default();
    let kind = node.child("articulation").and_then(|a| a.attribute("type"));
    let known = [
        "",
        "staccato",
        "tenuto",
        "staccato tenuto",
        "staccatissimo",
        "normalAccent",
        "strongAccent",
        "weakBeat",
        "strongBeat",
    ];
    own.articulation = known.iter().position(|k| Some(*k) == kind).unwrap_or(0) as u8;
    for verse in node.child("lyric").iter().flat_map(|l| l.all("verse")) {
        let at = number(verse, "i").clamp(0., 15.) as usize;
        if own.lyric.len() <= at {
            own.lyric.resize(at + 1, Default::default());
        }
        own.lyric[at] = (verse.text().trim().to_owned(), yes(verse, "hyphen"));
    }
    for head in node.child("heads").iter().flat_map(|h| h.all("head")) {
        let pitch = head.attribute("pitch").unwrap_or("");
        let step = pitch.chars().next().and_then(|c| "CDEFGAB".find(c));
        let octave = pitch.get(1..).and_then(|o| o.parse::<i8>().ok());
        let (Some(step), Some(octave)) = (step, octave) else {
            continue;
        };
        let alter = head.child("alter").map_or(0., |a| number(a, "step")) as i8;
        own.holds |= head.child("tie").is_some_and(|t| yes(t, "begin"));
        let cross = head.attribute("shape") == Some("none");
        own.tones
            .push((Tone::Named(step as u8, octave - 1), alter, cross));
    }
    own
}
fn from_xml(root: &Node) -> File {
    let mut file = File::default();
    if let Some(info) = root.child("info") {
        file.composer = info.value("author").unwrap_or("").trim().to_owned();
    }
    let layout = root.child("layout");
    let rows = layout.and_then(|l| l.child("staves"));
    for row in rows.iter().flat_map(|r| r.all("staffLayout")) {
        let names = row.child("instrument");
        let name = |own: &str| {
            let text = names.and_then(|n| n.attribute(own).or_else(|| n.value(own)));
            text.unwrap_or("").to_owned()
        };
        let sound = row.child("sound");
        let value = |own: &str| sound.map_or(0., |s| number(s, own));
        file.rows.push(Row {
            id: row.attribute("description").unwrap_or("").to_owned(),
            name: name("name"),
            short: name("abbrev"),
            program: value("instr").clamp(0., 127.) as u8,
            drums: sound.is_some_and(|s| yes(s, "percussion")),
            transpose: value("transpose").clamp(-36., 36.) as i8,
            ..Row::default()
        });
    }
    let brackets = layout.and_then(|l| l.child("brackets"));
    for own in brackets.iter().flat_map(|b| b.all("bracket")) {
        let place = |name| number(own, name).max(0.) as usize;
        file.brackets
            .push((place("from"), place("to"), yes(own, "curly")));
    }
    file.page = root.child("pageObjects").map(drawn).unwrap_or_default();
    let systems = root.child("systems");
    for system in systems.iter().flat_map(|s| s.all("system")) {
        let mut own = System {
            tempo: number(system, "tempo"),
            ..System::default()
        };
        let staves = system.child("staves");
        for staff in staves.iter().flat_map(|s| s.all("staff")) {
            let id = staff.attribute("layout").unwrap_or("");
            let row = file.rows.iter().position(|r| r.id == id).unwrap_or(0);
            let meter = staff.attribute("defaultTime").and_then(named_meter);
            let voices = staff.child("voices");
            let voices = voices.iter().flat_map(|v| v.all("voice")).map(|voice| {
                let things = voice.child("noteObjects");
                let things = things.iter().flat_map(|n| &n.children);
                let things = things.filter_map(|own| {
                    let text = |name| own.attribute(name).unwrap_or("");
                    Some(match own.name.as_str() {
                        "chord" | "rest" => Thing::Beat(Box::new(sounding(own))),
                        "clefSign" => Thing::Clef(named_clef(text("clef"))),
                        "keySign" => Thing::Key(number(own, "fifths").clamp(-7., 7.) as i8),
                        "timeSign" => Thing::Meter(named_meter(text("time"))?),
                        "barline" => Thing::Line(match text("type") {
                            "double" => Stroke::Double,
                            "end" => Stroke::End,
                            "repEnd" => Stroke::Close,
                            "repBegin" => Stroke::Open,
                            "repEndBegin" => Stroke::Both,
                            "dashed" => Stroke::Dashed,
                            _ => Stroke::Plain,
                        }),
                        _ => return None,
                    })
                });
                let mut things = things.collect::<Vec<_>>();
                grouped(&mut things);
                things
            });
            let voices = voices.collect();
            own.staves.push((row, meter.unwrap_or((4, 4)), voices));
        }
        file.systems.push(own);
    }
    file
}

pub(super) fn is(data: &[u8]) -> bool {
    data.starts_with(b"cap3-v:")
}
pub(super) fn read(data: &[u8]) -> Read<Song> {
    let mut own = Bin {
        data: Bytes::new(data),
        fonts: Vec::new(),
    };
    Ok(convert(own.file()?))
}
/// CapXML liegt als `score.xml` in einem Archiv.
pub(super) fn read_zip(data: &[u8]) -> Option<Read<Song>> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(data)).ok()?;
    let own = zip.by_name("score.xml").ok()?;
    let mut text = Vec::new();
    if let Err(error) = own.take(256 << 20).read_to_end(&mut text) {
        return Some(Err(error.to_string()));
    }
    let head = &text[..text.len().min(1000)];
    if !latin(head).contains("capella") {
        return None;
    }
    let text = String::from_utf8(text).unwrap_or_else(|e| latin(e.as_bytes()));
    Some(parse(&text).map(|root| convert(from_xml(&root))))
}

/// Nennt CapXML die Teilung nicht an jeder Note unter ihrer Klammer, gilt sie
/// dort trotzdem.
fn grouped(things: &mut [Thing]) {
    let mut open: Option<(usize, (u8, u8))> = None;
    for thing in things {
        let Thing::Beat(own) = thing else {
            continue;
        };
        if let Some((left, ratio)) = open.take() {
            own.value.ratio = ratio;
            open = (left > 1).then_some((left - 1, ratio));
        }
        let mut signs = own.draws.iter();
        let range = signs.find(|d| matches!(d.kind, Kind::Group));
        if let Some(own_range) =
            range.filter(|d| d.range > 0 && own.value.ratio.0 != own.value.ratio.1)
        {
            open = Some((own_range.range, own.value.ratio));
        }
    }
}

/// Eine Note an ihrer Zeit, noch ohne Takt.
struct Placed {
    at: f64,
    long: f64,
    beat: Beat,
}
#[derive(Default)]
struct Grid {
    meters: BTreeMap<i64, (u8, u8)>,
    keys: BTreeMap<i64, i8>,
    lines: BTreeMap<i64, Vec<Stroke>>,
    tempo: BTreeMap<i64, f64>,
    /// Klammern von bis und ihre Nummern.
    endings: Vec<(f64, f64, u16)>,
    end: f64,
}
fn step(at: f64) -> i64 {
    (at * STEP).round() as i64
}
impl Grid {
    fn meter(&self, at: f64) -> (u8, u8) {
        let own = self.meters.range(..=step(at)).next_back();
        own.map_or((4, 4), |m| *m.1)
    }
}
fn long(meter: (u8, u8)) -> f64 {
    f64::from(meter.0) * 4. / f64::from(meter.1)
}
/// Stufen, um die ein Schlüssel und eine Tonart die Lage verschieben.
fn offset(clef: Clef, key: i8) -> i32 {
    let sign = match clef.0 {
        'C' => -7,
        'F' => -14,
        _ => 0,
    };
    let tonic = [7, 4, 1, 5, 2, 6, 3, 0, 4, 1, 5, 2, 6, 3, 0];
    sign + 7 * i32::from(clef.2) + tonic[usize::try_from(key + 7).unwrap_or(7).min(14)]
}
/// Vorzeichen einer Stufe in einer Tonart.
fn sharpened(step: u8, key: i8) -> i8 {
    // Reihenfolge der Kreuze: f c g d a e h.
    let place = [1, 3, 5, 0, 2, 4, 6][usize::from(step % 7)];
    if key > place {
        1
    } else if -key > 6 - place {
        -1
    } else {
        0
    }
}

struct Voice<'a> {
    song: &'a mut Song,
    grid: &'a mut Grid,
    row: &'a Row,
    clef: Clef,
    key: i8,
    /// Gehaltene Tasten aus der Note davor.
    held: Vec<u8>,
}
impl Voice<'_> {
    fn note(&self, tone: Tone, alter: i8, cross: bool) -> Option<Note> {
        let (step, octave, alter) = match tone {
            Tone::Named(step, octave) => (step, octave, alter),
            Tone::Placed(high) => {
                // Die Lage 0 ist im Violinschlüssel der Grundton über c2.
                let own = high + offset(self.clef, self.key) + 7 * 5;
                let step = own.rem_euclid(7) as u8;
                let octave = own.div_euclid(7) as i8;
                (step, octave, alter + sharpened(step, self.key))
            }
        };
        let written =
            12 * (i32::from(octave) + 1) + STEPS[usize::from(step % 7)] + i32::from(alter);
        let mut key = u8::try_from(written + i32::from(self.row.transpose)).ok()?;
        if self.row.drums {
            let (first, keys) = &self.row.keys;
            let own = key
                .checked_sub(*first)
                .and_then(|k| keys.get(usize::from(k)));
            key = own.copied().unwrap_or(key);
        }
        (key < 128).then(|| Note {
            key,
            spelled: Some((step, alter, octave)),
            dead: cross,
            ..Note::default()
        })
    }
    fn beat(&mut self, own: &Own) -> Beat {
        let mut beat = Beat::rest(own.value);
        for (tone, alter, cross) in &own.tones {
            let Some(mut note) = self.note(*tone, *alter, *cross) else {
                self.song.lost.add("Töne außerhalb des Notenbereichs");
                continue;
            };
            note.tied = self.held.contains(&note.key);
            beat.notes.push(note);
        }
        if own.across {
            self.song.lost.add("Noten auf der Nachbarzeile");
        }
        let signs: &[&str] = match own.articulation {
            1 => &["staccato"],
            2 => &["tenuto"],
            3 => &["detached-legato"],
            4 => &["staccatissimo"],
            5 => &["accent"],
            6 => &["strong-accent"],
            7 => &["unstress"],
            8 => &["stress"],
            _ => &[],
        };
        if let Some(first) = beat.notes.first_mut() {
            first.signs.extend(signs);
        }
        if !own.light {
            beat.tremolo = own.tremolo.min(4);
        }
        beat.lyric.clone_from(&own.lyric);
        beat
    }
    /// Zeichen der Notenschrift von Capella und freie Texte.
    fn text(&mut self, own: &Text, beat: &mut Beat) {
        let mut signs = own.text.chars();
        let (first, more) = (signs.next(), signs.next().is_some());
        if !own.font.starts_with("capella") || more {
            let text = own.text.trim();
            if !text.is_empty() {
                if !beat.text.is_empty() {
                    beat.text.push(' ');
                }
                beat.text += text;
            }
            return;
        }
        match first {
            Some('p') => beat.dynamic = "p",
            Some('q') => beat.dynamic = "pp",
            Some('r') => beat.dynamic = "ppp",
            Some('s') => beat.dynamic = "sf",
            Some('f') => beat.dynamic = "f",
            Some('g') => beat.dynamic = "ff",
            Some('h') => beat.dynamic = "fff",
            Some('i') => beat.dynamic = "mp",
            Some('j') => beat.dynamic = "mf",
            Some('z') => beat.dynamic = "sfz",
            Some('{') => beat.dynamic = "fz",
            Some('|') => beat.dynamic = "fp",
            Some('k' | 'u') => beat.fermata = true,
            Some('¬' | '\u{ad}' | '»') => beat.rolled = Some(true),
            Some('¼') => beat.rolled = Some(false),
            Some('µ') => {
                if let Some(note) = beat.notes.first_mut() {
                    note.signs.push("caesura");
                }
            }
            Some(_) => self.song.lost.add("Zeichen der Capella-Schrift"),
            None => {}
        }
    }
    /// Setzt eine Stimme eines Systems an ihre Zeiten.
    fn walk(&mut self, things: &[Thing], start: f64) -> (Vec<Placed>, BTreeMap<i64, Clef>) {
        let mut all: Vec<Placed> = Vec::new();
        let mut clefs = BTreeMap::new();
        // Jedes Ding, das zählt: Einsatz und Stelle unter seinen Vorschlägen.
        let mut spots: Vec<(usize, Option<usize>)> = Vec::new();
        let mut spans: Vec<(usize, usize, &Kind)> = Vec::new();
        let mut grace: Vec<Beat> = Vec::new();
        let mut slash = false;
        let mut at = start;
        for thing in things {
            let own = match thing {
                Thing::Clef(own) => {
                    if let Some(own) = own.filter(|c| *c != self.clef) {
                        self.clef = own;
                        clefs.insert(step(at), own);
                    }
                    continue;
                }
                Thing::Key(own) => {
                    self.key = *own;
                    // Die Datei nennt die geschriebene Tonart.
                    let own = sounding_key(*own, self.row.transpose);
                    self.grid.keys.insert(step(at), own);
                    continue;
                }
                Thing::Meter(own) => {
                    self.grid.meters.insert(step(at), *own);
                    continue;
                }
                Thing::Line(own) => {
                    let lines = self.grid.lines.entry(step(at)).or_default();
                    if !lines.contains(own) {
                        lines.push(*own);
                    }
                    continue;
                }
                Thing::Beat(own) => own,
            };
            let mut beat = self.beat(own);
            for draw in &own.draws {
                match &draw.kind {
                    Kind::Text(own) => {
                        if !self.title(own, all.is_empty()) {
                            self.text(own, &mut beat);
                        }
                    }
                    Kind::Chord(own) => beat.chord.clone_from(own),
                    Kind::Rich(own) if self.song.title.is_empty() => {
                        self.song.title.clone_from(own);
                    }
                    Kind::Rich(own) => beat.text.clone_from(own),
                    Kind::Trill(sign) => {
                        if let Some(note) = beat.notes.first_mut().filter(|_| *sign) {
                            note.signs.push("trill-mark");
                        }
                        if draw.range > 0 {
                            self.song.lost.add("Wellenlinien");
                        }
                    }
                    Kind::Lost => self.song.lost.add("Grafikobjekte"),
                    Kind::Quiet | Kind::Group => {}
                    kind => spans.push((spots.len(), draw.range, kind)),
                }
            }
            if own.light {
                if own.hidden || beat.notes.is_empty() {
                    // Ein unsichtbarer Halter gehört zur nächsten Note.
                    spots.push((all.len(), None));
                    continue;
                }
                spots.push((all.len(), Some(grace.len())));
                slash |= own.tremolo > 0;
                grace.push(beat);
                continue;
            }
            spots.push((all.len(), None));
            beat.grace = std::mem::take(&mut grace);
            beat.slash = std::mem::take(&mut slash);
            self.held = match own.holds {
                true => beat.notes.iter().map(|n| n.key).collect(),
                false => Vec::new(),
            };
            let length = if own.bars > 0 {
                long(self.grid.meter(at)) * f64::from(own.bars)
            } else {
                beat.quarters()
            };
            if own.hidden && beat.notes.is_empty() || own.bars > 0 {
                beat.gap = length;
                beat.blank = own.hidden;
            }
            all.push(Placed {
                at,
                long: length,
                beat,
            });
            at += length;
        }
        if !grace.is_empty() {
            self.song.lost.add("Nachschläge am Ende");
        }
        self.grid.end = self.grid.end.max(at);
        for (from, range, kind) in spans {
            let spot = |at: usize| spots.get(at.min(spots.len() - 1)).copied();
            let (Some(first), Some(last)) = (spot(from), spot(from + range)) else {
                continue;
            };
            if all.is_empty() {
                continue;
            }
            let near = |spot: (usize, Option<usize>)| (spot.0.min(all.len() - 1), spot.1);
            let (first, last) = (near(first), near(last));
            match kind {
                Kind::Slur if first != last => {
                    let pick = |all: &mut Vec<Placed>, at: (usize, Option<usize>), open: bool| {
                        let beat = &mut all[at.0].beat;
                        let own = match at.1 {
                            Some(at) if at < beat.grace.len() => &mut beat.grace[at],
                            _ => beat,
                        };
                        if open {
                            own.slurs.0 += 1;
                        } else {
                            own.slurs.1 += 1;
                        }
                    };
                    pick(&mut all, first, true);
                    pick(&mut all, last, false);
                }
                Kind::Wedge(louder) => {
                    let end = last.0.max(first.0 + 1);
                    for own in &mut all[first.0..end] {
                        own.beat.wedge = Some(*louder);
                    }
                }
                Kind::Ending(from, to) => {
                    let (from, to) = ((*from).max(1), (*to).max(*from).max(1));
                    let bits = (from..=to.min(16)).fold(0, |all, n| all | 1 << (n - 1));
                    let end = all[last.0].at;
                    self.grid.endings.push((all[first.0].at, end, bits));
                }
                _ => {}
            }
        }
        (all, clefs)
    }
    /// Große Texte an der ersten Note sind Titel, rechts steht wer schrieb.
    fn title(&mut self, own: &Text, first: bool) -> bool {
        let text = own.text.trim();
        if !first || self.grid.end > 0. || own.font.starts_with("capella") || text.is_empty() {
            return false;
        }
        let place = match own.align {
            1 if own.size >= 14. => &mut self.song.title,
            1 if own.high < -8. => &mut self.song.subtitle,
            2 if own.high < -4. => &mut self.song.composer,
            _ => return false,
        };
        if !place.is_empty() {
            return false;
        }
        text.clone_into(place);
        true
    }
}
/// Klingende Tonart zu einer geschriebenen.
pub(super) fn sounding_key(fifths: i8, transpose: i8) -> i8 {
    if transpose % 12 == 0 {
        return fifths;
    }
    let own = (i32::from(fifths) + 7 * i32::from(transpose)).rem_euclid(12);
    (if own > 6 { own - 12 } else { own }) as i8
}

fn convert(file: File) -> Song {
    let mut song = Song::default();
    for draw in &file.page {
        let Kind::Text(own) = &draw.kind else {
            continue;
        };
        let place = match own.align {
            1 if song.title.is_empty() => &mut song.title,
            1 => &mut song.subtitle,
            2 => &mut song.composer,
            _ => &mut song.lyricist,
        };
        if place.is_empty() {
            own.text.trim().clone_into(place);
        }
    }
    // Zeilen unter einer geschweiften Klammer mit demselben Klang gehören
    // zu einem Instrument.
    let mut homes: Vec<(usize, usize)> = Vec::new();
    for (index, row) in file.rows.iter().enumerate() {
        let joined = index > 0
            && row.program == file.rows[index - 1].program
            && row.transpose == file.rows[index - 1].transpose
            && !row.drums
            && file
                .brackets
                .iter()
                .any(|b| b.2 && b.0 < index && index <= b.1);
        match homes.last().copied().filter(|_| joined) {
            Some((part, staff)) => {
                homes.push((part, staff + 1));
                song.parts[part].clefs.push(('G', 2, 0));
            }
            None => {
                homes.push((song.parts.len(), 0));
                let name = if row.name.trim().is_empty() {
                    &row.id
                } else {
                    &row.name
                };
                song.parts.push(Part {
                    name: name.trim().to_owned(),
                    short: row.short.trim().to_owned(),
                    program: Some(row.program),
                    drums: row.drums,
                    sounds: row.transpose,
                    ..Part::default()
                });
            }
        }
    }
    let mut grid = Grid::default();
    let rows = file.rows.len();
    let mut clefs = vec![('G', 2, 0); rows];
    let mut keys = vec![0; rows];
    let mut held: BTreeMap<(usize, usize), Vec<u8>> = BTreeMap::new();
    // Je Zeile und Stimme alle Noten des Stücks.
    let mut voices: BTreeMap<(usize, usize), Vec<Placed>> = BTreeMap::new();
    let mut signs: Vec<BTreeMap<i64, Clef>> = vec![BTreeMap::new(); rows];
    let mut start = 0.;
    for system in &file.systems {
        if let Some(first) = system.staves.first().filter(|_| start == 0.) {
            grid.meters.insert(0, first.1);
        }
        if system.tempo > 0. && grid.tempo.values().next_back() != Some(&system.tempo) {
            grid.tempo.insert(step(start), system.tempo);
        }
        grid.end = start;
        for (row, _, own) in system.staves.iter().filter(|s| s.0 < rows) {
            let clef = clefs[*row];
            for (number, things) in own.iter().enumerate() {
                let mut voice = Voice {
                    song: &mut song,
                    grid: &mut grid,
                    row: &file.rows[*row],
                    clef,
                    key: keys[*row],
                    held: held.remove(&(*row, number)).unwrap_or_default(),
                };
                let (placed, changes) = voice.walk(things, start);
                held.insert((*row, number), std::mem::take(&mut voice.held));
                if number == 0 {
                    clefs[*row] = voice.clef;
                    keys[*row] = voice.key;
                    signs[*row].extend(changes);
                }
                voices.entry((*row, number)).or_default().extend(placed);
            }
        }
        start = grid.end;
    }
    if song.composer.is_empty() {
        song.composer = file.composer;
    }
    let spans = bars(&mut song, &grid);
    let count = song.bars.len();
    for part in &mut song.parts {
        part.bars.resize_with(count, Vec::new);
    }
    let mut lanes = vec![0; song.parts.len()];
    for ((row, _), placed) in voices {
        let (part, staff) = homes[row];
        let lane = lanes[part];
        lanes[part] += 1;
        spread(&mut song, part, staff, lane, placed, &spans);
    }
    for (row, changes) in signs.into_iter().enumerate() {
        let (part, staff) = homes[row];
        for (at, clef) in changes {
            let index = spans.partition_point(|s| step(s.0) <= at).max(1) - 1;
            if at == 0 {
                song.parts[part].clefs[staff] = clef;
                continue;
            }
            // Mitten im Takt gilt der Schlüssel erst ab dem nächsten.
            let index = if step(spans[index].0) < at {
                index + 1
            } else {
                index
            };
            let bar = song.parts[part].bars.get_mut(index);
            if let Some(own) = bar.and_then(|b| b.iter_mut().find(|l| l.staff == staff)) {
                own.clef = Some(clef);
            }
        }
    }
    for part in &mut song.parts {
        for bar in &mut part.bars {
            if bar.iter().all(|l| l.beats.is_empty()) {
                bar.clear();
            }
        }
    }
    song
}
/// Zerlegt die Zeit in Takte: Beginn und Länge.
fn bars(song: &mut Song, grid: &Grid) -> Vec<(f64, f64)> {
    let mut spans: Vec<(f64, f64)> = Vec::new();
    let mut at = 0.;
    let mut before: Option<f64> = None;
    let near = |at: f64| step(at) - 40..=step(at) + 40;
    while at + 1e-3 < grid.end && spans.len() < 9999 {
        let meter = grid.meter(at + 1e-3);
        let whole = long(meter);
        let mut end = at + whole;
        // Ein Taktstrich oder eine neue Taktart kommt früher.
        let from = step(at) + 41;
        let cut = grid.lines.range(from..).next().map(|l| *l.0);
        let turn = grid.meters.range(from..).next().map(|m| *m.0);
        for own in [cut, turn].into_iter().flatten() {
            end = end.min(own as f64 / STEP);
        }
        let key = grid.keys.range(..=step(at) + 40).next_back();
        let mut bar = Bar {
            meter,
            key: key.map_or(0, |k| *k.1),
            ..Bar::default()
        };
        let length = end - at;
        if (length - whole).abs() > 1e-3 {
            if spans.is_empty() {
                song.pickup = true;
            } else {
                bar.length = Some(length);
                bar.uncounted = before.is_some_and(|b| (b + length - whole).abs() < 1e-3);
            }
        }
        before = bar.length.filter(|_| !bar.uncounted);
        for own in grid.lines.range(near(at)).flat_map(|l| l.1) {
            bar.open |= matches!(own, Stroke::Open | Stroke::Both);
        }
        for own in grid.lines.range(near(end)).flat_map(|l| l.1) {
            match own {
                Stroke::Close | Stroke::Both => bar.close = 2,
                Stroke::Double => bar.line = Some(Line::Double),
                Stroke::End => bar.line = Some(Line::Final),
                Stroke::Dashed => bar.line = Some(Line::Dashed),
                Stroke::Plain | Stroke::Open => {}
            }
        }
        for (from, to, bits) in &grid.endings {
            if *from < end - 1e-3 && *to >= at - 1e-3 {
                bar.ending |= bits;
            }
        }
        for (_, own) in grid.tempo.range(near(at)) {
            bar.tempo.push((0., *own, String::new()));
        }
        song.bars.push(bar);
        spans.push((at, length));
        at = end;
    }
    spans
}
/// Verteilt eine Stimme auf die Takte. Was über den Taktstrich reicht, wird
/// geteilt und gebunden.
fn spread(
    song: &mut Song,
    part: usize,
    staff: usize,
    lane: usize,
    placed: Vec<Placed>,
    spans: &[(f64, f64)],
) {
    for Placed { at, long, beat } in placed {
        let mut index = spans.partition_point(|s| s.0 <= at + 1e-3).max(1) - 1;
        let (mut now, end) = (at, at + long);
        let mut beat = Some(beat);
        while end - now > 1e-3 && index < spans.len() {
            let (from, whole) = spans[index];
            let stop = end.min(from + whole);
            let first = beat.is_some();
            let mut own = beat.take().unwrap_or_default();
            let kept = own.notes.clone();
            let full = own.notes.is_empty() && own.gap > 0. && !own.blank;
            let lanes = &mut song.parts[part].bars[index];
            while lanes.len() <= lane {
                lanes.push(Lane {
                    staff: usize::MAX,
                    ..Lane::default()
                });
            }
            lanes[lane].staff = staff;
            let target = &mut lanes[lane].beats;
            let used: f64 = target.iter().map(Beat::quarters).sum();
            let gap = now - from - used;
            if gap > 1e-3 {
                target.push(Beat::space(gap));
            }
            if own.blank {
                own.gap = stop - now;
                target.push(own);
                beat = Some(Beat::space(1.));
            } else if full {
                // Eine Ganztaktpause bleibt eine Pause je Takt.
                own.gap = stop - now;
                target.push(own);
                beat = Some(Beat {
                    gap: 1.,
                    ..Beat::default()
                });
            } else if first && (stop - end).abs() < 1e-3 {
                target.push(own);
            } else {
                for (i, value) in Value::of(stop - now).into_iter().enumerate() {
                    let mut piece = if first && i == 0 {
                        own.clone()
                    } else {
                        let mut notes = kept.clone();
                        for note in &mut notes {
                            note.tied = true;
                            note.signs.clear();
                        }
                        Beat {
                            notes,
                            ..Beat::default()
                        }
                    };
                    piece.value = value;
                    target.push(piece);
                }
                beat = Some(Beat {
                    notes: kept
                        .into_iter()
                        .map(|n| Note {
                            tied: true,
                            signs: Vec::new(),
                            ..n
                        })
                        .collect(),
                    ..Beat::default()
                });
            }
            now = stop;
            index += 1;
        }
    }
    // Leere Stimmen davor stehen auf der ersten Zeile.
    for bar in &mut song.parts[part].bars {
        for own in bar.iter_mut().filter(|l| l.staff == usize::MAX) {
            own.staff = 0;
        }
    }
}
