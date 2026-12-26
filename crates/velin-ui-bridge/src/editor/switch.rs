//! Instrumentenwechsel ab einem Takt. Der Klang der Noten bleibt, ihre
//! Schreibweise folgt dem Instrument, das gerade gespielt wird.
use super::*;
use velin_command::SetEnsembleCommand;
use velin_instruments::{Profile, StaffClef, profile};
use velin_model::{InstrumentChange, NoteHead, Transposition};
use velin_notation::rewrite;

#[derive(Deserialize)]
pub(super) struct Wish {
    staff: usize,
    slot: usize,
    /// Neues Instrument, leer nimmt den Wechsel dieses Takts zurück.
    #[serde(default)]
    profile: String,
}

pub(super) fn apply(session: &mut DocumentSession, wish: &Wish) -> Result<()> {
    let score = &session.document().scores[0];
    let bar = TickGrid::new(score)?.locate(wish.slot)?.0;
    let part = score
        .instrument_at(wish.staff)
        .ok_or("Diese Notenzeile gibt es nicht.")?;
    let index = score.instruments.iter().position(|p| p.id() == part.id());
    let index = index.ok_or("Dieses Instrument gibt es nicht.")?;
    let here = |c: &InstrumentChange| {
        c.start.measure_id().and_then(|m| score.measure_index(m)) == Some(bar)
    };
    let own = part.change_lane.iter().position(here);
    if wish.profile.is_empty() {
        let own = own.ok_or("In diesem Takt beginnt kein Instrumentenwechsel.")?;
        return write(session, index, "Instrumentenwechsel entfernen", |p, _| {
            p.change_lane.remove(own);
            Ok(())
        });
    }
    let new = profile(&wish.profile).ok_or("Dieses Instrument ist noch nicht im Katalog.")?;
    if part.kit.is_some() || !velin_instruments::beats(new.id).is_empty() {
        return Err("Schlagwerk wechselt sein Instrument über die Besetzung.".into());
    }
    if bar == 0 {
        if part.profile_id == new.id {
            return Err(format!("{} spielt hier schon.", new.names().0).into());
        }
        // Am Anfang tauscht das ganze Stück sein Instrument.
        return write(session, index, "Instrument tauschen", |part, tracks| {
            let old = profile(&part.profile_id);
            new.id.clone_into(&mut part.profile_id);
            if old.is_none_or(|o| o.goes_by(&part.long_name)) {
                for track in tracks {
                    if Some(track.id()) == part.sound_channel && track.name == part.long_name {
                        new.names().0.clone_into(&mut track.name);
                    }
                }
                new.names().0.clone_into(&mut part.long_name);
                new.names().1.clone_into(&mut part.short_name);
            }
            part.transposition = transposition(new);
            part.strings = None;
            fret::fit(part);
            part.playing_range = Some(ensemble::ranges(new)?);
            // Ein nie geänderter Schlüssel folgt dem neuen Instrument.
            let kinds = old.map_or(&[][..], |o| &o.staves);
            let looks = new.staves.iter().map(|k| ensemble::look(part, *k));
            let looks = looks.collect::<Result<Vec<_>>>()?;
            for (i, staff) in part.staves.iter_mut().enumerate() {
                if let ([only], Some(&was), Some(&now)) =
                    (&mut staff.clef_track[..], kinds.get(i), new.staves.get(i))
                    && only.clef == ensemble::clef(was)
                {
                    only.clef = ensemble::clef(now);
                    // Zur Tabulatur gehören andere Linien.
                    if (was == StaffClef::Tab) != (now == StaffClef::Tab) {
                        staff.staff_type = looks[i];
                    }
                }
            }
            Ok(())
        });
    }
    let playing = score
        .change_at(part, bar)
        .map_or(&part.profile_id, |c| &c.profile_id);
    if own.is_none() && playing == new.id
        || own.is_some_and(|i| part.change_lane[i].profile_id == new.id)
    {
        return Err(format!("{} spielt hier schon.", new.names().0).into());
    }
    let start = TimeAnchor::measure_start(score.measures[bar].id());
    let mut change = InstrumentChange::new(id()?, start, new.id);
    change.transposition = transposition(new);
    change.playing_range = Some(ensemble::ranges(new)?);
    let at = part.change_lane.iter().position(|c| {
        let place = c.start.measure_id().and_then(|m| score.measure_index(m));
        place.is_some_and(|b| b >= bar)
    });
    let at = at.unwrap_or(part.change_lane.len());
    write(session, index, "Instrument wechseln", |part, _| {
        if own.is_some() {
            part.change_lane.remove(at);
        }
        part.change_lane.insert(at, change);
        Ok(())
    })
}
fn transposition(profile: &Profile) -> Transposition {
    let (steps, semitones) = profile.transposition;
    Transposition::new(steps, semitones)
}
/// Ändert ein Instrument und schreibt seine Noten so um, dass sie gleich
/// klingen.
pub(super) fn write(
    session: &mut DocumentSession,
    index: usize,
    name: &'static str,
    step: impl FnOnce(&mut Instrument, &mut [velin_model::MixerTrack]) -> Result<()>,
) -> Result<()> {
    let document = session.document();
    let score = &document.scores[0];
    let mut all = SetEnsembleCommand::current(document, score.id()).ok_or("Partitur fehlt")?;
    step(&mut all.instruments[index], &mut all.tracks)?;
    let of = |part: &Instrument, bar: usize| {
        let own = score.change_at(part, bar);
        own.map_or(part.transposition, |c| c.transposition)
    };
    let bars = 0..score.measures.len();
    let part = &mut all.instruments[index];
    let ways: Vec<_> = bars
        .map(|bar| (of(&score.instruments[index], bar), of(part, bar)))
        .collect();
    let turn = |head: &mut NoteHead, bar: usize| -> Result<()> {
        head.written = rewrite(head.written, ways[bar].0, ways[bar].1)?;
        Ok(())
    };
    for staff in &mut part.staves {
        for (bar, measure) in staff.measures.iter_mut().enumerate() {
            if ways[bar].0 == ways[bar].1 {
                continue;
            }
            for event in measure.voices.voices.iter_mut().flatten() {
                if let EventKind::Chord { heads } = &mut event.kind {
                    heads.iter_mut().try_for_each(|h| turn(h, bar))?;
                }
                let small = event.grace.iter_mut().flat_map(|g| &mut g.notes);
                for head in small.flat_map(|n| &mut n.heads) {
                    turn(head, bar)?;
                }
            }
        }
    }
    let command = SetEnsembleCommand::new(score.id(), name, all);
    execute_visible(session, Box::new(command))
}
/// Nimmt einen Wechsel anhand seiner Kennung zurück.
pub(super) fn discard(session: &mut DocumentSession, id: &str) -> Result<bool> {
    let score = &session.document().scores[0];
    let found = score.instruments.iter().enumerate().find_map(|(i, part)| {
        let own = part.change_lane.iter();
        own.enumerate()
            .find(|(_, c)| c.id().to_string() == id)
            .map(|(k, _)| (i, k))
    });
    let Some((index, own)) = found else {
        return Ok(false);
    };
    write(session, index, "Instrumentenwechsel entfernen", |p, _| {
        p.change_lane.remove(own);
        Ok(())
    })?;
    Ok(true)
}
/// Beschriftungen über der ersten Zeile jedes wechselnden Instruments.
pub(super) fn labels(score: &Score, grid: &TickGrid<'_>) -> Result<Vec<Value>> {
    let mut found = Vec::new();
    let mut staff = 0;
    for part in &score.instruments {
        for change in &part.change_lane {
            let name = profile(&change.profile_id).map_or(&*change.profile_id, |p| p.name);
            let name = change.label.as_deref().unwrap_or(name);
            found.push(
                json!({"id":change.id().to_string(),"kind":"switch","staff":staff,
                "slot":grid.position(change.start)?,"value":name,"profile":change.profile_id,"staves":part.staves.len()}),
            );
        }
        staff += part.staves.len();
    }
    Ok(found)
}
/// Ob in einem Takt ein Wechsel beginnt.
pub(super) fn begins(score: &Score, bar: usize) -> bool {
    let start = score.measures.get(bar).map(|m| m.id());
    let mut lanes = score.instruments.iter().flat_map(|p| &p.change_lane);
    start.is_some() && lanes.any(|c| c.start.measure_id() == start) || rules::begins(score, bar)
}
/// Verlegt Wechsel vor dem Löschen eines Takts in den nächsten, sofern dort
/// keiner beginnt.
pub(super) fn without(
    document: &Document,
    bar: usize,
) -> Result<Option<Box<dyn velin_command::EditCommand>>> {
    let score = &document.scores[0];
    if !begins(score, bar) {
        return Ok(None);
    }
    let gone = score.measures[bar].id();
    let next = score.measures.get(bar + 1).map(|m| m.id());
    let mut all = SetEnsembleCommand::current(document, score.id()).ok_or("Partitur fehlt")?;
    for part in &mut all.instruments {
        for staff in &mut part.staves {
            rules::leave(staff, bar);
        }
        let lane = &mut part.change_lane;
        let taken = lane.iter().any(|c| c.start.measure_id() == next);
        match next {
            Some(next) if !taken => {
                for own in lane.iter_mut() {
                    if own.start.measure_id() == Some(gone) {
                        own.start = TimeAnchor::measure_start(next);
                    }
                }
            }
            _ => lane.retain(|c| c.start.measure_id() != Some(gone)),
        }
    }
    let name = "Instrumentenwechsel verschieben";
    Ok(Some(Box::new(SetEnsembleCommand::new(
        score.id(),
        name,
        all,
    ))))
}
