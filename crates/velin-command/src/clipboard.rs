//! Internal piano clipboard. The source document can be closed after capture.
//! One voice at a time, including written rests, implicit gaps, complete
//! tuplets and ties within the selection. Expression marks stay in place.
use crate::voice::copy_grace;
use crate::voice::{VoiceCommand, VoiceEdit};
use std::collections::HashMap;
use velin_model::*;
use velin_notation::rewrite;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Ein Wert dauert in einer Zeile mit eigener Taktart anders.
pub(crate) const METERS: &str = "Quelle und Ziel haben verschiedene eigene Taktarten. Dieselben Werte dauern dort nicht gleich lang.";
#[derive(Clone, Debug)]
struct Entry {
    start: usize,
    ticks: usize,
    /// Anteil der eigenen Taktart an der gemeinsamen Zeit.
    share: (usize, usize),
    source: Event,
}

/// Immutable selection from one hand of a piano score, version 1.
#[derive(Clone, Debug)]
pub struct PianoClip {
    source: Lane,
    transposition: Transposition,
    entries: Vec<Entry>,
    /// Complete tuplets with their first and exclusive last position.
    tuplets: Vec<(Tuplet, usize, usize)>,
    ties: Vec<(ObjectId, ObjectId)>,
    /// Articulations, slurs and further signs bound to the notes.
    signs: Vec<Mark>,
    duration: usize,
}

fn line(score: &Score, lane: Lane) -> Result<&Staff> {
    lane.number()?;
    score
        .staff_at(lane.staff)
        .filter(|s| s.measures.len() == score.measures.len())
        .ok_or_else(|| "Diese Notenzeile gibt es nicht.".into())
}
fn transposition(score: &Score, lane: Lane, bar: usize) -> Transposition {
    score.transposition_at(lane.staff, bar)
}

/// Grund, weshalb ein Bereich nicht verschoben werden kann.
#[derive(Debug)]
pub struct MoveError {
    message: String,
    barline: bool,
}
impl MoveError {
    /// Gibt zurück, ob nur ein Taktstrich im Weg liegt.
    #[must_use]
    pub const fn crosses_barline(&self) -> bool {
        self.barline
    }
    fn new(message: impl ToString) -> Self {
        Self {
            message: message.to_string(),
            barline: false,
        }
    }
}
impl std::fmt::Display for MoveError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}
impl std::error::Error for MoveError {}

/// Prüft, ob ein Zeitraum frei ist. Eigene Ereignisse zählen nicht mit.
fn check_free(
    score: &Score,
    (dest, lane): (&Staff, Lane),
    target: usize,
    stop: usize,
    own: &[ObjectId],
) -> Result<()> {
    let grid = TickGrid::new(score)?;
    if stop > grid.end() {
        return Err("Zu wenig Platz am Ende. Hänge zuerst Takte an.".into());
    }
    let from = grid.locate(target)?.0;
    let through = grid.locate(stop - 1)?.0;
    for bar in from..=through {
        for event in lane.at(dest, bar)? {
            if own.contains(&event.id()) {
                continue;
            }
            let pos = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
            if pos < stop && target < pos + grid.duration(event)? {
                return Err(format!("Takt {} ist an dieser Stelle belegt.", bar + 1).into());
            }
        }
    }
    Ok(())
}

/// Entfernt alle Einsätze eines Bereichs in einem Schritt.
///
/// # Errors
///
/// Liefert die Ursache, wenn der Bereich nicht auf Einsätzen beginnt und endet.
pub fn remove_range(
    score: &Score,
    from: impl Into<Lane>,
    first: usize,
    last: usize,
) -> std::result::Result<VoiceCommand, MoveError> {
    let clip = PianoClip::capture(score, from, first, last).map_err(MoveError::new)?;
    let mut edit = VoiceEdit::new(score);
    clip.take_from(&mut edit, first).map_err(MoveError::new)?;
    edit.finish("piano.remove", "Bereich entfernen", "Remove range")
        .map_err(MoveError::new)
}

