//! Gemeinsames Zwischenstück fremder Formate und sein Weg nach MusicXML.
use crate::xml::escape;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Viertelnote in den Einheiten der geschriebenen Datei.
const QUARTER: f64 = 5040.;

/// Was nicht übernommen wurde, mit Anzahl.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Lost(pub BTreeMap<&'static str, usize>);
impl Lost {
    pub fn add(&mut self, what: &'static str) {
        *self.0.entry(what).or_default() += 1;
    }
}
#[derive(Clone, Debug, Default)]
pub(super) struct Song {
    pub title: String,
    pub subtitle: String,
    pub composer: String,
    pub lyricist: String,
    pub arranger: String,
    pub rights: String,
    pub bars: Vec<Bar>,
    pub parts: Vec<Part>,
    /// Der erste Takt ist ein Auftakt.
    pub pickup: bool,
    pub lost: Lost,
}
/// Sprungzeichen eines Takts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Jump {
    Segno,
    Coda,
    Fine,
    ToCoda,
    DaCapo,
    DalSegno,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Line {
    Double,
    Final,
    Dashed,
}
#[derive(Clone, Debug)]
pub(super) struct Bar {
    pub meter: (u8, u8),
    /// Vorzeichen, positiv für Kreuze.
    pub key: i8,
    pub minor: bool,
    pub open: bool,
    /// Spielt den Abschnitt so oft, 0 ohne Wiederholung.
    pub close: u8,
    /// Klammern als Bits.
    pub ending: u16,
    pub line: Option<Line>,
    pub section: String,
    /// Stelle in Vierteln, Tempo in Vierteln je Minute und Text.
    pub tempo: Vec<(f64, f64, String)>,
    pub jumps: Vec<Jump>,
    pub words: Vec<String>,
    /// Akkordsymbole neben den Zeilen, Stelle in Vierteln.
    pub chords: Vec<(f64, String)>,
    /// Eigene Länge in Vierteln, abweichend von der Taktart.
    pub length: Option<f64>,
    /// Zählt nicht mit, etwa die zweite Hälfte eines geteilten Takts.
    pub uncounted: bool,
}
impl Default for Bar {
    fn default() -> Self {
        Self {
            meter: (4, 4),
            key: 0,
            minor: false,
            open: false,
            close: 0,
            ending: 0,
            line: None,
            section: String::new(),
            tempo: Vec::new(),
            jumps: Vec::new(),
            words: Vec::new(),
            chords: Vec::new(),
            length: None,
            uncounted: false,
        }
    }
}
impl Bar {
    /// Schreibt Taktarten in Ganzen und Zweiunddreißigsteln mit den Nennern
    /// 2 bis 16. Die Länge des Takts bleibt.
    fn plain(&mut self) {
        let long = self.quarters();
        while self.meter.1 < 2 {
            self.meter = (self.meter.0.saturating_mul(2), 2);
        }
        while self.meter.1 > 16 {
            self.meter = (self.meter.0.div_ceil(2), self.meter.1 / 2);
        }
        self.meter.0 = self.meter.0.clamp(1, 4 * self.meter.1);
        if (self.quarters() - long).abs() > 1e-6 && self.length.is_none() {
            self.length = Some(long.min(16.));
        }
    }
    /// Länge in Vierteln.
    pub fn quarters(&self) -> f64 {
        f64::from(self.meter.0) * 4. / f64::from(self.meter.1)
    }
}
/// Schlüssel einer Zeile: Zeichen, Linie und Oktavversatz.
pub(super) type Clef = (char, u8, i8);
#[derive(Clone, Debug)]
pub(super) struct Part {
    pub name: String,
    pub short: String,
    /// Klang nach General MIDI ab 0.
    pub program: Option<u8>,
    pub drums: bool,
    /// Leere Saiten ab der höchsten, sonst nichts.
    pub strings: Vec<u8>,
    pub capo: u8,
    /// Halbtöne vom geschriebenen zum klingenden Ton.
    pub sounds: i8,
    pub clefs: Vec<Clef>,
    /// Takte mit ihren Stimmen.
    pub bars: Vec<Vec<Lane>>,
    /// Faulenzer: Takt und Länge in Takten.
    pub again: BTreeMap<usize, u8>,
}
impl Default for Part {
    fn default() -> Self {
        Self {
            name: String::new(),
            short: String::new(),
            program: None,
            drums: false,
            strings: Vec::new(),
            capo: 0,
            sounds: 0,
            clefs: vec![('G', 2, 0)],
            bars: Vec::new(),
            again: BTreeMap::new(),
        }
    }
}
#[derive(Clone, Debug, Default)]
pub(super) struct Lane {
    pub staff: usize,
    pub beats: Vec<Beat>,
    /// Neuer Schlüssel am Beginn des Takts.
    pub clef: Option<Clef>,
}
/// Notenwert: 0 ganze, 1 halbe, 2 Viertel. -1 ist eine Brevis.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Value {
    pub base: i8,
    pub dots: u8,
    pub ratio: (u8, u8),
}
impl Default for Value {
    fn default() -> Self {
        Self::new(2)
    }
}
impl Value {
    pub const fn new(base: i8) -> Self {
        Self {
            base,
            dots: 0,
            ratio: (1, 1),
        }
    }
    /// Länge in Vierteln ohne die Teilung.
    pub fn nominal(self) -> f64 {
        let dots = 2. - 0.5_f64.powi(i32::from(self.dots));
        4. * 0.5_f64.powi(i32::from(self.base)) * dots
    }
    pub fn quarters(self) -> f64 {
        self.nominal() * f64::from(self.ratio.1) / f64::from(self.ratio.0)
    }
    /// Notenwerte einer Länge in Vierteln, lange zuerst.
    pub fn of(mut quarters: f64) -> Vec<Self> {
        let mut all = Vec::new();
        while quarters > 0.03 && all.len() < 12 {
            let own = (-1..=7)
                .flat_map(|base| {
                    [1, 0].map(|dots| Self {
                        dots,
                        ..Self::new(base)
                    })
                })
                .find(|v| v.quarters() <= quarters + 1e-6);
            let Some(own) = own else { break };
            quarters -= own.quarters();
            all.push(own);
        }
        all
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Bend {
    Up,
    Return,
    Held,
    Fall,
    Dive,
    Sink,
}
#[derive(Clone, Debug, Default)]
pub(super) struct Beat {
    pub value: Value,
    pub notes: Vec<Note>,
    /// Vorschläge vor dem Einsatz.
    pub grace: Vec<Beat>,
    pub slash: bool,
    /// Nur Platz, ohne Pause im Bild.
    pub blank: bool,
    pub text: String,
    pub chord: String,
    /// Bünde ab der höchsten Saite, -1 ohne Ton.
    pub grip: Vec<i8>,
    pub dynamic: &'static str,
    pub lyric: Vec<(String, bool)>,
    /// Arpeggio nach oben oder unten.
    pub rolled: Option<bool>,
    /// Anschlag nach unten oder oben.
    pub stroke: Option<bool>,
    pub tremolo: u8,
    pub fermata: bool,
    /// Beginn eines Crescendos oder Diminuendos bis hinter den letzten
    /// Einsatz mit derselben Angabe.
    pub wedge: Option<bool>,
    /// Oktaven der Oktavierung, 1 für 8va.
    pub ottava: i8,
    /// Bögen: Zahl der Anfänge und Enden.
    pub slurs: (u8, u8),
    /// Balken wie in MusicXML, leer für die übliche Gruppe.
    pub beam: &'static str,
    /// Länge einer Lücke in Vierteln, sonst gilt der Notenwert.
    pub gap: f64,
}
impl Beat {
    pub fn rest(value: Value) -> Self {
        Self {
            value,
            ..Self::default()
        }
    }
    /// Unsichtbarer Platz bis zur nächsten Note.
    pub fn space(quarters: f64) -> Self {
        Self {
            blank: true,
            gap: quarters,
            ..Self::default()
        }
    }
    pub fn quarters(&self) -> f64 {
        if self.gap > 0. {
            self.gap
        } else {
            self.value.quarters()
        }
    }
}
impl Lane {
    pub fn quarters(&self) -> f64 {
        self.beats.iter().map(Beat::quarters).sum()
    }
}
/// Fasst zusammen, was kürzer als eine Vierundsechzigstel ist oder an einer
/// solchen Stelle beginnt: der erste Einsatz bleibt und füllt den Platz.
fn coarse(beats: &mut Vec<Beat>, lost: &mut Lost) {
    let whole = |quarters: f64| {
        let ticks = quarters * QUARTER;
        (ticks - ticks.round()).abs() < 0.1
    };
    let fine = |b: &Beat| b.value.ratio == (1, 1) && !whole(b.quarters());
    if !beats.iter().any(fine) {
        return;
    }
    let mut all: Vec<Beat> = Vec::new();
    let mut rest = std::mem::take(beats).into_iter();
    while let Some(mut first) = rest.next() {
        if !fine(&first) {
            all.push(first);
            continue;
        }
        let mut long = first.quarters();
        while !whole(long) {
            let Some(next) = rest.next() else {
                long = (long * 16.).ceil() / 16.;
                break;
            };
            long += next.quarters();
            if first.notes.is_empty() && !next.notes.is_empty() {
                first = next;
            } else if !next.notes.is_empty() {
                lost.add("Noten kürzer als eine Vierundsechzigstel");
            }
        }
        let own = Value::of(long).first().copied();
        let own = own.filter(|v| whole(v.quarters()) && !first.blank);
        let left = match own {
            Some(own) => {
                first.value = own;
                first.gap = 0.;
                all.push(first);
                long - own.quarters()
            }
            None => long,
        };
        if left > 1e-4 {
            all.push(Beat::space(left));
        }
    }
    *beats = all;
}
/// Legt einen Einsatz an seine Stelle im Takt und sucht dafür die Stimme:
/// zuerst die gewünschte, dann eine freie derselben Zeile, sonst eine neue.
pub(super) fn place(
    lanes: &mut Vec<Lane>,
    staff: usize,
    at: f64,
    beat: Beat,
    wish: Option<usize>,
) -> usize {
    let free = |l: &Lane| l.staff == staff && l.quarters() <= at + 1e-4;
    let own = wish.filter(|&w| lanes.get(w).is_some_and(free));
    let own = own.or_else(|| lanes.iter().position(free));
    let own = own.unwrap_or_else(|| {
        lanes.push(Lane {
            staff,
            ..Lane::default()
        });
        lanes.len() - 1
    });
    let gap = at - lanes[own].quarters();
    if gap > 1e-4 {
        lanes[own].beats.push(Beat::space(gap));
    }
    lanes[own].beats.push(beat);
    own
}
#[derive(Clone, Debug, Default)]
pub(super) struct Note {
    /// Klingende Höhe als MIDI-Nummer, im Schlagzeug die Taste.
    pub key: u8,
    /// Geschriebene Stufe ab c, Alteration und Oktave.
    pub spelled: Option<(u8, i8, i8)>,
    pub place: Option<(u8, u8)>,
    /// Gebunden vom Ton davor.
    pub tied: bool,
    pub holds: bool,
    pub dead: bool,
    pub ghost: bool,
    pub signs: Vec<&'static str>,
    /// Bindung und Rutscher zum nächsten Ton derselben Saite.
    pub hammer: bool,
    pub slide: bool,
    pub bend: Option<(Bend, f64)>,
    pub mute: bool,
    pub ring: bool,
    pub shake: bool,
    pub finger: Option<u8>,
    pub pluck: Option<char>,
    pub links: Vec<(&'static str, usize, bool)>,
}

const STEPS: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const NAMES: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
/// Übliche Schreibweise eines Tons in einer Tonart.
pub(super) fn spell(key: i32, fifths: i8) -> (u8, i8, i8) {
    let class = key.rem_euclid(12);
    let low = i32::from(fifths) - 3;
    let own = (low..low + 12).find(|f| (f * 7).rem_euclid(12) == class);
    let own = own.unwrap_or(0);
    // Auf der Quintenreihe liegt f bei -1.
    let step = (own * 4).rem_euclid(7);
    let alter = (own + 1).div_euclid(7);
    let octave = (key - alter - STEPS[step as usize]).div_euclid(12) - 1;
    (step as u8, alter as i8, octave as i8)
}
/// Stufe und Form eines Schlags auf fünf Linien.
fn stroke(key: u8) -> (&'static str, u8, &'static str) {
    match key {
        35 => ("E", 4, "normal"),
        36 => ("F", 4, "normal"),
        37 => ("C", 5, "x"),
        38..=40 => ("C", 5, "normal"),
        41 => ("G", 4, "normal"),
        43 => ("A", 4, "normal"),
        45 => ("B", 4, "normal"),
        47 => ("D", 5, "normal"),
        48 | 50 => ("E", 5, "normal"),
        42 | 46 => ("G", 5, "x"),
        44 => ("D", 4, "x"),
        49 | 52 | 55 | 57 => ("A", 5, "x"),
        51 | 59 => ("F", 5, "x"),
        53 => ("F", 5, "diamond"),
        54 => ("E", 5, "x"),
        56 => ("E", 5, "triangle"),
        60 | 62 | 65 | 76 => ("E", 5, "normal"),
        61 | 64 | 66 | 77 => ("C", 5, "normal"),
        63 => ("D", 5, "normal"),
        _ => ("B", 4, "x"),
    }
}
/// Name eines Klangs, wie ihn der Katalog der Instrumente findet.
fn voice(program: u8) -> &'static str {
    match program {
        0..=3 => "Piano",
        4 | 5 => "Electric Piano",
        6 | 7 => "Harpsichord",
        8 | 10 | 14 => "Celesta",
        9 => "Glockenspiel",
        11 => "Vibraphone",
        12 => "Marimba",
        13 => "Xylophone",
        16..=20 => "Organ",
        21..=23 => "Accordion",
        24 => "Classical Guitar",
        25 => "Acoustic Guitar",
        26..=31 | 104..=107 => "Electric Guitar",
        32..=39 => "Bass Guitar",
        41 => "Viola",
        42 => "Violoncello",
        43 => "Contrabass",
        46 => "Harp",
        47 => "Timpani",
        52..=54 => "Voice",
        56 | 59 => "Trumpet",
        57 => "Trombone",
        58 => "Tuba",
        60 | 61 => "Horn",
        64 => "Soprano Saxophone",
        65 => "Alto Saxophone",
        66 => "Tenor Saxophone",
        67 => "Baritone Saxophone",
        68 => "Oboe",
        69 => "English Horn",
        70 => "Bassoon",
        71 => "Clarinet",
        72 => "Piccolo",
        73 | 75..=79 => "Flute",
        74 => "Recorder",
        _ => "Violin",
    }
}
/// Zeichen einer Note in ihrer Gruppe.
fn sign(name: &str) -> (&'static str, String) {
    let empty = |name: &str| format!("<{name}/>");
    match name {
        "harmonic" => ("technical", empty(name)),
        "down-bow" | "up-bow" | "open" | "stopped" => ("technical", empty(name)),
        "trill-mark" | "mordent" | "inverted-mordent" | "turn" | "inverted-turn" => {
            ("ornaments", empty(name))
        }
        _ => ("articulations", empty(name)),
    }
}
/// Stufe, Alteration und Rest eines Namens.
fn tone(text: &str) -> Option<(char, i32, &str)> {
    let step = text.chars().next().filter(|c| ('A'..='G').contains(c))?;
    let rest = &text[1..];
    let (alter, skip) = match rest.chars().next() {
        Some(own @ ('#' | '♯')) => (1, own.len_utf8()),
        Some(own @ ('b' | '♭')) => (-1, own.len_utf8()),
        _ => (0, 0),
    };
    Some((step, alter, &rest[skip..]))
}
/// Akkordname als MusicXML, Freitext bleibt an der Note.
fn harmony(name: &str, grip: &[i8], at: i64) -> Option<String> {
    let name = name.trim();
    let (main, bass) = match name.rsplit_once('/') {
        Some((main, bass)) if tone(bass).is_some_and(|t| t.2.is_empty()) => (main, tone(bass)),
        _ => (name, None),
    };
    let (step, alter, kind) = tone(main)?;
    let known = match kind {
        "" => "major",
        "m" => "minor",
        "7" => "dominant",
        _ => "other",
    };
    let mut out = format!(
        "<harmony><root><root-step>{step}</root-step><root-alter>{alter}</root-alter></root>\
         <kind text=\"{}\">{known}</kind>",
        escape(kind)
    );
    if let Some((step, alter, _)) = bass {
        write!(
            out,
            "<bass><bass-step>{step}</bass-step><bass-alter>{alter}</bass-alter></bass>"
        )
        .ok()?;
    }
    if grip.iter().any(|f| *f >= 0) {
        let count = grip.len();
        let high = grip.iter().copied().max().unwrap_or(0);
        let low = grip.iter().copied().filter(|f| *f > 0).min().unwrap_or(1);
        let from = if high > 4 { low } else { 1 };
        write!(
            out,
            "<frame><frame-strings>{count}</frame-strings><frame-frets>5</frame-frets>"
        )
        .ok()?;
        write!(out, "<first-fret>{from}</first-fret>").ok()?;
        for (i, fret) in grip.iter().enumerate().filter(|f| *f.1 >= 0) {
            let string = i + 1;
            write!(
                out,
                "<frame-note><string>{string}</string><fret>{fret}</fret></frame-note>"
            )
            .ok()?;
        }
        out += "</frame>";
    }
    if at != 0 {
        write!(out, "<offset>{at}</offset>").ok()?;
    }
    Some(out + "</harmony>")
}
fn words(text: &str, above: bool) -> String {
    let side = if above { "above" } else { "below" };
    let text = escape(text.trim());
    format!(
        "<direction placement=\"{side}\"><direction-type><words>{text}</words></direction-type>"
    )
}

impl Part {
    /// Nur was ein Griffbrett hat, bekommt eine Tabulatur.
    fn fretted(&self) -> bool {
        !self.drums
            && !self.strings.is_empty()
            && self
                .program
                .is_none_or(|p| (24..40).contains(&p) || (104..108).contains(&p))
    }
    /// Rückt unlesbar hohe und tiefe Töne um Oktaven in den Notenbereich.
    fn reach(&mut self, lost: &mut Lost) {
        if self.drums {
            return;
        }
        let up = -i32::from(self.sounds);
        let beats = self.bars.iter_mut().flatten().flat_map(|l| &mut l.beats);
        for note in beats.flat_map(|b| &mut b.notes) {
            let written = i32::from(note.key) + up;
            let near = match written {
                own if own < 15 => own + (26 - own) / 12 * 12,
                own if own > 125 => own - (own - 114) / 12 * 12,
                own => own,
            };
            if near != written {
                note.key = (near - up).clamp(0, 127) as u8;
                note.place = None;
                note.spelled = None;
                lost.add("Töne außerhalb des Notenbereichs");
            }
        }
    }
    /// Verbindet Haltebögen, Bindungen und Rutscher mit dem nächsten Ton
    /// derselben Saite, ohne Saiten mit dem nächsten Ton.
    fn link(&mut self, lost: &mut Lost) {
        type Spot = (usize, usize, usize, usize);
        let most = self.bars.iter().map(Vec::len).max().unwrap_or(0);
        for lane in 0..most {
            let mut last: BTreeMap<u16, Spot> = BTreeMap::new();
            let mut open: BTreeMap<(&'static str, u16), Spot> = BTreeMap::new();
            for bar in 0..self.bars.len() {
                let count = self.bars[bar].get(lane).map_or(0, |l| l.beats.len());
                for beat in 0..count {
                    let notes = self.bars[bar][lane].beats[beat].notes.len();
                    for note in 0..notes {
                        let spot = (bar, lane, beat, note);
                        let own = self.bars[bar][lane].beats[beat].notes[note].clone();
                        let string = own.place.map(|p| u16::from(p.0));
                        let line = string.unwrap_or(1000 + u16::from(own.key));
                        if own.tied {
                            let from = last.get(&line).copied();
                            let from = from.filter(|&f| self.at(f).key == own.key);
                            match from {
                                Some(from) => self.at(from).holds = true,
                                None => self.at(spot).tied = false,
                            }
                        }
                        for name in ["hammer", "slide"] {
                            // Ohne Saiten zählt die Stelle im Akkord.
                            let line = string.unwrap_or(note as u16);
                            if let Some(from) = open.remove(&(name, line)) {
                                let number = usize::from(line) % 6 + 1;
                                self.at(from).links.push((name, number, true));
                                self.at(spot).links.insert(0, (name, number, false));
                            }
                            if name == "hammer" && own.hammer || name == "slide" && own.slide {
                                open.insert((name, line), spot);
                            }
                        }
                        last.insert(line, spot);
                    }
                }
            }
            for _ in open {
                lost.add("Bindungen und Rutscher ohne Ziel");
            }
        }
    }
    fn at(&mut self, spot: (usize, usize, usize, usize)) -> &mut Note {
        &mut self.bars[spot.0][spot.1].beats[spot.2].notes[spot.3]
    }
}

struct Writer<'a> {
    out: String,
    part: &'a Part,
    index: usize,
    /// Halbtöne vom Klang zur Schrift.
    up: i32,
    dynamic: &'static str,
    /// Offene Linien je Stimme: gedämpft, klingen lassen, Vibrato.
    lines: BTreeMap<(usize, usize), usize>,
    wedge: BTreeMap<usize, bool>,
    /// Offene Oktavierungen je Zeile und wer sie begann.
    ottava: BTreeMap<usize, (usize, i8)>,
}
const LINES: [&str; 3] = ["P.M.", "let ring", "vib."];
impl Writer<'_> {
    fn line(&mut self, text: &str) {
        self.out += text;
        self.out.push('\n');
    }
    fn direction(&mut self, body: &str, staff: usize) {
        let text = format!("{body}<staff>{}</staff></direction>", staff + 1);
        self.line(&text);
    }
    /// Beginnt und beendet Linien, wie sie dieser Einsatz verlangt.
    fn spans(&mut self, lane: usize, staff: usize, beat: Option<&Beat>) {
        for (kind, text) in LINES.iter().enumerate() {
            let wanted = beat.is_some_and(|b| {
                let mut all = b.notes.iter();
                match kind {
                    0 => all.any(|n| n.mute),
                    1 => all.any(|n| n.ring),
                    _ => all.any(|n| n.shake),
                }
            });
            let open = self.lines.contains_key(&(lane, kind));
            if wanted == open {
                continue;
            }
            let number = kind + 1 + 3 * (lane % 5);
            let side = if kind == 0 || lane % 2 == 1 {
                "below"
            } else {
                "above"
            };
            let sort = if wanted { "start" } else { "stop" };
            let mut body = format!("<direction placement=\"{side}\">");
            if wanted {
                write!(
                    body,
                    "<direction-type><words>{text}</words></direction-type>"
                )
                .ok();
                self.lines.insert((lane, kind), number);
            } else {
                self.lines.remove(&(lane, kind));
            }
            write!(
                body,
                "<direction-type><bracket type=\"{sort}\" number=\"{number}\" \
                 line-end=\"none\" line-type=\"dashed\"/></direction-type>"
            )
            .ok();
            self.direction(&body, staff);
        }
        // Eine Oktavierung gilt für die ganze Zeile.
        let by = beat.map_or(0, |b| b.ottava);
        let open = self.ottava.get(&staff).copied();
        if open.is_none_or(|o| o.0 == lane) && open.map_or(0, |o| o.1) != by {
            let size = |by: i8| if by.abs() > 1 { 15 } else { 8 };
            if let Some((_, old)) = self.ottava.remove(&staff) {
                let body = format!(
                    "<direction><direction-type><octave-shift type=\"stop\" size=\"{}\" \
                     number=\"{}\"/></direction-type>",
                    size(old),
                    staff + 1
                );
                self.direction(&body, staff);
            }
            if by != 0 {
                self.ottava.insert(staff, (lane, by));
                let (side, sort) = if by > 0 {
                    ("above", "down")
                } else {
                    ("below", "up")
                };
                let body = format!(
                    "<direction placement=\"{side}\"><direction-type><octave-shift type=\"{sort}\" \
                     size=\"{}\" number=\"{}\"/></direction-type>",
                    size(by),
                    staff + 1
                );
                self.direction(&body, staff);
            }
        }
        let wanted = beat.and_then(|b| b.wedge);
        let open = self.wedge.get(&lane).copied();
        if open != wanted {
            if open.is_some() {
                self.wedge.remove(&lane);
                let body = format!(
                    "<direction placement=\"below\"><direction-type><wedge type=\"stop\" \
                     number=\"{}\"/></direction-type>",
                    lane % 5 + 1
                );
                self.direction(&body, staff);
            }
            if let Some(louder) = wanted {
                self.wedge.insert(lane, louder);
                let sort = if louder { "crescendo" } else { "diminuendo" };
                let body = format!(
                    "<direction placement=\"below\"><direction-type><wedge type=\"{sort}\" \
                     number=\"{}\"/></direction-type>",
                    lane % 5 + 1
                );
                self.direction(&body, staff);
            }
        }
    }
    fn before(&mut self, beat: &Beat, staff: usize) {
        if !beat.chord.is_empty() {
            let grip: &[i8] = if self.part.fretted() { &beat.grip } else { &[] };
            match harmony(&beat.chord, grip, 0) {
                Some(own) => self.line(&own),
                None => self.direction(&words(&beat.chord, true), staff),
            }
        }
        if !beat.text.trim().is_empty() {
            self.direction(&words(&beat.text, true), staff);
        }
        if !beat.dynamic.is_empty() && beat.dynamic != self.dynamic {
            self.dynamic = beat.dynamic;
            let body = format!(
                "<direction placement=\"below\"><direction-type><dynamics><{}/></dynamics>\
                 </direction-type>",
                beat.dynamic
            );
            self.direction(&body, staff);
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn beat(
        &mut self,
        beat: &Beat,
        voice: usize,
        staff: usize,
        ticks: Option<i64>,
        fifths: i8,
        tuplet: (bool, bool),
        slash: bool,
    ) {
        let value = beat.value;
        let kinds = [
            "long", "breve", "whole", "half", "quarter", "eighth", "16th", "32nd", "64th", "128th",
            "256th",
        ];
        let kind = kinds[usize::try_from(value.base + 2).unwrap_or(0).min(10)];
        let empty = Note::default();
        let rest = beat.notes.is_empty();
        let notes = if rest {
            std::slice::from_ref(&empty)
        } else {
            &beat.notes[..]
        };
        for (i, note) in notes.iter().enumerate() {
            let mut own = String::from("<note>");
            if ticks.is_none() {
                own += if slash {
                    "<grace slash=\"yes\"/>"
                } else {
                    "<grace/>"
                };
            }
            if i > 0 {
                own += "<chord/>";
            }
            let mut head = if note.dead { "x" } else { "" };
            if rest {
                own += if beat.gap > 0. {
                    "<rest measure=\"yes\"/>"
                } else {
                    "<rest/>"
                };
            } else if self.part.drums {
                let (step, octave, shape) = stroke(note.key);
                head = shape;
                write!(
                    own,
                    "<unpitched><display-step>{step}</display-step><display-octave>{octave}\
                     </display-octave></unpitched>"
                )
                .ok();
            } else {
                let written = i32::from(note.key) + self.up;
                let (step, alter, octave) = note.spelled.unwrap_or_else(|| spell(written, fifths));
                let step = NAMES[usize::from(step) % 7];
                write!(own, "<pitch><step>{step}</step>").ok();
                if alter != 0 {
                    write!(own, "<alter>{alter}</alter>").ok();
                }
                write!(own, "<octave>{octave}</octave></pitch>").ok();
            }
            if let Some(ticks) = ticks {
                write!(own, "<duration>{ticks}</duration>").ok();
            }
            if note.tied {
                own += "<tie type=\"stop\"/>";
            }
            if note.holds {
                own += "<tie type=\"start\"/>";
            }
            if self.part.drums && !rest {
                write!(
                    own,
                    "<instrument id=\"P{}-I{}\"/>",
                    self.index + 1,
                    note.key
                )
                .ok();
            }
            write!(own, "<voice>{voice}</voice>").ok();
            if beat.gap <= 0. {
                write!(own, "<type>{kind}</type>").ok();
            }
            for _ in 0..value.dots {
                own += "<dot/>";
            }
            let (actual, normal) = value.ratio;
            if actual != normal {
                write!(
                    own,
                    "<time-modification><actual-notes>{actual}</actual-notes>\
                     <normal-notes>{normal}</normal-notes></time-modification>"
                )
                .ok();
            }
            if !rest && (!head.is_empty() && head != "normal" || note.ghost) {
                let head = if head.is_empty() { "normal" } else { head };
                let round = if note.ghost {
                    " parentheses=\"yes\""
                } else {
                    ""
                };
                write!(own, "<notehead{round}>{head}</notehead>").ok();
            }
            write!(own, "<staff>{}</staff>", staff + 1).ok();
            if i == 0 && !beat.beam.is_empty() {
                write!(own, "<beam number=\"1\">{}</beam>", beat.beam).ok();
            }
            own += &self.notations(beat, note, i == 0, rest, tuplet);
            if i == 0 {
                for (verse, (text, goes)) in beat.lyric.iter().enumerate() {
                    if text.is_empty() {
                        continue;
                    }
                    let sort = if *goes { "begin" } else { "single" };
                    write!(
                        own,
                        "<lyric number=\"{}\"><syllabic>{sort}</syllabic><text>{}</text></lyric>",
                        verse + 1,
                        escape(text)
                    )
                    .ok();
                }
            }
            own += "</note>";
            self.line(&own);
        }
    }
    fn notations(
        &self,
        beat: &Beat,
        note: &Note,
        first: bool,
        rest: bool,
        tuplet: (bool, bool),
    ) -> String {
        let mut all = String::new();
        if note.tied {
            all += "<tied type=\"stop\"/>";
        }
        if note.holds {
            all += "<tied type=\"start\"/>";
        }
        if first {
            for number in 0..beat.slurs.1 {
                write!(all, "<slur type=\"stop\" number=\"{}\"/>", number + 1).ok();
            }
            for number in 0..beat.slurs.0 {
                write!(all, "<slur type=\"start\" number=\"{}\"/>", number + 1).ok();
            }
            if tuplet.0 {
                all += "<tuplet type=\"start\" number=\"1\"/>";
            }
            if tuplet.1 {
                all += "<tuplet type=\"stop\" number=\"1\"/>";
            }
        }
        let mut groups: BTreeMap<&str, String> = BTreeMap::new();
        for (name, number, starts) in &note.links {
            let sort = if *starts { "start" } else { "stop" };
            if *name == "slide" {
                write!(
                    all,
                    "<slide type=\"{sort}\" number=\"{number}\" line-type=\"solid\"/>"
                )
                .ok();
            } else {
                let text = if *starts { "H" } else { "" };
                let own = groups.entry("technical").or_default();
                write!(
                    own,
                    "<hammer-on type=\"{sort}\" number=\"{number}\">{text}</hammer-on>"
                )
                .ok();
            }
        }
        if !rest {
            for name in &note.signs {
                let (group, text) = sign(name);
                *groups.entry(group).or_default() += &text;
            }
            let technical = groups.entry("technical").or_default();
            if let Some(finger) = note.finger {
                write!(technical, "<fingering>{finger}</fingering>").ok();
            }
            if let Some(pluck) = note.pluck {
                write!(technical, "<pluck>{pluck}</pluck>").ok();
            }
            if let Some((string, fret)) = note.place.filter(|_| self.part.fretted()) {
                write!(technical, "<string>{string}</string><fret>{fret}</fret>").ok();
            }
            if let Some((shape, far)) = note.bend {
                let one = |far: f64, more: &str| {
                    format!("<bend><bend-alter>{far}</bend-alter>{more}</bend>")
                };
                let dip = "<with-bar>dip</with-bar>";
                *technical += &match shape {
                    Bend::Up => one(far, ""),
                    Bend::Return => one(far, "") + &one(-far, "<release/>"),
                    Bend::Held => one(far, "<pre-bend/>"),
                    Bend::Fall => one(far, "<pre-bend/>") + &one(-far, "<release/>"),
                    Bend::Dive => one(-far, dip) + &one(far, &format!("<release/>{dip}")),
                    Bend::Sink => one(-far, "<with-bar>dive</with-bar>"),
                };
            }
            if first {
                if let Some(down) = beat.stroke {
                    *technical += if down { "<down-bow/>" } else { "<up-bow/>" };
                }
                if beat.tremolo > 0 {
                    let own = groups.entry("ornaments").or_default();
                    write!(own, "<tremolo type=\"single\">{}</tremolo>", beat.tremolo).ok();
                }
            }
        }
        for group in ["ornaments", "technical", "articulations"] {
            if let Some(own) = groups.get(group).filter(|g| !g.is_empty()) {
                write!(all, "<{group}>{own}</{group}>").ok();
            }
        }
        if let Some(up) = beat.rolled.filter(|_| !rest) {
            let way = if up { "up" } else { "down" };
            write!(all, "<arpeggiate direction=\"{way}\"/>").ok();
        }
        if first && beat.fermata {
            all += "<fermata/>";
        }
        if all.is_empty() {
            return all;
        }
        format!("<notations>{all}</notations>")
    }
}
/// Anfang und Ende jeder Teilung in einer Folge von Einsätzen.
fn tuplets(beats: &[Beat]) -> Vec<(bool, bool)> {
    let mut all = vec![(false, false); beats.len()];
    let mut from: Option<(usize, (u8, u8), f64, f64)> = None;
    for (i, beat) in beats.iter().enumerate() {
        let ratio = if beat.blank { (1, 1) } else { beat.value.ratio };
        if from.is_some_and(|f| f.1 != ratio)
            && let Some(f) = from.take()
        {
            all[f.0].0 = true;
            all[i - 1].1 = true;
        }
        if ratio.0 == ratio.1 {
            continue;
        }
        let small = 4. * 0.5_f64.powi(i32::from(beat.value.base));
        let own = from.get_or_insert((i, ratio, 0., small));
        own.2 += beat.value.nominal();
        own.3 = own.3.min(small);
        let units = own.2 / (own.3 * f64::from(ratio.0));
        if (units - units.round()).abs() < 1e-6 {
            all[own.0].0 = true;
            all[i].1 = true;
            from = None;
        }
    }
    if let Some(own) = from {
        all[own.0].0 = true;
        all[beats.len() - 1].1 = true;
    }
    all
}

impl Song {
    /// Schreibt das Stück als MusicXML.
    pub fn write(mut self) -> (String, Lost) {
        let mut lost = std::mem::take(&mut self.lost);
        for bar in &mut self.bars {
            bar.plain();
        }
        for part in &mut self.parts {
            part.bars.resize_with(self.bars.len(), Vec::new);
            part.reach(&mut lost);
            for lane in part.bars.iter_mut().flatten() {
                coarse(&mut lane.beats, &mut lost);
            }
            part.link(&mut lost);
        }
        let mut out = String::from("<score-partwise version=\"4.0\">\n");
        let leaf = |name: &str, own: &str| match own.trim() {
            "" => String::new(),
            own => {
                let end = name.split(' ').next().unwrap_or(name);
                format!("<{name}>{}</{end}>", escape(own))
            }
        };
        write!(out, "<work>{}</work>", leaf("work-title", &self.title)).ok();
        write!(
            out,
            "<identification>{}{}{}{}</identification>",
            leaf("creator type=\"composer\"", &self.composer),
            leaf("creator type=\"lyricist\"", &self.lyricist),
            leaf("creator type=\"arranger\"", &self.arranger),
            leaf("rights", &self.rights)
        )
        .ok();
        if !self.subtitle.trim().is_empty() {
            write!(
                out,
                "<credit page=\"1\"><credit-type>subtitle</credit-type>{}</credit>",
                leaf("credit-words", &self.subtitle)
            )
            .ok();
        }
        out += "<part-list>\n";
        for (i, part) in self.parts.iter().enumerate() {
            let id = i + 1;
            let name = match part.name.trim() {
                "" => part.program.map_or("", voice),
                own => own,
            };
            write!(
                out,
                "<score-part id=\"P{id}\"><part-name>{}</part-name>{}",
                escape(name),
                leaf("part-abbreviation", &part.short)
            )
            .ok();
            if part.drums {
                let mut keys: Vec<u8> = part
                    .bars
                    .iter()
                    .flatten()
                    .flat_map(|l| &l.beats)
                    .flat_map(|b| b.notes.iter().chain(b.grace.iter().flat_map(|g| &g.notes)))
                    .map(|n| n.key)
                    .collect();
                keys.sort_unstable();
                keys.dedup();
                for key in &keys {
                    write!(out, "<score-instrument id=\"P{id}-I{key}\"><instrument-name></instrument-name></score-instrument>").ok();
                }
                for key in &keys {
                    write!(out, "<midi-instrument id=\"P{id}-I{key}\"><midi-channel>10</midi-channel><midi-unpitched>{}</midi-unpitched></midi-instrument>", u16::from(*key) + 1).ok();
                }
            } else if let Some(program) = part.program {
                write!(out, "<score-instrument id=\"P{id}-I1\"><instrument-name>{}</instrument-name></score-instrument>", voice(program)).ok();
                write!(out, "<midi-instrument id=\"P{id}-I1\"><midi-program>{}</midi-program></midi-instrument>", program + 1).ok();
            }
            out += "</score-part>\n";
        }
        out += "</part-list>\n";
        for (i, part) in self.parts.iter().enumerate() {
            let mut writer = Writer {
                out: std::mem::take(&mut out),
                part,
                index: i,
                up: -i32::from(part.sounds),
                dynamic: "",
                lines: BTreeMap::new(),
                wedge: BTreeMap::new(),
                ottava: BTreeMap::new(),
            };
            writer.line(&format!("<part id=\"P{}\">", i + 1));
            for bar in 0..self.bars.len() {
                self.measure(&mut writer, bar, i == 0, &mut lost);
            }
            writer.line("</part>");
            out = writer.out;
        }
        out += "</score-partwise>\n";
        (out, lost)
    }
    fn attributes(&self, writer: &mut Writer<'_>, index: usize) {
        let part = writer.part;
        let bar = &self.bars[index];
        let old = index.checked_sub(1).map(|i| &self.bars[i]);
        let mut own = String::new();
        let shift = |fifths: i8| transposed(fifths, writer.up);
        if old.is_none() {
            write!(own, "<divisions>{QUARTER}</divisions>").ok();
        }
        if !part.drums && old.is_none_or(|o| (o.key, o.minor) != (bar.key, bar.minor)) {
            let mode = if bar.minor { "minor" } else { "major" };
            let fifths = shift(bar.key);
            write!(
                own,
                "<key><fifths>{fifths}</fifths><mode>{mode}</mode></key>"
            )
            .ok();
        }
        if old.is_none_or(|o| o.meter != bar.meter) {
            let (beats, unit) = bar.meter;
            write!(
                own,
                "<time><beats>{beats}</beats><beat-type>{unit}</beat-type></time>"
            )
            .ok();
        }
        let clef = |(sign, line, octave): Clef, staff: usize| {
            let name = if sign == 'P' {
                "percussion".into()
            } else {
                sign.to_string()
            };
            let line = if sign == 'P' {
                String::new()
            } else {
                format!("<line>{line}</line>")
            };
            let octave = match octave {
                0 => String::new(),
                own => format!("<clef-octave-change>{own}</clef-octave-change>"),
            };
            format!(
                "<clef number=\"{}\"><sign>{name}</sign>{line}{octave}</clef>",
                staff + 1
            )
        };
        if old.is_none() {
            let tab = part.fretted();
            let staves = part.clefs.len() + usize::from(tab);
            write!(own, "<staves>{staves}</staves>").ok();
            if part.drums {
                own += &clef(('P', 2, 0), 0);
            } else {
                for (staff, first) in part.clefs.iter().enumerate() {
                    own += &clef(*first, staff);
                }
            }
            if tab {
                write!(
                    own,
                    "<clef number=\"{staves}\"><sign>TAB</sign><line>5</line></clef>"
                )
                .ok();
                let count = part.strings.len();
                write!(
                    own,
                    "<staff-details number=\"{staves}\"><staff-lines>{count}</staff-lines>"
                )
                .ok();
                for (i, key) in part.strings.iter().rev().enumerate() {
                    let (step, alter, octave) = spell(i32::from(*key), 0);
                    let step = NAMES[usize::from(step)];
                    let line = i + 1;
                    write!(own, "<staff-tuning line=\"{line}\"><tuning-step>{step}</tuning-step><tuning-alter>{alter}</tuning-alter><tuning-octave>{octave}</tuning-octave></staff-tuning>").ok();
                }
                if part.capo > 0 {
                    write!(own, "<capo>{}</capo>", part.capo).ok();
                }
                own += "</staff-details>";
            }
            if part.sounds != 0 && !part.drums {
                let (octave, rest) = (part.sounds / 12, part.sounds % 12);
                write!(own, "<transpose><chromatic>{rest}</chromatic><octave-change>{octave}</octave-change></transpose>").ok();
            }
        } else if !part.drums {
            for lane in &part.bars[index] {
                if let Some(own_clef) = lane.clef {
                    own += &clef(own_clef, lane.staff);
                }
            }
        }
        let covers = |bar: usize| {
            let own = |far: usize, most: u8| {
                let from = bar.checked_sub(far)?;
                part.again.get(&from).copied().filter(|n| *n >= most)
            };
            own(0, 1).or_else(|| own(1, 2))
        };
        let (now, old) = (covers(index), index.checked_sub(1).and_then(covers));
        if now != old {
            for staff in 1..=part.clefs.len() {
                if old.is_some() {
                    write!(own, "<measure-style number=\"{staff}\"><measure-repeat type=\"stop\"/></measure-style>").ok();
                }
                if let Some(bars) = now {
                    write!(own, "<measure-style number=\"{staff}\"><measure-repeat type=\"start\" slashes=\"{bars}\">{bars}</measure-repeat></measure-style>").ok();
                }
            }
        }
        if !own.is_empty() {
            writer.line(&format!("<attributes>{own}</attributes>"));
        }
    }
    fn measure(&self, writer: &mut Writer<'_>, index: usize, first: bool, lost: &mut Lost) {
        let bar = &self.bars[index];
        let part = writer.part;
        let pickup = self.pickup && index == 0;
        let hint = if pickup || bar.uncounted {
            " implicit=\"yes\""
        } else {
            ""
        };
        let number = if self.pickup { index } else { index + 1 };
        writer.line(&format!("<measure number=\"{number}\"{hint}>"));
        let before = index.checked_sub(1).map(|i| &self.bars[i]);
        let after = self.bars.get(index + 1);
        // Gleiche Klammern nebeneinander gelten als eine.
        let begins =
            bar.ending != 0 && before.is_none_or(|b| b.ending != bar.ending || b.close > 0);
        let ends = bar.ending != 0 && after.is_none_or(|a| a.ending != bar.ending || bar.close > 0);
        let numbers = (0..16).filter(|i| bar.ending >> i & 1 == 1);
        let numbers: Vec<_> = numbers.map(|i| (i + 1).to_string()).collect();
        let numbers = numbers.join(", ");
        if bar.open || begins {
            let mut own = String::from("<barline location=\"left\">");
            if begins {
                write!(own, "<ending number=\"{numbers}\" type=\"start\"/>").ok();
            }
            if bar.open {
                own += "<repeat direction=\"forward\"/>";
            }
            writer.line(&(own + "</barline>"));
        }
        self.attributes(writer, index);
        if first {
            self.header(writer, bar);
        }
        let ticks = |quarters: f64| (quarters * QUARTER).round() as i64;
        let content = part.bars[index]
            .iter()
            .map(|l| l.beats.iter().map(|b| b.quarters()).sum::<f64>());
        let content = content.fold(0., f64::max);
        let length = match bar.length {
            Some(own) => own,
            None if pickup => content.min(bar.quarters()),
            None => bar.quarters(),
        };
        // Ein überfüllter Takt wird länger, statt Noten zu verlieren.
        let length = if length > 0. { length } else { bar.quarters() };
        let length = if pickup || bar.length.is_some() {
            length
        } else {
            length.max(self.fullest(index))
        };
        if part.bars[index].is_empty() {
            let own = ticks(length);
            writer.line(&format!("<note><rest measure=\"yes\"/><duration>{own}</duration><voice>1</voice><staff>1</staff></note>"));
        }
        let mut used = 0;
        for (number, lane) in part.bars[index].iter().enumerate() {
            if used > 0 {
                writer.line(&format!("<backup><duration>{used}</duration></backup>"));
            }
            used = 0;
            let mut at = 0.;
            let marks = tuplets(&lane.beats);
            for (beat, marks) in lane.beats.iter().zip(marks) {
                let end = at + beat.quarters();
                if end > length + 1e-4 {
                    lost.add("Einsätze über das Taktende hinaus");
                    break;
                }
                let own = ticks(end) - ticks(at);
                writer.spans(number, lane.staff, Some(beat));
                writer.before(beat, lane.staff);
                if beat.blank {
                    writer.line(&format!("<forward><duration>{own}</duration></forward>"));
                } else {
                    let key = transposed(bar.key, writer.up);
                    for grace in &beat.grace {
                        writer.beat(
                            grace,
                            number + 1,
                            lane.staff,
                            None,
                            key,
                            (false, false),
                            beat.slash,
                        );
                    }
                    writer.beat(beat, number + 1, lane.staff, Some(own), key, marks, false);
                }
                used += own;
                at = end;
            }
            let last = index + 1 == self.bars.len();
            let goes = |kind: usize| {
                let next = part.bars.get(index + 1).and_then(|b| b.get(number));
                next.and_then(|l| l.beats.first())
                    .is_some_and(|b| match kind {
                        0 => b.notes.iter().any(|n| n.mute),
                        1 => b.notes.iter().any(|n| n.ring),
                        2 => b.notes.iter().any(|n| n.shake),
                        3 => b.wedge.is_some(),
                        _ => b.ottava != 0,
                    })
            };
            if last || !(0..5).any(goes) {
                writer.spans(number, lane.staff, None);
            }
        }
        let line = match &bar.line {
            Some(Line::Double) => "light-light",
            Some(Line::Final) => "light-heavy",
            Some(Line::Dashed) => "dashed",
            None => "",
        };
        if ends || bar.close > 0 || !line.is_empty() {
            let mut own = String::from("<barline location=\"right\">");
            if !line.is_empty() && bar.close == 0 {
                write!(own, "<bar-style>{line}</bar-style>").ok();
            }
            if ends {
                write!(own, "<ending number=\"{numbers}\" type=\"stop\"/>").ok();
            }
            if bar.close > 0 {
                write!(
                    own,
                    "<repeat direction=\"backward\" times=\"{}\"/>",
                    bar.close.max(2)
                )
                .ok();
            }
            writer.line(&(own + "</barline>"));
        }
        writer.line("</measure>");
    }
    /// Längster Inhalt eines Takts, höchstens das Doppelte der Taktart.
    fn fullest(&self, index: usize) -> f64 {
        let lanes = self.parts.iter().flat_map(|p| &p.bars[index]);
        let own = lanes.map(|l| l.quarters());
        own.fold(0., f64::max).min(2. * self.bars[index].quarters())
    }
    /// Angaben über dem System stehen bei der ersten Stimme.
    fn header(&self, writer: &mut Writer<'_>, bar: &Bar) {
        if !bar.section.trim().is_empty() {
            let text = escape(bar.section.trim());
            writer.direction(&format!("<direction placement=\"above\"><direction-type><rehearsal>{text}</rehearsal></direction-type>"), 0);
        }
        let offset = |at: f64| match (at * QUARTER).round() as i64 {
            0 => String::new(),
            own => format!("<offset sound=\"yes\">{own}</offset>"),
        };
        for (at, tempo, text) in &bar.tempo {
            let mut own = String::from("<direction placement=\"above\">");
            if !text.trim().is_empty() {
                write!(
                    own,
                    "<direction-type><words>{}</words></direction-type>",
                    escape(text.trim())
                )
                .ok();
            }
            let tempo = (tempo * 100.).round() / 100.;
            write!(own, "<direction-type><metronome><beat-unit>quarter</beat-unit><per-minute>{tempo}</per-minute></metronome></direction-type>{}<sound tempo=\"{tempo}\"/></direction>", offset(*at)).ok();
            writer.line(&own);
        }
        for jump in &bar.jumps {
            let (sign, text, sound) = match jump {
                Jump::Segno => ("<segno/>", "", "segno=\"segno\""),
                Jump::Coda => ("<coda/>", "", "coda=\"coda\""),
                Jump::Fine => ("", "Fine", "fine=\"yes\""),
                Jump::ToCoda => ("", "To Coda", "tocoda=\"coda\""),
                Jump::DaCapo => ("", "D.C.", "dacapo=\"yes\""),
                Jump::DalSegno => ("", "D.S.", "dalsegno=\"segno\""),
            };
            let sign = match text {
                "" => sign.to_owned(),
                own => format!("<words>{own}</words>"),
            };
            writer.line(&format!("<direction placement=\"above\"><direction-type>{sign}</direction-type><sound {sound}/></direction>"));
        }
        for text in &bar.words {
            writer.direction(&words(text, true), 0);
        }
        for (at, name) in &bar.chords {
            let at = (at * QUARTER).round() as i64;
            if let Some(own) = harmony(name, &[], at) {
                writer.line(&own);
            }
        }
    }
}
/// Vorzeichen einer Tonart, um so viele Halbtöne höher geschrieben.
fn transposed(fifths: i8, up: i32) -> i8 {
    let own = i32::from(fifths) + 7 * up.rem_euclid(12);
    let own = own.rem_euclid(12);
    let own = if up.rem_euclid(12) == 0 {
        i32::from(fifths)
    } else if own > 6 {
        own - 12
    } else {
        own
    };
    own.clamp(-7, 7) as i8
}
