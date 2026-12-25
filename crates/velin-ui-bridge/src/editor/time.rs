//! Zeit einschieben und entfernen. Alles Folgende rückt mit, Töne über einem
//! neuen Taktstrich werden gebunden und beim Zurückrücken wieder eins.
use super::notes::{Work, name_of, run, split};
use super::phrase::{Item, follow, heads, lay, take};
use super::*;
use velin_model::MarkParameters;

const CUT: &str = "liegt nur zum Teil in dieser Zeit. Wähle sie ganz.";

/// Haltebögen von jedem Kopf zu seinem Gegenstück, falls alle verbunden sind.
pub(super) fn glued(work: &Work<'_>, a: &Event, b: &Event) -> Option<Vec<(ObjectId, ObjectId)>> {
    let (from, to) = (heads(a), heads(b));
    if from.is_empty() || from.len() != to.len() || !b.grace.is_empty() {
        return None;
    }
    let mut pairs = Vec::with_capacity(from.len());
    let own = |id: ObjectId| to.iter().any(|h| h.id() == id);
    for mark in &work.edit.marks {
        match mark.anchor {
            MarkAnchor::TwoHeads { first, second } if mark.kind == MarkKind::Tie => {
                if own(second) && from.iter().any(|h| h.id() == first) {
                    pairs.push((first, second));
                }
            }
            // Ein eigenes Zeichen hält das zweite Stück fest.
            MarkAnchor::TwoHeads { first, second } if own(first) || own(second) => return None,
            MarkAnchor::Head { head_id } if own(head_id) => return None,
            MarkAnchor::Event { event_id } if event_id == b.id() => return None,
            MarkAnchor::EventRange { first, last } if first == b.id() || last == b.id() => {
                return None;
            }
            _ => {}
        }
    }
    (pairs.len() == from.len()).then_some(pairs)
}
/// Verschiebt alle Einsätze, die in `from..stop` beginnen.
fn slide(work: &mut Work<'_>, lane: Lane, (from, stop): (usize, usize), by: isize) -> Result<()> {
    if from >= stop {
        return Ok(());
    }
    let mut items: Vec<Item> = Vec::new();
    for bar in work.grid.locate(from)?.0..=work.grid.locate(stop - 1)?.0 {
        for (start, end, event) in work.spans(lane, bar)? {
            if (from..stop).contains(&start) && !work.gone.contains(&event.id()) {
                let event = event.clone();
                items.push(Item { start, end, event });
            }
        }
    }
    if items.is_empty() {
        return Ok(());
    }
    take(work, lane, &items)?;
    work.gone.extend(items.iter().map(|i| i.event.id()));
    // Was am Taktstrich nur geteilt war, wird wieder ein Einsatz.
    let mut joined: Vec<(Item, bool)> = Vec::with_capacity(items.len());
    for item in items {
        if let Some((prior, merged)) = joined.last_mut()
            && prior.end == item.start
            && prior.event.tuplet_ids.is_empty()
            && item.event.tuplet_ids.is_empty()
            && work.grid.bounds().binary_search(&item.start).is_ok()
            && let Some(pairs) = glued(work, &prior.event, &item.event)
        {
            work.edit.marks.retain(|m| match m.anchor {
                MarkAnchor::TwoHeads { first, second } if m.kind == MarkKind::Tie => {
                    !pairs.contains(&(first, second))
                }
                _ => true,
            });
            for mark in &mut work.edit.marks {
                if let MarkAnchor::TwoHeads { first, .. } = &mut mark.anchor
                    && mark.kind == MarkKind::Tie
                    && let Some(pair) = pairs.iter().find(|p| p.1 == *first)
                {
                    *first = pair.0;
                }
            }
            prior.end = item.end;
            *merged = true;
        } else {
            joined.push((item, false));
        }
    }
    let place = |at: usize| at.checked_add_signed(by).ok_or("Zeitüberlauf");
    let mut groups: Vec<(ObjectId, usize, usize)> = Vec::new();
    for (item, _) in &joined {
        for &group in &item.event.tuplet_ids {
            match groups.iter_mut().find(|g| g.0 == group) {
                Some(own) => own.2 = item.end,
                None => groups.push((group, item.start, item.end)),
            }
        }
    }
    for (group, start, end) in groups {
        let (start, end) = (place(start)?, place(end)?);
        if end > work.grid.end() || end > work.grid.bounds()[work.grid.locate(start)?.0 + 1] {
            let name = name_of(work.score, group);
            return Err(format!("Die {name} würde über den Taktstrich reichen.").into());
        }
        let (start, end) = (work.grid.anchor(start)?, work.grid.anchor(end)?);
        let tuplet = work.edit.tuplets.iter_mut().find(|t| t.id() == group);
        let tuplet = tuplet.ok_or("Die Teilung fehlt.")?;
        (tuplet.start, tuplet.end) = (start, end);
    }
    let known = work.edit.marks.len();
    let mut moved = Vec::new();
    for (mut item, merged) in joined {
        (item.start, item.end) = (place(item.start)?, place(item.end)?);
        let sounds = !heads(&item.event).is_empty();
        if item.end > work.grid.end() {
            if sounds {
                return Err("Zu wenig Platz am Ende. Hänge zuerst Takte an.".into());
            }
            // Pausen am Ende des Stücks machen Platz.
            continue;
        }
        let before: Vec<_> = heads(&item.event).iter().map(NoteHead::id).collect();
        let after = lay(work, lane, item, !merged)?;
        moved.extend(before.into_iter().zip(after));
    }
    follow(work, known, &moved);
    Ok(())
}
/// Zeichen an Zeitpunkten, die zu dieser Stimme gehören, gehen mit.
fn carry(work: &mut Work<'_>, lane: Lane, map: impl Fn(usize) -> Option<usize>) -> Result<()> {
    let score = work.score;
    let line = work.line(lane)?;
    let owner = score.instrument_at(lane.staff);
    let empty = |s: &Staff, own: bool| {
        let mut bars = s.measures.iter();
        let other = |i: usize| !own || i != lane.voice;
        bars.all(|m| {
            let voices = m.voices.voices.iter().enumerate();
            voices.filter(|v| other(v.0)).all(|v| v.1.is_empty())
        })
    };
    let alone = empty(line, true);
    let only = alone
        && owner.is_some_and(|i| {
            i.staves
                .iter()
                .all(|s| s.id() == line.id() || empty(s, false))
        });
    let number = lane.number()?;
    let own = |scope: MarkScope| match scope {
        MarkScope::Voice { staff_id, voice } => staff_id == line.id() && voice == number,
        MarkScope::Staff { staff_id } => alone && staff_id == line.id(),
        MarkScope::Instrument { instrument_id } => {
            only && owner.is_some_and(|i| i.id() == instrument_id)
        }
        MarkScope::Default => false,
    };
    let marks = std::mem::take(&mut work.edit.marks);
    work.edit.marks = shifted(&work.grid, marks, own, map)?;
    Ok(())
}
/// Versetzt Zeitpunkte. Ohne neue Stelle fällt ein Zeichen weg, Dynamik und
/// Tempo gelten dann ab der Naht weiter.
fn shifted(
    grid: &TickGrid<'_>,
    marks: Vec<Mark>,
    own: impl Fn(MarkScope) -> bool,
    map: impl Fn(usize) -> Option<usize>,
) -> Result<Vec<Mark>> {
    let mut kept: Vec<(Mark, usize)> = Vec::with_capacity(marks.len());
    for mut mark in marks {
        let at = match &mut mark.anchor {
            MarkAnchor::Position { time } if own(mark.scope) => {
                let at = grid.position(*time)?;
                let Some(to) = map(at) else { continue };
                *time = grid.anchor(to)?;
                at
            }
            MarkAnchor::TimeSpan { start, end } if own(mark.scope) => {
                let (from, to) = (grid.position(*start)?, grid.position(*end)?);
                let ends = (map(from).unwrap_or(from), map(to).unwrap_or(to));
                if ends.0 >= ends.1 {
                    continue;
                }
                (*start, *end) = (grid.anchor(ends.0)?, grid.anchor(ends.1)?);
                from
            }
            _ => 0,
        };
        // Fallen zwei gleichartige Zeichen zusammen, gilt das spätere.
        if matches!(mark.kind, MarkKind::Dynamic | MarkKind::Tempo)
            && let Some(i) = kept.iter().position(|(m, _)| {
                (m.kind, m.anchor, m.scope) == (mark.kind, mark.anchor, mark.scope)
                    && swings(m) == swings(&mark)
            })
        {
            if kept[i].1 <= at {
                kept[i] = (mark, at);
            }
            continue;
        }
        kept.push((mark, at));
    }
    Ok(kept.into_iter().map(|k| k.0).collect())
}
fn swings(mark: &Mark) -> bool {
    matches!(&mark.parameters, MarkParameters::Text(t) if velin_playback::swing::parse(t).is_some())
}

