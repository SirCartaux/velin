//! Haltepedal und Oktavlinien über einer Zeitspanne. Köpfe behalten ihren
//! Klang: Eine Oktavlinie verschiebt nur, wo sie gezeigt und eingegeben
//! werden.
use super::*;
use velin_command::SetMarksCommand;

enum Wanted {
    Pedal(&'static str),
    Change,
    Octave(i8),
    Remove(MarkKind),
}
fn parse(text: &str) -> Option<Wanted> {
    Some(match text {
        "pedal" | "ped" | "ped." => Wanted::Pedal(""),
        "pedal stern" => Wanted::Pedal("star"),
        "pedal eckig" => Wanted::Pedal("hooks"),
        "pedal ende schräg" => Wanted::Pedal("slope-end"),
        "pedal schräg" => Wanted::Pedal("slopes"),
        "pedal anfang schräg" => Wanted::Pedal("slope-start"),
        "pedalwechsel" => Wanted::Change,
        "8va" => Wanted::Octave(1),
        "8vb" => Wanted::Octave(-1),
        "15ma" => Wanted::Octave(2),
        "15mb" => Wanted::Octave(-2),
        "ohne pedal" => Wanted::Remove(MarkKind::Pedal),
        "ohne oktave" | "loco" => Wanted::Remove(MarkKind::OctaveLine),
        _ => return None,
    })
}
pub(super) const fn octave_name(octaves: i64) -> Option<&'static str> {
    Some(match octaves {
        1 => "8va",
        -1 => "8vb",
        2 => "15ma",
        -2 => "15mb",
        _ => return None,
    })
}

/// Formen einer Pedallinie neben „Ped.“ mit Linie und Haken.
const LOOKS: [&str; 5] = ["star", "hooks", "slope-end", "slopes", "slope-start"];
/// Ob zwei aneinanderstoßende Pedale als ein Wechsel erscheinen. Ein Stern
/// oder gerade Haken trennen sie sichtbar.
pub(super) fn joins(left: &str, right: &str) -> bool {
    ["", "slopes", "slope-end"].contains(&left) && ["", "slopes", "slope-start"].contains(&right)
}
/// Form eines Pedals, leer für die übliche.
pub(super) fn look(mark: &Mark) -> &'static str {
    match &mark.parameters {
        MarkParameters::Text(text) => LOOKS.iter().find(|l| *l == text).unwrap_or(&""),
        _ => "",
    }
}
pub(super) fn pedal(look: &str) -> MarkParameters {
    match look {
        "" => MarkParameters::None,
        look => MarkParameters::Text(look.into()),
    }
}
/// MusicXML kennt Zeichen und Linie, aber keine schrägen Enden. Sie stehen
/// in der freien Kennung des Elements.
pub(super) fn write_look(mark: &Mark, (part, slot): (usize, usize)) -> String {
    let look = look(mark);
    let id = || format!(" id=\"velin-{look}-{part}-{slot}\"");
    match look {
        "" => "line=\"yes\" sign=\"yes\"".into(),
        "star" => "line=\"no\" sign=\"yes\"".into(),
        "hooks" => "line=\"yes\" sign=\"no\"".into(),
        _ => format!("line=\"yes\" sign=\"no\"{}", id()),
    }
}
pub(super) fn read_look(node: &velin_format::xml::Node) -> &'static str {
    let id = node.attribute("id").unwrap_or("");
    let own = id
        .strip_prefix("velin-")
        .map(|t| t.trim_start_matches("end-"));
    let own = own.and_then(|t| t.rsplitn(3, '-').nth(2));
    if let Some(look) = own.and_then(|t| LOOKS.iter().find(|l| **l == t)) {
        return look;
    }
    let says = |key: &str, text: &str| node.attribute(key) == Some(text);
    match (says("line", "yes"), says("sign", "no")) {
        (true, true) => "hooks",
        (false, _) if says("line", "no") => "star",
        _ => "",
    }
}

