//! Werkzeuge für eine gewählte Phrase: dehnen, umkehren, spiegeln, verbinden,
//! Intervalle ergänzen und Tonhöhen neu einspielen.
use super::notes::{
    Insert, Place, Work, entered, move_heads, name_of, played, run, shown_near, split,
};
use super::time::glued;
use super::*;
use velin_model::{Dots, NoteValue, WrittenPitch};

#[derive(Deserialize)]
pub(super) struct Phrase {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    #[serde(default)]
    last: usize,
    #[serde(flatten)]
    step: Step,
}
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Step {
    /// Doppelte und halbe Werte ab dem ersten Einsatz.
    Double,
    Halve,
    /// Krebs: Das Ende kommt zuerst.
    Reverse,
    /// Spiegelt am ersten Ton, im selben Abstand oder in der Tonart.
    Mirror {
        #[serde(default)]
        diatonic: bool,
    },
    /// Hält jeden Ton bis zum nächsten Einsatz.
    Legato,
    /// Schreibt Werte so, dass die Zählzeiten sichtbar sind.
    Regroup,
    /// Ergänzt ein leitereigenes Intervall, 3 ist die Terz darüber, −4 die
    /// Quarte darunter.
    Add {
        number: i8,
    },
    /// Ersetzt die Töne des nächsten Einsatzes, sein Rhythmus bleibt.
    Repitch {
        pitch: Option<i8>,
        alter: Option<i8>,
        #[serde(default)]
        midi: Vec<u8>,
        #[serde(default)]
        spelling: String,
    },
}

