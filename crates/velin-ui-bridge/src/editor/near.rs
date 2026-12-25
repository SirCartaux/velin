//! Zeichen an einem Einsatz, die sich frei verschieben lassen: Symbole,
//! Klammern um Akkorde, Handsatz, Zupfhand und Saitennummer. Sie hängen an
//! Note oder Kopf und wandern mit ihm.
use super::*;
use std::collections::{BTreeMap, HashMap};
use velin_command::SetMarksCommand;
use velin_layout::{End, SPACE, Sheet};

pub(super) const KINDS: [MarkKind; 6] = [
    MarkKind::Symbol,
    MarkKind::Enclosure,
    MarkKind::Sticking,
    MarkKind::Pluck,
    MarkKind::StringNumber,
    MarkKind::Picture,
];
const FINGERS: [(&str, char); 5] = [
    ("p", '\u{ED17}'),
    ("i", '\u{ED19}'),
    ("m", '\u{ED1A}'),
    ("a", '\u{ED1B}'),
    ("c", '\u{ED1C}'),
];
enum Wanted {
    /// Dasselbe Zeichen an jedem gewählten Einsatz.
    Each(MarkKind, String),
    /// Der Reihe nach verteilt, an Einsätze oder Köpfe.
    Spread(MarkKind, Vec<MarkParameters>),
    Clear(MarkKind),
}
fn parse(text: &str) -> Result<Option<Wanted>> {
    use MarkKind::{Enclosure, Pluck, Sticking, StringNumber, Symbol};
    let text = text.trim().to_lowercase();
    let (name, rest) = text.split_once(' ').unwrap_or((&text, ""));
    let rest = rest.trim();
    let words = || rest.split([' ', ',']).filter(|w| !w.is_empty());
    Ok(Some(match (name, rest) {
        ("einklammern", "") | ("runde", "klammer") => Wanted::Each(Enclosure, "round".into()),
        ("akkordklammer", "") | ("eckige", "klammer") => Wanted::Each(Enclosure, "bracket".into()),
        ("akkordklammer", "oben") => Wanted::Each(Enclosure, "bracket-top".into()),
        ("akkordklammer", "unten") => Wanted::Each(Enclosure, "bracket-bottom".into()),
        ("ohne", "symbol") => Wanted::Clear(Symbol),
        ("ohne", "handsatz") => Wanted::Clear(Sticking),
        ("ohne", "saite" | "saiten") => Wanted::Clear(StringNumber),
        ("ohne", "zupfhand") => Wanted::Clear(Pluck),
        ("symbol", _) => {
            let below = rest.strip_suffix(" unten");
            let own = symbols::named(below.unwrap_or(rest));
            let own = own.ok_or(
                "Dieses Zeichen gibt es nicht. Beispiele sind symbol coda und symbol segno unten.",
            )?;
            let side = if below.is_some() { " unten" } else { "" };
            Wanted::Each(Symbol, format!("{}{side}", own.name))
        }
        ("handsatz", _) => {
            let hands: Vec<_> = words()
                .flat_map(|w| w.chars())
                .map(|c| c.to_ascii_uppercase())
                .collect();
            if hands.iter().any(|h| !"RLB".contains(*h)) {
                return Err("Handsatz aus R und L angeben, etwa handsatz R L R R.".into());
            }
            let hands = if hands.is_empty() {
                vec!['R', 'L']
            } else {
                hands
            };
            let text = |h: &char| MarkParameters::Text(h.to_string());
            Wanted::Spread(Sticking, hands.iter().map(text).collect())
        }
        ("zupfen" | "zupfhand", _) => {
            let all: Vec<_> = words().collect();
            if all.is_empty() || all.iter().any(|w| !FINGERS.iter().any(|f| f.0 == *w)) {
                return Err("Zupfhand mit p, i, m, a und c angeben, etwa zupfen p i m.".into());
            }
            let text = |w: &&str| MarkParameters::Text((*w).into());
            Wanted::Spread(Pluck, all.iter().map(text).collect())
        }
        ("saite" | "saiten", _) => {
            let all: Vec<_> = words().map(|w| w.parse().unwrap_or(0)).collect();
            if all.is_empty() || all.iter().any(|n| !(1..=9).contains(n)) {
                return Err("Saiten von 1 bis 9 angeben, etwa saite 2.".into());
            }
            let number = |n: &i64| MarkParameters::Numeric(*n);
            Wanted::Spread(StringNumber, all.iter().map(number).collect())
        }
        _ => return Ok(None),
    }))
}

