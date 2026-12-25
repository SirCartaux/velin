//! Spieltechniken auf Saiten: Bindungen, Flageolett, Bendings und Hebel. Sie
//! stehen in der Notenzeile und in jeder gekoppelten Zeile, auch als Tabulatur.
use super::*;
use std::collections::HashMap;
use velin_command::SetMarksCommand;
use velin_layout::{End, Outline, SPACE, Sheet};
use velin_playback::bend::{Bend, Shape};

pub(super) const KINDS: [MarkKind; 4] = [
    MarkKind::HammerOn,
    MarkKind::Harmonic,
    MarkKind::Bend,
    MarkKind::Dive,
];
const SIZE: f64 = 14.;

enum Wanted {
    Hammer,
    Each(MarkKind, String),
    Clear(MarkKind),
}
/// Abstand in Ganztönen als Cent, ohne Angabe ein Ganzton.
fn amount(text: &str) -> Option<u16> {
    let text = text.trim().replace(',', ".");
    if text.is_empty() {
        return Some(200);
    }
    let one = |part: &str| -> Option<f64> {
        Some(match part {
            "¼" => 0.25,
            "½" => 0.5,
            "¾" => 0.75,
            _ => match part.split_once('/') {
                Some((a, b)) => a.parse::<f64>().ok()? / b.parse::<f64>().ok()?,
                None => part.parse().ok()?,
            },
        })
    };
    let sum: f64 = text.split_whitespace().map(one).sum::<Option<f64>>()?;
    let quarters = sum * 4.;
    let fits = quarters.fract() == 0. && (1. ..=24.).contains(&quarters);
    fits.then_some((quarters * 50.) as u16)
}
/// Cent als Ganztöne, etwa „1½“.
fn tones(cents: u16) -> String {
    let part = ["", "¼", "½", "¾"][usize::from(cents / 50 % 4)];
    match cents / 200 {
        0 if !part.is_empty() => part.to_owned(),
        n => format!("{n}{part}"),
    }
}
fn parse(text: &str) -> Result<Option<Wanted>> {
    let (name, rest) = text.split_once(' ').unwrap_or((text, ""));
    let (mut rest, mut back) = (rest.trim(), false);
    for word in ["zurück", "release"] {
        if let Some(own) = rest.strip_suffix(word) {
            (rest, back) = (own.trim(), true);
        }
    }
    let stay = rest.strip_suffix("hinab");
    let shape = match (name, back) {
        ("bend" | "bending", false) => Shape::Up,
        ("bend" | "bending", true) => Shape::Return,
        ("prebend" | "vorziehen", false) => Shape::Held,
        ("prebend" | "vorziehen", true) => Shape::Fall,
        ("dive", _) if stay.is_some() => Shape::Sink,
        ("dive", _) => Shape::Dive,
        _ => {
            return Ok(Some(match text {
                "hammer" | "hammer-on" | "pull-off" | "bindung" => Wanted::Hammer,
                "flageolett natürlich" | "natürliches flageolett" | "n.h." => {
                    Wanted::Each(MarkKind::Harmonic, "natural".into())
                }
                "flageolett künstlich" | "künstliches flageolett" | "a.h." => {
                    Wanted::Each(MarkKind::Harmonic, "artificial".into())
                }
                "ohne bindung" => Wanted::Clear(MarkKind::HammerOn),
                "ohne flageolett" => Wanted::Clear(MarkKind::Harmonic),
                "ohne bend" | "ohne bending" => Wanted::Clear(MarkKind::Bend),
                "ohne dive" => Wanted::Clear(MarkKind::Dive),
                _ => return Ok(None),
            }));
        }
    };
    let cents = amount(stay.unwrap_or(rest)).ok_or(
        "Der Abstand steht in Ganztönen von 1/4 bis 6, etwa bend 1/2, bend 1 zurück oder dive 2.",
    )?;
    let kind = match shape {
        Shape::Dive | Shape::Sink => MarkKind::Dive,
        _ => MarkKind::Bend,
    };
    Ok(Some(Wanted::Each(kind, Bend { shape, cents }.text())))
}
/// Wortlaut, mit dem der Befehl dasselbe noch einmal setzt oder entfernt.
fn name(kind: MarkKind, text: &str) -> String {
    let bend = Bend::parse(text);
    match (kind, bend) {
        (MarkKind::HammerOn, _) => "hammer".into(),
        (MarkKind::Harmonic, _) if text == "natural" => "flageolett natürlich".into(),
        (MarkKind::Harmonic, _) => "flageolett künstlich".into(),
        (_, Some(Bend { shape, cents })) => {
            let (quarters, whole) = (cents / 50 % 4, cents / 200);
            let part = ["", "1/4", "1/2", "3/4"][usize::from(quarters)];
            let far = match (whole, part) {
                (0, part) => part.to_owned(),
                (n, "") => n.to_string(),
                (n, part) => format!("{n} {part}"),
            };
            match shape {
                Shape::Up => format!("bend {far}"),
                Shape::Return => format!("bend {far} zurück"),
                Shape::Held => format!("prebend {far}"),
                Shape::Fall => format!("prebend {far} zurück"),
                Shape::Dive => format!("dive {far}"),
                Shape::Sink => format!("dive {far} hinab"),
            }
        }
        _ => String::new(),
    }
}
/// Ein einzelner Ton des Akkords nach seiner Saite.
#[derive(Clone, Copy, Default, Deserialize)]
pub(super) struct Only {
    #[serde(default)]
    string: Option<usize>,
}
impl Only {
    fn head<'a>(self, score: &Score, chord: &links::Chord<'a>) -> Option<&'a NoteHead> {
        let string = self.string?;
        let places = fret::of_event(score, chord.2, chord.3);
        let at = places.iter().position(|p| p.is_some_and(|p| p.0 == string));
        at.map(|i| &chord.3[i])
    }
}
fn highest(heads: &[NoteHead]) -> Option<&NoteHead> {
    heads.iter().max_by_key(|h| h.sounding.semitones())
}
/// Köpfe zweier Einsätze, die auf derselben Saite liegen. Ohne Griffbrett
/// verbindet die Bindung die obersten Töne.
fn joined(
    score: &Score,
    a: &links::Chord<'_>,
    b: &links::Chord<'_>,
) -> Result<Vec<(ObjectId, ObjectId)>> {
    let places = |c: &links::Chord<'_>| fret::of_event(score, c.2, c.3);
    let (from, to) = (places(a), places(b));
    if from.iter().chain(&to).all(Option::is_none) {
        let ends = highest(a.3).zip(highest(b.3));
        return Ok(ends.map(|(a, b)| (a.id(), b.id())).into_iter().collect());
    }
    let mut all = Vec::new();
    for (head, place) in a.3.iter().zip(&from) {
        let Some((string, fret)) = place else {
            continue;
        };
        let same = |p: &&Option<(usize, u8)>| p.is_some_and(|p| p.0 == *string && p.1 != *fret);
        if let Some(i) = to.iter().position(|p| same(&p)) {
            all.push((head.id(), b.3[i].id()));
        }
    }
    if all.is_empty() {
        return Err("Hammer-on und Pull-off verbinden zwei Bünde derselben Saite. ⇧↑ und ⇧↓ in der Tabulatur legen einen Ton auf eine andere.".into());
    }
    Ok(all)
}
pub(super) fn command(
    session: &mut DocumentSession,
    lane: Lane,
    slot: usize,
    last: Option<usize>,
    text: &str,
    only: Only,
) -> Result<bool> {
    let Some(wanted) = parse(text.trim())? else {
        return Ok(false);
    };
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let own = links::chords(score, &grid, lane)?;
    let end = last.unwrap_or(slot).max(slot);
    let from = own.partition_point(|c| c.0 < slot);
    let to = own.partition_point(|c| c.0 <= end);
    let chosen = &own[from..to];
    if chosen.is_empty() {
        return Err("Wähle zuerst eine Note.".into());
    }
    let mut fresh: Vec<(MarkAnchor, MarkParameters)> = Vec::new();
    let kind = match wanted {
        Wanted::Clear(kind) => kind,
        Wanted::Hammer => {
            // Eine einzelne Note verbindet sich mit der nächsten.
            let to = if chosen.len() > 1 { to } else { to + 1 };
            let pairs = own.get(from..to).unwrap_or(&[]).windows(2);
            for pair in pairs {
                for (first, second) in joined(score, &pair[0], &pair[1])? {
                    let anchor = MarkAnchor::TwoHeads { first, second };
                    fresh.push((anchor, MarkParameters::None));
                }
            }
            if fresh.is_empty() {
                return Err("Die Bindung braucht eine zweite Note.".into());
            }
            MarkKind::HammerOn
        }
        Wanted::Each(kind, text) => {
            let value = MarkParameters::Text(text.clone());
            for chord in chosen {
                let head = |h: &NoteHead| MarkAnchor::Head { head_id: h.id() };
                match kind {
                    MarkKind::Dive => {
                        let event_id = chord.2.id();
                        fresh.push((MarkAnchor::Event { event_id }, value.clone()));
                    }
                    MarkKind::Bend => {
                        let own = only.head(score, chord).or(highest(chord.3));
                        fresh.extend(own.map(|h| (head(h), value.clone())));
                    }
                    _ => {
                        if text == "natural" {
                            open(score, lane.staff, grid.locate(chord.0)?.0, chord.3)?;
                        }
                        fresh.extend(chord.3.iter().map(|h| (head(h), value.clone())));
                    }
                }
            }
            kind
        }
    };
    let heads: Vec<ObjectId> = chosen
        .iter()
        .flat_map(|c| c.3.iter().map(NoteHead::id).chain([c.2.id()]))
        .collect();
    let starts: Vec<_> = fresh.iter().filter_map(|f| start(&f.0)).collect();
    let touched = |m: &Mark| {
        let own = start(&m.anchor);
        m.kind == kind && own.is_some_and(|s| heads.contains(&s) || starts.contains(&s))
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
    list.retain(|m| !touched(m));
    if off || fresh.is_empty() {
        if list.len() == score.marks.len() {
            return Err("Hier steht kein solches Zeichen.".into());
        }
    } else {
        for (anchor, parameters) in fresh {
            // Ein vorhandenes Zeichen behält Kennung und Versatz.
            let old = score.marks.iter();
            let old = old.filter(|m| touched(m)).find(|m| m.anchor == anchor);
            let mut mark = match old {
                Some(old) => old.clone(),
                None => Mark::new(id()?, kind, anchor, order)?,
            };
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
fn start(anchor: &MarkAnchor) -> Option<ObjectId> {
    match *anchor {
        MarkAnchor::Head { head_id } => Some(head_id),
        MarkAnchor::Event { event_id } => Some(event_id),
        MarkAnchor::TwoHeads { first, .. } => Some(first),
        _ => None,
    }
}
/// Prüft, ob an allen Stellen ein natürliches Flageolett liegt.
fn open(score: &Score, staff: usize, bar: usize, heads: &[NoteHead]) -> Result<()> {
    let board = velin_tuning::Board::at(score, staff, bar);
    let board = board.ok_or("Dieses Instrument hat kein Griffbrett.")?;
    let fits = |p: &Option<(usize, u8)>| p.is_some_and(|p| board.natural(p.1).is_some());
    if board.places(heads).iter().all(fits) {
        return Ok(());
    }
    Err("Natürliche Flageoletts liegen über den Bünden 3, 4, 5, 7, 9, 12, 16, 19 und 24.".into())
}

struct Spot {
    row: usize,
    end: End,
    /// Höhe des Kopfs oder der Zahl gegen die Zeilenmitte.
    y: f64,
    /// Klingende Höhe für die Richtung.
    pitch: Rational64,
    tab: bool,
}
struct Own {
    id: ObjectId,
    kind: MarkKind,
    text: String,
    from: Vec<Spot>,
    to: Vec<Spot>,
}
#[derive(Default)]
pub(super) struct Guitar {
    list: Vec<Own>,
    /// Kennung zu Zeichen und ob es dort beginnt.
    at: HashMap<ObjectId, Vec<(usize, bool)>>,
}
impl Guitar {
    pub(super) fn read(score: &Score) -> Self {
        let mut all = Self::default();
        let known = |m: &&Mark| KINDS.contains(&m.kind) || m.kind == MarkKind::Glissando;
        for mark in score.marks.iter().filter(known) {
            let index = all.list.len();
            let Some(first) = start(&mark.anchor) else {
                continue;
            };
            all.at.entry(first).or_default().push((index, true));
            if let MarkAnchor::TwoHeads { second, .. } = mark.anchor {
                all.at.entry(second).or_default().push((index, false));
            }
            let text = match &mark.parameters {
                MarkParameters::Text(text) => text.clone(),
                _ => String::new(),
            };
            all.list.push(Own {
                id: mark.id(),
                kind: mark.kind,
                text,
                from: Vec::new(),
                to: Vec::new(),
            });
        }
        all
    }
    fn begins(&self, id: ObjectId) -> impl Iterator<Item = &Own> {
        let own = self.at.get(&id).into_iter().flatten();
        own.filter(|o| o.1).map(|o| &self.list[o.0])
    }
    /// Namen für das Fenster, wie sie der Befehl annimmt.
    pub(super) fn names(&self, event: &Event) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        if self.list.is_empty() {
            return all;
        }
        let heads = match &event.kind {
            EventKind::Chord { heads } => heads.as_slice(),
            EventKind::Rest(_) => &[],
        };
        for id in heads.iter().map(NoteHead::id).chain([event.id()]) {
            let own = self.begins(id).filter(|o| KINDS.contains(&o.kind));
            for name in own.map(|o| name(o.kind, &o.text)) {
                if !all.contains(&name) {
                    all.push(name);
                }
            }
        }
        all
    }
    /// Ob ein Kopf ein Flageolett ist und ob ein natürliches.
    pub(super) fn harmonic(&self, head: ObjectId) -> Option<bool> {
        let own = self.begins(head).find(|o| o.kind == MarkKind::Harmonic)?;
        Some(own.text == "natural")
    }
    /// Merkt sich je Zeile, wo ein Einsatz und seine Köpfe stehen.
    pub(super) fn visit(
        &mut self,
        event: &Event,
        heights: &[f64],
        row: usize,
        end: End,
        tab: bool,
    ) {
        if self.list.is_empty() {
            return;
        }
        let EventKind::Chord { heads } = &event.kind else {
            return;
        };
        let top = heights.iter().copied().fold(f64::INFINITY, f64::min);
        let own = heads.iter().zip(heights);
        let own = own.map(|(h, &y)| (h.id(), y, h.sounding.semitones()));
        for (id, y, pitch) in own.chain([(event.id(), top, Rational64::ZERO)]) {
            for &(index, first) in self.at.get(&id).into_iter().flatten() {
                let spot = Spot {
                    row,
                    end,
                    y,
                    pitch,
                    tab,
                };
                let own = &mut self.list[index];
                if first { &mut own.from } else { &mut own.to }.push(spot);
            }
        }
    }
    pub(super) fn draw(&self, sheet: &mut Sheet<'_>) -> Vec<Value> {
        let mut result = Vec::new();
        // Von innen nach außen: Bogen, Flageolett, Bending, Hebel.
        for kind in [
            MarkKind::HammerOn,
            MarkKind::Glissando,
            MarkKind::Harmonic,
            MarkKind::Bend,
            MarkKind::Dive,
        ] {
            for own in self.list.iter().filter(|o| o.kind == kind) {
                for (i, spot) in own.from.iter().enumerate() {
                    // Den Übergang der Notenzeile zeichnen die Verbindungen.
                    if kind == MarkKind::Glissando && !spot.tab {
                        continue;
                    }
                    let drawn = match kind {
                        MarkKind::HammerOn | MarkKind::Glissando => {
                            let to = own.to.iter().find(|t| t.row == spot.row);
                            to.and_then(|to| between(sheet, kind, spot, to))
                        }
                        _ => single(sheet, own, spot),
                    };
                    let Some(mut mark) = drawn else { continue };
                    mark["id"] = own.id.to_string().into();
                    mark["staff"] = spot.row.into();
                    mark["voice"] = spot.end.voice.into();
                    mark["slot"] = spot.end.slot.into();
                    mark["value"] = own.text.clone().into();
                    if i > 0 {
                        mark["echo"] = true.into();
                    }
                    result.push(mark);
                }
            }
        }
        result
    }
}
fn write(text: &str, (middle, y): (f64, f64), style: fonts::Style) -> Value {
    let width = fonts::width(text, SIZE, style);
    json!([[middle - width / 2., y, SIZE, text, style as u8]])
}
/// Bogen mit Buchstabe oder Linie zwischen zwei Zahlen.
fn between(sheet: &mut Sheet<'_>, kind: MarkKind, from: &Spot, to: &Spot) -> Option<Value> {
    let up = to.pitch > from.pitch;
    if kind == MarkKind::Glissando {
        let (a, b) = (
            sheet.chord(from.row, from.end)?,
            sheet.chord(to.row, to.end)?,
        );
        // Auf einer Saite zeigt die Schräge die Richtung.
        let tilt = if up { 0.45 * SPACE } else { -0.45 * SPACE };
        let mut lines = Vec::new();
        for row in a.row..=b.row {
            let (left, right) = sheet.edges(row);
            let x1 = if row == a.row {
                a.right + 0.45 * SPACE
            } else {
                left - 6.
            };
            let x2 = if row == b.row {
                b.left - 0.25 * SPACE
            } else {
                right - 6.
            };
            if x2 > x1 {
                lines.push(json!([row, x1, from.y + tilt, x2, to.y - tilt]));
            }
        }
        return Some(json!({"kind":"glissando","strokes":lines}));
    }
    let arcs = sheet.slur(from.row, from.end, to.end, None, None);
    let first = arcs.first()?;
    let above = first.height < 0.;
    let middle = (first.from.0 + first.to.0) / 2.;
    let peak = (first.from.1 + first.to.1) / 2. + first.height;
    let y = if above { peak - 3. } else { peak + 13. };
    let edge = if above { y - 11. } else { y + 1. };
    sheet.take(from.row, first.row, (middle - 6., middle + 6.), above, edge);
    let row = first.row;
    let mut runs = write(if up { "H" } else { "P" }, (middle, y), fonts::Style::Roman);
    runs[0].as_array_mut()?.push(row.into());
    let arcs: Vec<_> = arcs
        .iter()
        .map(|a| json!([a.row, a.from.0, a.from.1, a.to.0, a.to.1, a.height]))
        .collect();
    Some(json!({"kind":"hammer","arcs":arcs,"runs":runs,"up":up}))
}
fn single(sheet: &mut Sheet<'_>, own: &Own, spot: &Spot) -> Option<Value> {
    let chord = sheet.chord(spot.row, spot.end)?;
    let middle = chord.x + 0.6 * SPACE;
    let mut mark = json!({});
    if own.kind == MarkKind::Harmonic {
        let text = if own.text == "natural" {
            "N.H."
        } else {
            "A.H."
        };
        let half = fonts::width(text, SIZE, fonts::Style::Italic) / 2.;
        let range = (middle - half, middle + half);
        let y = sheet.free(spot.row, chord.row, range, true, (24., 11., 1.));
        sheet.take(spot.row, chord.row, range, true, y - 11.);
        mark["kind"] = "harmonic".into();
        mark["y"] = y.into();
        mark["runs"] = write(text, (middle, y), fonts::Style::Italic);
        return Some(mark);
    }
    let bend = Bend::parse(&own.text)?;
    let label = tones(bend.cents);
    if own.kind == MarkKind::Dive {
        let label = format!("−{label}");
        let (from, wide, high) = (chord.x, 3. * SPACE, 1.5 * SPACE);
        let range = (from, from + wide);
        let y = sheet.free(spot.row, chord.row, range, true, (24., high + 15., 0.));
        sheet.take(spot.row, chord.row, range, true, y - high - 15.);
        let row = chord.row;
        let deep = from + wide / 2.;
        mark["kind"] = "dive".into();
        mark["y"] = y.into();
        mark["strokes"] = match bend.shape {
            Shape::Dive => json!([
                [row, from, y - high, deep, y],
                [row, deep, y, from + wide, y - high]
            ]),
            _ => json!([[row, from, y - high, from + wide, y]]),
        };
        mark["runs"] = write(&label, (deep, y - high - 4.), fonts::Style::Roman);
        return Some(mark);
    }
    let (strokes, tip) = curve(sheet, spot, &chord, bend.shape);
    mark["kind"] = "bend".into();
    mark["y"] = tip.1.into();
    mark["strokes"] = strokes.into();
    mark["runs"] = write(&label, (tip.0, tip.1 - 4.), fonts::Style::Roman);
    Some(mark)
}
/// Pfeil eines Bendings aus kurzen Strichen und seine Spitze.
fn curve(
    sheet: &mut Sheet<'_>,
    spot: &Spot,
    chord: &Outline,
    shape: Shape,
) -> (Vec<Value>, (f64, f64)) {
    const STEPS: usize = 10;
    let row = chord.row;
    let early = matches!(shape, Shape::Held | Shape::Fall);
    let from = chord.right + 0.3 * SPACE;
    // Vorgezogen steht der Pfeil über dem Ton, sonst daneben.
    let x = if early {
        chord.x + 0.6 * SPACE
    } else {
        from + 1.2 * SPACE
    };
    let back = matches!(shape, Shape::Return | Shape::Fall);
    let end = x + if back { 1.6 * SPACE } else { 0. };
    let range = (from.min(x - 8.), (x + 8.).max(end));
    let least = if spot.tab { 26. } else { 34. };
    let tip = sheet.free(spot.row, row, range, true, (least, 16., 0.)) - 2.;
    sheet.take(spot.row, row, range, true, tip - 16.);
    let mut all = Vec::new();
    let mut arch = |(x1, y1): (f64, f64), (cx, cy): (f64, f64), (x2, y2): (f64, f64)| {
        let point = |i: usize| {
            let t = i as f64 / STEPS as f64;
            let mix = |a: f64, b: f64, c: f64| {
                (1. - t) * (1. - t) * a + 2. * t * (1. - t) * b + t * t * c
            };
            (mix(x1, cx, x2), mix(y1, cy, y2))
        };
        for i in 0..STEPS {
            let (a, b) = (point(i), point(i + 1));
            all.push(json!([row, a.0, a.1, b.0, b.1]));
        }
        // Spitze in Laufrichtung, immer senkrecht.
        let way = if y2 < y1 { 1. } else { -1. };
        for side in [-0.32, 0.32] {
            all.push(json!([
                row,
                x2 + side * SPACE,
                y2 + way * 0.6 * SPACE,
                x2,
                y2
            ]));
        }
    };
    if early {
        let clear = if spot.tab { 1. } else { 0.7 };
        let foot = (spot.y.min(chord.top) - clear * SPACE).max(tip + 6.);
        arch((x, foot), (x, (foot + tip) / 2.), (x, tip));
    } else {
        arch((from, spot.y), (x, spot.y), (x, tip));
    }
    if back {
        arch((x, tip), (end, tip), (end, spot.y.max(tip + 10.)));
    }
    (all, (x, tip))
}

/// Angabe für MusicXML am Einsatz oder Kopf.
pub(super) fn element(mark: &Mark) -> Option<String> {
    let MarkParameters::Text(text) = &mark.parameters else {
        return None;
    };
    if mark.kind == MarkKind::Harmonic {
        return Some(format!("<harmonic><{text}/></harmonic>"));
    }
    let bend = Bend::parse(text)?;
    let far = f64::from(bend.cents) / 100.;
    let one = |by: f64, more: &str| format!("<bend><bend-alter>{by}</bend-alter>{more}</bend>");
    Some(match bend.shape {
        Shape::Up => one(far, ""),
        Shape::Return => one(far, "") + &one(-far, "<release/>"),
        Shape::Held => one(far, "<pre-bend/>"),
        Shape::Fall => one(far, "<pre-bend/>") + &one(-far, "<release/>"),
        Shape::Dive => {
            let bar = "<with-bar>dip</with-bar>";
            one(-far, bar) + &one(far, &format!("<release/>{bar}"))
        }
        Shape::Sink => one(-far, "<with-bar>dive</with-bar>"),
    })
}
/// Bending oder Hebel aus den Angaben einer Note.
pub(super) fn from_xml(technical: &velin_format::xml::Node) -> Option<(MarkKind, MarkParameters)> {
    let own: Vec<_> = technical.all("bend").collect();
    let first = own.first()?;
    let far = first.number::<f64>("bend-alter")?;
    let back = own.len() > 1;
    let cents = (far.abs() * 100.).round() as u16;
    let (kind, shape) = match (
        first.child("with-bar").is_some() || far < 0.,
        first.child("pre-bend"),
    ) {
        (true, _) if back => (MarkKind::Dive, Shape::Dive),
        (true, _) => (MarkKind::Dive, Shape::Sink),
        (_, Some(_)) if back => (MarkKind::Bend, Shape::Fall),
        (_, Some(_)) => (MarkKind::Bend, Shape::Held),
        _ if back => (MarkKind::Bend, Shape::Return),
        _ => (MarkKind::Bend, Shape::Up),
    };
    let text = Bend { shape, cents }.text();
    Bend::parse(&text)?;
    Some((kind, MarkParameters::Text(text)))
}