/// Ein Einsatz auf dem Weg an seine neue Stelle.
pub(super) struct Item {
    pub start: usize,
    pub end: usize,
    pub event: Event,
}
pub(super) fn heads(event: &Event) -> &[NoteHead] {
    match &event.kind {
        EventKind::Chord { heads } => heads,
        EventKind::Rest(_) => &[],
    }
}
/// Alle Einsätze der Auswahl in Zeitfolge.
pub(super) fn chosen(work: &Work<'_>, lane: Lane, first: usize, last: usize) -> Result<Vec<Item>> {
    let last = last.max(first);
    let mut items = Vec::new();
    for bar in work.grid.locate(first)?.0..=work.grid.locate(last)?.0 {
        for (start, end, event) in work.spans(lane, bar)? {
            if (first..=last).contains(&start) {
                items.push(Item {
                    start,
                    end,
                    event: event.clone(),
                });
            }
        }
    }
    if items.is_empty() {
        return Err("Wähle zuerst Noten aus.".into());
    }
    Ok(items)
}
/// Nimmt Einsätze aus der Stimme.
pub(super) fn take(work: &mut Work<'_>, lane: Lane, items: &[Item]) -> Result<()> {
    let own: Vec<_> = items.iter().map(|i| i.event.id()).collect();
    for item in items {
        let bar = work.grid.locate(item.start)?.0;
        let events = work.edit.events_mut(lane, bar)?;
        events.retain(|e| !own.contains(&e.id()));
    }
    Ok(())
}
/// Setzt einen Einsatz samt Kennung und Zeichen an eine Stelle. Hinter einem
/// Taktstrich klingt er gebunden weiter. Zurück kommen seine letzten Köpfe.
pub(super) fn lay(
    work: &mut Work<'_>,
    lane: Lane,
    item: Item,
    keeps: bool,
) -> Result<Vec<ObjectId>> {
    lay_at(work, lane, item, keeps, |_, limit| limit)
}
/// Ebenso, wobei `cut` jeden Abschnitt weiter kürzen darf.
fn lay_at(
    work: &mut Work<'_>,
    lane: Lane,
    item: Item,
    keeps: bool,
    cut: impl Fn(usize, usize) -> usize,
) -> Result<Vec<ObjectId>> {
    let Item {
        start,
        end,
        mut event,
    } = item;
    let pitches: Vec<WrittenPitch> = heads(&event).iter().map(|h| h.written).collect();
    let mut held: Vec<ObjectId> = heads(&event).iter().map(NoteHead::id).collect();
    work.wanted = heads(&event)
        .iter()
        .filter_map(|h| h.percussion_id)
        .collect();
    let mut source = Some(event.clone());
    let mut at = start;
    while at < end {
        let (bar, offset) = work.grid.locate(at)?;
        let limit = cut(at, work.grid.bounds()[bar + 1].min(end));
        let here = Place { lane, slot: at };
        // In einem Takt mit eigener Taktart dauert derselbe Wert anders.
        let same = work.share(here)? == work.grid.share(event.staff_id, event.measure_id);
        if !same && !event.tuplet_ids.is_empty() {
            return Err("Eine Teilung bleibt in Takten derselben eigenen Taktart.".into());
        }
        if keeps && same && limit == end && at == start {
            event.measure_id = work.line(lane)?.measures[bar].measure_id;
            event.offset = offset;
            work.edit.events_mut(lane, bar)?.push(event);
            return Ok(held);
        }
        let mut parts = split(work.written(here, limit - at, &[])?, !pitches.is_empty())?;
        if limit < end {
            parts.reverse();
        }
        for part in parts {
            if let Some(mut own) = source.take() {
                own.measure_id = work.line(lane)?.measures[bar].measure_id;
                own.offset = offset;
                own.base_value = NoteValue::new(part.0)?;
                own.dots = Dots::new(part.1)?;
                work.edit.events_mut(lane, bar)?.push(own);
            } else {
                let pitches = work.carried(lane, (start, at), &pitches)?;
                let next = work.put(Place { lane, slot: at }, part, &pitches, None)?;
                for (&first, &second) in held.iter().zip(&next) {
                    work.edit.tie(first, second, work.order)?;
                }
                held = next;
            }
            at += work.sounding(here, TickGrid::value(part.0, part.1)?, &[])?;
        }
    }
    Ok(held)
}
/// Schreibt gewählte Werte nach den Zählzeiten neu. Gebundene Stücke eines
/// Tons werden zuerst wieder eins, Dauer und Anschläge bleiben.
fn regroup(work: &mut Work<'_>, lane: Lane, first: usize, last: usize) -> Result<()> {
    let mut runs: Vec<(Item, Event, Vec<ObjectId>)> = Vec::new();
    for item in chosen(work, lane, first, last)? {
        if heads(&item.event).is_empty() || !item.event.tuplet_ids.is_empty() {
            continue;
        }
        if let Some((run, end, tail)) = runs.last_mut()
            && run.end == item.start
            && let Some(pairs) = glued(work, end, &item.event)
        {
            for id in tail {
                let next = pairs.iter().find(|p| p.0 == *id);
                *id = next.ok_or("Die Bindung ist unvollständig.")?.1;
            }
            run.end = item.end;
            take(work, lane, std::slice::from_ref(&item))?;
            work.edit.marks.retain(|m| {
                let MarkAnchor::TwoHeads { first, second } = m.anchor else {
                    return true;
                };
                m.kind != MarkKind::Tie || !pairs.contains(&(first, second))
            });
            *end = item.event;
            continue;
        }
        let tail = heads(&item.event).iter().map(NoteHead::id).collect();
        let event = item.event.clone();
        runs.push((item, event, tail));
    }
    if runs.is_empty() {
        return Err("Wähle Noten außerhalb von Triolen und anderen Teilungen.".into());
    }
    for (item, _, tail) in runs {
        // Zählzeiten aller Takte, die der Ton berührt.
        let mut beats = Vec::new();
        let last = work.grid.locate(item.end - 1)?.0;
        for bar in work.grid.locate(item.start)?.0..=last {
            let start = work.grid.bounds()[bar];
            let share = work.share(Place { lane, slot: start })?;
            let mut at = start;
            for length in work.grid.beats_in(work.line(lane)?, bar)? {
                beats.push((at, start, share));
                at += length;
            }
        }
        beats.push((work.grid.bounds()[last + 1], 0, (1, 1)));
        let cut = |at: usize, limit: usize| {
            let next = beats.partition_point(|b| b.0 <= at);
            let stop = beats[next.min(beats.len() - 1)].0;
            if limit <= stop {
                return limit;
            }
            let (beat, bar, (over, under)) = beats[next.saturating_sub(1)];
            if beat != at {
                return stop;
            }
            // Längere Werte beginnen nur auf einem Vielfachen ihrer Größe.
            let fits = |end: usize| {
                let ticks = (end - at) * under / over;
                let into = (at - bar) * under / over;
                split(ticks, true).is_ok_and(|parts| {
                    parts.len() == 1
                        && into.is_multiple_of(match parts[0].1 {
                            0 => ticks,
                            _ => ticks / 3 * 4,
                        })
                })
            };
            let ends = beats[next..].iter().map(|b| b.0).chain([limit]);
            ends.filter(|&e| e <= limit && fits(e))
                .max()
                .unwrap_or(stop)
        };
        take(work, lane, std::slice::from_ref(&item))?;
        let known = work.edit.marks.len();
        let ends = lay_at(work, lane, item, false, cut)?;
        let moved: Vec<_> = tail.into_iter().zip(ends).collect();
        follow(work, known, &moved);
    }
    Ok(())
}
/// Haltebögen eines geteilten Einsatzes gehen jetzt von seinem Ende aus.
pub(super) fn follow(work: &mut Work<'_>, known: usize, moved: &[(ObjectId, ObjectId)]) {
    for mark in &mut work.edit.marks[..known] {
        if mark.kind == MarkKind::Tie
            && let MarkAnchor::TwoHeads { first, .. } = &mut mark.anchor
            && let Some(new) = moved.iter().find(|m| m.0 == *first)
        {
            *first = new.1;
        }
    }
}

