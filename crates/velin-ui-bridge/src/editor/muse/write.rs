//! Schreibt ein Stück im Aufbau von MuseScore 4. Grundlage ist dieselbe
//! MusicXML-Fassung, die auch andere Programme bekommen.
use super::*;

/// Linie mit Beginn, Ende und dem Inhalt ihres ersten Teils.
struct Line {
    kind: &'static str,
    staff: usize,
    from: Place,
    to: Place,
    body: String,
}
/// Einsatz einer Stimme mit seinen Tönen.
struct Hit<'a> {
    at: i64,
    ticks: i64,
    notes: Vec<&'a Node>,
    /// Kleine Noten davor und dahinter.
    before: Vec<Vec<&'a Node>>,
    after: Vec<Vec<&'a Node>>,
}
/// Alles, was eine Stimme zum Schreiben braucht.
struct Course<'a> {
    /// Je Takt die Einsätze.
    bars: Vec<Vec<Hit<'a>>>,
}
fn reduced(ticks: i64) -> String {
    let (mut a, mut b) = (ticks.abs().max(1), WHOLE as i64);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    format!("{}/{}", ticks / a, WHOLE as i64 / a)
}
fn location(from: Place, to: Place) -> String {
    let (bars, ticks) = (to.0 - from.0, to.1 - from.1);
    let mut own = String::new();
    if bars != 0 {
        own += &format!("<measures>{bars}</measures>");
    }
    if ticks != 0 || bars == 0 {
        own += &format!("<fractions>{}</fractions>", reduced(ticks));
    }
    format!("<location>{own}</location>")
}
/// Merkzeichen einer Linie, die für alle Stimmen gilt.
const EVERYONE: &str = "\u{1}";
/// Aussehen eines Pedals.
fn pedal(own: &Node) -> String {
    let says = |key: &str| own.attribute(key) == Some("no");
    if says("line") {
        // MuseScore liest diese Zeichen nur als maskierten Text.
        return "<beginText>&lt;sym&gt;keyboardPedalPed&lt;/sym&gt;</beginText>\
            <endText>&lt;sym&gt;keyboardPedalUp&lt;/sym&gt;</endText><lineVisible>0</lineVisible>"
            .into();
    }
    let hooks = match super::super::spans::read_look(own) {
        "slope-end" => (1, 2),
        "slopes" => (2, 2),
        "slope-start" => (2, 1),
        "hooks" => (1, 1),
        _ => return "<endHookType>1</endHookType>".into(),
    };
    format!(
        "<beginText></beginText><beginHookType>{}</beginHookType><endHookType>{}</endHookType>",
        hooks.0, hooks.1
    )
}
fn opens(kind: &str, body: &str, from: Place, to: Place) -> String {
    let (body, all) = match body.strip_prefix(EVERYONE) {
        Some(body) => (body, " system=\"1\""),
        None => (body, ""),
    };
    format!(
        "<Spanner type=\"{kind}\"><{kind}{all}>{body}</{kind}><next>{}</next></Spanner>",
        location(from, to)
    )
}
fn closes(kind: &str, from: Place, to: Place) -> String {
    format!(
        "<Spanner type=\"{kind}\"><prev>{}</prev></Spanner>",
        location(to, from)
    )
}
/// Quintenlage und Tonhöhe einer geschriebenen Note.
fn height(note: &Node) -> Option<(i64, i64)> {
    let own = note.child("pitch")?;
    let step = own.value("step")?.chars().next()?;
    let at = "FCGDAEB".find(step)?;
    let alter = own.number::<f64>("alter").unwrap_or(0.).round() as i64;
    let base = [5, 0, 7, 2, 9, 4, 11][at];
    let octave: i64 = own.number("octave")?;
    let tpc = at as i64 - 1 + 7 * (alter + 2);
    Some((tpc, (octave + 1) * 12 + base + alter))
}
/// MuseScore kennt einen Schlag an seiner Taste. Klingen zwei gleich, bekommt
/// der zweite eine freie.
fn tasks(keys: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    for key in keys {
        let free = |k: &u8| !out.contains(k) && (k == key || !keys.contains(k));
        let own = std::iter::once(*key)
            .chain((88..=127).chain(0..=26))
            .find(free);
        out.push(own.unwrap_or(*key));
    }
    out
}
/// Text mit Auszeichnung, wie MuseScore ihn in Dateien schreibt.
fn marked(direction: &Node, italic: bool) -> String {
    let types = direction.all("direction-type").flat_map(|t| &t.children);
    let mut out = String::new();
    for own in types {
        match &*own.name {
            "words" => {
                let has = |key, value| own.attribute(key) == Some(value);
                let text = escape(own.raw()).replace("&quot;", "\"");
                let text = match has("font-weight", "bold") {
                    true => format!("<b>{text}</b>"),
                    false => text,
                };
                out += &match (has("font-style", "italic"), italic) {
                    (true, false) => format!("<i>{text}</i>"),
                    (false, true) => format!("<i></i>{text}"),
                    _ => text,
                };
            }
            "symbol" => out += &format!("<sym>{}</sym>", escape(own.text())),
            _ => {}
        }
    }
    out
}
fn bare(direction: &Node) -> String {
    let types = direction.all("direction-type").flat_map(|t| t.all("words"));
    types.map(Node::raw).collect::<String>().trim().to_owned()
}
const TEMPI: [(&str, &str); 10] = [
    ("accel", "accelerando"),
    ("allarg", "allargando"),
    ("calando", "calando"),
    ("lent", "lentando"),
    ("morendo", "morendo"),
    ("rall", "rallentando"),
    ("smorz", "smorzando"),
    ("sost", "sostenuto"),
    ("string", "stringendo"),
    ("rit", "ritardando"),
];

