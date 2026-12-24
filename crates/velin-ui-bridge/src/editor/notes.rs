//! Noteneingabe und Änderung einzelner Einsätze einer Stimme.
//! Haltebögen und Triolen folgen jeder Änderung im selben Undo-Schritt.
use super::{Result, ensemble, height, id, key, shown, spell};
use serde::Deserialize;
use std::collections::HashSet;
use velin_command::{DocumentSession, VoiceEdit};
use velin_model::*;
use velin_notation::Concert;

#[derive(Clone, Copy, Deserialize)]
pub(super) struct Place {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
}
#[derive(Clone, Copy, Deserialize)]
pub(super) struct Insert {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    pub pitch: Option<i8>,
    pub alter: Option<i8>,
    pub length: i8,
    #[serde(default)]
    pub dotted: bool,
    /// Beginnt an einer freien Stelle eine Triole aus diesem Wert.
    #[serde(default)]
    pub triplet: bool,
}
#[derive(Clone, Copy, Deserialize)]
pub(super) struct Resize {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    pub length: i8,
    #[serde(default)]
    pub dotted: bool,
}
#[derive(Clone, Copy, Deserialize)]
pub(super) struct Repitch {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    pub pitch: i8,
    pub delta: i8,
    pub alter: Option<i8>,
}
/// Versetzt einen Kopf oder alle Töne eines Bereichs um einen Halbton.
#[derive(Clone, Copy, Deserialize)]
pub(super) struct Nudge {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    #[serde(default)]
    pub last: usize,
    /// Nur dieser Kopf, sonst ganze Akkorde.
    pub pitch: Option<i8>,
    #[serde(default)]
    pub down: bool,
}
#[derive(Clone, Deserialize)]
pub(super) struct Enter {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    pub length: i8,
    #[serde(default)]
    pub dotted: bool,
    #[serde(default)]
    pub triplet: bool,
    /// Klingende Tasten, C4 ist 60.
    pub midi: Vec<u8>,
    /// „sharps“ oder „flats“, sonst nach der Tonart.
    #[serde(default)]
    pub spelling: String,
}
#[derive(Clone, Copy, Deserialize)]
pub(super) struct Tie {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    /// Wert der angehängten Note, wenn der Cursor hinter einem Akkord steht.
    pub length: i8,
    #[serde(default)]
    pub dotted: bool,
}

/// Drei Werte in der Zeit von zweien, ohne äußere Teilung.
pub(super) fn is_triplet(tuplet: &Tuplet) -> bool {
    tuplet.parent.is_none() && (tuplet.ratio.actual(), tuplet.ratio.normal()) == (3, 2)
}

/// Köpfe mit abgehendem und ankommendem Haltebogen.
pub(super) struct Ties(HashSet<ObjectId>, HashSet<ObjectId>);
impl Ties {
    pub(super) fn new(score: &Score) -> Self {
        let ties = score.marks.iter().filter_map(|m| match m.anchor {
            MarkAnchor::TwoHeads { first, second } if m.kind == MarkKind::Tie => {
                Some((first, second))
            }
            _ => None,
        });
        let (left, right) = ties.unzip();
        Self(left, right)
    }
    pub(super) fn leaves(&self, head: ObjectId) -> bool {
        self.0.contains(&head)
    }
    pub(super) fn reaches(&self, head: ObjectId) -> bool {
        self.1.contains(&head)
    }
}

