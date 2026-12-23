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
        let MarkAnchor::Position { time } = mark.anchor else {
            return Err(error.into());
        };
        if !mark.visible || mark.playback != PlaybackMode::Auto || !mark.style_overrides.is_empty()
        {
            return Err(error.into());
        }
        let bar = score
            .measures
            .iter()
            .position(|m| Some(m.id()) == time.measure_id())
            .ok_or(error)?;
        let offset = time
            .offset()
            .ok_or(error)?
            .checked_mul(Rational64::new(8, 1)?)?;
        if offset.denominator() != 1 || !(0..8).contains(&offset.numerator()) {
            return Err(error.into());
        }
        let slot = bar * 8 + offset.numerator() as usize;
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
