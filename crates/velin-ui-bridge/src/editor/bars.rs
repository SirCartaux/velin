//! Auftakt am Anfang des Stücks und die Form der Taktstriche.
use super::*;
use velin_command::{
    CommandGroup, DeleteMeasureCommand, EditCommand, InsertMeasureCommand, JoinMeasureCommand,
    SetClefCommand, SetKeyCommand, SetMarksCommand, SetMeasuresCommand, SplitMeasureCommand,
};

const PLACE: &str = "Diesen Takt gibt es nicht.";
const FULL: &str = "Lösche zuerst die Noten und Zeichen im Auftakt.";

fn length(text: &str) -> Result<usize> {
    let wrong = "Gib die Länge als Bruch an, etwa 1/8 oder 3/16.";
    let (top, bottom) = text.trim().split_once('/').ok_or(wrong)?;
    let top = top.trim().parse::<i64>().map_err(|_| wrong)?;
    let bottom = bottom.trim().parse::<i64>().map_err(|_| wrong)?;
    // Ein Takt darf länger sein als eine ganze Note, auch in kleinen Schritten.
    let sensible = 1..=TickGrid::MAX_BAR as i64;
    if !sensible.contains(&top) || !sensible.contains(&bottom) {
        return Err(wrong.into());
    }
    let ticks = TickGrid::ticks(Rational64::new(top, bottom)?)?;
    if !ticks.is_multiple_of(TickGrid::value(TickGrid::SHORTEST, 0)?) {
        return Err(wrong.into());
    }
    Ok(ticks)
}

