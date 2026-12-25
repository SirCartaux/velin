//! Verteilen einer Zeile auf mehrere und Zusammenfassen mehrerer Zeilen
//! (N02). Beides arbeitet mit ganzen Takten und Kopien. Der Klang jedes Kopfs
//! bleibt, die Schreibweise folgt dem Zielinstrument.
use crate::voice::copy_grace;
use crate::voice::{VoiceCommand, VoiceEdit};
use std::collections::{HashMap, HashSet};
use velin_model::*;
use velin_notation::rewrite;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Wie Musik zwischen den Zeilen wandert.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ArrangeOptions {
    /// Akkordtöne statt ganzer Stimmen verteilen oder vereinen.
    pub chords: bool,
    /// Weniger Töne als Ziele: Töne verdoppeln statt Pausen zu lassen.
    pub double: bool,
    /// Quellen leeren, die nicht selbst Ziel sind.
    pub clear: bool,
    /// Vorhandene Musik in den Zielen ersetzen.
    pub replace: bool,
}

/// Köpfe eines Quellereignisses auf dem Weg in eine Zielstimme. Ohne Köpfe
/// entsteht eine Pause.
struct Part<'a> {
    from: Lane,
    to: Lane,
    bar: usize,
    event: &'a Event,
    heads: Vec<&'a NoteHead>,
}

struct Source<'a> {
    score: &'a Score,
    grid: TickGrid<'a>,
    bars: std::ops::RangeInclusive<usize>,
}
impl<'a> Source<'a> {
    fn new(score: &'a Score, first: usize, last: usize) -> Result<Self> {
        if first > last || last >= score.measures.len() {
            return Err("Ungültiger Taktbereich".into());
        }
        let grid = TickGrid::new(score)?;
        Ok(Self {
            score,
            grid,
            bars: first..=last,
        })
    }
    fn events(&self, lane: Lane, bar: usize) -> Result<&'a [Event]> {
        let staff = self.score.staff_at(lane.staff);
        Ok(lane.at(staff.ok_or("Diese Notenzeile gibt es nicht.")?, bar)?)
    }
    /// Stimmen einer Zeile, die im Bereich Noten enthalten.
    fn voices(&self, staff: usize) -> Result<Vec<Lane>> {
        let mut found = Vec::new();
        for voice in 0..Lane::VOICES {
            let lane = Lane { staff, voice };
            for bar in self.bars.clone() {
                if self.events(lane, bar)?.iter().any(|e| !heads(e).is_empty()) {
                    found.push(lane);
                    break;
                }
            }
        }
        Ok(found)
    }
    fn written(&self, head: &NoteHead, bar: usize, from: usize, to: usize) -> Result<WrittenPitch> {
        let of = |staff| self.score.transposition_at(staff, bar);
        let (from, to) = (of(from), of(to));
        Ok(rewrite(head.written, from, to)?)
    }
    /// Beginn und Ende im Takt.
    fn span(&self, event: &Event) -> Result<(usize, usize)> {
        let start = TickGrid::ticks(event.offset)?;
        Ok((start, start + self.grid.duration(event)?))
    }
    /// Teilungen eines Einsatzes, die äußerste zuerst.
    fn tuplets(&self, event: &Event) -> impl Iterator<Item = &'a Tuplet> {
        let score = self.score;
        let own = event.tuplet_ids.clone().into_iter();
        own.filter_map(move |id| score.tuplets.iter().find(|t| t.id() == id))
    }
}
fn heads(event: &Event) -> &[NoteHead] {
    match &event.kind {
        EventKind::Chord { heads } => heads,
        EventKind::Rest(_) => &[],
    }
}
/// Haltebögen als Paare aus erstem und zweitem Kopf.
fn ties(score: &Score) -> impl Iterator<Item = (ObjectId, ObjectId)> {
    score.marks.iter().filter_map(|m| match m.anchor {
        MarkAnchor::TwoHeads { first, second } if m.kind == MarkKind::Tie => Some((first, second)),
        _ => None,
    })
}

