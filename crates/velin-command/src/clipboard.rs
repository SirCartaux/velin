//! Internal piano clipboard. The source document can be closed after capture.
//! One voice at a time, including written rests, implicit gaps, complete
//! tuplets and ties within the selection. Expression marks stay in place.
use crate::voice::copy_grace;
use crate::voice::{VoiceCommand, VoiceEdit};
use std::collections::HashMap;
use velin_model::*;
use velin_notation::rewrite;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Divide a duration into as few values as possible. Rests stay undotted.
///
/// # Errors
///
/// Fails when the rest of the duration lies between two values.
pub fn split(mut ticks: usize, dots: bool) -> Result<Vec<(i8, u8)>> {
    let mut parts = Vec::new();
    while ticks > 0 {
        let part = (TickGrid::SHORTEST..=TickGrid::LONGEST)
            .rev()
            .flat_map(|n| [(n, 1), (n, 0)])
            .filter(|part| dots || part.1 == 0)
            .find(|&(n, dot)| TickGrid::value(n, dot).is_ok_and(|size| size <= ticks))
            .ok_or("Dieser Rest liegt außerhalb des Rasters.")?;
        ticks -= TickGrid::value(part.0, part.1)?;
        parts.push(part);
    }
    Ok(parts)
}
/// Values of a note that sounds on behind a barline: onset, base and dots.
fn across(
    grid: &TickGrid<'_>,
    dest: &Staff,
    (from, end): (usize, usize),
    (over, under): (usize, usize),
    dots: bool,
) -> Result<Vec<(usize, i8, u8)>> {
    let mut all = Vec::new();
    let mut at = from;
    while at < end {
        let bar = grid.locate(at)?.0;
        let limit = grid.bounds()[bar + 1].min(end);
        if grid.share(dest.id(), dest.measures[bar].measure_id) != (over, under) {
            return Err(METERS.into());
        }
        let mut parts = split((limit - at) * under / over, dots)?;
        // Vor dem Taktstrich stehen die kurzen Werte zuerst.
        if limit < end {
            parts.reverse();
        }
        for (base, dot) in parts {
            all.push((at, base, dot));
            at += TickGrid::value(base, dot)? * over / under;
        }
    }
    Ok(all)
}

/// Ein Wert dauert in einer Zeile mit eigener Taktart anders.
pub(crate) const METERS: &str = "Quelle und Ziel haben verschiedene eigene Taktarten. Dieselben Werte dauern dort nicht gleich lang.";
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Entry {
    start: usize,
    ticks: usize,
    /// Anteil der eigenen Taktart an der gemeinsamen Zeit.
    share: (usize, usize),
    source: Event,
}

