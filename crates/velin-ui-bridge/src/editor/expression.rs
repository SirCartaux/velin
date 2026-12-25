//! Parse and round-trip the supported subset of B03 expression commands.
use super::*;
use velin_command::SetMarksCommand;

/// Acht Stufen, dahinter die Akzente.
pub(super) const DYNAMICS: [&str; 18] = [
    "ppp", "pp", "p", "mp", "mf", "f", "ff", "fff", "sfz", "fp", "sf", "fz", "rf", "rfz", "sff",
    "sffz", "sfp", "pf",
];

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
        || grip::command(session, lane, slot, end, &input)?
        || guitar::command(session, lane, slot, end, &input, guitar::Only::default())?
        || signs::command(session, lane, slot, end, &input)?
        || links::command(session, lane, slot, end, &input)?
        || near::command(session, lane, slot, end, &input)?
        || lines::command(session, lane, slot, end, text)?
        || harp::command(session, lane, slot, text)?
        || spans::command(session, lane, slot, end, &input)?
    {
        return Ok(());
    }
    if gradual::command(session, slot, end, text.trim())? {
        return Ok(());
    }
    if let Some(marking) = tempo_text(text.trim(), &input)? {
        return apply_to(session, lane, slot, &marking.text(), Reach::Part);
    }
    let (reach, input) = reach(&input)?;
    let voice = match reach {
        Reach::Voice(voice) => voice,
        _ => lane.voice,
    };
    let lane = Lane { voice, ..lane };
    if wedges::command(session, lane, reach, slot, end, input)? {
        return Ok(());
    }
    apply_to(session, lane, slot, input, reach)
}
/// Vermerkt eine engere Geltung als das ganze Instrument.
fn note_reach(entry: &mut Value, scope: MarkScope) {
    match scope {
        MarkScope::Staff { .. } => entry["reach"] = "staff".into(),
        MarkScope::Voice { voice, .. } => {
            entry["reach"] = "voice".into();
            entry["voice"] = voice.index().into();
        }
        _ => {}
    }
}
/// Für wen eine Dynamik gilt.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reach {
    Part,
    Staff,
    Voice(usize),
}
impl Reach {
    pub(super) fn scope(self, score: &Score, lane: Lane) -> Result<MarkScope> {
        let missing = "Diese Notenzeile gibt es nicht.";
        let staff_id = score.staff_at(lane.staff).ok_or(missing)?.id();
        Ok(match self {
            Self::Part => MarkScope::Instrument {
                instrument_id: score.instrument_at(lane.staff).ok_or(missing)?.id(),
            },
            Self::Staff => MarkScope::Staff { staff_id },
            Self::Voice(_) => MarkScope::Voice {
                staff_id,
                voice: lane.number()?,
            },
        })
    }
}