/// Dehnt, staucht oder kehrt um. Liefert den Beginn des letzten Einsatzes.
fn reshape(
    work: &mut Work<'_>,
    lane: Lane,
    first: usize,
    last: usize,
    step: &Step,
) -> Result<usize> {
    let mut items = chosen(work, lane, first, last)?;
    let first = items[0].start;
    let end = items.iter().map(|i| i.end).max().unwrap_or(first);
    let own: Vec<_> = items.iter().map(|i| i.event.id()).collect();
    let short = "Kürzere Werte gibt es nicht.";
    let place = |at: usize| -> Result<usize> {
        let from = at - first;
        Ok(match step {
            Step::Double => first + 2 * from,
            Step::Halve if from.is_multiple_of(2) => first + from / 2,
            Step::Halve => return Err(short.into()),
            _ => end - from,
        })
    };
    // Eine Teilung geht nur als Ganzes mit und bleibt in ihrem Takt.
    let mut groups: Vec<(ObjectId, usize, usize)> = Vec::new();
    for item in &items {
        for &group in &item.event.tuplet_ids {
            match groups.iter_mut().find(|g| g.0 == group) {
                Some(own) => own.2 = own.2.max(item.end),
                None => groups.push((group, item.start, item.end)),
            }
        }
    }
    for bar in work.grid.locate(first)?.0..=work.grid.locate(end - 1)?.0 {
        for (_, _, event) in work.spans(lane, bar)? {
            let part = |g: &(ObjectId, usize, usize)| event.tuplet_ids.contains(&g.0);
            if !own.contains(&event.id())
                && let Some(group) = groups.iter().find(|g| part(g))
            {
                return Err(format!("Wähle die ganze {}.", name_of(work.score, group.0)).into());
            }
        }
    }
    let shift = match step {
        Step::Double => 1,
        Step::Halve => -1,
        _ => 0,
    };
    for (group, from, to) in groups {
        let (mut from, mut to) = (place(from)?, place(to)?);
        if from > to {
            (from, to) = (to, from);
        }
        if to > work.grid.end() || to > work.grid.bounds()[work.grid.locate(from)?.0 + 1] {
            let name = name_of(work.score, group);
            return Err(format!("Die {name} würde über den Taktstrich reichen.").into());
        }
        let (start, stop) = (work.grid.anchor(from)?, work.grid.anchor(to)?);
        let tuplet = work.edit.tuplets.iter_mut().find(|t| t.id() == group);
        let tuplet = tuplet.ok_or("Die Teilung fehlt.")?;
        tuplet.start = start;
        tuplet.end = stop;
        let unit = tuplet.base_unit.exponent() + shift;
        tuplet.base_unit = NoteValue::new(unit).map_err(|_| short)?;
    }
    let mut keeps = Vec::with_capacity(items.len());
    for item in &mut items {
        let (from, to) = (place(item.start)?, place(item.end)?);
        (item.start, item.end) = (from.min(to), from.max(to));
        let exponent = item.event.base_value.exponent() + shift;
        if exponent < TickGrid::SHORTEST {
            return Err(short.into());
        }
        // Über der Ganzen helfen gebundene Werte.
        keeps.push(exponent <= 0);
        if exponent <= 0 {
            item.event.base_value = NoteValue::new(exponent)?;
        }
    }
    // Reine Pausen dahinter machen einer gedehnten Phrase Platz.
    let stop = items.iter().map(|i| i.end).max().unwrap_or(first);
    if stop > work.grid.end() {
        return Err("Zu wenig Platz am Ende. Hänge zuerst Takte an.".into());
    }
    let mut gone = chosen(work, lane, first, last)?;
    let mut free = own;
    if stop > end {
        for item in chosen(work, lane, end, stop - 1).unwrap_or_default() {
            if heads(&item.event).is_empty() && item.event.tuplet_ids.is_empty() && item.end <= stop
            {
                free.push(item.event.id());
                gone.push(item);
            }
        }
    }
    if !work.is_free(lane, first, stop, &free)? {
        return Err("Dahinter stehen schon Noten. Die doppelte Länge passt nicht.".into());
    }
    take(work, lane, &gone)?;
    let turned = matches!(step, Step::Reverse);
    let inside: std::collections::HashSet<_> = items.iter().map(|i| i.event.id()).collect();
    let below: std::collections::HashSet<_> = items
        .iter()
        .flat_map(|i| heads(&i.event))
        .map(NoteHead::id)
        .collect();
    if turned {
        for mark in &mut work.edit.marks {
            match &mut mark.anchor {
                MarkAnchor::TwoHeads { first, second }
                    if below.contains(first) && below.contains(second) =>
                {
                    std::mem::swap(first, second);
                }
                MarkAnchor::EventRange { first, last }
                    if inside.contains(first) && inside.contains(last) =>
                {
                    std::mem::swap(first, last);
                }
                _ => {}
            }
        }
    }
    let known = work.edit.marks.len();
    let mut moved = Vec::new();
    let last = items.iter().map(|i| i.start).max().unwrap_or(first);
    for (item, keeps) in items.into_iter().zip(keeps) {
        let before: Vec<_> = heads(&item.event).iter().map(NoteHead::id).collect();
        let grouped = !item.event.tuplet_ids.is_empty();
        let after = lay(work, lane, item, keeps || grouped)?;
        moved.extend(before.into_iter().zip(after));
    }
    follow(work, known, &moved);
    Ok(last)
}

