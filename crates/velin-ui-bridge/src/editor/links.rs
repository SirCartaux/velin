//! Verbindungen zwischen Tönen: Arpeggio, Glissando, Portamento und
//! Wechseltremolo.
use super::*;
use std::collections::HashMap;
use velin_command::SetMarksCommand;
use velin_layout::{End, Sheet};

/// Was der Befehl meint.
#[derive(Clone, Debug, PartialEq)]
enum Wanted {
    /// Richtung und ob alle Zeilen des Instruments mitgehen.
    Arpeggio(&'static str, bool),
    Glide(&'static str),
    Tremolo(i64),
}
fn parse(text: &str) -> Result<Option<Wanted>> {
    let words: Vec<_> = text.split_whitespace().collect();
    let Some((name, rest)) = words.split_first() else {
        return Ok(None);
    };
    Ok(Some(match (*name, rest) {
        ("arpeggio", rest) => {
            let wide = rest.last() == Some(&"beide");
            let rest = &rest[..rest.len() - usize::from(wide)];
            let way = match rest {
                [] => "",
                ["auf" | "aufwärts" | "up"] => "up",
                ["ab" | "abwärts" | "down"] => "down",
                _ => return Err("Möglich sind: arpeggio, arpeggio auf, arpeggio ab.".into()),
            };
            Wanted::Arpeggio(way, wide)
        }
        ("glissando", []) => Wanted::Glide("glissando"),
        ("portamento", []) => Wanted::Glide("portamento"),
        ("slide", []) => Wanted::Glide("slide"),
        ("wechseltremolo", rest) => {
            let strokes = match rest {
                [] => 3,
                [n] => n.parse().unwrap_or(0),
                _ => 0,
            };
            if !(1..=4).contains(&strokes) {
                return Err("Ein Wechseltremolo hat 1 bis 4 Balken, etwa wechseltremolo 3.".into());
            }
            Wanted::Tremolo(strokes)
        }
        _ => return Ok(None),
    }))
}
pub(super) type Chord<'a> = (usize, usize, &'a Event, &'a [NoteHead]);
/// Alle Akkorde einer Stimme mit Beginn und Ende.
pub(super) fn chords<'a>(
    score: &'a Score,
    grid: &TickGrid<'_>,
    lane: Lane,
) -> Result<Vec<Chord<'a>>> {
    let line = score.staff_at(lane.staff);
    let line = line.ok_or("Diese Notenzeile gibt es nicht.")?;
    let mut list = Vec::new();
    for bar in 0..score.measures.len() {
        for event in lane.at(line, bar)? {
            if let EventKind::Chord { heads } = &event.kind {
                let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                list.push((at, at + grid.duration(event)?, event, heads.as_slice()));
            }
        }
    }
    list.sort_by_key(|c| c.0);
    Ok(list)
}
/// Ob zwei Einsätze ein Wechseltremolo bilden können.
fn pairs(a: &Event, b: &Event) -> bool {
    a.base_value == b.base_value && a.dots == b.dots && a.base_value.exponent() < 0
}