/// Setzt, ändert oder entfernt den Auftakt. Ein leerer Text entfernt ihn.
pub(super) fn pickup(session: &mut DocumentSession, text: &str) -> Result<()> {
    let score = &session.document().scores[0];
    let first = &score.measures[0];
    if text.trim().is_empty() {
        if !first.is_pickup() {
            return Err("Das Stück hat keinen Auftakt.".into());
        }
        return remove(session);
    }
    let ticks = length(text)?;
    if ticks >= TickGrid::ticks(first.nominal().duration())? {
        return Err("Ein Auftakt ist kürzer als ein ganzer Takt.".into());
    }
    let duration = TickGrid::time(ticks)?;
    if first.is_pickup() {
        let mut measure = first.clone();
        measure.set_effective_duration(duration)?;
        if measure != *first {
            let command = SetMeasuresCommand::new(score.id(), vec![measure]);
            session
                .execute(Box::new(command))
                .map_err(|_| "Die Noten im Auftakt brauchen mehr Platz.")?;
        }
        return Ok(());
    }
    if score.measures.len() >= MAX_BARS {
        return Err(format!("Mehr als {MAX_BARS} Takte sind nicht möglich.").into());
    }
    let mut measure = Measure::new(
        id()?,
        first.nominal().clone(),
        duration,
        Barline::Single,
        Barline::Single,
    )?;
    measure.set_pickup(true);
    let (from, to) = (first.id(), measure.id());
    let insert = InsertMeasureCommand::new(score.id(), 0, measure);
    let mut info = insert.metadata();
    info.id = "measure.pickup";
    (info.name_german, info.name_english) = ("Auftakt einfügen", "Insert pickup");
    let mut steps: Vec<Box<dyn EditCommand>> = vec![Box::new(insert)];
    steps.extend(opening(score, from, to)?);
    session.execute(Box::new(CommandGroup::new(info, steps)?))?;
    Ok(())
}
/// Tatsächliche Länge eines Takts, die Taktart bleibt. Leer gilt wieder sie.
fn last(session: &mut DocumentSession, bar: usize, text: &str) -> Result<()> {
    let score = &session.document().scores[0];
    let own = score.measures.get(bar).ok_or(PLACE)?;
    if own.is_pickup() {
        return pickup(session, text);
    }
    let duration = match text.trim() {
        "" => own.nominal().duration(),
        text => TickGrid::time(length(text)?)?,
    };
    if TickGrid::ticks(duration)? > TickGrid::MAX_BAR {
        return Err("Ein Takt dauert höchstens vier Ganze.".into());
    }
    let mut measure = own.clone();
    measure.set_effective_duration(duration)?;
    measure.set_compensation(duration != own.nominal().duration());
    if measure != *own {
        let command = SetMeasuresCommand::new(score.id(), vec![measure]);
        session
            .execute(Box::new(command))
            .map_err(|_| "Die Noten in diesem Takt brauchen mehr Platz.")?;
    }
    Ok(())
}
/// Kennzeichnet einen Takt nach seiner Länge. Der zweite Teil eines geteilten
/// Takts erhält keine eigene Zahl.
fn settle(session: &mut DocumentSession, bar: usize, counted: Option<bool>) -> Result<()> {
    let score = &session.document().scores[0];
    let mut own = score.measures.get(bar).ok_or(PLACE)?.clone();
    let odd = own.effective_duration() != own.nominal().duration();
    own.set_compensation(odd && !own.is_pickup());
    if let Some(counted) = counted {
        let mut rule = own.numbering();
        rule.counted = counted;
        own.set_numbering(rule);
    }
    if own != score.measures[bar] {
        session.execute(Box::new(SetMeasuresCommand::new(score.id(), vec![own])))?;
    }
    Ok(())
}
impl Editor {
    /// Ändert die Länge eines Takts. Pausen, die nicht mehr passen, entfallen.
    pub(super) fn lasting(&mut self, bar: usize, text: &str) -> Result<()> {
        self.at_once("Taktlänge ändern", |editor| {
            let score = &editor.session.document().scores[0];
            let own = score.measures.get(bar).ok_or(PLACE)?;
            meter::common(score, bar, bar)?;
            if !text.trim().is_empty() && !own.is_pickup() {
                let (grid, end) = (TickGrid::new(score)?, length(text)?);
                let mut late = Vec::new();
                for (staff, line) in score.staves().enumerate() {
                    for event in line.measures[bar].voices.voices.iter().flatten() {
                        let start = TickGrid::ticks(event.offset)?;
                        let silent = matches!(event.kind, EventKind::Rest(_));
                        if silent && start + grid.duration(event)? > end {
                            let voice = usize::from(event.voice.get() - 1);
                            let lane = Lane { staff, voice };
                            late.push((lane, grid.bounds()[bar] + start));
                        }
                    }
                }
                for (lane, slot) in late {
                    let place = notes::Place { lane, slot };
                    notes::erase(&mut editor.session, place, None)?;
                }
            }
            last(&mut editor.session, bar, text)
        })
    }
    /// Teilt einen Takt an einer Stelle in zwei kürzere derselben Taktart.
    pub(super) fn split_bar(&mut self, slot: usize) -> Result<()> {
        self.at_once("Takt teilen", |editor| {
            let score = &editor.session.document().scores[0];
            if score.measures.len() >= MAX_BARS {
                return Err(format!("Mehr als {MAX_BARS} Takte sind nicht möglich.").into());
            }
            let (bar, offset) = TickGrid::new(score)?.locate(slot)?;
            if offset == Rational64::ZERO {
                return Err("Setze den Cursor in den Takt, dorthin, wo er enden soll.".into());
            }
            meter::common(score, bar, bar)?;
            let command =
                SplitMeasureCommand::new(score.id(), score.measures[bar].id(), offset, id()?);
            editor
                .session
                .execute(Box::new(command))
                .map_err(|_| "Hier klingt noch eine Note. Teile sie zuerst.")?;
            settle(&mut editor.session, bar, None)?;
            settle(&mut editor.session, bar + 1, Some(false))
        })
    }
    /// Verbindet einen Takt mit dem folgenden.
    pub(super) fn join_bar(&mut self, bar: usize) -> Result<()> {
        self.at_once("Takte verbinden", |editor| {
            let score = &editor.session.document().scores[0];
            let (Some(own), Some(next)) = (score.measures.get(bar), score.measures.get(bar + 1))
            else {
                return Err("Danach folgt kein Takt mehr.".into());
            };
            meter::common(score, bar, bar + 1)?;
            let length = own
                .effective_duration()
                .checked_add(next.effective_duration())?;
            if TickGrid::ticks(length)? > TickGrid::MAX_BAR {
                return Err("Der gemeinsame Takt wäre länger als vier Ganze.".into());
            }
            if own.nominal() != next.nominal() {
                return Err("Diese Takte haben verschiedene Taktarten.".into());
            }
            if switch::begins(score, bar + 1) {
                return Err("Im zweiten Takt wechselt ein Instrument oder die Linienzahl.".into());
            }
            let (score, own, next) = (score.id(), own.id(), next.id());
            settle(&mut editor.session, bar + 1, Some(true))?;
            let command = JoinMeasureCommand::new(score, own, next);
            editor.session.execute(Box::new(command)).map_err(|_| {
                "Zwischen diesen Takten steht ein Taktstrich, eine Wiederholung oder ein Abschnitt."
            })?;
            settle(&mut editor.session, bar, None)
        })
    }
}
fn remove(session: &mut DocumentSession) -> Result<()> {
    let score = &session.document().scores[0];
    let own = score.measures[0].id();
    let next = score.measures.get(1).ok_or(FULL)?.id();
    let empty = |s: &Staff| s.measures[0].voices.voices.iter().all(Vec::is_empty);
    if !score.staves().all(empty) {
        return Err(FULL.into());
    }
    let delete = DeleteMeasureCommand::new(score.id(), own);
    let mut info = delete.metadata();
    (info.name_german, info.name_english) = ("Auftakt entfernen", "Remove pickup");
    let mut steps: Vec<Box<dyn EditCommand>> = form::without(score, 0)?.into_iter().collect();
    steps.extend(opening(score, own, next)?);
    steps.push(Box::new(delete));
    let group = Box::new(CommandGroup::new(info, steps)?);
    let command = place::cleaned(session.document(), group, &[own])?;
    session.execute(command).map_err(|_| FULL)?;
    Ok(())
}
/// Schlüssel, Tonart und Tempo des Anfangs ziehen in einen anderen Takt um.
fn opening(score: &Score, from: ObjectId, to: ObjectId) -> Result<Vec<Box<dyn EditCommand>>> {
    let starts = |anchor: TimeAnchor, bar: ObjectId| {
        let offset = anchor.offset().unwrap_or(Rational64::ZERO);
        anchor.measure_id() == Some(bar) && offset == Rational64::ZERO
    };
    let there = TimeAnchor::measure_start(to);
    let (mut clefs, mut keys) = (Vec::new(), Vec::new());
    for staff in score.staves() {
        // Was am Ziel schon steht, hat Vorrang.
        let taken = staff.clef_track.iter().any(|c| starts(c.anchor, to));
        let own = staff.clef_track.iter();
        let own = own.filter(|c| !(taken && starts(c.anchor, from)));
        let own = own.map(|c| match starts(c.anchor, from) {
            true => ClefChange::new(c.id(), there, c.clef),
            false => *c,
        });
        clefs.push((staff.id(), own.collect()));
        let taken = staff.key_track.iter().any(|c| starts(c.anchor, to));
        let own = staff.key_track.iter();
        let own = own.filter(|c| !(taken && starts(c.anchor, from)));
        let own = own.map(|c| match starts(c.anchor, from) {
            true => KeyChange::new(c.id(), there, c.signature.clone()),
            false => c.clone(),
        });
        keys.push((staff.id(), own.collect()));
    }
    let mut marks = score.marks.clone();
    for mark in &mut marks {
        if let (MarkKind::Tempo, MarkAnchor::Position { time }) = (mark.kind, mark.anchor)
            && starts(time, from)
        {
            mark.anchor = MarkAnchor::Position {
                time: TimeAnchor::measure_offset(to, Rational64::ZERO),
            };
        }
    }
    Ok(vec![
        Box::new(SetClefCommand::new(score.id(), clefs)),
        Box::new(SetKeyCommand::from_tracks(score.id(), keys)),
        Box::new(SetMarksCommand::new(score.id(), marks)),
    ])
}

