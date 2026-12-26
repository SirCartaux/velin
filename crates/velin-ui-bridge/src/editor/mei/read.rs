//! Liest MEI und reicht es als MusicXML weiter, damit beide denselben Weg gehen.
use super::*;
use std::fmt::Write;
use velin_format::xml::Piece;

#[derive(Clone, Debug, PartialEq)]
struct Meter {
    count: String,
    unit: usize,
    sign: Option<String>,
}
impl Meter {
    fn ticks(&self) -> f64 {
        let beats = self
            .count
            .split('+')
            .filter_map(|n| n.trim().parse::<f64>().ok());
        beats.sum::<f64>() * WHOLE / self.unit as f64
    }
}
/// Angaben einer oder aller Zeilen ab einem Takt.
#[derive(Clone, Debug, Default)]
struct Change {
    staff: Option<String>,
    key: Option<i32>,
    meter: Option<Meter>,
    clef: Option<String>,
    trans: Option<(i32, i32)>,
    lines: Option<u8>,
}
#[derive(Clone, Debug, Default, PartialEq)]
struct State {
    key: i32,
    meter: Option<Meter>,
    clef: Option<String>,
    trans: (i32, i32),
    lines: Option<u8>,
}
impl State {
    fn take(&mut self, own: &Change) {
        self.key = own.key.unwrap_or(self.key);
        self.trans = own.trans.unwrap_or(self.trans);
        self.lines = own.lines.or(self.lines);
        if own.meter.is_some() {
            self.meter.clone_from(&own.meter);
        }
        if own.clef.is_some() {
            self.clef.clone_from(&own.clef);
        }
    }
}
/// Fertige Angaben je Takt und Teil mit Zeit und Rang.
type Controls = BTreeMap<(usize, usize), Vec<(usize, u8, String)>>;
#[derive(Default)]
struct Part {
    name: String,
    short: String,
    /// Kennungen der Zeilen in der Datei.
    staves: Vec<String>,
}
struct Bar<'a> {
    node: &'a Node,
    changes: Vec<Change>,
    page: Option<&'static str>,
    ending: Option<String>,
    closes: bool,
    /// Angabe zum rechten Rand der Klammer.
    edge: Option<&'static str>,
    /// Weiterer Takt einer Mehrtaktpause.
    blank: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Tone,
    Rest,
    Whole,
    Space,
    Clef,
}
struct Event<'a> {
    kind: Kind,
    start: f64,
    ticks: f64,
    /// Platz in `DURATIONS` und Punkte.
    value: Option<(usize, usize)>,
    heads: Vec<&'a Node>,
    /// Fertiger Schlüssel.
    clef: String,
    ratio: (usize, usize),
    /// Mit Strich und hinter der Hauptnote.
    grace: Option<(bool, bool)>,
    beam: Option<usize>,
    split: bool,
    staff: Option<usize>,
    stem: Option<String>,
    /// Klein geschrieben.
    cue: bool,
    strokes: Option<String>,
    pair: Option<(usize, bool)>,
    notations: Vec<String>,
    articulations: Vec<String>,
    ornaments: Vec<String>,
    /// Angaben je Kopf: Haltebogen endet und beginnt, weitere Zeichen.
    own: Vec<(bool, bool, Vec<String>)>,
    lyrics: Vec<String>,
}
#[derive(Clone, Default)]
struct Context {
    ratio: Option<(usize, usize)>,
    depth: usize,
    grace: Option<(bool, bool)>,
    beam: Option<usize>,
    strokes: Option<String>,
    pair: Option<usize>,
}
/// Stelle eines Einsatzes und gegebenenfalls eines Kopfs.
#[derive(Clone, Copy)]
struct Place {
    staff: usize,
    bar: usize,
    layer: usize,
    event: usize,
    head: Option<usize>,
}
struct Reader<'a> {
    parts: Vec<Part>,
    bars: Vec<Bar<'a>>,
    /// Zeile, Teil und Platz darin.
    staves: Vec<(String, usize, usize)>,
    states: Vec<Vec<State>>,
    layers: BTreeMap<(usize, usize), Vec<Vec<Event<'a>>>>,
    repeats: HashMap<(usize, usize), usize>,
    /// Oktavierungen: Zeile, Beginn und Ende als Takt und Zeit, Versatz.
    octaves: Vec<Lift<f64>>,
    ids: HashMap<&'a str, Place>,
    lengths: Vec<f64>,
    report: BTreeMap<String, usize>,
    beams: usize,
    slurs: usize,
}