/// Immutable selection from one hand of a piano score, version 1.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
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
    /// Signs bound to the notes.
    #[must_use]
    pub fn signs(&self) -> &[Mark] {
        &self.signs
    }
    /// Whether a clip read from outside holds together: times in order and
    /// below `limit`, every tuplet known.
    #[must_use]
    pub fn is_sound(&self, limit: usize) -> bool {
        let known: std::collections::HashSet<_> = self.tuplets.iter().map(|t| t.0.id()).collect();
        let inside = |start: usize, end: usize| start < end && end <= self.duration;
        self.source.number().is_ok()
            && self.duration <= limit
            && self.entries.first().is_some_and(|e| e.start == 0)
            && self.entries.is_sorted_by_key(|e| e.start)
            && self.entries.iter().all(|e| {
                e.ticks <= limit
                    && e.start <= limit
                    && inside(e.start, e.start + e.ticks)
                    && e.source.tuplet_ids.iter().all(|t| known.contains(t))
            })
            && self.tuplets.iter().all(|t| inside(t.1, t.2))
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
        let grid = TickGrid::new(score)?;
        let long = match scale {
            1 => self.duration * 2,
            -1 => self.duration / 2,
            _ => self.duration,
        };
        check_free(score, (line(score, to)?, to), target, target + long, &[])?;
        let mut edit = VoiceEdit::new(score);
        let last = self.stage(&mut edit, &grid, to, target, scale, order, &HashMap::new())?;
        Ok((
            edit.finish("piano.paste", "Noten einsetzen", "Paste notes")?,
            last,
        ))
    }
    /// Join the clip with what a voice already plays. Equal rhythms become
    /// chords, free places take the rest. `None` when the rhythms differ.
    ///
    /// # Errors
    ///
    /// Fails when the clip does not fit the piece.
    pub fn merge(
        &self,
        score: &Score,
        to: impl Into<Lane>,
        target: usize,
        order: u64,
    ) -> Result<Option<(VoiceCommand, usize)>> {
        let to = to.into();
        let grid = TickGrid::new(score)?;
        let Some((joined, rests)) = self.meet(score, &grid, to, target)? else {
            return Ok(None);
        };
        let mut edit = VoiceEdit::new(score);
        for (bar, id) in rests {
            edit.events_mut(to, bar)?.retain(|e| e.id() != id);
        }
        let last = self.stage(&mut edit, &grid, to, target, 0, order, &joined)?;
        let command = edit.finish("piano.merge", "Noten vereinen", "Merge notes")?;
        Ok(Some((command, last)))
    }
    /// Which event of the voice each entry joins, or none for rests that need
    /// no place of their own, and the written rests that make room.
    #[allow(clippy::type_complexity)]
    fn meet(
        &self,
        score: &Score,
        grid: &TickGrid<'_>,
        to: Lane,
        target: usize,
    ) -> Result<Option<(HashMap<usize, Option<ObjectId>>, Vec<(usize, ObjectId)>)>> {
        let dest = line(score, to)?;
        if target + self.duration > grid.end() {
            return Err("Zu wenig Platz am Ende. Hänge zuerst Takte an.".into());
        }
        let mut own = Vec::new();
        for bar in grid.locate(target)?.0..=grid.locate(target + self.duration - 1)?.0 {
            for event in to.at(dest, bar)? {
                let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                own.push((at, at + grid.duration(event)?, bar, event));
            }
        }
        let sounds = |e: &Event| matches!(e.kind, EventKind::Chord { .. });
        let (mut joined, mut rests) = (HashMap::new(), Vec::new());
        let (mut met, mut free) = (Vec::new(), Vec::new());
        for (i, entry) in self.entries.iter().enumerate() {
            let group = entry.source.tuplet_ids.first();
            if !sounds(&entry.source) && group.is_none() {
                joined.insert(i, None);
                continue;
            }
            let (from, end) = (target + entry.start, target + entry.start + entry.ticks);
            let mut touched = own.iter().filter(|o| o.0 < end && from < o.1);
            let same = touched.clone().find(|o| {
                (o.0, o.1) == (from, end) && o.3.tuplet_ids.is_empty() == group.is_none()
            });
            if let Some(same) = same
                && (sounds(same.3) || !same.3.tuplet_ids.is_empty())
                && (sounds(same.3) || !sounds(&entry.source))
            {
                joined.insert(i, sounds(&entry.source).then(|| same.3.id()));
                met.extend(group);
                continue;
            }
            if touched.any(|o| sounds(o.3) || !o.3.tuplet_ids.is_empty()) {
                return Ok(None);
            }
            free.extend(group);
        }
        // Eine Teilung trifft ihr Gegenstück ganz oder steht allein.
        if met.iter().any(|g| free.contains(g)) {
            return Ok(None);
        }
        for (tuplet, start, end) in &self.tuplets {
            let taken = |o: &&(usize, usize, usize, &Event)| {
                o.0 < target + end && target + start < o.1 && sounds(o.3)
            };
            if free.contains(&&tuplet.id()) && own.iter().any(|o| taken(&o)) {
                return Ok(None);
            }
        }
        let places = self.entries.iter().enumerate();
        let places: Vec<_> = places.filter(|(i, _)| !joined.contains_key(i)).collect();
        for &(at, end, bar, event) in &own {
            let under = |(_, e): &(usize, &Entry)| {
                at < target + e.start + e.ticks && target + e.start < end
            };
            if !sounds(event) && event.tuplet_ids.is_empty() && places.iter().any(under) {
                rests.push((bar, event.id()));
            }
        }
        Ok(Some((joined, rests)))
    }
    /// Lay all entries into the edit and return the final onset. Entries in
    /// `joined` add their heads to that event or are left out.
    #[allow(clippy::too_many_arguments)]
    fn stage(
        &self,
        edit: &mut VoiceEdit<'_>,
        grid: &TickGrid<'_>,
        to: Lane,
        target: usize,
        scale: i8,
        order: u64,
        joined: &HashMap<usize, Option<ObjectId>>,
    ) -> Result<usize> {
        let score = edit.score();
        let number = to.number()?;
        let scaled = |n: usize| -> Result<usize> {
            match scale {
                0 => Ok(n),
                -1 if n.is_multiple_of(2) => Ok(n / 2),
                1 => Ok(n * 2),
                _ => Err("Diese Skalierung ergibt zu kurze Notenwerte.".into()),
            }
        };
        let dest = line(score, to)?;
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
        // Ein geteilter Ton beginnt mit dem einen und endet mit dem anderen.
        let mut heads_by_source = HashMap::new();
        let mut tails = HashMap::new();
        let mut events_by_source = HashMap::new();
        for (i, e) in self.entries.iter().enumerate() {
            let start = target + scaled(e.start)?;
            let (bar, _) = grid.locate(start)?;
            if grid.share(dest.id(), dest.measures[bar].measure_id) != e.share {
                return Err(METERS.into());
            }
            let power = e.source.base_value.exponent() + scale;
            TickGrid::value(power, e.source.dots.count())
                .map_err(|_| "Der skalierte Notenwert liegt außerhalb der Klavieransicht.")?;
            let creation_order = order
                .checked_add(i as u64)
                .ok_or("Erstellungsreihenfolge zu groß")?;
            let kit = score.instrument_at(to.staff).and_then(|i| i.kit.as_ref());
            let copied = |event_id: ObjectId, bar: usize| -> Result<Vec<(ObjectId, NoteHead)>> {
                let EventKind::Chord { heads } = &e.source.kind else {
                    return Ok(Vec::new());
                };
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
                    copies.push((h.id(), copy));
                }
                Ok(copies)
            };
            match joined.get(&i) {
                Some(None) => continue,
                Some(Some(own)) => {
                    last = last.max(start);
                    events_by_source.insert(e.source.id(), *own);
                    let copies = copied(*own, bar)?;
                    let events = edit.events_mut(to, bar)?.iter_mut();
                    let mut events = events.filter(|e| e.id() == *own);
                    let Some(EventKind::Chord { heads }) = events.next().map(|e| &mut e.kind)
                    else {
                        continue;
                    };
                    for (source, copy) in copies {
                        // Derselbe Ton steht nur einmal im Akkord.
                        let same = heads.iter().find(|h| {
                            h.written == copy.written && h.percussion_id == copy.percussion_id
                        });
                        let id = same.map_or(copy.id(), NoteHead::id);
                        if same.is_none() {
                            heads.push(copy);
                        }
                        heads_by_source.insert(source, id);
                        tails.insert(source, id);
                    }
                    continue;
                }
                None => {}
            }
            let end = start + scaled(e.ticks)?;
            let parts = if end <= grid.bounds()[bar + 1] {
                vec![(start, power, e.source.dots.count())]
            } else if e.source.tuplet_ids.is_empty() {
                // Hinter dem Taktstrich klingt der Ton gebunden weiter.
                let sounds = matches!(e.source.kind, EventKind::Chord { .. });
                across(grid, dest, (start, end), e.share, sounds)?
            } else {
                return Err(format!("Ein Notenwert reicht über Takt {} hinaus.", bar + 1).into());
            };
            last = last.max(start);
            let mut held: Vec<ObjectId> = Vec::new();
            for (k, &(at, base, dots)) in parts.iter().enumerate() {
                let (bar, offset) = grid.locate(at)?;
                let event_id = ObjectId::new_v4()?;
                let copies = copied(event_id, bar)?;
                if k == 0 {
                    events_by_source.insert(e.source.id(), event_id);
                    heads_by_source.extend(copies.iter().map(|(h, c)| (*h, c.id())));
                }
                tails.extend(copies.iter().map(|(h, c)| (*h, c.id())));
                let new: Vec<_> = copies.iter().map(|c| c.1.id()).collect();
                for (&first, &second) in held.iter().zip(&new) {
                    edit.tie(first, second, order)?;
                }
                held = new;
                let mut inserted = Event::new(EventSpec {
                    id: event_id,
                    staff_id: dest.id(),
                    measure_id: dest.measures[bar].measure_id,
                    offset,
                    voice: number,
                    base_value: NoteValue::new(base)?,
                    dots: Dots::new(dots)?,
                    kind: match &e.source.kind {
                        EventKind::Rest(r) => EventKind::Rest(*r),
                        EventKind::Chord { .. } => EventKind::Chord {
                            heads: copies.into_iter().map(|c| c.1).collect(),
                        },
                    },
                    creation_order,
                })?;
                inserted.playback = e.source.playback;
                inserted.look = e.source.look;
                if k == 0 {
                    inserted.execution = e.source.execution;
                }
                let ends = k + 1 == parts.len();
                let grace = e.source.grace.iter();
                let grace: Vec<_> = grace
                    .filter(|g| match g.placement {
                        GracePlacement::Before => k == 0,
                        GracePlacement::After => ends,
                    })
                    .cloned()
                    .collect();
                inserted.grace = copy_grace(&grace, creation_order, kit, |h| {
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
        }
        for (first, second) in &self.ties {
            if let (Some(&first), Some(&second)) = (tails.get(first), heads_by_source.get(second)) {
                edit.tie(first, second, order)?;
            }
        }
        for sign in &self.signs {
            let event = |id: &ObjectId| events_by_source.get(id).copied();
            let head = |id: &ObjectId| heads_by_source.get(id).copied();
            let anchor = match &sign.anchor {
                MarkAnchor::Event { event_id } => {
                    event(event_id).map(|event_id| MarkAnchor::Event { event_id })
                }
                MarkAnchor::Head { head_id } => {
                    head(head_id).map(|head_id| MarkAnchor::Head { head_id })
                }
                MarkAnchor::EventRange { first, last } => event(first)
                    .zip(event(last))
                    .map(|(first, last)| MarkAnchor::EventRange { first, last }),
                MarkAnchor::TwoHeads { first, second } => head(first)
                    .zip(head(second))
                    .map(|(first, second)| MarkAnchor::TwoHeads { first, second }),
                other => Some(*other),
            };
            let Some(anchor) = anchor else {
                continue;
            };
            edit.sign(sign, anchor, dest.id(), order)?;
        }
        Ok(last)
    }
}