/// Ort im Takt, Rang am selben Ort und Element.
type Sign = (i64, u8, String);
/// Takte einer Stimme mit ihren Verbindungen.
struct Part<'a> {
    staves: usize,
    /// Transposition des gerade gelesenen Takts und die aller Takte.
    by: (i64, i64),
    ways: Vec<(i64, i64)>,
    keys: HashMap<String, u8>,
    /// Zeichen zwischen den Noten je Zeile und Takt.
    between: BTreeMap<(usize, usize), Vec<Sign>>,
    lines: Vec<Line>,
    courses: BTreeMap<(usize, usize), Course<'a>>,
    lengths: Vec<i64>,
    /// Takte mit dem Zeichen einer Wiederholung und deren Länge.
    again: HashMap<(usize, usize), usize>,
}
impl<'a> Part<'a> {
    fn put(&mut self, staff: usize, bar: usize, at: i64, rank: u8, text: String) {
        let own = self.between.entry((staff, bar)).or_default();
        own.push((at, rank, text));
    }
    /// Ein Ende am Taktstrich gehört an den Anfang des nächsten Takts.
    fn place(&self, bar: usize, at: i64) -> Place {
        let last = bar + 1 == self.lengths.len();
        match at >= self.lengths[bar] && !last {
            true => (bar as i64 + 1, 0),
            false => (bar as i64, at),
        }
    }
    fn read(node: &'a Node, listed: Option<&'a Node>, lengths: Vec<i64>) -> Self {
        let attributes = || node.children.iter().flat_map(|m| m.all("attributes"));
        let keys = listed.iter().flat_map(|p| p.all("midi-instrument"));
        let keys = keys.filter_map(|i| {
            let key = i.number::<u8>("midi-unpitched")?;
            Some((i.attribute("id")?.to_owned(), key.checked_sub(1)?))
        });
        let (names, keys): (Vec<_>, Vec<_>) = keys.unzip();
        let keys = names.into_iter().zip(tasks(&keys));
        let mut by = (0, 0);
        let ways = node.all("measure").map(|m| {
            if let Some(t) = m.all("attributes").find_map(|a| a.child("transpose")) {
                let octave = 7 * number(t, "octave-change");
                let steps = number(t, "diatonic") + octave;
                by = (steps, number(t, "chromatic") + octave / 7 * 12);
            }
            by
        });
        let ways: Vec<_> = ways.collect();
        let count = lengths.len();
        let mut part = Self {
            staves: attributes().find_map(|a| a.number("staves")).unwrap_or(1),
            by: (0, 0),
            ways,
            keys: keys.collect(),
            between: BTreeMap::new(),
            lines: Vec::new(),
            courses: BTreeMap::new(),
            lengths,
            again: HashMap::new(),
        };
        // Beginn je Art und Nummer: Zeile, Stelle, Inhalt.
        let mut open: HashMap<String, (usize, Place, &'static str, String)> = HashMap::new();
        let mut names: HashMap<String, (usize, usize)> = HashMap::new();
        let mut signs: HashMap<usize, (usize, usize)> = HashMap::new();
        for (bar, measure) in node.all("measure").enumerate() {
            part.by = part.ways[bar];
            for style in measure
                .all("attributes")
                .flat_map(|a| a.all("measure-style"))
            {
                let staff = style
                    .attribute("number")
                    .and_then(|n| n.parse::<usize>().ok());
                let staff = staff.unwrap_or(1) - 1;
                match style.number::<usize>("measure-repeat").filter(|n| *n > 0) {
                    Some(bars) => signs.insert(staff, (bar, bars)),
                    None => signs.remove(&staff),
                };
            }
            for (staff, (from, bars)) in &signs {
                if (bar - from).is_multiple_of(*bars) {
                    part.again.insert((*staff, bar), *bars);
                }
            }
            let (mut now, mut last) = (0, 0);
            let mut small: HashMap<(usize, usize), Vec<Vec<&Node>>> = HashMap::new();
            for own in &measure.children {
                let time = number(own, "duration");
                match &*own.name {
                    "backup" => now -= time,
                    "forward" => now += time,
                    "attributes" => part.attributes(own, bar, now),
                    "direction" => part.direction(own, bar, now, &mut open),
                    "harmony" => {
                        let at = now + number(own, "offset");
                        if let Some(text) = harmony(own) {
                            let staff = number(own, "staff").max(1) as usize - 1;
                            part.put(staff, bar, at, 3, text);
                        }
                    }
                    "note" => {
                        let voice = own.value("voice").unwrap_or("1");
                        let n = voice.parse::<usize>().unwrap_or(1).max(1) - 1;
                        let shown = number(own, "staff").max(1) as usize - 1;
                        let usual = if part.staves > 1 {
                            (n / 4, n % 4)
                        } else {
                            (0, n % 4)
                        };
                        let lane = *names.entry(voice.to_owned()).or_insert(match part.staves {
                            1 => usual,
                            many if usual.0 < many => usual,
                            _ => (shown, usual.1),
                        });
                        let course = part.courses.entry(lane).or_insert_with(|| Course {
                            bars: (0..count).map(|_| Vec::new()).collect(),
                        });
                        let joined = own.child("chord").is_some();
                        if let Some(grace) = own.child("grace") {
                            let after = grace.attribute("steal-time-previous").is_some();
                            let list = match (after, course.bars[bar].last_mut()) {
                                (true, Some(hit)) => &mut hit.after,
                                _ => small.entry(lane).or_default(),
                            };
                            match list.last_mut().filter(|_| joined) {
                                Some(chord) => chord.push(own),
                                None => list.push(vec![own]),
                            }
                            continue;
                        }
                        let hits = &mut course.bars[bar];
                        if joined {
                            if let Some(hit) = hits.iter_mut().rfind(|h| h.at == last) {
                                hit.notes.push(own);
                            }
                            continue;
                        }
                        last = now;
                        hits.push(Hit {
                            at: now,
                            ticks: time,
                            notes: vec![own],
                            before: small.remove(&lane).unwrap_or_default(),
                            after: Vec::new(),
                        });
                        now += time;
                    }
                    _ => {}
                }
            }
        }
        part
    }
    fn attributes(&mut self, node: &Node, bar: usize, at: i64) {
        let line = |n: &Node| n.attribute("number").and_then(|n| n.parse::<usize>().ok());
        for own in node.all("clef") {
            let octave = number(own, "clef-octave-change");
            let name = match (
                own.value("sign").unwrap_or("G"),
                number(own, "line"),
                octave,
            ) {
                ("G", 1, _) => "G1",
                ("G", _, -2) => "G15mb",
                ("G", _, -1) => "G8vb",
                ("G", _, 1) => "G8va",
                ("G", _, 2) => "G15ma",
                ("F", 3, _) => "F3",
                ("F", 5, _) => "F5",
                ("F", _, -2) => "F15mb",
                ("F", _, -1) => "F8vb",
                ("F", _, 1) => "F8va",
                ("F", _, 2) => "F15ma",
                ("F", ..) => "F",
                ("C", 1, _) => "C1",
                ("C", 2, _) => "C2",
                ("C", 4, _) => "C4",
                ("C", 5, _) => "C5",
                ("C", ..) => "C3",
                ("percussion", ..) => "PERC",
                _ => "G",
            };
            let first = if bar == 0 && at == 0 {
                "<isHeader>1</isHeader>"
            } else {
                ""
            };
            let text = format!(
                "<Clef><concertClefType>{name}</concertClefType><transposingClefType>{name}\
                </transposingClefType>{first}</Clef>"
            );
            // Ein Wechsel am Taktanfang steht vor dem Taktstrich.
            let staff = line(own).unwrap_or(1) - 1;
            match bar.checked_sub(1).filter(|_| at == 0) {
                Some(before) => self.put(staff, before, self.lengths[before], 0, text),
                None => self.put(staff, bar, at, 0, text),
            }
        }
        for own in node.all("key") {
            let written = number(own, "fifths");
            let (steps, half) = self.by;
            let sound = (written + 7 * half - 12 * steps + 7).rem_euclid(12) - 7;
            let mut text = format!("<KeySig><concertKey>{sound}</concertKey>");
            if self.by != (0, 0) {
                text += &format!("<actualKey>{written}</actualKey>");
            }
            if let Some(mode @ ("none" | "minor")) = own.value("mode") {
                text += &format!("<mode>{mode}</mode>");
            }
            text += "</KeySig>";
            let all = line(own).map_or(0..self.staves, |n| n - 1..n);
            all.for_each(|staff| self.put(staff, bar, at, 1, text.clone()));
        }
        for own in node.all("time") {
            let beats = own.value("beats").unwrap_or("4");
            let sum: i64 = beats
                .split('+')
                .filter_map(|b| b.trim().parse::<i64>().ok())
                .sum();
            let kind = match own.attribute("symbol") {
                Some("common") => "<subtype>1</subtype>",
                Some("cut") => "<subtype>2</subtype>",
                _ => "",
            };
            let down = number(own, "beat-type");
            let mut text = format!("<TimeSig>{kind}<sigN>{sum}</sigN><sigD>{down}</sigD>");
            if beats.contains('+') {
                text += &format!("<textN>{}</textN>", escape(beats));
            }
            text += "</TimeSig>";
            let all = line(own).map_or(0..self.staves, |n| n - 1..n);
            all.for_each(|staff| self.put(staff, bar, at, 2, text.clone()));
        }
    }
    fn direction(
        &mut self,
        node: &Node,
        bar: usize,
        now: i64,
        open: &mut HashMap<String, (usize, Place, &'static str, String)>,
    ) {
        let at = now + number(node, "offset");
        let staff = number(node, "staff").max(1) as usize - 1;
        let below = node.attribute("placement") == Some("below");
        let side = if below { "below" } else { "above" };
        let side = format!("<placement>{side}</placement>");
        let types: Vec<&Node> = node
            .all("direction-type")
            .flat_map(|t| &t.children)
            .collect();
        let sound = node.child("sound");
        let has = |name: &str| sound.and_then(|s| s.attribute(name));
        if ["segno", "coda", "tocoda", "fine", "dacapo", "dalsegno"]
            .iter()
            .any(|n| has(n).is_some())
        {
            return;
        }
        // Den Wechsel schreibt `export` mit seinem Instrument.
        if sound.is_some_and(|s| s.child("instrument-change").is_some()) {
            return;
        }
        let mut started = false;
        for own in &types {
            let sort = own.attribute("type").unwrap_or("");
            let key = format!("{} {}", own.name, own.attribute("number").unwrap_or("1"));
            let here = self.place(bar, at);
            let begin = |open: &mut HashMap<_, _>, kind, body| {
                open.insert(key.clone(), (staff, (bar as i64, at), kind, body));
            };
            match (&*own.name, sort) {
                ("wedge" | "octave-shift" | "pedal" | "bracket" | "dashes", "stop" | "change") => {
                    if let Some((staff, from, kind, mut body)) = open.remove(&key) {
                        let end = bare(node);
                        if own.name == "bracket" {
                            if !end.is_empty() {
                                body += &format!("<endText>{}</endText>", escape(&end));
                            }
                            if matches!(own.attribute("line-end"), Some("up" | "down" | "both")) {
                                body += "<endHookType>1</endHookType>";
                            }
                            started = true;
                        }
                        if from < here {
                            self.lines.push(Line {
                                kind,
                                staff,
                                from,
                                to: here,
                                body,
                            });
                        }
                    }
                    if sort == "change" {
                        begin(open, "Pedal", pedal(own));
                    }
                }
                ("wedge", kind) => {
                    let tip = own.attribute("niente") == Some("yes");
                    let tip = if tip {
                        "<hairpinCircledTip>1</hairpinCircledTip>"
                    } else {
                        ""
                    };
                    let kind = i32::from(kind != "crescendo");
                    begin(
                        open,
                        "HairPin",
                        format!("<subtype>{kind}</subtype>{tip}{side}"),
                    );
                }
                ("octave-shift", kind) => {
                    let size = own.attribute("size").unwrap_or("8");
                    let end = match (size, kind) {
                        ("8", "down") => "va",
                        ("8", _) => "vb",
                        (_, "down") => "ma",
                        _ => "mb",
                    };
                    begin(open, "Ottava", format!("<subtype>{size}{end}</subtype>"));
                }
                ("pedal", _) => begin(open, "Pedal", pedal(own)),
                ("bracket", _) => {
                    let line = own.attribute("line-type").unwrap_or("solid");
                    let all = match node.attribute("system") {
                        Some("only-top") => EVERYONE,
                        _ => "",
                    };
                    let mut body = format!("{all}<lineStyle>{line}</lineStyle>{side}");
                    if matches!(own.attribute("line-end"), Some("up" | "down" | "both")) {
                        body += "<beginHookType>1</beginHookType>";
                    }
                    let text = bare(node);
                    if !text.is_empty() {
                        body += &format!("<beginText>{}</beginText>", escape(&text));
                    }
                    begin(open, "TextLine", body);
                    started = true;
                }
                ("dashes", _) => {
                    let text = bare(node);
                    let low = text.to_lowercase();
                    let words = format!("<beginText>{}</beginText>", escape(&text));
                    if low.starts_with("cresc") || low.contains("dim") || low.contains("decresc") {
                        let kind = if low.starts_with("cresc") { 2 } else { 3 };
                        begin(
                            open,
                            "HairPin",
                            format!("<subtype>{kind}</subtype>{words}{side}"),
                        );
                    } else {
                        let kind = TEMPI.iter().find(|t| low.contains(t.0));
                        let kind = kind.map_or("ritardando", |t| t.1);
                        let body = format!("<tempoChangeType>{kind}</tempoChangeType>{words}");
                        begin(open, "GradualTempoChange", body);
                    }
                    started = true;
                }
                ("dynamics", _) => {
                    if let Some(name) = own.children.first() {
                        let text = format!(
                            "<Dynamic><subtype>{}</subtype>{side}</Dynamic>",
                            escape(super::super::musicxml::dynamic(name))
                        );
                        self.put(staff, bar, at, 4, text);
                    }
                }
                ("rehearsal", _) => {
                    let text = escape(own.text());
                    let text = format!("<RehearsalMark><text>{text}</text></RehearsalMark>");
                    self.put(staff, bar, at, 4, text);
                }
                _ => {}
            }
        }
        let quarters = has("tempo").and_then(|t| t.parse::<f64>().ok());
        if let Some(quarters) = quarters {
            let own = types.iter().find(|t| t.name == "metronome");
            let mut text = marked(node, false);
            if let Some(own) = own {
                let unit = match own.value("beat-unit").unwrap_or("quarter") {
                    "whole" => "metNoteWhole",
                    "half" => "metNoteHalfUp",
                    "eighth" => "metNote8thUp",
                    "16th" => "metNote16thUp",
                    _ => "metNoteQuarterUp",
                };
                let dot = match own.child("beat-unit-dot") {
                    Some(_) => "<sym>metAugmentationDot</sym>",
                    None => "",
                };
                let per = own.value("per-minute").unwrap_or("");
                text += &format!("<sym>{unit}</sym>{dot} = {}", escape(per));
            }
            let text = format!(
                "<Tempo><tempo>{:.6}</tempo><followText>1</followText><text>{text}</text></Tempo>",
                quarters / 60.
            );
            self.put(staff, bar, at, 4, text);
        } else if !started
            && types
                .iter()
                .any(|t| t.name == "words" || t.name == "symbol")
        {
            let name = match (below, node.attribute("system")) {
                (_, Some("only-top")) => "SystemText",
                (true, _) => "Expression",
                _ => "StaffText",
            };
            let text = marked(node, below);
            // Ansagen mit eigenem Klang bleiben auch dort hörbar.
            let play = TECHNIQUES.iter().find(|t| t.0 == bare(node));
            let (name, play) = match play.filter(|_| name == "StaffText") {
                Some(own) => (
                    "PlayTechAnnotation",
                    format!("<playTechType>{}</playTechType>", own.1),
                ),
                None => (name, String::new()),
            };
            self.put(
                staff,
                bar,
                at,
                4,
                format!("<{name}>{side}{play}<text>{text}</text></{name}>"),
            );
        }
    }
}
fn harmony(node: &Node) -> Option<String> {
    let tone = |what: &str| {
        let own = node.child(what)?;
        let step = own.value(&format!("{what}-step"))?.chars().next()?;
        let alter: f64 = own.number(&format!("{what}-alter")).unwrap_or(0.);
        Some("FCGDAEB".find(step)? as i64 - 1 + 7 * (alter.round() as i64 + 2))
    };
    let kind = node.child("kind")?;
    if kind.text() == "none" {
        return Some("<Harmony><harmonyInfo><name>N.C.</name></harmonyInfo></Harmony>".into());
    }
    let name = escape(kind.attribute("text").unwrap_or(""));
    let mut text = format!(
        "<Harmony><harmonyInfo><name>{name}</name><root>{}</root>",
        tone("root")?
    );
    if let Some(bass) = tone("bass") {
        text += &format!("<bass>{bass}</bass>");
    }
    Some(text + "</harmonyInfo></Harmony>")
}
/// Spielweisen, die MuseScore als eigenes Zeichen führt.
const TECHNIQUES: [(&str, &str); 8] = [
    ("tremolo", "tremolo"),
    ("mute", "mute"),
    ("open", "open"),
    ("distort", "distortion"),
    ("overdrive", "overdrive"),
    ("harmonics", "harmonics"),
    ("jazz tone", "jazz_tone"),
    ("normal", "natural"),
];
/// Zeichen an der Note im Wortlaut von MuseScore.
fn signs(notations: &Node) -> String {
    let mut out = String::new();
    let all = notations.children.iter();
    for own in all.filter(|c| ["articulations", "technical", "ornaments"].contains(&&*c.name)) {
        for own in &own.children {
            let (tag, name) = match &*own.name {
                "staccato" => ("Articulation", "articStaccatoAbove"),
                "staccatissimo" => ("Articulation", "articStaccatissimoWedgeAbove"),
                "spiccato" => ("Articulation", "articStaccatissimoStrokeAbove"),
                "other-articulation"
                    if own.attribute("smufl") == Some("articStaccatissimoAbove") =>
                {
                    ("Articulation", "articStaccatissimoAbove")
                }
                "stress" => ("Articulation", "articStressAbove"),
                "tenuto" => ("Articulation", "articTenutoAbove"),
                "accent" => ("Articulation", "articAccentAbove"),
                "strong-accent" => ("Articulation", "articMarcatoAbove"),
                "soft-accent" => ("Articulation", "articSoftAccentAbove"),
                "up-bow" => ("Articulation", "stringsUpBow"),
                "down-bow" => ("Articulation", "stringsDownBow"),
                "harmonic" => ("Articulation", "stringsHarmonic"),
                "open" => ("Articulation", "brassMuteOpen"),
                "stopped" => ("Articulation", "brassMuteClosed"),
                "snap-pizzicato" => ("Articulation", "pluckedSnapPizzicatoAbove"),
                "trill-mark" => ("Ornament", "ornamentTrill"),
                "turn" => ("Ornament", "ornamentTurn"),
                "inverted-turn" => ("Ornament", "ornamentTurnInverted"),
                "mordent" => ("Ornament", "ornamentMordent"),
                "inverted-mordent" => ("Ornament", "ornamentShortTrill"),
                _ => continue,
            };
            out += &format!("<{tag}><subtype>{name}</subtype></{tag}>");
        }
    }
    out
}
/// Bögen, Übergänge und Haltebögen: je Note die Teile, die an ihr stehen.
type Tied = HashMap<*const Node, String>;
/// Anfang oder Ende einer Verbindung.
struct End {
    number: String,
    lane: (usize, usize),
    place: Place,
    start: bool,
    note: *const Node,
    body: String,
}
fn pairs(part: &Part<'_>, name: &str, kind: &str) -> Tied {
    let mut ends: Vec<End> = Vec::new();
    for (lane, course) in &part.courses {
        for (bar, hits) in course.bars.iter().enumerate() {
            for hit in hits {
                let small = hit.before.iter().chain(&hit.after).flatten();
                for note in small.chain(&hit.notes) {
                    for own in note.all("notations").flat_map(|n| n.all(name)) {
                        let number = own.attribute("number").unwrap_or("1").to_owned();
                        let start = own.attribute("type") == Some("start");
                        let wavy = own.attribute("line-type") == Some("wavy");
                        let body = match (name, wavy || name == "glissando") {
                            ("slur", _) => String::new(),
                            (_, wavy) => {
                                format!("<subtype>{}</subtype><text></text>", i32::from(wavy))
                            }
                        };
                        let place = (bar as i64, hit.at);
                        ends.push(End {
                            number,
                            lane: *lane,
                            place,
                            start,
                            note: std::ptr::from_ref(*note),
                            body,
                        });
                    }
                }
            }
        }
    }
    let mut out = Tied::new();
    let mut used = vec![false; ends.len()];
    for (i, start) in ends.iter().enumerate().filter(|e| e.1.start) {
        let fits = |(j, e): &(usize, &End)| {
            let later = e.place > start.place || e.place == start.place && *j > i;
            !e.start && !used[*j] && e.number == start.number && later
        };
        let all = ends.iter().enumerate().filter(fits);
        let Some((j, end)) = all.min_by_key(|(_, e)| (e.place, e.lane != start.lane)) else {
            continue;
        };
        let shift = |from: (usize, usize), to: (usize, usize)| {
            let by = |a: usize, b: usize, name: &str| match b as i64 - a as i64 {
                0 => String::new(),
                n => format!("<{name}>{n}</{name}>"),
            };
            by(from.0, to.0, "staves") + &by(from.1, to.1, "voices")
        };
        let lane =
            |text: String, own: String| text.replace("<location>", &format!("<location>{own}"));
        let opening = lane(
            opens(kind, &start.body, start.place, end.place),
            shift(start.lane, end.lane),
        );
        let closing = lane(
            closes(kind, start.place, end.place),
            shift(end.lane, start.lane),
        );
        out.entry(start.note).or_default().push_str(&opening);
        out.entry(end.note).or_default().push_str(&closing);
        used[j] = true;
    }
    out
}
struct Writer<'a> {
    part: Part<'a>,
    slurs: Tied,
    glides: Vec<Tied>,
    /// Taktart je Takt.
    meters: Vec<(i64, i64)>,
}
impl Writer<'_> {
    /// Eigene Balken, wo MuseScore sie sonst anders setzte.
    fn beams(&self, hits: &[Hit<'_>], bar: usize) -> Vec<&'static str> {
        let (mut open, mut count) = (None, 0);
        let mut all = Vec::new();
        let mut wanted = Vec::new();
        for hit in hits {
            let first = hit.notes[0];
            let groups = first.all("notations").flat_map(|n| n.all("tuplet"));
            let groups: Vec<&Node> = groups
                .filter(|t| t.attribute("number").unwrap_or("1") == "1")
                .collect();
            let has = |kind| groups.iter().any(|t| t.attribute("type") == Some(kind));
            if has("start") {
                count += 1;
                open = Some(count);
            }
            all.push(group::Short {
                at: hit.at,
                ticks: hit.ticks,
                value: first.value("type").and_then(length).unwrap_or(1.),
                rest: first.child("rest").is_some(),
                tuplet: open,
                mode: String::new(),
            });
            let state = first.all("beam").next().map(|b| b.text().trim());
            wanted.push(matches!(state, Some("continue" | "end")));
            if has("stop") {
                open = None;
            }
        }
        let usual = group::joined(self.meters[bar], &all);
        let mut out = vec![""; all.len()];
        for i in 0..all.len() {
            match (wanted[i], usual[i]) {
                (true, false) => {
                    out[i] = "mid";
                    for k in (0..i).rev().take_while(|k| all[*k].rest) {
                        out[k] = "mid";
                    }
                }
                (false, true) => out[i] = "begin",
                _ => {}
            }
        }
        out
    }
    /// Ein Klang oder eine Pause, als Vorschlag ohne Dauer im Takt.
    fn chord(
        &self,
        lane: (usize, usize),
        bar: usize,
        hit: &Hit<'_>,
        own: &[&Node],
        ties: (Option<Place>, Place),
    ) -> String {
        let first = own[0];
        let dots = first.all("dot").count();
        let kind = first.value("type");
        let mut text = match dots {
            0 => String::new(),
            n => format!("<dots>{n}</dots>"),
        };
        // Sind alle Köpfe klein, ist es der ganze Akkord.
        let cue = |n: &Node| n.child("type").and_then(|t| t.attribute("size")) == Some("cue");
        let small = own.iter().all(|n| cue(n));
        if small {
            text += "<small>1</small>";
        }
        if first.child("rest").is_some() {
            let meter = reduced(hit.ticks);
            text += &match kind
                .filter(|_| first.child("rest").and_then(|r| r.attribute("measure")) != Some("yes"))
            {
                Some(kind) => format!("<durationType>{kind}</durationType>"),
                None => format!("<durationType>measure</durationType><duration>{meter}</duration>"),
            };
            return format!("<Rest>{text}</Rest>");
        }
        text += &format!("<durationType>{}</durationType>", kind.unwrap_or("quarter"));
        let notations = || first.all("notations");
        let rolls = || {
            notations()
                .flat_map(|n| n.all("ornaments"))
                .flat_map(|o| o.all("tremolo"))
        };
        let twin = rolls().find(|t| matches!(t.attribute("type"), Some("start" | "stop")));
        if twin.is_some() {
            text += &format!("<duration>{}</duration>", reduced(hit.ticks));
        }
        if let Some(grace) = first.child("grace") {
            let after = grace.attribute("steal-time-previous").is_some();
            text += match (after, kind, grace.attribute("slash")) {
                (true, Some("16th"), _) => "<grace16after/>",
                (true, Some("32nd"), _) => "<grace32after/>",
                (true, ..) => "<grace8after/>",
                (_, _, Some("yes")) => "<acciaccatura/>",
                (_, Some("quarter"), _) => "<grace4/>",
                (_, Some("16th"), _) => "<grace16/>",
                (_, Some("32nd"), _) => "<grace32/>",
                _ => "<appoggiatura/>",
            };
        }
        for own in first.all("lyric") {
            let verse = own.attribute("number").and_then(|n| n.parse::<i64>().ok());
            let verse = match verse.unwrap_or(1) - 1 {
                n if n > 0 => format!("<no>{n}</no>"),
                _ => String::new(),
            };
            let long = own.child("extend").map(|_| self.melisma(lane, bar, hit));
            let long = long.filter(|t| *t > 0);
            let long = long.map_or(String::new(), |t| {
                format!("<ticks_f>{}</ticks_f>", reduced(t))
            });
            text += &format!(
                "<Lyrics>{verse}<syllabic>{}</syllabic>{long}<text>{}</text></Lyrics>",
                own.value("syllabic").unwrap_or("single"),
                escape(own.value("text").unwrap_or(""))
            );
        }
        for own in own {
            text += self
                .slurs
                .get(&std::ptr::from_ref::<Node>(own))
                .map_or("", |s| s);
        }
        let shown = number(first, "staff");
        if shown > 0 && shown - 1 != lane.0 as i64 {
            text += &format!("<staffMove>{}</staffMove>", shown - 1 - lane.0 as i64);
        }
        text += &notations().map(signs).collect::<String>();
        match first.value("stem") {
            Some(way @ ("up" | "down")) => {
                text += &format!("<StemDirection>{way}</StemDirection>");
            }
            Some("none") => text += "<noStem>1</noStem>",
            _ => {}
        }
        for note in own {
            let own = self.note(lane, (bar as i64, hit.at), note, ties);
            text += &match cue(note) && !small {
                true => own.replacen("</Note>", "<small>1</small></Note>", 1),
                false => own,
            };
        }
        if let Some(own) = notations().find_map(|n| n.child("arpeggiate")) {
            let way = match own.attribute("direction") {
                Some("up") => 1,
                Some("down") => 2,
                _ => 0,
            };
            text += &format!("<Arpeggio><subtype>{way}</subtype></Arpeggio>");
        }
        if let Some(own) = notations().find_map(|n| n.child("non-arpeggiate")) {
            let id = own.attribute("id").unwrap_or("");
            let hook = if id.starts_with("velin-top-") {
                "<bracketHookPos>up</bracketHookPos>"
            } else if id.starts_with("velin-bottom-") {
                "<bracketHookPos>down</bracketHookPos>"
            } else {
                ""
            };
            text += &format!("<ChordBracket>{hook}</ChordBracket>");
        }
        for own in rolls() {
            let size = match own.text() {
                "1" => 8,
                "2" => 16,
                "4" => 64,
                _ => 32,
            };
            text += &match own.attribute("type") {
                Some("start") => {
                    format!("<TremoloTwoChord><subtype>c{size}</subtype></TremoloTwoChord>")
                }
                Some("stop") => String::new(),
                _ => format!("<TremoloSingleChord><subtype>r{size}</subtype></TremoloSingleChord>"),
            };
        }
        format!("<Chord>{text}</Chord>")
    }
    /// Ticks bis zum letzten Klang unter derselben Silbe.
    fn melisma(&self, lane: (usize, usize), bar: usize, hit: &Hit<'_>) -> i64 {
        let course = &self.part.courses[&lane];
        let mut far = 0;
        let mut start = 0;
        for (index, hits) in course.bars.iter().enumerate().skip(bar) {
            for own in hits.iter().filter(|h| index > bar || h.at > hit.at) {
                if own.notes[0].child("rest").is_some() || own.notes[0].child("lyric").is_some() {
                    return far;
                }
                far = start + own.at - hit.at;
            }
            start += self.part.lengths[index];
        }
        far
    }
    fn note(
        &self,
        lane: (usize, usize),
        at: Place,
        note: &Node,
        ties: (Option<Place>, Place),
    ) -> String {
        let mut text = String::new();
        if let Some(own) = note
            .child("accidental")
            .filter(|a| a.attribute("cautionary") == Some("yes"))
        {
            let name = match own.text() {
                "flat" => "Flat",
                "sharp" => "Sharp",
                "double-sharp" => "DoubleSharp",
                "flat-flat" => "DoubleFlat",
                _ => "Natural",
            };
            let round = match own.attribute("parentheses") {
                Some("yes") => "<bracket>1</bracket>",
                _ => "",
            };
            text += &format!(
                "<Accidental><role>1</role>{round}<subtype>accidental{name}</subtype></Accidental>"
            );
        }
        if note.child("cue").is_some() {
            text += "<play>0</play>";
        }
        let technical = || note.all("notations").flat_map(|n| n.all("technical"));
        for own in technical().flat_map(|t| &t.children) {
            let style = match &*own.name {
                "fingering" => "",
                "string" if !technical().any(|t| t.child("fret").is_some()) => {
                    "<style>string_number</style>"
                }
                "pluck" => "<style>rh_guitar_fingering</style>",
                _ => continue,
            };
            text += &format!(
                "<Fingering>{style}<text>{}</text></Fingering>",
                escape(own.text())
            );
        }
        for all in &self.glides {
            text += all.get(&std::ptr::from_ref(note)).map_or("", |s| s);
        }
        let tied = |kind| note.all("tie").any(|t| t.attribute("type") == Some(kind));
        if let Some(before) = ties.0.filter(|_| tied("stop")) {
            text += &closes("Tie", before, at);
        }
        if tied("start") {
            text += &opens("Tie", "", at, ties.1);
        }
        if note
            .all("notations")
            .flat_map(|n| n.all("tied"))
            .any(|t| t.attribute("type") == Some("let-ring"))
        {
            text += "<LaissezVib/>";
        }
        let head = match note.value("notehead").unwrap_or("normal") {
            "x" => "cross",
            "circle-x" => "xcircle",
            "diamond" => "diamond",
            "slash" => "slash",
            "triangle" => "triangle-up",
            "inverted triangle" => "triangle-down",
            _ => "",
        };
        let instrument = note.child("instrument").and_then(|i| i.attribute("id"));
        let key = instrument.and_then(|i| self.part.keys.get(i)).copied();
        if note.child("unpitched").is_some() {
            let key = i64::from(key.unwrap_or(38));
            let tpc = [14, 21, 16, 11, 18, 13, 20, 15, 22, 17, 12, 19][key as usize % 12];
            text += &format!("<pitch>{key}</pitch><tpc>{tpc}</tpc>");
        } else if let Some((written, midi)) = height(note) {
            let by_bar = self.part.ways[at.0 as usize];
            let (steps, half) = by_bar;
            let shown = number(note, "staff").max(1) as usize - 1;
            let staff = if self.part.staves > 1 { shown } else { lane.0 };
            // Unter einer Oktavlinie steht der Ton ohne ihre Verschiebung.
            let mut lines = self
                .part
                .lines
                .iter()
                .filter(|l| l.kind == "Ottava" && l.staff == staff);
            let line = lines.find(|l| l.from <= at && at < l.to);
            let by = line.map_or(0, |l| match &l.body {
                b if b.contains("8va") => 12,
                b if b.contains("8vb") => -12,
                b if b.contains("15ma") => 24,
                b if b.contains("15mb") => -24,
                _ => 0,
            });
            let sound = written + 7 * half - 12 * steps;
            text += &format!("<pitch>{}</pitch><tpc>{sound}</tpc>", midi + half - by);
            if by_bar != (0, 0) {
                text += &format!("<tpc2>{written}</tpc2>");
            }
        }
        if !head.is_empty() {
            text += &format!("<head>{head}</head>");
        }
        let grip =
            technical().find_map(|t| Some((t.number::<i64>("fret")?, t.number::<i64>("string")?)));
        if let Some((fret, string)) = grip {
            text += &format!("<fret>{fret}</fret><string>{}</string>", string - 1);
        }
        format!("<Note>{text}</Note>")
    }
    /// Eine Stimme eines Takts, die erste trägt auch die Zeichen der Zeile.
    fn voice(&self, lane: (usize, usize), bar: usize, pictures: &[(Place, String)]) -> String {
        let empty = Vec::new();
        let mut between: Vec<Sign> = Vec::new();
        if lane.1 == 0 {
            between.extend(
                self.part
                    .between
                    .get(&(lane.0, bar))
                    .unwrap_or(&empty)
                    .iter()
                    .cloned(),
            );
            for line in self.part.lines.iter().filter(|l| l.staff == lane.0) {
                if line.to.0 == bar as i64 {
                    between.push((line.to.1, 5, closes(line.kind, line.from, line.to)));
                }
                if line.from.0 == bar as i64 {
                    let own = opens(line.kind, &line.body, line.from, line.to);
                    between.push((line.from.1, 6, own));
                }
            }
        }
        let own = pictures.iter().filter(|p| p.0.0 == bar as i64);
        between.extend(own.map(|(place, text)| (place.1, 7, text.clone())));
        between.sort_by_key(|b| (b.0, b.1));
        let mut between = between.into_iter().peekable();
        let mut out = String::new();
        let mut now = 0;
        let jump = |out: &mut String, now: &mut i64, to: i64| {
            if *now != to {
                let by = reduced(to - *now);
                *out += &format!("<location><fractions>{by}</fractions></location>");
                *now = to;
            }
        };
        let course = self.part.courses.get(&lane);
        let hits = course.map_or(&[][..], |c| &c.bars[bar]);
        let beams = self.beams(hits, bar);
        for (index, hit) in hits.iter().enumerate() {
            // Zeichen zwischen zwei Einsätzen springen hin und zurück.
            while between.peek().is_some_and(|b| b.0 <= hit.at)
                && let Some((at, _, text)) = between.next()
            {
                jump(&mut out, &mut now, at);
                out += &text;
            }
            jump(&mut out, &mut now, hit.at);
            let first = hit.notes[0];
            let groups = first.all("notations").flat_map(|n| n.all("tuplet"));
            let groups: Vec<&Node> = groups.collect();
            for own in groups
                .iter()
                .filter(|g| g.attribute("type") == Some("start"))
            {
                out += &tuplet(own, &hits[index..]);
            }
            if let Some(bars) = self.part.again.get(&(lane.0, bar)).filter(|_| lane.1 == 0) {
                let own = reduced(hit.ticks);
                out += &format!(
                    "<MeasureRepeat><subtype>{bars}</subtype><durationType>measure</durationType>\
                    <duration>{own}</duration></MeasureRepeat>"
                );
                now = hit.at + hit.ticks;
                continue;
            }
            if first.all("notations").any(|n| n.child("fermata").is_some()) {
                out += "<Fermata><subtype>fermataAbove</subtype></Fermata>";
            }
            let next = self.part.place(bar, hit.at + hit.ticks);
            let before = self.before(lane, bar, index);
            for small in &hit.before {
                out += &self.chord(lane, bar, hit, small, (None, (bar as i64, hit.at)));
            }
            let own = self.chord(lane, bar, hit, &hit.notes, (before, next));
            out += &match beams[index] {
                "" => own,
                mode => own.replacen('>', &format!("><BeamMode>{mode}</BeamMode>"), 1),
            };
            for small in &hit.after {
                out += &self.chord(lane, bar, hit, small, (None, next));
            }
            now = hit.at + hit.ticks;
            for own in groups
                .iter()
                .filter(|g| g.attribute("type") == Some("stop"))
            {
                let _ = own;
                out += "<endTuplet/>";
            }
            for own in first.all("notations").flat_map(|n| n.all("articulations")) {
                for (name, sign) in [("breath-mark", "breathMarkComma"), ("caesura", "caesura")] {
                    if own.child(name).is_some() {
                        out += &format!("<Breath><symbol>{sign}</symbol></Breath>");
                    }
                }
            }
        }
        for (at, _, text) in between {
            jump(&mut out, &mut now, at);
            out += &text;
        }
        if lane.1 == 0 {
            jump(&mut out, &mut now, self.part.lengths[bar]);
        }
        out
    }
    /// Beginn des vorigen Einsatzes derselben Stimme.
    fn before(&self, lane: (usize, usize), bar: usize, index: usize) -> Option<Place> {
        let bars = &self.part.courses.get(&lane)?.bars;
        if let Some(before) = index.checked_sub(1) {
            return Some((bar as i64, bars[bar][before].at));
        }
        let before = bar.checked_sub(1)?;
        Some((before as i64, bars[before].last()?.at))
    }
}
fn tuplet(own: &Node, hits: &[Hit<'_>]) -> String {
    let level = own.attribute("number").unwrap_or("1");
    let first = hits[0].notes[0];
    let count = |node: Option<&Node>, name: &str| node.and_then(|n| n.number::<i64>(name));
    let shape = |name: &str| count(own.child(name), "tuplet-number");
    let whole = |name: &str| count(first.child("time-modification"), name);
    // Beginnt hier auch eine innere Gruppe, steckt ihr Verhältnis im Ganzen.
    let inner = first.all("notations").flat_map(|n| n.all("tuplet"));
    let inner = inner
        .filter(|t| t.attribute("number") == Some("2"))
        .find(|t| level == "1" && t.attribute("type") == Some("start"));
    let within =
        |name: &str| count(inner.and_then(|i| i.child(name)), "tuplet-number").unwrap_or(1);
    let up = shape("tuplet-actual")
        .or_else(|| Some(whole("actual-notes")? / within("tuplet-actual")))
        .unwrap_or(3);
    let down = shape("tuplet-normal")
        .or_else(|| Some(whole("normal-notes")? / within("tuplet-normal")))
        .unwrap_or(2);
    let mut total = 0;
    for hit in hits {
        total += hit.ticks;
        let mut groups = hit.notes[0].all("notations").flat_map(|n| n.all("tuplet"));
        let ends = |t: &Node| {
            t.attribute("type") == Some("stop") && t.attribute("number").unwrap_or("1") == level
        };
        if groups.any(ends) {
            break;
        }
    }
    // Eine innere Gruppe ist im Takt schon um die äußere gekürzt.
    if level != "1" {
        let outer_up = whole("actual-notes").unwrap_or(up) / up.max(1);
        let outer_down = whole("normal-notes").unwrap_or(down) / down.max(1);
        total = total * outer_up.max(1) / outer_down.max(1);
    }
    let unit = total as f64 / WHOLE / down.max(1) as f64;
    let names = [
        "whole", "half", "quarter", "eighth", "16th", "32nd", "64th", "128th",
    ];
    let base = names.iter().flat_map(|n| [(n, 0, 1.), (n, 1, 1.5)]);
    let base = base.filter_map(|(n, dot, by)| Some((n, dot, length(n)? * by)));
    let base = base.min_by(|a, b| (a.2 - unit).abs().total_cmp(&(b.2 - unit).abs()));
    let (name, dot, _) = base.unwrap_or((&"eighth", 0, 0.));
    let dot = if dot > 0 {
        "<baseDots>1</baseDots>"
    } else {
        ""
    };
    let show = match own.attribute("show-number") {
        Some("both") => "<numberType>1</numberType>",
        Some("none") => "<numberType>2</numberType>",
        _ => "",
    };
    let bracket = match own.attribute("bracket") {
        Some("no") => "<bracketType>2</bracketType>",
        _ => "",
    };
    let label = match show {
        "" => format!("<Number><style>tuplet</style><text>{up}</text></Number>"),
        s if s.contains('1') => {
            format!("<Number><style>tuplet</style><text>{up}:{down}</text></Number>")
        }
        _ => String::new(),
    };
    format!(
        "<Tuplet>{show}{bracket}<normalNotes>{down}</normalNotes><actualNotes>{up}</actualNotes>\
        <baseNote>{name}</baseNote>{dot}{label}</Tuplet>"
    )
}
/// Das Stück als `mscx` und seine Bilder.
type Written = (String, Files);
/// Name und Inhalt von Bildern.
type Files = Vec<(String, Vec<u8>)>;
pub(in crate::editor) fn export(document: &Document) -> Result<Written> {
    let plain = fret::uncoupled(document);
    let document = plain.as_ref().unwrap_or(document);
    let source = velin_format::xml::parse(&musicxml::export(document)?)?;
    let score = &document.scores[0];
    let grid = TickGrid::new(score)?;
    let count = score.measures.len();
    let full: Vec<i64> = grid
        .bounds()
        .windows(2)
        .map(|b| (b[1] - b[0]) as i64)
        .collect();
    let meters: Vec<(i64, i64)> = score
        .measures
        .iter()
        .map(|m| {
            let groups = m.nominal().groups();
            let count = groups.iter().map(|g| i64::from(g.count())).sum();
            (count, i64::from(groups[0].denominator()))
        })
        .collect();
    let nominal = |bar: usize| -> Result<i64> {
        Ok(TickGrid::ticks(score.measures[bar].nominal().duration())? as i64)
    };
    let (mut pictures, pins) = pinned(document)?;
    let layout = layout::Written::new(document)?;
    for file in &layout.files {
        if !pictures.iter().any(|f| f.0 == file.0) {
            pictures.push(file.clone());
        }
    }
    let list = source.child("part-list").ok_or("Die Stimmenliste fehlt.")?;
    let nodes: Vec<&Node> = source.all("part").collect();
    let (mut parts, mut staves) = (String::new(), String::new());
    let mut first = 0;
    for (index, (node, own)) in nodes.iter().zip(&score.instruments).enumerate() {
        let listed = list.all("score-part").nth(index);
        let mut part = Part::read(node, listed, full.clone());
        if index == 0 {
            part.lines.extend(voltas(node, &full));
        }
        parts += &instrument(own, index, &part, first);
        for change in &own.change_lane {
            let bar = grid.locate(grid.position(change.start)?)?.0;
            let new = velin_instruments::profile(&change.profile_id);
            let (long, short) = new.map_or(("", ""), |p| (p.name, p.short));
            let way = part.ways[bar];
            let text = change.label.as_deref().unwrap_or(long);
            let text = format!(
                "<InstrumentChange>{}{}</Instrument><init>1</init><text>{}</text>\
                </InstrumentChange>",
                played(&change.profile_id, (long, short), way),
                channel(&change.profile_id),
                escape(text)
            );
            part.put(0, bar, 0, 3, text);
        }
        let writer = Writer {
            slurs: pairs(&part, "slur", "Slur"),
            glides: vec![
                pairs(&part, "slide", "Glissando"),
                pairs(&part, "glissando", "Glissando"),
            ],
            part,
            meters: meters.clone(),
        };
        for staff in 0..writer.part.staves {
            let id = first + staff + 1;
            staves += &format!("<Staff id=\"{id}\">");
            if id == 1 {
                staves += &head_frame(document);
            }
            for (bar, measure) in node.all("measure").enumerate() {
                let long = match full[bar] == nominal(bar)? {
                    true => String::new(),
                    false => format!(" len=\"{}\"", reduced(full[bar])),
                };
                if id == 1 {
                    staves += layout.before(bar);
                }
                staves += &format!("<Measure{long}>");
                if id == 1 {
                    staves += &frame(node, measure, bar);
                }
                staves += layout.within(id - 1, bar);
                let shape = score.measures[bar].right_barline();
                for voice in 0..Lane::VOICES {
                    let has = writer.part.courses.get(&(staff, voice));
                    if voice > 0 && has.is_none_or(|c| c.bars[bar].is_empty()) {
                        continue;
                    }
                    let own: Vec<_> = pins
                        .iter()
                        .filter(|p| {
                            p.0 == (Lane {
                                staff: first + staff,
                                voice,
                            })
                        })
                        .map(|p| (p.1, p.2.clone()))
                        .collect();
                    // Übersprungene Stimmen bleiben als leere Stellen erhalten.
                    let gaps = (1..voice).filter(|v| {
                        let own = writer.part.courses.get(&(staff, *v));
                        own.is_none_or(|c| c.bars[bar].is_empty())
                    });
                    staves += &"<voice></voice>".repeat(gaps.count());
                    let mut text = writer.voice((staff, voice), bar, &own);
                    if voice == 0 {
                        let name = match shape {
                            Barline::Double => "double",
                            Barline::Dashed => "dashed",
                            Barline::Dotted => "dotted",
                            Barline::End => "end",
                            Barline::Reverse => "reverse-end",
                            Barline::Heavy => "heavy",
                            Barline::DoubleHeavy => "double-heavy",
                            _ if bar + 1 == count => "end",
                            _ => "",
                        };
                        let repeats = measure.all("barline").any(|b| {
                            b.attribute("location") == Some("right") && b.child("repeat").is_some()
                        });
                        if !name.is_empty() && !repeats {
                            text += &format!("<BarLine><subtype>{name}</subtype></BarLine>");
                        }
                    }
                    staves += &format!("<voice>{text}</voice>");
                }
                staves += "</Measure>";
            }
            if id == 1 {
                staves += layout.before(count);
            }
            staves += "</Staff>";
        }
        first += writer.part.staves;
    }
    let about = &document.metadata;
    let mut tags = String::new();
    for (name, value) in [
        ("composer", &about.author),
        ("copyright", &about.rights),
        ("lyricist", &about.lyricist),
        ("workTitle", &about.title),
    ] {
        tags += &format!("<metaTag name=\"{name}\">{}</metaTag>", escape(value));
    }
    let form = place::format(document, &lens::Lens::default()).state;
    let inch = |i: usize| form["mm"][i].as_f64().unwrap_or(210.) / 25.4;
    let style = format!(
        "<Style><pageWidth>{:.5}</pageWidth><pageHeight>{:.5}</pageHeight>\
        <spatium>{:.5}</spatium></Style>",
        inch(0),
        inch(1),
        form["size"].as_f64().unwrap_or(100.) / 100. * 1.75
    );
    let text = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<museScore version=\"4.70\">\
        <programVersion>4.7.8</programVersion><Score><Division>480</Division>{style}\
        <showInvisible>1</showInvisible><showUnprintable>1</showUnprintable>\
        <showFrames>1</showFrames><showMargins>0</showMargins>{tags}{parts}{staves}{}</Score>\
        </museScore>\n",
        layout.locks
    );
    Ok((text, pictures))
}
/// Anfang eines Instruments mit Namen und Transposition.
fn played(id: &str, (long, short): (&str, &str), way: (i64, i64)) -> String {
    let track = velin_instruments::profile(id).map_or("", |p| p.name);
    let mut out = format!(
        "<Instrument id=\"{}\"><longName>{}</longName><shortName>{}</shortName>\
        <trackName>{}</trackName>",
        escape(id),
        escape(long),
        escape(short),
        escape(track)
    );
    if way != (0, 0) {
        out += &format!(
            "<transposeDiatonic>{}</transposeDiatonic><transposeChromatic>{}</transposeChromatic>",
            way.0, way.1
        );
    }
    out
}
fn channel(id: &str) -> String {
    let program = velin_instruments::program(id);
    format!("<Channel><program value=\"{program}\"/></Channel>")
}
/// Klammern vom ersten bis hinter den letzten Takt.
fn voltas(part: &Node, lengths: &[i64]) -> Vec<Line> {
    let (mut all, mut open) = (Vec::new(), None);
    for (bar, measure) in part.all("measure").enumerate() {
        for own in measure.all("barline").filter_map(|b| b.child("ending")) {
            let numbers = own.attribute("number").unwrap_or("1").to_owned();
            if own.attribute("type") == Some("start") {
                open = Some((bar, numbers));
            } else if let Some((from, numbers)) = open.take() {
                let last = bar + 1 == lengths.len();
                let to = if last {
                    (bar as i64, lengths[bar])
                } else {
                    (bar as i64 + 1, 0)
                };
                let text = numbers.replace(',', ", ");
                let hook = match own.attribute("type") {
                    Some("discontinue") => "",
                    _ => "<endHookType>1</endHookType>",
                };
                all.push(Line {
                    kind: "Volta",
                    staff: 0,
                    from: (from as i64, 0),
                    to,
                    body: format!(
                        "{hook}<beginText>{text}.</beginText>\
                        <endings>{text}</endings>"
                    ),
                });
            }
        }
    }
    all
}
/// Wiederholungen, Sprünge und Umbrüche eines Takts.
fn frame(part: &Node, measure: &Node, bar: usize) -> String {
    let mut out = String::new();
    for own in measure.all("barline").filter_map(|b| b.child("repeat")) {
        out += &match own.attribute("direction") {
            Some("forward") => "<startRepeat/>".to_owned(),
            _ => format!(
                "<endRepeat>{}</endRepeat>",
                own.attribute("times").unwrap_or("2")
            ),
        };
    }
    let sounds = || {
        part.all("measure")
            .flat_map(|m| m.all("direction"))
            .filter_map(|d| d.child("sound"))
    };
    let has = |name: &str| sounds().any(|s| s.attribute(name).is_some());
    for own in measure.all("direction") {
        let Some(sound) = own.child("sound") else {
            continue;
        };
        let text = escape(&bare(own));
        let at = |name: &str| sound.attribute(name);
        let marker = |label: &str, text: &str, kind: &str| {
            format!(
                "<Marker><style>repeat_{kind}</style><text>{text}</text><label>{label}</label>\
                </Marker>"
            )
        };
        let named = |value: &str| (value != "1").then(|| escape(value));
        let (until, onward) = match (has("tocoda"), has("fine")) {
            (true, _) => ("coda", "codab"),
            (_, true) => ("fine", ""),
            _ => ("end", ""),
        };
        let jump = |to: &str| {
            format!(
                "<Jump><style>repeat_right</style><text>{text}</text><jumpTo>{to}</jumpTo>\
                <playUntil>{until}</playUntil><continueAt>{onward}</continueAt></Jump>"
            )
        };
        if let Some(value) = at("segno") {
            out += &match named(value) {
                Some(name) => marker(&name, &name, "left"),
                None => marker("segno", "<sym>segno</sym>", "left"),
            };
        } else if at("coda").is_some() {
            out += &marker("codab", "<sym>coda</sym>", "left");
        } else if at("tocoda").is_some() {
            out += &marker(
                "coda",
                &match own
                    .all("direction-type")
                    .any(|t| t.child("symbol").is_some())
                {
                    true => marked(own, false),
                    false if text.is_empty() => "To Coda".to_owned(),
                    false => text.clone(),
                },
                "right",
            );
        } else if at("fine").is_some() {
            out += &marker("fine", "Fine", "right");
        } else if at("dacapo").is_some() {
            out += &jump("start");
        } else if let Some(value) = at("dalsegno") {
            out += &jump(&named(value).unwrap_or_else(|| "segno".into()));
        }
    }
    // Der Umbruch steht am Takt davor.
    let next = part.all("measure").nth(bar + 1);
    if let Some(own) = next.and_then(|m| m.child("print")) {
        let kind = if own.attribute("new-page") == Some("yes") {
            "page"
        } else {
            "line"
        };
        out += &format!("<LayoutBreak><subtype>{kind}</subtype></LayoutBreak>");
    }
    out
}
fn head_frame(document: &Document) -> String {
    let about = &document.metadata;
    let subtitle = about.subtitle.clone().unwrap_or_default();
    let mut out = "<VBox><height>10</height>".to_owned();
    for (style, text) in [
        ("title", &about.title),
        ("subtitle", &subtitle),
        ("composer", &about.author),
        ("poet", &about.lyricist),
    ] {
        if !text.is_empty() {
            out += &format!(
                "<Text><style>{style}</style><text>{}</text></Text>",
                escape(text)
            );
        }
    }
    out + "</VBox>"
}
fn instrument(
    own: &velin_model::Instrument,
    index: usize,
    part: &Part<'_>,
    first: usize,
) -> String {
    let mut out = format!("<Part id=\"{}\">", index + 1);
    let drums = own.kit.is_some();
    for staff in 0..part.staves {
        let kind = match drums {
            true => "<StaffType group=\"percussion\"><name>perc5Line</name><keysig>0</keysig>",
            false => "<StaffType group=\"pitched\"><name>stdNormal</name>",
        };
        let lines = own.staves[staff].type_at(0).line_count();
        let lines = if lines == 5 {
            String::new()
        } else {
            format!("<lines>{lines}</lines>")
        };
        let apart = own.staves[staff].type_at(0).spacing();
        let lines = match apart {
            100 => lines,
            _ => format!(
                "{lines}<lineDistance>{:.2}</lineDistance>",
                f64::from(apart) / 100.
            ),
        };
        let brace = match (staff, part.staves) {
            (0, many) if many > 1 => format!(
                "<bracket type=\"1\" span=\"{many}\" col=\"0\" visible=\"1\"/>\
                <barLineSpan>1</barLineSpan>"
            ),
            _ => String::new(),
        };
        let id = first + staff + 1;
        out += &format!("<Staff id=\"{id}\">{kind}{lines}</StaffType>{brace}</Staff>");
    }
    let long = escape(&own.long_name);
    let way = part.ways.first().copied().unwrap_or_default();
    out += &format!("<trackName>{long}</trackName>");
    out += &played(&own.profile_id, (&own.long_name, &own.short_name), way);
    if let Some(kit) = &own.kit {
        out += "<useDrumset>1</useDrumset>";
        let keys: Vec<u8> = kit.strokes.iter().map(|s| s.key).collect();
        for (stroke, key) in kit.strokes.iter().zip(tasks(&keys)) {
            let head = match stroke.head {
                velin_model::StrokeHead::Oval => "normal",
                velin_model::StrokeHead::Diamond => "diamond",
                velin_model::StrokeHead::Triangle => "triangle-up",
                velin_model::StrokeHead::Slash => "slash",
                _ => "cross",
            };
            out += &format!(
                "<Drum pitch=\"{}\"><head>{head}</head><line>{}</line><voice>{}</voice>\
                <name>{}</name><stem>{}</stem></Drum>",
                key,
                stroke.position + strokes::shift(own.staves[0].type_at(0).line_count()),
                stroke.voice.get() - 1,
                escape(&stroke.name),
                if stroke.stem == velin_model::StrokeStem::Down {
                    2
                } else {
                    1
                }
            );
        }
        out += "<clef>PERC</clef><Channel><controller ctrl=\"0\" value=\"1\"/><program value=\"0\"/></Channel>";
    } else {
        out += &channel(&own.profile_id);
    }
    out + "</Instrument></Part>"
}
/// Bilder an Noten: Stimme, Ort und Element.
type Pins = Vec<(Lane, Place, String)>;
fn pinned(document: &Document) -> Result<(Files, Pins)> {
    let score = &document.scores[0];
    let (mut files, mut pins): (Files, Pins) = (Vec::new(), Vec::new());
    for mark in score.marks.iter().filter(|m| m.kind == MarkKind::Picture) {
        let (MarkAnchor::Event { event_id }, MarkParameters::Text(text)) =
            (mark.anchor, &mark.parameters)
        else {
            continue;
        };
        let Some((own, height)) = frames::sizes(text) else {
            continue;
        };
        let resource = document.resources.iter().find(|r| r.id() == own.resource);
        let Some(content) = resource.and_then(|r| r.content.as_ref()) else {
            continue;
        };
        let place = score.staves().enumerate().find_map(|(staff, line)| {
            line.measures.iter().enumerate().find_map(|(bar, m)| {
                m.voices
                    .voices
                    .iter()
                    .enumerate()
                    .find_map(|(voice, events)| {
                        let own = events.iter().find(|e| e.id() == event_id)?;
                        Some((Lane { staff, voice }, bar, own.offset))
                    })
            })
        });
        let Some((lane, bar, offset)) = place else {
            continue;
        };
        let kind = std::path::Path::new(&content.name).extension();
        let kind = kind.map_or("png".into(), |k| k.to_string_lossy().to_lowercase());
        let name = format!("{}.{kind}", own.resource);
        if !files.iter().any(|f| f.0 == name) {
            files.push((name.clone(), content.bytes.to_vec()));
        }
        let size = |n: i32| f64::from(n) / 175.;
        pins.push((
            lane,
            (bar as i64, TickGrid::ticks(offset)? as i64),
            format!(
                "<Image><path>{name}</path><linkPath></linkPath><size w=\"{:.3}\" h=\"{:.3}\"/>\
                </Image>",
                size(own.width),
                size(height)
            ),
        ));
    }
    Ok((files, pins))
}