/// Entfernt Takte aus allen Zeilen, auf Wunsch mit allem, was in ihnen steht.
/// Tempo und Swing gehen auf den nächsten Takt über.
pub(super) fn remove_range(
    session: &mut DocumentSession,
    first: usize,
    last: usize,
    full: bool,
) -> Result<()> {
    let score = &session.document().scores[0];
    if first == 0 {
        return Err("Der erste Takt trägt die Schlüssel und bleibt erhalten.".into());
    }
    if first > last || last >= score.measures.len() {
        return Err("Der Takt fehlt.".into());
    }
    let filled = |s: &Staff| {
        let mut own = s.measures[first..=last].iter();
        own.any(|m| m.voices.voices.iter().any(|v| !v.is_empty()))
    };
    if !full && score.staves().any(filled) {
        return Err("Es lassen sich nur leere Takte entfernen.".into());
    }
    let mut scratch = session.document().clone();
    let mut steps: Vec<Box<dyn EditCommand>> = Vec::new();
    let mut info = None;
    if full {
        let clear = || -> Result<_> {
            let mut edit = velin_command::VoiceEdit::new(score);
            for lane in edit.lanes() {
                for bar in first..=last {
                    if !edit.events(lane, bar)?.is_empty() {
                        edit.events_mut(lane, bar)?.clear();
                    }
                }
            }
            let grid = TickGrid::new(score)?;
            let (from, to) = (grid.bounds()[first], grid.bounds()[last + 1]);
            let after = grid.anchor(to)?;
            let known = score.marks.clone();
            let mut kept = Vec::with_capacity(edit.marks.len());
            for mut mark in std::mem::take(&mut edit.marks) {
                let gone = |time| Ok::<_, &str>((from..to).contains(&grid.position(time)?));
                match &mut mark.anchor {
                    MarkAnchor::Position { time } if gone(*time)? => {
                        let own = (mark.kind, mark.scope);
                        let moves = mark.kind == MarkKind::Tempo && to < grid.end();
                        let taken = known.iter().any(|m| {
                            (m.kind, m.scope) == own
                                && m.anchor == MarkAnchor::Position { time: after }
                        });
                        if !moves || taken {
                            continue;
                        }
                        *time = after;
                    }
                    MarkAnchor::TimeSpan { start, end } => {
                        for time in [&mut *start, &mut *end] {
                            if gone(*time)? {
                                *time = after;
                            }
                        }
                        if grid.position(*start)? >= grid.position(*end)? {
                            continue;
                        }
                    }
                    _ => {}
                }
                kept.push(mark);
            }
            edit.marks = kept;
            Ok(edit.finish("measure.remove", "Takte entfernen", "Remove measures")?)
        };
        let own = clear()?;
        if own.changes() {
            info = Some(own.metadata());
            clear()?.execute(&mut scratch, &mut Default::default())?;
            steps.push(Box::new(own));
        }
    }
    for _ in first..=last {
        let plan = || -> Result<_> {
            let score = &scratch.scores[0];
            let command = key::remove_bar(&scratch, first)?;
            let gone = [score.measures[first].id()];
            place::cleaned(&scratch, command, &gone)
        };
        let (own, mut trial) = (plan()?, plan()?);
        trial
            .execute(&mut scratch, &mut Default::default())
            .map_err(|_| "Dieser Takt trägt noch Zeichen oder Verweise.")?;
        steps.push(own);
    }
    let info = info.unwrap_or_else(|| steps[0].metadata());
    session
        .execute(Box::new(CommandGroup::new(info, steps)?))
        .map_err(|_| "Dieser Takt trägt noch Zeichen oder Verweise.")?;
    Ok(())
}