/// Hält jeden Ton der Auswahl bis zum nächsten Einsatz der Stimme.
fn connect(work: &mut Work<'_>, lane: Lane, first: usize, last: usize) -> Result<()> {
    let items = chosen(work, lane, first, last)?;
    let bars = work.score.measures.len();
    let mut any = false;
    for item in items {
        if heads(&item.event).is_empty() || !item.event.tuplet_ids.is_empty() {
            continue;
        }
        // Der nächste Ton, eine Teilung oder das Ende des Takts.
        let home = work.grid.locate(item.end - 1)?.0;
        let mut stop = None;
        let mut rests = Vec::new();
        for bar in home..bars {
            for (start, end, event) in work.spans(lane, bar)? {
                if start < item.end || stop.is_some() {
                    continue;
                }
                if heads(event).is_empty() && event.tuplet_ids.is_empty() {
                    rests.push(Item {
                        start,
                        end,
                        event: event.clone(),
                    });
                } else {
                    stop = Some(start);
                }
            }
            if stop.is_some() {
                break;
            }
        }
        let stop = stop.unwrap_or(work.grid.bounds()[home + 1]);
        if stop <= item.end {
            continue;
        }
        rests.retain(|r| r.start < stop);
        take(work, lane, &rests)?;
        take(work, lane, std::slice::from_ref(&item))?;
        let before: Vec<_> = heads(&item.event).iter().map(NoteHead::id).collect();
        let known = work.edit.marks.len();
        let after = lay(work, lane, Item { end: stop, ..item }, false)?;
        let moved: Vec<_> = before.into_iter().zip(after).collect();
        follow(work, known, &moved);
        any = true;
    }
    if !any {
        return Err("Hier folgt keine Lücke.".into());
    }
    Ok(())
}

/// Spiegelt alle Töne am ersten, im Akkord zählt dafür der oberste.
fn mirror(
    work: &mut Work<'_>,
    lane: Lane,
    first: usize,
    last: usize,
    diatonic: bool,
) -> Result<()> {
    const HALF: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
    let natural = |h: i32| 12 * h.div_euclid(7) + HALF[h.rem_euclid(7) as usize];
    let mut axis = None;
    let mut moves: Vec<(Vec<ObjectId>, NoteHead)> = Vec::new();
    for item in chosen(work, lane, first, last)? {
        let concert = work.concert(lane, item.start);
        let read = |h: &NoteHead| {
            let own = shown(concert, h);
            let height = written_height(own);
            (
                height,
                natural(height) + own.alteration().numerator() as i32,
            )
        };
        let top = heads(&item.event).iter().map(read).max();
        let Some(center) = axis.or(top) else { continue };
        axis = Some(center);
        let bar = work.grid.locate(item.start)?.0;
        let key = key::alterations(work.score, lane.staff, bar).values();
        for head in heads(&item.event) {
            if moves.iter().any(|m| m.0.contains(&head.id())) {
                continue;
            }
            let (height, sound) = read(head);
            let height = 2 * center.0 - height;
            let alter = if diatonic {
                i32::from(key[height.rem_euclid(7) as usize])
            } else {
                2 * center.1 - sound - natural(height)
            };
            let next = concert.store(shown_near(height, alter)?)?;
            let chain = work.edit.chain(head.id());
            moves.push((
                chain,
                work.head(
                    Place {
                        lane,
                        slot: item.start,
                    },
                    item.event.id(),
                    next,
                )?,
            ));
        }
    }
    move_heads(work, lane, &moves)
}