/// Führt den Befehl aus, sofern er eines dieser Zeichen meint. Dieselbe
/// Eingabe nimmt es wieder weg.
pub(super) fn command(
    session: &mut DocumentSession,
    lane: Lane,
    slot: usize,
    last: Option<usize>,
    text: &str,
) -> Result<bool> {
    let Some(wanted) = parse(text)? else {
        return Ok(false);
    };
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let own = links::chords(score, &grid, lane)?;
    let end = last.unwrap_or(slot).max(slot);
    let chosen: Vec<_> = own.iter().filter(|c| (slot..=end).contains(&c.0)).collect();
    if chosen.is_empty() {
        return Err("Wähle zuerst eine Note.".into());
    }
    let event = |c: &&links::Chord<'_>| MarkAnchor::Event { event_id: c.2.id() };
    let mut fresh: Vec<(MarkAnchor, MarkParameters)> = Vec::new();
    let kind = match wanted {
        Wanted::Clear(kind) => kind,
        Wanted::Each(kind, text) => {
            let text = MarkParameters::Text(text);
            fresh.extend(chosen.iter().map(|c| (event(c), text.clone())));
            kind
        }
        Wanted::Spread(MarkKind::Sticking, all) => {
            let hands = all.iter().cycle();
            fresh.extend(chosen.iter().zip(hands).map(|(c, h)| (event(c), h.clone())));
            MarkKind::Sticking
        }
        Wanted::Spread(kind, all) => {
            // Ein Akkord zählt von unten, eine Melodie von Ton zu Ton.
            let mut heads = Vec::new();
            for chord in &chosen {
                let mut own: Vec<_> = chord.3.iter().collect();
                own.sort_by_key(|h| h.sounding.semitones());
                let count = if chosen.len() == 1 { own.len() } else { 1 };
                heads.extend(own.into_iter().take(count));
            }
            if all.len() > heads.len() {
                return Err("Hier stehen weniger Töne als Angaben.".into());
            }
            let head = |h: &NoteHead| MarkAnchor::Head { head_id: h.id() };
            fresh.extend(heads.iter().zip(&all).map(|(h, p)| (head(h), p.clone())));
            kind
        }
    };
    let touched = |m: &Mark| {
        m.kind == kind
            && match m.anchor {
                MarkAnchor::Event { event_id } => chosen.iter().any(|c| c.2.id() == event_id),
                MarkAnchor::Head { head_id } => {
                    let own = |c: &&links::Chord<'_>| c.3.iter().any(|h| h.id() == head_id);
                    chosen.iter().any(own)
                }
                _ => false,
            }
    };
    let same = |f: &(MarkAnchor, MarkParameters)| {
        let own = |m: &Mark| m.kind == kind && m.anchor == f.0 && m.parameters == f.1;
        score.marks.iter().any(own)
    };
    let off = !fresh.is_empty() && fresh.iter().all(same);
    let order = session.revision().get().checked_add(1);
    let order = order.ok_or("Revision zu groß")?;
    let staff = score.staff_at(lane.staff).ok_or("Zeile fehlt")?.id();
    let mut list = score.marks.clone();
    if off || fresh.is_empty() {
        list.retain(|m| !touched(m));
        if list.len() == score.marks.len() {
            return Err("Hier steht kein solches Zeichen.".into());
        }
    } else {
        for (anchor, parameters) in fresh {
            // Ein vorhandenes Zeichen behält Kennung und Versatz.
            let old = list
                .iter_mut()
                .find(|m| m.kind == kind && m.anchor == anchor);
            if let Some(old) = old {
                old.parameters = parameters;
                continue;
            }
            let mut mark = Mark::new(id()?, kind, anchor, order)?;
            mark.scope = MarkScope::Staff { staff_id: staff };
            mark.parameters = parameters;
            list.push(mark);
        }
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(true)
}

struct Own {
    id: ObjectId,
    kind: MarkKind,
    text: String,
    /// Zeile, Einsatz und Höhe des Kopfs in halben Linienabständen.
    spot: Option<(usize, End, i8)>,
}
/// Alle Zeichen dieser Art, nach Einsatz und Kopf geordnet.
#[derive(Default)]
pub(super) struct Near {
    list: Vec<Own>,
    at: HashMap<ObjectId, Vec<usize>>,
}
impl Near {
    pub(super) fn read(score: &Score) -> Self {
        let mut all = Self::default();
        for mark in score.marks.iter().filter(|m| KINDS.contains(&m.kind)) {
            let at = match mark.anchor {
                MarkAnchor::Event { event_id } => event_id,
                MarkAnchor::Head { head_id } => head_id,
                _ => continue,
            };
            let text = match &mark.parameters {
                MarkParameters::Text(text) => text.clone(),
                MarkParameters::Numeric(n) => n.to_string(),
                _ => continue,
            };
            all.at.entry(at).or_default().push(all.list.len());
            all.list.push(Own {
                id: mark.id(),
                kind: mark.kind,
                text,
                spot: None,
            });
        }
        all
    }
    fn of(&self, id: ObjectId) -> impl Iterator<Item = &Own> {
        let own = self.at.get(&id).into_iter().flatten();
        own.map(|&i| &self.list[i])
    }
    /// Klammern brauchen Platz vor und hinter dem Akkord.
    pub(super) fn dress(&self, event: ObjectId, entry: &mut velin_layout::Entry) {
        let wrap = self.of(event).find(|o| o.kind == MarkKind::Enclosure);
        entry.wrapped = wrap.is_some();
    }
    /// Namen für das Fenster, wie sie der Befehl annimmt.
    pub(super) fn names(&self, event: ObjectId) -> Vec<String> {
        let name = |o: &Own| match (o.kind, o.text.as_str()) {
            (MarkKind::Enclosure, "round") => Some("einklammern".into()),
            (MarkKind::Enclosure, "bracket-top") => Some("akkordklammer oben".into()),
            (MarkKind::Enclosure, "bracket-bottom") => Some("akkordklammer unten".into()),
            (MarkKind::Enclosure, _) => Some("akkordklammer".into()),
            (MarkKind::Symbol, text) => Some(format!("symbol {text}")),
            (MarkKind::Sticking, text) => Some(format!("handsatz {text}")),
            _ => None,
        };
        self.of(event).filter_map(name).collect()
    }
    /// Merkt sich, wo ein Einsatz und seine Köpfe im Bild stehen.
    pub(super) fn visit(&mut self, event: &Event, steps: &[i8], row: usize, end: End) {
        if self.list.is_empty() {
            return;
        }
        let EventKind::Chord { heads } = &event.kind else {
            return;
        };
        let heads = heads.iter().zip(steps).map(|(h, &s)| (h.id(), s));
        for (own, step) in heads.chain([(event.id(), 0)]) {
            for &index in self.at.get(&own).into_iter().flatten() {
                self.list[index].spot = Some((row, end, step));
            }
        }
    }
    pub(super) fn draw(&self, sheet: &mut Sheet<'_>) -> Vec<Value> {
        let mut result = Vec::new();
        let mut order: Vec<_> = self.list.iter().filter(|o| o.spot.is_some()).collect();
        // Von innen nach außen: Klammer, Saite, Zupfhand, Handsatz, Symbol.
        // In einem Akkord steht das Zeichen des höchsten Tons zuoberst.
        let rank = |k: MarkKind| match k {
            MarkKind::Enclosure => 0,
            MarkKind::Pluck => 1,
            MarkKind::StringNumber => 2,
            MarkKind::Sticking => 3,
            MarkKind::Picture => 5,
            _ => 4,
        };
        order.sort_by_key(|o| {
            let step = o.spot.map_or(0, |s| s.2);
            (rank(o.kind), std::cmp::Reverse(step))
        });
        let mut hands: BTreeMap<(usize, usize), f64> = BTreeMap::new();
        let mut places = Vec::new();
        for own in order {
            let Some((staff, end, _)) = own.spot else {
                continue;
            };
            let Some(chord) = sheet.chord(staff, end) else {
                continue;
            };
            let row = chord.row;
            let middle = chord.x + 0.6 * SPACE;
            let mut mark = json!({"id":own.id.to_string(),"staff":staff,"voice":end.voice,
                "slot":end.slot,"value":own.text});
            let music = fonts::Style::Music as u8;
            match own.kind {
                MarkKind::Enclosure => {
                    mark["kind"] = "enclosure".into();
                    let top = chord.top - 0.75 * SPACE;
                    let bottom = chord.bottom + 0.75 * SPACE;
                    mark["strokes"] = if own.text == "round" {
                        round(row, (chord.left, chord.right), (top, bottom))
                    } else {
                        let (from, to) = (chord.left - 0.85 * SPACE, chord.left - 0.25 * SPACE);
                        let mut all = vec![json!([row, from, top, from, bottom])];
                        if own.text != "bracket-bottom" {
                            all.push(json!([row, from, top, to, top]));
                        }
                        if own.text != "bracket-top" {
                            all.push(json!([row, from, bottom, to, bottom]));
                        }
                        all.into()
                    };
                }
                MarkKind::Symbol => {
                    mark["kind"] = "symbol".into();
                    let below = own.text.strip_suffix(" unten");
                    let Some(symbol) = symbols::named(below.unwrap_or(&own.text)) else {
                        continue;
                    };
                    const EM: f64 = 4. * SPACE;
                    let part = |v: i16| f64::from(v) / 1000. * EM;
                    let (left, right) = (part(symbol.left), part(symbol.right));
                    let from = middle - (left + right) / 2.;
                    let range = (from + left, from + right);
                    let (up, down) = (part(symbol.up), part(symbol.down));
                    let above = below.is_none();
                    let y = sheet.free(staff, row, range, above, (24., up, down));
                    let edge = if above { y - up } else { y + down };
                    sheet.take(staff, row, range, above, edge);
                    mark["y"] = y.into();
                    mark["runs"] = json!([[from, y, EM, symbol.glyph.to_string(), music]]);
                }
                MarkKind::Picture => {
                    let Some((own, height)) = frames::sizes(&own.text) else {
                        continue;
                    };
                    let units = |n: i32| f64::from(n) / 100. * SPACE;
                    let (wide, high) = (units(own.width), units(height));
                    let from = middle - wide / 2.;
                    let range = (from, from + wide);
                    let y = sheet.free(staff, row, range, true, (24., high, 0.));
                    sheet.take(staff, row, range, true, y - high);
                    let resource = own.resource.to_string();
                    mark["kind"] = "picture".into();
                    mark["y"] = y.into();
                    mark["picture"] = json!({"id":resource,"width":own.width});
                    mark["pictures"] = json!([[row, from, y - high, wide, high, resource]]);
                }
                MarkKind::Pluck | MarkKind::StringNumber => {
                    let number = own.kind == MarkKind::StringNumber;
                    mark["kind"] = if number { "string" } else { "pluck" }.into();
                    let glyph = if number {
                        let n = own.text.parse::<u32>().unwrap_or(0);
                        char::from_u32(0xE833 + n.min(9))
                    } else {
                        FINGERS.iter().find(|f| f.0 == own.text).map(|f| f.1)
                    };
                    let Some(glyph) = glyph else { continue };
                    let (size, wide, up, down) = if number {
                        (28., 14.5, 14.5, 0.)
                    } else {
                        (4. * SPACE, 9., 9., 4.)
                    };
                    let from = middle - wide / 2.;
                    // Die zweite und vierte Stimme trägt ihre Zeichen unten.
                    let above = end.voice.is_multiple_of(2);
                    let range = (from, from + wide);
                    let y = sheet.free(staff, row, range, above, (24., up, down));
                    let edge = if above { y - up } else { y + down };
                    sheet.take(staff, row, range, above, edge);
                    mark["y"] = y.into();
                    mark["runs"] = json!([[from, y, size, glyph.to_string(), music]]);
                }
                _ => {
                    mark["kind"] = "sticking".into();
                    let range = (middle - 6., middle + 6.);
                    let y = sheet.free(staff, row, range, false, (36., 11., 1.));
                    let line = hands.entry((staff, row)).or_insert(y);
                    *line = line.max(y);
                    places.push((result.len(), staff, row, middle));
                }
            }
            result.push(mark);
        }
        // Der Handsatz eines Systems steht auf einer Linie.
        for (index, staff, row, middle) in places {
            let y = hands[&(staff, row)];
            let text = result[index]["value"].as_str().unwrap_or("").to_owned();
            let style = fonts::Style::Bold;
            let from = middle - fonts::width(&text, 15., style) / 2.;
            sheet.take(staff, row, (from, from + 12.), false, y + 1.);
            result[index]["y"] = y.into();
            result[index]["runs"] = json!([[from, y, 15., text, style as u8]]);
        }
        result
    }
}
/// Runde Klammern als kurze Striche entlang eines Bogens.
fn round(row: usize, (left, right): (f64, f64), (top, bottom): (f64, f64)) -> Value {
    const STEPS: usize = 12;
    let bulge = (0.11 * (bottom - top)).clamp(3., 9.);
    let mut all = Vec::new();
    for (edge, way) in [(left - 2., -1.), (right + 2., 1.)] {
        let point = |i: usize| {
            let part = i as f64 / STEPS as f64;
            let out = 4. * part * (1. - part) * bulge;
            (edge + way * out, top + part * (bottom - top))
        };
        for i in 0..STEPS {
            let (a, b) = (point(i), point(i + 1));
            all.push(json!([row, a.0, a.1, b.0, b.1]));
        }
    }
    all.into()
}

/// Zeichen einer Note der Datei: am Einsatz und am Kopf.
pub(super) type Found = Vec<(MarkKind, MarkParameters)>;
pub(super) fn read_note(node: &velin_format::xml::Node) -> (Found, Found) {
    let (mut event, mut head) = (Found::new(), Found::new());
    let round = node.child("notehead");
    if round.is_some_and(|n| n.attribute("parentheses") == Some("yes")) {
        event.push((MarkKind::Enclosure, MarkParameters::Text("round".into())));
    }
    for notations in node.all("notations") {
        if let Some(own) = notations.child("non-arpeggiate") {
            let look = match own.attribute("id").unwrap_or("") {
                id if id.starts_with("velin-top-") => "bracket-top",
                id if id.starts_with("velin-bottom-") => "bracket-bottom",
                _ => "bracket",
            };
            event.push((MarkKind::Enclosure, MarkParameters::Text(look.into())));
        }
        for (kind, value) in notations.all("technical").filter_map(guitar::from_xml) {
            let side = if kind == MarkKind::Dive {
                &mut event
            } else {
                &mut head
            };
            side.push((kind, value));
        }
        for own in notations.all("technical").flat_map(|t| &t.children) {
            let text = own.text();
            match own.name.as_str() {
                "other-technical" => {
                    let side = match own.attribute("placement") {
                        Some("below") => " unten",
                        _ => "",
                    };
                    let known = own.attribute("smufl").and_then(rich::from_smufl);
                    if let Some(known) = known {
                        let text = format!("{}{side}", known.name);
                        event.push((MarkKind::Symbol, MarkParameters::Text(text)));
                    } else if ["R", "L", "B"].contains(&text) {
                        event.push((MarkKind::Sticking, MarkParameters::Text(text.into())));
                    }
                }
                "harmonic" => {
                    let kinds = ["natural", "artificial"];
                    let kind = kinds.into_iter().find(|k| own.child(k).is_some());
                    let value = kind.map(|k| MarkParameters::Text(k.into()));
                    head.extend(value.map(|v| (MarkKind::Harmonic, v)));
                }
                "pluck" if FINGERS.iter().any(|f| f.0 == text) => {
                    head.push((MarkKind::Pluck, MarkParameters::Text(text.into())));
                }
                // Mit Bund ist es eine Griffangabe, keine gedruckte Zahl.
                "string"
                    if notations
                        .all("technical")
                        .any(|t| t.child("fret").is_some()) => {}
                "string" | "fingering" => {
                    let kind = if own.name == "string" {
                        (MarkKind::StringNumber, 1..=9)
                    } else {
                        (MarkKind::Fingering, 0..=5)
                    };
                    if let Some(n) = text.parse().ok().filter(|n| kind.1.contains(n)) {
                        head.push((kind.0, MarkParameters::Numeric(n)));
                    }
                }
                _ => {}
            }
        }
    }
    (event, head)
}

/// Angaben für MusicXML je Einsatz oder Kopf: Gruppe und Element.
pub(super) fn written(score: &Score, all: &mut HashMap<ObjectId, Vec<(&'static str, String)>>) {
    for mark in &score.marks {
        let (at, text) = match (mark.anchor, &mark.parameters) {
            (MarkAnchor::Event { event_id }, MarkParameters::Text(text)) => {
                (event_id, text.clone())
            }
            (MarkAnchor::Head { head_id }, MarkParameters::Text(text)) => (head_id, text.clone()),
            (MarkAnchor::Head { head_id }, MarkParameters::Numeric(n)) => (head_id, n.to_string()),
            _ => continue,
        };
        let (group, element) = match mark.kind {
            MarkKind::Enclosure if text == "round" => ("round", String::new()),
            // Welcher Haken fehlt, steht in der freien Kennung.
            MarkKind::Enclosure => {
                let look = text.strip_prefix("bracket-").unwrap_or("");
                ("bracket", look.to_owned())
            }
            MarkKind::Symbol => {
                let below = text.strip_suffix(" unten");
                let Some(own) = symbols::named(below.unwrap_or(&text)) else {
                    continue;
                };
                let side = if below.is_some() { "below" } else { "above" };
                let name = rich::smufl(own);
                (
                    "technical",
                    format!("<other-technical placement=\"{side}\" smufl=\"{name}\"/>"),
                )
            }
            MarkKind::Sticking => (
                "technical",
                format!("<other-technical placement=\"below\">{text}</other-technical>"),
            ),
            MarkKind::Pluck => ("technical", format!("<pluck>{text}</pluck>")),
            MarkKind::StringNumber => ("technical", format!("<string>{text}</string>")),
            MarkKind::Harmonic | MarkKind::Bend | MarkKind::Dive => {
                let Some(own) = guitar::element(mark) else {
                    continue;
                };
                ("technical", own)
            }
            MarkKind::Fingering => ("technical", format!("<fingering>{text}</fingering>")),
            _ => continue,
        };
        all.entry(at).or_default().push((group, element));
    }
}