/// Name einer Strichform in Anfragen und auf der Seite, einfach ist leer.
pub(super) const fn line_name(line: Barline) -> Option<&'static str> {
    Some(match line {
        Barline::Single => "",
        Barline::Double => "double",
        Barline::Dashed => "dashed",
        Barline::Dotted => "dotted",
        Barline::End => "end",
        Barline::Reverse => "reverse",
        Barline::Heavy => "heavy",
        Barline::DoubleHeavy => "heavies",
        Barline::None => "none",
        _ => return None,
    })
}
/// Form des Strichs am Ende eines Takts.
pub(super) fn barline(session: &mut DocumentSession, bar: usize, kind: &str) -> Result<()> {
    let score = &session.document().scores[0];
    let line = match kind {
        "single" => Barline::Single,
        "double" => Barline::Double,
        "dashed" => Barline::Dashed,
        "dotted" => Barline::Dotted,
        "end" => Barline::End,
        "reverse" => Barline::Reverse,
        "heavy" => Barline::Heavy,
        "heavies" => Barline::DoubleHeavy,
        "none" => Barline::None,
        _ => return Err("Diesen Taktstrich gibt es nicht.".into()),
    };
    let mut measure = score.measures.get(bar).ok_or("Der Takt fehlt.")?.clone();
    if measure.right_barline() != line {
        measure.set_right_barline(line);
        let command = SetMeasuresCommand::new(score.id(), vec![measure]);
        session.execute(Box::new(command))?;
    }
    Ok(())
}

