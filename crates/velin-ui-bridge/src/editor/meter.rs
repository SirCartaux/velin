//! Meter preview and mutation share the very same validation path.
use super::*;
use velin_command::{CommandGroup, EditCommand, SetTimeSignatureKeepCountCommand};
use velin_layout::Bar;

pub(super) fn parse(input: &str) -> Result<TimeSignature> {
    let syntax = "Beispiel für eine Taktart: 3/4 oder 7/8 2+2+3.";
    let mut parts = input.split_whitespace();
    let (top, bottom) = parts.next().and_then(|p| p.split_once('/')).ok_or(syntax)?;
    let count = top.parse::<u16>().map_err(|_| syntax)?;
    let denominator = bottom.parse::<u16>().map_err(|_| syntax)?;
    if !matches!(denominator, 2 | 4 | 8 | 16)
        || count == 0
        || u32::from(count) * 8 > 12 * u32::from(denominator)
    {
        return Err("Nenner 2, 4, 8 oder 16 und höchstens zwölf Achtel je Takt wählen.".into());
    }
    let rest = parts.collect::<String>();
    if rest.is_empty() {
        return Ok(TimeSignature::simple(count, denominator)?);
    }
    let groups: Vec<_> = rest
        .split('+')
        .map(|s| s.parse::<u16>().map(|n| (n, denominator)))
        .collect::<std::result::Result<_, _>>()
        .map_err(|_| syntax)?;
    if groups.len() > 24
        || groups.iter().any(|g| g.0 == 0)
        || groups.iter().map(|g| u32::from(g.0)).sum::<u32>() != u32::from(count)
    {
        return Err("Die positiven Zählgruppen müssen zusammen den Zähler ergeben.".into());
    }
    Ok(TimeSignature::from_pairs(&groups)?)
}

