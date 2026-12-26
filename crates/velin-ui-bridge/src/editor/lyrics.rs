//! Liedtext: eine Silbe je Strophe und Note. Leerzeichen trennt Wörter,
//! Bindestrich Silben, Unterstrich verlängert, ein Zeilenumbruch beginnt die
//! nächste Strophe an derselben Stelle. Pausen und gehaltene Töne zählen nicht.
//! Text in der Schreibweise von LilyPond erkennt das Feld von selbst.
use super::*;
use std::collections::BTreeMap;
use velin_command::SetMarksCommand;
use velin_layout::Sheet;

pub(super) const SIZE: f64 = 17.;
/// Abstand zweier Strophen.
const LINE: f64 = 21.;

#[derive(Deserialize)]
pub(super) struct Lyrics {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    #[serde(default = "first_verse")]
    verse: u8,
    text: String,
}
#[derive(Deserialize)]
pub(super) struct Export {
    #[serde(flatten)]
    lane: Lane,
    #[serde(default)]
    slot: usize,
    /// Beginn der letzten Note, sonst bis zum Schluss.
    #[serde(default)]
    last: Option<usize>,
}
const fn first_verse() -> u8 {
    1
}
#[derive(Debug, Default, PartialEq, Clone)]
pub(super) struct Item {
    pub text: String,
    pub hyphen: bool,
    pub extend: bool,
}
/// Zerlegt eine Zeile. Leere Teile halten nur den Platz einer Note.
fn split(line: &str) -> Vec<Item> {
    let mut items = Vec::new();
    let mut item = Item::default();
    let mut open = false;
    for c in line.chars() {
        match c {
            ' ' | '\t' => {
                if open {
                    items.push(std::mem::take(&mut item));
                }
                open = false;
            }
            '-' if !item.text.is_empty() => {
                item.hyphen = true;
                items.push(std::mem::take(&mut item));
                open = false;
            }
            '_' => {
                item.extend = true;
                items.push(std::mem::take(&mut item));
                open = false;
            }
            // Verbindet mehrere Wörter unter einer Note.
            '~' => item.text.push('\u{a0}'),
            _ => {
                item.text.push(c);
                open = true;
            }
        }
    }
    if open || !item.text.is_empty() {
        items.push(item);
    }
    items
}

/// Alle Töne einer Stimme, die eine Silbe tragen können.
fn notes(score: &Score, lane: Lane) -> Result<Vec<(usize, usize, ObjectId)>> {
    let grid = TickGrid::new(score)?;
    let ties = notes::Ties::new(score);
    let line = score.staff_at(lane.staff);
    let line = line.ok_or("Diese Notenzeile gibt es nicht.")?;
    let mut result = Vec::new();
    for bar in 0..score.measures.len() {
        for event in lane.at(line, bar)? {
            let EventKind::Chord { heads } = &event.kind else {
                continue;
            };
            let start = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
            let held = heads.iter().all(|h| ties.reaches(h.id()));
            result.push((start, start + grid.duration(event)?, held, event.id()));
        }
    }
    result.sort_by_key(|n| n.0);
    // Ein gehaltener Ton verlängert den Ton davor.
    let mut own: Vec<(usize, usize, ObjectId)> = Vec::with_capacity(result.len());
    for (start, end, held, id) in result {
        match own.last_mut() {
            Some(last) if held && last.1 == start => last.1 = end,
            _ => own.push((start, end, id)),
        }
    }
    Ok(own)
}