/// Ergänzt je Akkord einen leitereigenen Ton über oder unter allen anderen.
fn add(work: &mut Work<'_>, lane: Lane, first: usize, last: usize, number: i8) -> Result<()> {
    let steps = i32::from(number.unsigned_abs()) - 1;
    if !(1..=14).contains(&steps) {
        return Err("Wähle ein Intervall von der Sekunde bis zur Quindezime.".into());
    }
    let mut pairs = Vec::new();
    for item in chosen(work, lane, first, last)? {
        let concert = work.concert(lane, item.start);
        let own = heads(&item.event)
            .iter()
            .map(|h| (height(concert, h), h.id()));
        let edge = if number > 0 { own.max() } else { own.min() };
        let Some((edge, base)) = edge else { continue };
        let wanted = edge + if number > 0 { steps } else { -steps };
        let bar = work.grid.locate(item.start)?.0;
        let key = key::alterations(work.score, lane.staff, bar).values();
        let written = spell(i8::try_from(wanted)?, key[wanted.rem_euclid(7) as usize])?;
        let head = work.head(
            Place {
                lane,
                slot: item.start,
            },
            item.event.id(),
            concert.store(written)?,
        )?;
        pairs.push((base, head.id()));
        let place = Place {
            lane,
            slot: item.start,
        };
        if let EventKind::Chord { heads } = &mut work.event_mut(place)?.kind {
            heads.push(head);
        }
    }
    if pairs.is_empty() {
        return Err("Wähle zuerst eine Note.".into());
    }
    // Gebundene Töne bekommen auch das Intervall gebunden.
    let new = |id| pairs.iter().find(|p| p.0 == id).map(|p| p.1);
    let ties = work.edit.marks.iter().filter_map(|m| match m.anchor {
        MarkAnchor::TwoHeads { first, second } if m.kind == MarkKind::Tie => {
            Some((new(first)?, new(second)?))
        }
        _ => None,
    });
    let ties: Vec<_> = ties.collect();
    for (first, second) in ties {
        work.edit.tie(first, second, work.order)?;
    }
    Ok(())
}

/// Neue Töne für den nächsten Einsatz. Dauer, Bindungen über Taktstriche und
/// Zeichen bleiben. Zurück kommen seine Stelle und die des folgenden.
fn repitch(work: &mut Work<'_>, lane: Lane, slot: usize, step: &Step) -> Result<(usize, usize)> {
    let Step::Repitch {
        pitch,
        alter,
        midi,
        spelling,
    } = step
    else {
        return Err("Unbekannter Schritt".into());
    };
    let ties = super::notes::Ties::new(work.score);
    let mut found: Vec<(usize, Event)> = Vec::new();
    let mut next = None;
    let mut end = slot;
    for bar in work.grid.locate(slot)?.0..work.score.measures.len() {
        for (start, stop, event) in work.spans(lane, bar)? {
            let own = heads(event);
            if start < slot || own.is_empty() || next.is_some() {
                continue;
            }
            let held = own.iter().all(|h| ties.reaches(h.id()));
            // Der erste Einsatz und was gebunden daran anschließt.
            let goes_on = held && start == end && !found.is_empty();
            if goes_on || (!held && found.is_empty()) {
                found.push((start, event.clone()));
                end = stop;
            } else if !held {
                next = Some(start);
            }
        }
        if next.is_some() {
            break;
        }
    }
    let at = found.first().ok_or("Ab hier stehen keine Noten mehr.")?.0;
    let pitches = if midi.is_empty() {
        let insert = Insert {
            lane,
            slot: at,
            pitch: *pitch,
            alter: *alter,
            length: 0,
            dotted: 0,
            triplet: false,
            tuplet: None,
            stroke: None,
            push: false,
        };
        let step = pitch.ok_or("Spiele einen Ton.")?;
        vec![
            work.concert(lane, at)
                .store(entered(work, &insert, step)?)?,
        ]
    } else {
        played(work, lane, at, midi, spelling)?
    };
    let own: Vec<ObjectId> = found
        .iter()
        .flat_map(|f| heads(&f.1))
        .map(NoteHead::id)
        .collect();
    work.edit.marks.retain(|m| {
        !matches!(m.anchor, MarkAnchor::TwoHeads { first, second }
            if m.kind == MarkKind::Tie && (own.contains(&first) || own.contains(&second)))
    });
    let mut held: Vec<ObjectId> = Vec::new();
    for (start, event) in found {
        let mut fresh = Vec::with_capacity(pitches.len());
        for (i, written) in pitches.iter().enumerate() {
            let new = work.head(Place { lane, slot: at }, event.id(), *written)?;
            fresh.push(match heads(&event).get(i) {
                Some(old) => {
                    let mut own = old.clone();
                    own.written = new.written;
                    own.sounding = new.sounding;
                    own.percussion_id = new.percussion_id;
                    own
                }
                None => new,
            });
        }
        let ids: Vec<_> = fresh.iter().map(NoteHead::id).collect();
        work.event_mut(Place { lane, slot: start })?.kind = EventKind::Chord { heads: fresh };
        for (&first, &second) in held.iter().zip(&ids) {
            work.edit.tie(first, second, work.order)?;
        }
        held = ids;
    }
    Ok((at, next.unwrap_or(end)))
}