/// Führt den Befehl aus, sofern er eine Verbindung meint.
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
    let own = chords(score, &grid, lane)?;
    let end = last.unwrap_or(slot).max(slot);
    let from = own.partition_point(|c| c.0 < slot);
    let to = own.partition_point(|c| c.0 <= end);
    let chosen = &own[from..to];
    let first = chosen.first().ok_or("Wähle zuerst eine Note.")?;
    let next = if chosen.len() > 1 {
        chosen.last()
    } else {
        own.get(to)
    };
    let order = session.revision().get().checked_add(1);
    let order = order.ok_or("Revision zu groß")?;
    let staff = score.staff_at(lane.staff).ok_or("Zeile fehlt")?.id();
    let mut list = score.marks.clone();
    let make = |kind, anchor, parameters| -> Result<Mark> {
        let mut mark = Mark::new(id()?, kind, anchor, order)?;
        mark.scope = MarkScope::Staff { staff_id: staff };
        mark.parameters = parameters;
        Ok(mark)
    };
    match wanted {
        Wanted::Arpeggio(way, wide) => {
            let way = MarkParameters::Text(way.into());
            let mut fresh = Vec::new();
            for &(at, _, event, heads) in chosen {
                let mut ends = (event.id(), event.id());
                if wide {
                    ends = across(score, &grid, lane.staff, at)?;
                } else if heads.len() < 2 {
                    continue;
                }
                fresh.push(MarkAnchor::EventRange {
                    first: ends.0,
                    last: ends.1,
                });
            }
            if fresh.is_empty() {
                return Err("Ein Arpeggio braucht einen Akkord.".into());
            }
            // Ein gemeinsames Arpeggio lässt sich an jedem seiner Akkorde lösen.
            let same = |m: &Mark, a: &MarkAnchor| {
                m.kind == MarkKind::Arpeggio
                    && m.parameters == way
                    && (m.anchor == *a || (!wide && shares(&m.anchor, a)))
            };
            let on = fresh.iter().all(|a| list.iter().any(|m| same(m, a)));
            // Je Akkord gilt nur ein Arpeggio, auch ein gemeinsames.
            let touched = |m: &Mark| {
                m.kind == MarkKind::Arpeggio && fresh.iter().any(|a| shares(&m.anchor, a))
            };
            list.retain(|m| !touched(m));
            if !on {
                for anchor in fresh {
                    list.push(make(MarkKind::Arpeggio, anchor, way.clone())?);
                }
            }
        }
        Wanted::Glide(name) => {
            // Ohne Bereich geht es zur nächsten Note, sonst von Note zu Note.
            let to = if chosen.len() > 1 { to } else { to + 1 };
            let pairs = own.get(from..to).unwrap_or(&[]).windows(2);
            let mut ends = Vec::new();
            for pair in pairs {
                let mut a: Vec<_> = pair[0].3.iter().collect();
                let mut b: Vec<_> = pair[1].3.iter().collect();
                a.sort_by_key(|h| std::cmp::Reverse(h.sounding.semitones()));
                b.sort_by_key(|h| std::cmp::Reverse(h.sounding.semitones()));
                // Ungleich große Akkorde verbinden ihre obersten Töne.
                let count = if a.len() == b.len() { a.len() } else { 1 };
                ends.extend(a.into_iter().zip(b).take(count));
            }
            if ends.is_empty() {
                return Err("Der Übergang braucht eine zweite Note.".into());
            }
            ends.retain(|(a, b)| a.sounding.semitones() != b.sounding.semitones());
            let kind = MarkParameters::Text(name.into());
            let starts: Vec<_> = match chosen.len() {
                1 => first.3.iter().map(NoteHead::id).collect(),
                n => {
                    let own = chosen[..n - 1].iter().flat_map(|c| c.3);
                    own.map(NoteHead::id).collect()
                }
            };
            let known = |m: &Mark| match m.anchor {
                MarkAnchor::TwoHeads { first, .. } => {
                    m.kind == MarkKind::Glissando && starts.contains(&first)
                }
                _ => false,
            };
            let set = |head: ObjectId| {
                let own = |m: &Mark| {
                    let from =
                        matches!(m.anchor, MarkAnchor::TwoHeads { first, .. } if first == head);
                    from && known(m) && m.parameters == kind
                };
                score.marks.iter().any(own)
            };
            if ends.is_empty() && !list.iter().any(known) {
                return Err("Zwischen gleichen Tönen gibt es keinen Übergang.".into());
            }
            let on = ends.iter().all(|(a, _)| set(a.id()));
            list.retain(|m| !known(m));
            if !on {
                for (a, b) in ends {
                    let anchor = MarkAnchor::TwoHeads {
                        first: a.id(),
                        second: b.id(),
                    };
                    list.push(make(MarkKind::Glissando, anchor, kind.clone())?);
                }
            }
        }
        Wanted::Tremolo(strokes) => {
            let next = next.ok_or("Das Wechseltremolo braucht eine zweite Note.")?;
            if first.1 != next.0
                || !pairs(first.2, next.2)
                || first.2.tuplet_ids != next.2.tuplet_ids
            {
                return Err("Ein Wechseltremolo verbindet zwei gleich lange Nachbarn, kürzer als eine Ganze.".into());
            }
            let ends = [first.2.id(), next.2.id()];
            let strokes = MarkParameters::Numeric(strokes);
            let touches = |m: &Mark| match m.anchor {
                MarkAnchor::EventRange { first, last } => {
                    m.kind == MarkKind::TwoNoteTremolo
                        && (ends.contains(&first) || ends.contains(&last))
                }
                _ => false,
            };
            let on = list.iter().any(|m| touches(m) && m.parameters == strokes);
            list.retain(|m| !touches(m));
            if !on {
                let anchor = MarkAnchor::EventRange {
                    first: ends[0],
                    last: ends[1],
                };
                list.push(make(MarkKind::TwoNoteTremolo, anchor, strokes)?);
            }
        }
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(true)
}
/// Ob zwei Bereiche einen Einsatz teilen.
fn shares(a: &MarkAnchor, b: &MarkAnchor) -> bool {
    match (a, b) {
        (
            MarkAnchor::EventRange { first: a, last: b },
            MarkAnchor::EventRange { first: c, last: d },
        ) => [a, b].contains(&c) || [a, b].contains(&d),
        _ => false,
    }
}
/// Oberster und unterster Akkord eines Instruments an einer Stelle.
fn across(
    score: &Score,
    grid: &TickGrid<'_>,
    staff: usize,
    slot: usize,
) -> Result<(ObjectId, ObjectId)> {
    let mut first = 0;
    for part in &score.instruments {
        let lines = first..first + part.staves.len();
        first = lines.end;
        if !lines.contains(&staff) {
            continue;
        }
        let mut found = Vec::new();
        for line in lines {
            for voice in 0..Lane::VOICES {
                let all = chords(score, grid, Lane { staff: line, voice })?;
                found.extend(all.iter().find(|c| c.0 == slot).map(|c| (line, c.2.id())));
            }
        }
        let (Some(a), Some(b)) = (found.first(), found.last()) else {
            break;
        };
        if a.0 == b.0 {
            return Err("Dafür müssen in mehreren Zeilen Akkorde beginnen.".into());
        }
        return Ok((a.1, b.1));
    }
    Err("Wähle zuerst eine Note.".into())
}

