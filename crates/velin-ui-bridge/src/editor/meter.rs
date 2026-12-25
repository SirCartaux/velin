//! Meter preview and mutation share the very same validation path.
use super::*;
use velin_command::{CommandGroup, EditCommand, SetTimeSignatureKeepCountCommand};
use velin_layout::Bar;

/// Taktart mit eigenem Druckbild: `5/8 als 3+2/8`, `5/8 als 5`, `9/4 frei`.
pub(super) fn parse(input: &str) -> Result<TimeSignature> {
    let text = input.trim().to_lowercase();
    if let Some((own, face)) = text.split_once(" als ") {
        let face = face.replace(' ', "");
        if face.is_empty() {
            return Err("Hinter „als“ steht, was gedruckt wird, etwa 3+2/8.".into());
        }
        let mut meter = numbers(own)?;
        // Gedruckte Gruppen zählen auch so, wenn sie den Takt füllen.
        let groups = face.split('/').next().unwrap_or("");
        if groups.contains('+')
            && !own.trim().contains(' ')
            && let Ok(grouped) = numbers(&format!("{own} {groups}"))
        {
            meter = grouped;
        }
        return Ok(meter.shown_as(face)?);
    }
    let free = [" frei", " ohne"].iter().find_map(|w| text.strip_suffix(w));
    match free {
        Some(own) => Ok(numbers(own)?.shown_as("")?),
        None => numbers(input),
    }
}
fn numbers(input: &str) -> Result<TimeSignature> {
    let syntax = "Beispiele: 3/4, 7/8 2+2+3, 5/8 als 3+2/8 oder 9/4 frei.";
    let classic = |count, unit| Ok(TimeSignature::simple(count, unit)?.classic()?);
    match input.trim().to_lowercase().as_str() {
        "c" => return classic(4, 4),
        "c|" | "¢" | "alla breve" => return classic(2, 2),
        _ => {}
    }
    let mut parts = input.split_whitespace();
    let (mut top, bottom) = parts.next().and_then(|p| p.split_once('/')).ok_or(syntax)?;
    // 2+2+3/8 meint dasselbe wie 7/8 2+2+3.
    let sum;
    let mut groups = "";
    if top.contains('+') {
        groups = top;
        let own = top.split('+').map(str::parse::<u16>);
        let own = own.collect::<std::result::Result<Vec<_>, _>>();
        let own = own.map_err(|_| syntax)?.into_iter().map(u32::from);
        sum = own.sum::<u32>().to_string();
        top = &sum;
    }
    let count = top.parse::<u16>().map_err(|_| syntax)?;
    let denominator = bottom.parse::<u16>().map_err(|_| syntax)?;
    if !matches!(denominator, 2 | 4 | 8 | 16)
        || count == 0
        || u32::from(count) > 4 * u32::from(denominator)
    {
        return Err("Nenner 2, 4, 8 oder 16 und höchstens vier Ganze je Takt wählen.".into());
    }
    let mut rest = parts.collect::<String>();
    if rest.is_empty() {
        rest.push_str(groups);
    }
    if rest.is_empty() {
        return Ok(TimeSignature::simple(count, denominator)?);
    }
    let groups: Vec<_> = rest
        .split('+')
        .map(|s| s.parse::<u16>().map(|n| (n, denominator)))
        .collect::<std::result::Result<_, _>>()
        .map_err(|_| syntax)?;
    if groups.len() > 64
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
    let unit = velin_layout::WHOLE / u32::from(denominator);
    let ticks = TickGrid::ticks(meter.duration())?;
    if !(1..=TickGrid::MAX_BAR).contains(&ticks) {
        return Err("Taktlänge außerhalb der Klavieransicht".into());
    }
    let count = (ticks as u32 / unit) as u16;
    let groups = if items.len() > 1 {
        items.iter().map(|g| u32::from(g.count()) * unit).collect()
    } else {
        let beats = TickGrid::beats(meter)?.into_iter();
        beats
            .map(u32::try_from)
            .collect::<std::result::Result<_, _>>()?
    };
    let mut bar = Bar::new(start, groups, count, denominator)?;
    bar.classic = meter.is_classic();
    bar.face = meter.face().map(str::to_owned);
    Ok(bar)
}
/// Bereich und Art eines Taktwechsels.
#[derive(Clone, Copy, serde::Deserialize)]
pub(super) struct Wanted {
    pub first: usize,
    pub last: usize,
    #[serde(default)]
    pub preview: bool,
    /// Lässt die Musik über die neuen Taktstriche weiterlaufen. Sonst behält
    /// jeder Takt seine Noten.
    #[serde(default)]
    pub flow: bool,
    /// Nur diese Zeile zählt so, die Dauer der Takte bleibt.
    #[serde(default)]
    pub alone: Option<usize>,
}
/// Eigene Taktart einer Zeile in einem Takt für den Notensatz.
pub(super) fn local(
    grid: &TickGrid<'_>,
    staff: &Staff,
    index: usize,
) -> Result<Option<velin_layout::Meter>> {
    let own = &staff.measures[index];
    let Some(meter) = &own.local else {
        return Ok(None);
    };
    let mut look = bar(meter, 0)?.meter();
    let (over, under) = grid.share(staff.id(), own.measure_id);
    look.share = (u32::try_from(over)?, u32::try_from(under)?);
    let beats = grid.beats_in(staff, index)?.into_iter().map(u32::try_from);
    look.groups = beats.collect::<std::result::Result<_, _>>()?;
    Ok(Some(look))
}
/// Meldet einen Takt, in dem eine Zeile ihre eigene Taktart hat.
pub(super) fn common(score: &Score, first: usize, last: usize) -> Result<()> {
    let own = |bar: &usize| score.staves().any(|s| s.measures[*bar].local.is_some());
    match (first..=last.min(score.measures.len() - 1)).find(own) {
        Some(bar) => Err(format!(
            "In Takt {} hat eine Zeile ihre eigene Taktart. Nimm diese zuerst zurück.",
            bar + 1
        )
        .into()),
        None => Ok(()),
    }
}
/// Gibt einer Zeile ihre eigene Taktart. Dieselbe wie überall nimmt sie zurück.
fn alone(
    session: &mut DocumentSession,
    wanted: &Wanted,
    index: usize,
    input: &str,
) -> Result<Value> {
    let score = &session.document().scores[0];
    let staff = score
        .staff_at(index)
        .ok_or("Diese Notenzeile gibt es nicht.")?;
    let last = wanted.last.max(wanted.first);
    if last >= score.measures.len() {
        return Err("Ungültiger Taktbereich".into());
    }
    if staff.source.is_some() {
        return Err("Diese Zeile zeigt die Noten einer anderen. Wähle dort die Taktart.".into());
    }
    let meter = parse(input)?;
    let plan = bar(&meter, 0)?;
    let mut list = Vec::new();
    let mut voices = Vec::new();
    for index in wanted.first..=last {
        let (own, measure) = (&staff.measures[index], &score.measures[index]);
        let local = Some(&meter).filter(|m| *m != measure.nominal());
        if own.local.as_ref() == local {
            continue;
        }
        if measure.effective_duration() != measure.nominal().duration() {
            return Err(format!(
                "Takt {} ist kürzer oder länger als seine Taktart.",
                index + 1
            )
            .into());
        }
        let events = own.voices.voices.iter().flatten();
        if events
            .clone()
            .any(|e| matches!(e.kind, EventKind::Chord { .. }))
        {
            return Err(format!(
                "In Takt {} stehen in dieser Zeile Noten. Eine eigene Taktart beginnt in leeren Takten.",
                index + 1
            )
            .into());
        }
        let share = measure.nominal().duration().checked_div(meter.duration())?;
        let part = |n: i64| usize::try_from(n).unwrap_or(0).max(1);
        let least = TickGrid::value(TickGrid::SHORTEST, 0)? * part(share.numerator());
        if !least.is_multiple_of(part(share.denominator())) {
            return Err("Dieses Verhältnis der Taktarten liegt außerhalb des Zeitrasters.".into());
        }
        if events.count() > 0 {
            voices.push(index);
        }
        list.push((staff.id(), own.measure_id, local.cloned()));
    }
    let changed = list.len();
    let answer = json!({"bar":plan,"changed":changed,"released":0});
    if changed == 0 {
        return Ok(answer);
    }
    let main = velin_command::SetLocalMeterCommand::new(score.id(), list);
    let info = main.metadata();
    let mut steps: Vec<Box<dyn EditCommand>> = Vec::new();
    if !voices.is_empty() {
        // Übrige Pausen gehören zur alten Zählung.
        let mut edit = velin_command::VoiceEdit::new(score);
        for bar in voices {
            for voice in 0..Lane::VOICES {
                edit.events_mut(
                    Lane {
                        staff: index,
                        voice,
                    },
                    bar,
                )?
                .clear();
            }
        }
        steps.push(Box::new(edit.finish(
            "meter.clear",
            "Pausen entfernen",
            "Remove rests",
        )?));
    }
    steps.push(Box::new(main));
    let group = Box::new(CommandGroup::new(info, steps)?);
    if wanted.preview {
        session.rehearse(group)?;
    } else {
        session.execute(group)?;
    }
    Ok(answer)
}
/// Verteilt die Noten auf neue Takte. Was über einen Taktstrich ragt, wird
/// geteilt und gebunden, der letzte Takt füllt sich mit Pausen.
fn flowing(
    doc: &Document,
    first: usize,
    last: usize,
    meter: &TimeSignature,
    pickup: Option<Measure>,
) -> Result<(Box<dyn EditCommand>, usize)> {
    let score = &doc.scores[0];
    let grid = TickGrid::new(score)?;
    let bounds = &grid.bounds()[first..=last + 1];
    let size = TickGrid::ticks(meter.duration())?;
    let count = (bounds[last + 1 - first] - bounds[0]).div_ceil(size);
    if score.measures.len() - (last + 1 - first) + count > MAX_BARS {
        return Err(format!("Ein Stück hat höchstens {MAX_BARS} Takte.").into());
    }
    let mut ids = Vec::with_capacity(count);
    let mut fresh = Vec::new();
    for at in (0..count).map(|k| bounds[0] + k * size) {
        let old = bounds[..=last - first].binary_search(&at);
        ids.push(match old {
            Ok(k) => score.measures[first + k].id(),
            Err(_) => {
                fresh.push(id()?);
                fresh[fresh.len() - 1]
            }
        });
    }
    let kept = |id: ObjectId| ids.contains(&id);
    let old = score.measures[first..=last].iter().map(Measure::id);
    let gone: Vec<_> = old.filter(|id| !kept(*id)).collect();
    let keys = score.staves().flat_map(|s| &s.key_track).map(|k| k.anchor);
    let parts = score.instruments.iter().flat_map(|p| &p.change_lane);
    let types = score.staves().flat_map(|s| &s.type_track);
    if keys
        .chain(parts.map(|c| c.start))
        .filter_map(|anchor| anchor.measure_id())
        .chain(types.map(|c| c.measure_id))
        .any(|m| gone.contains(&m))
    {
        return Err(
            "Ein Wechsel von Tonart, Instrument oder Linien läge danach mitten im Takt.".into(),
        );
    }
    let ends = [first, last].map(|bar| score.measures[bar].id());
    let main = velin_command::RedistributeMeasuresCommand::new(
        score.id(),
        ends[0],
        ends[1],
        meter.clone(),
        fresh,
    );
    let info = main.metadata();
    let right = score.measures[last].right_barline();
    let tail = ids[count - 1];
    let left = match count {
        1 => score.measures[first].left_barline(),
        _ => Barline::Single,
    };
    let full = Measure::new(tail, meter.clone(), meter.duration(), left, right)?;
    let measures = pickup.into_iter().chain([full]).collect();
    let steps: Vec<Box<dyn EditCommand>> = vec![
        place::cleaned(doc, Box::new(main), &gone)?,
        Box::new(velin_command::SetMeasuresCommand::new(score.id(), measures)),
    ];
    Ok((Box::new(CommandGroup::new(info, steps)?), count))
}
pub(super) fn change(session: &mut DocumentSession, wanted: &Wanted, input: &str) -> Result<Value> {
    let Wanted {
        first,
        last,
        preview,
        flow,
        alone: only,
    } = *wanted;
    if let Some(staff) = only {
        return alone(session, wanted, staff, input);
    }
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
    common(score, first, last)?;
    let meter = parse(input)?;
    let plan = bar(&meter, 0)?;
    if flow {
        let (command, changed) = flowing(session.document(), first, last, &meter, pickup)?;
        let result = if preview {
            session.rehearse(command)
        } else {
            session.execute(command).map(drop)
        };
        result
            .map_err(|e| format!("Die Noten lassen sich so nicht neu auf Takte verteilen: {e}"))?;
        return Ok(json!({"bar":plan,"changed":changed,"released":0}));
    }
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
    let changed = range.iter().filter(|m| m.nominal() != &meter).count();
    let result = match (preview, changed) {
        (true, _) => session.rehearse(Box::new(cmd)),
        (_, 0) => Ok(()),
        _ => session.execute(Box::new(cmd)).map(drop),
    };
    result.map_err(|_| "Ein Einsatz oder Zeichen passt nicht in den neuen Takt. Kürze ihn, lass die Noten weiterlaufen oder wähle einen anderen Bereich.")?;
    Ok(json!({"bar":plan,"changed":changed,"released":released}))
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = TickGrid::EIGHTH;
    fn keep(first: usize, last: usize, preview: bool) -> Wanted {
        Wanted {
            alone: None,
            first,
            last,
            preview,
            flow: false,
        }
    }
    #[test]
    fn mixed_meters_preserve_music_and_audio_positions() -> Result<()> {
        let mut editor = Editor::new()?;
        for slot in [0, 8, 16].map(|slot| slot * E) {
            editor.edit(Request::Insert(notes::Insert {
                stroke: None,
                push: false,
                triplet: false,
                tuplet: None,
                dotted: 0,
                lane: 0.into(),
                slot,
                pitch: Some(2),
                alter: None,
                length: -2,
            }))?;
        }
        expression::command(&mut editor.session, 0, 8 * E, None, "mf")?;
        let initial = editor.snapshot()?;
        let preview = change(&mut editor.session, &keep(0, 1, true), "7/8 2+2+3")?;
        assert_eq!(preview["changed"], 2);
        assert_eq!(editor.snapshot()?, initial);
        change(&mut editor.session, &keep(0, 1, false), "7/8 2+2+3")?;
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
            push: false,
            triplet: false,
            tuplet: None,
            dotted: 0,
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
            (0, "33/8"),
        ] {
            assert!(change(&mut editor.session, &keep(index, index, false), input).is_err());
            assert_eq!(editor.snapshot()?, before);
        }
        // Bis zu vier Ganze je Takt sind möglich.
        change(&mut editor.session, &keep(0, 0, false), "32/8")?;
        assert_eq!(editor.snapshot()?["bars"][0]["ticks"], 32 * E);
        Ok(())
    }
}