/// Führt ein Werkzeug aus und liefert die neue Auswahl.
pub(super) fn apply(session: &mut DocumentSession, phrase: &Phrase) -> Result<Value> {
    let names = match phrase.step {
        Step::Double => ("phrase.double", "Dauern verdoppeln", "Double durations"),
        Step::Halve => ("phrase.halve", "Dauern halbieren", "Halve durations"),
        Step::Reverse => ("phrase.reverse", "Umkehren (Krebs)", "Retrograde"),
        Step::Mirror { .. } => ("phrase.mirror", "Intervalle spiegeln", "Invert intervals"),
        Step::Legato => (
            "phrase.legato",
            "Bis zum Folgeton halten",
            "Extend to next note",
        ),
        Step::Add { .. } => ("phrase.add", "Intervall ergänzen", "Add interval"),
        Step::Regroup => (
            "phrase.regroup",
            "Nach Zählzeiten schreiben",
            "Regroup rhythm",
        ),
        Step::Repitch { .. } => ("phrase.repitch", "Tonhöhen ersetzen", "Replace pitches"),
    };
    let Phrase {
        lane,
        slot,
        last,
        ref step,
    } = *phrase;
    let mut place = (slot, last.max(slot));
    let mut next = None;
    run(session, names, |work| {
        if work.kit(lane).is_some() && matches!(step, Step::Mirror { .. } | Step::Add { .. }) {
            return Err("Schläge haben keine Intervalle.".into());
        }
        match step {
            Step::Double | Step::Halve | Step::Reverse => {
                place.1 = reshape(work, lane, slot, last, step)?;
            }
            Step::Mirror { diatonic } => mirror(work, lane, slot, last, *diatonic)?,
            Step::Legato => connect(work, lane, slot, last)?,
            Step::Regroup => regroup(work, lane, slot, last)?,
            Step::Add { number } => add(work, lane, slot, last, *number)?,
            Step::Repitch { .. } => {
                let (at, after) = repitch(work, lane, slot, step)?;
                place = (at, at);
                next = Some(after);
            }
        }
        Ok(())
    })?;
    Ok(
        json!({"staff": lane.staff, "voice": lane.voice, "slot": place.0,
        "last": place.1, "next": next}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = TickGrid::EIGHTH;

    fn ask(e: &mut Editor, request: Value) -> Value {
        e.request(request.to_string().as_bytes())
    }
    fn ok(e: &mut Editor, request: Value) -> Value {
        let reply = ask(e, request.clone());
        assert!(reply.get("error").is_none(), "{request}: {reply}");
        reply
    }
    fn fill(e: &mut Editor, notes: &[(usize, Value, i8)]) {
        for (slot, pitch, length) in notes {
            ok(
                e,
                json!({"op":"insert","staff":0,"slot":slot,"pitch":pitch,"length":length}),
            );
        }
    }
    fn phrase(e: &mut Editor, slot: usize, last: usize, more: Value) -> Value {
        let mut all = json!({"op":"phrase","staff":0,"slot":slot,"last":last});
        all.as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        ok(e, all)
    }
    /// Einsatz, Dauer und Höhen der oberen Zeile.
    fn line(e: &mut Editor) -> Vec<(u64, u64, Vec<i64>)> {
        let state = ok(e, json!({"op":"state"}));
        let events = state["events"].as_array().unwrap().iter();
        let own = events.filter(|e| e["staff"] == 0);
        own.map(|e| {
            let pitches = e["pitches"].as_array().unwrap().iter();
            (
                e["slot"].as_u64().unwrap() / E as u64,
                e["ticks"].as_u64().unwrap(),
                pitches.map(|p| p.as_i64().unwrap()).collect(),
            )
        })
        .collect()
    }
    fn sound(e: &Editor) -> Vec<(u64, u64, u8)> {
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        line.notes
            .iter()
            .map(|n| (n.start, n.end, n.midi))
            .collect()
    }
    const D: u64 = E as u64;

    /// MS-053: Vier Achtel werden vier Viertel und wieder Achtel.
    #[test]
    fn doubling_and_halving_returns_to_the_start() {
        let mut e = Editor::new().unwrap();
        let notes: Vec<_> = (0..4).map(|i| (i * E, json!(i), -3)).collect();
        fill(&mut e, &notes);
        let before = line(&mut e);
        let reply = phrase(&mut e, 0, 3 * E, json!({"action":"double"}));
        assert_eq!(reply["selection"]["last"], 6 * E);
        let long = line(&mut e);
        assert_eq!(
            long.iter().map(|n| (n.0, n.1)).collect::<Vec<_>>(),
            [(0, 2 * D), (2, 2 * D), (4, 2 * D), (6, 2 * D)]
        );
        phrase(&mut e, 0, 6 * E, json!({"action":"halve"}));
        assert_eq!(line(&mut e), before);
        // Über den Taktstrich hinaus klingt der Ton gebunden weiter.
        fill(&mut e, &[(5 * E, json!(4), -2)]);
        phrase(&mut e, 5 * E, 5 * E, json!({"action":"double"}));
        let last = *sound(&e).last().unwrap();
        assert!((46_000..=48_000).contains(&(last.1 - last.0)));
        let blocked = ask(
            &mut e,
            json!({"op":"phrase","staff":0,"slot":0,"last":3 * E,"action":"double"}),
        );
        assert!(blocked["error"].as_str().unwrap().contains("Dahinter"));
    }
    /// MS-337: C4, E4, G4 werden zu G4, E4, C4, auch als Triole.
    #[test]
    fn the_retrograde_starts_with_the_end() {
        let mut e = Editor::new().unwrap();
        fill(
            &mut e,
            &[
                (0, json!(0), -2),
                (2 * E, json!(2), -2),
                (4 * E, json!(4), -3),
            ],
        );
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":0,"end":2 * E,"text":"bogen"}),
        );
        phrase(&mut e, 0, 4 * E, json!({"action":"reverse"}));
        assert_eq!(
            line(&mut e),
            [(0, D, vec![4]), (1, 2 * D, vec![2]), (3, 2 * D, vec![0])]
        );
        assert_eq!(e.session.document().scores[0].marks.len(), 1);
        phrase(&mut e, 0, 3 * E, json!({"action":"reverse"}));
        ok(
            &mut e,
            json!({"op":"triplet","staff":0,"slot":0,"tuplet":[3,2]}),
        );
        let third = 2 * E / 3;
        for (i, pitch) in [(1, 5), (2, 6)] {
            fill(&mut e, &[(i * third, json!(pitch), -3)]);
        }
        let cut = ask(
            &mut e,
            json!({"op":"phrase","staff":0,"slot":0,"last":third,"action":"reverse"}),
        );
        assert_eq!(cut["error"], "Wähle die ganze Triole.");
        phrase(&mut e, 0, 2 * E, json!({"action":"reverse"}));
        let pitches: Vec<_> = line(&mut e).into_iter().flat_map(|n| n.2).collect();
        assert_eq!(pitches[..4], [2, 6, 5, 0]);
        let path = std::env::temp_dir().join(format!("velin-{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        let heard = sound(&e);
        ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!(sound(&e), heard);
    }
    /// MS-335: C4, D4, E4 am C4 gespiegelt ergibt C4, B3 und As3.
    #[test]
    fn the_mirror_keeps_every_interval() {
        let mut e = Editor::new().unwrap();
        fill(
            &mut e,
            &[
                (0, json!(0), -2),
                (2 * E, json!(1), -2),
                (4 * E, json!(2), -2),
            ],
        );
        phrase(&mut e, 0, 4 * E, json!({"action":"mirror"}));
        assert_eq!(
            sound(&e).iter().map(|n| n.2).collect::<Vec<_>>(),
            [60, 58, 56]
        );
        assert_eq!(
            line(&mut e)
                .into_iter()
                .flat_map(|n| n.2)
                .collect::<Vec<_>>(),
            [0, -1, -2]
        );
        ok(&mut e, json!({"op":"undo"}));
        phrase(&mut e, 0, 4 * E, json!({"action":"mirror","diatonic":true}));
        assert_eq!(
            sound(&e).iter().map(|n| n.2).collect::<Vec<_>>(),
            [60, 59, 57]
        );
    }
    /// MS-348: Die Viertel hält bis zum nächsten Einsatz, auch über den Takt.
    #[test]
    fn notes_reach_the_next_onset() {
        let mut e = Editor::new().unwrap();
        fill(
            &mut e,
            &[
                (0, json!(0), -2),
                (2 * E, Value::Null, -2),
                (4 * E, json!(2), -2),
                (12 * E, json!(4), -2),
            ],
        );
        phrase(&mut e, 0, 0, json!({"action":"legato"}));
        assert_eq!(line(&mut e)[0], (0, 4 * D, vec![0]));
        phrase(&mut e, 4 * E, 4 * E, json!({"action":"legato"}));
        let heard = sound(&e);
        assert_eq!((heard[1].0, heard[2].0), (48_000, 144_000));
        assert!(heard[1].1 > 140_000);
        let none = ask(
            &mut e,
            json!({"op":"phrase","staff":0,"slot":0,"last":0,"action":"legato"}),
        );
        assert_eq!(none["error"], "Hier folgt keine Lücke.");
    }
    /// MS-039 und MS-351: Terz darüber, Quarte und Dezime darunter.
    #[test]
    fn intervals_join_the_same_onset() {
        let mut e = Editor::new().unwrap();
        fill(&mut e, &[(0, json!(0), -2)]);
        phrase(&mut e, 0, 0, json!({"action":"add","number":3}));
        phrase(&mut e, 0, 0, json!({"action":"add","number":-4}));
        let mut midi: Vec<_> = sound(&e).iter().map(|n| n.2).collect();
        midi.sort_unstable();
        assert_eq!(midi, [55, 60, 64]);
        fill(&mut e, &[(4 * E, json!(0), -2), (6 * E, json!(0), -2)]);
        ok(
            &mut e,
            json!({"op":"tie","staff":0,"slot":4 * E,"length":-2}),
        );
        phrase(&mut e, 4 * E, 6 * E, json!({"action":"add","number":10}));
        // Die Bindung gilt auch für die Dezime.
        let long: Vec<_> = sound(&e).into_iter().filter(|n| n.0 == 48_000).collect();
        assert_eq!(long.iter().map(|n| n.2).collect::<Vec<_>>(), [60, 76]);
        assert_eq!(long[0].1, long[1].1);
        ok(&mut e, json!({"op":"undo"}));
        phrase(&mut e, 4 * E, 6 * E, json!({"action":"add","number":-10}));
        assert_eq!(sound(&e).iter().filter(|n| n.2 == 45).count(), 1);
    }
    /// MS-034: Neue Töne, gleicher Rhythmus, gleiche Dynamik.
    #[test]
    fn new_pitches_keep_the_rhythm() {
        let mut e = Editor::new().unwrap();
        fill(
            &mut e,
            &[
                (0, json!(0), -2),
                (2 * E, json!(0), -3),
                (3 * E, Value::Null, -3),
                (6 * E, json!(0), -1),
                (12 * E, json!(0), -2),
            ],
        );
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":2 * E,"text":"ff"}),
        );
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":0,"text":"staccato"}),
        );
        let (before, marks) = (line(&mut e), e.session.document().scores[0].marks.clone());
        let mut slot = 0;
        for own in [
            json!({"midi":[62]}),
            json!({"midi":[64, 67]}),
            json!({"pitch":3}),
            json!({"pitch":4}),
        ] {
            let mut own = own;
            own["action"] = "repitch".into();
            slot = phrase(&mut e, slot, 0, own)["selection"]["next"]
                .as_u64()
                .unwrap() as usize;
        }
        assert_eq!(slot, 14 * E);
        let after = line(&mut e);
        let times = |l: &[(u64, u64, Vec<i64>)]| l.iter().map(|n| (n.0, n.1)).collect::<Vec<_>>();
        assert_eq!(times(&after), times(&before));
        assert_eq!(
            sound(&e).iter().map(|n| n.2).collect::<Vec<_>>(),
            [62, 64, 67, 65, 67]
        );
        let kept = |m: &&velin_model::Mark| m.kind != MarkKind::Tie;
        let now = &e.session.document().scores[0].marks;
        assert!(marks.iter().filter(kept).eq(now.iter().filter(kept)));
    }
}