pub(super) fn bar(meter: &TimeSignature, start: usize) -> Result<Bar> {
    let items = meter.groups();
    let denominator = items[0].denominator();
    if !matches!(denominator, 2 | 4 | 8 | 16)
        || items.iter().any(|m| m.denominator() != denominator)
    {
        return Err("Gemischte Nenner werden in der Klavieransicht noch nicht unterstützt.".into());
    }
    let unit = velin_layout::WHOLE / denominator;
    let ticks = TickGrid::ticks(meter.duration())?;
    if !(1..=TickGrid::MAX_BAR).contains(&ticks) {
        return Err("Taktlänge außerhalb der Klavieransicht".into());
    }
    let count = ticks as u16 / unit;
    let groups = if items.len() > 1 {
        items.iter().map(|g| g.count() * unit).collect()
    } else {
        let beats = TickGrid::beats(meter)?.into_iter();
        beats
            .map(u16::try_from)
            .collect::<std::result::Result<_, _>>()?
    };
    Ok(Bar::new(start, groups, count, denominator)?)
}
pub(super) fn change(
    session: &mut DocumentSession,
    first: usize,
    last: usize,
    input: &str,
    preview: bool,
) -> Result<Value> {
    let score = &session.document().scores[0];
    // Ein Auftakt behält seine Länge und zeigt nur die neue Taktart.
    let mut pickup = None;
    let mut first = first;
    if first == 0 && score.measures[0].is_pickup() && score.measures.len() > 1 {
        let mut own = score.measures[0].clone();
        own.set_nominal(parse(input)?);
        if own.effective_duration() >= own.nominal().duration() {
            return Err("Der Auftakt wäre länger als der neue Takt.".into());
        }
        pickup = Some(own);
        first = 1;
    }
    let last = last.max(first);
    if first > last || last >= score.measures.len() {
        return Err("Ungültiger Taktbereich".into());
    }
    let meter = parse(input)?;
    let plan = bar(&meter, 0)?;
    let range = &score.measures[first..=last];
    let check = |anchor: TimeAnchor| -> Result<()> {
        if let Some(i) = anchor.measure_id().and_then(|id| score.measure_index(id))
            && (first..=last).contains(&i)
            && anchor.offset().is_some_and(|o| o >= meter.duration())
        {
            return Err(format!(
                "Ein Zeichen in Takt {} liegt an oder hinter der neuen Grenze.",
                i + 1
            )
            .into());
        }
        Ok(())
    };
    for mark in &score.marks {
        match mark.anchor {
            MarkAnchor::Position { time } => check(time)?,
            MarkAnchor::TimeSpan { start, end } => {
                check(start)?;
                check(end)?;
            }
            _ => {}
        }
    }
    let cmd = SetTimeSignatureKeepCountCommand::new(
        score.id(),
        score.measures[first].id(),
        score.measures[last].id(),
        meter.clone(),
    );
    let longer = |bar: usize| {
        (first..=last).contains(&bar) && score.measures[bar].nominal().duration() < meter.duration()
    };
    let mut commands: Vec<Box<dyn EditCommand>> = Vec::new();
    let mut released = 0;
    if let Some((ties, count)) = notes::release_ties(score, longer) {
        commands.push(Box::new(ties));
        released = count;
    }
    let info = cmd.metadata();
    commands.push(Box::new(cmd));
    if let Some(pickup) = pickup {
        let own = velin_command::SetMeasuresCommand::new(score.id(), vec![pickup]);
        commands.push(Box::new(own));
    }
    let cmd = CommandGroup::new(info, commands)?;
    session.preview(&cmd).map_err(|_|"Ein Einsatz oder Zeichen passt nicht in den neuen Takt. Kürze ihn zuerst oder wähle einen anderen Bereich.")?;
    let changed = range.iter().filter(|m| m.nominal() != &meter).count();
    if !preview && changed > 0 {
        session.execute(Box::new(cmd))?;
    }
    Ok(json!({"bar":plan,"changed":changed,"released":released}))
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = TickGrid::EIGHTH;
    #[test]
    fn mixed_meters_preserve_music_and_audio_positions() -> Result<()> {
        let mut editor = Editor::new()?;
        for slot in [0, 8, 16].map(|slot| slot * E) {
            editor.edit(Request::Insert(notes::Insert {
                stroke: None,
                triplet: false,
                tuplet: None,
                dotted: false,
                lane: 0.into(),
                slot,
                pitch: Some(2),
                alter: None,
                length: -2,
            }))?;
        }
        expression::command(&mut editor.session, 0, 8 * E, None, "mf")?;
        let initial = editor.snapshot()?;
        let preview = change(&mut editor.session, 0, 1, "7/8 2+2+3", true)?;
        assert_eq!(preview["changed"], 2);
        assert_eq!(editor.snapshot()?, initial);
        change(&mut editor.session, 0, 1, "7/8 2+2+3", false)?;
        let mixed = editor.snapshot()?;
        assert_eq!(mixed["events"][2]["slot"], 14 * E);
        assert_eq!(mixed["marks"][0]["slot"], 7 * E);
        let plan =
            velin_playback::Timeline::piano(&editor.session.document().scores[0], 0, 1., None)?;
        assert_eq!(plan.notes[2].start, 168000);
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["events"], initial["events"]);
        editor.edit(Request::Redo)?;
        assert_eq!(editor.snapshot()?["bars"], mixed["bars"]);
        let path = std::env::temp_dir().join(format!("{}.velin", id()?));
        editor.edit(Request::Save { path: path.clone() })?;
        editor.edit(Request::New)?;
        editor.edit(Request::Open { path: path.clone() })?;
        assert_eq!(editor.snapshot()?["bars"], mixed["bars"]);
        std::fs::remove_file(path)?;
        Ok(())
    }
    #[test]
    fn reject_invalid_changes_before_mutating() -> Result<()> {
        let mut editor = Editor::new()?;
        editor.edit(Request::Insert(notes::Insert {
            stroke: None,
            triplet: false,
            tuplet: None,
            dotted: false,
            lane: 0.into(),
            slot: 6 * E,
            pitch: None,
            alter: None,
            length: -2,
        }))?;
        expression::command(&mut editor.session, 0, 14 * E, None, "ff")?;
        let before = editor.snapshot()?;
        for (index, input) in [
            (0, "3/4"),
            (1, "3/4"),
            (1, "7/8 2+3"),
            (0, "0/4"),
            (0, "1/0"),
            (0, "2/4 0+2"),
            (0, "15/8"),
        ] {
            assert!(change(&mut editor.session, index, index, input, false).is_err());
            assert_eq!(editor.snapshot()?, before);
        }
        Ok(())
    }
}
