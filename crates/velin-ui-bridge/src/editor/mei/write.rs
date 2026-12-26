//! Schreibt MEI Basic 5.1 aus dem Baum, den der Export nach MusicXML liefert.
use super::*;
use std::fmt::Write;

/// Ein Einsatz einer Stimme: Köpfe, eine Pause oder eine Lücke ohne Knoten.
struct Event<'a> {
    id: String,
    start: usize,
    ticks: usize,
    notes: Vec<&'a Node>,
    /// Zeile der Datei, auf der er steht, wenn nicht auf der eigenen.
    moved: Option<usize>,
}
impl Event<'_> {
    fn first(&self) -> Option<&Node> {
        self.notes.first().copied()
    }
    fn grace(&self) -> Option<&Node> {
        self.first()?.child("grace")
    }
    fn sounds(&self) -> bool {
        self.first().is_some_and(|n| n.child("rest").is_none())
    }
    /// Kennung eines Kopfs, bei einzelnen Noten die des Einsatzes.
    fn head(&self, k: usize) -> String {
        match self.notes.len() {
            1 => self.id.clone(),
            _ => format!("{}h{}", self.id, k + 1),
        }
    }
    fn notations<'s>(&'s self, name: &'s str) -> impl Iterator<Item = &'s Node> {
        let own = self.notes.iter().flat_map(|n| n.all("notations"));
        own.flat_map(move |n| n.all(name))
    }
}
#[derive(Default)]
struct Bar<'a> {
    /// Umbruch, Klammer und Angaben vor dem Takt.
    page: Option<&'static str>,
    ending: Option<String>,
    closes: bool,
    /// Ob die Klammer hier offen bleibt.
    loose: bool,
    left: Option<&'static str>,
    right: Option<&'static str>,
    times: Option<String>,
    number: String,
    /// Zählt nicht mit, wie ein Auftakt.
    free: bool,
    length: usize,
    meter: Option<Meter>,
    defs: Vec<(usize, String)>,
    /// Je Zeile die Stimmen, der neue Schlüssel und wiederholte Takte.
    layers: BTreeMap<(usize, usize), Vec<Event<'a>>>,
    clefs: HashMap<usize, String>,
    again: HashMap<usize, usize>,
    controls: Vec<String>,
}
#[derive(Clone, PartialEq)]
struct Meter {
    count: String,
    unit: usize,
    sign: &'static str,
    ticks: usize,
}
impl Meter {
    fn read(node: &Node) -> Option<Self> {
        let count = node.value("beats")?.to_owned();
        let unit = node.number::<usize>("beat-type").filter(|u| *u > 0)?;
        let beats: usize = count
            .split('+')
            .filter_map(|n| n.parse::<usize>().ok())
            .sum();
        let sign = match (node.attribute("symbol"), node.attribute("print-object")) {
            (Some("common"), _) => " meter.sym=\"common\"",
            (Some("cut"), _) => " meter.sym=\"cut\"",
            _ => "",
        };
        Some(Self {
            count,
            unit,
            sign,
            ticks: beats * TickGrid::WHOLE / unit,
        })
    }
    fn text(&self) -> String {
        format!(
            " meter.count=\"{}\" meter.unit=\"{}\"{}",
            self.count, self.unit, self.sign
        )
    }
}
/// Beginn einer Linie, die auf ihr Ende wartet.
struct Open {
    bar: usize,
    at: usize,
    /// Element mit allen Angaben außer dem Ende, und sein Inhalt.
    tag: String,
    body: String,
}
fn beat(at: usize, unit: usize) -> String {
    let own = 1. + at as f64 * unit as f64 / TickGrid::WHOLE as f64;
    let text = format!("{own:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}
fn control(tag: &str, body: &str) -> String {
    let name = tag.split(' ').next().unwrap_or(tag);
    match body {
        "" => format!("<{tag}/>"),
        _ => format!("<{tag}>{body}</{name}>"),
    }
}
fn number(node: &Node) -> &str {
    node.attribute("number").unwrap_or("1")
}
/// Vorzeichen in MEI zu einer Änderung in Halbtönen.
/// Angabe für eine Stichnote.
fn small(node: &Node) -> &'static str {
    let size = node.child("type").and_then(|t| t.attribute("size"));
    match size == Some("cue") {
        true => " cue=\"true\"",
        false => "",
    }
}
fn accidental(alter: i32, sounding: bool) -> &'static str {
    match alter {
        -2 => "ff",
        -1 => "f",
        1 => "s",
        2 if sounding => "ss",
        2 => "x",
        _ => "n",
    }
}
/// Vorzeichnung in Quinten. Freie Vorzeichnungen kennt MEI Basic nicht, dort
/// stehen die Vorzeichen an den Noten.
fn signature(fifths: i32) -> String {
    match fifths {
        0 => "0".into(),
        n => format!("{}{}", n.abs(), if n < 0 { 'f' } else { 's' }),
    }
}
/// Änderung eines Stammtons durch die Vorzeichnung.
fn implied(fifths: i32, step: &str) -> i32 {
    let at = "FCGDAEB".find(step).unwrap_or(0) as i32;
    match fifths {
        n if n > at => 1,
        n if -n > 6 - at => -1,
        _ => 0,
    }
}
fn duration(node: &Node) -> Option<String> {
    let kind = node.value("type")?;
    let own = DURATIONS.iter().find(|d| d.0 == kind)?.1;
    let dots = node.all("dot").count();
    Some(match dots {
        0 => format!(" dur=\"{own}\""),
        n => format!(" dur=\"{own}\" dots=\"{n}\""),
    })
}
fn clef(node: &Node) -> String {
    let own = node
        .value("clef-octave-change")
        .and_then(|n| n.parse().ok())
        .unwrap_or(0_i32);
    let line = node
        .value("line")
        .map(|l| format!(" line=\"{l}\""))
        .unwrap_or_default();
    let shape = match node.value("sign") {
        Some("percussion") => "perc",
        Some("TAB") => "TAB",
        Some("F") => "F",
        Some("C") => "C",
        _ => "G",
    };
    let shift = match own {
        0 => String::new(),
        n => format!(
            " dis=\"{}\" dis.place=\"{}\"",
            1 + 7 * n.abs(),
            if n > 0 { "above" } else { "below" }
        ),
    };
    format!("<clef shape=\"{shape}\"{line}{shift}/>")
}
fn transposition(node: &Node) -> String {
    let own = |name| node.number::<i32>(name).unwrap_or(0);
    let octaves = own("octave-change");
    let (steps, half) = (
        own("diatonic") + 7 * octaves,
        own("chromatic") + 12 * octaves,
    );
    format!(" trans.diat=\"{steps}\" trans.semi=\"{half}\"")
}
/// Text einer Angabe, einmal ausgezeichnet und einmal schlicht, dazu der
/// Schnitt seines ersten Stücks. MuseScore 4.7.8 hängt an einer Auszeichnung
/// in `dir` und `dynam`, dort steht der Schnitt darum im Typ.
fn words(node: &Node) -> (String, String, &'static str) {
    let (mut rich, mut plain, mut kind) = (String::new(), String::new(), "");
    for own in node.all("direction-type").flat_map(|t| &t.children) {
        if own.name == "symbol" {
            if let Some(symbol) = rich::from_smufl(own.text()) {
                rich.push(symbol.glyph);
                plain.push(symbol.glyph);
            }
            continue;
        }
        if own.name != "words" {
            continue;
        }
        let mut look = String::new();
        for (name, target) in [("font-style", "fontstyle"), ("font-weight", "fontweight")] {
            if let Some(value) = own.attribute(name) {
                let _ = write!(look, " {target}=\"{}\"", escape(value));
            }
        }
        let lines: Vec<_> = own.raw().split('\n').map(escape).collect();
        let body = lines.join("<lb/>");
        if plain.is_empty() {
            let bold = own.attribute("font-weight") == Some("bold");
            kind = match (own.attribute("font-style"), bold) {
                (Some("italic"), true) => "velin-bold-italic",
                (Some("italic"), _) => "velin-italic",
                (_, true) => "velin-bold",
                (Some(_), _) => "velin-normal",
                _ => "",
            };
        }
        plain.push_str(&body);
        match look.as_str() {
            "" => rich.push_str(&body),
            _ => {
                let _ = write!(rich, "<rend{look}>{body}</rend>");
            }
        }
    }
    (rich, plain, kind)
}
/// Akkordsymbol, Stufe oder Funktion als Text in internationaler Schreibweise.
fn harmony(node: &Node) -> String {
    let kind = node.child("kind");
    let suffix = kind.and_then(|k| k.attribute("text")).unwrap_or("");
    let tone = |own: &Node, name: &str| {
        let step = own.value(&format!("{name}-step")).unwrap_or("");
        let sign = match own.number::<i32>(&format!("{name}-alter")) {
            Some(n) if n < 0 => "b".repeat(n.unsigned_abs() as usize),
            Some(n) => "#".repeat(n as usize),
            None => String::new(),
        };
        format!("{step}{sign}")
    };
    if let Some(own) = node.child("numeral").and_then(|n| n.child("numeral-root")) {
        return format!("{}{suffix}", own.attribute("text").unwrap_or(own.text()));
    }
    if let Some(own) = node.value("function") {
        return own.to_owned();
    }
    let root = node
        .child("root")
        .filter(|_| kind.is_none_or(|k| k.text() != "none"));
    let root = root.map(|r| tone(r, "root")).unwrap_or_default();
    let bass = node.child("bass").map(|b| format!("/{}", tone(b, "bass")));
    format!("{root}{suffix}{}", bass.unwrap_or_default())
}