/// Schreibt alle Teile in ihre Ziele und schließt den Schritt ab.
fn write(
    source: &Source,
    parts: &[Part],
    (sources, targets): (&[usize], &[usize]),
    options: ArrangeOptions,
    names: (&'static str, &'static str, &'static str),
) -> Result<VoiceCommand> {
    let score = source.score;
    let mut edit = VoiceEdit::new(score);
    let mut empty: Vec<_> = targets.to_vec();
    for &staff in targets {
        if !sources.contains(&staff) && !options.replace && !source.voices(staff)?.is_empty() {
            let part = score.instrument_at(staff).map_or("", |i| &i.long_name);
            return Err(format!(
                "In {part} stehen in diesen Takten schon Noten. Wähle „Ersetzen“ oder andere Ziele."
            )
            .into());
        }
    }
    for part in parts {
        let share = |staff: usize| {
            let own = score.staff_at(staff)?;
            Some(source.grid.share(own.id(), part.event.measure_id))
        };
        if share(part.from.staff) != share(part.to.staff) {
            return Err(crate::clipboard::METERS.into());
        }
    }
    if options.clear {
        empty.extend(sources);
    }
    for &staff in &empty {
        for voice in 0..Lane::VOICES {
            for bar in source.bars.clone() {
                let lane = Lane { staff, voice };
                if !source.events(lane, bar)?.is_empty() {
                    edit.events_mut(lane, bar)?.clear();
                }
            }
        }
    }
    // Ein Takt ganz ohne Noten bleibt leer statt voller einzelner Pausen.
    let sounding: HashSet<_> = parts
        .iter()
        .filter(|p| !p.heads.is_empty())
        .map(|p| (p.to, p.bar))
        .collect();
    let mut order = 0;
    for lane in edit.lanes() {
        for bar in 0..score.measures.len() {
            let last = source.events(lane, bar)?.iter().map(|e| e.creation_order);
            order = order.max(last.max().unwrap_or(0));
        }
    }
    let mut built: HashMap<(Lane, usize), Vec<(Event, usize)>> = HashMap::new();
    let mut copies: HashMap<(ObjectId, Lane), ObjectId> = HashMap::new();
    let mut places: HashMap<(ObjectId, Lane), ObjectId> = HashMap::new();
    let mut tuplets: HashMap<(Lane, usize, usize, usize), ObjectId> = HashMap::new();
    // Pausen folgen zuletzt und nur dort, wo keine Note derselben Stimme steht.
    let (notes, rests): (Vec<_>, Vec<_>) = parts
        .iter()
        .filter(|p| sounding.contains(&(p.to, p.bar)))
        .partition(|p| !p.heads.is_empty());
    for part in notes.into_iter().chain(rests) {
        let events = built.entry((part.to, part.bar)).or_default();
        let (start, end) = source.span(part.event)?;
        let mut place = None;
        let mut covered = false;
        for (i, (event, stop)) in events.iter().enumerate() {
            let at = TickGrid::ticks(event.offset)?;
            if at == start {
                place = Some(i);
            }
            covered |= at < end && start < *stop;
        }
        if part.heads.is_empty() && covered {
            continue;
        }
        let index = if let Some(index) = place {
            index
        } else {
            order += 1;
            let target = score.staff_at(part.to.staff);
            let target = target.ok_or("Diese Notenzeile gibt es nicht.")?;
            let mut event = Event::new(EventSpec {
                id: ObjectId::new_v4()?,
                staff_id: target.id(),
                measure_id: part.event.measure_id,
                offset: part.event.offset,
                voice: part.to.number()?,
                base_value: part.event.base_value,
                dots: part.event.dots,
                kind: EventKind::Rest(Rest {
                    kind: RestKind::Normal,
                }),
                creation_order: order,
            })?;
            event.playback = part.event.playback;
            event.look = part.event.look;
            event.execution = part.event.execution;
            for (level, tuplet) in source.tuplets(part.event).enumerate() {
                let from = source.grid.position(tuplet.start)?;
                let to = source.grid.position(tuplet.end)?;
                let id = match tuplets.get(&(part.to, level, from, to)) {
                    Some(id) => *id,
                    None => {
                        let mut copy = Tuplet::new(
                            ObjectId::new_v4()?,
                            target.id(),
                            part.to.number()?,
                            tuplet.start,
                            tuplet.end,
                            tuplet.ratio,
                            tuplet.base_unit,
                        );
                        copy.parent = event.tuplet_ids.last().copied();
                        copy.bracket = tuplet.bracket;
                        copy.number_format = tuplet.number_format;
                        copy.above = tuplet.above;
                        let id = copy.id();
                        tuplets.insert((part.to, level, from, to), id);
                        edit.tuplets.push(copy);
                        id
                    }
                };
                event.tuplet_ids.push(id);
            }
            events.push((event, end));
            events.len() - 1
        };
        let event = &mut events[index].0;
        places.insert((part.event.id(), part.to), event.id());
        let kit = score.instrument_at(part.to.staff);
        let kit = kit.and_then(|i| i.kit.as_ref());
        for head in &part.heads {
            let written = source.written(head, part.bar, part.from.staff, part.to.staff)?;
            let same = heads(event).iter().find(|h| h.written == written);
            if let Some(same) = same {
                copies.insert((head.id(), part.to), same.id());
                continue;
            }
            let mut copy = NoteHead::new(
                ObjectId::new_v4()?,
                event.id(),
                written,
                head.sounding,
                order,
            );
            copy.accidental = head.accidental;
            copy.look = head.look;
            copy.string_fret = head.string_fret;
            rebind(&mut copy, head, kit)?;
            copies.insert((head.id(), part.to), copy.id());
            match &mut event.kind {
                EventKind::Chord { heads } => heads.push(copy),
                EventKind::Rest(_) => event.kind = EventKind::Chord { heads: vec![copy] },
            }
        }
        // Vorschläge begleiten den höchsten Ton ihrer Note.
        let top = heads(part.event)
            .iter()
            .max_by_key(|h| h.sounding.semitones());
        if event.grace.is_empty()
            && part
                .heads
                .iter()
                .any(|h| top.is_some_and(|t| t.id() == h.id()))
        {
            event.grace = copy_grace(&part.event.grace, order, kit, |h| {
                source.written(h, part.bar, part.from.staff, part.to.staff)
            })?;
        }
    }
    let mut lanes: Vec<_> = built.keys().map(|k| k.0).collect();
    lanes.sort_unstable();
    lanes.dedup();
    for ((lane, bar), events) in built {
        *edit.events_mut(lane, bar)? = events.into_iter().map(|e| e.0).collect();
    }
    let mut tied = HashSet::new();
    for (first, second) in ties(score) {
        for &lane in &lanes {
            let pair = (copies.get(&(first, lane)), copies.get(&(second, lane)));
            if let (Some(&first), Some(&second)) = pair
                && tied.insert((first, second))
            {
                order += 1;
                edit.tie(first, second, order)?;
            }
        }
    }
    // Artikulationen und Bögen folgen ihren Noten in jede Zielzeile.
    for mark in &score.marks {
        for &lane in &lanes {
            let place = |event: ObjectId| places.get(&(event, lane)).copied();
            let anchor = match mark.anchor {
                MarkAnchor::Event { event_id } => {
                    place(event_id).map(|event_id| MarkAnchor::Event { event_id })
                }
                MarkAnchor::EventRange { first, last } => place(first)
                    .zip(place(last))
                    .map(|(first, last)| MarkAnchor::EventRange { first, last }),
                _ => None,
            };
            if let (Some(anchor), Some(line)) = (anchor, score.staff_at(lane.staff)) {
                order += 1;
                edit.sign(mark, anchor, line.id(), order)?;
            }
        }
    }
    let command = edit.finish(names.0, names.1, names.2)?;
    if !command.changes() {
        return Err("Dabei ändert sich nichts.".into());
    }
    Ok(command)
}

fn check_lines(score: &Score, lines: &[usize]) -> Result<Vec<usize>> {
    let mut lines = lines.to_vec();
    lines.sort_unstable();
    lines.dedup();
    let count = score.staves().count();
    if lines.is_empty() || lines.iter().any(|&l| l >= count) {
        return Err("Wähle mindestens eine Zeile.".into());
    }
    Ok(lines)
}

/// Ziele der Köpfe eines Akkords, von oben nach unten.
fn share(count: usize, targets: &[usize], double: bool) -> Vec<Vec<usize>> {
    if double && count > 0 && count < targets.len() {
        let (each, extra) = (targets.len() / count, targets.len() % count);
        let mut rest = targets;
        return (0..count)
            .map(|i| {
                let (own, further) = rest.split_at(each + usize::from(i < extra));
                rest = further;
                own.to_vec()
            })
            .collect();
    }
    let last = targets.len() - 1;
    (0..count).map(|i| vec![targets[i.min(last)]]).collect()
}

/// Verteilt eine Zeile auf mehrere, von oben nach unten.
///
/// # Errors
///
/// Nennt den Grund, wenn Quelle oder Ziele nicht passen.
pub fn distribute(
    score: &Score,
    staff: usize,
    (first, last): (usize, usize),
    targets: &[usize],
    options: ArrangeOptions,
) -> Result<VoiceCommand> {
    let source = Source::new(score, first, last)?;
    let targets = check_lines(score, targets)?;
    let voices = source.voices(staff)?;
    if voices.is_empty() {
        return Err("In diesen Takten stehen keine Noten.".into());
    }
    let mut parts = Vec::new();
    if options.chords {
        // Gehaltene Köpfe bleiben in der Zeile, in der ihr Bogen beginnt.
        let held: HashMap<_, _> = ties(score).map(|(a, b)| (b, a)).collect();
        let mut places: HashMap<ObjectId, Vec<usize>> = HashMap::new();
        for &lane in &voices {
            for bar in source.bars.clone() {
                for event in source.events(lane, bar)? {
                    let mut chord: Vec<_> = heads(event).iter().collect();
                    chord.sort_by_key(|h| {
                        let pitch = (h.sounding.semitones(), h.sounding.fine_millicents());
                        (std::cmp::Reverse(pitch), h.creation_order)
                    });
                    let mut free = targets.clone();
                    let mut open = Vec::new();
                    for head in chord {
                        match held.get(&head.id()).and_then(|h| places.get(h)).cloned() {
                            Some(own) => {
                                free.retain(|t| !own.contains(t));
                                places.insert(head.id(), own);
                            }
                            None => open.push(head),
                        }
                    }
                    if free.is_empty() {
                        free.push(targets[targets.len() - 1]);
                    }
                    let shares = share(open.len(), &free, options.double);
                    for (head, own) in open.into_iter().zip(shares) {
                        places.insert(head.id(), own);
                    }
                    for &target in &targets {
                        let own = heads(event).iter();
                        parts.push(Part {
                            from: lane,
                            to: Lane {
                                staff: target,
                                voice: lane.voice,
                            },
                            bar,
                            event,
                            heads: own.filter(|h| places[&h.id()].contains(&target)).collect(),
                        });
                    }
                }
            }
        }
    } else {
        let end = targets.len() - 1;
        for (i, &lane) in voices.iter().enumerate() {
            let to = Lane {
                staff: targets[i.min(end)],
                voice: i.saturating_sub(end),
            };
            whole(&source, lane, to, &mut parts)?;
        }
        if options.double {
            // Weitere Ziele wiederholen die Stimmen von oben.
            for (i, &staff) in targets.iter().enumerate().skip(voices.len()) {
                let lane = voices[i % voices.len()];
                whole(&source, lane, Lane { staff, voice: 0 }, &mut parts)?;
            }
        }
    }
    let names = ("staff.distribute", "Zeile verteilen", "Explode");
    write(&source, &parts, (&[staff], &targets), options, names)
}
fn whole<'a>(source: &Source<'a>, from: Lane, to: Lane, parts: &mut Vec<Part<'a>>) -> Result<()> {
    for bar in source.bars.clone() {
        for event in source.events(from, bar)? {
            let heads = heads(event).iter().collect();
            parts.push(Part {
                from,
                to,
                bar,
                event,
                heads,
            });
        }
    }
    Ok(())
}