/// Ende einer Verbindung im Bild: Zeile, Stelle und Höhe in halben Abständen.
type Spot = Option<(usize, End, f64)>;
struct Link {
    id: ObjectId,
    kind: MarkKind,
    text: String,
    from: Spot,
    to: Spot,
}
/// Alle Verbindungen eines Stücks, nach Einsatz und Kopf geordnet.
pub(super) struct Links {
    list: Vec<Link>,
    /// Kennung zu Verbindung und ob sie dort beginnt.
    ends: HashMap<ObjectId, Vec<(usize, bool)>>,
    /// Balken eines Wechseltremolos je erstem und zweitem Einsatz.
    pairs: HashMap<ObjectId, (u8, bool)>,
    rolled: std::collections::HashSet<ObjectId>,
    names: HashMap<ObjectId, Vec<String>>,
}
impl Links {
    pub(super) fn read(score: &Score) -> Result<Self> {
        let mut all = Self {
            list: Vec::new(),
            ends: HashMap::new(),
            pairs: HashMap::new(),
            rolled: std::collections::HashSet::new(),
            names: HashMap::new(),
        };
        let mut events = HashMap::new();
        if score
            .marks
            .iter()
            .any(|m| m.kind == MarkKind::TwoNoteTremolo)
        {
            let grid = TickGrid::new(score)?;
            for staff in score.staves() {
                for (bar, measure) in staff.measures.iter().enumerate() {
                    for event in measure.voices.voices.iter().flatten() {
                        let from = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                        let span = (from, from + grid.duration(event)?);
                        events.insert(event.id(), (staff.id(), span, event));
                    }
                }
            }
        }
        for mark in &score.marks {
            let text = match &mark.parameters {
                MarkParameters::Text(text) => text.clone(),
                _ => String::new(),
            };
            let (first, last) = match (mark.kind, mark.anchor) {
                (MarkKind::Arpeggio, MarkAnchor::EventRange { first, last }) => {
                    all.rolled.extend([first, last]);
                    for event in [first, last] {
                        let own = all.names.entry(event).or_default();
                        let name = match text.as_str() {
                            "up" => "arpeggio auf",
                            "down" => "arpeggio ab",
                            _ => "arpeggio",
                        };
                        if !own.iter().any(|n| n == name) {
                            own.push(name.into());
                        }
                    }
                    (first, last)
                }
                (MarkKind::Glissando, MarkAnchor::TwoHeads { first, second }) => (first, second),
                (MarkKind::TwoNoteTremolo, MarkAnchor::EventRange { first, last }) => {
                    let MarkParameters::Numeric(n @ 1..=4) = mark.parameters else {
                        continue;
                    };
                    // Nach dem Kürzen einer Note ruht das Zeichen.
                    let fits = events
                        .get(&first)
                        .zip(events.get(&last))
                        .is_some_and(|(a, b)| {
                            (a.0, a.2.voice) == (b.0, b.2.voice)
                                && a.1.1 == b.1.0
                                && pairs(a.2, b.2)
                        });
                    if fits {
                        all.pairs.insert(first, (n as u8, true));
                        all.pairs.insert(last, (n as u8, false));
                        for event in [first, last] {
                            let own = all.names.entry(event).or_default();
                            own.push(format!("wechseltremolo {n}"));
                        }
                    }
                    continue;
                }
                _ => continue,
            };
            let index = all.list.len();
            all.ends.entry(first).or_default().push((index, true));
            all.ends.entry(last).or_default().push((index, false));
            all.list.push(Link {
                id: mark.id(),
                kind: mark.kind,
                text,
                from: None,
                to: None,
            });
        }
        Ok(all)
    }
    /// Namen für die Oberfläche.
    pub(super) fn names(&self, event: &Event) -> Vec<String> {
        let mut own = self.names.get(&event.id()).cloned().unwrap_or_default();
        if let EventKind::Chord { heads } = &event.kind {
            for head in heads {
                for &(link, first) in self.ends.get(&head.id()).into_iter().flatten() {
                    if first && !own.contains(&self.list[link].text) {
                        own.push(self.list[link].text.clone());
                    }
                }
            }
        }
        own
    }
    /// Überträgt Platzbedarf und Wechseltremolo in den Notensatz.
    pub(super) fn dress(&self, event: ObjectId, entry: &mut velin_layout::Entry) {
        entry.rolled = self.rolled.contains(&event);
        if let Some(&(strokes, first)) = self.pairs.get(&event) {
            // Beide Töne zeigen die Dauer des ganzen Zeichens.
            entry.base += 1;
            entry.doubled = true;
            entry.pair = if first { strokes } else { 0 };
            entry.beam = velin_layout::Beam::Alone;
        }
    }
    /// Merkt sich, wo ein Einsatz und seine Köpfe im Bild stehen.
    pub(super) fn visit(&mut self, event: &Event, steps: &[i8], row: usize, end: End) {
        if self.list.is_empty() {
            return;
        }
        let EventKind::Chord { heads } = &event.kind else {
            return;
        };
        let heads = heads
            .iter()
            .zip(steps)
            .map(|(h, &s)| (h.id(), f64::from(s)));
        let all: Vec<_> = heads.chain([(event.id(), 0.)]).collect();
        for (own, step) in all {
            for &(index, first) in self.ends.get(&own).into_iter().flatten() {
                let place = Some((row, end, step));
                let link = &mut self.list[index];
                if first {
                    link.from = place;
                }
                // Ein Arpeggio über eine Zeile beginnt und endet im selben Akkord.
                if !first {
                    link.to = place;
                }
            }
        }
    }
    /// Linien für die Seite.
    pub(super) fn draw(&self, sheet: &Sheet<'_>) -> Vec<Value> {
        const SPACE: f64 = velin_layout::SPACE;
        let mut result = Vec::new();
        for link in &self.list {
            let (Some(a), Some(b)) = (link.from, link.to) else {
                continue;
            };
            let (Some(first), Some(last)) = (sheet.chord(a.0, a.1), sheet.chord(b.0, b.1)) else {
                continue;
            };
            let mut mark = json!({"id":link.id.to_string(),"staff":a.0,"voice":a.1.voice,
                "slot":a.1.slot,"value":link.text});
            if link.kind == MarkKind::Arpeggio {
                let x = first.left.min(last.left) - 0.95 * SPACE;
                let top = first.top - 0.35 * SPACE;
                let bottom = last.bottom + 0.35 * SPACE;
                mark["kind"] = "arpeggio".into();
                mark["waves"] = json!([[first.row, a.0, x, bottom, b.0, x, top, link.text]]);
                // Unten beginnt die Welle, ihr Pfeil sitzt am Ziel.
                mark["waves"][0] = if link.text == "down" {
                    json!([first.row, a.0, x, top, b.0, x, bottom, "arrow"])
                } else {
                    let arrow = if link.text == "up" { "arrow" } else { "" };
                    json!([first.row, b.0, x, bottom, a.0, x, top, arrow])
                };
            } else {
                mark["kind"] = "glissando".into();
                let (y1, y2) = (a.2 / 2. * SPACE, b.2 / 2. * SPACE);
                let start = (first.x + 1.6 * SPACE, y1);
                let end = (last.left - 0.35 * SPACE, y2);
                let mut lines = Vec::new();
                for row in first.row..=last.row {
                    let (left, right) = sheet.edges(row);
                    let from = if row == first.row {
                        start
                    } else {
                        (left - 6., y2)
                    };
                    let to = if row == last.row {
                        end
                    } else {
                        (right - 6., y1)
                    };
                    if to.0 > from.0 {
                        lines.push((row, from, to));
                    }
                }
                if link.text != "glissando" {
                    let all = lines
                        .iter()
                        .map(|l| json!([l.0, l.1.0, l.1.1, l.2.0, l.2.1]));
                    mark["strokes"] = all.collect::<Vec<_>>().into();
                } else {
                    let all = lines
                        .iter()
                        .map(|l| json!([l.0, a.0, l.1.0, l.1.1, a.0, l.2.0, l.2.1, ""]));
                    mark["waves"] = all.collect::<Vec<_>>().into();
                }
            }
            result.push(mark);
        }
        result
    }
}

