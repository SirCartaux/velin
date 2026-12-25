//! Balkengruppen einer Stimme, wie sie der Notensatz zieht.
use super::*;
use velin_layout::{Bar, Entry};
use velin_model::BeamLook;

/// Einsätze eines Takts als Notensatz ohne Höhen, dazu ihre Kennungen.
fn entries(grid: &TickGrid, events: &[&Event]) -> Result<Vec<(Entry, ObjectId)>> {
    let mut all = Vec::with_capacity(events.len());
    for event in events {
        let start = u32::try_from(TickGrid::ticks(event.offset)?)?;
        let ticks = u32::try_from(grid.duration(event)?)?;
        let sounds = matches!(event.kind, EventKind::Chord { .. });
        let mut entry = Entry {
            start,
            ticks,
            base: event.base_value.exponent(),
            dotted: event.dots.count(),
            heads: if sounds { vec![(0, 0)] } else { Vec::new() },
            ..Default::default()
        };
        if let Some(group) = event.tuplet_ids.first() {
            // Eine Kennzahl je Gruppe genügt zum Vergleichen.
            let first = events
                .iter()
                .position(|e| e.tuplet_ids.first() == Some(group));
            entry.tuplet = u8::try_from(first.unwrap_or(0) + 1).unwrap_or(u8::MAX);
        }
        look::dress(event, &mut entry);
        all.push((entry, event.id()));
    }
    all.sort_by_key(|e| e.0.start);
    Ok(all)
}
/// Einsätze einer Stimme im Takt mit dessen Zählzeiten.
type Voiced = (Vec<(Entry, ObjectId)>, Bar);
fn read(score: &Score, grid: &TickGrid, lane: Lane, bar: usize) -> Result<Voiced> {
    let staff = score
        .staff_at(lane.staff)
        .ok_or("Diese Notenzeile gibt es nicht.")?;
    let events: Vec<_> = lane.at(staff, bar)?.iter().collect();
    let measure = &score.measures[bar];
    let mut look = meter::bar(measure.nominal(), 0)?;
    if measure.effective_duration() != measure.nominal().duration() {
        let beats = TickGrid::beats_of(score, bar)?
            .into_iter()
            .map(u32::try_from);
        look = look.lasting(beats.collect::<std::result::Result<_, _>>()?);
    }
    if let Some(own) = meter::local(grid, staff, bar)? {
        look = look.counted(&own);
    }
    Ok((entries(grid, &events)?, look))
}
fn bare(all: &[(Entry, ObjectId)]) -> Vec<Entry> {
    all.iter().map(|e| e.0.clone()).collect()
}
/// Kurze Töne eines Takts nach ihren Balken, einzelne stehen für sich.
pub(super) fn groups(
    score: &Score,
    grid: &TickGrid,
    lane: Lane,
    bar: usize,
) -> Result<Vec<Vec<ObjectId>>> {
    let (all, look) = read(score, grid, lane, bar)?;
    let found = velin_layout::beams(&bare(&all), &look)?.into_iter();
    Ok(found
        .map(|own| own.into_iter().map(|i| all[i].1).collect())
        .collect())
}
/// Dasselbe für die ganze Stimme, Balken über Taktstriche sind eins. Im
/// Notenbild trennt sie zusätzlich jeder Zeilenwechsel.
pub(super) fn whole(score: &Score, grid: &TickGrid, lane: Lane) -> Result<Vec<Vec<ObjectId>>> {
    let mut all: Vec<Vec<ObjectId>> = Vec::new();
    let mut before: Option<Voiced> = None;
    for bar in 0..score.measures.len() {
        let own = read(score, grid, lane, bar)?;
        let mut found = groups(score, grid, lane, bar)?.into_iter();
        if let Some((events, look)) = &before
            && velin_layout::crosses(&bare(events), look, &bare(&own.0))?
            && let (Some(last), Some(first)) = (all.last_mut(), found.next())
        {
            last.extend(first);
        }
        all.extend(found);
        before = Some(own);
    }
    Ok(all)
}
/// Zustand eines Tons unter seinen Balken, wie MusicXML ihn nennt.
pub(super) type States = std::collections::HashMap<ObjectId, Vec<&'static str>>;
pub(super) fn states(score: &Score, grid: &TickGrid, lane: Lane) -> Result<States> {
    let mut events = std::collections::HashMap::new();
    for bar in 0..score.measures.len() {
        for (entry, id) in read(score, grid, lane, bar)?.0 {
            events.insert(id, (bar, entry));
        }
    }
    let mut states = States::new();
    for group in whole(score, grid, lane)?.iter().filter(|g| g.len() > 1) {
        let own: Vec<_> = group.iter().map(|id| &events[id]).collect();
        let levels = |i: usize| usize::try_from(-2 - own[i].1.base).unwrap_or(0);
        // Ab dem zweiten Balken trennen Lücken und ein eigener Wunsch.
        let linked = |i: usize, level: usize| {
            let (before, here) = (own[i], own[i + 1]);
            let near = before.0 != here.0 || before.1.start + before.1.ticks == here.1.start;
            let open = near && here.1.beam != velin_layout::Beam::Inner;
            levels(i) >= level && levels(i + 1) >= level && (level == 1 || open)
        };
        for (i, id) in group.iter().enumerate() {
            let list = (1..=levels(i)).map(|level| {
                let back = i > 0 && linked(i - 1, level);
                let on = i + 1 < group.len() && linked(i, level);
                match (back, on) {
                    (false, true) => "begin",
                    (true, true) => "continue",
                    (true, false) => "end",
                    (false, false) if i == 0 => "forward hook",
                    (false, false) => "backward hook",
                }
            });
            states.insert(*id, list.collect());
        }
    }
    Ok(states)
}
/// Balkenangaben einer Datei für einen Ton.
pub(super) struct Wish {
    pub event: ObjectId,
    /// Setzt den ersten Balken des vorigen Tons fort.
    pub joined: bool,
    /// Beginnt einen neuen zweiten Balken.
    pub inner: bool,
}
/// Merkt nur, was die Automatik anders setzte.
pub(super) fn adopt(score: &mut Score, lane: Lane, wishes: &[Wish]) -> Result<()> {
    let mut looks = std::collections::HashMap::new();
    {
        let grid = TickGrid::new(score)?;
        let states = states(score, &grid, lane)?;
        let usual = |id: &ObjectId, level: usize| states.get(id).and_then(|s| s.get(level));
        for wish in wishes {
            let joined = matches!(usual(&wish.event, 0), Some(&("continue" | "end")));
            let inner = matches!(usual(&wish.event, 1), Some(&("continue" | "end")));
            let look = match (wish.joined, joined) {
                (true, false) => BeamLook::Join,
                (false, true) => BeamLook::Break,
                (true, true) if wish.inner && inner => BeamLook::Inner,
                _ => continue,
            };
            looks.insert(wish.event, look);
        }
    }
    let staff = score
        .instruments
        .iter_mut()
        .flat_map(|p| &mut p.staves)
        .nth(lane.staff);
    let measures = &mut staff.ok_or("Zeile fehlt")?.measures;
    for event in measures
        .iter_mut()
        .flat_map(|m| &mut m.voices.voices)
        .flatten()
    {
        if let Some(look) = looks.get(&event.id()) {
            event.look.beam = *look;
        }
    }
    Ok(())
}