/// Ob zwei Stimmen im ganzen Bereich gemeinsame Akkorde bilden können.
fn joins(source: &Source, a: Lane, b: Lane, target: usize) -> Result<bool> {
    let solid = |e: &&Event| !heads(e).is_empty() || !e.tuplet_ids.is_empty();
    let shape = |e: &Event| -> Result<_> {
        let tuplet: Vec<_> = source.tuplets(e).map(|t| (t.start, t.end)).collect();
        Ok((source.span(e)?, e.base_value, e.dots, tuplet))
    };
    for bar in source.bars.clone() {
        for one in source.events(a, bar)?.iter().filter(solid) {
            for two in source.events(b, bar)?.iter().filter(solid) {
                let (x, y) = (source.span(one)?, source.span(two)?);
                if x.0 >= y.1 || y.0 >= x.1 {
                    continue;
                }
                if shape(one)? != shape(two)? {
                    return Ok(false);
                }
                for h in heads(one) {
                    for k in heads(two) {
                        let h = source.written(h, bar, a.staff, target)?;
                        let k = source.written(k, bar, b.staff, target)?;
                        // Zwei Vorzeichen an derselben Stelle brauchen zwei Stimmen.
                        if h != k && (h.step(), h.octave()) == (k.step(), k.octave()) {
                            return Ok(false);
                        }
                    }
                }
            }
        }
    }
    Ok(true)
}