/// Angaben für MusicXML je Einsatz oder Kopf: Gruppe und Element.
pub(super) fn written(score: &Score) -> Result<HashMap<ObjectId, Vec<(&'static str, String)>>> {
    let mut all: HashMap<ObjectId, Vec<(&'static str, String)>> = HashMap::new();
    let known = Links::read(score)?;
    let mut number = 0;
    // Klingende Höhen entscheiden zwischen Hammer-on und Pull-off.
    let mut heights = HashMap::new();
    if score.marks.iter().any(|m| m.kind == MarkKind::HammerOn) {
        let bars = score.staves().flat_map(|s| &s.measures);
        for event in bars.flat_map(|m| m.voices.voices.iter().flatten()) {
            if let EventKind::Chord { heads } = &event.kind {
                heights.extend(heads.iter().map(|h| (h.id(), h.sounding.semitones())));
            }
        }
    }
    for mark in &score.marks {
        match (mark.kind, mark.anchor, &mark.parameters) {
            (
                MarkKind::Arpeggio,
                MarkAnchor::EventRange { first, last },
                MarkParameters::Text(way),
            ) => {
                let way = match way.as_str() {
                    "" => String::new(),
                    way => format!(" direction=\"{way}\""),
                };
                number += 1;
                let text = format!("<arpeggiate{way} number=\"{}\"/>", 1 + number % 16);
                all.entry(first).or_default().push(("chord", text.clone()));
                if first != last {
                    all.entry(last).or_default().push(("chord", text));
                }
            }
            (
                MarkKind::Glissando,
                MarkAnchor::TwoHeads { first, second },
                MarkParameters::Text(name),
            ) => {
                number += 1;
                let (tag, line) = if name != "glissando" {
                    ("slide", "solid")
                } else {
                    ("glissando", "wavy")
                };
                for (head, kind) in [(first, "start"), (second, "stop")] {
                    all.entry(head).or_default().push((
                        "head",
                        format!(
                            "<{tag} line-type=\"{line}\" number=\"{}\" type=\"{kind}\"/>",
                            1 + number % 16
                        ),
                    ));
                }
            }
            (MarkKind::HammerOn, MarkAnchor::TwoHeads { first, second }, _) => {
                number += 1;
                let up = heights.get(&second) > heights.get(&first);
                let (tag, letter) = if up {
                    ("hammer-on", "H")
                } else {
                    ("pull-off", "P")
                };
                let number = 1 + number % 6;
                for (head, kind, text) in [(first, "start", letter), (second, "stop", "")] {
                    let text = format!("<{tag} number=\"{number}\" type=\"{kind}\">{text}</{tag}>");
                    all.entry(head).or_default().push(("technical", text));
                }
            }
            _ => {}
        }
    }
    for (event, (strokes, first)) in known.pairs {
        let kind = if first { "start" } else { "stop" };
        let text = format!("<tremolo type=\"{kind}\">{strokes}</tremolo>");
        all.entry(event).or_default().push(("tremolo", text));
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::super::*;
    const E: usize = TickGrid::EIGHTH;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn piece(notes: &[(usize, usize, i32, i32)]) -> Editor {
        let mut e = Editor::new().unwrap();
        for (staff, slot, pitch, length) in notes {
            ok(
                &mut e,
                json!({"op":"insert","staff":staff,"slot":slot * E,"pitch":pitch,"length":length}),
            );
        }
        e
    }
    fn say(e: &mut Editor, slot: usize, text: &str) -> Value {
        ok(
            e,
            json!({"op":"expression","staff":0,"slot":slot * E,"text":text}),
        )
    }
    fn heard(e: &Editor) -> Vec<velin_playback::Note> {
        let score = &e.session.document().scores[0];
        velin_playback::Timeline::piano(score, 0, 1., None)
            .unwrap()
            .notes
    }
    fn mark(state: &Value, kind: &str) -> Value {
        let all = state["marks"].as_array().unwrap();
        all.iter()
            .find(|m| m["kind"] == kind)
            .cloned()
            .unwrap_or_default()
    }
    fn keys(notes: &[velin_playback::Note]) -> Vec<u8> {
        notes.iter().map(|n| n.midi).collect()
    }

    #[test]
    fn arpeggios_roll_up_and_down() {
        let mut e = piece(&[(0, 0, 0, -1), (0, 0, 2, -1), (0, 0, 4, -1)]);
        let state = say(&mut e, 0, "arpeggio auf");
        let wave = mark(&state, "arpeggio")["waves"][0].clone();
        assert!(
            wave[3].as_f64() > wave[6].as_f64() && wave[7] == "arrow",
            "{wave}"
        );
        let up = heard(&e);
        assert_eq!(keys(&up), [60, 64, 67]);
        assert!(up[0].start < up[1].start && up[1].start < up[2].start);
        let state = say(&mut e, 0, "arpeggio ab");
        assert_eq!(state["events"][0]["signs"], json!(["arpeggio ab"]));
        let down = heard(&e);
        assert_eq!(keys(&down), [67, 64, 60]);
        // Alle Töne enden zusammen.
        assert!(down.iter().all(|n| n.end == down[0].end));
        let state = say(&mut e, 0, "arpeggio ab");
        assert!(mark(&state, "arpeggio").is_null());
        assert!(heard(&e).iter().all(|n| n.start == 0));
    }
    #[test]
    fn one_arpeggio_spans_both_staves() {
        let mut e = piece(&[(0, 0, 2, -1), (0, 0, 4, -1), (1, 0, -7, -1), (1, 0, -3, -1)]);
        let state = say(&mut e, 0, "arpeggio beide");
        let wave = mark(&state, "arpeggio")["waves"][0].clone();
        assert_eq!((&wave[1], &wave[4]), (&json!(1), &json!(0)));
        let all = heard(&e);
        assert_eq!(keys(&all), [48, 55, 64, 67]);
        assert!(all.windows(2).all(|p| p[0].start < p[1].start));
        assert_eq!(say(&mut e, 0, "arpeggio beide")["marks"], json!([]));
    }
    #[test]
    fn glissandi_step_and_portamenti_slide() {
        let mut e = piece(&[(0, 0, 0, -1), (0, 4, 4, -1)]);
        let state = say(&mut e, 0, "glissando");
        assert_eq!(
            mark(&state, "glissando")["waves"].as_array().unwrap().len(),
            1
        );
        assert_eq!(keys(&heard(&e)), (60..=67).collect::<Vec<_>>());
        let state = say(&mut e, 0, "portamento");
        assert_eq!(
            mark(&state, "glissando")["strokes"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        let slide = heard(&e);
        assert_eq!((keys(&slide), slide[0].glide), (vec![60, 67], 7));
        // Klänge ohne stufenlose Höhe spielen die Halbtöne.
        assert_eq!(slide[0].steps().len(), 7);
        say(&mut e, 0, "portamento");
        assert_eq!(heard(&e)[0].glide, 0);
    }
    #[test]
    fn two_notes_alternate_within_their_time() {
        let mut e = piece(&[(0, 0, 0, -2), (0, 2, 4, -2), (0, 4, 2, -2)]);
        let whole = heard(&e)[2].start;
        // Sechzehntel zählt man aus.
        say(&mut e, 0, "wechseltremolo 2");
        let all = heard(&e);
        let gaps: Vec<_> = all.windows(2).map(|n| n[1].start - n[0].start).collect();
        assert_eq!(all.len(), 9);
        assert!(gaps[..7].iter().all(|g| g.abs_diff(gaps[0]) < 2));
        assert!(all[..8].iter().all(|n| n.end <= whole) && all[8].start == whole);
        // Ab Zweiunddreißigsteln wechseln die Töne so schnell wie möglich.
        let state = say(&mut e, 0, "wechseltremolo 3");
        assert_eq!(state["events"][0]["signs"], json!(["wechseltremolo 3"]));
        let all = heard(&e);
        let (own, rest) = all.split_at(all.len() - 1);
        assert!((13..=16).contains(&own.len()));
        let gaps: Vec<_> = own.windows(2).map(|n| n[1].start - n[0].start).collect();
        assert!(gaps.iter().max() > gaps.iter().min().map(|g| g + g / 8).as_ref());
        assert!(
            own.iter()
                .enumerate()
                .all(|(i, n)| n.midi == [60, 67][i % 2])
        );
        assert!(own.iter().all(|n| n.end <= whole) && rest[0].start == whole);
        // Beide Köpfe zeigen Halbe mit drei Balken dazwischen.
        let mut fresh = Editor::new().unwrap();
        fresh.session = DocumentSession::new(e.session.document().clone()).unwrap();
        let plan = ok(&mut fresh, json!({"op":"state"}))["plans"][0].clone();
        let count = |c: &str| {
            let all = plan["glyphs"].as_array().unwrap();
            all.iter().filter(|g| g[0] == c).count()
        };
        assert_eq!((count("\u{e0a3}"), count("\u{e0a4}")), (2, 1));
        let thick = plan["lines"].as_array().unwrap().iter();
        assert_eq!(thick.filter(|l| l[4] == 0.5).count(), 3);
        // Eine gekürzte Note löst die Verbindung, ohne dass etwas verstummt.
        ok(
            &mut e,
            json!({"op":"resize","staff":0,"slot":0,"length":-3}),
        );
        assert_eq!(heard(&e).len(), 3);
    }
    #[test]
    fn links_survive_musicxml_and_copies() {
        let mut e = piece(&[
            (0, 0, 0, -2),
            (0, 0, 2, -2),
            (0, 2, 4, -2),
            (0, 4, 0, -2),
            (0, 6, 4, -2),
        ]);
        say(&mut e, 0, "arpeggio ab");
        say(&mut e, 2, "portamento");
        say(&mut e, 4, "wechseltremolo 2");
        let text = musicxml::export(e.session.document()).unwrap();
        let source = velin_format::xml::parse(&text).unwrap();
        let (mut back, notes) = musicxml::import(&source).unwrap();
        assert!(notes.is_empty(), "{notes:?}");
        let signs = |e: &mut Editor| {
            let state = ok(e, json!({"op":"state"}));
            let all = state["events"].as_array().unwrap().iter();
            all.map(|e| (e["ticks"].clone(), e["signs"].clone()))
                .collect::<Vec<_>>()
        };
        assert_eq!(signs(&mut back), signs(&mut e));
        let tones = |e: &Editor| {
            let all = heard(e).into_iter();
            all.map(|n| (n.start, n.end, n.midi, n.glide))
                .collect::<Vec<_>>()
        };
        assert_eq!(tones(&back), tones(&e));
        ok(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":6 * E}));
        ok(&mut e, json!({"op":"paste","staff":0,"slot":8 * E}));
        let all = signs(&mut e);
        assert_eq!(all[..4], all[4..]);
    }
}
