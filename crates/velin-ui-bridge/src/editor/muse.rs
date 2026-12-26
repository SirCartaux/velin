//! Austausch mit MuseScore ab Fassung 3. Gelesene Stücke werden zu MusicXML
//! und nehmen denselben Weg wie andere Dateien, alles Übrige nennt der Bericht.
use super::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use velin_format::muse::Muse;
use velin_model::{Stroke, StrokeHead, StrokeStem, VoiceNumber};
mod group;
mod layout;
mod write;
use velin_format::xml::{Node, escape};
pub(super) use write::export;

const WHOLE: f64 = TickGrid::WHOLE as f64;
const SPATIUM: &[&str] = &["Spatium", "spatium"];
const QUARTER: usize = TickGrid::WHOLE / 4;
/// Reine Gestaltung oder innere Angaben, die Vélin selbst bestimmt.
const QUIET: &str = "eid offset pos color z track linkedMain linked score autoplace placement \
    minDistance noOffset stretch small Beam Stem Hook NoteDot StemSlash Events velocity veloType \
    veloOffset tuning play line mirror dotPosition fixed fixedLine location visible spanSlash \
    BeamMode StemDirection dots durationType duration pitch tpc tpc2 fret string head headType \
    headGroup headScheme ghost irregular MeasureNumber multiMeasureRest voice vspacerUp \
    vspacerDown vspacerFixed showCourtesySig measureRepeatCount lid noStem dead crossMeasure \
    userAccidental endTuplet Tuplet ArpeggioSpan noteDots mainNote userVelocity spatiumMultiplier \
    LayoutBreak StaffTypeChange startRepeat endRepeat breakMMRest slash combineVoices keepWithNext syncTicks \
    text style acciaccatura appoggiatura grace4 grace8after grace16 grace16after grace32 \
    grace32after isGracesBefore SystemDivider SystemLockIndicator slashStyle staffMove move";

/// Takt und Ort darin.
type Place = (i64, i64);
/// Ein Bild an einer Note.
pub(super) struct Pinned {
    pub staff: usize,
    pub voice: usize,
    pub place: Place,
    pub name: String,
    /// Hundertstel Millimeter.
    pub width: Option<i32>,
}
/// Das Stück als MusicXML und was darin keinen Platz hat.
struct Converted {
    root: Node,
    pictures: Vec<Pinned>,
    sets: Vec<Vec<Drum>>,
    report: Vec<String>,
    layout: layout::Wishes,
}
/// Ein Schritt durch eine Stimme.
struct Step<'a> {
    node: &'a Node,
    at: f64,
    length: f64,
    ratio: (u32, u32),
}
/// Ein von Hand gesetztes Vorzeichen, es steht immer vor seiner Note.
fn by_hand(name: &str, bracket: i64) -> Option<String> {
    let own = match name.strip_prefix("accidental")? {
        "Flat" => "flat",
        "Natural" => "natural",
        "Sharp" => "sharp",
        "DoubleSharp" => "double-sharp",
        "DoubleFlat" => "flat-flat",
        _ => return None,
    };
    let round = if bracket > 0 {
        " parentheses=\"yes\""
    } else {
        ""
    };
    Some(format!(
        "<accidental cautionary=\"yes\"{round}>{own}</accidental>"
    ))
}
/// Eine Linie, deren Ende noch kommt.
struct Open {
    kind: String,
    staff: usize,
    voice: usize,
    from: Place,
    number: usize,
    /// Element, mit dem sie endet.
    end: String,
}
struct Tone {
    head: String,
    marks: Vec<(&'static str, String)>,
    tail: String,
}
enum Entry {
    Raw(String),
    Chord(Vec<Tone>),
}
/// Ein Schlag aus dem Set der Datei.
struct Drum {
    /// Taste der Datei und die nach General MIDI, die hier klingt.
    pitch: u8,
    key: u8,
    head: String,
    line: i64,
    name: String,
    voice: u8,
    stem: i64,
}

struct Reader<'a> {
    report: BTreeMap<String, usize>,
    drums: Vec<Drum>,
    /// Linien der obersten Zeile des Instruments.
    lines: i64,
    /// Sets je Instrument, auch mit Schlägen, die nicht vorkommen.
    sets: Vec<Vec<Drum>>,
    /// Stufen und Halbtöne vom geschriebenen zum klingenden Ton.
    by: (i64, i64),
    /// Kennung des spielenden Instruments, sofern die Stimme wechselt.
    playing: String,
    open: Vec<Open>,
    number: usize,
    /// Oktavlinien: Zeile, Beginn, Ende und Oktaven.
    octaves: Vec<(usize, Place, Place, i64)>,
    pictures: Vec<Pinned>,
    quiet: HashSet<&'a str>,
    spatium: f64,
    /// Wartet auf die nächste Note.
    pending: Vec<(&'static str, String)>,
    part: usize,
    first: usize,
}

fn fraction(text: &str) -> f64 {
    let (up, down) = text.trim().split_once('/').unwrap_or((text.trim(), "1"));
    let down = down.parse::<f64>().ok().filter(|d| *d > 0.);
    up.parse::<f64>().unwrap_or(0.) / down.unwrap_or(1.)
}
fn ticks(whole: f64) -> i64 {
    (whole * WHOLE).round() as i64
}
fn length(name: &str) -> Option<f64> {
    Some(match name {
        "long" => 4.,
        "breve" => 2.,
        "whole" => 1.,
        "half" => 0.5,
        "quarter" => 0.25,
        "eighth" => 0.125,
        other => {
            let digits = other.trim_end_matches(|c: char| c.is_ascii_alphabetic());
            1. / digits.parse::<f64>().ok().filter(|n| *n >= 16.)?
        }
    })
}
/// Ein Stück Text mit fett, kursiv und unterstrichen oder der Name eines
/// Zeichens.
enum Piece {
    Text(String, bool, bool, bool),
    Sign(String),
}
fn pieces(text: &str) -> Vec<Piece> {
    pieces_on(text, false, false)
}
/// Dasselbe mit der Grundschrift des Stils, `<i></i>` hebt sie auf.
fn pieces_on(text: &str, bold: bool, italic: bool) -> Vec<Piece> {
    let (mut all, mut bold, mut italic, mut sign) = (Vec::new(), bold, italic, false);
    let mut lined = false;
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(tag) = rest.strip_prefix('<') {
            let end = tag.find('>').unwrap_or(tag.len());
            match &tag[..end] {
                "u" => lined = true,
                "/u" => lined = false,
                "b" => bold = true,
                "/b" => bold = false,
                "b/" => bold = false,
                "i/" => italic = false,
                "i" => italic = true,
                "/i" => italic = false,
                "sym" => sign = true,
                "/sym" => sign = false,
                "br/" | "br" => all.push(Piece::Text("\n".into(), bold, italic, false)),
                _ => {}
            }
            rest = tag.get(end + 1..).unwrap_or("");
            continue;
        }
        let end = rest.find('<').unwrap_or(rest.len());
        let own = [
            ("&lt;", "<"),
            ("&gt;", ">"),
            ("&quot;", "\""),
            ("&apos;", "'"),
        ];
        let own = own
            .iter()
            .fold(rest[..end].to_owned(), |t, (a, b)| t.replace(a, b));
        let own = own.replace("&amp;", "&");
        all.push(match sign {
            true => Piece::Sign(own),
            false => Piece::Text(own, bold, italic, lined),
        });
        rest = &rest[end..];
    }
    all
}
/// Text ohne Auszeichnung, bekannte Zeichen als Buchstaben.
fn plain(text: &str) -> String {
    let own = pieces(text).into_iter().map(|p| match p {
        Piece::Text(text, ..) => text,
        Piece::Sign(name) => match &*name {
            "accidentalFlat" | "csymAccidentalFlat" => "♭".into(),
            "accidentalSharp" | "csymAccidentalSharp" => "♯".into(),
            "accidentalNatural" | "csymAccidentalNatural" => "♮".into(),
            "space" => " ".into(),
            _ => String::new(),
        },
    });
    own.collect::<String>().trim().to_owned()
}
/// Textteile für MusicXML, Zeichen mit Namen bleiben Zeichen.
fn words(text: &str) -> String {
    words_on(text, false, false)
}
fn words_on(text: &str, bold: bool, italic: bool) -> String {
    let mut out = String::new();
    for piece in pieces_on(text, bold, italic) {
        match piece {
            Piece::Text(text, bold, italic, lined) if !text.is_empty() => {
                let lined = if lined { " underline=\"1\"" } else { "" };
                let bold = if bold { "bold" } else { "normal" };
                let italic = if italic { "italic" } else { "normal" };
                out += &format!(
                    "<words font-weight=\"{bold}\" font-style=\"{italic}\"{lined} \
                    space=\"preserve\">{}</words>",
                    escape(&text)
                );
            }
            Piece::Sign(name) => out += &format!("<symbol>{}</symbol>", escape(&name)),
            Piece::Text(..) => {}
        }
    }
    out
}
fn number(node: &Node, name: &str) -> i64 {
    node.number(name).unwrap_or(0)
}
/// Stufe, Vorzeichen und Oktave aus Quintenlage und Tonhöhe.
fn spelled(tpc: i64, midi: i64) -> (char, i64, i64) {
    let at = (tpc + 1).rem_euclid(7) as usize;
    let alter = (tpc + 1).div_euclid(7) - 2;
    let step = b"FCGDAEB"[at] as char;
    let base = [5, 0, 7, 2, 9, 4, 11][at];
    (step, alter, (midi - alter - base).div_euclid(12) - 1)
}
fn clef(name: &str) -> Option<(&'static str, u8, i8)> {
    Some(match name {
        "G" => ("G", 2, 0),
        "G8vb" | "G8vbo" | "G8vbp" => ("G", 2, -1),
        "G15mb" => ("G", 2, -2),
        "G8va" => ("G", 2, 1),
        "G15ma" => ("G", 2, 2),
        "G1" => ("G", 1, 0),
        "F" => ("F", 4, 0),
        "F8vb" => ("F", 4, -1),
        "F15mb" => ("F", 4, -2),
        "F8va" => ("F", 4, 1),
        "F15ma" => ("F", 4, 2),
        "F3" => ("F", 3, 0),
        "F5" => ("F", 5, 0),
        "C1" => ("C", 1, 0),
        "C2" => ("C", 2, 0),
        "C3" => ("C", 3, 0),
        "C4" => ("C", 4, 0),
        "C5" => ("C", 5, 0),
        "PERC" | "PERC2" => ("percussion", 2, 0),
        "TAB" | "TAB4" | "TAB_SERIF" | "TAB2" | "TAB4_SERIF" => ("TAB", 5, 0),
        _ => return None,
    })
}
fn clef_text(name: &str, staff: usize) -> Option<String> {
    let (sign, line, octave) = clef(name)?;
    let octave = match octave {
        0 => String::new(),
        n => format!("<clef-octave-change>{n}</clef-octave-change>"),
    };
    Some(format!(
        "<attributes><clef number=\"{staff}\"><sign>{sign}</sign><line>{line}</line>\
        {octave}</clef></attributes>"
    ))
}
/// Gruppe und Elemente eines Zeichens an der Note, ohne „Above“ und „Below“.
fn sign(name: &str) -> Option<&'static [(&'static str, &'static str)]> {
    const A: &str = "articulations";
    const T: &str = "technical";
    const O: &str = "ornaments";
    let name = name.trim_end_matches("Above").trim_end_matches("Below");
    Some(match name {
        "articStaccato" => &[(A, "staccato")],
        "articStaccatissimo" => &[(A, super::musicxml::DROP)],
        "articStaccatissimoStroke" => &[(A, "spiccato")],
        "articStaccatissimoWedge" => &[(A, "staccatissimo")],
        "articStress" => &[(A, "stress")],
        "articTenuto" => &[(A, "tenuto")],
        "articAccent" => &[(A, "accent")],
        "articMarcato" => &[(A, "strong-accent")],
        "articSoftAccent" => &[(A, "soft-accent")],
        "articTenutoStaccato" => &[(A, "staccato"), (A, "tenuto")],
        "articAccentStaccato" => &[(A, "staccato"), (A, "accent")],
        "articMarcatoStaccato" => &[(A, "staccato"), (A, "strong-accent")],
        "articTenutoAccent" => &[(A, "tenuto"), (A, "accent")],
        "articMarcatoTenuto" => &[(A, "tenuto"), (A, "strong-accent")],
        "stringsUpBow" => &[(T, "up-bow")],
        "stringsDownBow" => &[(T, "down-bow")],
        "stringsHarmonic" => &[(T, "harmonic")],
        "brassMuteOpen" => &[(T, "open")],
        "brassMuteClosed" => &[(T, "stopped")],
        "pluckedSnapPizzicato" => &[(T, "snap-pizzicato")],
        "ornamentTrill" => &[(O, "trill-mark")],
        "ornamentTurn" => &[(O, "turn")],
        "ornamentTurnInverted" => &[(O, "inverted-turn")],
        "ornamentMordent" => &[(O, "mordent")],
        "ornamentShortTrill" => &[(O, "inverted-mordent")],
        _ => return None,
    })
}
const DYNAMICS: &str = "pppppp ppppp pppp ppp pp p mp mf f ff fff ffff fffff ffffff fp pf sf sfz \
    sff sffz sfp sfpp rfz rf fz n";