/// Schafft in einer Stimme Platz für einen neuen Einsatz. Eine freie Stelle
/// in einer Teilung bleibt, wo sie ist.
pub(super) fn open(work: &mut Work<'_>, lane: Lane, at: usize, ticks: usize) -> Result<()> {
    let bar = work.grid.locate(at)?.0;
    for (start, end, event) in work.spans(lane, bar)? {
        let rest = heads(event).is_empty();
        if start == at && rest && !event.tuplet_ids.is_empty() {
            return Ok(());
        }
        if start < at && at < end {
            if !rest || !event.tuplet_ids.is_empty() {
                return Err("Hier klingt noch eine Note. Gehe zuerst auf einen Einsatz.".into());
            }
            // Eine Pause darüber endet hier.
            let event = event.clone();
            work.gone.push(event.id());
            take(work, lane, &[Item { start, end, event }])?;
            let mut from = start;
            let here = notes::Place { lane, slot: start };
            for part in split(work.written(here, at - start, &[])?, false)? {
                work.put(notes::Place { lane, slot: from }, part, &[], None)?;
                from += work.sounding(here, TickGrid::value(part.0, part.1)?, &[])?;
            }
        }
    }
    let end = work.grid.end();
    slide(work, lane, (at, end), isize::try_from(ticks)?)?;
    carry(work, lane, |t| match t {
        t if t < at || t == end => Some(t),
        t => Some((t + ticks).min(end)).filter(|t| *t < end),
    })
}