/// Verschiebt einen Bereich in einem Schritt. Alle Identitäten bleiben
/// erhalten, Quelle und Ziel dürfen sich überschneiden.
///
/// # Errors
///
/// Liefert die Ursache, wenn das Ziel belegt ist oder ein Notenwert über
/// einen Taktstrich reichen würde.
pub fn move_range(
    score: &Score,
    from: impl Into<Lane>,
    first: usize,
    last: usize,
    to: impl Into<Lane>,
    target: usize,
) -> std::result::Result<VoiceCommand, MoveError> {
    let to = to.into();
    let number = to.number().map_err(MoveError::new)?;
    let clip = PianoClip::capture(score, from, first, last).map_err(MoveError::new)?;
    let dest = line(score, to).map_err(MoveError::new)?;
    let grid = TickGrid::new(score).map_err(MoveError::new)?;
    let own: Vec<_> = clip.entries.iter().map(|e| e.source.id()).collect();
    let bar_error = |bar: usize| MoveError {
        message: format!("Ein Notenwert reicht über Takt {} hinaus.", bar + 1),
        barline: true,
    };
    // Eine Teilung bleibt immer in einem Takt.
    let spans = clip.tuplets.iter().map(|t| (t.1, t.2));
    for (start, end) in clip
        .entries
        .iter()
        .map(|e| (e.start, e.start + e.ticks))
        .chain(spans)
    {
        if target + end > grid.end() {
            return Err(MoveError::new(
                "Zu wenig Platz am Ende. Hänge zuerst Takte an.",
            ));
        }
        let bar = grid.locate(target + start).map_err(MoveError::new)?.0;
        if target + end > grid.bounds()[bar + 1] {
            return Err(bar_error(bar));
        }
    }
    check_free(score, (dest, to), target, target + clip.duration, &own).map_err(MoveError::new)?;
    let mut edit = VoiceEdit::new(score);
    let place = |edit: &mut VoiceEdit<'_>| -> Result<()> {
        clip.take_from(edit, first)?;
        for entry in &clip.entries {
            let (bar, offset) = grid.locate(target + entry.start)?;
            let mut event = entry.source.clone();
            if let EventKind::Chord { heads } = &mut event.kind {
                // Der Klang bleibt, die Schreibweise folgt dem Instrument.
                for head in heads {
                    head.written = rewrite(
                        head.written,
                        clip.transposition,
                        transposition(score, to, bar),
                    )?;
                }
            }
            event.staff_id = dest.id();
            event.voice = number;
            event.measure_id = dest.measures[bar].measure_id;
            event.offset = offset;
            edit.events_mut(to, bar)?.push(event);
        }
        for (source, start, end) in &clip.tuplets {
            let tuplet = edit.tuplets.iter_mut().find(|t| t.id() == source.id());
            let tuplet = tuplet.ok_or("Die Teilung fehlt.")?;
            tuplet.staff_id = dest.id();
            tuplet.voice = number;
            tuplet.start = grid.anchor(target + start)?;
            tuplet.end = grid.anchor(target + end)?;
        }
        Ok(())
    };
    place(&mut edit).map_err(MoveError::new)?;
    edit.finish("piano.move", "Noten verschieben", "Move notes")
        .map_err(MoveError::new)
}