/// Schritte einer Stimme mit ihrer Lage im Takt.
fn steps(voice: &Node, whole: f64) -> Vec<Step<'_>> {
    let (mut at, mut ratios, mut all) = (0., Vec::new(), Vec::new());
    for node in &voice.children {
        let ratio = ratios
            .iter()
            .fold((1, 1), |a, b: &(u32, u32)| (a.0 * b.0, a.1 * b.1));
        let mut own = 0.;
        match &*node.name {
            "location" => at += fraction(node.value("fractions").unwrap_or("0")),
            "Tuplet" => ratios.push((
                node.number("actualNotes").unwrap_or(3).max(1),
                node.number("normalNotes").unwrap_or(2).max(1),
            )),
            "endTuplet" => {
                ratios.pop();
            }
            "Chord" | "Rest" | "MeasureRepeat" if !grace(node) => {
                let kind = node.value("durationType").unwrap_or("quarter");
                own = match (node.value("duration"), length(kind)) {
                    (Some(text), _) => fraction(text),
                    (None, Some(base)) => {
                        let dots = node.number::<i32>("dots").unwrap_or(0).clamp(0, 4);
                        base * (2. - 0.5f64.powi(dots))
                    }
                    (None, None) => whole,
                };
                own *= f64::from(ratio.1) / f64::from(ratio.0);
            }
            _ => {}
        }
        all.push(Step {
            node,
            at,
            length: own,
            ratio,
        });
        at += own;
    }
    all
}
/// Balken einer Stimme je Schritt: Anfang, Mitte oder Ende.
fn beams(steps: &[Step<'_>], meter: (i64, i64)) -> HashMap<usize, &'static str> {
    let (mut all, mut index) = (Vec::new(), Vec::new());
    let (mut open, mut count) = (Vec::new(), 0);
    for (i, step) in steps.iter().enumerate() {
        match &*step.node.name {
            "Tuplet" => {
                count += 1;
                open.push(count);
            }
            "endTuplet" => {
                open.pop();
            }
            "Chord" | "Rest" | "MeasureRepeat" if !grace(step.node) => {
                let kind = step.node.value("durationType").and_then(length);
                all.push(group::Short {
                    at: ticks(step.at),
                    ticks: ticks(step.at + step.length) - ticks(step.at),
                    value: kind.unwrap_or(1.),
                    rest: step.node.name != "Chord",
                    tuplet: open.first().copied(),
                    mode: step.node.value("BeamMode").unwrap_or("").to_owned(),
                });
                index.push(i);
            }
            _ => {}
        }
    }
    let joined = group::joined(meter, &all);
    let sounding: Vec<usize> = (0..all.len()).filter(|i| !all[*i].rest).collect();
    let mut out = HashMap::new();
    for (k, own) in sounding.iter().enumerate() {
        let next = sounding.get(k + 1).is_some_and(|n| joined[*n]);
        let state = match (joined[*own], next) {
            (false, true) => "begin",
            (true, true) => "continue",
            (true, false) => "end",
            (false, false) => continue,
        };
        out.insert(index[*own], state);
    }
    out
}
fn grace(node: &Node) -> bool {
    let own = |n: &Node| n.name.starts_with("grace") || n.name == "acciaccatura";
    node.children
        .iter()
        .any(|n| own(n) || n.name == "appoggiatura")
}
fn moved((bar, at): Place, by: Option<&Node>) -> Place {
    let Some(own) = by else {
        return (bar, at);
    };
    let own = own.child("location").unwrap_or(own);
    let step = ticks(fraction(own.value("fractions").unwrap_or("0")));
    (bar + number(own, "measures"), at + step)
}
fn direction(kind: &str, staff: usize, below: bool, sound: &str) -> String {
    let place = if below { "below" } else { "above" };
    format!(
        "<direction placement=\"{place}\"><direction-type>{kind}</direction-type>\
        <staff>{staff}</staff>{sound}</direction>"
    )
}

/// Von Hand gewählte Seite eines Bogens, ältere Dateien nennen sie als Zahl.
fn side(bow: Option<&Node>) -> &'static str {
    let own = bow.and_then(|b| b.value("up"));
    super::signs::side_out(match own.map(str::trim) {
        Some("up" | "1") => Some(true),
        Some("down" | "2") => Some(false),
        _ => None,
    })
}

impl Reader<'_> {
    fn note(&mut self, what: &str) {
        *self.report.entry(what.into()).or_default() += 1;
    }
    /// Taste, mit der ein Schlag hier klingt. Was nur ähnlich oder gar nicht
    /// klingt, steht einzeln im Bericht.
    fn sound(&mut self, set: &str, pitch: u8, name: &str) -> u8 {
        let foreign = set.starts_with("marching") || set.contains("mdl");
        let general = (32..=87).contains(&pitch);
        if general && !foreign {
            return pitch;
        }
        match local(set, name) {
            Some((key, true)) => key,
            Some((key, false)) => {
                let like = velin_instruments::drum_name(key);
                self.note(&format!("Schlag „{name}“ klingt ersatzweise wie „{like}“"));
                key
            }
            None if general || (27..=31).contains(&pitch) => pitch,
            None => {
                self.note(&format!(
                    "Schlag „{name}“ (Taste {pitch}) fehlt, er bleibt stumm"
                ));
                pitch
            }
        }
    }
    /// Schlag für eine Taste, die im Set der Datei fehlt.
    fn unlisted(&mut self, pitch: u8) -> Drum {
        let all = velin_instruments::beats("drumset").iter();
        let own = all.chain(velin_instruments::beats("percussion"));
        let own = own.into_iter().find(|b| b.key == pitch);
        let name = own.map_or_else(
            || velin_instruments::drum_name(pitch).to_owned(),
            |b| b.name.to_owned(),
        );
        self.note(&format!(
            "Taste {pitch} fehlt im Set der Datei und heißt jetzt „{name}“"
        ));
        Drum {
            pitch,
            key: pitch,
            head: match own.map(|b| b.head) {
                Some('x') => "cross",
                Some('c') => "xcircle",
                Some('d') => "diamond",
                Some('t') => "triangle-up",
                _ => "normal",
            }
            .to_owned(),
            line: match self.lines {
                1 => 0,
                _ => own.map_or(4, |b| i64::from(b.position)),
            },
            name,
            voice: 0,
            stem: 1,
        }
    }
    fn unknown(&mut self, node: &Node) {
        if !self.quiet.contains(&*node.name) {
            self.note(&format!("MuseScore-Element „{}“", node.name));
        }
    }
    fn begin(&mut self, kind: &str, lane: (usize, usize), from: Place, end: String) -> usize {
        self.number += 1;
        self.open.push(Open {
            kind: kind.into(),
            staff: lane.0,
            voice: lane.1,
            from,
            number: self.number,
            end: end.replace("NUMMER", &self.number.to_string()),
        });
        self.number
    }
    fn finish(&mut self, kind: &str, lane: (usize, usize), from: Place) -> Option<Open> {
        let fits = |o: &Open| o.kind == kind && o.from == from;
        let own = |o: &&Open| fits(o) && (o.staff, o.voice) == lane;
        let at = self.open.iter().position(|o| own(&o));
        let at = at.or_else(|| self.open.iter().position(fits));
        at.map(|at| self.open.remove(at))
    }
    /// Ein Zeichen zwischen den Noten.
    fn between(&mut self, node: &Node, lane: (usize, usize), at: Place, last: &mut Vec<Entry>) {
        let staff = lane.0 + 1;
        let below = |usual: bool| node.value("placement").map_or(usual, |p| p == "below");
        let text = node.value("text").unwrap_or("");
        let mut raw = |text: String| last.push(Entry::Raw(text));
        match &*node.name {
            "Clef" => {
                let name = node.value("transposingClefType");
                let name = name.or(node.value("concertClefType")).unwrap_or("G");
                match clef_text(name, staff) {
                    Some(own) => raw(own),
                    None => self.note("Schlüssel"),
                }
            }
            "KeySig" => {
                let own = ["actualKey", "accidental", "concertKey"];
                let own = own.iter().find_map(|k| node.number::<i64>(k)).unwrap_or(0);
                if node.child("custom").is_some_and(|c| c.text() == "1") {
                    self.note("Eigene Vorzeichnungen");
                }
                let mode = node.value("mode").filter(|m| *m == "minor" || *m == "none");
                let mode = mode.map_or(String::new(), |m| format!("<mode>{m}</mode>"));
                raw(format!(
                    "<attributes><key number=\"{staff}\"><fifths>{own}</fifths>{mode}</key>\
                    </attributes>"
                ));
            }
            "TimeSig" => {
                let look = match number(node, "subtype") {
                    1 => " symbol=\"common\"",
                    2 => " symbol=\"cut\"",
                    _ => "",
                };
                let parts = node.value("textN").filter(|t| t.contains('+'));
                let (up, down) = (number(node, "sigN"), number(node, "sigD"));
                let up = parts.map_or(up.to_string(), str::to_owned);
                raw(format!(
                    "<attributes><time number=\"{staff}\"{look}><beats>{up}</beats>\
                    <beat-type>{down}</beat-type></time></attributes>"
                ));
                if node.child("stretchN").is_some() {
                    self.note("Eigene Taktarten einzelner Zeilen");
                }
            }
            "Dynamic" => {
                let name = node.value("subtype").unwrap_or("");
                if DYNAMICS.split(' ').any(|d| d == name) {
                    let own = format!("<dynamics><{name}/></dynamics>");
                    raw(direction(&own, staff, below(true), ""));
                } else if !plain(text).is_empty() {
                    raw(direction(&words(text), staff, below(true), ""));
                }
            }
            "Tempo" => raw(self.tempo(node, staff)),
            "RehearsalMark" => {
                let own = format!("<rehearsal>{}</rehearsal>", escape(&plain(text)));
                raw(direction(&own, staff, false, ""));
            }
            "StaffText" | "SystemText" | "Expression" | "PlayTechAnnotation" | "Sticking"
            | "Text" => {
                if !plain(text).is_empty() || text.contains("<sym>") {
                    let soft = node.name == "Expression";
                    let system = node.name == "SystemText";
                    let own = words_on(text, system, soft);
                    let own = direction(&own, staff, below(soft) && !system, "");
                    raw(match system {
                        true => own.replacen("<direction ", "<direction system=\"only-top\" ", 1),
                        false => own,
                    });
                }
            }
            // Der Wechsel selbst steht am Taktanfang, siehe `players`.
            "InstrumentChange" => {}
            "Harmony" => match self.harmony(node, staff) {
                Some(own) => raw(own),
                None => self.note("Akkordsymbole"),
            },
            "FretDiagram" => {
                self.note("Griffbilder");
                if let Some(own) = node.child("Harmony") {
                    self.between(own, lane, at, last);
                }
            }
            "Fermata" => self.pending.push(("", "<fermata/>".into())),
            "Breath" => {
                let name = node.value("symbol").unwrap_or("breathMarkComma");
                let name = match name.starts_with("caesura") {
                    true => "caesura",
                    false => "breath-mark",
                };
                let pause = node.number::<f64>("pause").filter(|p| *p > 0.);
                let pause = pause.map_or(String::new(), |p| format!(" pause=\"{p}\""));
                let mut before = last.iter_mut().rev();
                let before = before.find_map(|e| match e {
                    Entry::Chord(tones) => tones.first_mut(),
                    Entry::Raw(_) => None,
                });
                match before {
                    Some(tone) => tone
                        .marks
                        .push(("articulations", format!("<{name}{pause}/>"))),
                    None => self.note("Atemzeichen"),
                }
            }
            "Image" => {
                let name = node.value("linkPath").filter(|n| !n.is_empty());
                let name = name.or(node.value("path")).unwrap_or("").to_owned();
                self.pictures.push(Pinned {
                    staff: self.first + lane.0,
                    voice: lane.1,
                    place: at,
                    name,
                    width: self.wide(node),
                });
            }
            "Spanner" => {
                let own = self.span(node, lane, at);
                last.extend(own.into_iter().map(Entry::Raw));
            }
            "Marker" | "Jump" => last.extend(self.jump(node, staff).map(Entry::Raw)),
            "BarLine" => {}
            _ => self.unknown(node),
        }
    }
    fn wide(&self, image: &Node) -> Option<i32> {
        let wide = image.child("size")?.attribute("w")?.parse::<f64>().ok()?;
        let spaces = image.value("sizeIsSpatium").is_none_or(|v| v == "1");
        let unit = if spaces { self.spatium } else { 1. };
        Some((wide * unit * 100.).round().clamp(50., 6000.) as i32)
    }
    fn tempo(&self, node: &Node, staff: usize) -> String {
        let text = node.value("text").unwrap_or("");
        let pace = node.number::<f64>("tempo");
        let quarters = pace.unwrap_or(2.) * 60.;
        // „a tempo“ trägt immer 120, gemeint ist das Tempo vor dem Verlauf.
        let words = plain(text);
        let bare = words.trim_end_matches('.');
        let usual = pace.is_none_or(|p| p == 2.);
        let back = bare.eq_ignore_ascii_case("a tempo") && usual;
        if back || node.value("type") == Some("aTempo") {
            return direction("<words>a tempo</words>", staff, false, "");
        }
        let first = velin_playback::tempo::parse(&words).and_then(|m| m.change());
        let first = first == Some(velin_playback::tempo::Change::Primo);
        let sound = match first && (usual || node.value("type") == Some("tempoPrimo")) {
            true => String::new(),
            false => format!("<sound tempo=\"{quarters}\"/>"),
        };
        let all = pieces(text);
        let at = all
            .iter()
            .position(|p| matches!(p, Piece::Sign(n) if n.starts_with("metNote")));
        let unit = at.and_then(|at| {
            let Piece::Sign(name) = &all[at] else {
                return None;
            };
            Some(match name.trim_end_matches("Up").trim_end_matches("Down") {
                "metNoteWhole" => ("whole", 4.),
                "metNoteHalf" => ("half", 2.),
                "metNoteQuarter" => ("quarter", 1.),
                "metNote8th" => ("eighth", 0.5),
                "metNote16th" => ("16th", 0.25),
                _ => return None,
            })
        });
        let Some((at, (unit, size))) = at.zip(unit) else {
            return direction(&words_on(text, true, false), staff, false, &sound);
        };
        let rest = all[at + 1..].iter();
        let dot = rest
            .clone()
            .any(|p| matches!(p, Piece::Sign(n) if n == "metAugmentationDot"));
        let size = if dot { size * 1.5 } else { size };
        let dot = if dot { "<beat-unit-dot/>" } else { "" };
        let before = text.find("<sym>").map_or("", |i| &text[..i]);
        let mut kind = String::new();
        if !plain(before).is_empty() {
            kind = words_on(before, true, false) + "</direction-type><direction-type>";
        }
        kind += &format!(
            "<metronome><beat-unit>{unit}</beat-unit>{dot}<per-minute>{}</per-minute></metronome>",
            (quarters / size * 100.).round() / 100.
        );
        direction(&kind, staff, false, &sound)
    }
    fn harmony(&self, node: &Node, staff: usize) -> Option<String> {
        let own = node.child("harmonyInfo").unwrap_or(node);
        let tone = |what: &str, key: &str| {
            let (step, alter, _) = spelled(own.number::<i64>(key)?, 60);
            Some(format!(
                "<{what}><{what}-step>{step}</{what}-step><{what}-alter>{alter}</{what}-alter>\
                </{what}>"
            ))
        };
        let name = plain(own.value("name").unwrap_or(""));
        let Some(root) = tone("root", "root") else {
            let none = name.replace(['.', ' '], "").eq_ignore_ascii_case("nc");
            return none.then(|| {
                format!(
                    "<harmony><root><root-step>C</root-step></root><kind>none</kind>\
                    <staff>{staff}</staff></harmony>"
                )
            });
        };
        let bass = tone("bass", "bass")
            .or_else(|| tone("bass", "base"))
            .unwrap_or_default();
        Some(format!(
            "<harmony>{root}<kind text=\"{}\">other</kind>{bass}<staff>{staff}</staff></harmony>",
            escape(&name)
        ))
    }
    fn jump(&self, node: &Node, staff: usize) -> Option<String> {
        let label = node.value("label").or(node.value("jumpTo")).unwrap_or("");
        let text = plain(node.value("text").unwrap_or(""));
        let sound = match (&*node.name, label) {
            ("Jump", "start") => "dacapo=\"yes\"",
            ("Jump", _) => "dalsegno=\"1\"",
            (_, "segno" | "varsegno") => "segno=\"1\"",
            (_, "codab" | "varcodab") => "coda=\"1\"",
            (_, "fine") => "fine=\"yes\"",
            _ => "tocoda=\"1\"",
        };
        let drawn =
            sound.starts_with("tocoda") && node.value("text").is_some_and(|t| t.contains("<sym>"));
        let own = match (drawn, sound) {
            (true, _) => "<words>Zur </words><symbol>coda</symbol>".to_owned(),
            // Ohne eigenen Text steht nur das Zeichen da.
            (_, "segno=\"1\"") if text.is_empty() => "<segno/>".to_owned(),
            (_, "coda=\"1\"") if text.is_empty() => "<coda/>".to_owned(),
            _ => format!(
                "<words>{}</words>",
                escape(if text.is_empty() { label } else { &text })
            ),
        };
        Some(direction(&own, staff, false, &format!("<sound {sound}/>")))
    }
    /// Beginn oder Ende einer Linie zwischen den Noten.
    fn span(&mut self, node: &Node, lane: (usize, usize), at: Place) -> Vec<String> {
        let kind = node.attribute("type").unwrap_or("");
        let staff = lane.0 + 1;
        if let Some(back) = node.child("prev") {
            let own = self.finish(kind, lane, moved(at, Some(back)));
            return own
                .into_iter()
                .map(|o| o.end)
                .filter(|e| !e.is_empty())
                .collect();
        }
        if node.child("next").is_none() || kind == "Volta" {
            return Vec::new();
        }
        let empty = Node::default();
        let own = node.child(kind).unwrap_or(&empty);
        let below = |usual: bool| own.value("placement").map_or(usual, |p| p == "below");
        let text = own.value("beginText").unwrap_or("");
        // Worte und Strich eines Verlaufs.
        let dashed = |own: &mut Self, words: &str, below: bool| {
            let end = direction(
                "<dashes type=\"stop\" number=\"NUMMER\"/>",
                staff,
                below,
                "",
            );
            let number = own.begin(kind, lane, at, end);
            let kind = format!(
                "<words>{}</words></direction-type><direction-type>\
                <dashes type=\"start\" number=\"{number}\"/>",
                escape(words)
            );
            vec![direction(&kind, staff, below, "")]
        };
        match kind {
            "HairPin" => {
                let sort = number(own, "subtype");
                let niente = own.value("hairpinCircledTip") == Some("1");
                let below = below(true);
                if sort >= 2 {
                    let usual = if sort == 2 { "cresc." } else { "dim." };
                    let text = plain(text);
                    let text = if text.is_empty() { usual } else { &text };
                    return dashed(self, text, below);
                }
                let sort = if sort == 0 { "crescendo" } else { "diminuendo" };
                let tip = if niente { " niente=\"yes\"" } else { "" };
                let end = direction("<wedge type=\"stop\" number=\"NUMMER\"/>", staff, below, "");
                let number = self.begin(kind, lane, at, end);
                let own = format!("<wedge type=\"{sort}\" number=\"{number}\"{tip}/>");
                vec![direction(&own, staff, below, "")]
            }
            "Ottava" => {
                let sort = own.value("subtype").unwrap_or("8va");
                let size = sort.trim_end_matches(|c: char| c.is_ascii_alphabetic());
                let sort = if sort.ends_with('b') { "up" } else { "down" };
                let end =
                    format!("<octave-shift type=\"stop\" number=\"NUMMER\" size=\"{size}\"/>");
                let number = self.begin(kind, lane, at, direction(&end, staff, false, ""));
                let own =
                    format!("<octave-shift type=\"{sort}\" number=\"{number}\" size=\"{size}\"/>");
                vec![direction(&own, staff, false, "")]
            }
            "Pedal" => {
                let end = direction("<pedal type=\"stop\"/>", staff, true, "");
                self.begin(kind, lane, at, end);
                let hook = |key: &str| number(own, key);
                let look = match (hook("beginHookType"), hook("endHookType")) {
                    (0, _) if own.value("lineVisible") == Some("0") => "line=\"no\"",
                    (1, 2) => "line=\"yes\" sign=\"no\" id=\"velin-slope-end-0-0\"",
                    (2, 2) => "line=\"yes\" sign=\"no\" id=\"velin-slopes-0-0\"",
                    (2, _) => "line=\"yes\" sign=\"no\" id=\"velin-slope-start-0-0\"",
                    (1, _) => "line=\"yes\" sign=\"no\"",
                    _ => "line=\"yes\"",
                };
                let start = format!("<pedal type=\"start\" {look}/>");
                vec![direction(&start, staff, true, "")]
            }
            "Trill" => {
                self.begin(kind, lane, at, String::new());
                self.note("Trillerlinien als Trillerzeichen");
                self.pending.push(("ornaments", "<trill-mark/>".into()));
                Vec::new()
            }
            "GradualTempoChange" => {
                let usual = own.value("tempoChangeType").unwrap_or("ritardando");
                let text = plain(text);
                dashed(self, if text.is_empty() { usual } else { &text }, false)
            }
            "TextLine" | "SystemTextLine" | "LetRing" | "PalmMute" => {
                let usual = match kind {
                    "LetRing" => "let ring",
                    "PalmMute" => "P.M.",
                    _ => "",
                };
                let text = plain(text);
                let text = if text.is_empty() { usual } else { &text };
                if velin_playback::tempo::gradual(text).is_some() {
                    return dashed(self, text, false);
                }
                let below = below(kind == "LetRing" || kind == "PalmMute");
                let line = match own.value("lineStyle").unwrap_or("solid") {
                    "dotted" | "3" => "dotted",
                    "dashed" | "2" => "dashed",
                    _ if !usual.is_empty() => "dashed",
                    _ => "solid",
                };
                let hook = |key: &str| match own.number::<i64>(key) {
                    Some(1 | 2) if below => "up",
                    Some(1 | 2) => "down",
                    _ => "none",
                };
                let last = plain(own.value("endText").unwrap_or(""));
                let words = |t: &str| match t {
                    "" => String::new(),
                    t => format!(
                        "<words>{}</words></direction-type><direction-type>",
                        escape(t)
                    ),
                };
                let end = format!(
                    "{}<bracket type=\"stop\" number=\"NUMMER\" line-end=\"{}\"/>",
                    words(&last),
                    hook("endHookType")
                );
                let system = own.attribute("system") == Some("1") || kind == "SystemTextLine";
                let whole = |own: String| match system {
                    true => own.replacen("<direction ", "<direction system=\"only-top\" ", 1),
                    false => own,
                };
                let end = whole(direction(&end, staff, below, ""));
                let number = self.begin(kind, lane, at, end);
                let own = format!(
                    "{}<bracket type=\"start\" number=\"{number}\" line-end=\"{}\" \
                    line-type=\"{line}\"/>",
                    words(text),
                    hook("beginHookType")
                );
                vec![whole(direction(&own, staff, below, ""))]
            }
            _ => {
                self.note(&format!("MuseScore-Linie „{kind}“"));
                Vec::new()
            }
        }
    }
    /// Eine Note mit allen Köpfen, ein Vorschlag ohne Dauer.
    fn chord(
        &mut self,
        step: &Step<'_>,
        lane: (usize, usize),
        at: Place,
        groups: &mut Vec<String>,
    ) -> Vec<Tone> {
        let node = step.node;
        let small = grace(node);
        let duration = ticks(step.at + step.length) - ticks(step.at);
        let shown = lane.0 as i64 + 1 + number(node, "move") + number(node, "staffMove");
        let mut marks: Vec<(&'static str, String)> = Vec::new();
        if !small {
            marks.append(&mut self.pending);
        }
        marks.extend(groups.drain(..).map(|g| ("", g)));
        let mut lyrics = String::new();
        let mut tiny = false;
        let mut look = "";
        let mut before = String::new();
        for own in &node.children {
            match &*own.name {
                "Articulation" | "Ornament" => {
                    let name = own.value("subtype").unwrap_or("");
                    match sign(name) {
                        Some(all) => {
                            marks.extend(all.iter().map(|(g, e)| (*g, format!("<{e}/>"))));
                        }
                        None if name == "noSym" || name.is_empty() => {}
                        None if name.contains("ermata") => {
                            marks.push(("", "<fermata/>".into()));
                        }
                        None => self.note("Zeichen an Noten"),
                    }
                }
                "Fermata" => marks.push(("", "<fermata/>".into())),
                "Arpeggio" => {
                    let way = match own.value("subtype").unwrap_or("0") {
                        "1" | "4" => " direction=\"up\"",
                        "2" | "5" => " direction=\"down\"",
                        // Bis Fassung 4.6 war die Klammer eine Art Arpeggio.
                        "3" => {
                            marks.push(("", "<non-arpeggiate type=\"bottom\"/>".into()));
                            continue;
                        }
                        _ => "",
                    };
                    marks.push(("", format!("<arpeggiate{way}/>")));
                }
                "ChordBracket" => {
                    let id = match own.value("bracketHookPos") {
                        Some("up") => " id=\"velin-top-1\"",
                        Some("down") => " id=\"velin-bottom-1\"",
                        _ => "",
                    };
                    let own = format!("<non-arpeggiate type=\"bottom\"{id}/>");
                    marks.push(("", own));
                }
                "Tremolo" | "TremoloSingleChord" => {
                    let name = own.value("subtype").unwrap_or("");
                    let strokes = match name.trim_start_matches(['r', 'c']) {
                        "8" => 1,
                        "16" => 2,
                        "32" => 3,
                        "64" => 4,
                        _ => {
                            self.note("Tremolo");
                            continue;
                        }
                    };
                    let kind = if name.starts_with('c') {
                        "start"
                    } else {
                        "single"
                    };
                    marks.push((
                        "ornaments",
                        format!("<tremolo type=\"{kind}\">{strokes}</tremolo>"),
                    ));
                }
                "TremoloTwoChord" => {
                    let strokes = match own.value("subtype").unwrap_or("") {
                        "c8" => 1,
                        "c16" => 2,
                        "c64" => 4,
                        _ => 3,
                    };
                    marks.push((
                        "ornaments",
                        format!("<tremolo type=\"start\">{strokes}</tremolo>"),
                    ));
                }
                "Lyrics" => {
                    let verse = number(own, "no") + 1;
                    let kind = own.value("syllabic").unwrap_or("single");
                    let long = own.value("ticks_f").map_or(0., fraction) > 0.
                        || own.number::<i64>("ticks").unwrap_or(0) > 0;
                    let long = if long { "<extend/>" } else { "" };
                    let text = plain(own.value("text").unwrap_or(""));
                    lyrics += &format!(
                        "<lyric number=\"{verse}\"><syllabic>{kind}</syllabic>\
                        <text>{}</text>{long}</lyric>",
                        escape(&text)
                    );
                }
                "Spanner" => match own.attribute("type") {
                    Some("Slur") => {
                        let side = side(own.child("Slur"));
                        marks.extend(self.pair(own, lane, at, "slur", side));
                    }
                    Some(kind) => self.note(&format!("MuseScore-Linie „{kind}“")),
                    None => {}
                },
                "StemDirection" => {
                    look = match own.text() {
                        "up" => "<stem>up</stem>",
                        "down" => "<stem>down</stem>",
                        _ => "",
                    };
                }
                "noStem" if own.text() == "1" => look = "<stem>none</stem>",
                "small" => tiny = own.text() == "1",
                "offset" => self.note("Eigene Lagen von Noten"),
                "Note" => {}
                "acciaccatura" => before = "<grace slash=\"yes\"/>".into(),
                "appoggiatura" | "grace4" | "grace16" | "grace32" => before = "<grace/>".into(),
                "grace8after" | "grace16after" | "grace32after" => {
                    before = "<grace steal-time-previous=\"50\"/>".into();
                }
                _ => self.unknown(own),
            }
        }
        let kind = node.value("durationType").unwrap_or("quarter");
        let dots = "<dot/>".repeat(node.number::<usize>("dots").unwrap_or(0).min(4));
        let pair = marks
            .iter()
            .any(|m| m.1.starts_with("<tremolo type=\"s") && !m.1.contains("single"));
        let ratio = match (step.ratio, pair) {
            (_, true) => Some((2, 1)),
            ((1, 1), _) => None,
            (own, _) => Some(own),
        };
        let ratio = ratio
            .filter(|_| !small)
            .map_or(String::new(), |(up, down)| {
                format!(
                    "<time-modification><actual-notes>{up}</actual-notes>\
                <normal-notes>{down}</normal-notes></time-modification>"
                )
            });
        let (kind, rest) = match kind {
            "measure" => ("", "<rest measure=\"yes\"/>"),
            kind => (kind, "<rest/>"),
        };
        let kind = match kind {
            "" => String::new(),
            kind => format!("<type>{kind}</type>{dots}"),
        };
        let cue = |own: bool| match own && !small {
            true => kind.replacen("<type>", "<type size=\"cue\">", 1),
            false => kind.clone(),
        };
        let time = match small {
            true => String::new(),
            false => format!("<duration>{duration}</duration>"),
        };
        let voice = format!("<voice>{}</voice>", lane.0 * 4 + lane.1 + 1);
        let hidden = if node.value("visible") == Some("0") {
            " print-object=\"no\""
        } else {
            ""
        };
        let staff = format!("<staff>{}</staff>", shown.max(1));
        let shift = self
            .octaves
            .iter()
            .filter(|o| o.0 as i64 + 1 == shown && o.1 <= at && at < o.2);
        let shift: i64 = shift.map(|o| 12 * o.3).sum();
        let mut tones = Vec::new();
        for (index, own) in node.all("Note").enumerate() {
            let mut marks = if index == 0 {
                std::mem::take(&mut marks)
            } else {
                Vec::new()
            };
            let pitch = number(own, "pitch");
            let mut ties = String::new();
            let (mut little, mut mute) = (tiny, false);
            let mut accidental = String::new();
            let mut head = own.value("head").unwrap_or("normal").to_owned();
            for part in &own.children {
                match &*part.name {
                    "Spanner" => match part.attribute("type") {
                        Some("Tie") => {
                            let way = if part.child("prev").is_some() {
                                "stop"
                            } else {
                                "start"
                            };
                            ties += &format!("<tie type=\"{way}\"/>");
                            let side = side(part.child("Tie"));
                            marks.push(("", format!("<tied type=\"{way}\"{side}/>")));
                        }
                        Some("Glissando") => {
                            let own = part.child("Glissando");
                            let wavy = own.and_then(|g| g.value("subtype"));
                            let wavy = wavy.is_some_and(|k| k == "1" || k == "wavy");
                            let (name, more) = match wavy {
                                true => ("glissando", " line-type=\"wavy\""),
                                false => ("slide", " line-type=\"solid\""),
                            };
                            marks.extend(self.pair(part, lane, at, name, more));
                        }
                        Some(kind) => self.note(&format!("MuseScore-Linie „{kind}“")),
                        None => {}
                    },
                    "Fingering" => {
                        let text = plain(part.value("text").unwrap_or(""));
                        let style = part.value("style").unwrap_or("").to_lowercase();
                        let name = match &*style {
                            "string_number" | "stringnumber" => "string",
                            "rh_guitar_fingering" => "pluck",
                            _ => "fingering",
                        };
                        marks.push(("technical", format!("<{name}>{}</{name}>", escape(&text))));
                    }
                    "Accidental" => {
                        if part.number::<i64>("role") == Some(1) {
                            let name = part.value("subtype").unwrap_or("");
                            accidental =
                                by_hand(name, number(part, "bracket")).unwrap_or_else(|| {
                                    self.note("Mikrotonale Vorzeichen");
                                    String::new()
                                });
                        }
                    }
                    "LaissezVib" => marks.push(("", "<tied type=\"let-ring\"/>".into())),
                    "small" => little |= part.text() == "1",
                    "play" => mute = part.text() == "0",
                    // Bis Fassung 3 steht der Weg des Arpeggios hier.
                    "Arpeggio" => {
                        let way = match part.value("subtype").unwrap_or("0") {
                            "1" => " direction=\"up\"",
                            "2" => " direction=\"down\"",
                            _ => "",
                        };
                        marks.push(("", format!("<arpeggiate{way}/>")));
                    }
                    _ => self.unknown(part),
                }
            }
            if let (Some(fret), Some(string)) =
                (own.number::<u8>("fret"), own.number::<u8>("string"))
            {
                marks.push((
                    "technical",
                    format!("<string>{}</string><fret>{fret}</fret>", string + 1),
                ));
            }
            let drum = self.drums.iter().find(|d| i64::from(d.pitch) == pitch);
            let (tone, instrument) = match drum {
                Some(drum) => {
                    if own.child("head").is_none() {
                        head.clone_from(&drum.head);
                    }
                    // MuseScore zählt von der obersten Linie, MusicXML von der untersten.
                    let height = 28 - drum.line + 2 * self.lines;
                    let step = b"CDEFGAB"[height.rem_euclid(7) as usize] as char;
                    (
                        format!(
                            "<unpitched><display-step>{step}</display-step>\
                            <display-octave>{}</display-octave></unpitched>",
                            height.div_euclid(7)
                        ),
                        format!("<instrument id=\"P{}-I{}\"/>", self.part + 1, drum.pitch),
                    )
                }
                None => {
                    let (steps, half) = self.by;
                    let fifths = own.number::<i64>("tpc").unwrap_or(14) - (7 * half - 12 * steps);
                    // Die geschriebene Tonart passt nur zum eigenen Instrument.
                    let fits = |n: &i64| ((n - 14) * 7 - (pitch - half)).rem_euclid(12) == 0;
                    let fifths = match own.number::<i64>("tpc2").filter(fits) {
                        Some(own) if self.by != (0, 0) => own,
                        _ => fifths,
                    };
                    let (step, alter, octave) = spelled(fifths, pitch - half + shift);
                    let alter = match alter {
                        0 => String::new(),
                        n => format!("<alter>{n}</alter>"),
                    };
                    (
                        format!(
                            "<pitch><step>{step}</step>{alter}<octave>{octave}</octave></pitch>"
                        ),
                        self.playing.clone(),
                    )
                }
            };
            let head = match &*head {
                "cross" => "<notehead>x</notehead>",
                "xcircle" => "<notehead>circle-x</notehead>",
                "diamond" | "diamond-old" => "<notehead>diamond</notehead>",
                "slash" | "slashed1" | "slashed2" => "<notehead>slash</notehead>",
                "triangle-up" => "<notehead>triangle</notehead>",
                "triangle-down" => "<notehead>inverted triangle</notehead>",
                "normal" => "",
                _ => {
                    self.note("Notenköpfe");
                    ""
                }
            };
            let chord = if index > 0 { "<chord/>" } else { "" };
            // Stumm bleiben hier nur Stichnoten.
            let silent = if mute && little && !small {
                "<cue/>"
            } else {
                ""
            };
            tones.push(Tone {
                head: format!(
                    "<note{hidden}>{before}{silent}{chord}{tone}{time}{ties}{instrument}{voice}{kind}\
                    {accidental}{ratio}{look}{head}{staff}",
                    kind = cue(little)
                ),
                marks,
                tail: if index == 0 {
                    std::mem::take(&mut lyrics)
                } else {
                    String::new()
                },
            });
        }
        if tones.is_empty() {
            tones.push(Tone {
                head: format!(
                    "<note{hidden}>{rest}{time}{}{voice}{}{ratio}{staff}",
                    self.playing,
                    cue(tiny)
                ),
                marks,
                tail: String::new(),
            });
        }
        tones
    }
    /// Beginn oder Ende eines Bogens oder Übergangs an der Note.
    fn pair(
        &mut self,
        node: &Node,
        lane: (usize, usize),
        at: Place,
        name: &str,
        more: &str,
    ) -> Option<(&'static str, String)> {
        let (number, way) = if let Some(back) = node.child("prev") {
            let own = self.finish(name, lane, moved(at, Some(back)));
            let Some(own) = own else {
                self.note("Bögen über andere Zeilen");
                return None;
            };
            (own.number, "stop")
        } else {
            node.child("next")?;
            (self.begin(name, lane, at, String::new()), "start")
        };
        Some((
            "",
            format!("<{name} type=\"{way}\" number=\"{number}\"{more}/>"),
        ))
    }
    /// Eine Stimme eines Takts.
    fn voice(
        &mut self,
        voice: &Node,
        lane: (usize, usize),
        (bar, meter): (i64, (i64, i64)),
        whole: f64,
    ) -> String {
        let steps = steps(voice, whole);
        let beams = beams(&steps, meter);
        let mut entries: Vec<Entry> = Vec::new();
        let (mut now, mut groups, mut depth) = (0, Vec::new(), 0);
        let mut twin = None;
        for (index, step) in steps.into_iter().enumerate() {
            let at = ticks(step.at);
            let jump = match at - now {
                0 => None,
                by if by > 0 => Some(format!("<forward><duration>{by}</duration></forward>")),
                by => Some(format!("<backup><duration>{}</duration></backup>", -by)),
            };
            let place = (bar, at);
            match &*step.node.name {
                "location" => continue,
                "Tuplet" => {
                    depth += 1;
                    let show = match number(step.node, "numberType") {
                        1 => " show-number=\"both\"",
                        2 => " show-number=\"none\"",
                        _ => "",
                    };
                    let bracket = match number(step.node, "bracketType") {
                        2 => " bracket=\"no\"",
                        _ => "",
                    };
                    groups.push(format!(
                        "<tuplet type=\"start\" number=\"{depth}\"{bracket}{show}><tuplet-actual>\
                        <tuplet-number>{}</tuplet-number></tuplet-actual><tuplet-normal>\
                        <tuplet-number>{}</tuplet-number></tuplet-normal></tuplet>",
                        step.node.number::<u32>("actualNotes").unwrap_or(3),
                        step.node.number::<u32>("normalNotes").unwrap_or(2),
                    ));
                }
                "endTuplet" => {
                    let last = entries.iter_mut().rev().find_map(|e| match e {
                        Entry::Chord(tones) => tones.first_mut(),
                        Entry::Raw(_) => None,
                    });
                    if let Some(tone) = last {
                        let own = format!("<tuplet type=\"stop\" number=\"{depth}\"/>");
                        tone.marks.push(("", own));
                    }
                    depth = (depth - 1).max(0);
                }
                "Chord" | "Rest" => {
                    if let Some(jump) = jump {
                        entries.push(Entry::Raw(jump));
                    }
                    let mut own = self.chord(&step, lane, place, &mut groups);
                    if !grace(step.node) {
                        // Das zweite Glied eines Wechseltremolos nennt nichts.
                        if let Some(strokes) = twin.take() {
                            let end = format!("<tremolo type=\"stop\">{strokes}</tremolo>");
                            own[0].marks.push(("ornaments", end));
                            for tone in &mut own {
                                if !tone.head.contains("<time-modification>") {
                                    tone.head = tone.head.replace(
                                        "</type>",
                                        "</type><time-modification><actual-notes>2</actual-notes>\
                                        <normal-notes>1</normal-notes></time-modification>",
                                    );
                                }
                            }
                        } else {
                            let start = "<tremolo type=\"start\">";
                            let mut marks = own.iter().flat_map(|t| &t.marks);
                            twin = marks.find_map(|m| m.1.strip_prefix(start)?.chars().next());
                        }
                    }
                    if let Some(state) = beams.get(&index) {
                        let beam = format!("<beam number=\"1\">{state}</beam>");
                        own[0].head.push_str(&beam);
                    }
                    entries.push(Entry::Chord(own));
                    now = ticks(step.at + step.length);
                }
                "MeasureRepeat" => {
                    let bars = number(step.node, "subtype").max(1);
                    let staff = lane.0 + 1;
                    entries.push(Entry::Raw(format!(
                        "<attributes><measure-style number=\"{staff}\"><measure-repeat \
                        type=\"start\">{bars}</measure-repeat></measure-style></attributes>\
                        <note><rest measure=\"yes\"/><duration>{}</duration><voice>{}</voice>\
                        <staff>{staff}</staff></note>",
                        ticks(step.length),
                        lane.0 * 4 + lane.1 + 1
                    )));
                    now = at + ticks(step.length);
                }
                _ => {
                    if let Some(jump) = jump {
                        entries.push(Entry::Raw(jump));
                        now = at;
                    }
                    self.between(step.node, lane, place, &mut entries);
                }
            }
        }
        let mut out = String::new();
        for entry in entries {
            match entry {
                Entry::Raw(text) => out += &text,
                Entry::Chord(tones) => {
                    for tone in tones {
                        out += &tone.head;
                        if !tone.marks.is_empty() {
                            out += "<notations>";
                            for group in ["", "ornaments", "technical", "articulations"] {
                                let own = tone.marks.iter().filter(|m| m.0 == group);
                                let own: String = own.map(|m| &*m.1).collect();
                                out += &match (group, own.is_empty()) {
                                    (_, true) => String::new(),
                                    ("", _) => own,
                                    _ => format!("<{group}>{own}</{group}>"),
                                };
                            }
                            out += "</notations>";
                        }
                        out += &tone.tail;
                        out += "</note>";
                    }
                }
            }
        }
        if now > 0 {
            out += &format!("<backup><duration>{now}</duration></backup>");
        }
        out
    }
}
fn transpose((steps, half): (i64, i64)) -> String {
    format!("<transpose><diatonic>{steps}</diatonic><chromatic>{half}</chromatic></transpose>")
}
/// Ein anderes Instrument ab einem Takt.
struct Player {
    bar: usize,
    name: String,
    /// Beschriftung der Datei, etwa „Solo“.
    text: String,
    by: (i64, i64),
    same: bool,
}
impl Reader<'_> {
    /// Instrumentenwechsel einer Stimme. Hier beginnen sie mit einem Takt:
    /// Klingt davor schon etwas, gilt der Wechsel erst ab dem nächsten.
    fn players(&mut self, staves: &[&Vec<&Node>], base: &Node) -> Vec<Player> {
        let mut all: Vec<Player> = Vec::new();
        let count = staves.iter().map(|s| s.len()).max().unwrap_or(0);
        for bar in 0..count {
            for voice in staves
                .iter()
                .filter_map(|s| s.get(bar))
                .flat_map(|m| m.all("voice"))
            {
                let mut sounded = false;
                for node in &voice.children {
                    sounded |= node.name == "Chord";
                    if node.name != "InstrumentChange" {
                        continue;
                    }
                    let Some(own) = node.child("Instrument") else {
                        self.note("Instrumentenwechsel ohne Instrument");
                        continue;
                    };
                    if own.value("useDrumset") == Some("1") {
                        self.note("Wechsel zum Schlagwerk");
                        continue;
                    }
                    let bar = bar + usize::from(sounded);
                    if sounded {
                        self.note("Instrumentenwechsel mitten im Takt, sie gelten ab dem nächsten");
                    }
                    if bar >= count {
                        continue;
                    }
                    let known = own.attribute("id").and_then(velin_instruments::profile);
                    let name = known.map(|p| p.name.to_owned());
                    let name = name.or_else(|| own.value("trackName").map(plain));
                    all.retain(|p| p.bar != bar);
                    all.push(Player {
                        bar,
                        name: name.unwrap_or_default(),
                        text: plain(node.value("text").unwrap_or("")),
                        by: (
                            number(own, "transposeDiatonic"),
                            number(own, "transposeChromatic"),
                        ),
                        same: false,
                    });
                }
            }
        }
        all.sort_by_key(|p| p.bar);
        // Bleibt das Instrument dasselbe, ist nur die Beschriftung gemeint.
        let base = base.attribute("id").and_then(velin_instruments::profile);
        let mut last = (base.map_or("", |p| p.name).to_owned(), self.by);
        for own in &mut all {
            let now = (own.name.clone(), own.by);
            own.same = last == now;
            last = now;
        }
        all
    }
}
/// Eine Partitur als MusicXML mit Bildern und Bericht.
fn convert(muse: &Muse) -> Result<Converted> {
    let root = &muse.score;
    let version = root.attribute("version").unwrap_or("0");
    let major = version
        .split('.')
        .next()
        .and_then(|v| v.parse::<u32>().ok());
    if root.name != "museScore" || major.is_none_or(|v| v < 3) {
        return Err(format!(
            "Gelesen werden Dateien ab MuseScore 3, diese hat Fassung {version}. \
            Dort einmal neu sichern hilft."
        )
        .into());
    }
    let score = root
        .child("Score")
        .ok_or("Die Datei enthält keine Partitur.")?;
    let staves: Vec<&Node> = score.all("Staff").collect();
    let bars: Vec<Vec<&Node>> = staves.iter().map(|s| s.all("Measure").collect()).collect();
    let count = bars.iter().map(Vec::len).max().unwrap_or(0);
    let spatium = styled(muse, SPATIUM);
    let mut reader = Reader {
        report: BTreeMap::new(),
        drums: Vec::new(),
        lines: 5,
        sets: Vec::new(),
        by: (0, 0),
        playing: String::new(),
        open: Vec::new(),
        number: 0,
        octaves: Vec::new(),
        pictures: Vec::new(),
        quiet: QUIET.split_whitespace().collect(),
        spatium: spatium.filter(|s| (0.5..5.).contains(s)).unwrap_or(1.75),
        pending: Vec::new(),
        part: 0,
        first: 0,
    };
    let (mut list, mut out) = (String::new(), String::new());
    for (index, part) in score.all("Part").enumerate() {
        let lines: Vec<&Node> = part.all("Staff").collect();
        let empty = Node::default();
        let instrument = part.child("Instrument").unwrap_or(&empty);
        let known = |key: &str| instrument.value(key).map(plain).filter(|t| !t.is_empty());
        let name = known("longName").or_else(|| part.value("trackName").map(plain));
        let short = known("shortName").unwrap_or_default();
        (reader.part, reader.open) = (index, Vec::new());
        reader.by = (
            number(instrument, "transposeDiatonic"),
            number(instrument, "transposeChromatic"),
        );
        let beats = instrument.value("useDrumset") == Some("1");
        let kind = lines.first().and_then(|s| s.child("StaffType"));
        reader.lines = kind
            .and_then(|k| k.number("lines"))
            .unwrap_or(5)
            .clamp(1, 10);
        let own_set = instrument.attribute("id").unwrap_or("");
        let drums = instrument.all("Drum").filter(|_| beats);
        let drums = drums.filter_map(|d| {
            let pitch = d.attribute("pitch")?.parse().ok()?;
            let name = plain(d.value("name").unwrap_or(""));
            Some(Drum {
                pitch,
                key: reader.sound(own_set, pitch, &name),
                head: d.value("head").unwrap_or("normal").to_owned(),
                line: number(d, "line"),
                name,
                voice: number(d, "voice").clamp(0, 3) as u8,
                stem: number(d, "stem"),
            })
        });
        reader.drums = drums.collect();
        if beats {
            // Auch Tasten, die das Set nicht nennt, bekommen einen Schlag.
            let own = bars.iter().skip(reader.first).take(lines.len()).flatten();
            let notes = own
                .flat_map(|m| m.all("voice"))
                .flat_map(|v| v.all("Chord"));
            let keys: std::collections::BTreeSet<u8> = notes
                .flat_map(|c| c.all("Note"))
                .filter_map(|n| n.number("pitch"))
                .collect();
            for pitch in keys {
                if !reader.drums.iter().any(|d| d.pitch == pitch) {
                    let own = reader.unlisted(pitch);
                    reader.drums.push(own);
                }
            }
        }
        let id = index + 1;
        list += &format!(
            "<score-part id=\"P{id}\"><part-name>{}</part-name>\
            <part-abbreviation>{}</part-abbreviation>",
            escape(name.as_deref().unwrap_or("")),
            escape(&short)
        );
        for Drum { pitch, name, .. } in &reader.drums {
            list += &format!(
                "<score-instrument id=\"P{id}-I{pitch}\"><instrument-name>{}</instrument-name>\
                </score-instrument>",
                escape(name)
            );
        }
        if beats {
            for Drum { pitch, key, .. } in &reader.drums {
                list += &format!(
                    "<midi-instrument id=\"P{id}-I{pitch}\"><midi-channel>10</midi-channel>\
                    <midi-unpitched>{}</midi-unpitched></midi-instrument>",
                    u16::from(*key) + 1
                );
            }
        } else if let Some(own) = instrument.value("trackName") {
            list += &format!(
                "<score-instrument id=\"P{id}-I1\"><instrument-name>{}</instrument-name>\
                </score-instrument>",
                escape(&plain(own))
            );
        }
        let first = reader.first;
        let own: Vec<&Vec<&Node>> = bars.iter().skip(first).take(lines.len()).collect();
        let changes = if beats {
            Vec::new()
        } else {
            reader.players(&own, instrument)
        };
        for (k, change) in changes.iter().enumerate() {
            list += &format!(
                "<score-instrument id=\"P{id}-I{}\"><instrument-name>{}</instrument-name>\
                </score-instrument>",
                k + 2,
                escape(&change.name)
            );
        }
        list += "</score-part>";
        let plays = |k: usize| format!("<instrument id=\"P{id}-I{k}\"/>");
        reader.playing = match changes.is_empty() {
            true => String::new(),
            false => plays(1),
        };
        reader.octaves = octaves(&own);
        out += &format!("<part id=\"P{id}\">");
        let mut voltas: Vec<(usize, usize, String, bool)> = Vec::new();
        let mut meter = (4, 4);
        let mut again: Vec<Option<usize>> = vec![None; lines.len()];
        for bar in 0..count {
            let at = |line: usize| own.get(line).and_then(|b| b.get(bar)).copied();
            let head = at(0).unwrap_or(&empty);
            // Umbrüche und Wiederholungen nennt nur die oberste Zeile.
            let top = bars
                .first()
                .and_then(|b| b.get(bar))
                .copied()
                .unwrap_or(&empty);
            for sig in head.all("voice").flat_map(|v| v.all("TimeSig")) {
                meter = (number(sig, "sigN"), number(sig, "sigD").max(1));
            }
            let long = head.attribute("len").or(top.attribute("len"));
            let whole = long.map_or(meter.0 as f64 / meter.1 as f64, fraction);
            let early = if bar == 0 && long.is_some() {
                " implicit=\"yes\""
            } else {
                ""
            };
            out += &format!("<measure number=\"{}\"{early}>", bar + 1);
            let before = bar
                .checked_sub(1)
                .and_then(|b| bars.first()?.get(b).copied());
            let breaks = before.into_iter().flat_map(|m| m.all("LayoutBreak"));
            for own in breaks.filter(|_| index == 0) {
                match own.value("subtype") {
                    Some("page") => out += "<print new-page=\"yes\"/>",
                    Some("line") => out += "<print new-system=\"yes\"/>",
                    _ => {}
                }
            }
            if let Some(k) = changes.iter().position(|c| c.bar == bar) {
                let own = &changes[k];
                reader.playing = plays(k + 2);
                if std::mem::replace(&mut reader.by, own.by) != own.by {
                    out += &format!("<attributes>{}</attributes>", transpose(own.by));
                }
                let words = format!("<words>{}</words>", escape(&own.text));
                let sound = format!(
                    "<sound><instrument-change id=\"P{id}-I{}\"/></sound>",
                    k + 2
                );
                let sound = if own.same { "" } else { &sound };
                if !own.same || !own.text.is_empty() {
                    out += &direction(&words, 1, false, sound);
                }
            }
            if bar == 0 {
                out += &format!(
                    "<attributes><divisions>{QUARTER}</divisions><staves>{}</staves>",
                    lines.len().max(1)
                );
                if reader.by != (0, 0) {
                    out += &transpose(reader.by);
                }
                for (i, line) in lines.iter().enumerate() {
                    let kind = line.child("StaffType");
                    let tab = kind.and_then(|k| k.attribute("group")) == Some("tablature");
                    let count = kind
                        .and_then(|k| k.number::<u8>("lines"))
                        .filter(|n| *n != 5);
                    if let Some(count) = count.filter(|_| !tab) {
                        out += &format!(
                            "<staff-details number=\"{}\"><staff-lines>{count}</staff-lines>\
                            </staff-details>",
                            i + 1
                        );
                    }
                }
                out += "</attributes>";
                for (i, line) in lines.iter().enumerate() {
                    let voices = at(i).into_iter().flat_map(|m| m.all("voice"));
                    let mut opening = voices.flat_map(|v| {
                        let own = v.children.iter();
                        own.take_while(|n| n.name != "Chord" && n.name != "Rest")
                    });
                    if opening.any(|n| n.name == "Clef") {
                        continue;
                    }
                    let place = (i + 1).to_string();
                    let own = ["transposingClef", "concertClef", "clef"]
                        .iter()
                        .find_map(|k| {
                            let fits = |c: &&Node| c.attribute("staff").unwrap_or("1") == place;
                            Some(instrument.all(k).find(fits)?.text())
                        });
                    let own = own.or(line.value("defaultClef")).unwrap_or("G");
                    out += &clef_text(own, i + 1).unwrap_or_default();
                }
            }
            for (i, end) in again.iter_mut().enumerate() {
                let voices = at(i).into_iter().flat_map(|m| m.all("voice"));
                let sign = voices.flat_map(|v| v.all("MeasureRepeat")).next();
                if let Some(sign) = sign {
                    *end = Some(bar + number(sign, "subtype").max(1) as usize);
                } else if end.is_some_and(|e| e <= bar) {
                    *end = None;
                    out += &format!(
                        "<attributes><measure-style number=\"{}\"><measure-repeat type=\"stop\"/>\
                        </measure-style></attributes>",
                        i + 1
                    );
                }
            }
            if index == 0 {
                let voices = head.all("voice");
                let lines = voices.flat_map(|v| v.all("Spanner"));
                let own = lines.filter(|s| s.attribute("type") == Some("Volta"));
                for (spanner, next) in own.filter_map(|s| Some((s, s.child("next")?))) {
                    let end = moved((bar as i64, 0), Some(next));
                    let last = if end.1 > 0 { end.0 } else { end.0 - 1 };
                    let volta = spanner.child("Volta");
                    let numbers = volta.and_then(|v| v.value("endings")).unwrap_or("1");
                    let numbers = numbers.replace(' ', "");
                    let shut = volta.is_some_and(|v| number(v, "endHookType") != 0);
                    voltas.push((bar, last.max(bar as i64) as usize, numbers, shut));
                }
                out += &edge(top, &voltas, bar, true);
                for node in top.children.iter().filter(|n| n.name == "Marker") {
                    out += &reader.jump(node, 1).unwrap_or_default();
                }
            }
            for (i, _) in lines.iter().enumerate() {
                let Some(measure) = at(i) else {
                    continue;
                };
                for (v, voice) in measure.all("voice").enumerate() {
                    if v < 4 {
                        out += &reader.voice(voice, (i, v), (bar as i64, meter), whole);
                    }
                }
                for node in &measure.children {
                    if !matches!(&*node.name, "Marker" | "Jump") {
                        reader.unknown(node);
                    }
                }
            }
            if index == 0 {
                for node in top.children.iter().filter(|n| n.name == "Jump") {
                    out += &reader.jump(node, 1).unwrap_or_default();
                }
                out += &edge(top, &voltas, bar, false);
            }
            out += "</measure>";
        }
        out += "</part>";
        reader.first += lines.len();
        let drums = std::mem::take(&mut reader.drums);
        reader.sets.push(drums);
    }
    if !score.children.iter().all(|c| c.name != "Score") || muse.excerpts {
        reader.note("Eigene Auszüge, Vélin bildet sie neu");
    }
    let head = head(score, &staves);
    let layout = reader.layout(score, &staves, count);
    let text = format!(
        "<score-partwise version=\"4.0\">{head}<part-list>{list}</part-list>{out}</score-partwise>"
    );
    let lines = reader.report.iter().map(|(what, n)| match n {
        1 => what.clone(),
        n => format!("{what}: {n}"),
    });
    Ok(Converted {
        report: lines.collect(),
        root: velin_format::xml::parse(&text)?,
        pictures: reader.pictures,
        sets: reader.sets,
        layout,
    })
}
/// Oktavlinien eines Instruments, sie wirken auf alle Stimmen ihrer Zeile.
fn octaves(bars: &[&Vec<&Node>]) -> Vec<(usize, Place, Place, i64)> {
    let mut all = Vec::new();
    for (line, bars) in bars.iter().enumerate() {
        let mut meter = 1.;
        for (bar, measure) in bars.iter().enumerate() {
            for voice in measure.all("voice") {
                for sig in voice.all("TimeSig") {
                    meter = number(sig, "sigN") as f64 / number(sig, "sigD").max(1) as f64;
                }
                let whole = measure.attribute("len").map_or(meter, fraction);
                for step in steps(voice, whole) {
                    let own = step.node.child("Ottava").zip(step.node.child("next"));
                    let Some((own, next)) = own else {
                        continue;
                    };
                    let from = (bar as i64, ticks(step.at));
                    let by = match own.value("subtype").unwrap_or("8va") {
                        "8vb" => -1,
                        "15ma" => 2,
                        "15mb" => -2,
                        "22ma" => 3,
                        "22mb" => -3,
                        _ => 1,
                    };
                    all.push((line, from, moved(from, Some(next)), by));
                }
            }
        }
    }
    all
}
/// Wiederholung, Klammer und Strich am linken oder rechten Rand.
fn edge(measure: &Node, voltas: &[(usize, usize, String, bool)], bar: usize, left: bool) -> String {
    let mut own = String::new();
    let lines = measure.all("voice").flat_map(|v| v.all("BarLine"));
    let line = lines.filter_map(|l| l.value("subtype")).last();
    let style = match line {
        _ if left => "",
        Some("double") => "light-light",
        Some("end") => "light-heavy",
        Some("dashed") => "dashed",
        Some("dotted") => "dotted",
        Some("reverse-end") => "heavy-light",
        Some("heavy") => "heavy",
        Some("double-heavy") => "heavy-heavy",
        _ => "",
    };
    if !style.is_empty() {
        own += &format!("<bar-style>{style}</bar-style>");
    }
    let hit = voltas
        .iter()
        .find(|v| (if left { v.0 } else { v.1 }) == bar);
    if let Some((_, _, numbers, shut)) = hit {
        let way = match (left, shut) {
            (true, _) => "start",
            (_, true) => "stop",
            _ => "discontinue",
        };
        own += &format!("<ending number=\"{}\" type=\"{way}\"/>", escape(numbers));
    }
    if left && measure.child("startRepeat").is_some() {
        own += "<repeat direction=\"forward\"/>";
    }
    if let Some(count) = measure.child("endRepeat").filter(|_| !left) {
        let count = count.text().parse::<u8>().unwrap_or(2).max(2);
        own += &format!("<repeat direction=\"backward\" times=\"{count}\"/>");
    }
    let side = if left { "left" } else { "right" };
    match own.is_empty() {
        true => own,
        false => format!("<barline location=\"{side}\">{own}</barline>"),
    }
}
/// Titel und Urheber, zuerst aus dem Kopf der ersten Seite.
fn head(score: &Node, staves: &[&Node]) -> String {
    let mut shown: HashMap<String, String> = HashMap::new();
    let first = staves.iter().filter_map(|s| s.children.first());
    for frame in first.filter(|f| f.name != "Measure") {
        for own in frame.all("Text") {
            let text = own.value("text").map(plain).unwrap_or_default();
            let style = own.value("style").unwrap_or("").to_lowercase();
            if !style.is_empty() {
                shown.entry(style).or_insert(text);
            }
        }
    }
    let meta = |name: &str| {
        let mut all = score.all("metaTag");
        let own = all.find(|m| m.attribute("name") == Some(name))?;
        Some(own.text().to_owned()).filter(|t| !t.is_empty())
    };
    let text = |styles: &[&str], tag: &str| {
        let own = styles
            .iter()
            .find_map(|s| shown.get(*s))
            .filter(|t| !t.is_empty());
        escape(&own.cloned().or_else(|| meta(tag)).unwrap_or_default())
    };
    let title = text(&["title"], "workTitle");
    let subtitle = text(&["subtitle"], "subtitle");
    let composer = text(&["composer"], "composer");
    let poet = text(&["lyricist", "poet"], "lyricist");
    let rights = text(&[], "copyright");
    let mut fields = String::new();
    for (tag, name) in [
        ("arranger", "Arrangement"),
        ("translator", "Übersetzung"),
        ("source", "Quelle"),
        ("workNumber", "Werknummer"),
    ] {
        if let Some(own) = meta(tag) {
            fields += &format!(
                "<miscellaneous-field name=\"{name}\">{}</miscellaneous-field>",
                escape(&own)
            );
        }
    }
    let mut out = format!(
        "<work><work-title>{title}</work-title></work><identification>\
        <creator type=\"composer\">{composer}</creator>\
        <creator type=\"lyricist\">{poet}</creator><rights>{rights}</rights>\
        <miscellaneous>{fields}</miscellaneous></identification>"
    );
    if !subtitle.is_empty() {
        out += &format!(
            "<credit><credit-type>subtitle</credit-type><credit-words>{subtitle}</credit-words>\
            </credit>"
        );
    }
    out
}
/// Gibt jedem Set alle Schläge der Datei statt der üblichen Ausstattung.
fn equip(document: &mut Document, sets: &[Vec<Drum>]) -> Result<()> {
    let score = &mut document.scores[0];
    for (part, drums) in score.instruments.iter_mut().zip(sets) {
        if drums.is_empty() || part.staves.len() != 1 {
            continue;
        }
        let events = part.staves[0].measures.iter();
        let events = events.flat_map(|m| m.voices.voices.iter().flatten());
        let used: HashSet<ObjectId> = events
            .filter_map(|e| match &e.kind {
                EventKind::Chord { heads } => Some(heads),
                EventKind::Rest(_) => None,
            })
            .flatten()
            .filter_map(|h| h.percussion_id)
            .collect();
        let sounding = part.staves[0].measures.iter();
        let mut sounding = sounding.flat_map(|m| m.voices.voices.iter().flatten());
        if part.kit.is_none() && sounding.any(|e| matches!(e.kind, EventKind::Chord { .. })) {
            continue;
        }
        let mut kit = part.kit.take().unwrap_or(velin_model::Kit {
            strokes: Vec::new(),
            columns: 8,
        });
        kit.strokes.retain(|s| used.contains(&s.id()));
        let shift = strokes::shift(part.staves[0].type_at(0).line_count());
        for drum in drums {
            let position = (drum.line - i64::from(shift)).clamp(-8, 16) as i8;
            let head = match &*drum.head {
                "cross" => StrokeHead::Cross,
                "xcircle" => StrokeHead::Circled,
                "diamond" | "diamond-old" => StrokeHead::Diamond,
                "slash" | "slashed1" | "slashed2" => StrokeHead::Slash,
                "triangle-up" | "triangle-down" => StrokeHead::Triangle,
                _ => StrokeHead::Oval,
            };
            let same = |s: &Stroke| (s.key, s.position, s.head) == (drum.key, position, head);
            if kit.strokes.len() == velin_model::Kit::MOST || kit.strokes.iter().any(same) {
                continue;
            }
            let name: String = drum.name.chars().take(40).collect();
            let name = match name.trim() {
                "" => format!("Taste {}", drum.pitch),
                own => own.to_owned(),
            };
            let mut stroke = Stroke::new(id()?, name, drum.key, position);
            stroke.head = head;
            stroke.voice = VoiceNumber::new(drum.voice + 1)?;
            stroke.stem = match drum.stem {
                1 => StrokeStem::Up,
                2 => StrokeStem::Down,
                _ => StrokeStem::Auto,
            };
            let taken = kit.strokes.iter().any(|s| s.trigger == Some(drum.key));
            stroke.trigger = (!taken).then_some(drum.key);
            kit.strokes.push(stroke);
        }
        let order = |s: &Stroke| drums.iter().position(|d| d.key == s.key);
        kit.strokes.sort_by_key(|s| order(s).unwrap_or(usize::MAX));
        kit.check()?;
        part.kit = Some(kit);
    }
    Ok(())
}
/// Klang nach General MIDI für einen Schlag aus einem Set mit eigener
/// Belegung und ob er ihm nur ähnelt. Trommellinien aus MuseScore zählen
/// ihre Tasten anders.
fn local(set: &str, name: &str) -> Option<(u8, bool)> {
    let name = name.to_lowercase();
    let has = |all: &[&str]| all.iter().any(|w| name.contains(w));
    let number = || name.chars().find_map(|c| c.to_digit(10)).unwrap_or(1);
    let drum = |set: &str| match number() {
        _ if set.contains("bass") => 36,
        1 => 50,
        2 => 48,
        3 => 45,
        _ => 41,
    };
    Some(match () {
        () if has(&["hi-hat", "hi hat", "high hat", "hihat"]) => {
            let key = match () {
                () if has(&["open"]) => 46,
                () if has(&["pedal"]) || set.contains("cymbal") => 44,
                () => 42,
            };
            (key, true)
        }
        () if has(&["bell tap"]) => (53, !has(&["choke"])),
        () if has(&["tap"]) => (51, name == "tap"),
        () if has(&["sizzle", "zing", "roll"]) => (59, false),
        () if has(&["crash", "smash"]) => (49, name.ends_with("crash")),
        () if has(&["ride bell"]) => (53, true),
        () if has(&["ride"]) => (51, true),
        () if has(&["splash"]) => (55, true),
        () if has(&["china"]) => (52, true),
        () if has(&["cymbal"]) => (49, true),
        () if has(&["stick click"]) => (31, true),
        () if has(&["rim shot", "rimshot", "stick shot"]) => (40, true),
        () if has(&["rim", "cross-stick", "side stick"]) => (37, true),
        () if has(&["backstick"]) => (37, false),
        () if has(&["cowbell"]) => (56, true),
        () if has(&["tambourine"]) => (54, true),
        () if has(&["snare"]) => (38, true),
        () if has(&["bass drum", "unison"]) => (36, true),
        () if has(&["drum", "spock", "tenor", "tom"]) => {
            (drum(set), !has(&["buzz", "shell", "muted"]))
        }
        () if has(&["buzz", "shell"]) => (38, false),
        () => return None,
    })
}
/// Werte des Stils, neuere Fassungen haben dafür eine eigene Datei.
fn styles(muse: &Muse) -> Vec<&Node> {
    let root = &muse.score;
    let all = [muse.style.as_ref(), Some(root), root.child("Score")];
    let all = all.into_iter().flatten();
    all.filter_map(|n| n.child("Style")).collect()
}
fn styled(muse: &Muse, names: &[&str]) -> Option<f64> {
    let all = styles(muse).into_iter();
    let mut all = all.flat_map(|s| names.iter().filter_map(|n| s.number::<f64>(n)));
    all.find(|n| n.is_finite())
}
/// Papier und Notengröße der Datei.
fn paging(muse: &Muse) -> Option<Value> {
    let mut wish = json!({"op": "paging"});
    if let (Some(wide), Some(high)) = (styled(muse, &["pageWidth"]), styled(muse, &["pageHeight"]))
    {
        match place::paper(wide * 25.4, high * 25.4) {
            Some("A4") => {}
            Some(name) => wish["paper"] = name.into(),
            None => wish["mm"] = json!([wide * 25.4, high * 25.4]),
        }
    }
    let size = styled(muse, SPATIUM).map(|s| (s / 1.75 * 100.).round() as i64);
    if let Some(size) = size.filter(|s| (s - 100).abs() > 1) {
        wish["size"] = size.clamp(50, 200).into();
    }
    (wish.as_object()?.len() > 1).then_some(wish)
}
/// Liest eine Partitur mit Noten, Zeichen und Bildern.
pub(super) fn import(muse: &Muse, take: musicxml::Take) -> Result<(Editor, Vec<String>)> {
    let Converted {
        root,
        pictures: pinned,
        sets,
        report,
        layout,
    } = convert(muse)?;
    let (mut editor, mut lines) = musicxml::import_with(&root, take)?;
    lines.extend(report);
    let version = muse.score.attribute("version").unwrap_or("");
    if version.starts_with('3') {
        lines.insert(
            0,
            format!(
                "Stück aus MuseScore {version}: Umbrüche innerhalb der Zeilen und von Hand \
                verschobene Zeichen setzt Vélin neu. Die ursprüngliche Datei bleibt, wie \
                sie ist"
            ),
        );
    }
    let mut document = editor.session.document().clone();
    equip(&mut document, &sets)?;
    editor.session = DocumentSession::new(document)?;
    let folder = std::env::temp_dir().join(format!("velin-bild-{}", id()?));
    let mut lost = 0;
    for (place, picture) in pinned.iter().enumerate() {
        let wanted = std::path::Path::new(&picture.name);
        let wanted = wanted.file_name().unwrap_or_default().to_string_lossy();
        let file = muse.pictures.iter().find(|p| p.0 == wanted);
        let done = file.is_some_and(|(name, bytes)| {
            editor.pinned(picture, &folder.join(place.to_string()).join(name), bytes)
        });
        lost += usize::from(!done);
    }
    editor.arrange_layout(layout, &muse.pictures, &folder, &mut lines)?;
    let _ = std::fs::remove_dir_all(&folder);
    if lost > 0 {
        lines.push(format!("Bilder ohne Datei oder Note: {lost}"));
    }
    if let Some(wish) = paging(muse) {
        editor.handle(wish.to_string().as_bytes())?;
    }
    if editor.session.can_undo() {
        let document = editor.session.document().clone();
        editor.session = DocumentSession::new(document)?;
    }
    Ok((editor, lines))
}
impl Editor {
    /// Hängt ein Bild an die Note seiner Stelle oder die nächste davor.
    fn pinned(&mut self, own: &Pinned, path: &std::path::Path, bytes: &[u8]) -> bool {
        let slot = {
            let score = &self.session.document().scores[0];
            let Ok(grid) = TickGrid::new(score) else {
                return false;
            };
            let bar = usize::try_from(own.place.0).unwrap_or(0);
            let Some(start) = grid.bounds().get(bar) else {
                return false;
            };
            let wanted = start + usize::try_from(own.place.1).unwrap_or(0);
            let lane = Lane {
                staff: own.staff,
                voice: own.voice,
            };
            let bars = (0..=bar).rev();
            let Some(staff) = score.staff_at(own.staff) else {
                return false;
            };
            let all = bars.filter_map(|b| Some((b, lane.at(staff, b).ok()?)));
            let mut all = all.flat_map(|(b, events)| {
                let own = events.iter().rev();
                let own = own.filter(|e| matches!(e.kind, EventKind::Chord { .. }));
                let start = grid.bounds()[b];
                own.filter_map(move |e| Some(start + TickGrid::ticks(e.offset).ok()?))
            });
            all.find(|s| *s <= wanted)
        };
        let Some(slot) = slot else {
            return false;
        };
        let written = path
            .parent()
            .is_some_and(|p| std::fs::create_dir_all(p).is_ok())
            && std::fs::write(path, bytes).is_ok();
        let mut wish =
            json!({"op":"pin","staff":own.staff,"voice":own.voice,"slot":slot,"path":path});
        if let Some(width) = own.width {
            wish["width"] = width.into();
        }
        written && self.handle(wish.to_string().as_bytes()).is_ok()
    }
}

#[cfg(test)]
mod tests;