/// Zeiträume der Bögen einer Stimme. Nur ihr erster Ton trägt bei LilyPond
/// eine Silbe.
fn melismata(score: &Score, lane: Lane) -> Result<Vec<(usize, usize)>> {
    let grid = TickGrid::new(score)?;
    let line = score.staff_at(lane.staff);
    let line = line.ok_or("Diese Notenzeile gibt es nicht.")?;
    let mut at = BTreeMap::new();
    for bar in 0..score.measures.len() {
        for event in lane.at(line, bar)? {
            let start = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
            at.insert(event.id(), start);
        }
    }
    let slurs = score.marks.iter().filter(|m| m.kind == MarkKind::Slur);
    let slurs = slurs.filter_map(|m| match m.anchor {
        MarkAnchor::EventRange { first, last } => Some((*at.get(&first)?, *at.get(&last)?)),
        _ => None,
    });
    Ok(slurs.collect())
}
fn slurred(slurs: &[(usize, usize)], slot: usize) -> bool {
    slurs.iter().any(|s| s.0 < slot && slot <= s.1)
}
/// Alle Strophen einer Stimme als Text für LilyPond.
pub(super) fn export(score: &Score, wanted: &Export) -> Result<Value> {
    let last = wanted.last.unwrap_or(usize::MAX);
    let mut notes = notes(score, wanted.lane)?;
    notes.retain(|n| (wanted.slot..=last).contains(&n.0));
    let texts = Texts::read(score);
    let own = |event: &ObjectId, verse: u8| {
        let own = texts.by_event.get(event).into_iter().flatten();
        own.map(|s| s.1).find(|s| s.verse == verse)
    };
    let slurs = melismata(score, wanted.lane)?;
    let inner = |n: &(usize, usize, ObjectId)| slurred(&slurs, n.0);
    // Singt jemand auch unter einem Bogen Silben, zählt jede Note.
    let free = notes
        .iter()
        .any(|n| inner(n) && texts.by_event.contains_key(&n.2));
    if !free {
        notes.retain(|n| !inner(n));
    }
    let mut out = String::new();
    for verse in 1..=9 {
        let mut all: Vec<_> = notes.iter().map(|n| own(&n.2, verse)).collect();
        // Hinter der letzten Silbe braucht es keine Platzhalter.
        let end = all.iter().rposition(Option::is_some);
        all.truncate(end.map_or(0, |at| at + 1));
        if !all.is_empty() {
            out.push_str(&lily::verse(&all, free));
        }
    }
    if out.is_empty() {
        return Err("Hier steht kein Liedtext.".into());
    }
    Ok(json!({"text":out}))
}
/// Schreibt Silben ab `slot` und meldet die nächste Stelle samt Rest.
pub(super) fn write(session: &mut DocumentSession, wanted: &Lyrics) -> Result<Value> {
    let score = &session.document().scores[0];
    if wanted.text.chars().count() > 50_000 || wanted.text.contains('\0') {
        return Err("Dieser Text ist zu lang.".into());
    }
    let song = lily::read(&wanted.text);
    if song.as_ref().is_some_and(|s| s.verses.is_empty()) {
        return Err("In diesem LilyPond-Text steht kein Liedtext.".into());
    }
    let mut notes = notes(score, wanted.lane)?;
    let verses = if let Some(song) = song {
        if !song.free {
            let slurs = melismata(score, wanted.lane)?;
            notes.retain(|n| !slurred(&slurs, n.0));
        }
        song.verses
    } else {
        wanted.text.lines().map(split).collect()
    };
    let first = notes.iter().position(|n| n.0 >= wanted.slot);
    let first = first.ok_or("Ab hier steht keine Note für den Text.")?;
    let staff = score.staff_at(wanted.lane.staff);
    let scope = MarkScope::Voice {
        staff_id: staff.ok_or("Diese Notenzeile gibt es nicht.")?.id(),
        voice: wanted.lane.number()?,
    };
    let order = session.revision().get().checked_add(1);
    let order = order.ok_or("Revision zu groß")?;
    let mut list = score.marks.clone();
    let mut next = first;
    let mut verse = wanted.verse;
    let mut rest = Vec::new();
    for (number, items) in verses.into_iter().enumerate() {
        if number > 0 {
            verse += 1;
            next = first;
        }
        if !(1..=9).contains(&verse) {
            return Err("Es gibt höchstens neun Strophen.".into());
        }
        for item in items {
            let Some(&(.., event_id)) = notes.get(next) else {
                rest.push(item);
                continue;
            };
            next += 1;
            let anchor = MarkAnchor::Event { event_id };
            let own = |m: &Mark| {
                m.anchor == anchor
                    && matches!(&m.parameters, MarkParameters::Lyric(s) if s.verse == verse)
            };
            let old = list.iter().position(own);
            if item.text.is_empty() {
                continue;
            }
            let parameters = MarkParameters::Lyric(Syllable {
                verse,
                text: item.text,
                hyphen: item.hyphen,
                extend: item.extend,
            });
            if let Some(old) = old {
                list[old].parameters = parameters;
            } else {
                let mut mark = Mark::new(id()?, MarkKind::Lyric, anchor, order)?;
                mark.scope = scope;
                mark.parameters = parameters;
                list.push(mark);
            }
        }
    }
    if wanted.text.is_empty() {
        // Ein geleertes Feld entfernt die Silbe unter dieser Note.
        let own = MarkAnchor::Event {
            event_id: notes[first].2,
        };
        list.retain(|m| {
            m.anchor != own
                || !matches!(&m.parameters, MarkParameters::Lyric(s) if s.verse == verse)
        });
    }
    let next = notes.get(next).map(|n| n.0);
    let rest: Vec<_> = rest
        .iter()
        .map(|i| format!("{}{}", i.text, if i.hyphen { "-" } else { " " }))
        .collect();
    let reply = json!({"slot":next,"rest":rest.concat().trim()});
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(reply)
}