impl PianoClip {
    /// Select both boundary onsets and preserve all gaps between them.
    pub fn capture(
        score: &Score,
        from: impl Into<Lane>,
        first: usize,
        last: usize,
    ) -> Result<Self> {
        let from = from.into();
        let grid = TickGrid::new(score)?;
        let source = line(score, from)?;
        let mut entries = Vec::new();
        let lo = grid.locate(first)?.0;
        let hi = grid.locate(last)?.0;
        let base = transposition(score, from, lo);
        for bar in lo..=hi {
            for event in from.at(source, bar)? {
                let start = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                if !(first..=last).contains(&start) {
                    continue;
                }
                let mut source = event.clone();
                let here = transposition(score, from, bar);
                if here != base {
                    // Der Ausschnitt steht einheitlich wie sein erster Takt.
                    if let EventKind::Chord { heads } = &mut source.kind {
                        for head in heads {
                            head.written = rewrite(head.written, here, base)?;
                        }
                    }
                    for group in &mut source.grace {
                        for head in group.notes.iter_mut().flat_map(|n| &mut n.heads) {
                            head.written = rewrite(head.written, here, base)?;
                        }
                    }
                }
                entries.push(Entry {
                    start: start - first,
                    ticks: grid.duration(event)?,
                    share: grid.share(event.staff_id, event.measure_id),
                    source,
                });
            }
        }
        entries.sort_by_key(|e| e.start);
        let Some(end) = entries.last() else {
            return Err("Wähle eine Note oder Pause.".into());
        };
        if entries[0].start != 0 || first + end.start != last {
            return Err("Anfang und Ende müssen auf einem Einsatz liegen.".into());
        }
        let duration = end.start + end.ticks;
        let mut tuplets = Vec::new();
        for tuplet in &score.tuplets {
            if !entries
                .iter()
                .any(|e| e.source.tuplet_ids.contains(&tuplet.id()))
            {
                continue;
            }
            let (start, end) = (grid.position(tuplet.start)?, grid.position(tuplet.end)?);
            if start < first || end > first + duration {
                return Err("Wähle die Teilung vollständig aus.".into());
            }
            tuplets.push((tuplet.clone(), start - first, end - first));
        }
        let mut heads = std::collections::HashSet::new();
        for entry in &entries {
            if let EventKind::Chord { heads: list } = &entry.source.kind {
                heads.extend(list.iter().map(NoteHead::id));
            }
        }
        let ties = score.marks.iter().filter_map(|m| match m.anchor {
            MarkAnchor::TwoHeads { first, second }
                if m.kind == MarkKind::Tie && heads.contains(&first) && heads.contains(&second) =>
            {
                Some((first, second))
            }
            _ => None,
        });
        let ties = ties.collect();
        let events: std::collections::HashSet<_> = entries.iter().map(|e| e.source.id()).collect();
        let signs = score.marks.iter().filter(|m| match m.anchor {
            MarkAnchor::Event { event_id } => events.contains(&event_id),
            MarkAnchor::Head { head_id } => heads.contains(&head_id),
            MarkAnchor::EventRange { first, last } => {
                events.contains(&first) && events.contains(&last)
            }
            MarkAnchor::TwoHeads { first, second } => {
                m.kind != MarkKind::Tie && heads.contains(&first) && heads.contains(&second)
            }
            _ => false,
        });
        Ok(Self {
            source: from,
            transposition: base,
            duration,
            ties,
            signs: signs.cloned().collect(),
            tuplets,
            entries,
        })
    }
    /// Leaves out all signs of the kinds `keep` rejects.
    #[must_use]
    pub fn with_signs(mut self, keep: impl Fn(MarkKind) -> bool) -> Self {
        self.signs.retain(|m| keep(m.kind));
        self
    }
    /// Remove the captured events from their own staff.
    fn take_from(&self, edit: &mut VoiceEdit<'_>, first: usize) -> Result<()> {
        let bars: Vec<usize> = {
            let grid = TickGrid::new(edit.score())?;
            let at = |e: &Entry| grid.locate(first + e.start).map(|l| l.0);
            self.entries
                .iter()
                .map(at)
                .collect::<std::result::Result<_, _>>()?
        };
        for (entry, bar) in self.entries.iter().zip(bars) {
            let id = entry.source.id();
            edit.events_mut(self.source, bar)?.retain(|e| e.id() != id);
        }
        Ok(())
    }
    /// Index of the captured source staff.
    pub fn source_staff(&self) -> usize {
        self.source.staff
    }
    /// Number of copied events, including explicit rests.
    pub fn count(&self) -> usize {
        self.entries.len()
    }
    /// Duration in ticks, including the complete final event.
    pub fn duration(&self) -> usize {
        self.duration
    }
    /// Stage an insertion with fresh identities. A scale of -1 halves
    /// durations and offsets, +1 doubles them. Return the final onset.
    pub fn paste(
        &self,
        score: &Score,
        to: impl Into<Lane>,
        target: usize,
        scale: i8,
        order: u64,
    ) -> Result<(VoiceCommand, usize)> {
        let to = to.into();
        let number = to.number()?;
        let scaled = |n: usize| -> Result<usize> {
            match scale {
                0 => Ok(n),
                -1 if n.is_multiple_of(2) => Ok(n / 2),
                1 => Ok(n * 2),
                _ => Err("Diese Skalierung ergibt zu kurze Notenwerte.".into()),
            }
        };
        let grid = TickGrid::new(score)?;
        let dest = line(score, to)?;
        let stop = target + scaled(self.duration)?;
        check_free(score, (dest, to), target, stop, &[])?;
        let mut edit = VoiceEdit::new(score);
        let mut last = target;
        let mut tuplets = HashMap::new();
        for (source, start, end) in &self.tuplets {
            let (start, end) = (target + scaled(*start)?, target + scaled(*end)?);
            let bar = grid.locate(start)?.0;
            if end > grid.bounds()[bar + 1] {
                return Err(format!("Eine Teilung reicht über Takt {} hinaus.", bar + 1).into());
            }
            let mut copy = Tuplet::new(
                ObjectId::new_v4()?,
                dest.id(),
                number,
                grid.anchor(start)?,
                grid.anchor(end)?,
                source.ratio,
                NoteValue::new(source.base_unit.exponent() + scale)?,
            );
            copy.bracket = source.bracket;
            copy.number_format = source.number_format;
            copy.above = source.above;
            tuplets.insert(source.id(), copy.id());
            edit.tuplets.push(copy);
        }
        for (source, _, _) in &self.tuplets {
            let copy = tuplets.get(&source.id());
            if let Some(own) = edit.tuplets.iter_mut().find(|t| Some(&t.id()) == copy) {
                own.parent = source.parent.and_then(|p| tuplets.get(&p).copied());
            }
        }
        let mut heads_by_source = HashMap::new();
        let mut events_by_source = HashMap::new();
        for (i, e) in self.entries.iter().enumerate() {
            last = target + scaled(e.start)?;
            let (bar, offset) = grid.locate(last)?;
            if grid.share(dest.id(), dest.measures[bar].measure_id) != e.share {
                return Err(METERS.into());
            }
            let power = e.source.base_value.exponent() + scale;
            TickGrid::value(power, e.source.dots.count())
                .map_err(|_| "Der skalierte Notenwert liegt außerhalb der Klavieransicht.")?;
            if last + scaled(e.ticks)? > grid.bounds()[bar + 1] {
                return Err(format!("Ein Notenwert reicht über Takt {} hinaus.", bar + 1).into());
            }
            let event_id = ObjectId::new_v4()?;
            events_by_source.insert(e.source.id(), event_id);
            let creation_order = order
                .checked_add(i as u64)
                .ok_or("Erstellungsreihenfolge zu groß")?;
            let kit = score.instrument_at(to.staff).and_then(|i| i.kit.as_ref());
            let kind = match &e.source.kind {
                EventKind::Rest(r) => EventKind::Rest(*r),
                EventKind::Chord { heads } => {
                    let mut copies = Vec::with_capacity(heads.len());
                    for h in heads {
                        let mut copy = NoteHead::new(
                            ObjectId::new_v4()?,
                            event_id,
                            rewrite(h.written, self.transposition, transposition(score, to, bar))?,
                            h.sounding,
                            creation_order,
                        );
                        copy.accidental = h.accidental;
                        copy.look = h.look;
                        copy.string_fret = h.string_fret;
                        rebind(&mut copy, h, kit)?;
                        heads_by_source.insert(h.id(), copy.id());
                        copies.push(copy);
                    }
                    EventKind::Chord { heads: copies }
                }
            };
            let mut inserted = Event::new(EventSpec {
                id: event_id,
                staff_id: dest.id(),
                measure_id: dest.measures[bar].measure_id,
                offset,
                voice: number,
                base_value: NoteValue::new(power)?,
                dots: e.source.dots,
                kind,
                creation_order,
            })?;
            inserted.playback = e.source.playback;
            inserted.look = e.source.look;
            inserted.execution = e.source.execution;
            inserted.grace = copy_grace(&e.source.grace, creation_order, kit, |h| {
                Ok(rewrite(
                    h.written,
                    self.transposition,
                    transposition(score, to, bar),
                )?)
            })?;
            for id in &e.source.tuplet_ids {
                inserted.tuplet_ids.push(tuplets[id]);
            }
            edit.events_mut(to, bar)?.push(inserted);
        }
        for (first, second) in &self.ties {
            edit.tie(heads_by_source[first], heads_by_source[second], order)?;
        }
        for sign in &self.signs {
            let anchor = match sign.anchor {
                MarkAnchor::Event { event_id } => MarkAnchor::Event {
                    event_id: events_by_source[&event_id],
                },
                MarkAnchor::Head { head_id } => MarkAnchor::Head {
                    head_id: heads_by_source[&head_id],
                },
                MarkAnchor::EventRange { first, last } => MarkAnchor::EventRange {
                    first: events_by_source[&first],
                    last: events_by_source[&last],
                },
                MarkAnchor::TwoHeads { first, second } => MarkAnchor::TwoHeads {
                    first: heads_by_source[&first],
                    second: heads_by_source[&second],
                },
                other => other,
            };
            edit.sign(sign, anchor, dest.id(), order)?;
        }
        Ok((
            edit.finish("piano.paste", "Noten einsetzen", "Paste notes")?,
            last,
        ))
    }
}