/// Zeitraum, den eine oder alle Stimmen verlieren.
#[derive(Clone, Copy, Deserialize)]
pub(super) struct Trim {
    /// Nur diese Stimme bis zum Ende des Stücks, sonst alle Zeilen bis zum
    /// Taktstrich.
    #[serde(default)]
    pub alone: bool,
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    pub end: usize,
}
/// Schneidet Zeit heraus. Lange Töne werden kürzer, das Folgende rückt vor.
pub(super) fn trim(session: &mut DocumentSession, wanted: &Trim) -> Result<()> {
    let names = ("time.remove", "Zeit entfernen", "Remove time");
    run(session, names, |work| {
        let (from, to) = (wanted.slot, wanted.end);
        if from >= to || to > work.grid.end() {
            return Err("Wähle zuerst einen Zeitraum.".into());
        }
        let stop = match wanted.alone {
            true => work.grid.end(),
            false => work.grid.bounds()[work.grid.locate(to - 1)?.0 + 1],
        };
        let lanes: Vec<_> = match wanted.alone {
            true => vec![wanted.lane],
            false => work.edit.lanes().collect(),
        };
        let size = to - from;
        for &lane in &lanes {
            shorten(work, lane, from, to)?;
            slide(work, lane, (to, stop), -isize::try_from(size)?)?;
        }
        let map = |at: usize| match at {
            at if at < from || at >= stop => at,
            at if at < to => from,
            at => at - size,
        };
        if wanted.alone {
            return carry(work, wanted.lane, |at| Some(map(at)));
        }
        let grid = &work.grid;
        for clef in work.score.staves().flat_map(|s| &s.clef_track) {
            let at = grid.position(clef.anchor)?;
            if at > from && at < stop && grid.bounds().binary_search(&at).is_err() {
                return Err(
                    "In diesem Takt wechselt der Schlüssel. Setze ihn zuerst an den Taktanfang."
                        .into(),
                );
            }
        }
        let marks = std::mem::take(&mut work.edit.marks);
        let lasting = |m: &Mark| matches!(m.kind, MarkKind::Dynamic | MarkKind::Tempo);
        let mut kept = Vec::with_capacity(marks.len());
        for mark in marks {
            if let MarkAnchor::Position { time } = mark.anchor
                && !lasting(&mark)
                && (from..to).contains(&grid.position(time)?)
            {
                continue;
            }
            kept.push(mark);
        }
        work.edit.marks = shifted(grid, kept, |_| true, |at| Some(map(at)))?;
        Ok(())
    })
}
/// Nimmt die Einsätze eines Zeitraums weg und kürzt, was hineinragt.
fn shorten(work: &mut Work<'_>, lane: Lane, from: usize, to: usize) -> Result<()> {
    let mut long = None;
    let mut gone = Vec::new();
    for bar in work.grid.locate(from)?.0..=work.grid.locate(to - 1)?.0 {
        for (start, end, event) in work.spans(lane, bar)? {
            if start >= to || end <= from {
                continue;
            }
            if let Some(&group) = event.tuplet_ids.first() {
                let own = work.score.tuplets.iter().find(|t| t.id() == group);
                let own = own.ok_or("Die Teilung fehlt.")?;
                let ends = (work.grid.position(own.start)?, work.grid.position(own.end)?);
                if ends.0 < from || ends.1 > to {
                    let name = name_of(work.score, group);
                    return Err(format!("Eine {name} {CUT}").into());
                }
            }
            let event = event.clone();
            if start < from {
                let end = if end <= to { from } else { end - (to - from) };
                long = Some(Item { start, end, event });
            } else {
                gone.push(Item { start, end, event });
            }
        }
    }
    take(work, lane, &gone)?;
    work.gone.extend(gone.iter().map(|i| i.event.id()));
    if let Some(item) = long {
        work.gone.push(item.event.id());
        take(work, lane, std::slice::from_ref(&item))?;
        let before: Vec<_> = heads(&item.event).iter().map(NoteHead::id).collect();
        let known = work.edit.marks.len();
        let after = lay(work, lane, item, false)?;
        let moved: Vec<_> = before.into_iter().zip(after).collect();
        follow(work, known, &moved);
    }
    Ok(())
}
