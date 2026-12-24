//! Parse and round-trip the supported subset of B03 expression commands.
use super::*;
use velin_command::SetMarksCommand;

const DYNAMICS: [&str; 10] = ["ppp", "pp", "p", "mp", "mf", "f", "ff", "fff", "sfz", "fp"];

fn parse(input: &str) -> Result<(MarkKind, Option<MarkParameters>)> {
    use MarkKind::{Dynamic, Fermata, Tempo};
    use MarkParameters::{Numeric, Text};
    let text = input.trim().to_lowercase().replace(" %", "%");
    let words: Vec<_> = text.split_whitespace().collect();
    Ok(match words.as_slice() {
        [d] if DYNAMICS.contains(d) => (Dynamic, Some(Text((*d).into()))),
        ["fermate"] => (Fermata, Some(Numeric(150))),
        ["fermate", amount] => {
            let value = amount
                .trim_end_matches('%')
                .parse::<i64>()
                .map_err(|_| "Fermate als Prozentzahl eingeben.")?;
            if !(100..=1600).contains(&value) || value % 5 != 0 {
                return Err("Fermate von 100 bis 1600 % in 5er-Schritten wählen.".into());
            }
            (Fermata, Some(Numeric(value)))
        }
        ["tempo", bpm] | ["rit", bpm] | ["accel", bpm] => {
            let value = bpm
                .parse::<i64>()
                .map_err(|_| "Tempo als ganze Zahl eingeben.")?;
            if !(1..=1000).contains(&value) {
                return Err("Tempo von 1 bis 1000 wählen.".into());
            }
            (
                Tempo,
                Some(if words[0] == "tempo" {
                    Numeric(value)
                } else {
                    Text(format!("{} {value}", words[0]))
                }),
            )
        }
        ["a", "tempo"] | ["rit"] => (Tempo, Some(Text(words.join(" ")))),
        ["gerade"] => (Tempo, Some(Text("gerade".into()))),
        ["swing", rest @ ..] => {
            let (unit, ratio) = match rest {
                [] => ("8", "60"),
                ["8" | "16"] => (rest[0], "60"),
                [ratio] => ("8", *ratio),
                [unit, ratio] => (*unit, *ratio),
                _ => ("", ""),
            };
            let text = format!("swing {unit} {}", ratio.trim_end_matches('%'));
            if velin_playback::swing::parse(&text).is_none() {
                return Err("Swing von 50 bis 80 % oder 2/3 wählen, etwa swing 16 55.".into());
            }
            (Tempo, Some(Text(text)))
        }
        ["ohne", "swing"] => (Tempo, None),
        ["ohne", "dynamik"] => (Dynamic, None),
        ["ohne", "fermate"] => (Fermata, None),
        ["ohne", "tempo"] => (Tempo, None),
        _ => return Err("Unbekannter Befehl. Beispiele sind mf, rit 90 und fermate 150%.".into()),
    })
}