/// Führt den Befehl aus, sofern er eine dieser Linien meint. `last` ist der
/// letzte gewählte Einsatz und gehört noch dazu.
pub(super) fn command(
    session: &mut DocumentSession,
    lane: Lane,
    slot: usize,
    last: Option<usize>,
    text: &str,
) -> Result<bool> {
    let Some(wanted) = parse(text) else {
        return Ok(false);
    };
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    if slot >= grid.end() {
        return Err("Außerhalb des Stücks".into());
    }
    let missing = "Diese Notenzeile gibt es nicht.";
    let line = score.staff_at(lane.staff).ok_or(missing)?;
    let instrument = score.instrument_at(lane.staff).ok_or(missing)?;
    let kind = match wanted {
        Wanted::Pedal(_) | Wanted::Change => MarkKind::Pedal,
        Wanted::Octave(_) => MarkKind::OctaveLine,
        Wanted::Remove(kind) => kind,
    };
    let scope = match kind {
        MarkKind::Pedal => MarkScope::Instrument {
            instrument_id: instrument.id(),
        },
        _ => MarkScope::Staff {
            staff_id: line.id(),
        },
    };
    // Ende des letzten gewählten Einsatzes, ein einzelnes Pedal bis Taktende.
    let at = last.unwrap_or(slot).max(slot).min(grid.end() - 1);
    let (bar, offset) = grid.locate(at)?;
    let own = lane.at(line, bar)?.iter().find(|e| e.offset == offset);
    let end = match own {
        Some(event) if last.is_some() || kind == MarkKind::OctaveLine => {
            at + grid.duration(event)?
        }
        _ => grid.bounds()[bar + 1],
    };
    let order = session.revision().get().checked_add(1);
    let order = order.ok_or("Revision zu groß")?;
    let mut list = Vec::with_capacity(score.marks.len() + 2);
    let mut found = false;
    let span = |from: usize, to: usize| -> Result<MarkAnchor> {
        Ok(MarkAnchor::TimeSpan {
            start: grid.anchor(from)?,
            end: grid.anchor(to)?,
        })
    };
    let make = |from: usize, to: usize, parameters: MarkParameters| -> Result<Mark> {
        let mut mark = Mark::new(id()?, kind, span(from, to)?, order)?;
        mark.scope = scope;
        mark.parameters = parameters;
        Ok(mark)
    };
    for mark in &score.marks {
        let MarkAnchor::TimeSpan { start, end: stop } = mark.anchor else {
            list.push(mark.clone());
            continue;
        };
        let (from, to) = (grid.position(start)?, grid.position(stop)?);
        if mark.kind != kind || mark.scope != scope || from >= end || to <= slot {
            list.push(mark.clone());
            continue;
        }
        let (left, right) = match wanted {
            Wanted::Change if from < slot && slot < to => {
                found = true;
                ((from, slot), (slot, to))
            }
            Wanted::Change => ((from, to), (to, to)),
            // Eine Linie weicht ganz, wenn sie gemeint ist, und sonst nur
            // so weit, wie die neue reicht.
            Wanted::Remove(_) => {
                found = true;
                continue;
            }
            _ => ((from, slot.max(from)), (end.min(to), to)),
        };
        let mut first = Some(mark.clone());
        for (from, to) in [left, right].into_iter().filter(|p| p.0 < p.1) {
            list.push(match first.take() {
                Some(mut mark) => {
                    mark.anchor = span(from, to)?;
                    mark
                }
                None => make(from, to, mark.parameters.clone())?,
            });
        }
    }
    match wanted {
        Wanted::Pedal(look) => list.push(make(slot, end, pedal(look))?),
        Wanted::Octave(by) => {
            list.push(make(slot, end, MarkParameters::Numeric(by.into()))?);
        }
        Wanted::Change if !found => {
            return Err("Ein Pedalwechsel braucht ein gehaltenes Pedal davor.".into());
        }
        Wanted::Remove(_) if !found => return Err("Hier gibt es keine solche Linie.".into()),
        _ => {}
    }
    if let Wanted::Octave(by) = wanted {
        fits(score, &grid, lane.staff, (slot, end), by)?;
    }
    session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    Ok(true)
}
/// Neue Enden einer Pedal-, Oktav- oder freien Linie.
#[derive(Deserialize)]
pub(super) struct Drag {
    id: String,
    start: Option<usize>,
    end: Option<usize>,
}
pub(super) fn drag(session: &mut DocumentSession, wish: &Drag) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let mut list = score.marks.clone();
    let lost = "Diese Linie gibt es nicht mehr.";
    let own = list.iter().position(|m| m.id().to_string() == wish.id);
    let own = own.ok_or(lost)?;
    let (kind, scope) = (list[own].kind, list[own].scope);
    let single = match kind {
        MarkKind::Pedal | MarkKind::OctaveLine => true,
        MarkKind::TechniqueLine => false,
        _ => return Err(lost.into()),
    };
    let span = |mark: &Mark| -> Result<(usize, usize)> {
        let MarkAnchor::TimeSpan { start, end } = mark.anchor else {
            return Err("Diese Linie ist nicht lesbar.".into());
        };
        Ok((grid.position(start)?, grid.position(end)?))
    };
    let old = span(&list[own])?;
    let new = (wish.start.unwrap_or(old.0), wish.end.unwrap_or(old.1));
    if new.1 <= new.0 || new.1 > grid.end() {
        return Err("Das Ziel muss nach dem Start liegen.".into());
    }
    let anchor = |at: (usize, usize)| -> Result<MarkAnchor> {
        Ok(MarkAnchor::TimeSpan {
            start: grid.anchor(at.0)?,
            end: grid.anchor(at.1)?,
        })
    };
    if single {
        for (i, mark) in list.iter_mut().enumerate() {
            if i == own || mark.kind != kind || mark.scope != scope {
                continue;
            }
            let mut other = span(mark)?;
            // Ein Pedalwechsel gehört beiden, seine Kerbe wandert als Ganzes.
            if kind == MarkKind::Pedal && other.1 == old.0 {
                other.1 = new.0;
            } else if kind == MarkKind::Pedal && other.0 == old.1 {
                other.0 = new.1;
            }
            if other.0 >= other.1 || other.0 < new.1 && new.0 < other.1 {
                return Err("Dort liegt schon die nächste Linie.".into());
            }
            if other != span(mark)? {
                mark.anchor = anchor(other)?;
            }
        }
    }
    if new != old {
        list[own].anchor = anchor(new)?;
    }
    if let (MarkScope::Staff { staff_id }, &MarkParameters::Numeric(by), MarkKind::OctaveLine) =
        (scope, &list[own].parameters, kind)
    {
        let staff = score.staves().position(|s| s.id() == staff_id);
        let staff = staff.ok_or("Notenzeile fehlt")?;
        fits(score, &grid, staff, new, i8::try_from(by)?)?;
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(())
}
/// Die Köpfe müssen auch verschoben noch auf das Blatt passen.
pub(super) fn fits(
    score: &Score,
    grid: &TickGrid<'_>,
    staff: usize,
    (from, to): (usize, usize),
    by: i8,
) -> Result<()> {
    let line = score.staff_at(staff).ok_or("Notenzeile fehlt")?;
    for (bar, measure) in line.measures.iter().enumerate() {
        let concert = ensemble::concert(score, staff, bar).lifted(by);
        for event in measure.voices.voices.iter().flatten() {
            let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
            let EventKind::Chord { heads } = &event.kind else {
                continue;
            };
            if !(from..to).contains(&at) {
                continue;
            }
            for head in heads {
                let shown = concert.show(head.written).map(written_height);
                if !shown.is_ok_and(|h| (-35..=35).contains(&h)) {
                    return Err("Dafür liegen die Noten zu weit außen.".into());
                }
            }
        }
    }
    Ok(())
}