/// „stimme 2 p“ gilt nur für diese Stimme, „zeile p“ nur für die Notenzeile
/// statt für das ganze Instrument.
fn reach(input: &str) -> Result<(Reach, &str)> {
    if let Some(rest) = input.strip_prefix("zeile ") {
        return Ok((Reach::Staff, rest.trim()));
    }
    let Some(rest) = input.strip_prefix("stimme ") else {
        return Ok((Reach::Part, input));
    };
    let (number, rest) = rest.trim().split_once(' ').ok_or("Dynamik fehlt")?;
    match number.parse::<usize>() {
        Ok(n @ 1..=Lane::VOICES) => Ok((Reach::Voice(n - 1), rest.trim())),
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
    apply_to(session, lane.into(), slot, text, Reach::Part)
}
fn apply_to(
    session: &mut DocumentSession,
    lane: Lane,
    slot: usize,
    text: &str,
    reach: Reach,
) -> Result<()> {
    let grid = TickGrid::new(&session.document().scores[0])?;
    if slot >= grid.end() {
        return Err("Außerhalb des Stücks".into());
    }
    let score = &session.document().scores[0];
    let missing = "Diese Notenzeile gibt es nicht.";
    let line = score.staff_at(lane.staff).ok_or(missing)?;
    let (bar, offset) = grid.locate(slot)?;
    let (kind, parameters) = match velin_playback::tempo::parse(text) {
        Some(marking) if parse(text).is_err() => {
            let text = MarkParameters::Text(marking.text());
            (MarkKind::Tempo, Some(text))
        }
        _ => parse(text)?,
    };
    // Ein leerer Takt zeigt seine Ganztaktpause, die Fermate gilt dann ihr.
    let voices = &line.measures[bar].voices.voices;
    let silent = kind == MarkKind::Fermata && voices.iter().all(Vec::is_empty);
    let offset = if silent { Rational64::ZERO } else { offset };
    if kind == MarkKind::Fermata
        && parameters.is_some()
        && !lane.at(line, bar)?.iter().any(|e| e.offset == offset)
        && !silent
    {
        return Err("Für eine Fermate zuerst eine Note oder Pause auswählen.".into());
    }
    let scope = match kind {
        MarkKind::Fermata => MarkScope::Staff {
            staff_id: line.id(),
        },
        MarkKind::Dynamic => reach.scope(score, lane)?,
        _ if reach != Reach::Part => {
            return Err("Nur Dynamik gilt für einzelne Stimmen oder Zeilen.".into());
        }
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
pub(super) fn within(marks: Vec<Value>, shown: &[usize]) -> Vec<Value> {
    let place = |mut mark: Value| {
        if mark["all"] != true {
            let staff = usize::try_from(mark["staff"].as_u64()?).ok()?;
            let row = shown.iter().position(|&s| s == staff)?;
            mark["staff"] = row.into();
            if let Some(foot) = mark["foot"].as_u64().and_then(|f| usize::try_from(f).ok()) {
                // Fehlt die unterste Zeile im Auszug, steht die Stufe an der obersten.
                let foot = shown.iter().position(|&s| s == foot).unwrap_or(row);
                mark["foot"] = foot.into();
            }
        }
        Some(mark)
    };
    marks.into_iter().filter_map(place).collect()
}

#[cfg(test)]
fn snapshot(score: &Score) -> Result<Vec<Value>> {
    read(score, false)
}
/// Druck und Wirkung eines Textes, der eine Spielweise ansagt.
#[derive(Deserialize)]
pub(super) struct Voicing {
    id: String,
    hidden: Option<bool>,
    silent: Option<bool>,
}
pub(super) fn voicing(session: &mut DocumentSession, wish: &Voicing) -> Result<()> {
    let score = &session.document().scores[0];
    let mut marks = score.marks.clone();
    let mark = marks.iter_mut().find(|m| m.id().to_string() == wish.id);
    let mark = mark.ok_or("Dieser Text ist nicht mehr da.")?;
    let MarkParameters::Text(text) = &mark.parameters else {
        return Err("Nur Texte lassen sich so einstellen.".into());
    };
    let kind = matches!(mark.kind, MarkKind::Text | MarkKind::Expression);
    if !kind || velin_playback::color::technique(text).is_none() {
        return Err("Dieser Text sagt keine Spielweise an.".into());
    }
    if let Some(hidden) = wish.hidden {
        mark.visible = !hidden;
    }
    if let Some(silent) = wish.silent {
        mark.playback = match silent {
            true => PlaybackMode::Off,
            false => PlaybackMode::Auto,
        };
    }
    if marks != score.marks {
        let command = SetMarksCommand::new(score.id(), marks);
        session.execute(Box::new(command))?;
    }
    Ok(())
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
        MarkScope::Voice { staff_id, .. } | MarkScope::Staff { staff_id } => {
            score.staves().position(|s| s.id() == staff_id)
        }
        _ => None,
    };
    let grid = TickGrid::new(score)?;
    let mut result = Vec::new();
    let error = "Das Stück enthält ein noch nicht unterstütztes Zeichen.";
    for mark in &score.marks {
        if matches!(mark.kind, MarkKind::RestBreak | MarkKind::BarRepeat) {
            // Pausengrenzen stehen nie auf der Seite, Taktwiederholungen
            // liest ihr eigenes Modul.
            continue;
        }
        if mark.kind == MarkKind::Fretboard && !mark.visible {
            // Diesen Griff nennt sein Akkordsymbol.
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
        let worded = matches!(mark.kind, MarkKind::Text | MarkKind::Expression);
        if let (true, MarkAnchor::Position { time }) = (mark.visible || worded, mark.anchor) {
            let staff = top(mark.scope).unwrap_or(0);
            if let Some(mut text) = texts.describe(mark, staff)? {
                if !mark.visible {
                    text["hidden"] = true.into();
                }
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
        if let Some(own) = gradual::describe(mark, &grid)? {
            result.push(own);
            continue;
        }
        if let (MarkAnchor::TimeSpan { start, end }, MarkKind::TechniqueLine) =
            (mark.anchor, mark.kind)
        {
            let mut line = lines::describe(mark).ok_or(error)?;
            line["id"] = mark.id().to_string().into();
            line["all"] = (mark.scope == MarkScope::Default).into();
            line["staff"] = match mark.scope {
                MarkScope::Default => 0,
                own => top(own).ok_or(error)?,
            }
            .into();
            line["slot"] = grid.position(start)?.into();
            line["end"] = grid.position(end)?.into();
            result.push(line);
            continue;
        }
        if let (MarkAnchor::TimeSpan { start, end }, MarkKind::Pedal | MarkKind::OctaveLine) =
            (mark.anchor, mark.kind)
        {
            let (kind, staff, value) = match (&mark.parameters, mark.scope) {
                (
                    MarkParameters::None | MarkParameters::Text(_),
                    MarkScope::Instrument { instrument_id },
                ) if mark.kind == MarkKind::Pedal => {
                    // Das Pedal steht unter der letzten Zeile.
                    let mut parts = score.instruments.iter();
                    let part = parts.find(|i| i.id() == instrument_id).ok_or(error)?;
                    let top = top(mark.scope).ok_or(error)?;
                    let look = spans::look(mark);
                    ("pedal", top + part.staves.len() - 1, look)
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
            if mark.kind != MarkKind::Hairpin {
                return Err(error.into());
            }
            let mut wedge = wedges::describe(value).ok_or(error)?;
            wedge["id"] = mark.id().to_string().into();
            wedge["slot"] = grid.position(start)?.into();
            wedge["end"] = grid.position(end)?.into();
            wedge["staff"] = top(mark.scope).ok_or(error)?.into();
            note_reach(&mut wedge, mark.scope);
            result.push(wedge);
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
        if kind == "dynamic" {
            note_reach(&mut entry, mark.scope);
        }
        result.push(entry);
    }
    wedges::suggest(&mut result);
    gradual::complete(score, &grid, &mut result)?;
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
        for bad in ["tempo 0", "rit -90", "fermate 102%", "mf extra"] {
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
        // Mitten in der Note beginnt nichts, was sich halten ließe.
        assert!(apply(&mut editor.session, 1, E, "fermate 150%").is_err());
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