/// Bindet Schlüssel, Tonarten und Rahmen vom bisherigen Anfang an den neuen
/// ersten Takt.
pub(super) fn lead(session: &mut DocumentSession, old: ObjectId) -> Result<()> {
    let doc = session.document();
    let score = &doc.scores[0];
    let new = score.measures[0].id();
    let mut all =
        velin_command::SetEnsembleCommand::current(doc, score.id()).ok_or("Partitur fehlt")?;
    let shift = |anchor: &mut TimeAnchor| {
        if let TimeAnchor::Measure {
            measure_id, offset, ..
        } = anchor
            && *measure_id == old
            && offset.is_zero()
        {
            *measure_id = new;
        }
    };
    for staff in all.instruments.iter_mut().flat_map(|p| &mut p.staves) {
        staff
            .clef_track
            .iter_mut()
            .for_each(|c| shift(&mut c.anchor));
        staff
            .key_track
            .iter_mut()
            .for_each(|k| shift(&mut k.anchor));
    }
    let command = velin_command::SetEnsembleCommand::new(score.id(), "Takte einfügen", all);
    let mut frames = score.frames.clone();
    for frame in frames.iter_mut().filter(|f| f.measure == Some(old)) {
        frame.measure = Some(new);
    }
    let framed = (frames != score.frames).then(|| {
        velin_command::SetFramesCommand::new(
            score.id(),
            frames,
            score.sections.clone(),
            doc.resources.clone(),
        )
    });
    session.execute(Box::new(command))?;
    if let Some(command) = framed {
        session.execute(Box::new(command))?;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;
    const Q: usize = 2 * TickGrid::EIGHTH;
    fn ask(e: &mut Editor, command: &Value) -> Value {
        e.request(command.to_string().as_bytes())
    }
    fn good(e: &mut Editor, command: &Value) {
        let reply = ask(e, command);
        assert!(reply["error"].is_null(), "{command}: {reply}");
    }
    fn state(e: &mut Editor) -> Value {
        e.snapshot().unwrap()
    }

    #[test]
    fn a_pickup_takes_exactly_its_length() {
        // MS-089: ein Achtel vor dem ersten vollen 4/4-Takt.
        let mut e = Editor::new().unwrap();
        good(
            &mut e,
            &json!({"op":"key","first":0,"last":15,"text":"D-Dur","notes":"keep"}),
        );
        good(
            &mut e,
            &json!({"op":"clef","staff":0,"slot":0,"text":"alt"}),
        );
        good(
            &mut e,
            &json!({"op":"expression","staff":0,"slot":0,"text":"tempo 90"}),
        );
        good(
            &mut e,
            &json!({"op":"insert","staff":0,"slot":0,"length":-2,"pitch":0}),
        );
        let before = state(&mut e);
        good(&mut e, &json!({"op":"pickup","text":"1/8"}));
        let now = state(&mut e);
        let bars = now["bars"].as_array().unwrap();
        assert_eq!(bars.len(), 17);
        assert_eq!(
            (&bars[0]["ticks"], &bars[0]["pickup"]),
            (&json!(24 * U), &json!(true))
        );
        assert_eq!(bars[1]["start"], 24 * U);
        // Vorzeichen, Schlüssel, Taktart und Tempo stehen vor dem Auftakt.
        assert_eq!(
            (&bars[0]["fifths"], &bars[0]["numerator"]),
            (&json!(2), &json!(4))
        );
        assert_eq!(
            (&bars[1]["signature"], &bars[1]["changed"]),
            (&json!(false), &json!(false))
        );
        assert_eq!(now["marks"][0]["slot"], 0);
        let events = now["events"].as_array().unwrap();
        assert!(
            events
                .iter()
                .any(|n| n["slot"] == 24 * U && n["pitches"] == json!([0]))
        );
        // Eine Viertel passt nicht hinein, ein Achtel schon.
        let long = json!({"op":"insert","staff":0,"slot":0,"length":-2,"pitch":4});
        let short = json!({"op":"insert","staff":0,"slot":0,"length":-3,"pitch":4});
        let reply = ask(&mut e, &long);
        if reply["error"].is_null() {
            // Lange Werte gehen gebunden über den Taktstrich, sofern dort Platz ist.
            good(&mut e, &json!({"op":"undo"}));
        }
        good(&mut e, &short);
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        // Ein Achtel bei 90 je Minute dauert ein Drittel einer Sekunde.
        assert_eq!(line.notes[1].start, u64::from(velin_playback::RATE) / 3);
        // Der Klick zählt die letzte Zählzeit des gedachten Takts.
        let options = velin_playback::Options {
            count: 1,
            click: true,
            ..Default::default()
        };
        let line = velin_playback::Timeline::play(score, 0, 1., options).unwrap();
        let ticks = |f: u64| f as f64 * 1.5 / f64::from(velin_playback::RATE);
        assert!(
            (ticks(line.lead) - 7.5).abs() < 1e-3,
            "{}",
            ticks(line.lead)
        );
        assert!(ask(&mut e, &json!({"op":"pickup","text":""}))["error"].is_string());
        good(&mut e, &json!({"op":"undo"}));
        good(&mut e, &json!({"op":"pickup","text":"3/8"}));
        assert_eq!(state(&mut e)["bars"][0]["ticks"], 72 * U);
        good(&mut e, &json!({"op":"pickup","text":""}));
        let after = state(&mut e);
        assert_eq!(after["bars"], before["bars"]);
        assert_eq!(after["marks"], before["marks"]);
        for wrong in ["4/4", "1/7", "x", "0/4"] {
            assert!(ask(&mut e, &json!({"op":"pickup","text":wrong}))["error"].is_string());
        }
    }
    #[test]
    fn a_new_meter_keeps_the_pickup() {
        let mut e = Editor::new().unwrap();
        good(&mut e, &json!({"op":"pickup","text":"1/8"}));
        good(
            &mut e,
            &json!({"op":"meter","first":0,"last":16,"text":"3/4"}),
        );
        let now = state(&mut e);
        assert_eq!(
            (&now["bars"][0]["ticks"], &now["bars"][0]["numerator"]),
            (&json!(24 * U), &json!(3))
        );
        assert_eq!(now["bars"][1]["ticks"], 144 * U);
        assert_eq!(now["bars"][1]["changed"], false);
    }
    #[test]
    fn barlines_and_pickup_survive_musicxml() {
        let mut e = Editor::new().unwrap();
        good(&mut e, &json!({"op":"pickup","text":"1/4"}));
        good(
            &mut e,
            &json!({"op":"insert","staff":0,"slot":0,"length":-2,"pitch":4}),
        );
        good(
            &mut e,
            &json!({"op":"insert","staff":0,"slot":Q,"length":0,"pitch":5}),
        );
        let kinds = [
            "double", "dashed", "dotted", "end", "reverse", "heavy", "heavies", "none",
        ];
        for (i, kind) in kinds.iter().enumerate() {
            good(&mut e, &json!({"op":"barline","bar":i + 1,"kind":kind}));
        }
        let lines = |e: &mut Editor| {
            let now = state(e);
            let bars = now["bars"].as_array().unwrap().iter();
            bars.map(|b| (b["line"].clone(), b["ticks"].clone()))
                .collect::<Vec<_>>()
        };
        let own = lines(&mut e);
        assert_eq!(own[2].0, "dashed");
        let text = musicxml::export(e.session.document()).unwrap();
        assert!(text.contains("implicit=\"yes\""));
        let root = velin_format::xml::parse(&text).unwrap();
        let (mut back, report) = musicxml::import(&root).unwrap();
        assert_eq!(report, Vec::<String>::new());
        assert_eq!(lines(&mut back), own);
        assert_eq!(state(&mut back)["events"], state(&mut e)["events"]);
        good(&mut e, &json!({"op":"barline","bar":2,"kind":"single"}));
        assert_eq!(lines(&mut e)[2].0, Value::Null);
        assert!(ask(&mut e, &json!({"op":"barline","bar":2,"kind":"x"}))["error"].is_string());
    }
    #[test]
    fn respelling_changes_the_line_but_not_the_sound() {
        // MS-128
        let mut e = Editor::new().unwrap();
        good(
            &mut e,
            &json!({"op":"insert","staff":0,"slot":0,"length":-2,"pitch":0,"alter":1}),
        );
        let look = |e: &mut Editor| {
            let now = state(e);
            let own = &now["events"][0];
            (
                own["pitches"][0].as_i64().unwrap(),
                own["alterations"][0].as_i64().unwrap(),
            )
        };
        let tone = |e: &Editor| {
            let score = &e.session.document().scores[0];
            velin_playback::Timeline::piano(score, 0, 1., None)
                .unwrap()
                .notes[0]
                .midi
        };
        let turn = json!({"op":"respell","staff":0,"slot":0,"last":0,"pitch":null});
        assert_eq!((look(&mut e), tone(&e)), ((0, 1), 61));
        good(&mut e, &turn);
        assert_eq!((look(&mut e), tone(&e)), ((1, -1), 61));
        good(&mut e, &turn);
        assert_eq!(look(&mut e), (0, 1));
        // Natürliche Töne wechseln zum Nachbarn oder zum Doppelzeichen.
        for (pitch, other) in [(2, (3, -1)), (3, (2, 1)), (6, (7, -1)), (1, (2, -2))] {
            good(&mut e, &json!({"op":"cut","staff":0,"slot":0,"last":0}));
            good(
                &mut e,
                &json!({"op":"insert","staff":0,"slot":0,"length":-2,"pitch":pitch,"alter":0}),
            );
            let sound = tone(&e);
            good(&mut e, &turn);
            assert_eq!((look(&mut e), tone(&e)), (other, sound));
            good(&mut e, &turn);
            assert_eq!(look(&mut e), (pitch, 0));
        }
    }
}
