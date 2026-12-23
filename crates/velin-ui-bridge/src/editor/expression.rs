//! Parse and round-trip the supported subset of B03 expression commands.
use super::*;
use velin_command::SetMarksCommand;

const DYNAMICS: [&str; 9] = ["ppp", "pp", "p", "mp", "mf", "f", "ff", "fff", "sfz"];

fn parse(input: &str) -> Result<(MarkKind, Option<MarkParameters>)> {
    use MarkKind::{Dynamic, Fermata, Tempo};
    use MarkParameters::{Numeric, Text};
    let text = input.trim().to_lowercase();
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
        ["ohne", "dynamik"] => (Dynamic, None),
        ["ohne", "fermate"] => (Fermata, None),
        ["ohne", "tempo"] => (Tempo, None),
        _ => return Err("Unbekannter Befehl. Beispiele sind mf, rit 90 und fermate 150%.".into()),
    })
}

fn anchor(score: &Score, slot: usize) -> Result<TimeAnchor> {
    if slot == 128 {
        return Ok(TimeAnchor::score_end(score.id()));
    }
    Ok(TimeAnchor::measure_offset(
        score.measures.get(slot / 8).ok_or("Ungültiger Takt")?.id(),
        Rational64::new((slot % 8) as i64, 8)?,
    ))
}
fn position(score: &Score, time: TimeAnchor) -> Result<usize> {
    if time == TimeAnchor::score_end(score.id()) {
        return Ok(128);
    }
    let bar = score
        .measures
        .iter()
        .position(|m| Some(m.id()) == time.measure_id())
        .ok_or("Unbekannter Takt")?;
    let tick = time
        .offset()
        .ok_or("Zeitpunkt fehlt")?
        .checked_mul(Rational64::new(8, 1)?)?;
    if tick.denominator() != 1 || !(0..8).contains(&tick.numerator()) {
        return Err("Ungültiger Zeitpunkt".into());
    }
    Ok(bar * 8 + tick.numerator() as usize)
}
pub(super) fn command(
    session: &mut DocumentSession,
    staff: usize,
    slot: usize,
    end: Option<usize>,
    text: &str,
) -> Result<()> {
    let input = text.trim().to_lowercase();
    if !input.contains(['<', '>']) && input != "ohne gabel" {
        return apply(session, staff, slot, &input);
    }
    if staff > 1 || slot >= 128 {
        return Err("Ungültige Auswahl".into());
    }
    let score = &session.document().scores[0];
    let instrument = &score.instruments[0];
    let start = anchor(score, slot)?;
    let scope = MarkScope::Instrument {
        instrument_id: instrument.id(),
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
        let offset = Rational64::new((slot % 8) as i64, 8)?;
        let event = instrument.staves[staff].measures[slot / 8].voices.voices[0]
            .iter()
            .find(|e| e.offset == offset)
            .ok_or("Wähle zuerst einen Einsatz.")?;
        let target = end.unwrap_or(slot + (8usize >> (-event.base_value.exponent())));
        if target <= slot || target > 128 {
            return Err("Das Ziel muss nach dem Start liegen.".into());
        }
        let finish = anchor(score, target)?;
        for m in &list {
            if let MarkAnchor::TimeSpan {
                start: old,
                end: other,
            } = m.anchor
                && m.kind == MarkKind::Hairpin
                && position(score, old)? < target
                && position(score, other)? > slot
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

pub(super) fn apply(
    session: &mut DocumentSession,
    staff: usize,
    slot: usize,
    text: &str,
) -> Result<()> {
    if slot >= 128 || staff > 1 {
        return Err("Außerhalb des Stücks".into());
    }
    let score = &session.document().scores[0];
    let instrument = &score.instruments[0];
    let line = &instrument.staves[staff];
    let offset = Rational64::new((slot % 8) as i64, 8)?;
    let (kind, parameters) = parse(text)?;
    if kind == MarkKind::Fermata
        && parameters.is_some()
        && !line.measures[slot / 8].voices.voices[0]
            .iter()
            .any(|e| e.offset == offset)
    {
        return Err("Für eine Fermate zuerst eine Note oder Pause auswählen.".into());
    }
    let scope = match kind {
        MarkKind::Fermata => MarkScope::Staff {
            staff_id: line.id(),
        },
        MarkKind::Dynamic => MarkScope::Instrument {
            instrument_id: instrument.id(),
        },
        _ => MarkScope::Default,
    };
    let anchor = MarkAnchor::Position {
        time: TimeAnchor::measure_offset(score.measures[slot / 8].id(), offset),
    };
    let mut list = score.marks.clone();
    let old = list
        .iter()
        .position(|m| m.kind == kind && m.anchor == anchor && m.scope == scope);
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

pub(super) fn snapshot(score: &Score) -> Result<Vec<Value>> {
    let instrument = &score.instruments[0];
    let mut result = Vec::new();
    let error = "Das Stück enthält ein noch nicht unterstütztes Zeichen.";
    for mark in &score.marks {
        if !mark.visible || mark.playback != PlaybackMode::Auto || !mark.style_overrides.is_empty()
        {
            return Err(error.into());
        }
        if let MarkAnchor::TimeSpan { start, end } = mark.anchor {
            let MarkParameters::Text(value) = &mark.parameters else {
                return Err(error.into());
            };
            if mark.kind != MarkKind::Hairpin
                || !matches!(value.as_str(), "<" | ">")
                || mark.scope
                    != (MarkScope::Instrument {
                        instrument_id: instrument.id(),
                    })
            {
                return Err(error.into());
            }
            result.push(json!({"kind":"hairpin","slot":position(score,start)?,"end":position(score,end)?,"value":value,"staff":0}));
            continue;
        }
        let MarkAnchor::Position { time } = mark.anchor else {
            return Err(error.into());
        };
        let slot = position(score, time)?;
        if slot == 128 && mark.kind != MarkKind::Dynamic {
            return Err(error.into());
        }
        let (kind, staff, value) = match (&mark.kind, &mark.parameters, mark.scope) {
            (
                MarkKind::Dynamic,
                MarkParameters::Text(t),
                MarkScope::Instrument { instrument_id },
            ) if instrument_id == instrument.id() && DYNAMICS.contains(&t.as_str()) => {
                ("dynamic", 0, t.clone())
            }
            (MarkKind::Fermata, MarkParameters::Numeric(n), MarkScope::Staff { staff_id })
                if (100..=1600).contains(n) && n % 5 == 0 =>
            {
                (
                    "fermata",
                    instrument
                        .staves
                        .iter()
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
                if parse(t).ok() == Some((MarkKind::Tempo, Some(mark.parameters.clone()))) =>
            {
                ("tempo", 0, t.clone())
            }
            _ => return Err(error.into()),
        };
        result.push(json!({"kind":kind,"staff":staff,"slot":slot,"value":value}));
    }
    Ok(result)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hairpin_is_one_edit_and_has_exact_velocities() -> Result<()> {
        let mut editor = Editor::new()?;
        for slot in [0, 2, 4, 6, 126] {
            editor.edit(Request::Insert {
                staff: 0,
                slot,
                pitch: Some(0),
                alter: None,
                length: -2,
            })?;
        }
        command(&mut editor.session, 0, 0, Some(6), "p < f")?;
        let marks = editor.snapshot()?["marks"].clone();
        assert_eq!(marks.as_array().unwrap().len(), 3);
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["marks"], json!([]));
        editor.edit(Request::Redo)?;
        assert_eq!(editor.snapshot()?["marks"], marks);
        assert!(command(&mut editor.session, 0, 2, None, "mf < ff").is_err());
        command(&mut editor.session, 0, 126, None, "f > p")?;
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
        editor.edit(Request::Insert {
            staff: 1,
            slot: 0,
            pitch: None,
            alter: None,
            length: -2,
        })?;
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
            apply(&mut editor.session, 1, i * 8, text)?;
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