fn number<T: std::str::FromStr>(node: &Node, name: &str) -> Option<T> {
    node.attribute(name)?.trim().parse().ok()
}
fn fifths(text: &str) -> Option<i32> {
    let text = text.split_whitespace().next()?;
    let (count, sign) = match text.strip_suffix('f') {
        Some(rest) => (rest, -1),
        None => (text.strip_suffix('s').unwrap_or(text), 1),
    };
    let count = count.parse::<i32>().ok().filter(|n| (0..=7).contains(n))?;
    Some(count * sign)
}
fn clef(shape: &str, line: Option<&str>, dis: Option<&str>, place: Option<&str>) -> String {
    let (sign, usual) = match shape {
        "F" => ("F", Some("4")),
        "C" => ("C", Some("3")),
        "perc" => ("percussion", None),
        "TAB" => ("TAB", None),
        _ => ("G", Some("2")),
    };
    let mut out = format!("<sign>{sign}</sign>");
    if let Some(line) = usual.map(|u| line.unwrap_or(u)) {
        let _ = write!(out, "<line>{}</line>", escape(line));
    }
    let own = match dis {
        Some("8") => 1,
        Some("15") => 2,
        _ => -i32::from(shape == "GG"),
    };
    let own = if place == Some("below") { -own } else { own };
    if own != 0 {
        let _ = write!(out, "<clef-octave-change>{own}</clef-octave-change>");
    }
    out
}
fn clef_of(node: &Node) -> String {
    let own = |name| node.attribute(name);
    clef(
        own("shape").unwrap_or("G"),
        own("line"),
        own("dis"),
        own("dis.place"),
    )
}
fn change(node: &Node, staff: Option<String>) -> Change {
    let own = |name| node.attribute(name);
    let meter = |count: Option<&str>, unit: Option<&str>, sign: Option<&str>| {
        let (count, unit) = match (count, unit, sign) {
            (Some(count), Some(unit), _) => (count.to_owned(), unit.parse().ok()?),
            (_, _, Some("common")) => ("4".to_owned(), 4),
            (_, _, Some("cut")) => ("2".to_owned(), 2),
            _ => return None,
        };
        let count: String = count.split_whitespace().collect();
        let whole = count
            .split('+')
            .all(|n| n.parse::<u8>().is_ok_and(|n| n > 0));
        let known = [1, 2, 4, 8, 16, 32, 64].contains(&unit);
        (whole && known).then(|| Meter {
            count,
            unit,
            sign: sign.map(str::to_owned),
        })
    };
    let key = own("keysig").or(own("key.sig")).and_then(fifths);
    let child = node.child("keySig");
    let child = child.and_then(|k| k.attribute("sig")).and_then(fifths);
    let time = node.child("meterSig").and_then(|m| {
        meter(
            m.attribute("count"),
            m.attribute("unit"),
            m.attribute("sym"),
        )
    });
    let shape = own("clef.shape");
    let direct = shape.map(|s| clef(s, own("clef.line"), own("clef.dis"), own("clef.dis.place")));
    let trans = number(node, "trans.diat").zip(number(node, "trans.semi"));
    Change {
        staff,
        key: key.or(child),
        meter: time.or(meter(
            own("meter.count"),
            own("meter.unit"),
            own("meter.sym"),
        )),
        clef: node.child("clef").map(clef_of).or(direct),
        trans,
        lines: number(node, "lines"),
    }
}
/// Alle Angaben unter einer Definition, die für alle Zeilen zuerst.
fn changes(node: &Node, all: &mut Vec<Change>) {
    match node.name.as_str() {
        "staffDef" => {
            let staff = node.attribute("n").unwrap_or("1").to_owned();
            let mut own = change(node, Some(staff.clone()));
            // Eine Vorgabe der Stimme gilt für ihre Zeile.
            if let Some(layer) = node.child("layerDef") {
                let inner = change(layer, Some(staff));
                own.key = own.key.or(inner.key);
            }
            all.push(own);
        }
        "scoreDef" => all.push(change(node, None)),
        _ => {}
    }
    if node.name != "staffDef" {
        node.children.iter().for_each(|c| changes(c, all));
    }
}
/// Eine Klammer mit einem gemeinsamen Namen ergibt ein Instrument.
fn parts(node: &Node, all: &mut Vec<Part>) {
    let name = |node: &Node, tag: &str, short: &str| {
        let own = node.child(tag).map(plain);
        own.or(node.attribute(short).map(str::to_owned))
            .unwrap_or_default()
    };
    let read = |node: &Node| {
        (
            name(node, "label", "label"),
            name(node, "labelAbbr", "label.abbr"),
        )
    };
    for child in &node.children {
        match child.name.as_str() {
            "staffDef" => {
                let (name, short) = read(child);
                let staff = child.attribute("n").unwrap_or("1").to_owned();
                all.push(Part {
                    name,
                    short,
                    staves: vec![staff],
                });
            }
            "staffGrp" => {
                let own: Vec<_> = child.all("staffDef").collect();
                let bare = own.len()
                    == child
                        .children
                        .iter()
                        .filter(|c| c.name.starts_with("staff"))
                        .count();
                let single = own.iter().all(|s| read(s).0.is_empty());
                let braced = child.attribute("symbol") == Some("brace")
                    || child
                        .child("grpSym")
                        .is_some_and(|g| g.attribute("symbol") == Some("brace"));
                let (name, short) = read(child);
                if bare && single && (2..=4).contains(&own.len()) && (braced || !name.is_empty()) {
                    let staves = own
                        .iter()
                        .map(|s| s.attribute("n").unwrap_or("1").to_owned());
                    all.push(Part {
                        name,
                        short,
                        staves: staves.collect(),
                    });
                } else {
                    parts(child, all);
                }
            }
            _ => {}
        }
    }
}
/// Text ohne Auszeichnung, Leerraum zusammengezogen.
fn plain(node: &Node) -> String {
    fn gather(node: &Node, out: &mut String) {
        for piece in node.mixed() {
            match piece {
                Piece::Text(text) => out.push_str(text),
                Piece::Child(own) if own.name == "lb" => out.push(' '),
                Piece::Child(own) => gather(own, out),
            }
        }
    }
    let mut out = String::new();
    gather(node, &mut out);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// Worte mit Auszeichnung und die Angabe eines Metronoms darin.
fn words(node: &Node) -> (String, bool) {
    fn gather(node: &Node, look: &str, out: &mut Vec<(String, String)>) {
        for piece in node.mixed() {
            match piece {
                Piece::Text(text) => {
                    // Einrückung der Datei ist kein Inhalt.
                    let kept: String = if text.contains('\n') {
                        let edge = |c: Option<char>| {
                            if c.is_some_and(char::is_whitespace) {
                                " "
                            } else {
                                ""
                            }
                        };
                        let own = text.split_whitespace().collect::<Vec<_>>().join(" ");
                        let last = if own.is_empty() {
                            ""
                        } else {
                            edge(text.chars().next_back())
                        };
                        format!("{}{own}{last}", edge(text.chars().next()))
                    } else {
                        text.to_owned()
                    };
                    out.push((look.to_owned(), kept));
                }
                Piece::Child(own) => match own.name.as_str() {
                    "lb" => out.push((look.to_owned(), "\n".into())),
                    "symbol" => {
                        let name = own.attribute("glyph.name").unwrap_or("");
                        out.push(("symbol".into(), name.to_owned()));
                    }
                    _ => {
                        let mut inner = look.to_owned();
                        if own
                            .attribute("fontstyle")
                            .or(own.attribute("fontweight"))
                            .is_some()
                        {
                            inner.clear();
                        }
                        for (from, to) in
                            [("fontstyle", "font-style"), ("fontweight", "font-weight")]
                        {
                            if let Some(value) = own.attribute(from) {
                                let _ = write!(inner, " {to}=\"{}\"", escape(value));
                            }
                        }
                        gather(own, &inner, out);
                    }
                },
            }
        }
    }
    let kind = |own: &&str| own.starts_with("velin-");
    let look = match node
        .attribute("type")
        .and_then(|t| t.split_whitespace().find(kind))
    {
        Some("velin-bold-italic") => " font-style=\"italic\" font-weight=\"bold\"",
        Some("velin-italic") => " font-style=\"italic\"",
        Some("velin-bold") => " font-style=\"normal\" font-weight=\"bold\"",
        Some("velin-normal") => " font-style=\"normal\"",
        _ => "",
    };
    let mut all = Vec::new();
    gather(node, look, &mut all);
    if let Some(first) = all.first_mut() {
        first.1 = first.1.trim_start().to_owned();
    }
    if let Some(last) = all.last_mut() {
        last.1 = last.1.trim_end().to_owned();
    }
    let whole: String = all.iter().map(|a| a.1.as_str()).collect();
    let glyph = |c: char| GLYPHS.iter().any(|g| g.0 == c) || matches!(c, '\u{ecb7}' | '\u{e1e7}');
    // Ein Metronom am Ende schreibt MusicXML als eigenes Element.
    let beat = whole.find(glyph).filter(|at| {
        let rest = whole[*at..].trim_start_matches(glyph).trim_start();
        let rate = rest
            .strip_prefix('=')
            .map(|r| r.trim().trim_end_matches(')'));
        rate.is_some_and(|r| r.parse::<f64>().is_ok())
    });
    let mut left = beat.unwrap_or(whole.len());
    let mut out = String::new();
    for (look, text) in all {
        let size = text.len().min(left);
        let text = &text[..size];
        left -= size;
        let text = if left == 0 && beat.is_some() {
            text.trim_end_matches([' ', '('])
        } else {
            text
        };
        if text.is_empty() {
            continue;
        }
        // Zeichen der Musikschrift im Text sind eigene Elemente.
        if look != "symbol" && text.contains(|c| symbols::with(c).is_some()) {
            let mut rest = text;
            while let Some((at, own)) = rest
                .char_indices()
                .find_map(|(at, c)| Some((at, symbols::with(c)?)))
            {
                if at > 0 {
                    let _ = write!(
                        out,
                        "<words{look} xml:space=\"preserve\">{}</words>",
                        escape(&rest[..at])
                    );
                }
                let _ = write!(out, "<symbol>{}</symbol>", rich::smufl(own));
                rest = &rest[at + own.glyph.len_utf8()..];
            }
            if !rest.is_empty() {
                let _ = write!(
                    out,
                    "<words{look} xml:space=\"preserve\">{}</words>",
                    escape(rest)
                );
            }
            continue;
        }
        let _ = match look.as_str() {
            "symbol" => write!(out, "<symbol>{}</symbol>", escape(text)),
            _ => write!(
                out,
                "<words{look} xml:space=\"preserve\">{}</words>",
                escape(text)
            ),
        };
    }
    (out, beat.is_some())
}
/// Akkordsymbol in internationaler Schreibweise.
fn harmony(text: &str) -> String {
    let tone = |text: &str| -> Option<(char, i32, usize)> {
        let mut letters = text.chars().peekable();
        let step = letters.next()?;
        let step = if step == 'H' { 'B' } else { step };
        if !('A'..='G').contains(&step) {
            return None;
        }
        let (mut alter, mut size) = (0, 1);
        while let Some(sign) = letters.next_if(|c| "b#♭♯".contains(*c)) {
            alter += if "b♭".contains(sign) { -1 } else { 1 };
            size += sign.len_utf8();
        }
        Some((step, alter, size))
    };
    let write = |name: &str, (step, alter, _): (char, i32, usize)| {
        let sign = match alter {
            0 => String::new(),
            n => format!("<{name}-alter>{n}</{name}-alter>"),
        };
        format!("<{name}><{name}-step>{step}</{name}-step>{sign}</{name}>")
    };
    let slash = text.rsplit_once('/');
    let slash = slash.and_then(|(a, b)| tone(b.trim()).map(|b| (a, b)));
    let (body, bass) = match slash {
        Some((body, bass)) => (body, Some(bass)),
        None => (text, None),
    };
    if ChordSymbol::is_number(text) {
        let at = text.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
        let (head, rest) = text.split_at(at + 1);
        return format!(
            "<numeral><numeral-root text=\"{}\">{}</numeral-root></numeral><kind text=\"{}\">other</kind>",
            escape(head),
            &head[at..],
            escape(rest)
        );
    }
    let Some(root) = tone(body) else {
        return format!(
            "<root><root-step text=\"\">C</root-step></root><kind text=\"{}\">none</kind>",
            escape(text)
        );
    };
    let suffix = &body[root.2..];
    let kind = musicxml::KINDS
        .iter()
        .find(|k| k.1 == suffix)
        .map_or("other", |k| k.0);
    format!(
        "{}<kind text=\"{}\">{kind}</kind>{}",
        write("root", root),
        escape(suffix),
        bass.map(|b| write("bass", b)).unwrap_or_default()
    )
}

impl<'a> Reader<'a> {
    fn miss(&mut self, what: &str) {
        *self.report.entry(what.to_owned()).or_default() += 1;
    }
    /// Sammelt Takte in ihrer Folge mit allem, was vor ihnen steht.
    fn collect(&mut self, node: &'a Node, pending: &mut (Vec<Change>, Option<&'static str>)) {
        for child in &node.children {
            match child.name.as_str() {
                "measure" => {
                    let rests = child.all("staff").flat_map(|s| s.all("layer")).map(|l| {
                        let own = l.child("multiRest").and_then(|m| number::<usize>(m, "num"));
                        own.unwrap_or(1)
                    });
                    let count = rests.min().unwrap_or(1).clamp(1, 999);
                    for k in 0..count {
                        let (changes, page) = if k == 0 {
                            std::mem::take(pending)
                        } else {
                            Default::default()
                        };
                        self.bars.push(Bar {
                            node: child,
                            changes,
                            page: page.filter(|_| !self.bars.is_empty()),
                            ending: None,
                            closes: false,
                            edge: None,
                            blank: k > 0,
                        });
                    }
                }
                "section" => self.collect(child, pending),
                "ending" => {
                    let first = self.bars.len();
                    self.collect(child, pending);
                    let own = child
                        .attribute("n")
                        .or(child.attribute("label"))
                        .unwrap_or("1");
                    let own: Vec<_> = own
                        .split(|c: char| !c.is_ascii_digit())
                        .filter(|n| !n.is_empty())
                        .collect();
                    if let Some(bar) = self.bars.get_mut(first) {
                        bar.ending = Some(if own.is_empty() {
                            "1".into()
                        } else {
                            own.join(",")
                        });
                    }
                    if let Some(bar) = self.bars[first..].last_mut() {
                        bar.closes = true;
                        bar.edge = match child.attribute("lendsym") {
                            Some("none") => Some("discontinue"),
                            Some(_) => Some("stop"),
                            None => None,
                        };
                    }
                }
                "scoreDef" | "staffDef" | "staffGrp" => changes(child, &mut pending.0),
                "pb" => pending.1 = Some("page"),
                "sb" => pending.1 = pending.1.or(Some("system")),
                "expansion" | "annot" => {}
                other => {
                    let other = format!("MEI-Element {other}");
                    self.miss(&other);
                }
            }
        }
    }
    /// Meldet eine Kennung an.
    fn know(&mut self, node: &'a Node, place: Place) {
        if let Some(id) = node.attribute("xml:id") {
            self.ids.insert(id, place);
        }
    }
    fn layer(
        &mut self,
        node: &'a Node,
        (staff, bar, layer): (usize, usize, usize),
    ) -> Vec<Event<'a>> {
        let mut events = Vec::new();
        let mut time = 0.;
        let mut last = 4;
        let place = Place {
            staff,
            bar,
            layer,
            event: 0,
            head: None,
        };
        self.walk(
            node,
            &Context::default(),
            &mut events,
            (&mut time, &mut last),
            place,
        );
        // Ohne Dauer füllt eine Pause ihren Takt.
        events
    }
    fn walk(
        &mut self,
        node: &'a Node,
        context: &Context,
        events: &mut Vec<Event<'a>>,
        (time, last): (&mut f64, &mut usize),
        place: Place,
    ) {
        for child in &node.children {
            let first = events.len();
            match child.name.as_str() {
                "note" | "chord" | "rest" | "space" => {
                    self.event(child, context, events, (time, last), place);
                }
                "mRest" | "mSpace" | "multiRest" | "mRpt" | "multiRpt" => {
                    let count = match child.name.as_str() {
                        "mRpt" => 1,
                        "multiRpt" => number(child, "num").unwrap_or(2),
                        _ => 0,
                    };
                    if count > 0 {
                        self.repeats.insert((place.staff, place.bar), count);
                    }
                    let kind = if child.name == "mSpace" {
                        Kind::Space
                    } else {
                        Kind::Whole
                    };
                    let mut own = blank(kind, *time);
                    own.ticks = f64::NAN;
                    self.know(
                        child,
                        Place {
                            event: events.len(),
                            ..place
                        },
                    );
                    events.push(own);
                }
                "beam" => {
                    let inner = context.beam.is_some();
                    let beam = context.beam.unwrap_or_else(|| {
                        self.beams += 1;
                        self.beams
                    });
                    if inner && let Some(before) = events.last_mut() {
                        before.split = true;
                    }
                    let own = Context {
                        beam: Some(beam),
                        ..context.clone()
                    };
                    self.walk(child, &own, events, (time, last), place);
                    if inner && let Some(after) = events[first..].last_mut() {
                        after.split = true;
                    }
                }
                "tuplet" => {
                    let own = (
                        number(child, "num").unwrap_or(3),
                        number(child, "numbase").unwrap_or(2),
                    );
                    let own: (usize, usize) = (usize::max(own.0, 1), usize::max(own.1, 1));
                    let whole = context.ratio.unwrap_or((1, 1));
                    let inner = Context {
                        ratio: Some((whole.0 * own.0, whole.1 * own.1)),
                        depth: context.depth + 1,
                        ..context.clone()
                    };
                    self.walk(child, &inner, events, (time, last), place);
                    let mut tones = events[first..]
                        .iter_mut()
                        .filter(|e| e.grace.is_none() && e.kind != Kind::Clef);
                    let Some(begin) = tones.next() else {
                        continue;
                    };
                    begin.notations.insert(0, tuplet(child, context.depth, own));
                    let end = tones.next_back().unwrap_or(begin);
                    let level = if context.depth > 0 {
                        " number=\"2\""
                    } else {
                        ""
                    };
                    end.notations
                        .push(format!("<tuplet{level} type=\"stop\"/>"));
                    if context.depth > 1 {
                        self.miss("Teilungen in dritter Ebene");
                    }
                }
                "graceGrp" => {
                    let slash = child.attribute("grace") == Some("unacc")
                        || context.grace.is_some_and(|g| g.0);
                    let after = child.attribute("attach") == Some("post");
                    let own = Context {
                        grace: Some((slash, after)),
                        beam: None,
                        ..context.clone()
                    };
                    self.walk(child, &own, events, (time, last), place);
                }
                "bTrem" => {
                    let own = Context {
                        strokes: Some("3slash".into()),
                        ..context.clone()
                    };
                    self.walk(child, &own, events, (time, last), place);
                }
                "fTrem" => {
                    let unit =
                        number::<usize>(child, "unitdur").map(|u| (u.max(8).ilog2() - 2) as usize);
                    let count = number(child, "beams").or(unit).unwrap_or(3);
                    let own = Context {
                        pair: Some(count.clamp(1, 4)),
                        beam: None,
                        ..context.clone()
                    };
                    self.walk(child, &own, events, (time, last), place);
                    for (k, event) in events[first..]
                        .iter_mut()
                        .filter(|e| e.kind == Kind::Tone)
                        .enumerate()
                    {
                        event.pair = event.pair.map(|p| (p.0, k == 0));
                    }
                }
                "clef" => {
                    let mut own = blank(Kind::Clef, *time);
                    own.clef = clef_of(child);
                    events.push(own);
                }
                "sb" | "pb" | "barLine" | "annot" => {}
                // Ausgeschriebene Fassungen: die erste oder die berichtigte gilt.
                "app" | "choice" => {
                    let own = ["lem", "corr", "reg", "expan", "rdg", "sic", "orig"];
                    let own = own.iter().find_map(|n| child.child(n));
                    if let Some(own) = own {
                        self.walk(own, context, events, (time, last), place);
                    }
                }
                "supplied" | "unclear" | "add" | "subst" => {
                    self.walk(child, context, events, (time, last), place);
                }
                other => {
                    let other = format!("MEI-Element {other}");
                    self.miss(&other);
                }
            }
        }
    }
    fn event(
        &mut self,
        node: &'a Node,
        context: &Context,
        events: &mut Vec<Event<'a>>,
        (time, last): (&mut f64, &mut usize),
        place: Place,
    ) {
        let kind = match node.name.as_str() {
            "rest" => Kind::Rest,
            "space" => Kind::Space,
            _ => Kind::Tone,
        };
        let mut heads: Vec<_> = if node.name == "chord" {
            node.all("note").collect()
        } else {
            vec![node]
        };
        if kind != Kind::Tone {
            heads.clear();
        }
        let dur = node
            .attribute("dur")
            .or(heads.first().and_then(|h| h.attribute("dur")));
        let own = dur.and_then(|d| DURATIONS.iter().position(|o| o.1 == d));
        if dur.is_some() && own.is_none() {
            self.miss("Notenwerte ohne Entsprechung");
        }
        let value = own.unwrap_or(*last);
        *last = value;
        let dots = number(node, "dots")
            .unwrap_or_else(|| node.all("dot").count())
            .min(3);
        let small = match node
            .attribute("grace")
            .or(heads.first().and_then(|h| h.attribute("grace")))
        {
            Some(own) => Some((
                own == "unacc" || node.attribute("stem.mod") == Some("1slash"),
                false,
            )),
            None => context.grace,
        };
        let long = WHOLE * 4. / f64::from(1 << value) * (2. - 0.5_f64.powi(dots as i32));
        let (num, base) = context.ratio.unwrap_or((1, 1));
        let half = if context.pair.is_some() { 0.5 } else { 1. };
        let ticks = if small.is_some() {
            0.
        } else {
            long * base as f64 / num as f64 * half
        };
        let mut own = blank(kind, *time);
        own.ticks = ticks;
        own.value = Some((value, dots));
        own.ratio = (num, base);
        own.grace = small;
        own.beam = context.beam;
        own.split = node.attribute("breaksec").is_some();
        own.staff = node.attribute("staff").and_then(|s| {
            let first = s.split_whitespace().next()?;
            self.staves.iter().position(|o| o.0 == first)
        });
        own.stem = node.attribute("stem.dir").map(str::to_owned);
        own.cue = cue(node) && own.grace.is_none();
        let strokes = node
            .attribute("stem.mod")
            .or(heads.first().and_then(|h| h.attribute("stem.mod")));
        own.strokes = strokes
            .map(str::to_owned)
            .or(context.strokes.clone())
            .filter(|_| small.is_none());
        own.pair = context.pair.map(|p| (p, true));
        own.own = heads.iter().map(|_| (false, false, Vec::new())).collect();
        for (k, head) in heads.iter().enumerate() {
            let tie = head
                .attribute("tie")
                .or(node.attribute("tie"))
                .unwrap_or("");
            own.own[k].0 = tie.contains(['m', 't']);
            own.own[k].1 = tie.contains(['i', 'm']);
            for artic in head.all("artic").filter(|_| node.name == "chord") {
                own.artic(artic.attribute("artic"));
            }
            self.know(
                head,
                Place {
                    event: events.len(),
                    head: Some(k),
                    ..place
                },
            );
        }
        self.know(
            node,
            Place {
                event: events.len(),
                ..place
            },
        );
        for artic in node.all("artic") {
            own.artic(artic.attribute("artic"));
        }
        own.artic(node.attribute("artic"));
        if node.attribute("fermata").is_some() {
            own.notations.push("<fermata/>".into());
        }
        // Kurzform: `i1` beginnt und `t1` beendet einen Bogen.
        for slur in node.attribute("slur").unwrap_or("").split_whitespace() {
            let (way, id) = slur.split_at(slur.len().min(1));
            let id = 8 + id.parse::<usize>().unwrap_or(1) % 8;
            if "mt".contains(way) {
                own.notations
                    .push(format!("<slur number=\"{id}\" type=\"stop\"/>"));
            }
            if "im".contains(way) {
                own.notations
                    .push(format!("<slur number=\"{id}\" type=\"start\"/>"));
            }
        }
        let first = heads.first().copied().filter(|_| node.name == "chord");
        for verse in node
            .all("verse")
            .chain(first.into_iter().flat_map(|h| h.all("verse")))
        {
            for syl in verse.all("syl") {
                own.lyrics
                    .push(syllable(syl, verse.attribute("n").unwrap_or("1")));
            }
        }
        for syl in node.all("syl") {
            own.lyrics.push(syllable(syl, "1"));
        }
        if let Some(text) = node.attribute("syl") {
            own.lyrics.push(format!(
                "<lyric number=\"1\"><syllabic>single</syllabic><text>{}</text></lyric>",
                escape(text)
            ));
        }
        own.heads = heads;
        *time += ticks;
        events.push(own);
    }
    fn unit(&self, bar: usize, staff: usize) -> f64 {
        let own = self.states[bar][staff].meter.as_ref();
        own.map_or(4., |m| m.unit as f64)
    }
    fn staff(&self, node: &Node) -> usize {
        let own = node
            .attribute("staff")
            .and_then(|s| s.split_whitespace().next());
        own.and_then(|n| self.staves.iter().position(|s| s.0 == n))
            .unwrap_or(0)
    }
    fn target(&self, node: &Node, name: &str) -> Option<Place> {
        let own = node.attribute(name)?.split_whitespace().next()?;
        self.ids.get(own.trim_start_matches('#')).copied()
    }
    fn placed(&self, place: Place) -> Option<&Event<'a>> {
        let all = self.layers.get(&(place.bar, place.staff))?;
        all.get(place.layer)?.get(place.event)
    }
    fn placed_mut(&mut self, place: Place) -> Option<&mut Event<'a>> {
        let all = self.layers.get_mut(&(place.bar, place.staff))?;
        all.get_mut(place.layer)?.get_mut(place.event)
    }
    /// Zeile, Takt und Zeit einer Angabe.
    fn begin(&self, node: &Node, bar: usize) -> (usize, usize, f64) {
        if let Some(place) = self.target(node, "startid") {
            let time = self.placed(place).map_or(0., |e| e.start);
            let staff = if node.attribute("staff").is_some() {
                self.staff(node)
            } else {
                place.staff
            };
            return (staff, place.bar, time);
        }
        let staff = self.staff(node);
        let beat = number::<f64>(node, "tstamp").unwrap_or(1.);
        let time = (beat - 1.).max(0.) * WHOLE / self.unit(bar, staff);
        (staff, bar, time)
    }
    /// Takt und Zeit eines Endes. Eine Oktavierung schließt ihre letzte Note ein.
    fn end(&self, node: &Node, bar: usize, whole: bool) -> Option<(usize, f64)> {
        if let Some(place) = self.target(node, "endid") {
            let own = self.placed(place)?;
            let long = if own.ticks.is_nan() {
                self.lengths[place.bar]
            } else {
                own.ticks
            };
            return Some((place.bar, own.start + if whole { long } else { 0. }));
        }
        let (count, beat) = node.attribute("tstamp2")?.split_once("m+")?;
        let to = (bar + count.trim().parse::<usize>().ok()?).min(self.bars.len() - 1);
        let beat = beat.trim().parse::<f64>().ok()?;
        Some((
            to,
            (beat - 1.).max(0.) * WHOLE / self.unit(to, self.staff(node)),
        ))
    }
    /// Einsatz, auf den ein Zeichen zeigt.
    fn event_at(&self, node: &Node, bar: usize) -> Option<Place> {
        if let Some(place) = self.target(node, "startid").or(self.target(node, "plist")) {
            return Some(place);
        }
        let (staff, bar, time) = self.begin(node, bar);
        let layers = self.layers.get(&(bar, staff))?;
        let mut all = layers.iter().enumerate().flat_map(|(l, events)| {
            events
                .iter()
                .enumerate()
                .map(move |(e, event)| (l, e, event))
        });
        let near = |e: &Event<'_>| {
            (e.start - time).abs() < 1. && e.grace.is_none() && e.kind != Kind::Clef
        };
        let (layer, event, _) = all.find(|a| near(a.2))?;
        Some(Place {
            staff,
            bar,
            layer,
            event,
            head: None,
        })
    }
    /// Angaben neben den Zeilen, je Takt und Teil als fertige Elemente.
    fn controls(&mut self) -> Controls {
        let mut out = Controls::new();
        for bar in 0..self.bars.len() {
            if self.bars[bar].blank {
                continue;
            }
            let node = self.bars[bar].node;
            for own in node.children.iter().filter(|c| c.name != "staff") {
                self.control(own, bar, &mut out);
            }
        }
        for all in out.values_mut() {
            all.sort_by_key(|a| (a.0, a.1));
        }
        out
    }
    fn control(&mut self, own: &'a Node, bar: usize, out: &mut Controls) {
        let (staff, from, time) = self.begin(own, bar);
        let (_, part, line) = self.staves[staff];
        let first = |name: &str| matches!(name, "tempo" | "reh" | "repeatMark");
        let part = if first(&own.name) { 0 } else { part };
        let below = match own.attribute("place") {
            Some(place) => place == "below",
            None => matches!(own.name.as_str(), "dynam" | "hairpin" | "pedal"),
        };
        let lengths = self.lengths.clone();
        let mut put = |bar: usize,
                       time: f64,
                       order: u8,
                       body: String,
                       staff: Option<usize>,
                       sound: String| {
            // Was am Ende eines Takts steht, gehört zum Beginn des nächsten.
            let late = time + 0.5 >= lengths[bar] && bar + 1 < lengths.len() && order != 3;
            let (bar, time) = if late {
                (bar + 1, time - lengths[bar])
            } else {
                (bar, time)
            };
            let at = time.max(0.).round() as usize;
            let staff = staff
                .map(|s| format!("<staff>{}</staff>", s + 1))
                .unwrap_or_default();
            let side = if below { "below" } else { "above" };
            let sound = if sound.is_empty() {
                sound
            } else {
                format!("<sound {sound}/>")
            };
            let text = format!(
                "<direction placement=\"{side}\"><direction-type>{body}</direction-type>\
                 <offset>{at}</offset>{staff}{sound}</direction>"
            );
            out.entry((bar, part)).or_default().push((at, order, text));
        };
        match own.name.as_str() {
            "dynam" => {
                let text = plain(own);
                let end = self
                    .end(own, bar, false)
                    .filter(|_| own.attribute("extender") != Some("false"));
                if let Some((to, until)) = end {
                    let (body, _) = words(own);
                    put(
                        from,
                        time,
                        1,
                        format!("{body}</direction-type><direction-type><dashes type=\"start\"/>"),
                        None,
                        String::new(),
                    );
                    put(
                        to,
                        until,
                        0,
                        "<dashes type=\"stop\"/>".into(),
                        None,
                        String::new(),
                    );
                } else if DYNAMICS.contains(&text.as_str()) {
                    put(
                        from,
                        time,
                        2,
                        format!("<dynamics><{text}/></dynamics>"),
                        None,
                        String::new(),
                    );
                } else if !text.is_empty() {
                    put(from, time, 2, words(own).0, None, String::new());
                }
            }
            "hairpin" => {
                let kind = if own.attribute("form") == Some("dim") {
                    "diminuendo"
                } else {
                    "crescendo"
                };
                let ring = own.attribute("niente") == Some("true");
                let ring = |here: bool| if ring && here { " niente=\"yes\"" } else { "" };
                let up = kind == "crescendo";
                let (to, until) = self
                    .end(own, bar, false)
                    .unwrap_or((from, self.lengths[from]));
                put(
                    from,
                    time,
                    1,
                    format!("<wedge type=\"{kind}\"{}/>", ring(up)),
                    None,
                    String::new(),
                );
                put(
                    to,
                    until,
                    0,
                    format!("<wedge type=\"stop\"{}/>", ring(!up)),
                    None,
                    String::new(),
                );
            }
            "octave" => {
                let side = if own.attribute("dis.place") == Some("below") {
                    "up"
                } else {
                    "down"
                };
                let size = own.attribute("dis").unwrap_or("8");
                let end = self.end(own, bar, true);
                if let Some(end) = end {
                    let by = if size.starts_with('1') { 2 } else { 1 };
                    let by = if side == "up" { -by } else { by };
                    self.octaves.push((staff, (from, time), end, by));
                }
                let (to, until) = end.unwrap_or((from, self.lengths[from]));
                put(
                    from,
                    time,
                    1,
                    format!("<octave-shift type=\"{side}\" size=\"{}\"/>", escape(size)),
                    Some(line),
                    String::new(),
                );
                put(
                    to,
                    until,
                    0,
                    format!("<octave-shift type=\"stop\" size=\"{}\"/>", escape(size)),
                    Some(line),
                    String::new(),
                );
            }
            "pedal" => {
                let kind = match own.attribute("dir") {
                    Some("up") => "stop",
                    Some("bounce") => "change",
                    _ => "start",
                };
                let order = u8::from(kind != "stop");
                let look = match own.attribute("form") {
                    Some("pedstar" | "altpedstar") => "line=\"no\" sign=\"yes\"",
                    Some("line") => "line=\"yes\" sign=\"no\"",
                    _ => "line=\"yes\"",
                };
                put(
                    from,
                    time,
                    order,
                    format!("<pedal type=\"{kind}\" {look}/>"),
                    Some(line),
                    String::new(),
                );
                if let Some((to, until)) = self.end(own, bar, false) {
                    put(
                        to,
                        until,
                        0,
                        "<pedal type=\"stop\" line=\"yes\"/>".into(),
                        Some(line),
                        String::new(),
                    );
                }
            }
            "tempo" => {
                let (mut body, beat) = words(own);
                let unit = own
                    .attribute("mm.unit")
                    .and_then(|u| DURATIONS.iter().position(|d| d.1 == u));
                let dots: usize = number(own, "mm.dots").unwrap_or(0);
                let mut mm = number::<f64>(own, "mm").map(|rate| (unit.unwrap_or(4), dots, rate));
                if beat && mm.is_none() {
                    let text = plain(own);
                    let unit = text.chars().find_map(|c| GLYPHS.iter().find(|g| g.0 == c));
                    let unit = unit.and_then(|g| DURATIONS.iter().position(|d| d.1 == g.1));
                    let dots = text
                        .chars()
                        .filter(|c| matches!(c, '\u{ecb7}' | '\u{e1e7}'))
                        .count();
                    let rate = text
                        .rsplit('=')
                        .next()
                        .map(|r| r.trim().trim_end_matches(')').to_owned());
                    let rate = rate.and_then(|r| r.parse::<f64>().ok());
                    mm = unit.zip(rate).map(|(unit, rate)| (unit, dots, rate));
                }
                let quarters = |(unit, dots, rate): (usize, usize, f64)| {
                    rate * 16. / f64::from(1 << unit) * (2. - 0.5_f64.powi(dots as i32))
                };
                let speed = number::<f64>(own, "midi.bpm").or(mm.map(quarters));
                let speed = speed.map(|s| format!("tempo=\"{s}\"")).unwrap_or_default();
                if own.attribute("type") == Some("velin-hidden") {
                    let text = escape(own.attribute("label").unwrap_or(""));
                    body = format!("<other-direction print-object=\"no\">{text}</other-direction>");
                    put(from, time, 2, body, None, speed);
                    return;
                }
                if let Some((to, until)) = self.end(own, bar, false) {
                    let number = 1 + self.slurs % 16;
                    self.slurs += 1;
                    let line =
                        |kind: &str| format!("<dashes type=\"{kind}\" number=\"{number}\"/>");
                    let goal = own
                        .attribute("type")
                        .and_then(|t| t.strip_prefix("velin-goal-"));
                    let goal = goal
                        .map(|g| format!("tempo=\"{}\"", escape(g)))
                        .unwrap_or_default();
                    put(
                        from,
                        time,
                        1,
                        format!("{body}</direction-type><direction-type>{}", line("start")),
                        None,
                        String::new(),
                    );
                    put(to, until, 0, line("stop"), None, goal);
                    return;
                }
                if let Some((unit, dots, rate)) = mm.filter(|_| beat || body.is_empty()) {
                    if !body.is_empty() {
                        body.push_str("</direction-type><direction-type>");
                    }
                    let _ = write!(
                        body,
                        "<metronome><beat-unit>{}</beat-unit>{}<per-minute>{rate}</per-minute></metronome>",
                        DURATIONS[unit].0,
                        "<beat-unit-dot/>".repeat(dots)
                    );
                }
                if !body.is_empty() {
                    put(from, time, 2, body, None, speed);
                }
            }
            "dir" => {
                let body = words(own).0;
                let go = own.attribute("type") == Some("tocoda");
                let sound = if go { "tocoda=\"1\"" } else { "" };
                if !body.is_empty() {
                    put(from, time, if go { 3 } else { 2 }, body, None, sound.into());
                }
            }
            "reh" => put(
                from,
                time,
                2,
                format!("<rehearsal>{}</rehearsal>", escape(&plain(own))),
                None,
                String::new(),
            ),
            "repeatMark" => {
                let func = own.attribute("func").unwrap_or("");
                let name = own.attribute("label").map(escape);
                let label = name.clone().unwrap_or_else(|| "1".into());
                let (usual, sound) = match func {
                    "segno" if name.is_none() => ("<segno/>", format!("segno=\"{label}\"")),
                    "segno" => ("", format!("segno=\"{label}\"")),
                    "coda" => ("<coda/>", format!("coda=\"{label}\"")),
                    "fine" => ("<words>Fine</words>", "fine=\"yes\"".into()),
                    "daCapo" => ("<words>D.C.</words>", "dacapo=\"yes\"".into()),
                    "daCapoAlFine" => ("<words>D.C. al Fine</words>", "dacapo=\"yes\"".into()),
                    "daCapoAlCoda" => ("<words>D.C. al Coda</words>", "dacapo=\"yes\"".into()),
                    "dalSegno" => ("<words>D.S.</words>", format!("dalsegno=\"{label}\"")),
                    "dalSegnoAlFine" => (
                        "<words>D.S. al Fine</words>",
                        format!("dalsegno=\"{label}\""),
                    ),
                    "dalSegnoAlCoda" => (
                        "<words>D.S. al Coda</words>",
                        format!("dalsegno=\"{label}\""),
                    ),
                    _ => {
                        self.miss("MEI-Element repeatMark");
                        return;
                    }
                };
                let mut body = words(own).0;
                if body.is_empty() || usual.starts_with("<segno") || usual.starts_with("<coda") {
                    body = usual.to_owned();
                }
                // Sprünge stehen am Schlussstrich ihres Takts, Ziele am Anfang.
                let goal = matches!(func, "segno" | "coda");
                let time = if goal || own.attribute("tstamp").is_some() {
                    time
                } else {
                    self.lengths[from]
                };
                put(from, time, if goal { 2 } else { 3 }, body, None, sound);
            }
            "harm" => {
                let text = plain(own);
                let at = time.max(0.).round() as usize;
                if text.is_empty() {
                    return;
                }
                let body = if below {
                    let staves = self.parts[part].staves.len();
                    format!(
                        "<harmony placement=\"below\">{}<offset>{at}</offset><staff>{staves}</staff></harmony>",
                        figures::export(&text)
                    )
                } else {
                    format!("<harmony>{}<offset>{at}</offset></harmony>", harmony(&text))
                };
                out.entry((from, part)).or_default().push((at, 2, body));
            }
            "slur" | "gliss" | "tie" => self.link(own, bar),
            "fermata" | "trill" | "mordent" | "turn" | "arpeg" | "breath" | "caesura" | "fing"
            | "lv" => {
                self.sign(own, bar);
            }
            "sb" | "pb" | "annot" | "mNum" => {}
            other => {
                let other = format!("MEI-Element {other}");
                self.miss(&other);
            }
        }
    }
    fn link(&mut self, own: &Node, bar: usize) {
        let from = self.event_at(own, bar);
        let to = self.target(own, "endid").or_else(|| {
            let (to, time) = self.end(own, bar, false)?;
            let staff = self.staff(own);
            let layers = self.layers.get(&(to, staff))?;
            let near =
                |e: &Event<'_>| e.kind == Kind::Tone && e.grace.is_none() && e.start <= time + 1.;
            let event = layers.first()?.iter().rposition(near)?;
            Some(Place {
                staff,
                bar: to,
                layer: 0,
                event,
                head: None,
            })
        });
        let Some((from, to)) = from.zip(to) else {
            self.miss("Bögen ohne Anfang oder Ende");
            return;
        };
        if own.name == "tie" {
            let pitch = |e: &Event<'_>, k: usize| {
                e.heads.get(k).map(|h| {
                    (
                        h.attribute("pname").map(str::to_owned),
                        h.attribute("oct").map(str::to_owned),
                    )
                })
            };
            let heads = self.placed(from).map_or(0, |e| e.heads.len());
            for k in (0..heads).filter(|k| from.head.is_none_or(|h| h == *k)) {
                let tone = self.placed(from).and_then(|e| pitch(e, k));
                let goal = self.placed(to).and_then(|e| {
                    let mut all = 0..e.heads.len();
                    to.head.or_else(|| all.find(|n| pitch(e, *n) == tone))
                });
                let Some(goal) = goal else {
                    continue;
                };
                if let Some(event) = self.placed_mut(from) {
                    event.own[k].1 = true;
                }
                if let Some(event) = self.placed_mut(to).filter(|e| e.heads.len() > goal) {
                    event.own[goal].0 = true;
                }
            }
            return;
        }
        let number = 1 + self.slurs % 16;
        self.slurs += 1;
        let name = match own.name.as_str() {
            "slur" => "slur",
            _ if own.attribute("lform") == Some("solid") => "slide",
            _ => "glissando",
        };
        for (place, kind) in [(from, "start"), (to, "stop")] {
            let text = format!("<{name} number=\"{number}\" type=\"{kind}\"/>");
            let Some(event) = self.placed_mut(place) else {
                continue;
            };
            let list = match (name, event.own.get_mut(place.head.unwrap_or(0))) {
                ("slur", _) | (_, None) => &mut event.notations,
                (_, Some(head)) => &mut head.2,
            };
            let at = if kind == "stop" { 0 } else { list.len() };
            list.insert(at, text);
        }
    }
    fn sign(&mut self, own: &Node, bar: usize) {
        let near = ["accidupper", "accidlower"]
            .iter()
            .find_map(|n| own.attribute(n));
        let near = near.and_then(|n| SIGNS.iter().find(|s| s.1 == n));
        let near = near.map(|s| format!("<accidental-mark>{}</accidental-mark>", s.0));
        let near = near.unwrap_or_default();
        self.slurs += usize::from(own.name == "arpeg");
        let number = 1 + self.slurs % 16;
        let place = self.event_at(own, bar);
        let Some((place, event)) = place.and_then(|p| Some((p, self.placed_mut(p)?))) else {
            self.miss("Zeichen ohne Note");
            return;
        };
        let upper = own.attribute("form") != Some("lower");
        match own.name.as_str() {
            "fermata" => event.notations.push("<fermata/>".into()),
            "trill" => event.ornaments.push(format!("<trill-mark/>{near}")),
            "mordent" if own.attribute("form") == Some("upper") => {
                event.ornaments.push(format!("<inverted-mordent/>{near}"));
            }
            "mordent" => event.ornaments.push(format!("<mordent/>{near}")),
            "turn" if upper => event.ornaments.push(format!("<turn/>{near}")),
            "turn" => event.ornaments.push(format!("<inverted-turn/>{near}")),
            "breath" => event.articulations.push("<breath-mark/>".into()),
            "caesura" => event.articulations.push("<caesura/>".into()),
            "arpeg" => {
                let last = event.own.len().max(1) - 1;
                for (k, head) in event.own.iter_mut().enumerate() {
                    head.2.push(match own.attribute("order") {
                        Some("nonarp") if k == 0 => "<non-arpeggiate type=\"bottom\"/>".into(),
                        Some("nonarp") if k == last => "<non-arpeggiate type=\"top\"/>".into(),
                        Some("nonarp") => continue,
                        Some(way @ ("up" | "down")) => {
                            format!("<arpeggiate direction=\"{way}\" number=\"{number}\"/>")
                        }
                        _ => format!("<arpeggiate number=\"{number}\"/>"),
                    });
                }
            }
            "fing" => {
                let text = format!(
                    "<technical><fingering>{}</fingering></technical>",
                    escape(&plain(own))
                );
                if let Some(head) = event.own.get_mut(place.head.unwrap_or(0)) {
                    head.2.push(text);
                }
            }
            "lv" => {
                if let Some(head) = event.own.get_mut(place.head.unwrap_or(0)) {
                    head.2.push("<tied type=\"let-ring\"/>".into());
                }
            }
            _ => {}
        }
    }
}
/// Ob ein Element klein geschrieben ist.
fn cue(node: &Node) -> bool {
    node.attribute("cue") == Some("true")
}
fn blank<'a>(kind: Kind, start: f64) -> Event<'a> {
    Event {
        kind,
        start,
        ticks: 0.,
        value: None,
        heads: Vec::new(),
        clef: String::new(),
        ratio: (1, 1),
        grace: None,
        beam: None,
        split: false,
        staff: None,
        stem: None,
        cue: false,
        strokes: None,
        pair: None,
        notations: Vec::new(),
        articulations: Vec::new(),
        ornaments: Vec::new(),
        own: Vec::new(),
        lyrics: Vec::new(),
    }
}
fn tuplet(node: &Node, depth: usize, (num, base): (usize, usize)) -> String {
    if depth > 0 {
        return format!(
            "<tuplet number=\"2\" type=\"start\"><tuplet-actual><tuplet-number>{num}</tuplet-number>\
             </tuplet-actual><tuplet-normal><tuplet-number>{base}</tuplet-number></tuplet-normal></tuplet>"
        );
    }
    let mut out = "<tuplet type=\"start\"".to_owned();
    if node.attribute("bracket.visible") == Some("false") {
        out.push_str(" bracket=\"no\"");
    }
    if node.attribute("num.visible") == Some("false") {
        out.push_str(" show-number=\"none\"");
    } else if node.attribute("num.format") == Some("ratio") {
        out.push_str(" show-number=\"both\"");
    }
    let side = node
        .attribute("bracket.place")
        .or(node.attribute("num.place"));
    if let Some(side @ ("above" | "below")) = side {
        let _ = write!(out, " placement=\"{side}\"");
    }
    out + "/>"
}
fn syllable(node: &Node, verse: &str) -> String {
    let word = node.attribute("wordpos").unwrap_or("");
    let con = node.attribute("con").unwrap_or("");
    let hyphen = con == "d" || (con.is_empty() && matches!(word, "i" | "m"));
    format!(
        "<lyric number=\"{}\"><syllabic>{}</syllabic><text>{}</text>{}</lyric>",
        escape(verse),
        if hyphen { "begin" } else { "single" },
        escape(&plain(node)),
        if con == "u" { "<extend/>" } else { "" }
    )
}
impl Event<'_> {
    fn artic(&mut self, names: Option<&str>) {
        for name in names.unwrap_or("").split_whitespace() {
            if let Some(own) = ARTICULATIONS.iter().find(|a| a.1 == name) {
                self.articulations.push(format!("<{}/>", own.0));
            }
        }
    }
    /// Zahl der Fähnchen.
    fn flags(&self) -> usize {
        self.value.map_or(0, |v| v.0.saturating_sub(4))
    }
}
/// Balken jedes Einsatzes, eine Ebene je Fähnchen.
fn beams(events: &[Event<'_>]) -> Vec<Vec<&'static str>> {
    let mut all = vec![Vec::new(); events.len()];
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, event) in events.iter().enumerate() {
        if let Some(beam) = event
            .beam
            .filter(|_| event.kind == Kind::Tone && event.grace.is_none() && event.flags() > 0)
        {
            groups.entry(beam).or_default().push(i);
        }
    }
    for own in groups.values().filter(|g| g.len() > 1) {
        for (k, &i) in own.iter().enumerate() {
            for level in 0..events[i].flags() {
                let joins = |a: Option<&usize>, b: Option<&usize>| {
                    let (Some(&a), Some(&b)) = (a, b) else {
                        return false;
                    };
                    let deep = events[a].flags().min(events[b].flags()) > level;
                    deep && (level == 0 || !events[a].split)
                };
                let before = joins(k.checked_sub(1).and_then(|k| own.get(k)), Some(&i));
                let after = joins(Some(&i), own.get(k + 1));
                all[i].push(match (before, after) {
                    (true, true) => "continue",
                    (true, false) => "end",
                    (false, true) => "begin",
                    _ if k > 0 => "backward hook",
                    _ => "forward hook",
                });
            }
        }
    }
    all
}
fn alteration(name: &str) -> i32 {
    match name {
        "ff" => -2,
        "f" | "nf" => -1,
        "s" | "ns" => 1,
        "ss" | "x" => 2,
        _ => 0,
    }
}
/// Klingende Höhe eines Kopfs. Unter einer Oktavierung nennt `oct` die
/// geschriebene Lage, `lifted` sagt, um wie viel der Klang davon abweicht.
fn pitch(head: &Node, percussion: bool, lifted: i32) -> Option<(String, bool)> {
    let loc = number::<i32>(head, "loc").map(|l| 30 + l);
    let step = head.attribute("pname").or(head.attribute("pname.ges"));
    let step = step.and_then(|s| "cdefgab".find(s));
    let sounding = number::<i32>(head, "oct.ges");
    let octave = sounding.or(number::<i32>(head, "oct").map(|o| o + lifted));
    let height = step.zip(octave).map(|(s, o)| o * 7 + s as i32).or(loc)?;
    let name = ["C", "D", "E", "F", "G", "A", "B"][height.rem_euclid(7) as usize];
    let octave = height.div_euclid(7);
    if percussion {
        let text = format!(
            "<unpitched><display-step>{name}</display-step><display-octave>{octave}</display-octave></unpitched>"
        );
        return Some((text, false));
    }
    let child = |name: &str| head.all("accid").find_map(|a| a.attribute(name));
    let sounding = head.attribute("accid.ges").or(child("accid.ges"));
    let alter = sounding
        .or(head.attribute("accid"))
        .or(child("accid"))
        .map_or(0, alteration);
    let alter = if alter == 0 {
        String::new()
    } else {
        format!("<alter>{alter}</alter>")
    };
    let text = format!("<pitch><step>{name}</step>{alter}<octave>{octave}</octave></pitch>");
    Some((text, true))
}
impl Reader<'_> {
    fn attributes(&self, part: usize, bar: usize) -> String {
        let staves: Vec<_> = (0..self.staves.len())
            .filter(|s| self.staves[*s].1 == part)
            .collect();
        let now: Vec<_> = staves.iter().map(|s| &self.states[bar][*s]).collect();
        let before = bar
            .checked_sub(1)
            .map(|b| -> Vec<_> { staves.iter().map(|s| &self.states[b][*s]).collect() });
        let mut out = String::new();
        if bar == 0 {
            let _ = write!(out, "<divisions>{}</divisions>", TickGrid::WHOLE / 4);
        }
        let old = |k: usize| before.as_ref().map(|b| b[k]);
        let all = 0..now.len();
        if all
            .clone()
            .any(|k| old(k).is_none_or(|o| o.key != now[k].key))
        {
            if now.iter().all(|s| s.key == now[0].key) {
                let _ = write!(out, "<key><fifths>{}</fifths></key>", now[0].key);
            } else {
                for (k, own) in now.iter().enumerate() {
                    let _ = write!(
                        out,
                        "<key number=\"{}\"><fifths>{}</fifths></key>",
                        k + 1,
                        own.key
                    );
                }
            }
        }
        if let Some(meter) = now[0]
            .meter
            .as_ref()
            .filter(|m| old(0).is_none_or(|o| o.meter.as_ref() != Some(*m)))
        {
            let sign = meter
                .sign
                .as_ref()
                .map(|s| format!(" symbol=\"{}\"", escape(s)))
                .unwrap_or_default();
            let _ = write!(
                out,
                "<time{sign}><beats>{}</beats><beat-type>{}</beat-type></time>",
                escape(&meter.count),
                meter.unit
            );
        }
        if bar == 0 && now.len() > 1 {
            let _ = write!(out, "<staves>{}</staves>", now.len());
        }
        for k in all.clone() {
            if let Some(clef) = now[k]
                .clef
                .as_ref()
                .filter(|c| old(k).is_none_or(|o| o.clef.as_ref() != Some(*c)))
            {
                let _ = write!(out, "<clef number=\"{}\">{clef}</clef>", k + 1);
            }
        }
        for k in all {
            let lines = |s: &State| s.lines.unwrap_or(5);
            if lines(now[k]) != old(k).map_or(5, lines) {
                let _ = write!(
                    out,
                    "<staff-details number=\"{}\"><staff-lines>{}</staff-lines></staff-details>",
                    k + 1,
                    lines(now[k])
                );
            }
        }
        let trans = now[0].trans;
        if trans != old(0).map_or((0, 0), |o| o.trans) {
            let octaves = trans.0 / 7;
            let _ = write!(
                out,
                "<transpose><diatonic>{}</diatonic><chromatic>{}</chromatic><octave-change>{octaves}</octave-change></transpose>",
                trans.0 % 7,
                trans.1 - 12 * octaves
            );
        }
        for (k, staff) in staves.iter().enumerate() {
            // Eine Wiederholung über mehrere Takte steht im ersten davon.
            let sign = |bar: usize| {
                let own = (0..=bar)
                    .rev()
                    .find_map(|b| Some((bar - b, *self.repeats.get(&(*staff, b))?)));
                own.filter(|(gone, count)| gone < count).map_or(0, |o| o.1)
            };
            let (here, before) = (sign(bar), bar.checked_sub(1).map_or(0, sign));
            if here == before {
                continue;
            }
            let _ = write!(out, "<measure-style number=\"{}\">", k + 1);
            let _ = match here {
                0 => write!(out, "<measure-repeat type=\"stop\"/>"),
                n => write!(
                    out,
                    "<measure-repeat type=\"start\" slashes=\"{n}\">{n}</measure-repeat>"
                ),
            };
            out.push_str("</measure-style>");
        }
        match out.is_empty() {
            true => out,
            false => format!("<attributes>{out}</attributes>"),
        }
    }
    fn layer_text(
        &self,
        out: &mut String,
        events: &[Event<'_>],
        (staff, voice, bar): (usize, usize, usize),
    ) {
        let (_, part, line) = self.staves[staff];
        let percussion = self.states[bar][staff]
            .clef
            .as_ref()
            .is_some_and(|c| c.contains("percussion"));
        let many = self.parts[part].staves.len() > 1;
        let beams = beams(events);
        for (i, event) in events.iter().enumerate() {
            // Gerundete Einsätze statt gerundeter Längen, damit nichts driftet.
            let ticks = match event.ticks.is_nan() {
                true => self.lengths[bar] as usize,
                false => {
                    (event.start + event.ticks).round() as usize - event.start.round() as usize
                }
            };
            if event.kind == Kind::Clef {
                let _ = write!(
                    out,
                    "<attributes><clef number=\"{}\">{}</clef></attributes>",
                    line + 1,
                    event.clef
                );
                continue;
            }
            if event.kind == Kind::Space && voice > 0 {
                let _ = write!(out, "<forward><duration>{ticks}</duration></forward>");
                continue;
            }
            let here = |o: &&Lift<f64>| {
                o.0 == staff && (bar, event.start) >= o.1 && (bar, event.start + 0.5) < o.2
            };
            let lifted = self.octaves.iter().find(here).map_or(0, |o| o.3);
            let shown = event
                .staff
                .filter(|s| self.staves[*s].1 == part)
                .map_or(line, |s| self.staves[s].2);
            for k in 0..event.heads.len().max(1) {
                let head = event.heads.get(k);
                out.push_str(if event.kind == Kind::Space {
                    "<note print-object=\"no\">"
                } else {
                    "<note>"
                });
                match event.grace {
                    Some((_, true)) => out.push_str("<grace steal-time-previous=\"25\"/>"),
                    Some((true, _)) => out.push_str("<grace slash=\"yes\"/>"),
                    Some(_) => out.push_str("<grace/>"),
                    None => {}
                }
                if k > 0 {
                    out.push_str("<chord/>");
                }
                match (head.and_then(|h| pitch(h, percussion, lifted)), event.kind) {
                    (Some((tone, _)), _) => out.push_str(&tone),
                    (_, Kind::Whole) => out.push_str("<rest measure=\"yes\"/>"),
                    _ => out.push_str("<rest/>"),
                }
                if event.grace.is_none() {
                    let _ = write!(out, "<duration>{ticks}</duration>");
                }
                let own = event.own.get(k);
                let (stop, start) = own.map_or((false, false), |o| (o.0, o.1));
                for (wanted, kind) in [(stop, "stop"), (start, "start")] {
                    if wanted {
                        let _ = write!(out, "<tie type=\"{kind}\"/>");
                    }
                }
                let _ = write!(out, "<voice>{}</voice>", 4 * line + voice + 1);
                if let Some((value, dots)) = event.value {
                    let _ = write!(
                        out,
                        "<type{}>{}</type>{}",
                        if event.cue || head.is_some_and(|h| cue(h)) {
                            " size=\"cue\""
                        } else {
                            ""
                        },
                        DURATIONS[value].0,
                        "<dot/>".repeat(dots)
                    );
                }
                let accid = head.and_then(|h| h.child("accid"));
                let round = accid.is_some_and(|a| a.attribute("enclose") == Some("paren"));
                if let Some(own) = accid.filter(|a| round || a.attribute("func") == Some("caution"))
                {
                    let name = SIGNS.iter().find(|s| Some(s.1) == own.attribute("accid"));
                    let round = if round { " parentheses=\"yes\"" } else { "" };
                    if let Some(name) = name {
                        let _ = write!(
                            out,
                            "<accidental cautionary=\"yes\"{round}>{}</accidental>",
                            name.0
                        );
                    }
                }
                let ratio = if event.pair.is_some() {
                    (event.ratio.0 * 2, event.ratio.1)
                } else {
                    event.ratio
                };
                if ratio.0 != ratio.1 && event.grace.is_none() {
                    let _ = write!(
                        out,
                        "<time-modification><actual-notes>{}</actual-notes><normal-notes>{}</normal-notes></time-modification>",
                        ratio.0, ratio.1
                    );
                }
                if let Some(stem) = event.stem.as_ref().filter(|_| k == 0) {
                    let _ = write!(out, "<stem>{}</stem>", escape(stem));
                }
                if let Some(color) = head.and_then(|h| h.attribute("color")) {
                    let _ = write!(
                        out,
                        "<notehead color=\"{}\">normal</notehead>",
                        escape(color)
                    );
                }
                if many {
                    let _ = write!(out, "<staff>{}</staff>", shown + 1);
                }
                for (level, state) in beams[i].iter().enumerate().filter(|_| k == 0) {
                    let _ = write!(out, "<beam number=\"{}\">{state}</beam>", level + 1);
                }
                let mut inner = String::new();
                for (wanted, kind) in [(stop, "stop"), (start, "start")] {
                    if wanted {
                        let _ = write!(inner, "<tied type=\"{kind}\"/>");
                    }
                }
                own.into_iter()
                    .flat_map(|o| &o.2)
                    .for_each(|n| inner.push_str(n));
                if k == 0 {
                    event.notations.iter().for_each(|n| inner.push_str(n));
                    self.signs(&mut inner, event);
                }
                if !inner.is_empty() {
                    let _ = write!(out, "<notations>{inner}</notations>");
                }
                if k == 0 {
                    event.lyrics.iter().for_each(|l| out.push_str(l));
                }
                out.push_str("</note>");
            }
        }
    }
    fn signs(&self, out: &mut String, event: &Event<'_>) {
        let mut ornaments = event.ornaments.concat();
        if let Some((strokes, first)) = event.pair {
            let kind = if first { "start" } else { "stop" };
            let _ = write!(ornaments, "<tremolo type=\"{kind}\">{strokes}</tremolo>");
        } else if let Some(own) = &event.strokes {
            if own == "z" {
                ornaments.push_str("<tremolo type=\"unmeasured\">0</tremolo>");
            } else if let Some(n @ '1'..='4') = own.chars().next() {
                let _ = write!(ornaments, "<tremolo type=\"single\">{n}</tremolo>");
            }
        }
        if !ornaments.is_empty() {
            let _ = write!(out, "<ornaments>{ornaments}</ornaments>");
        }
        let technical = |own: &&String| {
            ARTICULATIONS[9..]
                .iter()
                .any(|a| **own == format!("<{}/>", a.0))
        };
        let (technique, others): (Vec<_>, Vec<_>) = event.articulations.iter().partition(technical);
        for (name, all) in [("technical", technique), ("articulations", others)] {
            if !all.is_empty() {
                let all: String = all.iter().map(|s| s.as_str()).collect();
                let _ = write!(out, "<{name}>{all}</{name}>");
            }
        }
    }
    fn barline(&self, bar: usize, left: bool) -> String {
        let own = &self.bars[bar];
        let side = |name: &str| own.node.attribute(name).filter(|_| !own.blank);
        let mut out = String::new();
        if left {
            if let Some(numbers) = &own.ending {
                let _ = write!(out, "<ending number=\"{numbers}\" type=\"start\"/>");
            }
            let before = bar
                .checked_sub(1)
                .and_then(|b| self.bars[b].node.attribute("right"));
            if matches!(side("left"), Some("rptstart")) || before == Some("rptboth") {
                out.push_str("<repeat direction=\"forward\"/>");
            }
        } else {
            let last = self.bars.get(bar + 1).is_none_or(|b| !b.blank);
            let right = own.node.attribute("right").filter(|_| last).unwrap_or("");
            let style = match right {
                "dbl" => "light-light",
                "end" => "light-heavy",
                "heavy" => "heavy",
                "dblheavy" => "heavy-heavy",
                "dashed" => "dashed",
                "dotted" => "dotted",
                "invis" => "none",
                _ => "",
            };
            if !style.is_empty() {
                let _ = write!(out, "<bar-style>{style}</bar-style>");
            }
            if own.closes {
                let numbers = self.bars[..=bar]
                    .iter()
                    .rev()
                    .find_map(|b| b.ending.as_ref());
                let numbers = numbers.map_or("1", String::as_str);
                let _ = write!(
                    out,
                    "<ending number=\"{numbers}\" type=\"{}\"/>",
                    own.edge.unwrap_or("auto")
                );
            }
            if matches!(right, "rptend" | "rptboth") {
                let times = own.node.attribute("type").and_then(|t| {
                    t.split_whitespace().find_map(|t| {
                        t.strip_prefix("velin-repeat-")
                            .or(t.strip_prefix("mscore-repeat-"))
                    })
                });
                let times = times.and_then(|t| t.parse::<u8>().ok()).unwrap_or(2);
                let _ = write!(out, "<repeat direction=\"backward\" times=\"{times}\"/>");
            }
        }
        match out.is_empty() {
            true => out,
            false => format!(
                "<barline location=\"{}\">{out}</barline>",
                if left { "left" } else { "right" }
            ),
        }
    }
}

/// Alle Elemente eines Namens, gleich wie tief.
fn deep<'a>(node: &'a Node, name: &str, out: &mut Vec<&'a Node>) {
    for child in &node.children {
        if child.name == name {
            out.push(child);
        }
        deep(child, name, out);
    }
}
/// Titel, Beteiligte und Rechte.
fn about(root: &Node, out: &mut String) {
    let find = |name: &str| {
        let mut all = Vec::new();
        root.child("meiHead")
            .into_iter()
            .for_each(|h| deep(h, name, &mut all));
        all
    };
    let titles = find("titleStmt")
        .into_iter()
        .next()
        .map(|t| t.all("title").collect::<Vec<_>>());
    let titles = titles.unwrap_or_default();
    let below = |t: &&&Node| matches!(t.attribute("type"), Some("subordinate" | "subtitle"));
    let title = titles
        .iter()
        .find(|t| !below(t))
        .map(|t| plain(t))
        .unwrap_or_default();
    let _ = write!(
        out,
        "<work><work-title>{}</work-title></work><identification>",
        escape(&title)
    );
    let people = find("persName");
    for role in ["composer", "lyricist"] {
        let own = people
            .iter()
            .find(|p| p.attribute("role") == Some(role))
            .copied();
        if let Some(own) = own.or(find(role).into_iter().next()) {
            let _ = write!(
                out,
                "<creator type=\"{role}\">{}</creator>",
                escape(&plain(own))
            );
        }
    }
    if let Some(own) = find("availability")
        .first()
        .map(|a| plain(a))
        .filter(|a| !a.is_empty())
    {
        let _ = write!(out, "<rights>{}</rights>", escape(&own));
    }
    out.push_str("</identification>");
    if let Some(own) = titles.iter().find(below) {
        let _ = write!(
            out,
            "<credit page=\"1\"><credit-type>subtitle</credit-type><credit-words>{}</credit-words></credit>",
            escape(&plain(own))
        );
    }
}