/// Führt mehrere Zeilen auf einer zusammen.
///
/// # Errors
///
/// Nennt den Grund, wenn mehr als vier unabhängige Verläufe übrig bleiben
/// oder das Ziel belegt ist.
pub fn merge(
    score: &Score,
    staves: &[usize],
    (first, last): (usize, usize),
    target: usize,
    options: ArrangeOptions,
) -> Result<VoiceCommand> {
    let source = Source::new(score, first, last)?;
    let staves = check_lines(score, staves)?;
    check_lines(score, &[target])?;
    let mut groups: Vec<Vec<Lane>> = Vec::new();
    for &staff in &staves {
        for lane in source.voices(staff)? {
            let mut home = None;
            if options.chords {
                'groups: for (i, group) in groups.iter().enumerate() {
                    for &other in group {
                        if !joins(&source, other, lane, target)? {
                            continue 'groups;
                        }
                    }
                    home = Some(i);
                    break;
                }
            }
            match home {
                Some(i) => groups[i].push(lane),
                None => groups.push(vec![lane]),
            }
        }
    }
    if groups.is_empty() {
        return Err("In diesen Takten stehen keine Noten.".into());
    }
    if groups.len() > Lane::VOICES {
        return Err(format!(
            "Es blieben {} eigenständige Stimmen, eine Zeile fasst vier. Wähle weniger Zeilen.",
            groups.len()
        )
        .into());
    }
    let mut parts = Vec::new();
    for (voice, group) in groups.iter().enumerate() {
        for &lane in group {
            let to = Lane {
                staff: target,
                voice,
            };
            whole(&source, lane, to, &mut parts)?;
        }
    }
    let names = ("staff.merge", "Zeilen zusammenfassen", "Implode");
    write(&source, &parts, (&staves, &[target]), options, names)
}