struct Writer<'a> {
    bars: Vec<Bar<'a>>,
    /// Vorzeichnung je Zeile und Takt.
    keys: Vec<BTreeMap<usize, i32>>,
    percussion: Vec<bool>,
    /// Oktavierungen: Zeile, Beginn und Ende als Takt und Zeit, Versatz.
    octaves: Vec<Lift<usize>>,
}
impl<'a> Writer<'a> {
    /// Oktaven zwischen geschriebener und klingender Lage.
    fn lifted(&self, staff: usize, bar: usize, at: usize) -> i32 {
        let own = self
            .octaves
            .iter()
            .find(|o| o.0 == staff && (o.1..o.2).contains(&(bar, at)));
        own.map_or(0, |o| o.3)
    }
    /// Setzt Oktavierungen an ihre erste und letzte Note.
    fn octave_lines(&mut self) {
        for (staff, from, to, by) in self.octaves.clone() {
            let mut inside = Vec::new();
            for bar in from.0..=to.0 {
                for (_, events) in self.bars[bar].layers.range((staff, 0)..(staff + 1, 0)) {
                    let own = events.iter().filter(|e| e.grace().is_none());
                    let own = own.filter(|e| (from..to).contains(&(bar, e.start)));
                    inside.extend(own.map(|e| (bar, e.start, e.id.clone())));
                }
            }
            inside.sort_by_key(|e| (e.0, e.1));
            let (Some(first), Some(last)) = (inside.first(), inside.last()) else {
                continue;
            };
            let tag = format!(
                "octave dis=\"{}\" dis.place=\"{}\" staff=\"{}\" startid=\"#{}\" endid=\"#{}\"",
                1 + 7 * by.abs(),
                if by > 0 { "above" } else { "below" },
                staff + 1,
                first.2,
                last.2
            );
            self.bars[from.0].controls.push(control(&tag, ""));
        }
    }
    fn unit(&self, bar: usize) -> usize {
        let own = self.bars[..=bar]
            .iter()
            .rev()
            .find_map(|b| b.meter.as_ref());
        own.map_or(4, |m| m.unit)
    }
    /// Beendet eine Linie und setzt sie in ihren ersten Takt.
    fn close(&mut self, open: Open, bar: usize, at: usize) {
        let end = format!(
            "{} tstamp=\"{}\" tstamp2=\"{}m+{}\"",
            open.tag,
            beat(open.at, self.unit(open.bar)),
            bar - open.bar.min(bar),
            beat(at, self.unit(bar))
        );
        self.bars[open.bar].controls.push(control(&end, &open.body));
    }
    fn point(&mut self, bar: usize, at: usize, tag: &str, body: &str) {
        let tag = format!("{tag} tstamp=\"{}\"", beat(at, self.unit(bar)));
        self.bars[bar].controls.push(control(&tag, body));
    }
    /// Liest einen Teil; `base` ist die Nummer seiner ersten Zeile ab null.
    fn part(&mut self, part: &'a Node, (base, last): (usize, usize)) {
        let mut lines: HashMap<String, Open> = HashMap::new();
        let mut ties = (Vec::new(), Vec::new());
        // Bögen: absolute Zeit, Beginn, Nummer, Takt, Kennung.
        let mut slurs = Vec::new();
        let mut glides = Vec::new();
        let mut time = 0;
        for (b, measure) in part.all("measure").enumerate() {
            let (mut now, mut longest) = (0_usize, 0);
            let mut voices: Vec<(usize, usize)> = Vec::new();
            for node in &measure.children {
                let length = node.number::<usize>("duration").unwrap_or(0);
                match node.name.as_str() {
                    "backup" => now = now.saturating_sub(length),
                    "forward" => now += length,
                    "attributes" => self.attributes(node, b, (base, last)),
                    "print" if base == 0 => {
                        self.bars[b].page = match node.attribute("new-page") {
                            Some("yes") => Some("<pb/>"),
                            _ => Some("<sb/>"),
                        };
                    }
                    "barline" if base == 0 => self.barline(node, b),
                    "direction" => self.direction(node, (b, now, base), &mut lines),
                    "harmony" => {
                        let at = now + node.number::<usize>("offset").unwrap_or(0);
                        let below = node.attribute("placement") == Some("below");
                        let place = if below { " place=\"below\"" } else { "" };
                        let staff = node.number::<usize>("staff").unwrap_or(1);
                        let tag = format!("harm{place} staff=\"{}\"", base + staff);
                        self.point(b, at, &tag, &escape(&harmony(node)));
                    }
                    "note" => {
                        let voice = node.number::<usize>("voice").unwrap_or(1).max(1) - 1;
                        let key = (base + voice / 4, voice % 4);
                        let list = self.bars[b].layers.entry(key).or_default();
                        if node.child("chord").is_some()
                            && let Some(last) = list.last_mut()
                        {
                            last.notes.push(node);
                            continue;
                        }
                        let shown = node.number::<usize>("staff").unwrap_or(1) + base;
                        let length = if node.child("grace").is_some() {
                            0
                        } else {
                            length
                        };
                        list.push(Event {
                            id: format!(
                                "n{}s{}v{}e{}",
                                b + 1,
                                key.0 + 1,
                                key.1 + 1,
                                list.len() + 1
                            ),
                            start: now,
                            ticks: length,
                            notes: vec![node],
                            moved: (shown != key.0 + 1).then_some(shown),
                        });
                        voices.push(key);
                        now += length;
                    }
                    _ => {}
                }
                longest = longest.max(now);
            }
            let mut found = Vec::new();
            for key in voices.iter().collect::<std::collections::BTreeSet<_>>() {
                for event in &self.bars[b].layers[key] {
                    let start = time + event.start;
                    for (k, head) in event.notes.iter().enumerate() {
                        let tone = head.child("pitch").or(head.child("unpitched"));
                        let tone: Vec<_> = tone
                            .into_iter()
                            .flat_map(|p| p.children.iter().map(Node::text))
                            .collect();
                        for tie in head.all("tie") {
                            let own = (tone.join(" "), event.head(k), b);
                            match tie.attribute("type") {
                                Some("start") => ties.0.push((start + event.ticks, own)),
                                _ => ties.1.push((start, own)),
                            }
                        }
                        for name in ["glissando", "slide"] {
                            for own in head.all("notations").flat_map(|n| n.all(name)) {
                                let starts = own.attribute("type") == Some("start");
                                let number = format!("{name}{}", number(own));
                                glides.push((start, starts, number, b, event.head(k)));
                            }
                        }
                    }
                    for slur in event.notations("slur") {
                        let starts = slur.attribute("type") == Some("start");
                        slurs.push((start, starts, number(slur).to_owned(), b, event.id.clone()));
                    }
                    attached(event, &mut found);
                }
            }
            self.bars[b].controls.append(&mut found);
            self.bars[b].length = self.bars[b].length.max(longest);
            time += longest;
        }
        for (end, (tone, id, bar)) in ties.0 {
            let own = ties.1.iter().find(|t| t.0 == end && t.1.0 == tone);
            if let Some((_, (_, to, _))) = own {
                let tag = format!("tie startid=\"#{id}\" endid=\"#{to}\"");
                self.bars[bar].controls.push(control(&tag, ""));
            }
        }
        for (mut all, name) in [(slurs, "slur"), (glides, "gliss")] {
            all.sort_by_key(|s| (s.0, s.1));
            let mut open: HashMap<String, (usize, String)> = HashMap::new();
            for (_, starts, number, bar, id) in all {
                if starts {
                    open.insert(number, (bar, id));
                } else if let Some((bar, from)) = open.remove(&number) {
                    let straight = number.starts_with("slide");
                    let form = if straight { " lform=\"solid\"" } else { "" };
                    let tag = format!("{name}{form} startid=\"#{from}\" endid=\"#{id}\"");
                    self.bars[bar].controls.push(control(&tag, ""));
                }
            }
        }
    }
    fn attributes(&mut self, node: &Node, b: usize, (base, last): (usize, usize)) {
        let staves = |own: &Node| -> std::ops::Range<usize> {
            match own
                .attribute("number")
                .and_then(|n| n.parse::<usize>().ok())
            {
                Some(n) => base + n - 1..base + n,
                None => base..last,
            }
        };
        if let Some(time) = node.child("time").filter(|_| base == 0) {
            self.bars[b].meter = Meter::read(time);
        }
        for own in node.all("key") {
            let fifths = own.number::<i32>("fifths").unwrap_or(0);
            for staff in staves(own) {
                self.keys[staff].insert(b, fifths);
                let text = format!(" keysig=\"{}\"", signature(fifths));
                self.bars[b].defs.push((staff, text));
            }
        }
        for own in node.all("clef") {
            let staff = staves(own).start;
            self.bars[b].clefs.insert(staff, clef(own));
            self.percussion[staff] = own.value("sign") == Some("percussion");
        }
        if let Some(own) = node.child("transpose") {
            for staff in base..last {
                self.bars[b].defs.push((staff, transposition(own)));
            }
        }
        for own in node.all("staff-details") {
            if let Some(lines) = own.value("staff-lines") {
                let text = format!(" lines=\"{lines}\"");
                self.bars[b].defs.push((staves(own).start, text));
            }
        }
        for own in node.all("measure-style") {
            if let Some(sign) = own.child("measure-repeat") {
                let count = match sign.attribute("type") {
                    Some("stop") => 0,
                    _ => sign.text().parse().unwrap_or(1),
                };
                self.bars[b].again.insert(staves(own).start, count);
            }
        }
    }
    fn barline(&mut self, node: &Node, b: usize) {
        let left = node.attribute("location") == Some("left");
        let own = &mut self.bars[b];
        if let Some(ending) = node.child("ending") {
            if ending.attribute("type") == Some("start") {
                own.ending = Some(number(ending).to_owned());
            } else {
                own.closes = true;
                own.loose = ending.attribute("type") == Some("discontinue");
            }
        }
        let repeat = node.child("repeat");
        if left {
            own.left = repeat.map(|_| "rptstart");
            return;
        }
        own.times = repeat
            .and_then(|r| r.attribute("times"))
            .filter(|t| *t != "2")
            .map(str::to_owned);
        own.right = match (repeat, node.value("bar-style")) {
            (Some(_), _) => Some("rptend"),
            (_, Some("light-light")) => Some("dbl"),
            (_, Some("light-heavy")) => Some("end"),
            (_, Some("heavy")) => Some("heavy"),
            (_, Some("heavy-heavy")) => Some("dblheavy"),
            // Einen umgekehrten Schlussstrich kennt MEI nicht.
            (_, Some("heavy-light")) => Some("dbl"),
            (_, Some("dashed")) => Some("dashed"),
            (_, Some("dotted")) => Some("dotted"),
            (_, Some("none")) => Some("invis"),
            _ => None,
        };
    }
    fn direction(
        &mut self,
        node: &Node,
        (b, now, base): (usize, usize, usize),
        lines: &mut HashMap<String, Open>,
    ) {
        let at = now + node.number::<usize>("offset").unwrap_or(0);
        let below = node.attribute("placement") == Some("below");
        let staff = base + node.number::<usize>("staff").unwrap_or(1);
        let place = format!(
            " place=\"{}\" staff=\"{staff}\"",
            if below { "below" } else { "above" }
        );
        let sound = |name: &str| node.child("sound").and_then(|s| s.attribute(name));
        let types: Vec<_> = node
            .all("direction-type")
            .flat_map(|t| &t.children)
            .collect();
        let (rich, text, look) = words(node);
        let look = match look {
            "" => String::new(),
            look => format!(" type=\"{look}\""),
        };
        for own in &types {
            let kind = own.attribute("type").unwrap_or("");
            let key = format!("{}{}", own.name, number(own));
            let mut open = |tag: String, body: &str| {
                lines.insert(
                    key.clone(),
                    Open {
                        bar: b,
                        at,
                        tag,
                        body: body.to_owned(),
                    },
                );
            };
            match own.name.as_str() {
                "dynamics" => {
                    for name in &own.children {
                        let name = if name.name == "other-dynamics" {
                            name.text()
                        } else {
                            &name.name
                        };
                        self.point(b, at, &format!("dynam{place}"), &escape(name));
                    }
                }
                "octave-shift" if kind == "stop" => {
                    if let Some(line) = lines.remove(&key) {
                        let by = line.tag.parse().unwrap_or(1);
                        self.octaves
                            .push((staff - 1, (line.bar, line.at), (b, at), by));
                    }
                }
                "wedge" if kind == "stop" => {
                    if let Some(mut line) = lines.remove(&key) {
                        if own.attribute("niente") == Some("yes") {
                            line.tag.push_str(" niente=\"true\"");
                        }
                        self.close(line, b, at);
                    }
                }
                "wedge" => {
                    let form = if kind == "crescendo" { "cres" } else { "dim" };
                    let circle = own.attribute("niente") == Some("yes");
                    let circle = if circle { " niente=\"true\"" } else { "" };
                    open(format!("hairpin form=\"{form}\"{circle}{place}"), "");
                }
                "octave-shift" => {
                    let size = own
                        .attribute("size")
                        .and_then(|s| s.parse::<i32>().ok())
                        .unwrap_or(8);
                    let by = (size / 7).max(1) * if kind == "down" { 1 } else { -1 };
                    open(by.to_string(), "");
                }
                "dashes" if kind == "stop" => {
                    if let Some(mut line) = lines.remove(&key) {
                        if let Some(goal) = sound("tempo") {
                            let _ = write!(line.tag, " type=\"velin-goal-{goal}\"");
                        }
                        self.close(line, b, at);
                    }
                }
                "dashes" if below => {
                    open(format!("dynam extender=\"true\"{look}{place}"), &text);
                }
                "dashes" => open(format!("tempo extender=\"true\"{place}"), &rich),
                "pedal" => {
                    let dir = match kind {
                        "start" => "down",
                        "change" => "bounce",
                        _ => "up",
                    };
                    let form = match (own.attribute("line"), kind) {
                        (_, "stop") => "",
                        (Some("no"), _) => " form=\"pedstar\"",
                        _ if own.attribute("sign") == Some("no") => " form=\"line\"",
                        _ => "",
                    };
                    let tag = format!("pedal dir=\"{dir}\"{form}{place}");
                    self.point(b, at, &tag, "");
                }
                "rehearsal" => self.point(b, at, &format!("reh{place}"), &escape(own.text())),
                "segno" | "coda" => {
                    self.point(
                        b,
                        at,
                        &format!("repeatMark func=\"{}\"{place}", own.name),
                        "",
                    );
                }
                "metronome" => {
                    let unit = own.value("beat-unit").unwrap_or("quarter");
                    let unit = DURATIONS.iter().find(|d| d.0 == unit).map_or("4", |d| d.1);
                    let dots = own.all("beat-unit-dot").count();
                    let rate = escape(own.value("per-minute").unwrap_or(""));
                    let glyph = GLYPHS
                        .iter()
                        .find(|g| g.1 == unit)
                        .map_or('\u{eca5}', |g| g.0);
                    let speed = sound("tempo").unwrap_or(&rate);
                    let mut tag = format!("tempo{place} mm=\"{rate}\" mm.unit=\"{unit}\"");
                    if dots > 0 {
                        let _ = write!(tag, " mm.dots=\"{dots}\"");
                    }
                    let _ = write!(tag, " midi.bpm=\"{}\"", escape(speed));
                    let dots = "\u{ecb7}".repeat(dots);
                    let body = format!("<rend glyph.auth=\"smufl\">{glyph}{dots}</rend> = {rate}");
                    self.point(b, at, &tag, &body);
                }
                "other-direction" => {
                    if let Some(tempo) = sound("tempo") {
                        let tag = format!(
                            "tempo{place} type=\"velin-hidden\" label=\"{}\" midi.bpm=\"{}\"",
                            escape(own.text()),
                            escape(tempo)
                        );
                        self.point(b, at, &tag, "");
                    }
                }
                _ => {}
            }
        }
        if text.is_empty() || types.iter().any(|t| t.name == "dashes") {
            return;
        }
        let jump = |func: &str, name: &str| {
            let name = match name {
                "" | "1" | "yes" => String::new(),
                name => format!(" label=\"{}\"", escape(name)),
            };
            format!("repeatMark func=\"{func}\"{name}{place}")
        };
        // Die vollen Namen wie `dalSegnoAlCoda` bringen MuseScore 4.7.8 zum
        // Stehen, darum steht das Ende eines Sprungs in seinem Text.
        let tag = if let Some(tempo) = sound("tempo") {
            format!("tempo{place} midi.bpm=\"{}\"", escape(tempo))
        } else if sound("fine").is_some() {
            jump("fine", "")
        } else if sound("dacapo").is_some() {
            jump("daCapo", "")
        } else if let Some(name) = sound("dalsegno") {
            jump("dalSegno", name)
        } else if let Some(name) = sound("segno") {
            jump("segno", name)
        } else if sound("tocoda").is_some() {
            // MEI Basic kennt die Coda selbst, aber nicht den Sprung dorthin.
            format!("dir type=\"tocoda\"{place}")
        } else {
            format!("dir{look}{place}")
        };
        let body = if tag.starts_with("tempo") {
            &rich
        } else {
            &text
        };
        self.point(b, at, &tag, body);
    }
}
/// Zeichen, die in MEI neben der Zeile stehen und auf den Einsatz zeigen.
fn attached(event: &Event<'_>, out: &mut Vec<String>) {
    let at = format!("startid=\"#{}\"", event.id);
    let mut add = |tag: String| out.push(control(&format!("{tag} {at}"), ""));
    if event.notations("fermata").next().is_some() {
        add("fermata".into());
    }
    if let Some(own) = event.notations("arpeggiate").next() {
        add(match own.attribute("direction") {
            Some(way) => format!("arpeg order=\"{way}\""),
            None => "arpeg".into(),
        });
    }
    if event.notations("non-arpeggiate").next().is_some() {
        add("arpeg order=\"nonarp\"".into());
    }
    for group in event.notations("ornaments") {
        for (k, own) in group.children.iter().enumerate() {
            let near = group
                .children
                .get(k + 1)
                .filter(|n| n.name == "accidental-mark");
            let below = matches!(own.name.as_str(), "mordent" | "inverted-turn");
            let near = near.and_then(|n| SIGNS.iter().find(|s| s.0 == n.text()));
            let near = near.map(|s| {
                let side = if below { "accidlower" } else { "accidupper" };
                format!(" {side}=\"{}\"", s.1)
            });
            let name = match own.name.as_str() {
                "trill-mark" => "trill",
                "mordent" => "mordent form=\"lower\"",
                "inverted-mordent" => "mordent form=\"upper\"",
                "turn" => "turn form=\"upper\"",
                "inverted-turn" => "turn form=\"lower\"",
                _ => continue,
            };
            add(format!("{name}{}", near.unwrap_or_default()));
        }
    }
    for group in event.notations("articulations") {
        for own in &group.children {
            match own.name.as_str() {
                "breath-mark" => add("breath".into()),
                "caesura" => add("caesura".into()),
                _ => {}
            }
        }
    }
    for (k, head) in event.notes.iter().enumerate() {
        let technical = head.all("notations").flat_map(|n| n.all("technical"));
        for own in technical.flat_map(|t| t.all("fingering")) {
            let tag = format!("fing startid=\"#{}\"", event.head(k));
            out.push(control(&tag, &escape(own.text())));
        }
    }
    if event
        .notations("tied")
        .any(|t| t.attribute("type") == Some("let-ring"))
    {
        for (k, _) in event.notes.iter().enumerate() {
            out.push(control(&format!("lv startid=\"#{}\"", event.head(k)), ""));
        }
    }
}
/// Umfasst Einsätze einer Stimme, äußere Strecken zuerst.
#[derive(Clone)]
struct Span {
    from: usize,
    to: usize,
    rank: u8,
    tag: String,
}
fn spans(events: &[Event<'_>]) -> Vec<Span> {
    let mut all: Vec<Span> = Vec::new();
    let (mut outer, mut inner) = (None, None);
    let mut first = None;
    for (i, event) in events.iter().enumerate() {
        let Some(node) = event.first().filter(|_| event.grace().is_none()) else {
            continue;
        };
        let part = node.child("time-modification").and_then(|m| {
            Some((
                m.number::<usize>("actual-notes")?,
                m.number::<usize>("normal-notes")?,
            ))
        });
        let mut inside = outer.is_some();
        for own in event.notations("tuplet") {
            let second = number(own) == "2";
            let starts = own.attribute("type") == Some("start");
            let slot = if second { &mut inner } else { &mut outer };
            if !starts {
                if let Some((from, tag)) = slot.take() {
                    all.push(Span {
                        from,
                        to: i,
                        rank: 1 + u8::from(second),
                        tag,
                    });
                }
                continue;
            }
            inside = true;
            let count = |name: &str| {
                own.child(name)
                    .and_then(|n| n.number::<usize>("tuplet-number"))
            };
            let own_ratio = count("tuplet-actual").zip(count("tuplet-normal"));
            let (num, base) = own_ratio.or(part).unwrap_or((3, 2));
            let mut tag = format!("tuplet num=\"{num}\" numbase=\"{base}\"");
            match own.attribute("show-number") {
                Some("both") => tag.push_str(" num.format=\"ratio\""),
                Some("none") => tag.push_str(" num.visible=\"false\""),
                _ => {}
            }
            if own.attribute("bracket") == Some("no") {
                tag.push_str(" bracket.visible=\"false\"");
            }
            if let Some(side) = own.attribute("placement") {
                let _ = write!(tag, " bracket.place=\"{side}\" num.place=\"{side}\"");
            }
            *slot = Some((i, tag));
        }
        // Eine innere Teilung am Anfang nennt das Produkt beider Verhältnisse.
        if let (Some((o, tag)), Some((n, own))) = (&mut outer, &inner)
            && (*o, *n) == (i, i)
            && let (Some(part), Some(own)) = (part, ratio(own))
        {
            let whole = (part.0 / own.0.max(1), part.1 / own.1.max(1));
            let rest = tag
                .find(" num.")
                .or(tag.find(" bracket."))
                .map(|at| tag[at..].to_owned());
            *tag = format!(
                "tuplet num=\"{}\" numbase=\"{}\"{}",
                whole.0,
                whole.1,
                rest.unwrap_or_default()
            );
        }
        let pair = event
            .notations("ornaments")
            .flat_map(|o| o.all("tremolo"))
            .find_map(|t| {
                matches!(t.attribute("type"), Some("start" | "stop"))
                    .then(|| (t.attribute("type") == Some("start"), t.text().to_owned()))
            });
        match pair {
            Some((true, strokes)) => {
                all.push(Span {
                    from: i,
                    to: i + 1,
                    rank: 5,
                    tag: format!(
                        "fTrem xml:id=\"t{}\" unitdur=\"{}\"",
                        event.id,
                        4 << strokes.trim().parse::<u32>().unwrap_or(3).min(5)
                    ),
                });
            }
            None if !inside && part.is_some() => {
                // Teilung ohne Klammer, etwa in einer Zeile mit eigener Taktart.
                let (a, b) = part.unwrap_or((1, 1));
                let tag = format!(
                    "tuplet num=\"{a}\" numbase=\"{b}\" num.visible=\"false\" bracket.visible=\"false\""
                );
                match all
                    .last_mut()
                    .filter(|s| s.rank == 1 && s.to + 1 == i && s.tag == tag)
                {
                    Some(last) => last.to = i,
                    None => all.push(Span {
                        from: i,
                        to: i,
                        rank: 1,
                        tag,
                    }),
                }
            }
            _ => {}
        }
        match node.all("beam").find(|b| number(b) == "1").map(Node::text) {
            Some("begin") => first = Some(i),
            Some("end") => {
                if let Some(from) = first.take() {
                    all.push(Span {
                        from,
                        to: i,
                        rank: 0,
                        tag: "beam".into(),
                    });
                }
            }
            _ => {}
        }
    }
    // Vorschläge fassen ihre kleinen Noten zusammen.
    let mut i = 0;
    while i < events.len() {
        let Some(own) = events[i].grace() else {
            i += 1;
            continue;
        };
        let from = i;
        while events
            .get(i + 1)
            .is_some_and(|e| e.grace().is_some_and(|g| same(g, own)))
        {
            i += 1;
        }
        let kind = if own.attribute("slash") == Some("yes") {
            "unacc"
        } else {
            "acc"
        };
        let after = own.attribute("steal-time-previous").is_some();
        let side = if after { " attach=\"post\"" } else { "" };
        all.push(Span {
            from,
            to: i,
            rank: 4,
            tag: format!("graceGrp grace=\"{kind}\"{side}"),
        });
        i += 1;
    }
    // Ein Balken, der eine Gruppe nur zum Teil umfasst, wird dort geteilt.
    let groups: Vec<_> = all
        .iter()
        .filter(|s| s.rank > 0)
        .map(|s| (s.from, s.to))
        .collect();
    let mut result: Vec<Span> = Vec::new();
    for span in all {
        if span.rank > 0 {
            result.push(span);
            continue;
        }
        let mut cuts = vec![span.from, span.to + 1];
        for &(a, b) in &groups {
            if a < span.from && b >= span.from && b < span.to {
                cuts.push(b + 1);
            }
            if a > span.from && a <= span.to && b > span.to {
                cuts.push(a);
            }
        }
        cuts.sort_unstable();
        cuts.dedup();
        for pair in cuts.windows(2).filter(|w| w[1] - w[0] > 1) {
            result.push(Span {
                from: pair[0],
                to: pair[1] - 1,
                ..span.clone()
            });
        }
    }
    // Umfasst eine Gruppe den Balken ganz, steht sie außen.
    result.sort_by_key(|s| (s.from, std::cmp::Reverse(s.to), s.rank));
    result
}
fn same(a: &Node, b: &Node) -> bool {
    ["slash", "steal-time-previous"]
        .iter()
        .all(|n| a.attribute(n) == b.attribute(n))
}
fn ratio(tag: &str) -> Option<(usize, usize)> {
    let own = |name: &str| {
        let from = tag.find(&format!(" {name}=\""))? + name.len() + 3;
        tag[from..].split('"').next()?.parse().ok()
    };
    Some((own("num")?, own("numbase")?))
}

struct Layer<'a, 'b> {
    events: &'b [Event<'a>],
    /// Köpfe mit sichtbarem Vorzeichen.
    shown: &'b HashSet<(String, usize)>,
    /// Oktavierung eines Einsatzes.
    lifted: &'b dyn Fn(usize) -> i32,
    percussion: bool,
}
impl Layer<'_, '_> {
    fn range(&self, out: &mut Out, from: usize, to: usize, spans: &[Span]) -> Result<()> {
        let mut i = from;
        let mut rest = spans;
        while i <= to {
            match rest.first().filter(|s| s.from == i) {
                Some(span) => {
                    let inner = rest[1..].iter().take_while(|s| s.from <= span.to).count();
                    let (own, after) = rest[1..].split_at(inner);
                    out.within(&span.tag, |out| self.range(out, i, span.to, own))?;
                    (rest, i) = (after, span.to + 1);
                }
                None => {
                    self.event(out, i)?;
                    i += 1;
                }
            }
        }
        Ok(())
    }
    fn event(&self, out: &mut Out, i: usize) -> Result<()> {
        let event = &self.events[i];
        let id = &event.id;
        let Some(node) = event.first() else {
            spaces(out, event.ticks);
            return Ok(());
        };
        let long = duration(node).unwrap_or_default();
        let staff = event
            .moved
            .map(|s| format!(" staff=\"{s}\""))
            .unwrap_or_default();
        if let Some(rest) = node.child("rest") {
            let small = small(node);
            let hidden = node.attribute("print-object") == Some("no");
            out.line(&match (rest.attribute("measure"), hidden) {
                (Some("yes"), _) => format!("<mRest xml:id=\"{id}\"/>"),
                (_, true) => format!("<space xml:id=\"{id}\"{long}/>"),
                _ => format!("<rest xml:id=\"{id}\"{long}{staff}{small}/>"),
            });
            return Ok(());
        }
        let stem = match node.value("stem") {
            Some(way @ ("up" | "down")) => format!(" stem.dir=\"{way}\""),
            _ => String::new(),
        };
        let strokes = event.notations("ornaments").flat_map(|o| o.all("tremolo"));
        let strokes = strokes.into_iter().find_map(|t| match t.attribute("type") {
            Some("single") => Some(format!(" stem.mod=\"{}slash\"", t.text())),
            Some("unmeasured") => Some(" stem.mod=\"z\"".into()),
            _ => None,
        });
        // Endet der zweite Balken, der erste aber nicht, ist er hier geteilt.
        let state = |event: &Event<'_>, level: &str| {
            let own = event.first()?.all("beam").find(|b| number(b) == level);
            own.map(|b| b.text().to_owned())
        };
        let next = self.events.get(i + 1).and_then(|e| state(e, "2"));
        let split = matches!(state(event, "1").as_deref(), Some("begin" | "continue"))
            && state(event, "2").as_deref() == Some("end")
            && next.as_deref() == Some("begin");
        let split = if split { " breaksec=\"1\"" } else { "" };
        let all = format!(
            "{long}{staff}{stem}{}{split}",
            strokes.clone().unwrap_or_default()
        );
        let body = |out: &mut Out| -> Result<()> {
            if event.notes.len() == 1 {
                return self.note(out, event, 0, &format!("xml:id=\"{id}\"{all}"));
            }
            out.within(&format!("chord xml:id=\"{id}\"{all}"), |out| {
                self.signs(out, event);
                self.sung(out, node)?;
                for k in 0..event.notes.len() {
                    self.note(out, event, k, &format!("xml:id=\"{}\"", event.head(k)))?;
                }
                Ok(())
            })
        };
        match strokes {
            Some(_) => out.within(&format!("bTrem xml:id=\"t{id}\""), body),
            None => body(out),
        }
    }
    fn signs(&self, out: &mut Out, event: &Event<'_>) {
        for group in ["articulations", "technical"] {
            for own in event.notations(group).flat_map(|g| &g.children) {
                if let Some(name) = ARTICULATIONS.iter().find(|a| a.0 == own.name) {
                    out.line(&format!("<artic artic=\"{}\"/>", name.1));
                }
            }
        }
    }
    fn sung(&self, out: &mut Out, node: &Node) -> Result<()> {
        for lyric in node.all("lyric") {
            let begins = matches!(lyric.value("syllabic"), Some("begin" | "middle"));
            let look = match (begins, lyric.child("extend").is_some()) {
                (true, _) => " con=\"d\" wordpos=\"i\"",
                (_, true) => " con=\"u\"",
                _ => "",
            };
            let text = escape(lyric.value("text").unwrap_or(""));
            out.within(&format!("verse n=\"{}\"", number(lyric)), |out| {
                out.line(&format!("<syl{look}>{text}</syl>"));
                Ok(())
            })?;
        }
        Ok(())
    }
    fn note(&self, out: &mut Out, event: &Event<'_>, k: usize, open: &str) -> Result<()> {
        let node = event.notes[k];
        let (tone, step, octave) = match node.child("pitch") {
            Some(own) => (own, "step", "octave"),
            None => match node.child("unpitched") {
                Some(own) => (own, "display-step", "display-octave"),
                None => return Ok(()),
            },
        };
        let name = tone.value(step).unwrap_or("C").to_lowercase();
        let octave = tone.number::<i32>(octave).unwrap_or(4);
        let octave = match (self.lifted)(event.start) {
            0 => format!(" oct=\"{octave}\""),
            by => format!(" oct=\"{}\" oct.ges=\"{octave}\"", octave - by),
        };
        let color = node.child("notehead").and_then(|h| h.attribute("color"));
        let color = color
            .map(|c| format!(" color=\"{}\"", escape(c)))
            .unwrap_or_default();
        let mut inner = Out::new();
        if event.notes.len() == 1 {
            self.signs(&mut inner, event);
        }
        let alter = tone.number::<i32>("alter").unwrap_or(0);
        if self.shown.contains(&(event.id.clone(), k)) && !self.percussion {
            let wish = node.child("accidental");
            let round = wish.is_some_and(|w| w.attribute("parentheses") == Some("yes"));
            let round = if round { " enclose=\"paren\"" } else { "" };
            let wish = if wish.is_some() {
                " func=\"caution\""
            } else {
                ""
            };
            inner.line(&format!(
                "<accid accid=\"{}\"{round}{wish}/>",
                accidental(alter, false)
            ));
        } else if alter != 0 {
            inner.line(&format!(
                "<accid accid.ges=\"{}\"/>",
                accidental(alter, true)
            ));
        }
        if event.notes.len() == 1 {
            self.sung(&mut inner, node)?;
        }
        let small = small(node);
        let tag = format!("note {open} pname=\"{name}\"{octave}{color}{small}");
        let inner = inner.text();
        if inner.is_empty() {
            out.line(&format!("<{tag}/>"));
            return Ok(());
        }
        out.within(&tag, |out| {
            inner.lines().for_each(|line| out.line(line));
            Ok(())
        })
    }
}
/// Welche Köpfe eines Takts ein Vorzeichen zeigen.
fn shown(bar: &Bar<'_>, staff: usize, fifths: i32) -> HashSet<(String, usize)> {
    let mut heads = Vec::new();
    for (_, events) in bar.layers.range((staff, 0)..(staff + 1, 0)) {
        for (i, event) in events.iter().enumerate().filter(|e| e.1.sounds()) {
            let all = event.notes.iter().enumerate();
            heads.extend(all.map(|(k, node)| (event.start, i, event, k, *node)));
        }
    }
    heads.sort_by_key(|h| (h.0, h.1, h.3));
    let mut state: HashMap<(String, String), i32> = HashMap::new();
    let mut result = HashSet::new();
    for (_, _, event, k, node) in heads {
        let Some(tone) = node.child("pitch") else {
            continue;
        };
        let step = tone.value("step").unwrap_or("C").to_owned();
        let octave = tone.value("octave").unwrap_or("4").to_owned();
        let alter = tone.number::<i32>("alter").unwrap_or(0);
        let held = node.all("tie").any(|t| t.attribute("type") == Some("stop"));
        let key = (step.clone(), octave);
        let before = state.get(&key).copied().unwrap_or(implied(fifths, &step));
        let wish = node.child("accidental").is_some();
        if wish || (alter != before && !(held && event.start == 0)) {
            state.insert(key, alter);
            result.insert((event.id.clone(), k));
        }
    }
    result
}