/// Silben je Einsatz, für den Platzbedarf und die Anzeige.
pub(super) struct Texts<'a> {
    by_event: std::collections::HashMap<ObjectId, Vec<(ObjectId, &'a Syllable)>>,
}
impl<'a> Texts<'a> {
    pub(super) fn read(score: &'a Score) -> Self {
        let mut by_event = std::collections::HashMap::new();
        for mark in &score.marks {
            if let (MarkAnchor::Event { event_id }, MarkParameters::Lyric(s)) =
                (mark.anchor, &mark.parameters)
            {
                let own: &mut Vec<_> = by_event.entry(event_id).or_default();
                own.push((mark.id(), s));
            }
        }
        Self { by_event }
    }
    /// Breite der längsten Silbe in Zehnteln einer Seiteneinheit.
    pub(super) fn width(&self, event: ObjectId) -> u16 {
        let own = self.by_event.get(&event).into_iter().flatten();
        let width = own.map(|(_, s)| {
            let dash = if s.hyphen { 9. } else { 0. };
            (serif(&s.text) + dash) * 10.
        });
        width.fold(0., f64::max).min(9999.) as u16
    }
    pub(super) fn is_empty(&self) -> bool {
        self.by_event.is_empty()
    }
}
fn serif(text: &str) -> f64 {
    fonts::serif(text, SIZE)
}

