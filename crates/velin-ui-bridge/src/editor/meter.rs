//! Meter preview and mutation share the very same validation path.
use super::*;
use velin_command::SetTimeSignatureKeepCountCommand;
use velin_layout::Bar;

pub(super) fn parse(input: &str) -> Result<TimeSignature> {
    let syntax = "Beispiel für eine Taktart: 3/4 oder 7/8 2+2+3.";
    let mut parts = input.split_whitespace();
    let (top, bottom) = parts.next().and_then(|p| p.split_once('/')).ok_or(syntax)?;
    let count = top.parse::<u16>().map_err(|_| syntax)?;
    let denominator = bottom.parse::<u16>().map_err(|_| syntax)?;
    if !matches!(denominator, 2 | 4 | 8)
        || count == 0
        || u32::from(count) * 8 > 12 * u32::from(denominator)
    {
        return Err("Nenner 2, 4 oder 8 und höchstens zwölf Achtel je Takt wählen.".into());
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
    if groups.len() > 12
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
    if !matches!(denominator, 2 | 4 | 8) || items.iter().any(|m| m.denominator() != denominator) {
        return Err("Gemischte Nenner werden in der Klavieransicht noch nicht unterstützt.".into());
    }
    let unit = (8 / denominator) as u8;
    let ticks = EighthGrid::ticks(meter.duration())?;
    if !(1..=12).contains(&ticks) {
        return Err("Taktlänge außerhalb der Klavieransicht".into());
    }
    let count = ticks as u8 / unit;
    let groups = if items.len() > 1 {
        items.iter().map(|g| g.count() as u8 * unit).collect()
    } else if denominator == 8 {
        match count {
            3 | 6 | 9 | 12 => vec![3; usize::from(count / 3)],
            5 => vec![2, 3],
            7 => vec![2, 2, 3],
            11 => vec![2, 2, 2, 2, 3],
            1 => vec![1],
            _ => vec![2; usize::from(count / 2)],
        }
    } else {
        vec![unit; usize::from(count)]
    };
    Ok(Bar::new(start, groups, count.into(), denominator)?)
}
pub(super) fn change(
    session: &mut DocumentSession,
    first: usize,
    last: usize,
    input: &str,
    preview: bool,
) -> Result<Value> {
    let score = &session.document().scores[0];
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
    session.preview(&cmd).map_err(|_|"Ein Einsatz oder Zeichen passt nicht in den neuen Takt. Kürze ihn zuerst oder wähle einen anderen Bereich.")?;
    let changed = range.iter().filter(|m| m.nominal() != &meter).count();
    if !preview && changed > 0 {
        session.execute(Box::new(cmd))?;
    }
    Ok(json!({"bar":plan,"changed":changed}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_meters_preserve_music_and_audio_positions() -> Result<()> {
        let mut editor = Editor::new()?;
        for slot in [0, 8, 16] {
            editor.edit(Request::Insert {
                dotted: false,
                staff: 0,
                slot,
                pitch: Some(2),
                alter: None,
                length: -2,
            })?;
        }
        expression::command(&mut editor.session, 0, 8, None, "mf")?;
        let initial = editor.snapshot()?;
        let preview = change(&mut editor.session, 0, 1, "7/8 2+2+3", true)?;
        assert_eq!(preview["changed"], 2);
        assert_eq!(editor.snapshot()?, initial);
        change(&mut editor.session, 0, 1, "7/8 2+2+3", false)?;
        let mixed = editor.snapshot()?;
        assert_eq!(mixed["events"][2]["slot"], 14);
        assert_eq!(mixed["marks"][0]["slot"], 7);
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
        editor.edit(Request::Insert {
            dotted: false,
            staff: 0,
            slot: 6,
            pitch: None,
            alter: None,
            length: -2,
        })?;
        expression::command(&mut editor.session, 0, 14, None, "ff")?;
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