pub(in super::super) fn import(root: &Node, take: musicxml::Take) -> Result<(Editor, Vec<String>)> {
    let mut scores = Vec::new();
    root.child("music")
        .into_iter()
        .for_each(|m| deep(m, "score", &mut scores));
    let score = *scores
        .first()
        .ok_or("Die MEI-Datei enthält keine Partitur.")?;
    let head = score
        .child("scoreDef")
        .ok_or("Der MEI-Datei fehlt die Besetzung.")?;
    let mut list = Vec::new();
    parts(head, &mut list);
    if list.is_empty() {
        return Err("Der MEI-Datei fehlt die Besetzung.".into());
    }
    let mut reader = Reader {
        staves: Vec::new(),
        parts: list,
        bars: Vec::new(),
        states: Vec::new(),
        layers: BTreeMap::new(),
        repeats: HashMap::new(),
        octaves: Vec::new(),
        ids: HashMap::new(),
        lengths: Vec::new(),
        report: BTreeMap::new(),
        beams: 0,
        slurs: 0,
    };
    for (p, part) in reader.parts.iter().enumerate() {
        let own = part
            .staves
            .iter()
            .enumerate()
            .map(|(k, n)| (n.clone(), p, k));
        reader.staves.extend(own);
    }
    if scores.len() > 1 {
        reader
            .report
            .insert("Weitere Sätze der MEI-Datei".into(), scores.len() - 1);
    }
    reader.collect(score, &mut (Vec::new(), None));
    if reader.bars.is_empty() || reader.bars.len() > MAX_BARS {
        let count = reader.bars.len();
        return Err(format!("Die Datei hat {count} Takte, möglich sind 1 bis {MAX_BARS}.").into());
    }
    let mut now = vec![State::default(); reader.staves.len()];
    for bar in 0..reader.bars.len() {
        for change in &reader.bars[bar].changes {
            for (state, staff) in now.iter_mut().zip(&reader.staves) {
                if change.staff.as_ref().is_none_or(|n| *n == staff.0) {
                    state.take(change);
                }
            }
        }
        reader.states.push(now.clone());
        let node = reader.bars[bar].node;
        let blank_bar = reader.bars[bar].blank;
        for own in node.all("staff").filter(|_| !blank_bar) {
            let Some(staff) = reader
                .staves
                .iter()
                .position(|s| Some(s.0.as_str()) == own.attribute("n"))
            else {
                reader.miss("Zeilen ohne Angabe in der Besetzung");
                continue;
            };
            let mut layers = Vec::new();
            for (k, layer) in own.all("layer").enumerate() {
                if k == Lane::VOICES {
                    reader.miss("Stimmen über die vierte hinaus");
                    break;
                }
                layers.push(reader.layer(layer, (staff, bar, k)));
            }
            reader.layers.insert((bar, staff), layers);
        }
        let own = reader
            .layers
            .range((bar, 0)..(bar + 1, 0))
            .flat_map(|l| l.1)
            .flatten();
        let filled = own
            .filter(|e| !e.ticks.is_nan())
            .map(|e| e.start + e.ticks)
            .fold(0., f64::max);
        let meter = now[0].meter.as_ref().map(Meter::ticks);
        // Ein unvollständiger Takt nennt sich selbst so.
        let free = node.attribute("metcon") == Some("false");
        let length = match meter.filter(|m| *m > 0.) {
            Some(whole) if !(free && filled > 0.) => whole,
            _ if filled > 0. => filled.round(),
            _ => WHOLE,
        };
        reader.lengths.push(length);
    }
    let controls = reader.controls();
    let mut text = String::from("<score-partwise version=\"4.0\">");
    about(root, &mut text);
    text.push_str("<part-list>");
    for (p, part) in reader.parts.iter().enumerate() {
        let _ = write!(
            text,
            "<score-part id=\"P{0}\"><part-name>{1}</part-name><part-abbreviation>{2}</part-abbreviation></score-part>",
            p + 1,
            escape(&part.name),
            escape(&part.short)
        );
    }
    text.push_str("</part-list>");
    // Trägt kein Takt eine Nummer, sagt eine fehlende nichts aus.
    let numbered = reader.bars.iter().any(|b| b.node.attribute("n").is_some());
    for p in 0..reader.parts.len() {
        let _ = write!(text, "<part id=\"P{}\">", p + 1);
        for bar in 0..reader.bars.len() {
            let own = &reader.bars[bar];
            let number = own.node.attribute("n");
            let implicit = !own.blank && (number == Some("0") || (number.is_none() && numbered));
            let implicit = if implicit { " implicit=\"yes\"" } else { "" };
            let _ = write!(text, "<measure number=\"{}\"{implicit}>", bar + 1);
            if let Some(kind) = own.page.filter(|_| p == 0) {
                let _ = write!(text, "<print new-{kind}=\"yes\"/>");
            }
            text.push_str(&reader.barline(bar, true));
            text.push_str(&reader.attributes(p, bar));
            for (_, _, own) in controls.get(&(bar, p)).into_iter().flatten() {
                text.push_str(own);
            }
            let mut moved = 0;
            for (staff, _) in reader.staves.iter().enumerate().filter(|s| s.1.1 == p) {
                let none = Vec::new();
                let layers = reader.layers.get(&(bar, staff)).unwrap_or(&none);
                let filled = layers.iter().filter(|l| !l.is_empty()).count();
                let empty = [blank(Kind::Whole, 0.)];
                let lead = std::iter::once((0, &empty[..])).filter(|_| filled == 0);
                let own = layers
                    .iter()
                    .enumerate()
                    .filter(|l| !l.1.is_empty())
                    .map(|(k, l)| (k, &l[..]));
                for (voice, events) in lead.chain(own) {
                    if moved > 0 {
                        let _ = write!(text, "<backup><duration>{moved}</duration></backup>");
                    }
                    let whole = events.iter().any(|e| e.ticks.is_nan()) || filled == 0;
                    let last = events.iter().map(|e| e.start + e.ticks).fold(0., f64::max);
                    moved = if whole {
                        reader.lengths[bar] as usize
                    } else {
                        last.round() as usize
                    };
                    if filled == 0 {
                        let mut own = blank(Kind::Whole, 0.);
                        own.ticks = f64::NAN;
                        reader.layer_text(&mut text, &[own], (staff, voice, bar));
                    } else {
                        reader.layer_text(&mut text, events, (staff, voice, bar));
                    }
                }
            }
            text.push_str(&reader.barline(bar, false));
            text.push_str("</measure>");
        }
        text.push_str("</part>");
    }
    text.push_str("</score-partwise>");
    let (editor, mut report) = musicxml::import_with(&velin_format::xml::parse(&text)?, take)?;
    report.extend(reader.report.iter().map(|(what, n)| format!("{what}: {n}")));
    Ok((editor, report))
}