/// Eine Silbe an ihrer Stelle.
struct Placed<'a> {
    id: ObjectId,
    syllable: &'a Syllable,
    slot: usize,
    end: usize,
}
/// Setzt alle Silben mit Trennstrichen und Verlängerungslinien.
pub(super) fn arrange(
    score: &Score,
    texts: &Texts<'_>,
    ways: &super::form::Ways,
    sheet: &mut Sheet<'_>,
    shown: &[usize],
) -> Result<Vec<Value>> {
    let mut result = Vec::new();
    if texts.is_empty() {
        return Ok(result);
    }
    for (staff, &line) in shown.iter().enumerate() {
        let mut verses: BTreeMap<(usize, u8), Vec<Placed<'_>>> = BTreeMap::new();
        let mut lanes = Vec::new();
        for voice in 0..Lane::VOICES {
            let lane = Lane { staff: line, voice };
            let notes = notes(score, lane)?;
            for &(slot, end, event) in &notes {
                for &(id, syllable) in texts.by_event.get(&event).into_iter().flatten() {
                    let own = verses.entry((voice, syllable.verse)).or_default();
                    own.push(Placed {
                        id,
                        syllable,
                        slot,
                        end,
                    });
                }
            }
            lanes.push(notes);
        }
        // Eine gemeinsame Grundlinie je System, unter allen Noten.
        let mut bases: BTreeMap<usize, f64> = BTreeMap::new();
        for syllable in verses.values().flatten() {
            let (row, x) = sheet.at(syllable.slot);
            let half = serif(&syllable.syllable.text) / 2.;
            let range = (x + 5.5 - half, x + 5.5 + half);
            let y = sheet.free(staff, row, range, false, (46., 12., 4.));
            let base = bases.entry(row).or_insert(46.);
            *base = base.max(y);
        }
        for ((voice, verse), list) in &verses {
            for (i, item) in list.iter().enumerate() {
                let Syllable {
                    text,
                    hyphen,
                    extend,
                    ..
                } = item.syllable;
                let (row, x) = sheet.at(item.slot);
                let x = x + 5.5;
                let half = serif(text) / 2.;
                let y = bases[&row] + LINE * f64::from(verse - 1);
                // Hinter einer Klammer, die zurückführt, geht kein Wort weiter.
                let stop = ways.stop(item.slot);
                let next = list.get(i + 1).filter(|n| n.slot < stop);
                // Von hier führt der Stammteil auch in jede weitere Klammer.
                let (fork, further) = ways.further(item.slot).unwrap_or((0, &[]));
                let later = |from: usize| list.iter().find(|n| n.slot >= from);
                let last = later(item.slot + 1).is_none_or(|n| n.slot >= fork);
                let further = if last { further } else { &[] };
                let mut dashes = Vec::new();
                let mut lines = Vec::new();
                if let (true, Some(next)) = (*hyphen, next) {
                    let (last, end) = sheet.at(next.slot);
                    let end = end + 5.5 - serif(&next.syllable.text) / 2.;
                    for r in row..=last {
                        let (left, right) = sheet.edges(r);
                        let from = if r == row { x + half } else { left };
                        let to = if r == last { end } else { right };
                        let count = ((to - from) / 80.).floor().max(1.);
                        if r > row && r == last && to - from < 24. {
                            continue;
                        }
                        for k in 1..=count as usize {
                            dashes.push((r, from + (to - from) * k as f64 / (count + 1.)));
                        }
                    }
                }
                for &(from, until) in further.iter().filter(|_| *hyphen) {
                    // Vor der ersten Silbe der Klammer steht der Trennstrich.
                    if let Some(own) = later(from).filter(|n| n.slot < until) {
                        let (row, x) = sheet.at(own.slot);
                        let half = serif(&own.syllable.text) / 2.;
                        dashes.push((row, x + 5.5 - half - 8.));
                    }
                }
                if *extend {
                    // Bis zum letzten Ton vor der nächsten Silbe oder Pause.
                    let limit = next.map_or(stop, |n| n.slot);
                    let held = |mut last: usize, mut end: usize, limit: usize| {
                        let start = last;
                        for note in lanes[*voice].iter().filter(|n| n.0 > start) {
                            if note.0 != end || note.0 >= limit {
                                break;
                            }
                            (last, end) = (note.0, note.1);
                        }
                        (last, end)
                    };
                    let (last, end) = held(item.slot, item.end, limit);
                    for &(from, until) in further.iter().filter(|_| end >= fork) {
                        let limit = later(from).map_or(usize::MAX, |n| n.slot);
                        let until = match ways.stop(from) {
                            usize::MAX => usize::MAX,
                            _ => until,
                        };
                        let first = lanes[*voice].iter().find(|n| n.0 == from);
                        let Some(first) = first.filter(|_| limit > from) else {
                            continue;
                        };
                        let (last, _) = held(first.0, first.1, limit.min(until));
                        let ((row, x), (stop, to)) = (sheet.at(from), sheet.at(last));
                        for r in row..=stop {
                            let (left, right) = sheet.edges(r);
                            let from = if r == row { x } else { left } - 4.;
                            let to = if r == stop { to + 11. } else { right - 2. };
                            lines.push((r, from, to));
                        }
                    }
                    let (stop, to) = sheet.at(last);
                    for r in row..=stop {
                        let (left, right) = sheet.edges(r);
                        let from = if r == row { x + half + 3. } else { left - 4. };
                        let to = if r == stop { to + 11. } else { right - 2. };
                        if to > from + 4. {
                            lines.push((r, from, to));
                        }
                    }
                }
                sheet.take(staff, row, (x - half, x + half), false, y + 5.);
                let y_of = |r: usize| {
                    let base = bases.get(&r).copied().unwrap_or(46.);
                    base + LINE * f64::from(verse - 1)
                };
                let dashes: Vec<_> = dashes
                    .iter()
                    .map(|d| json!([d.0, d.1, y_of(d.0)]))
                    .collect();
                let lines: Vec<_> = lines
                    .iter()
                    .map(|l| json!([l.0, l.1, l.2, y_of(l.0)]))
                    .collect();
                let mut runs = fonts::Runs::default();
                runs.add(text, (x - half, y), SIZE, fonts::Style::Roman);
                result.push(json!({
                    "runs":runs.0,"id":item.id.to_string(),
                    "kind":"lyric","staff":staff,"voice":voice,"slot":item.slot,"verse":verse,
                    "value":text,"hyphen":hyphen,"extend":extend,"x":x,"y":y,
                    "dashes":dashes,"lines":lines
                }));
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    const V: u64 = TickGrid::WHOLE as u64 / 192;
    const Q: usize = TickGrid::WHOLE / 4;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn melody(count: usize) -> Editor {
        let mut e = Editor::new().unwrap();
        for i in 0..count {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":i*Q,"pitch":3,"length":-2}),
            );
        }
        e
    }
    fn sing(e: &mut Editor, slot: usize, verse: u8, text: &str) -> Value {
        ok(
            e,
            json!({"op":"lyrics","staff":0,"slot":slot,"verse":verse,"text":text}),
        )
    }
    fn words(state: &Value, verse: u8) -> Vec<(u64, String)> {
        let marks = state["marks"].as_array().unwrap().iter();
        let own = marks.filter(|m| m["kind"] == "lyric" && m["verse"] == verse);
        own.map(|m| {
            (
                m["slot"].as_u64().unwrap(),
                m["value"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
    }
    fn names(state: &Value, verse: u8) -> Vec<String> {
        words(state, verse).into_iter().map(|w| w.1).collect()
    }

    /// MS-215 und MS-216.
    #[test]
    fn syllables_and_verses_stay_apart() {
        let mut e = melody(4);
        let state = sing(&mut e, 0, 1, "Son-ne scheint");
        assert_eq!(names(&state, 1), ["Son", "ne", "scheint"]);
        assert_eq!(state["marks"][0]["hyphen"], true);
        assert_eq!(state["marks"][0]["dashes"].as_array().unwrap().len(), 1);
        assert_eq!(state["marks"][1]["dashes"], json!([]));
        assert_eq!(state["selection"]["slot"], 3 * Q);
        sing(&mut e, 0, 2, "Mond und Stern");
        let before = words(&ok(&mut e, json!({"op":"state"})), 1);
        let state = sing(&mut e, Q, 2, "ohne");
        assert_eq!(names(&state, 2), ["Mond", "ohne", "Stern"]);
        assert_eq!(words(&state, 1), before);
        // Geleert verschwindet nur diese Silbe.
        let state = sing(&mut e, Q, 2, "");
        assert_eq!(names(&state, 2), ["Mond", "Stern"]);
        let state = ok(&mut e, json!({"op":"erase","staff":0,"slot":0,"pitch":3}));
        assert_eq!(names(&state, 1), ["ne", "scheint"]);
        assert_eq!(names(&ok(&mut e, json!({"op":"undo"})), 1).len(), 3);
    }
    /// MS-219: vorbereiteter Text, Rest und mehrere Zeilen.
    #[test]
    fn prepared_text_fills_the_notes() {
        let mut e = melody(4);
        let state = sing(&mut e, 0, 1, "Al-le mei-ne Ent-chen\nZwei drei");
        let slots: Vec<_> = words(&state, 1).into_iter().map(|w| w.0).collect();
        assert_eq!(slots, [0, 48 * V, 96 * V, 144 * V]);
        assert_eq!(names(&state, 2), ["Zwei", "drei"]);
        assert_eq!(state["selection"]["rest"], "Ent-chen");
        ok(&mut e, json!({"op":"undo"}));
        // Pausen und gehaltene Töne werden übersprungen.
        ok(&mut e, json!({"op":"tie","staff":0,"slot":0,"length":-2}));
        ok(&mut e, json!({"op":"erase","staff":0,"slot":2*Q,"pitch":3}));
        let state = sing(&mut e, 0, 1, "Ja so");
        let slots: Vec<_> = words(&state, 1).into_iter().map(|w| w.0).collect();
        assert_eq!(slots, [0, 144 * V]);
    }
    /// MS-217: Melisma über vier Noten und den Zeilenumbruch.
    #[test]
    fn melisma_reaches_its_last_note() {
        let mut e = melody(20);
        ok(&mut e, json!({"op":"paging","bars":4}));
        let state = sing(&mut e, 14 * Q, 1, "Glo___ria");
        assert_eq!(
            words(&state, 1),
            [(14 * 48 * V, "Glo".into()), (17 * 48 * V, "ria".into())]
        );
        let lines = state["marks"][0]["lines"].as_array().unwrap();
        let rows: Vec<_> = lines.iter().map(|l| l[0].as_u64().unwrap()).collect();
        assert_eq!(rows, [0, 1]);
        let column = |slot: usize| {
            let bar = &state["bars"][slot / (4 * Q)];
            let origin = bar["origin"].as_f64().unwrap();
            let end = bar["columns"][1][1].as_f64().unwrap();
            origin + (end - origin) * (slot % (4 * Q)) as f64 / (4 * Q) as f64
        };
        let end = lines[1][2].as_f64().unwrap();
        assert!((end - column(16 * Q) - 11.).abs() < 0.01, "{end}");
    }
    /// MS-334: LilyPond-Text kommt mit allen Silbengrenzen hinein und heraus.
    #[test]
    fn ms334_lilypond_lyrics_come_and_go() {
        let mut e = melody(8);
        // Der Bogen über Note drei und vier ist ein Melisma.
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":2*Q,"end":3*Q,"text":"bogen"}),
        );
        let text = "\\new Lyrics \\lyricmode { Mor -- gen -- licht __ am \\skip 1 See~auf }
            \\new Lyrics \\lyricmode { A -- bend }";
        let state = sing(&mut e, 0, 1, text);
        let at = |list: &[(u64, &str)]| -> Vec<(u64, String)> {
            let list = list.iter();
            list.map(|(n, t)| (n * Q as u64, (*t).to_owned())).collect()
        };
        let first = [
            (0, "Mor"),
            (1, "gen"),
            (2, "licht"),
            (4, "am"),
            (6, "See\u{a0}auf"),
        ];
        assert_eq!(words(&state, 1), at(&first));
        assert_eq!(words(&state, 2), at(&[(0, "A"), (1, "bend")]));
        let marks = state["marks"].as_array().unwrap().iter();
        let split: Vec<_> = marks
            .filter(|m| m["hyphen"] == true)
            .map(|m| m["value"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(split, ["Mor", "gen", "A"]);
        let wish = json!({"op":"lilypond","staff":0});
        let out = ok(&mut e, wish.clone())["text"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(
            out.contains("Mor -- gen -- licht __ am \\skip 1 See~auf"),
            "{out}"
        );
        assert!(!out.contains("ignoreMelismata"));
        // Eine leere Melodie bekommt daraus genau denselben Text.
        let same = |out: &str, state: &Value| {
            let mut e = melody(8);
            ok(
                &mut e,
                json!({"op":"expression","staff":0,"slot":2*Q,"end":3*Q,"text":"bogen"}),
            );
            let new = sing(&mut e, 0, 1, out);
            for verse in 1..=3 {
                assert_eq!(words(&new, verse), words(state, verse), "{out}");
            }
        };
        same(&out, &state);
        // Eine eigene Silbe unter dem Bogen gilt weiterhin.
        let state = sing(&mut e, 3 * Q, 1, "hell");
        let out = ok(&mut e, wish)["text"].as_str().unwrap().to_owned();
        assert!(out.contains("ignoreMelismata"));
        same(&out, &state);
        let reply = e.request(br#"{"op":"lilypond","staff":1}"#);
        assert!(reply["error"].as_str().unwrap().contains("Liedtext"));
        let reply = e.request(br#"{"op":"lyrics","staff":0,"slot":0,"text":"\\lyricmode { }"}"#);
        assert!(reply["error"].is_string());
    }
    /// Lange Silben schieben die Noten auseinander.
    #[test]
    fn long_words_never_touch() {
        let mut e = melody(16);
        let state = sing(&mut e, 0, 1, &"Schlauchboot ".repeat(16));
        let marks = state["marks"].as_array().unwrap();
        let width = fonts::serif("Schlauchboot", SIZE);
        for pair in marks.windows(2) {
            let x = |m: &Value| m["x"].as_f64().unwrap();
            if x(&pair[1]) > x(&pair[0]) {
                assert!(x(&pair[1]) - x(&pair[0]) > width + 3., "{pair:?}");
            }
        }
    }
}