pub(in super::super) fn export(document: &Document) -> Result<String> {
    // MuseScore 4.7.8 lehnt Dateien mit `multiRpt` ganz ab. Wiederholungen über
    // mehrere Takte stehen darum ausgeschrieben da.
    let long = repeats::active(&document.scores[0])?
        .iter()
        .any(|r| r.bars > 1);
    let written = match long {
        true => repeats::resolve(document)?,
        false => std::borrow::Cow::Borrowed(document),
    };
    let root = velin_format::xml::parse(&musicxml::export(&written)?)?;
    let parts: Vec<_> = root.all("part").collect();
    let count = parts.first().map_or(0, |p| p.all("measure").count());
    let staves = |part: &Node| {
        let own = part.child("measure").and_then(|m| m.child("attributes"));
        own.and_then(|a| a.number::<usize>("staves")).unwrap_or(1)
    };
    let mut bases = vec![0];
    for part in &parts {
        bases.push(bases[bases.len() - 1] + staves(part));
    }
    let total = bases[parts.len()];
    let mut writer = Writer {
        bars: (0..count).map(|_| Bar::default()).collect(),
        keys: vec![BTreeMap::new(); total],
        percussion: vec![false; total],
        octaves: Vec::new(),
    };
    for (k, measure) in parts
        .iter()
        .take(1)
        .flat_map(|p| p.all("measure"))
        .enumerate()
    {
        writer.bars[k].number = number(measure).to_owned();
        writer.bars[k].free = measure.attribute("implicit") == Some("yes");
    }
    for (part, own) in parts.iter().zip(bases.windows(2)) {
        writer.part(part, (own[0], own[1]));
    }
    writer.octave_lines();
    let last = parts.len();
    let mut out = Out::new();
    out.line("<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
    for kind in [
        "http://relaxng.org/ns/structure/1.0",
        "http://purl.oclc.org/dsdl/schematron",
    ] {
        out.line(&format!(
            "<?xml-model href=\"https://music-encoding.org/schema/5.1/mei-basic.rng\" \
             type=\"application/xml\" schematypens=\"{kind}\"?>"
        ));
    }
    let title = escape(&document.metadata.title);
    out.within(
        "mei xmlns=\"http://www.music-encoding.org/ns/mei\" meiversion=\"5.1+basic\"",
        |out| {
            out.within("meiHead", |out| {
                out.within("fileDesc", |out| {
                    out.within("titleStmt", |out| {
                        out.line(&format!("<title type=\"main\">{title}</title>"));
                        if let Some(own) = &document.metadata.subtitle {
                            out.line(&format!(
                                "<title type=\"subordinate\">{}</title>",
                                escape(own)
                            ));
                        }
                        let people = [
                            ("composer", &document.metadata.author),
                            ("lyricist", &document.metadata.lyricist),
                        ];
                        let people: Vec<_> = people.iter().filter(|p| !p.1.is_empty()).collect();
                        if people.is_empty() {
                            return Ok(());
                        }
                        out.within("respStmt", |out| {
                            for (role, name) in people {
                                out.line(&format!(
                                    "<persName role=\"{role}\">{}</persName>",
                                    escape(name)
                                ));
                            }
                            Ok(())
                        })
                    })?;
                    let rights = &document.metadata.rights;
                    if rights.is_empty() {
                        out.line("<pubStmt/>");
                        return Ok(());
                    }
                    out.within("pubStmt", |out| {
                        out.line(&format!("<availability>{}</availability>", escape(rights)));
                        Ok(())
                    })
                })
            })?;
            out.within("music", |out| {
                out.within("body", |out| {
                    out.within("mdiv", |out| {
                        out.within("score", |out| {
                            out.within("scoreDef", |out| {
                                out.within("staffGrp", |out| {
                                    for p in 0..last {
                                        let list = root.child("part-list");
                                        let own = list.and_then(|l| l.all("score-part").nth(p));
                                        let many = bases[p + 1] - bases[p] > 1;
                                        let names = |out: &mut Out| {
                                            for (from, to) in [
                                                ("part-name", "label"),
                                                ("part-abbreviation", "labelAbbr"),
                                            ] {
                                                if let Some(name) = own
                                                    .and_then(|o| o.value(from))
                                                    .filter(|n| !n.is_empty())
                                                {
                                                    out.leaf(to, name);
                                                }
                                            }
                                        };
                                        let staves = |out: &mut Out| -> Result<()> {
                                            for staff in bases[p]..bases[p + 1] {
                                                let bar = &writer.bars[0];
                                                let mut tag =
                                                    format!("staffDef n=\"{}\"", staff + 1);
                                                if !bar.defs.iter().any(|d| {
                                                    d.0 == staff && d.1.starts_with(" lines")
                                                }) {
                                                    tag.push_str(" lines=\"5\"");
                                                }
                                                let own = bar.defs.iter().filter(|d| d.0 == staff);
                                                own.for_each(|d| tag.push_str(&d.1));
                                                tag.push_str(
                                                    &bar.meter
                                                        .as_ref()
                                                        .map(Meter::text)
                                                        .unwrap_or_default(),
                                                );
                                                out.within(&tag, |out| {
                                                    if !many {
                                                        names(out);
                                                    }
                                                    if let Some(clef) = bar.clefs.get(&staff) {
                                                        out.line(clef);
                                                    }
                                                    Ok(())
                                                })?;
                                            }
                                            Ok(())
                                        };
                                        if many {
                                            out.within(
                                                "staffGrp bar.thru=\"true\" symbol=\"brace\"",
                                                |out| {
                                                    names(out);
                                                    staves(out)
                                                },
                                            )?;
                                        } else {
                                            staves(out)?;
                                        }
                                    }
                                    Ok(())
                                })
                            })?;
                            out.within("section", |out| {
                                let mut open = false;
                                for b in 0..count {
                                    let bar = &writer.bars[b];
                                    if let Some(page) = bar.page {
                                        out.line(page);
                                    }
                                    if b > 0 && (bar.meter.is_some() || !bar.defs.is_empty()) {
                                        let meter =
                                            bar.meter.as_ref().map(Meter::text).unwrap_or_default();
                                        if bar.defs.is_empty() {
                                            out.line(&format!("<scoreDef{meter}/>"));
                                        } else {
                                            out.within(&format!("scoreDef{meter}"), |out| {
                                                out.within("staffGrp", |out| {
                                                    for staff in 0..total {
                                                        let own = bar
                                                            .defs
                                                            .iter()
                                                            .filter(|d| d.0 == staff);
                                                        let own: String =
                                                            own.map(|d| d.1.as_str()).collect();
                                                        if !own.is_empty() {
                                                            out.line(&format!(
                                                                "<staffDef n=\"{}\"{own}/>",
                                                                staff + 1
                                                            ));
                                                        }
                                                    }
                                                    Ok(())
                                                })
                                            })?;
                                        }
                                    }
                                    if let Some(numbers) = &bar.ending {
                                        let mut rest = writer.bars[b..].iter();
                                        let edge = match rest.find(|b| b.closes) {
                                            Some(bar) if bar.loose => "none",
                                            _ => "angledown",
                                        };
                                        out.open(&format!(
                                            "ending label=\"{}\" lendsym=\"{edge}\"",
                                            escape(numbers)
                                        ));
                                        open = true;
                                    }
                                    writer.measure(out, b, total)?;
                                    if open && (bar.closes || b + 1 == count) {
                                        out.shut("ending");
                                        open = false;
                                    }
                                }
                                Ok(())
                            })
                        })
                    })
                })
            })
        },
    )?;
    Ok(out.text())
}
impl Writer<'_> {
    fn measure(&self, out: &mut Out, b: usize, total: usize) -> Result<()> {
        let bar = &self.bars[b];
        // Ein nicht gezählter Takt trägt keine Nummer, der Auftakt die Null.
        let mut tag = match bar.free && b > 0 {
            true => "measure".to_owned(),
            false => format!("measure n=\"{}\"", escape(&bar.number)),
        };
        let own = self.bars[..=b].iter().rev();
        let own = own.filter_map(|bar| bar.meter.as_ref()).next();
        let uneven = own.is_some_and(|m| m.ticks != bar.length);
        if uneven {
            tag.push_str(" metcon=\"false\"");
        }
        // Eine leere Zeile nennt ihre Dauer nicht, eine stille Stimme schon.
        let silent = |e: &Event<'_>| {
            e.first()
                .and_then(|n| n.child("rest"))
                .is_some_and(|r| r.attribute("measure") == Some("yes"))
        };
        let silent = uneven && bar.layers.values().flatten().all(silent);
        for (name, own) in [("left", bar.left), ("right", bar.right)] {
            if let Some(own) = own {
                let _ = write!(tag, " {name}=\"{own}\"");
            }
        }
        if let Some(times) = &bar.times {
            let _ = write!(tag, " type=\"velin-repeat-{}\"", escape(times));
        }
        out.within(&tag, |out| {
            for staff in 0..total {
                let fifths = self.keys[staff].range(..=b).next_back().map_or(0, |k| *k.1);
                let shown = shown(bar, staff, fifths);
                let again = self.bars[..=b]
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(at, own)| Some((b - at, *own.again.get(&staff)?)));
                let again = again
                    .filter(|a| a.1 > 0)
                    .map(|(gone, bars)| (gone % bars == 0, bars));
                out.within(&format!("staff n=\"{}\"", staff + 1), |out| {
                    let mut lead = bar.clefs.get(&staff).filter(|_| b > 0);
                    if let Some((first, bars)) = again {
                        return out.within("layer n=\"1\"", |out| {
                            lead.take().into_iter().for_each(|clef| out.line(clef));
                            out.line(&match (first, bars) {
                                (_, 1) => "<mRpt/>".to_owned(),
                                (true, n) => format!("<multiRpt num=\"{n}\"/>"),
                                _ => "<mRest/>".to_owned(),
                            });
                            Ok(())
                        });
                    }
                    for ((_, voice), events) in bar.layers.range((staff, 0)..(staff + 1, 0)) {
                        let events = filled(events);
                        let lifted = |at: usize| self.lifted(staff, b, at);
                        let layer = Layer {
                            events: &events,
                            shown: &shown,
                            lifted: &lifted,
                            percussion: self.percussion[staff],
                        };
                        out.within(&format!("layer n=\"{}\"", voice + 1), |out| {
                            lead.take().into_iter().for_each(|clef| out.line(clef));
                            layer.range(out, 0, events.len() - 1, &spans(&events))
                        })?;
                    }
                    if silent && staff == 0 {
                        return out.within("layer n=\"2\"", |out| {
                            spaces(out, bar.length);
                            Ok(())
                        });
                    }
                    Ok(())
                })?;
            }
            bar.controls.iter().for_each(|own| out.line(own));
            Ok(())
        })
    }
}
fn spaces(out: &mut Out, ticks: usize) {
    for (base, dots, _) in musicxml::split(ticks).unwrap_or_default() {
        let base = DURATIONS[usize::try_from(2 - base).unwrap_or(0).min(8)].1;
        let dots = if dots > 0 { " dots=\"1\"" } else { "" };
        out.line(&format!("<space dur=\"{base}\"{dots}/>"));
    }
}
/// Einsätze einer Stimme mit den Lücken dazwischen.
fn filled<'a>(events: &[Event<'a>]) -> Vec<Event<'a>> {
    let mut all: Vec<Event<'a>> = Vec::with_capacity(events.len());
    let mut now = 0;
    for event in events {
        if event.start > now {
            all.push(Event {
                id: String::new(),
                start: now,
                ticks: event.start - now,
                notes: Vec::new(),
                moved: None,
            });
        }
        now = now.max(event.start + event.ticks);
        all.push(Event {
            id: event.id.clone(),
            start: event.start,
            ticks: event.ticks,
            notes: event.notes.clone(),
            moved: event.moved,
        });
    }
    all
}