pub(super) fn command(
    session: &mut DocumentSession,
    lane: impl Into<Lane>,
    slot: usize,
    end: Option<usize>,
    text: &str,
) -> Result<()> {
    let lane = lane.into();
    let input = text.trim().to_lowercase();
    if grace::command(session, lane, slot, &input)?
        || signs::command(session, lane, slot, end, &input)?
        || links::command(session, lane, slot, end, &input)?
        || spans::command(session, lane, slot, end, &input)?
    {
        return Ok(());
    }
    if let Some(marking) = tempo_text(text.trim(), &input)? {
        return apply_to(session, lane, slot, &marking.text(), false);
    }
    let (own, input) = own_voice(&input)?;
    let lane = Lane {
        voice: own.unwrap_or(lane.voice),
        ..lane
    };
    if !input.contains(['<', '>']) && input != "ohne gabel" {
        return apply_to(session, lane, slot, input, own.is_some());
    }
    let grid = TickGrid::new(&session.document().scores[0])?;
    if slot >= grid.end() {
        return Err("Ungültige Auswahl".into());
    }
    let score = &session.document().scores[0];
    let missing = "Diese Notenzeile gibt es nicht.";
    let instrument = score.instrument_at(lane.staff).ok_or(missing)?;
    let start = grid.anchor(slot)?;
    let scope = match own {
        Some(_) => MarkScope::Voice {
            staff_id: score.staff_at(lane.staff).ok_or(missing)?.id(),
            voice: lane.number()?,
        },
        None => MarkScope::Instrument {
            instrument_id: instrument.id(),
        },
    };
    let mut list = score.marks.clone();
    list.retain(|m|!matches!(m.anchor, MarkAnchor::TimeSpan{start:a,..} if m.kind==MarkKind::Hairpin && a==start && m.scope==scope));
    if input == "ohne gabel" {
        if list == score.marks {
            return Err("Keine Gabel an dieser Stelle".into());
        }
    } else {
        let direction = if input.contains('<') { '<' } else { '>' };
        let (left, right) = input.split_once(direction).ok_or("Gabel fehlt")?;
        let (left, right) = (left.trim(), right.trim());
        let rank = |d: &str| {
            DYNAMICS[..8]
                .iter()
                .position(|v| *v == d)
                .ok_or("Gib zwei Dynamikstufen an, etwa p < f.")
        };
        let (a, b) = (rank(left)?, rank(right)?);
        if a == b || (a < b) != (direction == '<') {
            return Err("Richtung prüfen oder Gabel wenden.".into());
        }
        let (bar, offset) = grid.locate(slot)?;
        let event = lane
            .at(score.staff_at(lane.staff).ok_or(missing)?, bar)?
            .iter()
            .find(|e| e.offset == offset)
            .ok_or("Wähle zuerst einen Einsatz.")?;
        let target = end.unwrap_or(slot + grid.duration(event)?);
        if target <= slot || target > grid.end() {
            return Err("Das Ziel muss nach dem Start liegen.".into());
        }
        let finish = grid.anchor(target)?;
        for m in &list {
            if let MarkAnchor::TimeSpan {
                start: old,
                end: other,
            } = m.anchor
                && m.kind == MarkKind::Hairpin
                && m.scope == scope
                && grid.position(old)? < target
                && grid.position(other)? > slot
            {
                return Err("Diese Gabel würde eine andere überlappen.".into());
            }
        }
        let order = session
            .revision()
            .get()
            .checked_add(1)
            .ok_or("Revision zu groß")?;
        for (time, dynamic) in [(start, left), (finish, right)] {
            let at = MarkAnchor::Position { time };
            let params = MarkParameters::Text(dynamic.to_owned());
            if let Some(old) = list
                .iter_mut()
                .find(|m| m.kind == MarkKind::Dynamic && m.anchor == at && m.scope == scope)
            {
                old.parameters = params;
            } else {
                let mut m = Mark::new(id()?, MarkKind::Dynamic, at, order)?;
                m.scope = scope;
                m.parameters = params;
                list.push(m);
            }
        }
        let mut line = Mark::new(
            id()?,
            MarkKind::Hairpin,
            MarkAnchor::TimeSpan { start, end: finish },
            order,
        )?;
        line.parameters = MarkParameters::Text(direction.to_string());
        line.scope = scope;
        list.push(line);
    }
    session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    Ok(())
}

/// „stimme 2 p“ gilt nur für diese Stimme statt für das ganze Instrument.
fn own_voice(input: &str) -> Result<(Option<usize>, &str)> {
    let Some(rest) = input.strip_prefix("stimme ") else {
        return Ok((None, input));
    };
    let (number, rest) = rest.trim().split_once(' ').ok_or("Dynamik fehlt")?;
    match number.parse::<usize>() {
        Ok(n @ 1..=Lane::VOICES) => Ok((Some(n - 1), rest.trim())),
        _ => Err("Wähle Stimme 1 bis 4.".into()),
    }
}

/// Tempo in Worten wie „tempo Allegro“, „Andante 8=96“ oder „4=4.“.
fn tempo_text(text: &str, input: &str) -> Result<Option<velin_playback::tempo::Marking>> {
    use velin_playback::tempo;
    if parse(input).is_ok() || input.contains(['<', '>']) {
        return Ok(None);
    }
    let own = input.strip_prefix("tempo ").map(|_| text[6..].trim());
    if let Some(own) = own {
        if own.parse::<i64>().is_ok() {
            return Ok(None);
        }
        let marking = tempo::parse(own);
        return Ok(Some(marking.ok_or(
            "Ergänze eine Zahl, etwa Tempo Groovig 96, oder einen Notenwert wie 4.=60.",
        )?));
    }
    // Ohne „tempo“ nur, was eindeutig eines ist.
    let first = input.split_whitespace().next().unwrap_or("");
    let marking = tempo::parse(text);
    Ok(marking.filter(|m| m.words.is_empty() || tempo::parse(first).is_some()))
}