/// Oktavlinien als Zeile, Beginn, Ende und Oktaven über dem Gezeigten.
pub(super) struct Octaves(Vec<(usize, usize, usize, i8)>);
impl Octaves {
    pub(super) fn read(score: &Score, grid: &TickGrid<'_>) -> Result<Self> {
        let mut list = Vec::new();
        for mark in score
            .marks
            .iter()
            .filter(|m| m.kind == MarkKind::OctaveLine)
        {
            let (
                MarkAnchor::TimeSpan { start, end },
                MarkScope::Staff { staff_id },
                &MarkParameters::Numeric(by),
            ) = (mark.anchor, mark.scope, &mark.parameters)
            else {
                continue;
            };
            if let Some(staff) = score.staves().position(|s| s.id() == staff_id) {
                let (start, end) = (grid.position(start)?, grid.position(end)?);
                list.push((staff, start, end, i8::try_from(by)?));
            }
        }
        Ok(Self(list))
    }
    pub(super) fn at(&self, staff: usize, slot: usize) -> i8 {
        let mut own = self.0.iter();
        own.find(|l| l.0 == staff && (l.1..l.2).contains(&slot))
            .map_or(0, |l| l.3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const Q: usize = 2 * TickGrid::EIGHTH;
    fn ask(e: &mut Editor, command: &Value) -> Value {
        e.request(command.to_string().as_bytes())
    }
    fn say(e: &mut Editor, slot: usize, end: Option<usize>, text: &str) -> Value {
        ask(
            e,
            &json!({"op":"expression","staff":0,"slot":slot,"end":end,"text":text}),
        )
    }
    fn put(e: &mut Editor, slot: usize, pitch: i8) {
        let reply = ask(
            e,
            &json!({"op":"insert","staff":0,"slot":slot,"length":-2,"pitch":pitch}),
        );
        assert!(reply["error"].is_null(), "{reply}");
    }
    fn heard(e: &Editor) -> Vec<(u64, u64, u8)> {
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        // Millisekunden genügen für den Vergleich.
        let ms = |f: u64| f * 1000 / u64::from(velin_playback::RATE);
        let notes = line.notes.iter();
        notes.map(|n| (ms(n.start), ms(n.end), n.midi)).collect()
    }
    fn shown(e: &mut Editor) -> Vec<i64> {
        let state = e.snapshot().unwrap();
        let events = state["events"].as_array().unwrap();
        let heads = events.iter().filter_map(|e| e["pitches"][0].as_i64());
        heads.collect()
    }

    #[test]
    fn an_octave_line_keeps_the_sound_and_moves_the_heads() {
        // NT15: C5 erklingt, die Linie zeigt es auf der Höhe von C4.
        let mut e = Editor::new().unwrap();
        put(&mut e, 0, 7);
        say(&mut e, 0, Some(Q), "8va");
        assert_eq!(shown(&mut e), [0]);
        put(&mut e, Q, 0);
        assert_eq!(shown(&mut e), [0, 0]);
        let tones: Vec<_> = heard(&e).iter().map(|n| n.2).collect();
        assert_eq!(tones, [72, 72]);
        // Verschieben und Löschen meinen den gezeigten Kopf.
        ask(
            &mut e,
            &json!({"op":"move","staff":0,"slot":Q,"pitch":0,"delta":1}),
        );
        assert_eq!(shown(&mut e), [0, 1]);
        assert_eq!(heard(&e)[1].2, 74);
        ask(&mut e, &json!({"op":"undo"}));
        say(&mut e, 0, None, "loco");
        assert_eq!(shown(&mut e), [7, 7]);
    }
    /// Pedal, Oktave und freie Linie als Beginn und Ende.
    fn spans(e: &mut Editor, kind: &str) -> Vec<(String, usize, usize)> {
        let state = e.snapshot().unwrap();
        let marks = state["marks"].as_array().unwrap().iter();
        let at = |m: &Value, key: &str| m[key].as_u64().unwrap() as usize;
        let own = marks.filter(|m| m["kind"] == kind);
        own.map(|m| {
            assert_eq!(m["edges"].as_array().unwrap().len(), 2, "{m}");
            (
                m["id"].as_str().unwrap().to_owned(),
                at(m, "slot"),
                at(m, "end"),
            )
        })
        .collect()
    }
    #[test]
    fn ends_of_lines_are_dragged() {
        let mut e = Editor::new().unwrap();
        say(&mut e, 0, Some(Q), "pedal");
        let id = spans(&mut e, "pedal")[0].0.clone();
        // Ein Zug bleibt ein Schritt, gemessen immer am Anfang.
        for end in [3 * Q, 4 * Q, 6 * Q] {
            let change = json!({"op":"live","change":{"op":"ends","id":id,"end":end}});
            assert!(ask(&mut e, &change)["error"].is_null());
        }
        assert_eq!(spans(&mut e, "pedal"), [(id.clone(), 0, 6 * Q)]);
        ask(&mut e, &json!({"op":"undo"}));
        assert_eq!(spans(&mut e, "pedal")[0].2, 4 * Q);
        ask(&mut e, &json!({"op":"redo"}));
        // An einem Wechsel folgt das Pedal davor.
        say(&mut e, 4 * Q, None, "pedalwechsel");
        let two = spans(&mut e, "pedal");
        assert_eq!((two[0].2, two[1].1), (4 * Q, 4 * Q));
        let to = |id: &str, key: &str, at: usize| json!({"op":"ends","id":id,key:at});
        assert!(ask(&mut e, &to(&two[1].0, "start", 3 * Q))["error"].is_null());
        let two = spans(&mut e, "pedal");
        assert_eq!((two[0].2, two[1].1, two[1].2), (3 * Q, 3 * Q, 6 * Q));
        // Kein Pedal verschwindet dabei, und das Ende bleibt hinter dem Beginn.
        for wrong in [
            to(&two[1].0, "start", 0),
            to(&two[1].0, "start", 6 * Q),
            to(&two[0].0, "end", 6 * Q),
            to(&two[0].0, "end", 9999 * Q),
        ] {
            assert!(!ask(&mut e, &wrong)["error"].is_null(), "{wrong}");
        }
        assert_eq!(spans(&mut e, "pedal"), two);
        // Oktavlinien und freie Linien gehen genauso.
        let mut e = Editor::new().unwrap();
        put(&mut e, 0, 7);
        put(&mut e, Q, 7);
        say(&mut e, 0, Some(0), "8va");
        assert_eq!(shown(&mut e), [0, 7]);
        let octave = spans(&mut e, "octave")[0].0.clone();
        assert!(ask(&mut e, &to(&octave, "end", 2 * Q))["error"].is_null());
        assert_eq!(shown(&mut e), [0, 0]);
        say(&mut e, 0, Some(Q), "linie gestrichelt rit.");
        let line = spans(&mut e, "line")[0].0.clone();
        assert!(ask(&mut e, &to(&line, "start", Q))["error"].is_null());
        assert_eq!(spans(&mut e, "line")[0].1, Q);
    }
    #[test]
    fn four_lines_shift_what_is_entered() {
        // MS-124
        for (name, by) in [("8va", 12), ("8vb", -12), ("15ma", 24), ("15mb", -24)] {
            let mut e = Editor::new().unwrap();
            say(&mut e, 0, None, name);
            put(&mut e, 0, 0);
            assert_eq!(shown(&mut e), [0], "{name}");
            assert_eq!(i16::from(heard(&e)[0].2), 60 + by, "{name}");
        }
    }
    #[test]
    fn a_new_line_shortens_the_old_one() {
        let mut e = Editor::new().unwrap();
        for (slot, name) in [(0, "8va"), (Q, "8vb")] {
            say(&mut e, slot, Some(slot + 2 * Q), name);
        }
        let state = e.snapshot().unwrap();
        let marks = state["marks"].as_array().unwrap();
        let spans: Vec<_> = marks
            .iter()
            .map(|m| (m["value"].clone(), m["slot"].clone(), m["end"].clone()))
            .collect();
        assert_eq!(spans.len(), 2, "{spans:?}");
        assert_eq!(spans[0], (json!("8va"), json!(0), json!(Q)));
        assert_eq!((&spans[1].0, &spans[1].1), (&json!("8vb"), &json!(Q)));
    }
    #[test]
    fn the_pedal_holds_until_release_or_change() {
        // MS-173 und MS-174: zwei Viertel, danach Pausen, 120 je Minute.
        let mut e = Editor::new().unwrap();
        put(&mut e, 0, 0);
        put(&mut e, 2 * Q, 2);
        let dry = heard(&e);
        assert!(dry[0].1 <= 500);
        let reply = say(&mut e, 0, None, "pedal");
        assert!(reply["error"].is_null(), "{reply}");
        assert_eq!(heard(&e), [(0, 2000, 60), (1000, 2000, 64)]);
        say(&mut e, 2 * Q, None, "pedalwechsel");
        assert_eq!(heard(&e), [(0, 1000, 60), (1000, 2000, 64)]);
        // Derselbe Ton schlägt neu an, statt doppelt zu klingen.
        ask(&mut e, &json!({"op":"undo"}));
        ask(
            &mut e,
            &json!({"op":"move","staff":0,"slot":2 * Q,"pitch":2,"delta":-2}),
        );
        assert_eq!(heard(&e), [(0, 1000, 60), (1000, 2000, 60)]);
        say(&mut e, 0, None, "ohne pedal");
        assert_eq!(heard(&e)[0], dry[0]);
        assert!(say(&mut e, 0, None, "pedalwechsel")["error"].is_string());
    }
    #[test]
    fn lines_and_tempo_words_survive_musicxml() {
        let mut e = Editor::new().unwrap();
        for (i, pitch) in [7, 8, 9, 10].into_iter().enumerate() {
            put(&mut e, i * Q, pitch);
        }
        for (slot, end, text) in [
            (0, Some(Q), "8va"),
            (2 * Q, None, "8vb"),
            (0, Some(Q), "pedal"),
            (2 * Q, Some(3 * Q), "pedal"),
            (0, Some(Q), "p < f"),
            (0, None, "tempo Allegro con brio"),
            (4 * Q, None, "tempo 4.=60"),
        ] {
            let reply = say(&mut e, slot, end, text);
            assert!(reply["error"].is_null(), "{text}: {reply}");
        }
        let lines = |e: &mut Editor| {
            let state = e.snapshot().unwrap();
            let marks = state["marks"].as_array().unwrap();
            let own = marks.iter().filter(|m| !m["end"].is_null());
            let mut list: Vec<_> = own
                .map(|m| format!("{} {} {} {}", m["kind"], m["value"], m["slot"], m["end"]))
                .collect();
            list.sort();
            list
        };
        let file = musicxml::export(e.session.document()).unwrap();
        let root = velin_format::xml::parse(&file).unwrap();
        let (mut back, _) = musicxml::import(&root).unwrap();
        assert_eq!(lines(&mut back).len(), 5);
        assert_eq!(lines(&mut back), lines(&mut e));
        assert_eq!(heard(&back), heard(&e));
    }
    /// Beginn jedes Takts in Sekunden, eine ganze Note je Takt.
    fn starts(meter: Option<&str>, marks: &[(usize, &str)], step: usize) -> Vec<f64> {
        let mut e = Editor::new().unwrap();
        if let Some(meter) = meter {
            let (beats, unit) = meter.split_once('/').unwrap();
            let (beats, unit): (u8, u8) = (beats.parse().unwrap(), unit.parse().unwrap());
            ask(&mut e, &json!({"op":"meter","beats":beats,"unit":unit}));
        }
        for i in 0..5 {
            put(&mut e, i * step, 0);
        }
        for (slot, text) in marks {
            let reply = say(&mut e, *slot, None, text);
            assert!(reply["error"].is_null(), "{text}: {reply}");
        }
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        let seconds = |f: u64| f as f64 / f64::from(velin_playback::RATE);
        line.notes.iter().map(|n| seconds(n.start)).collect()
    }
    #[test]
    fn tempo_changes_have_exact_lengths() {
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-3, "{a} {b}");
        let bar = 4 * Q;
        // MS-251 und MS-252: linear über vier Viertel, Dauer 4 · ln 2.
        let down = starts(
            None,
            &[(0, "tempo 120"), (bar, "rit 60"), (2 * bar, "4=60")],
            bar,
        );
        near(down[1], 2.);
        near(down[2] - down[1], 4. * std::f64::consts::LN_2);
        let up = starts(
            None,
            &[(0, "tempo 60"), (bar, "accel 120"), (2 * bar, "4=120")],
            bar,
        );
        near(up[2] - up[1], 4. * std::f64::consts::LN_2);
        near(up[3] - up[2], 2.);
        // MS-253: „a tempo“ und „Tempo primo“.
        let back = starts(
            None,
            &[
                (0, "tempo 120"),
                (bar, "tempo 60"),
                (2 * bar, "rit 30"),
                (3 * bar, "a tempo"),
                (4 * bar, "tempo primo"),
            ],
            bar,
        );
        near(back[4] - back[3], 4.);
        let first = starts(
            None,
            &[
                (0, "tempo 120"),
                (bar, "tempo 60"),
                (2 * bar, "tempo primo"),
            ],
            bar,
        );
        near(first[3] - first[2], 2.);
        // MS-254: bei 80 Vierteln gelten danach 120.
        let ratio = starts(None, &[(0, "tempo 80"), (bar, "4=4.")], bar);
        near(ratio[1], 3.);
        near(ratio[2] - ratio[1], 2.);
        // MS-250: punktierte Viertel = 60 im 6/8, ein Takt dauert zwei Sekunden.
        let six = starts(Some("6/8"), &[(0, "tempo 4.=60")], 6 * TickGrid::EIGHTH);
        near(six[1], 2.);
    }
}