/// Arbeitsstand einer Änderung mit Raster und Erstellungsreihenfolge.
struct Work<'a> {
    score: &'a Score,
    grid: TickGrid<'a>,
    edit: VoiceEdit<'a>,
    order: u64,
    octaves: super::spans::Octaves,
}
impl<'a> Work<'a> {
    fn new(session: &'a DocumentSession) -> Result<Self> {
        let score = &session.document().scores[0];
        let grid = TickGrid::new(score)?;
        Ok(Self {
            score,
            octaves: super::spans::Octaves::read(score, &grid)?,
            grid,
            edit: VoiceEdit::new(score),
            order: session
                .revision()
                .get()
                .checked_add(1)
                .ok_or("Revision zu groß")?,
        })
    }
    fn line(&self, lane: Lane) -> Result<&'a Staff> {
        let line = self.score.staff_at(lane.staff);
        Ok(line.ok_or("Diese Notenzeile gibt es nicht.")?)
    }
    /// Anzeige an einer Stelle samt Oktavlinie.
    fn concert(&self, lane: Lane, slot: usize) -> Concert {
        let octaves = self.octaves.at(lane.staff, slot);
        ensemble::concert(self.score, lane.staff).lifted(octaves)
    }
    /// Unveränderter Einsatz an einer Stelle.
    fn at(&self, lane: Lane, slot: usize) -> Result<Option<&'a Event>> {
        let (bar, offset) = self.grid.locate(slot)?;
        let events = lane.at(self.line(lane)?, bar)?;
        Ok(events.iter().find(|e| e.offset == offset))
    }
    fn chosen(&self, place: Place) -> Result<&'a Event> {
        Ok(self
            .at(place.lane, place.slot)?
            .ok_or("Kein Einsatz gewählt")?)
    }
    /// Beginn und Ende aller Einsätze ab einem Takt, in Zeitfolge.
    fn spans(&self, lane: Lane, bar: usize) -> Result<Vec<(usize, usize, &'a Event)>> {
        let mut spans = Vec::new();
        for event in lane.at(self.line(lane)?, bar)? {
            let start = self.grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
            spans.push((start, start + self.grid.duration(event)?, event));
        }
        spans.sort_by_key(|s| s.0);
        Ok(spans)
    }
    /// Prüft einen Zeitraum auf fremde Einsätze.
    fn is_free(&self, lane: Lane, from: usize, to: usize, own: &[ObjectId]) -> Result<bool> {
        if to > self.grid.end() {
            return Err("Zu wenig Platz am Ende. Hänge zuerst Takte an.".into());
        }
        for bar in self.grid.locate(from)?.0..=self.grid.locate(to - 1)?.0 {
            for (start, end, event) in self.spans(lane, bar)? {
                if start < to && from < end && !own.contains(&event.id()) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }
    /// Ändert jeden Einsatz, der einen der Köpfe trägt.
    fn change(
        &mut self,
        lane: Lane,
        heads: &[ObjectId],
        mut change: impl FnMut(&mut Event),
    ) -> Result<()> {
        for bar in 0..self.score.measures.len() {
            let carries = |e: &Event| match &e.kind {
                EventKind::Chord { heads: own } => own.iter().any(|h| heads.contains(&h.id())),
                EventKind::Rest(_) => false,
            };
            if self.edit.events(lane, bar)?.iter().any(carries) {
                for event in self.edit.events_mut(lane, bar)? {
                    if carries(event) {
                        change(event);
                    }
                }
            }
        }
        Ok(())
    }
    fn event_mut(&mut self, place: Place) -> Result<&mut Event> {
        let (bar, offset) = self.grid.locate(place.slot)?;
        let events = self.edit.events_mut(place.lane, bar)?;
        Ok(events
            .iter_mut()
            .find(|e| e.offset == offset)
            .ok_or("Kein Einsatz gewählt")?)
    }
    /// Setzt einen neuen Einsatz ohne Prüfung des Platzes.
    fn put(
        &mut self,
        place: Place,
        value: (i8, bool),
        pitches: &[WrittenPitch],
        tuplet: Option<ObjectId>,
    ) -> Result<Vec<ObjectId>> {
        let line = self.line(place.lane)?;
        let (bar, offset) = self.grid.locate(place.slot)?;
        let event_id = id()?;
        let mut heads = Vec::with_capacity(pitches.len());
        for &written in pitches {
            heads.push(self.head(place.lane, event_id, written)?);
        }
        let ids = heads.iter().map(NoteHead::id).collect();
        let mut event = Event::new(EventSpec {
            id: event_id,
            staff_id: line.id(),
            measure_id: line.measures[bar].measure_id,
            offset,
            voice: place.lane.number()?,
            base_value: NoteValue::new(value.0)?,
            dots: if value.1 { Dots::ONE } else { Dots::NONE },
            kind: if heads.is_empty() {
                rest()
            } else {
                EventKind::Chord { heads }
            },
            creation_order: self.order,
        })?;
        event.tuplet_ids.extend(tuplet);
        self.edit.events_mut(place.lane, bar)?.push(event);
        Ok(ids)
    }
    /// Neuer Kopf aus der geschriebenen Höhe des Instruments.
    fn head(&self, lane: Lane, event: ObjectId, written: WrittenPitch) -> Result<NoteHead> {
        let instrument = self.score.instrument_at(lane.staff);
        Ok(NoteHead::from_written(
            id()?,
            event,
            written,
            instrument.map_or(Transposition::IDENTITY, |i| i.transposition),
            0,
            self.order,
        )?)
    }
    /// Setzt einen Wert ein. An Taktstrichen wird er geteilt und gebunden.
    fn put_long(
        &mut self,
        place: Place,
        value: (i8, bool),
        pitches: &[WrittenPitch],
        held: Vec<ObjectId>,
    ) -> Result<()> {
        let end = place.slot + TickGrid::value(value.0, value.1)?;
        self.put_span(place, end, Some(value), pitches, held)
    }
    /// Füllt eine Zeitspanne mit gebundenen Werten.
    fn put_span(
        &mut self,
        place: Place,
        end: usize,
        value: Option<(i8, bool)>,
        pitches: &[WrittenPitch],
        mut held: Vec<ObjectId>,
    ) -> Result<()> {
        let Place { lane, slot } = place;
        if !self.is_free(lane, slot, end, &[])? {
            return Err("Zu wenig Platz bis zum nächsten Einsatz.".into());
        }
        let mut at = slot;
        while at < end {
            let limit = self.grid.bounds()[self.grid.locate(at)?.0 + 1].min(end);
            let whole = value.filter(|_| at == slot && limit == end);
            let mut parts = match whole {
                Some(value) => vec![value],
                None => split(limit - at, true)?,
            };
            // Vor dem Taktstrich stehen die kurzen Werte zuerst.
            if limit < end {
                parts.reverse();
            }
            for part in parts {
                let heads = self.put(Place { lane, slot: at }, part, pitches, None)?;
                for (&first, &second) in held.iter().zip(&heads) {
                    self.edit.tie(first, second, self.order)?;
                }
                held = heads;
                at += TickGrid::value(part.0, part.1)?;
            }
        }
        Ok(())
    }
}
fn rest() -> EventKind {
    EventKind::Rest(Rest {
        kind: RestKind::Normal,
    })
}
/// Zerlegt eine Dauer in möglichst wenige Werte. Pausen bleiben ohne Punkt.
fn split(mut ticks: usize, dots: bool) -> Result<Vec<(i8, bool)>> {
    let mut parts = Vec::new();
    while ticks > 0 {
        let part = (TickGrid::SHORTEST..=0)
            .rev()
            .flat_map(|n| [(n, true), (n, false)])
            .filter(|part| dots || !part.1)
            .find(|&(n, dot)| TickGrid::value(n, dot).is_ok_and(|size| size <= ticks))
            .ok_or("Dieser Rest liegt außerhalb des Rasters.")?;
        ticks -= TickGrid::value(part.0, part.1)?;
        parts.push(part);
    }
    Ok(parts)
}
fn run(
    session: &mut DocumentSession,
    names: (&'static str, &'static str, &'static str),
    build: impl FnOnce(&mut Work<'_>) -> Result<()>,
) -> Result<()> {
    let mut work = Work::new(session)?;
    build(&mut work)?;
    let command = work.edit.finish(names.0, names.1, names.2)?;
    if command.changes() {
        session.execute(Box::new(command))?;
    }
    Ok(())
}

/// Tonhöhe der Eingabe: ausdrücklich, wie zuvor im Takt oder nach Tonart.
fn entered(work: &Work<'_>, insert: &Insert, step: i8) -> Result<WrittenPitch> {
    let (bar, _) = work.grid.locate(insert.slot)?;
    let spans = work.spans(insert.lane, bar)?;
    let before = spans.iter().rev().filter(|s| s.0 < insert.slot);
    let previous = before
        .filter_map(|s| match &s.2.kind {
            EventKind::Chord { heads } => {
                let concert = work.concert(insert.lane, s.0);
                let same = |h: &&NoteHead| height(concert, h) == i32::from(step);
                heads.iter().find(same).map(|h| shown(concert, h))
            }
            EventKind::Rest(_) => None,
        })
        .map(|p| p.alteration().numerator() as i8)
        .next();
    let regular = key::alterations(work.score, bar).values()[step.rem_euclid(7) as usize];
    spell(step, insert.alter.or(previous).unwrap_or(regular))
}

pub(super) fn insert(session: &mut DocumentSession, insert: &Insert) -> Result<()> {
    let names = ("event.insert", "Ereignis einsetzen", "Insert event");
    run(session, names, |work| {
        let place = Place {
            lane: insert.lane,
            slot: insert.slot,
        };
        let concert = work.concert(place.lane, place.slot);
        let value = (insert.length, insert.dotted);
        let ticks = TickGrid::value(value.0, value.1)?;
        let written = match insert.pitch {
            // Eingegeben wird klingend, gespeichert wie geschrieben.
            Some(step) => Some(concert.store(entered(work, insert, step)?)?),
            None => None,
        };
        let Some(event) = work.at(place.lane, place.slot)? else {
            let pitches: Vec<_> = written.into_iter().collect();
            if !insert.triplet {
                return work.put_long(place, value, &pitches, Vec::new());
            }
            if insert.dotted {
                return Err("Eine Triole beginnt mit einem Wert ohne Punkt.".into());
            }
            return start_triplet(work, place, insert.length, 2 * ticks, &pitches);
        };
        match (&event.kind, written) {
            (EventKind::Rest(_), None) => {}
            (EventKind::Chord { .. }, None) => work.event_mut(place)?.kind = rest(),
            (EventKind::Rest(_), Some(written)) => {
                let head = work.head(place.lane, event.id(), written)?;
                work.event_mut(place)?.kind = EventKind::Chord { heads: vec![head] };
            }
            (EventKind::Chord { heads }, Some(written)) => {
                let step = super::written_height(concert.show(written)?);
                if let Some(old) = heads.iter().find(|h| height(concert, h) == step) {
                    if old.written != written {
                        return Err("Ändere das Vorzeichen in der Auswahl.".into());
                    }
                    return Ok(());
                }
                // Ein gebundener Akkord erhält den Ton in ganzer Länge.
                let chain = work.edit.chain(heads[0].id());
                let mut owners = Vec::new();
                work.change(place.lane, &chain, |e| owners.push(e.id()))?;
                let mut added = Vec::new();
                for owner in owners {
                    let head = work.head(place.lane, owner, written)?;
                    added.push(head.id());
                    let mut head = Some(head);
                    work.change(place.lane, &chain, |e| {
                        if e.id() == owner
                            && let EventKind::Chord { heads } = &mut e.kind
                        {
                            heads.extend(head.take());
                        }
                    })?;
                }
                for pair in added.windows(2) {
                    work.edit.tie(pair[0], pair[1], work.order)?;
                }
            }
        }
        Ok(())
    })
}

/// Setzt einen gespielten Akkord. Ein vorhandener Einsatz behält seine Dauer
/// und tauscht die Töne.
pub(super) fn enter(session: &mut DocumentSession, wanted: &Enter) -> Result<()> {
    use velin_notation::{EnharmonicPreference, respell, transpose_by_interval};
    let names = ("event.enter", "Akkord eingeben", "Enter chord");
    run(session, names, |work| {
        let place = Place {
            lane: wanted.lane,
            slot: wanted.slot,
        };
        let mut keys = wanted.midi.clone();
        keys.sort_unstable();
        keys.dedup();
        if keys.is_empty() || keys.len() > 16 {
            return Err("Spiele einen bis sechzehn Töne.".into());
        }
        let bar = work.grid.locate(place.slot)?.0;
        let key = key::alterations(work.score, bar);
        let prefer = match wanted.spelling.as_str() {
            "sharps" => EnharmonicPreference::Sharps,
            "flats" => EnharmonicPreference::Flats,
            _ => EnharmonicPreference::Key,
        };
        let instrument = work.score.instrument_at(place.lane.staff);
        let own = instrument.map_or(Transposition::IDENTITY, |i| i.transposition);
        let back = Transposition::new(-own.diatonic_steps(), -own.chromatic_semitones());
        let mut pitches: Vec<WrittenPitch> = Vec::with_capacity(keys.len());
        for midi in keys {
            const SHARP: [(i8, i8); 12] = [
                (0, 0),
                (0, 1),
                (1, 0),
                (1, 1),
                (2, 0),
                (3, 0),
                (3, 1),
                (4, 0),
                (4, 1),
                (5, 0),
                (5, 1),
                (6, 0),
            ];
            let height = i32::from(midi) - 60;
            let (step, alter) = SHARP[height.rem_euclid(12) as usize];
            let plain = spell(i8::try_from(7 * height.div_euclid(12))? + step, alter)?;
            let mut own = respell(plain, key, prefer)?;
            // Zwei Köpfe auf derselben Linie brauchen verschiedene Namen.
            let taken = pitches.last().map(|p| super::written_height(*p));
            if taken == Some(super::written_height(own)) {
                own = respelled(own)?;
            }
            pitches.push(own);
        }
        for pitch in &mut pitches {
            *pitch = transpose_by_interval(*pitch, back)?;
        }
        if let Some(event) = work.at(place.lane, place.slot)? {
            let id = event.id();
            let heads = pitches.iter().map(|p| work.head(place.lane, id, *p));
            let heads = heads.collect::<Result<Vec<_>>>()?;
            work.event_mut(place)?.kind = EventKind::Chord { heads };
            return Ok(());
        }
        let value = (wanted.length, wanted.dotted);
        if !wanted.triplet {
            return work.put_long(place, value, &pitches, Vec::new());
        }
        if wanted.dotted {
            return Err("Eine Triole beginnt mit einem Wert ohne Punkt.".into());
        }
        let ticks = TickGrid::value(value.0, false)?;
        start_triplet(work, place, value.0, 2 * ticks, &pitches)
    })
}

/// Schreibt klingende Akkorde über ganze Zeitspannen in eine freie Stimme.
pub(super) fn write_spans(
    session: &mut DocumentSession,
    lane: Lane,
    spans: &[(usize, usize, Vec<WrittenPitch>)],
) -> Result<()> {
    let names = ("chords.realize", "Akkorde ausschreiben", "Realize chords");
    run(session, names, |work| {
        let concert = ensemble::concert(work.score, lane.staff);
        for (slot, end, pitches) in spans {
            let own: std::result::Result<Vec<_>, _> =
                pitches.iter().map(|p| concert.store(*p)).collect();
            work.put_span(Place { lane, slot: *slot }, *end, None, &own?, Vec::new())
                .map_err(
                    |_| "In dieser Stimme stehen schon Noten. Wähle eine freie Zeile oder Stimme.",
                )?;
        }
        Ok(())
    })
}

/// Drei gleiche Werte, der erste mit den Tönen, der Rest als Pausen.
fn start_triplet(
    work: &mut Work<'_>,
    place: Place,
    length: i8,
    total: usize,
    pitches: &[WrittenPitch],
) -> Result<()> {
    let Place { lane, slot } = place;
    let end = slot + total;
    let bar = work.grid.locate(slot)?.0;
    if end > work.grid.bounds()[bar + 1] {
        return Err("Die Triole reicht über den Taktstrich hinaus.".into());
    }
    if !work.is_free(lane, slot, end, &[])? {
        return Err("Zu wenig Platz für eine Triole bis zum nächsten Einsatz.".into());
    }
    let group = triplet_at(work, place, end, length)?;
    for i in 0..3 {
        let place = Place {
            lane,
            slot: slot + i * total / 3,
        };
        let pitches = if i == 0 { pitches } else { &[] };
        work.put(place, (length, false), pitches, Some(group))?;
    }
    Ok(())
}
fn triplet_at(work: &mut Work<'_>, place: Place, end: usize, length: i8) -> Result<ObjectId> {
    TickGrid::value(length, false)?;
    let tuplet = Tuplet::new(
        id()?,
        work.line(place.lane)?.id(),
        place.lane.number()?,
        work.grid.anchor(place.slot)?,
        work.grid.anchor(end)?,
        TupletRatio::new(2, 3)?,
        NoteValue::new(length)?,
    );
    let id = tuplet.id();
    work.edit.tuplets.push(tuplet);
    Ok(id)
}

pub(super) fn triplet(session: &mut DocumentSession, place: Place) -> Result<()> {
    let names = ("tuplet.toggle", "Triole ändern", "Toggle triplet");
    run(session, names, |work| {
        let event = work.chosen(place)?;
        let (bar, _) = work.grid.locate(place.slot)?;
        if let Some(&group) = event.tuplet_ids.first() {
            // Zurück zu einem Einsatz über die ganze Dauer.
            let members: Vec<_> = work.spans(place.lane, bar)?;
            let members: Vec<_> = members
                .iter()
                .filter(|s| s.2.tuplet_ids.contains(&group))
                .collect();
            let mut notes = members
                .iter()
                .filter(|s| matches!(s.2.kind, EventKind::Chord { .. }));
            let keep = notes.next().unwrap_or(&members[0]).2.id();
            if notes.next().is_some() {
                return Err("Die Triole enthält mehrere Töne. Lösche sie zuerst.".into());
            }
            let (start, end) = (members[0].0, members[members.len() - 1].1);
            let value = split(end - start, true)?;
            let [value] = value[..] else {
                return Err("Diese Dauer braucht mehr als einen Notenwert.".into());
            };
            let offset = work.grid.locate(start)?.1;
            let events = work.edit.events_mut(place.lane, bar)?;
            events.retain(|e| e.id() == keep || !e.tuplet_ids.contains(&group));
            for event in events.iter_mut().filter(|e| e.id() == keep) {
                event.tuplet_ids.clear();
                event.offset = offset;
                event.base_value = NoteValue::new(value.0)?;
                event.dots = if value.1 { Dots::ONE } else { Dots::NONE };
            }
            return Ok(());
        }
        if event.dots != Dots::NONE {
            return Err("Wähle für eine Triole einen Wert ohne Punkt.".into());
        }
        let total = work.grid.duration(event)?;
        let length = event.base_value.exponent() - 1;
        let group = triplet_at(work, place, place.slot + total, length)?;
        let event = work.event_mut(place)?;
        event.base_value = NoteValue::new(length)?;
        event.tuplet_ids.push(group);
        for i in 1..3 {
            let place = Place {
                lane: place.lane,
                slot: place.slot + i * total / 3,
            };
            work.put(place, (length, false), &[], Some(group))?;
        }
        Ok(())
    })
}

pub(super) fn tie(session: &mut DocumentSession, tie: &Tie) -> Result<()> {
    let names = ("tie.toggle", "Haltebogen ändern", "Toggle tie");
    run(session, names, |work| {
        let lane = tie.lane;
        let heads_of = |event: &Event| match &event.kind {
            EventKind::Chord { heads } => heads.clone(),
            EventKind::Rest(_) => Vec::new(),
        };
        if tie.slot >= work.grid.end() {
            return Err("Ende des Stücks. Hänge zuerst Takte an.".into());
        }
        let here = work.at(lane, tie.slot)?;
        let chord = here.filter(|e| matches!(e.kind, EventKind::Chord { .. }));
        let Some(event) = chord else {
            // Am Cursor klingt der vorige Akkord weiter, auch in eine Pause.
            let bar = work.grid.locate(tie.slot.saturating_sub(1))?.0;
            let spans = work.spans(lane, bar)?;
            let before = spans.iter().find(|s| s.1 == tie.slot);
            let heads = before.map(|s| heads_of(s.2)).unwrap_or_default();
            if heads.is_empty() {
                return Err("Vor dieser Stelle steht kein Ton zum Binden.".into());
            }
            let place = Place {
                lane,
                slot: tie.slot,
            };
            let Some(pause) = here else {
                let pitches: Vec<_> = heads.iter().map(|h| h.written).collect();
                let held = heads.iter().map(NoteHead::id).collect();
                return work.put_long(place, (tie.length, tie.dotted), &pitches, held);
            };
            let mut copies = Vec::with_capacity(heads.len());
            for old in &heads {
                let copy = work.head(lane, pause.id(), old.written)?;
                work.edit.tie(old.id(), copy.id(), work.order)?;
                copies.push(copy);
            }
            work.event_mut(place)?.kind = EventKind::Chord { heads: copies };
            return Ok(());
        };
        let heads = heads_of(event);
        let next = tie.slot + work.grid.duration(event)?;
        let following = if next < work.grid.end() {
            work.at(lane, next)?.map(heads_of).unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut pairs = Vec::new();
        for head in &heads {
            for other in &following {
                if head.sounding.same_height(other.sounding)? {
                    pairs.push((head.id(), other.id()));
                }
            }
        }
        if pairs.is_empty() {
            return Err("Direkt dahinter steht kein gleicher Ton.".into());
        }
        let exists = |marks: &[Mark], pair: (ObjectId, ObjectId)| {
            let anchor = MarkAnchor::TwoHeads {
                first: pair.0,
                second: pair.1,
            };
            marks
                .iter()
                .any(|m| m.kind == MarkKind::Tie && m.anchor == anchor)
        };
        let missing: Vec<_> = pairs
            .iter()
            .filter(|&&p| !exists(&work.edit.marks, p))
            .copied()
            .collect();
        if missing.is_empty() {
            work.edit.marks.retain(|m| {
                !matches!(m.anchor, MarkAnchor::TwoHeads { first, second }
                    if m.kind == MarkKind::Tie && pairs.contains(&(first, second)))
            });
        }
        for (first, second) in missing {
            work.edit.tie(first, second, work.order)?;
        }
        Ok(())
    })
}

pub(super) fn resize(session: &mut DocumentSession, resize: &Resize) -> Result<()> {
    let names = ("event.set_value", "Notenwert ändern", "Change note value");
    run(session, names, |work| {
        let place = Place {
            lane: resize.lane,
            slot: resize.slot,
        };
        let event = work.chosen(place)?;
        let mut ticks = TickGrid::value(resize.length, resize.dotted)?;
        let bar = work.grid.locate(place.slot)?.0;
        let spans = work.spans(place.lane, bar)?;
        if let Some(&group) = event.tuplet_ids.first() {
            if !ticks.is_multiple_of(3) || ticks < 3 {
                return Err("Dieser Wert ist in einer Triole zu kurz.".into());
            }
            ticks = ticks / 3 * 2;
            let members = spans.iter().filter(|s| s.2.tuplet_ids.contains(&group));
            let end = members.clone().map(|s| s.1).max().unwrap_or(place.slot);
            let stop = place.slot + ticks;
            let mut free = place.slot + work.grid.duration(event)?;
            let mut gone = Vec::new();
            for span in members.filter(|s| s.0 > place.slot && s.0 < stop) {
                if !matches!(span.2.kind, EventKind::Rest(_)) {
                    return Err("Zu wenig Platz bis zum nächsten Ton der Triole.".into());
                }
                gone.push(span.2.id());
                free = free.max(span.1);
            }
            if stop > end {
                return Err("Der Wert reicht über die Triole hinaus.".into());
            }
            work.edit
                .events_mut(place.lane, bar)?
                .retain(|e| !gone.contains(&e.id()));
            // Freie Zeit in der Triole bleibt als Pause sichtbar.
            let mut at = stop;
            let mut parts = split((free - stop) / 2 * 3, false)?;
            parts.reverse();
            for part in parts {
                let slot = Place {
                    lane: place.lane,
                    slot: at,
                };
                work.put(slot, part, &[], Some(group))?;
                at += TickGrid::value(part.0, part.1)? / 3 * 2;
            }
        } else {
            let stop = place.slot + ticks;
            if stop > work.grid.bounds()[bar + 1]
                || !work.is_free(place.lane, place.slot, stop, &[event.id()])?
            {
                return Err("Zu wenig Platz bis zum nächsten Einsatz oder Taktstrich.".into());
            }
        }
        let event = work.event_mut(place)?;
        event.base_value = NoteValue::new(resize.length)?;
        event.dots = if resize.dotted { Dots::ONE } else { Dots::NONE };
        Ok(())
    })
}

/// Schreibweise einen Halbton weiter: möglichst leitereigen, sonst aufwärts
/// mit Kreuz und abwärts mit Be.
fn neighbour(pitch: WrittenPitch, down: bool, key: [i8; 7]) -> Result<WrittenPitch> {
    const HALF: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
    let sound = |height: i32, alter: i32| {
        12 * height.div_euclid(7) + HALF[height.rem_euclid(7) as usize] + alter
    };
    let now = super::written_height(pitch);
    let alter = pitch.alteration().numerator() as i32;
    let wanted = sound(now, alter) + if down { -1 } else { 1 };
    let near = (now - 2..=now + 2).map(|height| (height, wanted - sound(height, 0)));
    let best = near
        .filter(|n| n.1.abs() <= 1)
        .min_by_key(|&(height, alter)| {
            let own = i32::from(key[height.rem_euclid(7) as usize]);
            let against = alter == if down { 1 } else { -1 };
            // Leitereigen, dann ohne Zeichen, dann mit dem der Richtung.
            (alter != own, alter != 0, against, height.abs_diff(now))
        });
    let (height, alter) = best.ok_or("Ton außerhalb des Bereichs")?;
    spell(i8::try_from(height)?, i8::try_from(alter)?)
}
/// Andere Schreibweise desselben Klangs, möglichst mit einfachem Zeichen.
fn respelled(pitch: WrittenPitch) -> Result<WrittenPitch> {
    const HALF: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
    let natural = |height: i32| 12 * height.div_euclid(7) + HALF[height.rem_euclid(7) as usize];
    let now = super::written_height(pitch);
    let sound = natural(now) + pitch.alteration().numerator() as i32;
    let near = (now - 2..=now + 2).filter(|h| *h != now);
    let best = near
        .map(|height| (height, sound - natural(height)))
        .filter(|n| n.1.abs() <= 2)
        .min_by_key(|n| (n.1.abs(), n.1));
    let (height, alter) = best.ok_or("Dieser Ton hat keine andere Schreibweise.")?;
    spell(i8::try_from(height)?, i8::try_from(alter)?)
}
/// Verschiebt um einen Halbton oder schreibt denselben Klang anders.
pub(super) fn nudge(session: &mut DocumentSession, wanted: &Nudge, respell: bool) -> Result<()> {
    let names = if respell {
        ("note.respell", "Enharmonisch umschreiben", "Respell")
    } else {
        (
            "note.nudge",
            "Um einen Halbton verschieben",
            "Move by semitone",
        )
    };
    run(session, names, |work| {
        let last = wanted.last.max(wanted.slot);
        let mut moves: Vec<(Vec<ObjectId>, NoteHead)> = Vec::new();
        for bar in work.grid.locate(wanted.slot)?.0..=work.grid.locate(last)?.0 {
            let key = key::alterations(work.score, bar).values();
            for (at, _, event) in work.spans(wanted.lane, bar)? {
                let EventKind::Chord { heads } = &event.kind else {
                    continue;
                };
                if !(wanted.slot..=last).contains(&at) {
                    continue;
                }
                let concert = work.concert(wanted.lane, at);
                let near = wanted.pitch.and_then(|pitch| {
                    let far = |h: &&NoteHead| height(concert, h).abs_diff(i32::from(pitch));
                    heads.iter().min_by_key(far).map(NoteHead::id)
                });
                for head in heads.iter().filter(|h| near.is_none_or(|n| n == h.id())) {
                    if moves.iter().any(|m| m.0.contains(&head.id())) {
                        continue;
                    }
                    let next = if respell {
                        respelled(shown(concert, head))?
                    } else {
                        neighbour(shown(concert, head), wanted.down, key)?
                    };
                    // Eine Haltekette wandert immer als Ganzes.
                    let chain = work.edit.chain(head.id());
                    moves.push((
                        chain,
                        work.head(wanted.lane, event.id(), concert.store(next)?)?,
                    ));
                }
            }
        }
        if moves.is_empty() {
            return Err("Wähle zuerst eine Note.".into());
        }
        let all: Vec<_> = moves.iter().flat_map(|m| m.0.iter().copied()).collect();
        let mut double = false;
        work.change(wanted.lane, &all, |event| {
            let EventKind::Chord { heads } = &mut event.kind else {
                return;
            };
            for head in heads.iter_mut() {
                if let Some((_, new)) = moves.iter().find(|m| m.0.contains(&head.id())) {
                    head.written = new.written;
                    head.sounding = new.sounding;
                }
            }
            let sounds = |i: usize| heads[i].sounding.semitones();
            let place = |i: usize| super::written_height(heads[i].written);
            double |= (1..heads.len())
                .any(|i| (0..i).any(|j| sounds(i) == sounds(j) || place(i) == place(j)));
        })?;
        if double {
            return Err("Ton bereits im Akkord.".into());
        }
        Ok(())
    })
}
pub(super) fn repitch(session: &mut DocumentSession, shift: &Repitch) -> Result<()> {
    let names = ("note.set_pitch", "Tonhöhe ändern", "Change pitch");
    run(session, names, |work| {
        let place = Place {
            lane: shift.lane,
            slot: shift.slot,
        };
        let EventKind::Chord { heads } = &work.chosen(place)?.kind else {
            return Err("Pausen haben keine Tonhöhe.".into());
        };
        let concert = work.concert(place.lane, place.slot);
        let head = heads
            .iter()
            .min_by_key(|h| height(concert, h).abs_diff(i32::from(shift.pitch)))
            .ok_or("Kein Notenkopf")?;
        let new_height = height(concert, head) + i32::from(shift.delta);
        let bar = work.grid.locate(place.slot)?.0;
        let written = spell(
            i8::try_from(new_height)?,
            shift.alter.unwrap_or_else(|| {
                // Eine Stufe weiter bleibt der Ton in der Tonart.
                let key = key::alterations(work.score, bar).values();
                let at = |height: i32| key[height.rem_euclid(7) as usize];
                let sign = shown(concert, head).alteration().numerator() as i8;
                sign - at(height(concert, head)) + at(new_height)
            }),
        )?;
        let written = concert.store(written)?;
        // Eine Haltekette wandert immer als Ganzes.
        let chain = work.edit.chain(head.id());
        let changed = work.head(place.lane, head.chord_id, written)?;
        let mut double = false;
        work.change(place.lane, &chain, |event| {
            let EventKind::Chord { heads } = &mut event.kind else {
                return;
            };
            double |= heads
                .iter()
                .any(|h| !chain.contains(&h.id()) && height(concert, h) == new_height);
            for head in heads.iter_mut().filter(|h| chain.contains(&h.id())) {
                head.written = written;
                head.sounding = changed.sounding;
            }
        })?;
        if double {
            return Err("Ton bereits im Akkord.".into());
        }
        Ok(())
    })
}

/// Entfernt einen Kopf, macht den letzten zur Pause oder löscht die Pause.
/// Ohne Tonhöhe verschwindet der ganze Einsatz.
pub(super) fn erase(session: &mut DocumentSession, place: Place, pitch: Option<i8>) -> Result<()> {
    let names = ("event.delete", "Ereignis löschen", "Delete event");
    run(session, names, |work| {
        let event = work.chosen(place)?;
        let (bar, _) = work.grid.locate(place.slot)?;
        if let (EventKind::Chord { heads }, Some(pitch)) = (&event.kind, pitch) {
            let concert = work.concert(place.lane, place.slot);
            let single = heads.len() == 1;
            let head = heads
                .iter()
                .find(|h| single || height(concert, h) == i32::from(pitch))
                .ok_or("Kein Notenkopf")?;
            let chain = work.edit.chain(head.id());
            return work.change(place.lane, &chain, |event| {
                if let EventKind::Chord { heads } = &mut event.kind {
                    heads.retain(|h| !chain.contains(&h.id()));
                    if heads.is_empty() {
                        event.kind = rest();
                    }
                }
            });
        }
        let id = event.id();
        let group = event.tuplet_ids.first().copied();
        let events = work.edit.events_mut(place.lane, bar)?;
        let Some(group) = group else {
            events.retain(|e| e.id() != id);
            return Ok(());
        };
        let others = |e: &&mut Event| e.id() != id && e.tuplet_ids.contains(&group);
        if events
            .iter_mut()
            .filter(others)
            .any(|e| matches!(e.kind, EventKind::Chord { .. }))
        {
            if matches!(event.kind, EventKind::Rest(_)) {
                return Err("Pausen einer Triole bleiben, solange sie Töne enthält.".into());
            }
            work.event_mut(place)?.kind = rest();
        } else {
            events.retain(|e| !e.tuplet_ids.contains(&group));
        }
        Ok(())
    })
}

/// Löst Haltebögen über Taktstriche, hinter denen eine Lücke entsteht.
/// Liefert den Befehl und die Anzahl oder nichts, wenn keiner betroffen ist.
pub(super) fn release_ties(
    score: &Score,
    gap_after: impl Fn(usize) -> bool,
) -> Option<(velin_command::SetMarksCommand, usize)> {
    let mut bars = std::collections::HashMap::new();
    for staff in score.staves() {
        for (bar, measure) in staff.measures.iter().enumerate() {
            for event in measure.voices.voices.iter().flatten() {
                if let EventKind::Chord { heads } = &event.kind {
                    bars.extend(heads.iter().map(|head| (head.id(), bar)));
                }
            }
        }
    }
    let mut marks = score.marks.clone();
    marks.retain(|mark| match mark.anchor {
        MarkAnchor::TwoHeads { first, second } if mark.kind == MarkKind::Tie => {
            let (from, to) = (bars.get(&first), bars.get(&second));
            from == to || !from.is_some_and(|bar| gap_after(*bar))
        }
        _ => true,
    });
    let released = score.marks.len() - marks.len();
    let command = velin_command::SetMarksCommand::new(score.id(), marks);
    (released > 0).then_some((command, released))
}

#[cfg(test)]
mod tests {
    use super::super::Editor;
    use super::*;
    use serde_json::{Value, json};
    const E: usize = TickGrid::EIGHTH;

    fn ask(editor: &mut Editor, request: Value) -> Value {
        editor.request(request.to_string().as_bytes())
    }
    fn ok(editor: &mut Editor, request: Value) -> Value {
        let reply = ask(editor, request);
        assert!(reply["error"].is_null(), "{reply}");
        reply
    }
    fn put(editor: &mut Editor, slot: usize, pitch: i64, length: i8, more: Value) -> Value {
        let mut request =
            json!({"op":"insert","staff":0,"slot":slot,"pitch":pitch,"length":length});
        for (key, value) in more.as_object().into_iter().flatten() {
            request[key] = value.clone();
        }
        ok(editor, request)
    }
    /// Beginn und Dauer aller Einsätze der rechten Hand.
    fn rhythm(view: &Value) -> Vec<(u64, u64)> {
        let events = view["events"].as_array().unwrap();
        let number = |v: &Value| v.as_u64().unwrap();
        events
            .iter()
            .map(|e| (number(&e["slot"]), number(&e["ticks"])))
            .collect()
    }
    /// Anschlag, Ende in Frames und Tonhöhe.
    fn sound(editor: &Editor) -> Vec<(u64, u64, u8)> {
        let score = &editor.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        line.notes
            .iter()
            .map(|n| (n.start, n.end, n.midi))
            .collect()
    }
    fn round_trip(editor: &mut Editor) {
        let before = ok(editor, json!({"op":"state"}));
        let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
        ok(editor, json!({"op":"save","path":path}));
        ok(editor, json!({"op":"new"}));
        let after = ok(editor, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        for key in ["events", "plans", "bars"] {
            assert_eq!(after[key], before[key]);
        }
    }

    #[test]
    fn short_values_are_exact_in_time_sound_and_file() {
        let mut e = Editor::new().unwrap();
        // Punktierte Achtel, Sechzehntel, Zweiunddreißigstel, Vierundsechzigstel.
        put(&mut e, 0, 0, -3, json!({"dotted":true}));
        put(&mut e, 36, 1, -4, Value::Null);
        put(&mut e, 48, 2, -5, Value::Null);
        let view = put(&mut e, 54, 3, -6, Value::Null);
        assert_eq!(rhythm(&view), [(0, 36), (36, 12), (48, 6), (54, 3)]);
        assert_eq!(
            sound(&e),
            [
                (0, 16560, 60),
                (18000, 23520, 62),
                (24000, 26760, 64),
                (27000, 28380, 65)
            ]
        );
        let short = json!({"op":"insert","staff":0,"slot":60,"pitch":1,"length":-6,"dotted":true});
        assert!(ask(&mut e, short)["error"].is_string());
        round_trip(&mut e);
    }

    /// Ein Wert über den Taktstrich wird geteilt, gebunden und erklingt einmal.
    #[test]
    fn long_values_cross_the_barline_as_one_sound() {
        let mut e = Editor::new().unwrap();
        let empty = ok(&mut e, json!({"op":"state"}));
        let view = put(&mut e, 7 * E, 0, -1, json!({"dotted":true}));
        assert_eq!(rhythm(&view), [(168, 24), (192, 120 - 24), (288, 24)]);
        assert_eq!(view["events"][0]["tied"], true);
        assert_eq!(view["events"][2]["held"], true);
        assert_eq!(sound(&e), [(84000, 155040, 60)]);
        // Tonhöhe, weitere Töne und Löschen gelten für die ganze Kette.
        let view = ok(
            &mut e,
            json!({"op":"move","staff":0,"slot":192,"pitch":0,"delta":1}),
        );
        for i in 0..3 {
            assert_eq!(view["events"][i]["pitches"], json!([1]));
        }
        put(&mut e, 192, 3, -2, Value::Null);
        assert_eq!(sound(&e), [(84000, 155040, 62), (84000, 155040, 65)]);
        ok(&mut e, json!({"op":"erase","staff":0,"slot":288,"pitch":1}));
        assert_eq!(sound(&e), [(84000, 155040, 65)]);
        // Kürzen löst nur die betroffene Bindung.
        ok(
            &mut e,
            json!({"op":"resize","staff":0,"slot":168,"length":-4}),
        );
        assert_eq!(sound(&e), [(84000, 89520, 65), (96000, 155040, 65)]);
        let last = ok(&mut e, json!({"op":"state"}));
        for _ in 0..5 {
            ok(&mut e, json!({"op":"undo"}));
        }
        let blank = ok(&mut e, json!({"op":"state"}));
        assert_eq!(blank["events"], empty["events"]);
        assert!(e.session.document().scores[0].marks.is_empty());
        for _ in 0..5 {
            ok(&mut e, json!({"op":"redo"}));
        }
        assert_eq!(ok(&mut e, json!({"op":"state"}))["events"], last["events"]);
        round_trip(&mut e);
    }

    /// MS-140: zwei gleich hohe Viertel, ein Anschlag über eine Halbe.
    #[test]
    fn ties_toggle_and_extend_at_the_cursor() {
        let mut e = Editor::new().unwrap();
        put(&mut e, 0, 0, -2, Value::Null);
        put(&mut e, 48, 0, -2, Value::Null);
        put(&mut e, 96, 1, -2, Value::Null);
        let tie = |slot: usize| json!({"op":"tie","staff":0,"slot":slot,"length":-2});
        ok(&mut e, tie(0));
        assert_eq!(sound(&e), [(0, 46080, 60), (48000, 70080, 62)]);
        ok(&mut e, tie(0));
        assert_eq!(sound(&e).len(), 3);
        assert!(ask(&mut e, tie(48))["error"].is_string());
        assert!(ask(&mut e, tie(168))["error"].is_string());
        // Hinter dem letzten Ton hängt derselbe Ton gebunden an.
        let view = ok(&mut e, tie(144));
        assert_eq!(rhythm(&view)[3], (144, 48));
        assert_eq!(sound(&e)[2], (48000, 94080, 62));
        // Transponieren verlangt weiterhin die ganze Kette.
        let part = json!({"op":"transpose","staff":0,"slot":96,"last":96,"number":2,
            "quality":"major","preview":true});
        assert!(ask(&mut e, part)["problem"]["cause"].is_string());
    }

    /// MS-104: drei Achtel im Verhältnis 3 zu 2 belegen ein Viertel.
    #[test]
    fn triplets_fill_a_quarter_exactly() {
        let mut e = Editor::new().unwrap();
        let view = put(&mut e, 0, 0, -3, json!({"triplet":true}));
        assert_eq!(rhythm(&view), [(0, 16), (16, 16), (32, 16)]);
        put(&mut e, 16, 1, -3, Value::Null);
        put(&mut e, 32, 2, -3, Value::Null);
        assert_eq!(
            sound(&e),
            [(0, 7360, 60), (8000, 15360, 62), (16000, 23360, 64)]
        );
        let score = &e.session.document().scores[0];
        let event = &score.instruments[0].staves[0].measures[0].voices.voices[0][1];
        let twelfth = velin_time::Rational64::new(1, 12).unwrap();
        assert_eq!(score.event_duration(event).unwrap(), twelfth);
        round_trip(&mut e);

        // Kopieren und Verschieben erhalten die Gruppe, nie nur einen Teil.
        ok(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":32}));
        assert!(
            ask(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":16}))["error"].is_string()
        );
        let view = ok(&mut e, json!({"op":"paste","staff":0,"slot":48,"scale":0}));
        assert_eq!(rhythm(&view)[3..], [(48, 16), (64, 16), (80, 16)]);
        let view = ok(&mut e, json!({"op":"paste","staff":0,"slot":96,"scale":-1}));
        assert_eq!(rhythm(&view)[6..], [(96, 8), (104, 8), (112, 8)]);
        let view = ok(
            &mut e,
            json!({"op":"shift","staff":0,"slot":96,"last":112,"target":192}),
        );
        assert_eq!(rhythm(&view)[6..], [(192, 8), (200, 8), (208, 8)]);
        assert_eq!(e.session.document().scores[0].tuplets.len(), 3);
        ok(&mut e, json!({"op":"cut","staff":0,"slot":192,"last":208}));
        assert_eq!(e.session.document().scores[0].tuplets.len(), 2);
        round_trip(&mut e);
    }

    #[test]
    fn values_inside_a_triplet_keep_its_length() {
        let mut e = Editor::new().unwrap();
        put(&mut e, 0, 0, -2, Value::Null);
        let toggle = json!({"op":"triplet","staff":0,"slot":0});
        let view = ok(&mut e, toggle.clone());
        assert_eq!(rhythm(&view), [(0, 16), (16, 16), (32, 16)]);
        // Triolenviertel verschluckt eine Pause, der Rest bleibt stehen.
        let resize = |length: i8| json!({"op":"resize","staff":0,"slot":0,"length":length});
        let view = ok(&mut e, resize(-2));
        assert_eq!(rhythm(&view), [(0, 32), (32, 16)]);
        let view = ok(&mut e, resize(-4));
        assert_eq!(rhythm(&view), [(0, 8), (8, 8), (16, 16), (32, 16)]);
        assert!(ask(&mut e, resize(-1))["error"].is_string());
        put(&mut e, 32, 4, -3, Value::Null);
        assert!(ask(&mut e, resize(-1))["error"].is_string());
        assert!(ask(&mut e, toggle.clone())["error"].is_string());
        // Ein Haltebogen füllt eine Pause der Triole.
        let tie = |slot: usize| json!({"op":"tie","staff":0,"slot":slot,"length":-3});
        ok(&mut e, tie(8));
        ok(&mut e, tie(16));
        assert_eq!(sound(&e), [(0, 15360, 60), (16000, 23360, 67)]);
        ok(&mut e, json!({"op":"undo"}));
        ok(&mut e, json!({"op":"undo"}));
        let rest = json!({"op":"erase","staff":0,"slot":16,"pitch":0});
        assert!(ask(&mut e, rest)["error"].is_string());
        ok(&mut e, json!({"op":"erase","staff":0,"slot":32,"pitch":4}));
        let view = ok(&mut e, toggle);
        assert_eq!(rhythm(&view), [(0, 48)]);
        assert!(e.session.document().scores[0].tuplets.is_empty());
        // Über den Taktstrich beginnt keine Triole.
        let late = json!({"op":"insert","staff":0,"slot":168,"pitch":0,"length":-3,"triplet":true});
        assert!(ask(&mut e, late)["error"].is_string());
    }

    #[test]
    fn a_dense_full_length_piece_stays_editable() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":256,"meter":"4/4","title":"Dicht"}),
        );
        for i in 0..16 {
            put(&mut e, i * 12, i as i64 % 7, -4, Value::Null);
        }
        for bar in [1, 2, 4, 8, 16, 32, 64, 128] {
            let last = bar * 192 - 12;
            ok(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":last}));
            ok(&mut e, json!({"op":"paste","staff":0,"slot":bar * 192}));
        }
        let view = put(&mut e, 0, 4, -4, Value::Null);
        assert_eq!(view["events"].as_array().unwrap().len(), 4096);
        let bars = view["bars"].as_array().unwrap();
        let rows = bars[255]["row"].as_u64().unwrap();
        assert!(rows >= 64, "{rows}");
        assert_eq!(sound(&e).len(), 4097);
    }

    /// Was Takte auseinanderzieht oder nur eine Seite versetzt, darf nie an
    /// einem Haltebogen über den Taktstrich scheitern.
    #[test]
    fn structural_changes_release_ties_at_the_barline() {
        let tied = |s: &Value| {
            let events = s["events"].as_array().unwrap();
            events.iter().filter(|e| e["tied"] == true).count()
        };
        for (command, left) in [
            (json!({"op":"extend","after":0,"count":2}), 0),
            (json!({"op":"extend","after":1,"count":1}), 1),
            (json!({"op":"meter","first":0,"last":0,"text":"5/4"}), 0),
            (json!({"op":"meter","first":1,"last":1,"text":"5/4"}), 1),
            (
                json!({"op":"key","first":0,"last":0,"text":"D-Dur","notes":"keep"}),
                1,
            ),
            (
                json!({"op":"key","first":0,"last":3,"text":"D-Dur","notes":"near"}),
                1,
            ),
        ] {
            let mut e = Editor::new().unwrap();
            put(&mut e, 144, 0, -1, Value::Null);
            let before = ok(&mut e, json!({"op":"state"}));
            assert_eq!(tied(&before), 1);
            let after = ok(&mut e, command.clone());
            assert_eq!(tied(&after), left, "{command}");
            let undone = ok(&mut e, json!({"op":"undo"}));
            assert_eq!(undone["events"], before["events"], "{command}");
        }
    }

    fn voice(state: &Value, voice: u64) -> Vec<Value> {
        let events = state["events"].as_array().unwrap();
        events
            .iter()
            .filter(|e| e["voice"] == voice)
            .cloned()
            .collect()
    }
    /// MS-043: Vier Stimmen mit je einer Ganzen verdrängen einander nicht.
    #[test]
    fn four_voices_share_a_bar() {
        let mut e = Editor::new().unwrap();
        for (voice, pitch) in [(0, 9), (1, 2), (2, 7), (3, 4)] {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"voice":voice,"slot":0,"pitch":pitch,"length":0}),
            );
        }
        let state = ok(&mut e, json!({"op":"state"}));
        assert_eq!(state["events"].as_array().unwrap().len(), 4);
        for (number, pitch) in [(0, 9), (1, 2), (2, 7), (3, 4)] {
            assert_eq!(voice(&state, number)[0]["pitches"], json!([pitch]));
        }
        let score = &e.session.document().scores[0];
        let timeline = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        assert_eq!(timeline.notes.len(), 4);
        // Nur die gewählte Stimme wird geändert.
        let after = ok(
            &mut e,
            json!({"op":"erase","staff":0,"voice":2,"slot":0,"pitch":7}),
        );
        assert_eq!(voice(&after, 2)[0]["pitches"], json!([]));
        assert_eq!(voice(&after, 0), voice(&state, 0));
        let bad = json!({"op":"insert","staff":0,"voice":4,"slot":0,"pitch":0,"length":0});
        let reply = e.request(bad.to_string().as_bytes());
        assert!(reply["error"].as_str().unwrap().contains("Stimmen 1 bis 4"));
        assert_eq!(ok(&mut e, json!({"op":"state"}))["events"], after["events"]);
    }
    /// MS-044: Noten wechseln die Stimme an derselben Stelle, auch Triolen
    /// und Haltebögen, und bleiben dieselben Objekte.
    #[test]
    fn notes_change_their_voice_in_place() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":0,"pitch":2,"length":-3,"triplet":true}),
        );
        put(&mut e, 48, 4, -2, Value::Null);
        ok(&mut e, json!({"op":"tie","staff":0,"slot":96,"length":-2}));
        let before = ok(&mut e, json!({"op":"state"}));
        let into = json!({"op":"shift","staff":0,"slot":0,"last":96,"into":1});
        let after = ok(&mut e, into);
        assert_eq!(after["selection"]["voice"], 1);
        assert!(voice(&after, 0).is_empty());
        for (old, new) in voice(&before, 0).iter().zip(voice(&after, 1)) {
            for key in ["slot", "ticks", "pitches", "tied", "held", "triplet"] {
                assert_eq!(old[key], new[key], "{key}");
            }
        }
        // Belegte Zeit in der Zielstimme bleibt geschützt.
        put(&mut e, 48, 7, -2, Value::Null);
        let clash = json!({"op":"shift","staff":0,"voice":1,"slot":48,"last":96,"into":0});
        let reply = e.request(clash.to_string().as_bytes());
        assert!(reply["error"].as_str().unwrap().contains("belegt"));
        // Die Zwischenablage setzt in jede Stimme ein.
        ok(
            &mut e,
            json!({"op":"copy","staff":0,"voice":1,"slot":0,"last":96}),
        );
        let pasted = ok(&mut e, json!({"op":"paste","staff":1,"voice":3,"slot":192}));
        assert_eq!(voice(&pasted, 3).len(), 5);
        let path = std::env::temp_dir().join(format!("velin-voices-{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        let opened = ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!(opened["events"], pasted["events"]);
    }
    /// MS-045: Stimmen 1 und 3 über zwei Takte tauschen.
    #[test]
    fn swapping_voices_leaves_the_others_alone() {
        let mut e = Editor::new().unwrap();
        for bar in 0..4 {
            for voice in 0..4 {
                ok(
                    &mut e,
                    json!({"op":"insert","staff":0,"voice":voice,"slot":192 * bar,
                        "pitch":2 * voice,"length":-(voice as i64)}),
                );
            }
        }
        let before = ok(&mut e, json!({"op":"state"}));
        let swap = json!({"op":"swap","staff":0,"first":1,"last":2,"voices":[0, 2]});
        let after = ok(&mut e, swap.clone());
        assert_eq!(voice(&after, 1), voice(&before, 1));
        assert_eq!(voice(&after, 3), voice(&before, 3));
        let pitch = |s: &Value, v, bar: usize| voice(s, v)[bar]["pitches"][0].clone();
        for (bar, (first, third)) in [(0, 4), (4, 0), (4, 0), (0, 4)].into_iter().enumerate() {
            assert_eq!(pitch(&after, 0, bar), first);
            assert_eq!(pitch(&after, 2, bar), third);
        }
        ok(&mut e, swap);
        let undone = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(undone["events"], after["events"]);
        let same = json!({"op":"swap","staff":0,"first":0,"last":0,"voices":[1, 1]});
        assert!(!e.request(same.to_string().as_bytes())["error"].is_null());
    }
    #[test]
    fn played_keys_follow_the_key_and_the_instrument() {
        let mut e = Editor::new().unwrap();
        let look = |view: &Value, i: usize| {
            let own = &view["events"][i];
            (own["pitches"].clone(), own["alterations"].clone())
        };
        let enter = |slot: usize, midi: Value, spelling: &str| json!({"op":"enter","staff":0,"slot":slot,"length":-2,"midi":midi,"spelling":spelling});
        // REQ-B02-02: Cis in C-Dur, Des in As-Dur und nach Wunsch.
        ok(&mut e, enter(0, json!([61, 64, 67]), ""));
        ok(&mut e, enter(48, json!([61]), "flats"));
        let view = ok(&mut e, enter(96, json!([60, 61]), ""));
        assert_eq!(look(&view, 0), (json!([0, 2, 4]), json!([1, 0, 0])));
        assert_eq!(look(&view, 1), (json!([1]), json!([-1])));
        assert_eq!(look(&view, 2), (json!([0, 1]), json!([0, -1])));
        ok(
            &mut e,
            json!({"op":"key","first":0,"last":3,"text":"As-Dur","notes":"keep"}),
        );
        // Ein vorhandener Einsatz tauscht seine Töne und behält die Dauer.
        let view = ok(&mut e, enter(0, json!([61]), ""));
        assert_eq!(look(&view, 0), (json!([1]), json!([-1])));
        assert_eq!(view["events"][0]["ticks"], 48);
        // Die B-Klarinette klingt wie gespielt.
        ok(
            &mut e,
            json!({"op":"create","count":2,"meter":"4/4","title":"x","ensemble":["bb-clarinet"]}),
        );
        ok(&mut e, enter(0, json!([58, 65]), ""));
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        let tones: Vec<_> = line.notes.iter().map(|n| n.midi).collect();
        assert_eq!(tones, [58, 65]);
    }
}

#[cfg(test)]
mod nudge_tests {
    use super::super::*;

    fn ask(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn sounds(e: &Editor) -> Vec<Vec<i64>> {
        let staff = e.session.document().scores[0].staff_at(0).unwrap();
        let events = staff.measures.iter().flat_map(|m| &m.voices.voices[0]);
        let chords = events.filter_map(|event| match &event.kind {
            EventKind::Chord { heads } => Some(heads),
            EventKind::Rest(_) => None,
        });
        chords
            .map(|c| {
                let mut own: Vec<_> = c
                    .iter()
                    .map(|h| h.sounding.semitones().numerator())
                    .collect();
                own.sort_unstable();
                own
            })
            .collect()
    }
    /// Zwölf Halbtöne ergeben eine Oktave, jeder Schritt klingt einen weiter.
    #[test]
    fn twelve_steps_are_an_octave_in_every_key() {
        for key in ["c-dur", "a-dur", "des-dur", "fis-moll"] {
            let mut e = Editor::new().unwrap();
            ask(
                &mut e,
                json!({"op":"key","first":0,"last":15,"text":key,"notes":"keep"}),
            );
            ask(
                &mut e,
                json!({"op":"insert","staff":0,"slot":0,"pitch":4,"length":-2,"alter":0}),
            );
            for down in [false, true] {
                let start = sounds(&e)[0][0];
                for i in 1..=12 {
                    ask(&mut e, json!({"op":"nudge","staff":0,"slot":0,"down":down}));
                    let step = if down { -i } else { i };
                    assert_eq!(sounds(&e), [[start + step]], "{key}");
                }
            }
            for _ in 0..24 {
                ask(&mut e, json!({"op":"undo"}));
            }
            assert_eq!(sounds(&e), [[67]]);
        }
    }
    /// Ein Kopf wandert allein, ein Bereich ganz, Halteketten zusammen.
    #[test]
    fn single_heads_ranges_and_ties() {
        let mut e = Editor::new().unwrap();
        for (slot, pitch, length) in [(0, 0, -2), (0, 2, -2), (48, 4, -2), (144, 7, -1)] {
            ask(
                &mut e,
                json!({"op":"insert","staff":0,"slot":slot,"pitch":pitch,"length":length,"alter":0}),
            );
        }
        ask(
            &mut e,
            json!({"op":"nudge","staff":0,"slot":0,"pitch":2,"down":false}),
        );
        assert_eq!(sounds(&e), [vec![60, 65], vec![67], vec![72], vec![72]]);
        ask(
            &mut e,
            json!({"op":"nudge","staff":0,"slot":0,"last":144,"down":true}),
        );
        assert_eq!(sounds(&e), [vec![59, 64], vec![66], vec![71], vec![71]]);
        let bad = json!({"op":"nudge","staff":0,"slot":96,"down":true}).to_string();
        assert!(e.request(bad.as_bytes()).get("error").is_some());
    }
}