#[cfg(test)]
fn apply(
    session: &mut DocumentSession,
    lane: impl Into<Lane>,
    slot: usize,
    text: &str,
) -> Result<()> {
    apply_to(session, lane.into(), slot, text, false)
}
fn apply_to(
    session: &mut DocumentSession,
    lane: Lane,
    slot: usize,
    text: &str,
    own: bool,
) -> Result<()> {
    let grid = TickGrid::new(&session.document().scores[0])?;
    if slot >= grid.end() {
        return Err("Außerhalb des Stücks".into());
    }
    let score = &session.document().scores[0];
    let missing = "Diese Notenzeile gibt es nicht.";
    let instrument = score.instrument_at(lane.staff).ok_or(missing)?;
    let line = score.staff_at(lane.staff).ok_or(missing)?;
    let (bar, offset) = grid.locate(slot)?;
    let (kind, parameters) = match velin_playback::tempo::parse(text) {
        Some(marking) if parse(text).is_err() => {
            let text = MarkParameters::Text(marking.text());
            (MarkKind::Tempo, Some(text))
        }
        _ => parse(text)?,
    };
    if kind == MarkKind::Fermata
        && parameters.is_some()
        && !lane.at(line, bar)?.iter().any(|e| e.offset == offset)
    {
        return Err("Für eine Fermate zuerst eine Note oder Pause auswählen.".into());
    }
    let scope = match kind {
        MarkKind::Fermata => MarkScope::Staff {
            staff_id: line.id(),
        },
        MarkKind::Dynamic if own => MarkScope::Voice {
            staff_id: line.id(),
            voice: lane.number()?,
        },
        _ if own => return Err("Nur Dynamik gilt für einzelne Stimmen.".into()),
        MarkKind::Dynamic => MarkScope::Instrument {
            instrument_id: instrument.id(),
        },
        _ => MarkScope::Default,
    };
    let anchor = MarkAnchor::Position {
        time: TimeAnchor::measure_offset(score.measures[bar].id(), offset),
    };
    let mut list = score.marks.clone();
    // Swing und Tempo dürfen an derselben Stelle stehen.
    let swing = text.contains("swing") || text.trim() == "gerade";
    let swings = |m: &Mark| label(&m.parameters).is_some();
    let old = list.iter().position(|m| {
        m.kind == kind && m.anchor == anchor && m.scope == scope && swings(m) == swing
    });
    match (old, parameters) {
        (Some(i), Some(p)) => list[i].parameters = p,
        (Some(i), None) => {
            list.remove(i);
        }
        (None, None) => return Err("Hier gibt es kein solches Zeichen.".into()),
        (None, Some(p)) => {
            let mut m = Mark::new(
                id()?,
                kind,
                anchor,
                session
                    .revision()
                    .get()
                    .checked_add(1)
                    .ok_or("Revision zu groß")?,
            )?;
            m.parameters = p;
            m.scope = scope;
            list.push(m);
        }
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(())
}

/// Druckbild eines Swingzeichens, sonst nichts.
fn label(parameters: &MarkParameters) -> Option<String> {
    let MarkParameters::Text(text) = parameters else {
        return None;
    };
    let swing = velin_playback::swing::parse(text)?;
    let Some(swing) = swing else {
        return Some("Gerade".into());
    };
    let unit = if swing.unit < TickGrid::EIGHTH {
        " (Sechzehntel)"
    } else {
        ""
    };
    Some(format!("Swing{unit}"))
}
/// Zeichen der gezeigten Zeilen. Tempo gilt für alle und steht immer oben.
pub(super) fn within(marks: Vec<Value>, shown: &std::ops::Range<usize>) -> Vec<Value> {
    let place = |mut mark: Value| {
        if mark["all"] != true {
            let staff = usize::try_from(mark["staff"].as_u64()?).ok()?;
            let row = shown.contains(&staff).then(|| staff - shown.start)?;
            mark["staff"] = row.into();
        }
        Some(mark)
    };
    marks.into_iter().filter_map(place).collect()
}

#[cfg(test)]
fn snapshot(score: &Score) -> Result<Vec<Value>> {
    read(score, false)
}
pub(super) fn read(score: &Score, written: bool) -> Result<Vec<Value>> {
    let texts = texts::Reader::new(score, written)?;
    // Erste Zeile jedes Instruments, dort steht seine Dynamik.
    let mut tops = std::collections::HashMap::new();
    let mut next = 0;
    for part in &score.instruments {
        tops.insert(part.id(), next);
        next += part.staves.len();
    }
    let top = |scope: MarkScope| match scope {
        MarkScope::Instrument { instrument_id } => tops.get(&instrument_id).copied(),
        MarkScope::Voice { staff_id, .. } => score.staves().position(|s| s.id() == staff_id),
        _ => None,
    };
    let grid = TickGrid::new(score)?;
    let mut result = Vec::new();
    let error = "Das Stück enthält ein noch nicht unterstütztes Zeichen.";
    for mark in &score.marks {
        if mark.kind == MarkKind::RestBreak {
            // Wirkt nur im Auszug und steht nie auf der Seite.
            continue;
        }
        if mark.visible
            && mark.playback == PlaybackMode::Auto
            && !matches!(
                mark.anchor,
                MarkAnchor::Position { .. } | MarkAnchor::TimeSpan { .. }
            )
        {
            // Haltebögen und Zeichen an Noten liest der Satz selbst.
            continue;
        }
        if let (true, MarkAnchor::Position { time }) = (mark.visible, mark.anchor) {
            let staff = top(mark.scope).unwrap_or(0);
            if let Some(mut text) = texts.describe(mark, staff)? {
                text["id"] = mark.id().to_string().into();
                text["staff"] = staff.into();
                text["slot"] = grid.position(time)?.into();
                result.push(text);
                continue;
            }
        }
        if !mark.visible || mark.playback != PlaybackMode::Auto || !mark.style_overrides.is_empty()
        {
            return Err(error.into());
        }
        if let (MarkAnchor::TimeSpan { start, end }, MarkKind::Pedal | MarkKind::OctaveLine) =
            (mark.anchor, mark.kind)
        {
            let (kind, staff, value) = match (&mark.parameters, mark.scope) {
                (MarkParameters::None, MarkScope::Instrument { instrument_id }) => {
                    // Das Pedal steht unter der letzten Zeile.
                    let mut parts = score.instruments.iter();
                    let part = parts.find(|i| i.id() == instrument_id).ok_or(error)?;
                    let top = top(mark.scope).ok_or(error)?;
                    ("pedal", top + part.staves.len() - 1, "")
                }
                (&MarkParameters::Numeric(n), MarkScope::Staff { staff_id }) => (
                    "octave",
                    score
                        .staves()
                        .position(|s| s.id() == staff_id)
                        .ok_or(error)?,
                    spans::octave_name(n).ok_or(error)?,
                ),
                _ => return Err(error.into()),
            };
            result.push(json!({"id":mark.id().to_string(),"kind":kind,"slot":grid.position(start)?,"end":grid.position(end)?,"value":value,"staff":staff}));
            continue;
        }
        if let MarkAnchor::TimeSpan { start, end } = mark.anchor {
            let MarkParameters::Text(value) = &mark.parameters else {
                return Err(error.into());
            };
            let staff = top(mark.scope).ok_or(error)?;
            if mark.kind != MarkKind::Hairpin || !matches!(value.as_str(), "<" | ">") {
                return Err(error.into());
            }
            result.push(json!({"id":mark.id().to_string(),"kind":"hairpin","slot":grid.position(start)?,"end":grid.position(end)?,"value":value,"staff":staff}));
            continue;
        }
        let MarkAnchor::Position { time } = mark.anchor else {
            return Err(error.into());
        };
        let slot = grid.position(time)?;
        if slot == grid.end() && mark.kind != MarkKind::Dynamic {
            return Err(error.into());
        }
        let (kind, staff, value) = match (&mark.kind, &mark.parameters, mark.scope) {
            (MarkKind::Dynamic, MarkParameters::Text(t), scope)
                if DYNAMICS.contains(&t.as_str()) =>
            {
                ("dynamic", top(scope).ok_or(error)?, t.clone())
            }
            (MarkKind::Fermata, MarkParameters::Numeric(n), MarkScope::Staff { staff_id })
                if (100..=1600).contains(n) && n % 5 == 0 =>
            {
                (
                    "fermata",
                    score
                        .staves()
                        .position(|s| s.id() == staff_id)
                        .ok_or(error)?,
                    n.to_string(),
                )
            }
            (MarkKind::Tempo, MarkParameters::Numeric(n), MarkScope::Default)
                if (1..=1000).contains(n) =>
            {
                ("tempo", 0, n.to_string())
            }
            (MarkKind::Tempo, MarkParameters::Text(t), MarkScope::Default)
                if parse(t).ok() == Some((MarkKind::Tempo, Some(mark.parameters.clone())))
                    || velin_playback::tempo::parse(t).is_some_and(|m| m.text() == *t) =>
            {
                ("tempo", 0, t.clone())
            }
            _ => return Err(error.into()),
        };
        let mut entry = json!({"id":mark.id().to_string(),"kind":kind,"staff":staff,"slot":slot,"value":value,"all":kind == "tempo"});
        if let Some(text) = label(&mark.parameters).filter(|_| kind == "tempo") {
            entry["text"] = text.into();
        }
        result.push(entry);
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = TickGrid::EIGHTH;
    #[test]
    fn hairpin_is_one_edit_and_has_exact_velocities() -> Result<()> {
        let mut editor = Editor::new()?;
        for slot in [0, 2, 4, 6, 126].map(|slot| slot * E) {
            editor.edit(Request::Insert(notes::Insert {
                stroke: None,
                push: false,
                triplet: false,
                tuplet: None,
                dotted: 0,
                lane: 0.into(),
                slot,
                pitch: Some(0),
                alter: None,
                length: -2,
            }))?;
        }
        command(&mut editor.session, 0, 0, Some(6 * E), "p < f")?;
        let marks = editor.snapshot()?["marks"].clone();
        assert_eq!(marks.as_array().unwrap().len(), 3);
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["marks"], json!([]));
        editor.edit(Request::Redo)?;
        assert_eq!(editor.snapshot()?["marks"], marks);
        assert!(command(&mut editor.session, 0, 2 * E, None, "mf < ff").is_err());
        command(&mut editor.session, 0, 126 * E, None, "f > p")?;
        let plan =
            velin_playback::Timeline::piano(&editor.session.document().scores[0], 0, 1., None)?;
        assert_eq!(
            plan.notes
                .iter()
                .take(4)
                .map(|n| n.velocity)
                .collect::<Vec<_>>(),
            [48, 64, 80, 96]
        );
        assert_eq!(editor.snapshot()?["marks"].as_array().unwrap().len(), 6);
        Ok(())
    }
    #[test]
    fn expression_round_trip_and_scopes() -> Result<()> {
        let mut editor = Editor::new()?;
        let session = &mut editor.session;
        for bad in [
            "tempo 0",
            "rit -90",
            "fermate 102%",
            "fermate 150%",
            "mf extra",
        ] {
            assert!(apply(session, 0, 0, bad).is_err());
        }
        assert!(!session.is_dirty());
        apply(session, 0, 0, "p")?;
        let first = session.document().scores[0].marks[0].id();
        apply(session, 1, 0, "ff")?;
        assert_eq!(session.document().scores[0].marks.len(), 1);
        assert_eq!(session.document().scores[0].marks[0].id(), first);
        session.undo()?;
        assert_eq!(snapshot(&session.document().scores[0])?[0]["value"], "p");
        session.redo()?;
        editor.edit(Request::Insert(notes::Insert {
            stroke: None,
            push: false,
            triplet: false,
            tuplet: None,
            dotted: 0,
            lane: 1.into(),
            slot: 0,
            pitch: None,
            alter: None,
            length: -2,
        }))?;
        for (i, text) in [
            "fermate 150%",
            "tempo 120",
            "rit 90",
            "accel 140",
            "a tempo",
        ]
        .iter()
        .enumerate()
        {
            apply(&mut editor.session, 1, i * 8 * E, text)?;
        }
        let marks = editor.snapshot()?["marks"].clone();
        assert_eq!(marks.as_array().unwrap().len(), 6);
        let path = std::env::temp_dir().join(format!("{}.velin", id()?));
        editor.edit(Request::Save { path: path.clone() })?;
        apply(&mut editor.session, 1, 0, "ohne fermate")?;
        assert_eq!(editor.snapshot()?["marks"].as_array().unwrap().len(), 5);
        editor.edit(Request::Open { path: path.clone() })?;
        assert_eq!(editor.snapshot()?["marks"], marks);
        std::fs::remove_file(path)?;
        Ok(())
    }
}
