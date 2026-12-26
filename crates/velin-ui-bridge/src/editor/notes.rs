//! Noteneingabe und Änderung einzelner Einsätze einer Stimme.
//! Haltebögen und Triolen folgen jeder Änderung im selben Undo-Schritt.
use super::{Result, ensemble, height, id, key, shown, spell};
use serde::Deserialize;
use std::collections::HashMap;
use velin_command::{DocumentSession, VoiceEdit};
use velin_model::*;
use velin_notation::Concert;

/// Punkte als Zahl oder als Ja und Nein für einen einzelnen.
pub(super) fn dots<'de, D: serde::Deserializer<'de>>(from: D) -> std::result::Result<u8, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Wish {
        One(bool),
        Many(u8),
    }
    Ok(match Wish::deserialize(from)? {
        Wish::One(own) => own.into(),
        Wish::Many(own) => own,
    })
}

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
    #[serde(default, deserialize_with = "dots")]
    pub dotted: u8,
    /// Beginnt an einer freien Stelle eine Triole aus diesem Wert.
    #[serde(default)]
    pub triplet: bool,
    /// Andere Teilung statt der Triole.
    pub tuplet: Option<Shape>,
    /// Gemeinter Schlag, wo mehrere auf derselben Höhe liegen.
    pub stroke: Option<ObjectId>,
    /// Schiebt das Folgende weiter, statt freien Platz zu verlangen.
    #[serde(default)]
    pub push: bool,
}
#[derive(Clone, Copy, Deserialize)]
pub(super) struct Resize {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    pub length: i8,
    #[serde(default, deserialize_with = "dots")]
    pub dotted: u8,
    /// Gemeint ist eine Pause. Füllt sie nur eine Lücke, entsteht sie dabei.
    #[serde(default)]
    pub rest: bool,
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
    /// Sein Platz im Akkord, wenn dort mehrere auf dieser Höhe stehen.
    pub head: Option<usize>,
    #[serde(default)]
    pub down: bool,
    /// Um so viele Stufen der Tonart statt um einen Halbton.
    #[serde(default)]
    pub steps: i8,
    /// Löst einen gehaltenen Ton aus seiner Bindung und bewegt nur ihn.
    #[serde(default)]
    pub alone: bool,
    /// Beim Umschreiben nur Töne mit dem anderen Vorzeichen.
    pub flats: Option<bool>,
}
#[derive(Clone, Deserialize)]
pub(super) struct Enter {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    pub length: i8,
    #[serde(default, deserialize_with = "dots")]
    pub dotted: u8,
    #[serde(default)]
    pub triplet: bool,
    pub tuplet: Option<Shape>,
    /// Klingende Tasten, C4 ist 60.
    #[serde(default)]
    pub midi: Vec<u8>,
    /// Alternativ klingende Höhen, jede mit Vorzeichen oder nach Tonart.
    #[serde(default)]
    pub pitches: Vec<(i8, Option<i8>)>,
    /// „sharps“ oder „flats“, sonst nach der Tonart.
    #[serde(default)]
    pub spelling: String,
    /// Schiebt das Folgende weiter, statt freien Platz zu verlangen.
    #[serde(default)]
    pub push: bool,
}
#[derive(Clone, Copy, Deserialize)]
pub(super) struct Tie {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    /// Wert der angehängten Note, wenn der Cursor hinter einem Akkord steht.
    pub length: i8,
    #[serde(default, deserialize_with = "dots")]
    pub dotted: u8,
}

/// So viele Werte in der Zeit von so vielen.
pub(super) type Shape = (u8, u8);
const TRIPLET: Shape = (3, 2);
/// Teilt einen Einsatz oder fasst seine Gruppe wieder zusammen.
#[derive(Clone, Copy, Deserialize)]
pub(super) struct Divide {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    pub tuplet: Option<Shape>,
    /// Teilt nur diesen Wert, auch wenn er schon in einer Gruppe steht.
    #[serde(default)]
    pub nest: bool,
}
/// Zahl und Klammer einer Gruppe.
#[derive(Clone, Deserialize)]
pub(super) struct Number {
    #[serde(flatten)]
    pub lane: Lane,
    pub slot: usize,
    pub number: Option<TupletNumberFormat>,
    pub bracket: Option<bool>,
    /// „above“, „below“ oder „auto“.
    pub side: Option<String>,
}
fn named((actual, _): Shape) -> &'static str {
    match actual {
        2 => "Duole",
        3 => "Triole",
        4 => "Quartole",
        5 => "Quintole",
        6 => "Sextole",
        7 => "Septole",
        8 => "Oktole",
        9 => "Nonole",
        _ => "Gruppe",
    }
}
/// Geschriebene Länge als klingende Länge innerhalb der Gruppe.
fn shrink(ticks: usize, (actual, normal): Shape) -> Result<usize> {
    let scaled = ticks * usize::from(normal);
    if actual < 2 || normal == 0 || actual == normal || !scaled.is_multiple_of(actual.into()) {
        return Err("Möglich sind Teilungen durch 2, 3, 5, 7 und 9 bis zu kurzen Werten.".into());
    }
    Ok(scaled / usize::from(actual))
}
pub(super) fn shape_of(score: &Score, group: ObjectId) -> Option<Shape> {
    let own = score.tuplets.iter().find(|t| t.id() == group)?;
    Some((own.ratio.actual(), own.ratio.normal()))
}

/// Köpfe mit abgehendem und ankommendem Haltebogen.
pub(super) struct Ties(Bound, Bound);
/// Kennung und Seite des Bogens zu jedem Kopf.
type Bound = HashMap<ObjectId, (ObjectId, Option<bool>)>;
impl Ties {
    pub(super) fn new(score: &Score) -> Self {
        let ties = score.marks.iter().filter_map(|m| match m.anchor {
            MarkAnchor::TwoHeads { first, second } if m.kind == MarkKind::Tie => {
                let own = (m.id(), super::signs::side_of(m));
                Some(((first, own), (second, own)))
            }
            _ => None,
        });
        let (left, right) = ties.unzip();
        Self(left, right)
    }
    pub(super) fn leaves(&self, head: ObjectId) -> bool {
        self.0.contains_key(&head)
    }
    pub(super) fn reaches(&self, head: ObjectId) -> bool {
        self.1.contains_key(&head)
    }
    /// Bogen, der hier beginnt oder ankommt, mit seiner Seite.
    pub(super) fn at(&self, head: ObjectId, leaving: bool) -> Option<(ObjectId, Option<bool>)> {
        let list = if leaving { &self.0 } else { &self.1 };
        list.get(&head).copied()
    }
}

/// Arbeitsstand einer Änderung mit Raster und Erstellungsreihenfolge.
pub(super) struct Work<'a> {
    pub score: &'a Score,
    pub grid: TickGrid<'a>,
    pub edit: VoiceEdit<'a>,
    pub order: u64,
    octaves: super::spans::Octaves,
    /// Gemeinte Schläge, wo ein Set mehrere auf derselben Höhe hat.
    pub wanted: Vec<ObjectId>,
    /// Einsätze, die dieser Schritt schon von ihrer Stelle genommen hat.
    pub gone: Vec<ObjectId>,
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
            wanted: Vec::new(),
            gone: Vec::new(),
            order: session
                .revision()
                .get()
                .checked_add(1)
                .ok_or("Revision zu groß")?,
        })
    }
    pub fn line(&self, lane: Lane) -> Result<&'a Staff> {
        let line = self.score.staff_at(lane.staff);
        Ok(line.ok_or("Diese Notenzeile gibt es nicht.")?)
    }
    /// Anzeige an einer Stelle samt Oktavlinie.
    pub fn concert(&self, lane: Lane, slot: usize) -> Concert {
        let octaves = self.octaves.at(lane.staff, slot);
        let bar = self.grid.locate(slot).map_or(0, |l| l.0);
        ensemble::concert(self.score, lane.staff, bar).lifted(octaves)
    }
    /// Unveränderter Einsatz an einer Stelle.
    pub fn at(&self, lane: Lane, slot: usize) -> Result<Option<&'a Event>> {
        let (bar, offset) = self.grid.locate(slot)?;
        let mut events = lane.at(self.line(lane)?, bar)?.iter();
        Ok(events.find(|e| e.offset == offset && !self.gone.contains(&e.id())))
    }
    fn chosen(&self, place: Place) -> Result<&'a Event> {
        Ok(self
            .at(place.lane, place.slot)?
            .ok_or("Kein Einsatz gewählt")?)
    }
    /// Beginn und Ende aller Einsätze ab einem Takt, in Zeitfolge.
    pub fn spans(&self, lane: Lane, bar: usize) -> Result<Vec<(usize, usize, &'a Event)>> {
        let mut spans = Vec::new();
        for event in lane.at(self.line(lane)?, bar)? {
            let start = self.grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
            spans.push((start, start + self.grid.duration(event)?, event));
        }
        spans.sort_by_key(|s| s.0);
        Ok(spans)
    }
    /// Prüft einen Zeitraum auf fremde Einsätze.
    pub fn is_free(&self, lane: Lane, from: usize, to: usize, own: &[ObjectId]) -> Result<bool> {
        if to > self.grid.end() {
            return Err("Zu wenig Platz am Ende. Hänge zuerst Takte an.".into());
        }
        for bar in self.grid.locate(from)?.0..=self.grid.locate(to - 1)?.0 {
            for (start, end, event) in self.spans(lane, bar)? {
                let away = own.contains(&event.id()) || self.gone.contains(&event.id());
                if start < to && from < end && !away {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }
    /// Ändert jeden Einsatz, der einen der Köpfe trägt.
    pub fn change(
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
    /// Geschriebene Höhen, die an einer anderen Stelle gleich klingen.
    pub fn carried(
        &self,
        lane: Lane,
        (from, to): (usize, usize),
        written: &[WrittenPitch],
    ) -> Result<Vec<WrittenPitch>> {
        let of = |slot| -> Result<Transposition> {
            let bar = self.grid.locate(slot)?.0;
            Ok(self.score.transposition_at(lane.staff, bar))
        };
        let (from, to) = (of(from)?, of(to)?);
        let own = written
            .iter()
            .map(|w| velin_notation::rewrite(*w, from, to));
        Ok(own.collect::<std::result::Result<_, _>>()?)
    }
    pub fn event_mut(&mut self, place: Place) -> Result<&mut Event> {
        let (bar, offset) = self.grid.locate(place.slot)?;
        let events = self.edit.events_mut(place.lane, bar)?;
        Ok(events
            .iter_mut()
            .find(|e| e.offset == offset)
            .ok_or("Kein Einsatz gewählt")?)
    }
    /// Setzt einen neuen Einsatz ohne Prüfung des Platzes.
    pub fn put(
        &mut self,
        place: Place,
        value: (i8, u8),
        pitches: &[WrittenPitch],
        tuplet: Option<ObjectId>,
    ) -> Result<Vec<ObjectId>> {
        let line = self.line(place.lane)?;
        let (bar, offset) = self.grid.locate(place.slot)?;
        let event_id = id()?;
        let mut heads = Vec::with_capacity(pitches.len());
        for &written in pitches {
            heads.push(self.head(place, event_id, written)?);
        }
        let ids = heads.iter().map(NoteHead::id).collect();
        let mut event = Event::new(EventSpec {
            id: event_id,
            staff_id: line.id(),
            measure_id: line.measures[bar].measure_id,
            offset,
            voice: place.lane.number()?,
            base_value: NoteValue::new(value.0)?,
            dots: Dots::new(value.1)?,
            kind: if heads.is_empty() {
                rest()
            } else {
                EventKind::Chord { heads }
            },
            creation_order: self.order,
        })?;
        event.tuplet_ids = tuplet.map_or_else(Vec::new, |t| self.chain(t));
        self.edit.events_mut(place.lane, bar)?.push(event);
        Ok(ids)
    }
    /// Neuer Kopf aus der geschriebenen Höhe des Instruments.
    pub fn head(
        &self,
        Place { lane, slot }: Place,
        event: ObjectId,
        written: WrittenPitch,
    ) -> Result<NoteHead> {
        let bar = self.grid.locate(slot)?.0;
        let mut head = NoteHead::from_written(
            id()?,
            event,
            written,
            self.score.transposition_at(lane.staff, bar),
            0,
            self.order,
        )?;
        if let Some(kit) = self.kit(lane) {
            let height = super::written_height(written);
            self.stroke(kit, height)?.apply(&mut head);
        }
        Ok(head)
    }
    /// Schlagwerkset des Instruments einer Zeile.
    pub fn kit(&self, lane: Lane) -> Option<&'a Kit> {
        self.score.instrument_at(lane.staff)?.kit.as_ref()
    }
    /// Gemeinter oder erster Schlag auf einer Höhe.
    fn stroke(&self, kit: &'a Kit, height: i32) -> Result<&'a Stroke> {
        let here = || {
            let all = kit.strokes.iter();
            all.filter(|s| i32::from(s.height()) == height)
        };
        let wanted = here().find(|s| self.wanted.contains(&s.id()));
        Ok(wanted
            .or_else(|| here().find(|s| !s.hidden))
            .or_else(|| here().next())
            .ok_or("Auf dieser Höhe liegt kein Schlag des Sets.")?)
    }
    /// Ende eines Werts, auch über Taktstriche hinweg.
    fn reach(&self, place: Place, ticks: usize) -> Result<usize> {
        // Was über den Strich reicht, zählt dort in der Taktart jenes Takts.
        let mut left = ticks;
        let mut end = place.slot;
        while left > 0 && end < self.grid.end() {
            let here = Place { slot: end, ..place };
            let limit = self.grid.bounds()[self.grid.locate(end)?.0 + 1];
            let (over, under) = self.share(here)?;
            if left * over <= (limit - end) * under {
                end += self.sounding(here, left, &[])?;
                left = 0;
            } else {
                left -= self.written(here, limit - end, &[])?;
                end = limit;
            }
        }
        Ok(end + left)
    }
    /// Pausen eines Zeitraums weichen, was davor und dahinter bleibt, steht
    /// weiter als Pause da. Pausen in Teilungen gehören zu ihrer Gruppe.
    pub fn yield_rests(&mut self, lane: Lane, from: usize, to: usize) -> Result<()> {
        if to > self.grid.end() {
            return Err("Zu wenig Platz am Ende. Hänge zuerst Takte an.".into());
        }
        if from >= to {
            return Ok(());
        }
        for bar in self.grid.locate(from)?.0..=self.grid.locate(to - 1)?.0 {
            for (start, end, event) in self.spans(lane, bar)? {
                let rest = matches!(event.kind, EventKind::Rest(_)) && event.tuplet_ids.is_empty();
                if !rest || start >= to || end <= from || self.gone.contains(&event.id()) {
                    continue;
                }
                let id = event.id();
                self.gone.push(id);
                self.edit.events_mut(lane, bar)?.retain(|e| e.id() != id);
                for (mut at, end, late) in [(start, from, false), (to, end, true)] {
                    if at >= end {
                        continue;
                    }
                    let here = Place { lane, slot: at };
                    let mut parts = split(self.written(here, end - at, &[])?, false)?;
                    if late {
                        parts.reverse();
                    }
                    for part in parts {
                        self.put(Place { lane, slot: at }, part, &[], None)?;
                        at += self.sounding(here, TickGrid::value(part.0, part.1)?, &[])?;
                    }
                }
            }
        }
        Ok(())
    }
    /// Nimmt weg, was in einem Zeitraum beginnt, Teilungen im Ganzen. Was
    /// darüber hinausragt, lässt eine Pause zurück.
    fn sweep(&mut self, lane: Lane, from: usize, to: usize) -> Result<()> {
        if from >= to {
            return Ok(());
        }
        let last = to.min(self.grid.end()) - 1;
        for bar in self.grid.locate(from)?.0..=self.grid.locate(last)?.0 {
            let spans = self.spans(lane, bar)?;
            let hit = |s: &(usize, usize, &Event)| s.0 >= from && s.0 < to;
            let hits = spans.iter().filter(|s| hit(s));
            let groups: Vec<_> = hits.filter_map(|s| s.2.tuplet_ids.first()).collect();
            let mut end = to;
            for span in &spans {
                let id = span.2.id();
                let first = span.2.tuplet_ids.first();
                let own = hit(span) || first.is_some_and(|g| groups.contains(&g));
                if !own || self.gone.contains(&id) {
                    continue;
                }
                end = end.max(span.1);
                self.gone.push(id);
                self.edit.events_mut(lane, bar)?.retain(|e| e.id() != id);
            }
            self.rest_until(lane, to, end)?;
        }
        Ok(())
    }
    /// Füllt einen Rest des Takts mit Pausen, die kurzen zuerst.
    fn rest_until(&mut self, lane: Lane, mut at: usize, end: usize) -> Result<()> {
        if at >= end {
            return Ok(());
        }
        let here = Place { lane, slot: at };
        let mut parts = split(self.written(here, end - at, &[])?, false)?;
        parts.reverse();
        for part in parts {
            self.put(Place { lane, slot: at }, part, &[], None)?;
            at += self.sounding(here, TickGrid::value(part.0, part.1)?, &[])?;
        }
        Ok(())
    }
    /// Macht einen Zeitraum für Eingesetztes frei. Was darin beginnt, weicht
    /// ganz, was hineinreicht, endet an seinem Anfang. Teilungen weichen immer
    /// im Ganzen.
    fn vacate(&mut self, lane: Lane, from: usize, to: usize) -> Result<()> {
        if from >= to {
            return Ok(());
        }
        for bar in self.grid.locate(from)?.0..=self.grid.locate(to - 1)?.0 {
            let spans = self.spans(lane, bar)?;
            let hit = |s: &(usize, usize, &Event)| s.0 < to && from < s.1;
            let hits = spans.iter().filter(|s| hit(s));
            let groups: Vec<_> = hits.filter_map(|s| s.2.tuplet_ids.first()).collect();
            let mut short = Vec::new();
            let mut gone = Vec::new();
            for span in &spans {
                let group = span.2.tuplet_ids.first();
                if !hit(span) && !group.is_some_and(|g| groups.contains(&g)) {
                    continue;
                }
                gone.push(span.2.id());
                let sounds = matches!(span.2.kind, EventKind::Chord { .. });
                if group.is_none() && span.0 < from && sounds {
                    short.push(super::phrase::Item {
                        start: span.0,
                        end: from,
                        event: span.2.clone(),
                    });
                }
            }
            if gone.is_empty() {
                continue;
            }
            self.edit
                .events_mut(lane, bar)?
                .retain(|e| !gone.contains(&e.id()));
            self.gone.extend(gone);
            for item in short {
                super::phrase::lay(self, lane, item, false)?;
            }
        }
        Ok(())
    }
    /// Leert einen Zeitraum. Was vorher beginnt, endet nun an seinem Anfang.
    fn make_way(&mut self, lane: Lane, from: usize, to: usize) -> Result<()> {
        self.yield_rests(lane, from, to)?;
        let mut items = Vec::new();
        for bar in self.grid.locate(from)?.0..=self.grid.locate(to - 1)?.0 {
            let spans = self.spans(lane, bar)?;
            for &(start, end, event) in &spans {
                if start >= to || end <= from || self.gone.contains(&event.id()) {
                    continue;
                }
                if let Some(group) = event.tuplet_ids.first() {
                    let mut own = spans.iter().filter(|s| s.2.tuplet_ids.contains(group));
                    if !own.all(|s| s.0 >= from && s.1 <= to) {
                        return Err("Die Pause träfe nur einen Teil einer Teilung.".into());
                    }
                }
                items.push(super::phrase::Item {
                    start,
                    end,
                    event: event.clone(),
                });
            }
        }
        super::phrase::take(self, lane, &items)?;
        self.gone.extend(items.iter().map(|i| i.event.id()));
        for mut item in items.into_iter().filter(|i| i.start < from) {
            item.end = from;
            super::phrase::lay(self, lane, item, false)?;
        }
        Ok(())
    }
    /// Setzt einen Wert ein. An Taktstrichen wird er geteilt und gebunden.
    fn put_long(
        &mut self,
        place: Place,
        value: (i8, u8),
        pitches: &[WrittenPitch],
        held: Vec<ObjectId>,
    ) -> Result<()> {
        let end = self.reach(place, TickGrid::value(value.0, value.1)?)?;
        self.yield_rests(place.lane, place.slot, end)?;
        self.put_span(place, end, Some(value), pitches, held)
    }
    /// Füllt eine Zeitspanne mit gebundenen Werten.
    fn put_span(
        &mut self,
        place: Place,
        end: usize,
        value: Option<(i8, u8)>,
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
            let here = Place { lane, slot: at };
            let whole = value.filter(|_| at == slot && limit == end);
            let mut parts = match whole {
                Some(value) => vec![value],
                None => split(self.written(here, limit - at, &[])?, true)?,
            };
            // Vor dem Taktstrich stehen die kurzen Werte zuerst.
            if limit < end {
                parts.reverse();
            }
            for part in parts {
                let next = Place { lane, slot: at };
                let pitches = self.carried(lane, (slot, at), pitches)?;
                let heads = self.put(next, part, &pitches, None)?;
                for (&first, &second) in held.iter().zip(&heads) {
                    self.edit.tie(first, second, self.order)?;
                }
                held = heads;
                at += self.sounding(next, TickGrid::value(part.0, part.1)?, &[])?;
            }
        }
        Ok(())
    }
}
pub(super) fn rest() -> EventKind {
    EventKind::Rest(Rest {
        kind: RestKind::Normal,
    })
}
/// Zerlegt eine Dauer in möglichst wenige Werte. Pausen bleiben ohne Punkt.
pub(super) fn split(ticks: usize, dots: bool) -> Result<Vec<(i8, u8)>> {
    velin_command::split(ticks, dots)
}
pub(super) fn run(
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

/// Macht einen Zeitraum in mehreren Stimmen frei.
pub(super) fn vacate(
    session: &mut DocumentSession,
    lanes: &[Lane],
    (from, to): (usize, usize),
) -> Result<()> {
    let names = ("range.vacate", "Platz schaffen", "Make room");
    run(session, names, |work| {
        lanes.iter().try_for_each(|l| work.vacate(*l, from, to))
    })
}
/// Tonhöhe der Eingabe: ausdrücklich, wie zuvor im Takt oder nach Tonart.
pub(super) fn entered(work: &Work<'_>, insert: &Insert, step: i8) -> Result<WrittenPitch> {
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
    if let Some(kit) = work.kit(insert.lane) {
        // Ein Klick trifft den nächsten Schlag des Sets.
        let all = kit.strokes.iter().filter(|s| !s.hidden).map(Stroke::height);
        let near = all.min_by_key(|h| h.abs_diff(step));
        return spell(near.ok_or("Das Set ist leer.")?, 0);
    }
    let regular =
        key::alterations(work.score, insert.lane.staff, bar).values()[step.rem_euclid(7) as usize];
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
        if let (Some(_), Some(id)) = (work.kit(place.lane), insert.stroke) {
            work.wanted.push(id);
        }
        let value = (insert.length, insert.dotted);
        TickGrid::value(value.0, value.1)?;
        let written = match insert.pitch {
            // Eingegeben wird klingend, gespeichert wie geschrieben.
            Some(step) => Some(concert.store(entered(work, insert, step)?)?),
            None => None,
        };
        let shape = insert.tuplet.or(insert.triplet.then_some(TRIPLET));
        let pitches: Vec<_> = written.into_iter().collect();
        if !insert.push && super::look::unslash(work, place, &pitches)? {
            return Ok(());
        }
        if insert.push {
            super::time::open(
                work,
                place.lane,
                place.slot,
                room(work, place, value, shape)?,
            )?;
        }
        set(work, place, value, shape, &pitches)
    })
}
/// Zeit für einen Wert oder die ganze Teilung, die er beginnt.
fn room(work: &Work<'_>, place: Place, value: (i8, u8), shape: Option<Shape>) -> Result<usize> {
    let ticks = work.sounding(place, TickGrid::value(value.0, value.1)?, &[])?;
    Ok(match shape {
        Some(shape) => usize::from(shape.0) * shrink(ticks, shape)?,
        None => ticks,
    })
}
/// Setzt Töne an eine freie Stelle, in eine Pause oder zu einem Akkord dazu.
/// Ohne Töne entsteht eine Pause.
pub(super) fn set(
    work: &mut Work<'_>,
    place: Place,
    value: (i8, u8),
    shape: Option<Shape>,
    pitches: &[WrittenPitch],
) -> Result<()> {
    let concert = work.concert(place.lane, place.slot);
    if pitches.is_empty() && shape.is_none() {
        let old = work.at(place.lane, place.slot)?;
        let same = |e: &Event| (e.base_value.exponent(), e.dots.count()) == value;
        if old.is_none_or(|e| e.tuplet_ids.is_empty() && !same(e)) {
            // Eine Pause gilt genau für ihren Wert, was dort steht, weicht ihr.
            let end = work.reach(place, TickGrid::value(value.0, value.1)?)?;
            work.make_way(place.lane, place.slot, end)?;
            return work.put_long(place, value, &[], Vec::new());
        }
    }
    // Eine freie Pause macht dem neuen Wert Platz, auch wenn er länger ist.
    if let Some(event) = work.at(place.lane, place.slot)?
        && !pitches.is_empty()
        && matches!(event.kind, EventKind::Rest(_))
        && event.tuplet_ids.is_empty()
        && (shape.is_some() || (event.base_value.exponent(), event.dots.count()) != value)
    {
        let end = match shape {
            Some(_) => place.slot + room(work, place, value, shape)?,
            None => work.reach(place, TickGrid::value(value.0, value.1)?)?,
        };
        work.yield_rests(place.lane, place.slot, end)?;
    }
    let Some(event) = work.at(place.lane, place.slot)? else {
        return match shape {
            Some(shape) => start_tuplet(work, place, value, shape, pitches),
            None => work.put_long(place, value, pitches, Vec::new()),
        };
    };
    let EventKind::Chord { heads } = &event.kind else {
        if !pitches.is_empty() {
            let new = pitches.iter().map(|p| work.head(place, event.id(), *p));
            let heads = new.collect::<Result<_>>()?;
            work.event_mut(place)?.kind = EventKind::Chord { heads };
        }
        return Ok(());
    };
    if pitches.is_empty() {
        work.event_mut(place)?.kind = rest();
    }
    for &written in pitches {
        let step = super::written_height(concert.show(written)?);
        // Ein gebundener Akkord erhält den Ton in ganzer Länge.
        let chain = work.edit.chain(heads[0].id());
        if let Some(old) = heads.iter().find(|h| height(concert, h) == step) {
            let new = work.head(place, event.id(), written)?;
            if new.percussion_id != old.percussion_id {
                // Derselbe Platz trägt immer nur einen Schlag.
                let own = work.edit.chain(old.id());
                work.change(place.lane, &own, |e| adopt(e, &own, &new))?;
            } else if old.written != written {
                return Err("Ändere das Vorzeichen in der Auswahl.".into());
            }
            continue;
        }
        join(work, place, &chain, written)?;
    }
    Ok(())
}
/// Ergänzt einen Akkord und alles, was an ihm hängt, um einen Ton. Zurück
/// kommen die neuen Köpfe.
pub(super) fn join(
    work: &mut Work<'_>,
    place: Place,
    chain: &[ObjectId],
    written: WrittenPitch,
) -> Result<Vec<ObjectId>> {
    let mut owners = Vec::new();
    work.change(place.lane, chain, |e| owners.push(e.id()))?;
    let mut added = Vec::new();
    for owner in owners {
        let head = work.head(place, owner, written)?;
        added.push(head.id());
        let mut head = Some(head);
        work.change(place.lane, chain, |e| {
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
    Ok(added)
}
/// Gibt den genannten Köpfen eines Einsatzes die Höhe eines anderen.
pub(super) fn adopt(event: &mut Event, own: &[ObjectId], new: &NoteHead) {
    if let EventKind::Chord { heads } = &mut event.kind {
        for head in heads.iter_mut().filter(|h| own.contains(&h.id())) {
            head.written = new.written;
            head.sounding = new.sounding;
            head.percussion_id = new.percussion_id;
        }
    }
}

/// Setzt Schläge an eine Stelle, jeden in seine Stimme. Steht dort schon ein
/// Einsatz anderer Dauer, dient die erste freie Stimme.
pub(super) fn strike(session: &mut DocumentSession, wanted: &super::kit::Strike) -> Result<()> {
    let names = ("event.strike", "Schlag einsetzen", "Insert stroke");
    run(session, names, |work| {
        let kit = work.kit(wanted.staff.into());
        let kit = kit.ok_or("Hier steht kein Schlagwerk.")?;
        let chosen: Vec<&Stroke> = kit
            .strokes
            .iter()
            .filter(|s| {
                let played = s.trigger.is_some_and(|t| wanted.midi.contains(&t));
                played || wanted.strokes.contains(&s.id().to_string())
            })
            .collect();
        if chosen.is_empty() {
            return Err("Dieser Taste ist kein Schlag zugeordnet.".into());
        }
        work.wanted = chosen.iter().map(|s| s.id()).collect();
        let value = (wanted.length, wanted.dotted);
        let lane = Lane {
            staff: wanted.staff,
            voice: 0,
        };
        let place = Place {
            lane,
            slot: wanted.slot,
        };
        let length = work.sounding(place, TickGrid::value(value.0, value.1)?, &[])?;
        let length = match wanted.tuplet {
            Some(shape) => shrink(length, shape)?,
            None => length,
        };
        let fits = |work: &Work<'_>, voice: usize| -> Result<bool> {
            let lane = Lane {
                staff: wanted.staff,
                voice,
            };
            match work.at(lane, wanted.slot)? {
                Some(event) => Ok(matches!(event.kind, EventKind::Rest(_))
                    || work.grid.duration(event)? == length),
                None => work.is_free(lane, wanted.slot, wanted.slot + length, &[]),
            }
        };
        let mut groups: std::collections::BTreeMap<usize, Vec<WrittenPitch>> =
            std::collections::BTreeMap::new();
        for stroke in chosen {
            let usual = wanted.voice.unwrap_or(stroke.voice.index());
            let mut order = std::iter::once(usual).chain((0..Lane::VOICES).filter(|v| *v != usual));
            let voice = loop {
                let voice = order
                    .next()
                    .ok_or("Alle vier Stimmen sind an dieser Stelle belegt.")?;
                if fits(work, voice)? {
                    break voice;
                }
            };
            groups
                .entry(voice)
                .or_default()
                .push(spell(stroke.height(), 0)?);
        }
        for (voice, pitches) in groups {
            let place = Place {
                lane: Lane {
                    staff: wanted.staff,
                    voice,
                },
                slot: wanted.slot,
            };
            set(work, place, value, wanted.tuplet, &pitches)?;
        }
        Ok(())
    })
}

/// Schreibt gespielte Töne mit Beginn und Ende in eine leere Strecke.
pub(super) fn write_played<'a>(
    session: &mut DocumentSession,
    lane: Lane,
    spelling: &str,
    groups: impl Iterator<Item = (usize, usize, &'a [u8])>,
) -> Result<()> {
    let names = ("event.record", "Aufnahme", "Recording");
    run(session, names, |work| {
        for (from, to, keys) in groups {
            let pitches = played(work, lane, from, keys, spelling)?;
            work.yield_rests(lane, from, to)?;
            work.put_span(Place { lane, slot: from }, to, None, &pitches, Vec::new())?;
        }
        Ok(())
    })
}
/// Geschriebene Höhen gespielter Tasten nach Tonart und Instrument.
pub(super) fn played(
    work: &Work<'_>,
    lane: Lane,
    slot: usize,
    midi: &[u8],
    spelling: &str,
) -> Result<Vec<WrittenPitch>> {
    use velin_notation::{EnharmonicPreference, respell, transpose_by_interval};
    let mut keys = midi.to_vec();
    keys.sort_unstable();
    keys.dedup();
    if keys.is_empty() || keys.len() > 16 {
        return Err("Spiele einen bis sechzehn Töne.".into());
    }
    let bar = work.grid.locate(slot)?.0;
    let key = key::alterations(work.score, lane.staff, bar);
    let prefer = match spelling {
        "sharps" => EnharmonicPreference::Sharps,
        "flats" => EnharmonicPreference::Flats,
        _ => EnharmonicPreference::Key,
    };
    let own = work.score.transposition_at(lane.staff, bar);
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
    Ok(pitches)
}
/// Setzt einen gespielten Akkord. Ein vorhandener Einsatz behält seine Dauer
/// und tauscht die Töne.
pub(super) fn enter(session: &mut DocumentSession, wanted: &Enter) -> Result<()> {
    let score = &session.document().scores[0];
    let drums = score.instrument_at(wanted.lane.staff);
    if drums.is_some_and(|i| i.kit.is_some()) {
        let strike = super::kit::Strike {
            staff: wanted.lane.staff,
            slot: wanted.slot,
            voice: None,
            length: wanted.length,
            dotted: wanted.dotted,
            tuplet: wanted.tuplet.or(wanted.triplet.then_some(TRIPLET)),
            strokes: Vec::new(),
            midi: wanted.midi.clone(),
        };
        return self::strike(session, &strike);
    }
    let names = ("event.enter", "Akkord eingeben", "Enter chord");
    run(session, names, |work| {
        let place = Place {
            lane: wanted.lane,
            slot: wanted.slot,
        };
        let pitches = if wanted.pitches.is_empty() {
            played(work, place.lane, place.slot, &wanted.midi, &wanted.spelling)?
        } else {
            let concert = work.concert(place.lane, place.slot);
            let mut own = Vec::with_capacity(wanted.pitches.len());
            for &(pitch, alter) in &wanted.pitches {
                let insert = Insert {
                    lane: place.lane,
                    slot: place.slot,
                    pitch: Some(pitch),
                    alter,
                    length: wanted.length,
                    dotted: wanted.dotted,
                    triplet: false,
                    tuplet: None,
                    stroke: None,
                    push: false,
                };
                own.push(concert.store(entered(work, &insert, pitch)?)?);
            }
            own
        };
        let value = (wanted.length, wanted.dotted);
        let shape = wanted.tuplet.or(wanted.triplet.then_some(TRIPLET));
        if wanted.push {
            super::time::open(
                work,
                place.lane,
                place.slot,
                room(work, place, value, shape)?,
            )?;
        }
        if let Some(event) = work.at(place.lane, place.slot)? {
            let id = event.id();
            let heads = pitches.iter().map(|p| work.head(place, id, *p));
            let heads = heads.collect::<Result<Vec<_>>>()?;
            work.event_mut(place)?.kind = EventKind::Chord { heads };
            return Ok(());
        }
        let Some(shape) = shape else {
            return work.put_long(place, value, &pitches, Vec::new());
        };
        start_tuplet(work, place, value, shape, &pitches)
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
        for (slot, end, pitches) in spans {
            let concert = ensemble::concert(work.score, lane.staff, work.grid.locate(*slot)?.0);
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

/// Gleiche Werte, der erste mit den Tönen, der Rest als Pausen.
fn start_tuplet(
    work: &mut Work<'_>,
    place: Place,
    (length, dotted): (i8, u8),
    shape: Shape,
    pitches: &[WrittenPitch],
) -> Result<()> {
    let Place { lane, slot } = place;
    let name = named(shape);
    if dotted > 0 {
        return Err(format!("Eine {name} beginnt mit einem Wert ohne Punkt.").into());
    }
    let part = work.sounding(place, TickGrid::value(length, 0)?, &[])?;
    let part = shrink(part, shape)?;
    let end = slot + usize::from(shape.0) * part;
    let bar = work.grid.locate(slot)?.0;
    if end > work.grid.bounds()[bar + 1] {
        return Err(format!("Die {name} reicht über den Taktstrich hinaus.").into());
    }
    if !work.is_free(lane, slot, end, &[])? {
        let text = format!("Zu wenig Platz für eine {name} bis zum nächsten Einsatz.");
        return Err(text.into());
    }
    let group = work.group(place, end, length, shape, None)?;
    for i in 0..usize::from(shape.0) {
        let place = Place {
            lane,
            slot: slot + i * part,
        };
        let pitches = if i == 0 { pitches } else { &[] };
        work.put(place, (length, 0), pitches, Some(group))?;
    }
    Ok(())
}
impl Work<'_> {
    /// Neue Gruppe von einem Einsatz bis `end`.
    fn group(
        &mut self,
        place: Place,
        end: usize,
        unit: i8,
        shape: Shape,
        parent: Option<ObjectId>,
    ) -> Result<ObjectId> {
        let mut tuplet = Tuplet::new(
            id()?,
            self.line(place.lane)?.id(),
            place.lane.number()?,
            self.grid.anchor(place.slot)?,
            self.grid.anchor(end)?,
            TupletRatio::new(shape.1, shape.0)?,
            NoteValue::new(unit)?,
        );
        tuplet.parent = parent;
        let id = tuplet.id();
        self.edit.tuplets.push(tuplet);
        Ok(id)
    }
    /// Eine Gruppe mit allen, in denen sie liegt, die äußerste zuerst.
    pub fn chain(&self, group: ObjectId) -> Vec<ObjectId> {
        let mut all = vec![group];
        while let Some(parent) = all.last().and_then(|id| {
            let own = self.edit.tuplets.iter().find(|t| t.id() == *id);
            own.and_then(|t| t.parent)
        }) {
            all.push(parent);
        }
        all.reverse();
        all
    }
    /// Anteil der eigenen Taktart einer Zeile an einer Stelle.
    pub fn share(&self, at: Place) -> Result<(usize, usize)> {
        let line = self.line(at.lane)?;
        let bar = self.grid.locate(at.slot)?.0;
        Ok(self.grid.share(line.id(), line.measures[bar].measure_id))
    }
    /// Verkürzung aller genannten Gruppen als Zähler und Nenner.
    fn factor(&self, at: Place, chain: &[ObjectId]) -> Result<(usize, usize)> {
        let own = self.edit.tuplets.iter().filter(|t| chain.contains(&t.id()));
        Ok(own.fold(self.share(at)?, |f, t| {
            let (normal, actual) = (t.ratio.normal(), t.ratio.actual());
            (f.0 * usize::from(normal), f.1 * usize::from(actual))
        }))
    }
    /// Klingende Länge eines geschriebenen Werts in diesen Gruppen.
    pub fn sounding(&self, at: Place, ticks: usize, chain: &[ObjectId]) -> Result<usize> {
        let (over, under) = self.factor(at, chain)?;
        let scaled = ticks * over;
        if !scaled.is_multiple_of(under) {
            return Err(
                "Möglich sind Teilungen durch 2, 3, 5, 7 und 9 bis zu kurzen Werten.".into(),
            );
        }
        Ok(scaled / under)
    }
    /// Geschriebene Länge zu einer klingenden.
    pub fn written(&self, at: Place, ticks: usize, chain: &[ObjectId]) -> Result<usize> {
        let (over, under) = self.factor(at, chain)?;
        let scaled = ticks * under;
        if !scaled.is_multiple_of(over) {
            return Err("Diese Dauer braucht mehr als einen Notenwert.".into());
        }
        Ok(scaled / over)
    }
}

/// Teilt einen Einsatz. Dieselbe Teilung noch einmal oder keine Angabe fasst
/// eine Gruppe zusammen, eine andere teilt sie neu.
pub(super) fn divide(session: &mut DocumentSession, wanted: Divide) -> Result<()> {
    let names = ("tuplet.toggle", "Teilung ändern", "Change tuplet");
    run(session, names, |work| {
        let lane = wanted.lane;
        let event = work.chosen(Place {
            lane,
            slot: wanted.slot,
        })?;
        let (bar, _) = work.grid.locate(wanted.slot)?;
        let old = event.tuplet_ids.last().copied();
        let own = old.and_then(|group| shape_of(work.score, group));
        let shape = wanted.tuplet.or(own.is_none().then_some(TRIPLET));
        let shape = shape.filter(|s| wanted.nest || own != Some(*s));
        let spans = work.spans(lane, bar)?;
        let of = |group: ObjectId| {
            let own = spans
                .iter()
                .filter(move |s| s.2.tuplet_ids.contains(&group));
            own.collect::<Vec<_>>()
        };
        let sounds = |s: &&&(usize, usize, &Event)| matches!(s.2.kind, EventKind::Chord { .. });
        // Stehen weitere Töne in der Gruppe, teilt sich nur dieser eine Wert.
        let crowded = old.is_some_and(|g| {
            of(g)
                .iter()
                .filter(|s| s.2.id() != event.id())
                .any(|s| sounds(&s))
        });
        let nest = old.is_some() && shape.is_some() && (wanted.nest || crowded);
        if nest && event.tuplet_ids.len() > 1 {
            return Err("Mehr als zwei Ebenen von Teilungen gibt es hier nicht.".into());
        }
        let old = old.filter(|_| !nest);
        // Gruppen, in denen das Ergebnis weiterhin liegt.
        let outer = match (nest, event.tuplet_ids.split_last()) {
            (false, Some((_, rest))) => rest.to_vec(),
            _ => event.tuplet_ids.clone(),
        };
        let (keep, start, total) = if let Some(group) = old {
            let members = of(group);
            let mut notes = members.iter().filter(sounds);
            let keep = notes.next().unwrap_or(&members[0]).2.id();
            if notes.next().is_some() {
                let name = named(own.unwrap_or(TRIPLET));
                let text = format!("Die {name} enthält mehrere Töne. Lösche sie zuerst.");
                return Err(text.into());
            }
            let start = members[0].0;
            (keep, start, members[members.len() - 1].1 - start)
        } else {
            (event.id(), wanted.slot, work.grid.duration(event)?)
        };
        let place = Place { lane, slot: start };
        let written = work.written(place, total, &outer)?;
        let (value, group) = if let Some(shape) = shape {
            let units = (TickGrid::SHORTEST..=TickGrid::LONGEST).rev();
            let mut units = units.filter(|n| {
                TickGrid::value(*n, 0).is_ok_and(|t| t * usize::from(shape.1) == written)
            });
            let unit = units.next().ok_or_else(|| {
                let (actual, normal) = shape;
                format!("Diese Dauer lässt sich nicht in {actual} statt {normal} Werte teilen.")
            })?;
            let group = work.group(place, start + total, unit, shape, outer.last().copied())?;
            ((unit, 0), Some(group))
        } else {
            let [value] = split(written, true)?[..] else {
                return Err("Diese Dauer braucht mehr als einen Notenwert.".into());
            };
            (value, None)
        };
        let chain = group.map_or(outer, |g| work.chain(g));
        let offset = work.grid.locate(start)?.1;
        let events = work.edit.events_mut(lane, bar)?;
        events.retain(|e| e.id() == keep || !old.is_some_and(|o| e.tuplet_ids.contains(&o)));
        for event in events.iter_mut().filter(|e| e.id() == keep) {
            event.tuplet_ids.clone_from(&chain);
            event.offset = offset;
            event.base_value = NoteValue::new(value.0)?;
            event.dots = Dots::new(value.1)?;
        }
        if let Some(shape) = shape {
            let part = work.sounding(place, TickGrid::value(value.0, 0)?, &chain)?;
            for i in 1..usize::from(shape.0) {
                let slot = start + i * part;
                work.put(Place { lane, slot }, value, &[], group)?;
            }
        }
        Ok(())
    })
}

/// Ändert nur das Bild einer Gruppe.
pub(super) fn number(session: &mut DocumentSession, wanted: &Number) -> Result<()> {
    let names = (
        "tuplet.number",
        "Zahl der Teilung ändern",
        "Change tuplet number",
    );
    run(session, names, |work| {
        let event = work.chosen(Place {
            lane: wanted.lane,
            slot: wanted.slot,
        })?;
        let group = event.tuplet_ids.last().ok_or("Hier steht keine Teilung.")?;
        let mut all = work.edit.tuplets.iter_mut();
        let own = all.find(|t| t.id() == *group).ok_or("Die Teilung fehlt.")?;
        if let Some(format) = wanted.number {
            own.number_format = format;
        }
        if let Some(side) = &wanted.side {
            own.above = match side.as_str() {
                "above" => Some(true),
                "below" => Some(false),
                _ => None,
            };
        }
        if let Some(shown) = wanted.bracket {
            own.bracket = if shown {
                TupletBracket::Show
            } else {
                TupletBracket::Hide
            };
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
            let before = before.map_or(tie.slot, |s| s.0);
            if heads.is_empty() {
                return Err("Vor dieser Stelle steht kein Ton zum Binden.".into());
            }
            work.wanted = heads.iter().filter_map(|h| h.percussion_id).collect();
            let place = Place {
                lane,
                slot: tie.slot,
            };
            let Some(pause) = here else {
                let pitches: Vec<_> = heads.iter().map(|h| h.written).collect();
                let pitches = work.carried(lane, (before, place.slot), &pitches)?;
                let held = heads.iter().map(NoteHead::id).collect();
                return work.put_long(place, (tie.length, tie.dotted), &pitches, held);
            };
            let mut copies = Vec::with_capacity(heads.len());
            for old in &heads {
                let written = work.carried(lane, (before, place.slot), &[old.written])?[0];
                let copy = work.head(place, pause.id(), written)?;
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
        // Der Stammteil bindet auch in die weiteren Klammern.
        let mut others = Vec::new();
        for slot in super::form::others(work.score, &work.grid, next) {
            let there = work.at(lane, slot)?.map(heads_of).unwrap_or_default();
            for other in &there {
                for head in &heads {
                    if head.sounding.same_height(other.sounding)? {
                        others.push(other.id());
                    }
                }
            }
        }
        let known = velin_playback::entering(work.score);
        let joined = others.iter().all(|h| known.contains(h));
        if pairs.is_empty() && others.is_empty() {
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
        if missing.is_empty() && joined {
            work.edit.marks.retain(|m| {
                let into = matches!(m.anchor, MarkAnchor::Head { head_id }
                    if m.kind == MarkKind::TieIn && others.contains(&head_id));
                !into
            });
        } else {
            for head_id in others.into_iter().filter(|h| !known.contains(h)) {
                let anchor = MarkAnchor::Head { head_id };
                let mark = Mark::new(id()?, MarkKind::TieIn, anchor, work.order)?;
                work.edit.marks.push(mark);
            }
        }
        if missing.is_empty() && joined {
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

/// Setzt eine Pause dieser Dauer in eine Lücke. Was darin beginnt, weicht wie
/// bei einer verlängerten Note, ein Taktstrich teilt sie.
fn pause(work: &mut Work<'_>, place: Place, ticks: usize) -> Result<()> {
    let stop = work.reach(place, ticks)?;
    if !work.is_free(place.lane, place.slot, place.slot + 1, &[])? {
        return Err("Wähle zuerst eine Pause.".into());
    }
    work.yield_rests(place.lane, place.slot, stop)?;
    work.sweep(place.lane, place.slot, stop)?;
    if !work.is_free(place.lane, place.slot, stop, &[])? {
        return Err("Zu wenig Platz bis zum nächsten Einsatz.".into());
    }
    let mut at = place.slot;
    while at < stop {
        let bar = work.grid.locate(at)?.0;
        let end = stop.min(work.grid.bounds()[bar + 1]);
        let here = Place { slot: at, ..place };
        for part in split(work.written(here, end - at, &[])?, false)? {
            work.put(Place { slot: at, ..place }, part, &[], None)?;
            at += work.sounding(here, TickGrid::value(part.0, part.1)?, &[])?;
        }
    }
    Ok(())
}
pub(super) fn resize(session: &mut DocumentSession, resize: &Resize) -> Result<()> {
    let names = ("event.set_value", "Notenwert ändern", "Change note value");
    run(session, names, |work| {
        let place = Place {
            lane: resize.lane,
            slot: resize.slot,
        };
        let mut value = (resize.length, resize.dotted);
        let mut ticks = TickGrid::value(value.0, value.1)?;
        if resize.rest && work.at(place.lane, place.slot)?.is_none() {
            return pause(work, place, ticks);
        }
        let event = work.chosen(place)?;
        let bar = work.grid.locate(place.slot)?.0;
        let spans = work.spans(place.lane, bar)?;
        let mut own = place.slot + work.grid.duration(event)?;
        let mut event = event.clone();
        let mut inside = event.tuplet_ids.last().copied();
        if let Some(group) = inside {
            let shape = shape_of(work.score, group).ok_or("Die Teilung fehlt.")?;
            let chain = event.tuplet_ids.clone();
            let members = spans.iter().filter(|s| s.2.tuplet_ids.contains(&group));
            let start = members.clone().map(|s| s.0).min().unwrap_or(place.slot);
            let end = members.clone().map(|s| s.1).max().unwrap_or(own);
            if place.slot + work.sounding(place, ticks, &chain)? > end {
                if start == place.slot && chain.len() == 1 {
                    // Der erste Ton löst seine Gruppe auf und wird ein ganzer Wert.
                    let gone: Vec<_> = members.map(|s| s.2.id()).collect();
                    let gone = gone.into_iter().filter(|id| *id != event.id());
                    let gone: Vec<_> = gone.collect();
                    let events = work.edit.events_mut(place.lane, bar)?;
                    events.retain(|e| !gone.contains(&e.id()));
                    work.gone.extend(gone);
                    work.event_mut(place)?.tuplet_ids.clear();
                    event.tuplet_ids.clear();
                    (inside, own) = (None, end);
                } else {
                    // Ein späterer Ton reicht höchstens bis zum Ende der Gruppe.
                    let room = work.written(place, end - place.slot, &chain)?;
                    let parts = split(room, true)?;
                    let sized = |p: &(i8, u8)| TickGrid::value(p.0, p.1).unwrap_or(0);
                    value = parts.into_iter().max_by_key(sized).unwrap_or(value);
                    ticks = TickGrid::value(value.0, value.1)?;
                    if place.slot + work.sounding(place, ticks, &chain)? <= own {
                        let name = named(shape);
                        return Err(format!("Der Wert reicht über die {name} hinaus.").into());
                    }
                }
            }
        }
        if let Some(group) = inside {
            let chain = event.tuplet_ids.clone();
            ticks = work.sounding(place, ticks, &chain)?;
            let members = spans.iter().filter(|s| s.2.tuplet_ids.contains(&group));
            let stop = place.slot + ticks;
            let mut free = own;
            let mut gone = Vec::new();
            // Eine innere Teilung weicht ganz.
            let within = |s: &&(usize, usize, &Event)| s.0 > place.slot && s.0 < stop;
            let inner: Vec<_> = members.clone().filter(within).collect();
            let inner: Vec<_> = inner
                .iter()
                .filter_map(|s| s.2.tuplet_ids.get(chain.len()))
                .collect();
            for span in members {
                let nested = span.2.tuplet_ids.get(chain.len());
                if within(&span) || nested.is_some_and(|g| inner.contains(&g)) {
                    gone.push(span.2.id());
                    free = free.max(span.1);
                }
            }
            work.edit
                .events_mut(place.lane, bar)?
                .retain(|e| !gone.contains(&e.id()));
            // Freie Zeit in der Gruppe bleibt als Pause sichtbar.
            let mut at = stop;
            let mut parts = split(work.written(place, free - stop, &chain)?, false)?;
            parts.reverse();
            for part in parts {
                let slot = Place {
                    lane: place.lane,
                    slot: at,
                };
                work.put(slot, part, &[], Some(group))?;
                at += work.sounding(place, TickGrid::value(part.0, part.1)?, &chain)?;
            }
        } else {
            let mut stop = work.reach(place, ticks)?;
            if stop > own {
                // Ein übergebundener Rest derselben Töne geht im neuen Wert auf.
                let known: Vec<ObjectId> = match &event.kind {
                    EventKind::Chord { heads } => {
                        heads.iter().flat_map(|h| work.edit.chain(h.id())).collect()
                    }
                    EventKind::Rest(_) => Vec::new(),
                };
                let mut at = own;
                while at < stop && at < work.grid.end() {
                    let next = Place { slot: at, ..place };
                    let Some(tail) = work.at(place.lane, at)?.filter(|e| match &e.kind {
                        EventKind::Chord { heads } => {
                            e.tuplet_ids.is_empty() && heads.iter().all(|h| known.contains(&h.id()))
                        }
                        EventKind::Rest(_) => false,
                    }) else {
                        break;
                    };
                    let id = tail.id();
                    at += work.grid.duration(tail)?;
                    work.gone.push(id);
                    let bar = work.grid.locate(next.slot)?.0;
                    work.edit
                        .events_mut(place.lane, bar)?
                        .retain(|e| e.id() != id);
                }
                work.yield_rests(place.lane, own, stop)?;
                work.sweep(place.lane, own, stop)?;
            }
            if !work.is_free(place.lane, place.slot, stop, &[event.id()])? {
                return Err("Zu wenig Platz bis zum nächsten Einsatz.".into());
            }
            if stop > work.grid.bounds()[bar + 1] {
                // Über den Taktstrich hinweg wird der Wert geteilt und gebunden.
                let item = super::phrase::Item {
                    start: place.slot,
                    end: std::mem::take(&mut stop),
                    event: event.clone(),
                };
                super::phrase::take(work, place.lane, std::slice::from_ref(&item))?;
                super::phrase::lay(work, place.lane, item, false)?;
                return Ok(());
            }
        }
        let event = work.event_mut(place)?;
        event.base_value = NoteValue::new(value.0)?;
        event.dots = Dots::new(value.1)?;
        Ok(())
    })
}

/// Schreibweise einen Halbton weiter: möglichst leitereigen, sonst aufwärts
/// mit Kreuz und abwärts mit Be.
pub(super) fn neighbour(pitch: WrittenPitch, down: bool, key: [i8; 7]) -> Result<WrittenPitch> {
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
    let names = if wanted.steps != 0 {
        ("note.set_pitch", "Tonhöhe ändern", "Change pitch")
    } else if respell {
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
            let key = key::alterations(work.score, wanted.lane.staff, bar).values();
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
                    let meant = wanted.head.and_then(|i| heads.get(i));
                    let meant = meant.filter(|h| far(h) == 0);
                    let near = meant.or_else(|| heads.iter().min_by_key(far));
                    near.map(NoteHead::id)
                });
                for head in heads.iter().filter(|h| near.is_none_or(|n| n == h.id())) {
                    if moves.iter().any(|m| m.0.contains(&head.id())) {
                        continue;
                    }
                    let next = if let Some(kit) = work.kit(wanted.lane) {
                        if respell {
                            return Err("Schläge haben nur eine Schreibweise.".into());
                        }
                        if wanted.steps == 0 {
                            let next = beside(kit, head, wanted.down)?;
                            work.wanted = vec![next.id()];
                            concert.show(spell(next.height(), 0)?)?
                        } else {
                            let goal = height(concert, head) + i32::from(wanted.steps);
                            let goal = nearest(kit, goal, wanted.steps < 0)?;
                            concert.show(spell(i8::try_from(goal)?, 0)?)?
                        }
                    } else if wanted.steps != 0 {
                        // Eine Stufe weiter bleibt der Ton in der Tonart.
                        let own = height(concert, head);
                        let goal = own + i32::from(wanted.steps);
                        let at = |height: i32| key[height.rem_euclid(7) as usize];
                        let sign = shown(concert, head).alteration().numerator() as i8;
                        spell(i8::try_from(goal)?, sign - at(own) + at(goal))?
                    } else if respell {
                        let own = shown(concert, head);
                        let sign = own.alteration().numerator().signum();
                        match wanted.flats {
                            Some(flats) if sign != if flats { 1 } else { -1 } => continue,
                            _ => respelled(own)?,
                        }
                    } else {
                        neighbour(shown(concert, head), wanted.down, key)?
                    };
                    // Eine Haltekette wandert immer als Ganzes.
                    let chain = if wanted.alone {
                        vec![head.id()]
                    } else {
                        work.edit.chain(head.id())
                    };
                    moves.push((
                        chain,
                        work.head(
                            Place {
                                lane: wanted.lane,
                                slot: at,
                            },
                            event.id(),
                            concert.store(next)?,
                        )?,
                    ));
                }
            }
        }
        if wanted.alone {
            let own = |id| moves.iter().any(|m| m.0.contains(&id));
            work.edit.marks.retain(|m| match m.anchor {
                MarkAnchor::TwoHeads { first, second } if m.kind == MarkKind::Tie => {
                    !own(first) && !own(second)
                }
                _ => true,
            });
        }
        move_heads(work, wanted.lane, &moves)
    })
}
/// Zwei Köpfe eines Akkords stehen auf einem Platz. Auf zwei Saiten ist das
/// erlaubt, und genau gleiche Töne stehen nebeneinander.
fn clash(a: &NoteHead, b: &NoteHead) -> bool {
    match a.string_fret.zip(b.string_fret) {
        Some((a, b)) => a.string == b.string,
        None => a.written != b.written || a.percussion_id.is_some(),
    }
}
/// Gleiche Töne, die ein Akkord höchstens zeigt, einer je Chorstimme.
pub(super) const EQUAL: usize = 4;
/// Setzt denselben Ton noch einmal daneben, an einer Haltekette überall.
pub(super) fn unison(session: &mut DocumentSession, place: Place, pitch: i8) -> Result<()> {
    let names = ("note.unison", "Ton verdoppeln", "Double note");
    run(session, names, |work| {
        if work.kit(place.lane).is_some() {
            return Err("Ein Schlag steht je Einsatz nur einmal.".into());
        }
        let concert = work.concert(place.lane, place.slot);
        let EventKind::Chord { heads } = &work.chosen(place)?.kind else {
            return Err("Wähle zuerst eine Note.".into());
        };
        let own = |h: &&NoteHead| height(concert, h) == i32::from(pitch);
        let head = heads.iter().find(own).ok_or("Wähle zuerst eine Note.")?;
        if head.string_fret.is_some() {
            return Err("Wähle denselben Ton auf einer anderen Saite.".into());
        }
        if heads.iter().filter(own).count() >= EQUAL {
            return Err("Mehr als vier gleiche Töne stehen nicht nebeneinander.".into());
        }
        let (written, chain) = (head.written, work.edit.chain(head.id()));
        join(work, place, &chain, written).map(|_| ())
    })
}
/// Gibt Halteketten neue Höhen, ohne zwei neue Höhen, ohne zwei Köpfe auf denselben Ton zu setzen.
pub(super) fn move_heads(
    work: &mut Work<'_>,
    lane: Lane,
    moves: &[(Vec<ObjectId>, NoteHead)],
) -> Result<()> {
    if moves.is_empty() {
        return Err("Wähle zuerst eine Note.".into());
    }
    let all: Vec<_> = moves.iter().flat_map(|m| m.0.iter().copied()).collect();
    let mut double = false;
    work.change(lane, &all, |event| {
        for (own, new) in moves {
            adopt(event, own, new);
        }
        let EventKind::Chord { heads } = &event.kind else {
            return;
        };
        let sounds = |i: usize| heads[i].sounding.semitones();
        let place = |i: usize| super::written_height(heads[i].written);
        double |= (1..heads.len()).any(|i| {
            (0..i).any(|j| {
                (sounds(i) == sounds(j) || place(i) == place(j)) && clash(&heads[i], &heads[j])
            })
        });
    })?;
    if double {
        return Err("Ton bereits im Akkord.".into());
    }
    Ok(())
}
/// Höhe mit Vorzeichen, mehr als eins wird zum einfachen Nachbarn.
pub(super) fn shown_near(height: i32, alter: i32) -> Result<WrittenPitch> {
    let pitch = spell(i8::try_from(height)?, i8::try_from(alter)?)?;
    if alter.abs() > 1 {
        respelled(pitch)
    } else {
        Ok(pitch)
    }
}
/// Name einer Teilung, etwa „Triole“.
pub(super) fn name_of(score: &Score, group: ObjectId) -> &'static str {
    named(shape_of(score, group).unwrap_or(TRIPLET))
}
/// Nächster Schlag des Sets darüber oder darunter, auch auf derselben Höhe.
fn beside<'a>(kit: &'a Kit, head: &NoteHead, down: bool) -> Result<&'a Stroke> {
    let mut all: Vec<_> = kit.strokes.iter().enumerate().collect();
    all.sort_by_key(|(i, s)| (s.height(), *i));
    let own = |s: &(usize, &Stroke)| Some(s.1.id()) == head.percussion_id;
    let at = all.iter().position(own).ok_or("Unbekannter Schlag")?;
    let next = if down {
        at.checked_sub(1)
    } else {
        Some(at + 1)
    };
    let next = next.and_then(|i| all.get(i));
    Ok(next.ok_or("Das Set hat hier keinen weiteren Schlag.")?.1)
}
/// Höhe mit einem Schlag, in der gewählten Richtung zuerst.
fn nearest(kit: &Kit, wanted: i32, down: bool) -> Result<i32> {
    let all = kit.strokes.iter().map(|s| i32::from(s.height()));
    let far = |h: &i32| {
        (
            if down { *h > wanted } else { *h < wanted },
            h.abs_diff(wanted),
        )
    };
    Ok(all.min_by_key(far).ok_or("Das Set ist leer.")?)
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
        if shift.alter.is_some() && work.kit(place.lane).is_some() {
            return Err("Schläge haben kein Vorzeichen.".into());
        }
        let concert = work.concert(place.lane, place.slot);
        let head = heads
            .iter()
            .min_by_key(|h| height(concert, h).abs_diff(i32::from(shift.pitch)))
            .ok_or("Kein Notenkopf")?;
        let mut new_height = height(concert, head) + i32::from(shift.delta);
        if let Some(kit) = work.kit(place.lane) {
            new_height = nearest(kit, new_height, shift.delta < 0)?;
        }
        let bar = work.grid.locate(place.slot)?.0;
        let written = spell(
            i8::try_from(new_height)?,
            shift.alter.unwrap_or_else(|| {
                if head.percussion_id.is_some() {
                    return 0;
                }
                // Eine Stufe weiter bleibt der Ton in der Tonart.
                let key = key::alterations(work.score, place.lane.staff, bar).values();
                let at = |height: i32| key[height.rem_euclid(7) as usize];
                let sign = shown(concert, head).alteration().numerator() as i8;
                sign - at(height(concert, head)) + at(new_height)
            }),
        )?;
        let written = concert.store(written)?;
        // Eine Haltekette wandert immer als Ganzes.
        let chain = work.edit.chain(head.id());
        let changed = work.head(place, head.chord_id, written)?;
        let mut double = false;
        work.change(place.lane, &chain, |event| {
            let EventKind::Chord { heads } = &event.kind else {
                return;
            };
            let own = heads.iter().find(|h| chain.contains(&h.id()));
            double |= heads.iter().any(|h| {
                !chain.contains(&h.id())
                    && height(concert, h) == new_height
                    && own.is_some_and(|o| match o.string_fret {
                        Some(_) => clash(o, h),
                        None => clash(&changed, h),
                    })
            });
            adopt(event, &chain, &changed);
        })?;
        if double {
            return Err("Ton bereits im Akkord.".into());
        }
        Ok(())
    })
}

/// Entfernt einen Kopf, macht den letzten zur Pause oder löscht die Pause.
/// Ohne Tonhöhe verschwindet der ganze Einsatz.
/// `one` nennt Höhe und Platz eines Kopfs, ohne ihn verschwindet der Einsatz.
pub(super) fn erase(
    session: &mut DocumentSession,
    place: Place,
    one: Option<(i8, Option<usize>)>,
) -> Result<()> {
    let names = ("event.delete", "Ereignis löschen", "Delete event");
    run(session, names, |work| {
        let event = work.chosen(place)?;
        let (bar, _) = work.grid.locate(place.slot)?;
        if let (EventKind::Chord { heads }, Some((pitch, meant))) = (&event.kind, one) {
            let concert = work.concert(place.lane, place.slot);
            let single = heads.len() == 1;
            let own = |h: &&NoteHead| single || height(concert, h) == i32::from(pitch);
            let meant = meant.and_then(|i| heads.get(i)).filter(own);
            let head = meant.or_else(|| heads.iter().find(own));
            let head = head.ok_or("Kein Notenkopf")?;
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
        let group = event.tuplet_ids.last().copied();
        if let [outer, .., inner] = event.tuplet_ids[..] {
            let spans = work.spans(place.lane, bar)?;
            let others = |group: ObjectId| {
                let own = spans
                    .iter()
                    .filter(move |s| s.2.tuplet_ids.contains(&group));
                own.filter(|s| s.2.id() != id && matches!(s.2.kind, EventKind::Chord { .. }))
                    .count()
            };
            if others(outer) == 0 {
                work.edit
                    .events_mut(place.lane, bar)?
                    .retain(|e| !e.tuplet_ids.contains(&outer));
                return Ok(());
            }
            if others(inner) == 0 {
                // Die leere innere Gruppe wird eine Pause der äußeren.
                let own: Vec<_> = spans
                    .iter()
                    .filter(|s| s.2.tuplet_ids.contains(&inner))
                    .collect();
                let (start, end) = (own[0].0, own[own.len() - 1].1);
                let parent = event.tuplet_ids[event.tuplet_ids.len() - 2];
                let chain = work.chain(parent);
                let parts = split(work.written(place, end - start, &chain)?, false)?;
                work.edit
                    .events_mut(place.lane, bar)?
                    .retain(|e| !e.tuplet_ids.contains(&inner));
                let mut at = start;
                for part in parts {
                    let slot = Place { slot: at, ..place };
                    work.put(slot, part, &[], Some(parent))?;
                    at += work.sounding(place, TickGrid::value(part.0, part.1)?, &chain)?;
                }
                return Ok(());
            }
        }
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
                let name = named(shape_of(work.score, group).unwrap_or(TRIPLET));
                let text = format!("Pausen einer {name} bleiben, solange sie Töne enthält.");
                return Err(text.into());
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
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;
    const V: u64 = U as u64;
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
        put(&mut e, 36 * U, 1, -4, Value::Null);
        put(&mut e, 48 * U, 2, -5, Value::Null);
        let view = put(&mut e, 54 * U, 3, -6, Value::Null);
        assert_eq!(
            rhythm(&view),
            [
                (0, 36 * V),
                (36 * V, 12 * V),
                (48 * V, 6 * V),
                (54 * V, 3 * V)
            ]
        );
        assert_eq!(
            sound(&e),
            [
                (0, 16560, 60),
                (18000, 23520, 62),
                (24000, 26760, 64),
                (27000, 28380, 65)
            ]
        );
        let short =
            json!({"op":"insert","staff":0,"slot":60 * U,"pitch":1,"length":-6,"dotted":true});
        assert!(ask(&mut e, short)["error"].is_string());
        round_trip(&mut e);
    }

    /// Ein Wert über den Taktstrich wird geteilt, gebunden und erklingt einmal.
    #[test]
    fn long_values_cross_the_barline_as_one_sound() {
        let mut e = Editor::new().unwrap();
        let empty = ok(&mut e, json!({"op":"state"}));
        let view = put(&mut e, 7 * E, 0, -1, json!({"dotted":true}));
        assert_eq!(
            rhythm(&view),
            [
                (168 * V, 24 * V),
                (192 * V, (120 - 24) * V),
                (288 * V, 24 * V)
            ]
        );
        assert_eq!(view["events"][0]["tied"], true);
        assert_eq!(view["events"][2]["held"], true);
        assert_eq!(sound(&e), [(84000, 155040, 60)]);
        // Tonhöhe, weitere Töne und Löschen gelten für die ganze Kette.
        let view = ok(
            &mut e,
            json!({"op":"move","staff":0,"slot":192 * U,"pitch":0,"delta":1}),
        );
        for i in 0..3 {
            assert_eq!(view["events"][i]["pitches"], json!([1]));
        }
        put(&mut e, 192 * U, 3, -2, Value::Null);
        assert_eq!(sound(&e), [(84000, 155040, 62), (84000, 155040, 65)]);
        ok(
            &mut e,
            json!({"op":"erase","staff":0,"slot":288 * U,"pitch":1}),
        );
        assert_eq!(sound(&e), [(84000, 155040, 65)]);
        // Kürzen löst nur die betroffene Bindung.
        ok(
            &mut e,
            json!({"op":"resize","staff":0,"slot":168 * U,"length":-4}),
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
        put(&mut e, 48 * U, 0, -2, Value::Null);
        put(&mut e, 96 * U, 1, -2, Value::Null);
        let tie = |slot: usize| json!({"op":"tie","staff":0,"slot":slot,"length":-2});
        ok(&mut e, tie(0));
        assert_eq!(sound(&e), [(0, 46080, 60), (48000, 70080, 62)]);
        ok(&mut e, tie(0));
        assert_eq!(sound(&e).len(), 3);
        assert!(ask(&mut e, tie(48 * U))["error"].is_string());
        assert!(ask(&mut e, tie(168 * U))["error"].is_string());
        // Hinter dem letzten Ton hängt derselbe Ton gebunden an.
        let view = ok(&mut e, tie(144 * U));
        assert_eq!(rhythm(&view)[3], (144 * V, 48 * V));
        assert_eq!(sound(&e)[2], (48000, 94080, 62));
        // Transponieren verlangt weiterhin die ganze Kette.
        let part = json!({"op":"transpose","staff":0,"slot":96 * U,"last":96 * U,"number":2,
            "quality":"major","preview":true});
        assert!(ask(&mut e, part)["problem"]["cause"].is_string());
    }

    /// MS-104: drei Achtel im Verhältnis 3 zu 2 belegen ein Viertel.
    #[test]
    fn triplets_fill_a_quarter_exactly() {
        let mut e = Editor::new().unwrap();
        let view = put(&mut e, 0, 0, -3, json!({"triplet":true}));
        assert_eq!(
            rhythm(&view),
            [(0, 16 * V), (16 * V, 16 * V), (32 * V, 16 * V)]
        );
        put(&mut e, 16 * U, 1, -3, Value::Null);
        put(&mut e, 32 * U, 2, -3, Value::Null);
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
        ok(
            &mut e,
            json!({"op":"copy","staff":0,"slot":0,"last":32 * U}),
        );
        assert!(
            ask(
                &mut e,
                json!({"op":"copy","staff":0,"slot":0,"last":16 * U})
            )["error"]
                .is_string()
        );
        let view = ok(
            &mut e,
            json!({"op":"paste","staff":0,"slot":48 * U,"scale":0}),
        );
        assert_eq!(
            rhythm(&view)[3..],
            [(48 * V, 16 * V), (64 * V, 16 * V), (80 * V, 16 * V)]
        );
        let view = ok(
            &mut e,
            json!({"op":"paste","staff":0,"slot":96 * U,"scale":-1}),
        );
        assert_eq!(
            rhythm(&view)[6..],
            [(96 * V, 8 * V), (104 * V, 8 * V), (112 * V, 8 * V)]
        );
        let view = ok(
            &mut e,
            json!({"op":"shift","staff":0,"slot":96 * U,"last":112 * U,"target":192 * U}),
        );
        assert_eq!(
            rhythm(&view)[6..],
            [(192 * V, 8 * V), (200 * V, 8 * V), (208 * V, 8 * V)]
        );
        assert_eq!(e.session.document().scores[0].tuplets.len(), 3);
        ok(
            &mut e,
            json!({"op":"cut","staff":0,"slot":192 * U,"last":208 * U}),
        );
        assert_eq!(e.session.document().scores[0].tuplets.len(), 2);
        round_trip(&mut e);
    }

    /// MS-105: Quintole, Septole, Nonole und freie Verhältnisse sind genau.
    #[test]
    fn divisions_by_five_seven_and_nine_are_exact() {
        const Q: usize = 2 * E;
        let mut e = Editor::new().unwrap();
        // Fünf Sechzehntel in einem Viertel, 120 Schläge je Minute.
        let view = put(&mut e, 0, 0, -4, json!({"tuplet":[5,4]}));
        assert_eq!(view["events"].as_array().unwrap().len(), 5);
        assert_eq!(view["events"][0]["ratio"], json!([5, 4]));
        for i in 1..5 {
            put(&mut e, i * Q / 5, i as i64, -4, Value::Null);
        }
        let starts = |e: &Editor| -> Vec<u64> { sound(e).iter().map(|n| n.0).collect() };
        assert_eq!(starts(&e), [0, 4800, 9600, 14_400, 19_200]);
        // Sieben Sechzehntel auf dem Platz von fünf enden nach 5/16.
        let view = put(&mut e, 2 * Q, 0, -4, json!({"tuplet":[7,5]}));
        let last = &view["events"][11];
        let end = |n: &Value| n["slot"].as_u64().unwrap() + n["ticks"].as_u64().unwrap();
        assert_eq!(end(last), (2 * Q + 5 * Q / 4) as u64);
        // Ein Viertel wird geteilt, neu geteilt und zurückgeführt.
        put(&mut e, 4 * Q, 3, -2, Value::Null);
        let split = |ratio: Value| json!({"op":"triplet","staff":0,"slot":4 * Q,"tuplet":ratio});
        let own = |view: &Value| {
            let events = view["events"].as_array().unwrap().iter();
            let own = events.filter(|n| n["slot"].as_u64() >= Some(4 * Q as u64));
            own.map(|n| n["length"].as_i64().unwrap())
                .collect::<Vec<_>>()
        };
        assert_eq!(own(&ok(&mut e, split(json!([7, 4])))), [-4; 7]);
        assert_eq!(own(&ok(&mut e, split(json!([9, 8])))), [-5; 9]);
        assert_eq!(own(&ok(&mut e, split(json!([6, 4])))), [-4; 6]);
        assert_eq!(own(&ok(&mut e, split(json!([6, 4])))), [-2]);
        assert!(ask(&mut e, split(json!([2, 3])))["error"].is_string());
        // Ein punktiertes Viertel trägt eine Duole aus Achteln.
        ok(
            &mut e,
            json!({"op":"resize","staff":0,"slot":4 * Q,"length":-2,"dotted":true}),
        );
        assert_eq!(own(&ok(&mut e, split(json!([2, 3])))), [-3; 2]);
        // Elf teilt das Raster nicht, der Zustand bleibt.
        let before = e.session.revision();
        assert!(
            ask(&mut e, split(json!([11, 8])))["error"]
                .as_str()
                .unwrap()
                .contains("statt")
        );
        assert_eq!(e.session.revision(), before);
        // Ein längerer Wert verdrängt Pausen seiner Gruppe.
        put(&mut e, 8 * Q, 3, -4, json!({"tuplet":[5,4]}));
        let long = json!({"op":"resize","staff":0,"slot":8 * Q,"length":-3});
        let view = ok(&mut e, long);
        let ticks = view["events"].as_array().unwrap().iter();
        let ticks = ticks.filter(|n| n["slot"].as_u64() >= Some(8 * Q as u64));
        let ticks: Vec<_> = ticks.map(|n| n["ticks"].as_u64().unwrap()).collect();
        assert_eq!(ticks, [2, 1, 1, 1].map(|n| n * (Q / 5) as u64));
        e.session.document().validate().unwrap();
        // Zahl und Klammer ändern nur das Bild.
        let times = starts(&e);
        for change in [json!({"number":"Ratio"}), json!({"bracket":false})] {
            let mut request = json!({"op":"tupletnumber","staff":0,"slot":0});
            for (key, value) in change.as_object().unwrap() {
                request[key] = value.clone();
            }
            ok(&mut e, request);
        }
        let look = &e.session.document().scores[0].tuplets[0];
        assert_eq!(
            (look.number_format, look.bracket),
            (TupletNumberFormat::Ratio, TupletBracket::Hide)
        );
        assert_eq!(starts(&e), times);
        // MusicXML behält Verhältnis, Dauer und Bild.
        let text = super::super::musicxml::export(e.session.document()).unwrap();
        let (back, report) =
            super::super::musicxml::import(&velin_format::xml::parse(&text).unwrap()).unwrap();
        assert!(report.is_empty(), "{report:?}");
        assert_eq!(starts(&back), times);
        let ratios = |e: &Editor| {
            let all = e.session.document().scores[0].tuplets.iter();
            all.map(|t| {
                (
                    t.ratio.actual(),
                    t.ratio.normal(),
                    t.number_format,
                    t.bracket,
                )
            })
            .collect::<Vec<_>>()
        };
        assert_eq!(ratios(&back), ratios(&e));
    }
    #[test]
    fn values_inside_a_triplet_keep_its_length() {
        let mut e = Editor::new().unwrap();
        put(&mut e, 0, 0, -2, Value::Null);
        let toggle = json!({"op":"triplet","staff":0,"slot":0});
        let view = ok(&mut e, toggle.clone());
        assert_eq!(
            rhythm(&view),
            [(0, 16 * V), (16 * V, 16 * V), (32 * V, 16 * V)]
        );
        // Triolenviertel verschluckt eine Pause, der Rest bleibt stehen.
        let resize = |length: i8| json!({"op":"resize","staff":0,"slot":0,"length":length});
        let view = ok(&mut e, resize(-2));
        assert_eq!(rhythm(&view), [(0, 32 * V), (32 * V, 16 * V)]);
        let view = ok(&mut e, resize(-4));
        assert_eq!(
            rhythm(&view),
            [
                (0, 8 * V),
                (8 * V, 8 * V),
                (16 * V, 16 * V),
                (32 * V, 16 * V)
            ]
        );
        // Mehr, als die Triole fasst, löst sie auf.
        let view = ok(&mut e, resize(-1));
        assert_eq!(rhythm(&view), [(0, 96 * V)]);
        ok(&mut e, json!({"op":"undo"}));
        put(&mut e, 32 * U, 4, -3, Value::Null);
        assert!(ask(&mut e, toggle.clone())["error"].is_string());
        // Ein Haltebogen füllt eine Pause der Triole.
        let tie = |slot: usize| json!({"op":"tie","staff":0,"slot":slot,"length":-3});
        ok(&mut e, tie(8 * U));
        ok(&mut e, tie(16 * U));
        assert_eq!(sound(&e), [(0, 15360, 60), (16000, 23360, 67)]);
        ok(&mut e, json!({"op":"undo"}));
        ok(&mut e, json!({"op":"undo"}));
        let rest = json!({"op":"erase","staff":0,"slot":16 * U,"pitch":0});
        assert!(ask(&mut e, rest)["error"].is_string());
        ok(
            &mut e,
            json!({"op":"erase","staff":0,"slot":32 * U,"pitch":4}),
        );
        let view = ok(&mut e, toggle);
        assert_eq!(rhythm(&view), [(0, 48 * V)]);
        assert!(e.session.document().scores[0].tuplets.is_empty());
        // Über den Taktstrich beginnt keine Triole.
        let late =
            json!({"op":"insert","staff":0,"slot":168 * U,"pitch":0,"length":-3,"triplet":true});
        assert!(ask(&mut e, late)["error"].is_string());
    }

    #[test]
    fn rests_change_their_length_like_notes() {
        let resize = |slot: usize, length: i8, dotted: u8| json!({"op":"resize","staff":0,"slot":slot,"length":length,"dotted":dotted,"rest":true});
        let mut e = Editor::new().unwrap();
        put(&mut e, 0, 1, -2, Value::Null);
        put(&mut e, 144 * U, 2, -2, Value::Null);
        let note = (0, 48 * V);
        let last = (144 * V, 48 * V);
        // Die Pause füllt nur eine Lücke und bekommt jetzt einen eigenen Wert.
        let view = ok(&mut e, resize(48 * U, -3, 0));
        assert_eq!(rhythm(&view), [note, (48 * V, 24 * V), last]);
        // Danach ändert sie sich wie jeder Einsatz, auch mit Punkt.
        let view = ok(&mut e, resize(48 * U, -2, 1));
        assert_eq!(rhythm(&view), [note, (48 * V, 72 * V), last]);
        // Verlängert verdrängt sie die nächste Note, ein Schritt zurück bringt sie wieder.
        let view = ok(&mut e, resize(48 * U, -1, 1));
        assert_eq!(rhythm(&view), [note, (48 * V, 144 * V)]);
        let view = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(rhythm(&view)[2], last);
        // Über den Taktstrich entstehen zwei Pausen, auch aus einer Lücke.
        ok(&mut e, json!({"op":"undo"}));
        ok(&mut e, json!({"op":"undo"}));
        let view = ok(&mut e, resize(96 * U, 0, 0));
        assert_eq!(rhythm(&view), [note, (96 * V, 96 * V), (192 * V, 96 * V)]);
        ok(&mut e, json!({"op":"undo"}));
        let gap = json!({"op":"resize","staff":0,"slot":48 * U,"length":-3});
        assert!(ask(&mut e, gap)["error"].is_string());
        assert!(ask(&mut e, resize(24 * U, -3, 0))["error"].is_string());
    }
    #[test]
    fn longer_values_overwrite_what_is_in_the_way() {
        let resize = |slot: usize, length: i8, dotted: u8| json!({"op":"resize","staff":0,"slot":slot,"length":length,"dotted":dotted});
        let mut e = Editor::new().unwrap();
        for beat in 0..8 {
            put(&mut e, beat * 48 * U, beat as i64, -2, Value::Null);
        }
        // Eine Halbe verdrängt genau die nächste Viertel.
        let view = ok(&mut e, resize(0, -1, 0));
        assert_eq!(rhythm(&view)[..2], [(0, 96 * V), (96 * V, 48 * V)]);
        // Eine punktierte Viertel lässt vom Rest der dritten eine Achtelpause.
        ok(&mut e, json!({"op":"undo"}));
        let view = ok(&mut e, resize(0, -2, 1));
        assert_eq!(
            rhythm(&view)[..3],
            [(0, 72 * V), (72 * V, 24 * V), (96 * V, 48 * V)]
        );
        assert_eq!(view["events"][1]["pitches"], json!([]));
        ok(&mut e, json!({"op":"undo"}));
        // Über den Taktstrich klingt der Ton gebunden weiter.
        ok(&mut e, resize(144 * U, -1, 0));
        let heard = sound(&e);
        assert_eq!(heard[3], (72000, 118_080, 65));
        assert_eq!(heard.len(), 7);
        ok(&mut e, json!({"op":"undo"}));
        // Eine Triole im Weg weicht ganz, auch wenn der Wert vorher endet.
        ok(&mut e, json!({"op":"triplet","staff":0,"slot":48 * U}));
        let view = ok(&mut e, resize(0, -2, 1));
        assert_eq!(
            rhythm(&view)[..3],
            [(0, 72 * V), (72 * V, 24 * V), (96 * V, 48 * V)]
        );
        assert!(e.session.document().scores[0].tuplets.is_empty());
        round_trip(&mut e);
        // In der Triole verdrängt der zweite Ton den dritten, mehr geht nicht.
        let mut e = Editor::new().unwrap();
        for i in 0..3 {
            put(&mut e, i * 16 * U, i as i64, -3, json!({"triplet":true}));
        }
        let view = ok(&mut e, resize(16 * U, -1, 0));
        assert_eq!(rhythm(&view), [(0, 16 * V), (16 * V, 32 * V)]);
        assert!(ask(&mut e, resize(16 * U, 0, 0))["error"].is_string());
    }
    #[test]
    fn a_dense_full_length_piece_stays_editable() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":256,"meter":"4/4","title":"Dicht"}),
        );
        for i in 0..16 {
            put(&mut e, i * 12 * U, i as i64 % 7, -4, Value::Null);
        }
        for bar in [1, 2, 4, 8, 16, 32, 64, 128] {
            let last = (bar * 192 - 12) * U;
            ok(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":last}));
            ok(&mut e, json!({"op":"paste","staff":0,"slot":bar * 192 * U}));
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
            put(&mut e, 144 * U, 0, -1, Value::Null);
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
        put(&mut e, 48 * U, 4, -2, Value::Null);
        ok(
            &mut e,
            json!({"op":"tie","staff":0,"slot":96 * U,"length":-2}),
        );
        let before = ok(&mut e, json!({"op":"state"}));
        let into = json!({"op":"shift","staff":0,"slot":0,"last":96 * U,"into":1});
        let after = ok(&mut e, into);
        assert_eq!(after["selection"]["voice"], 1);
        assert!(voice(&after, 0).is_empty());
        for (old, new) in voice(&before, 0).iter().zip(voice(&after, 1)) {
            for key in ["slot", "ticks", "pitches", "tied", "held", "triplet"] {
                assert_eq!(old[key], new[key], "{key}");
            }
        }
        // Belegte Zeit in der Zielstimme bleibt geschützt.
        put(&mut e, 48 * U, 7, -2, Value::Null);
        let clash = json!({"op":"shift","staff":0,"voice":1,"slot":48 * U,"last":96 * U,"into":0});
        let reply = e.request(clash.to_string().as_bytes());
        assert!(reply["error"].as_str().unwrap().contains("belegt"));
        // Die Zwischenablage setzt in jede Stimme ein.
        ok(
            &mut e,
            json!({"op":"copy","staff":0,"voice":1,"slot":0,"last":96 * U}),
        );
        let pasted = ok(
            &mut e,
            json!({"op":"paste","staff":1,"voice":3,"slot":192 * U}),
        );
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
                    json!({"op":"insert","staff":0,"voice":voice,"slot":192 * bar * U,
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
        ok(&mut e, enter(48 * U, json!([61]), "flats"));
        let view = ok(&mut e, enter(96 * U, json!([60, 61]), ""));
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
        assert_eq!(view["events"][0]["ticks"], 48 * U);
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
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;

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
        for (slot, pitch, length) in [(0, 0, -2), (0, 2, -2), (48 * U, 4, -2), (144 * U, 7, -1)] {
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
            json!({"op":"nudge","staff":0,"slot":0,"last":144 * U,"down":true}),
        );
        assert_eq!(sounds(&e), [vec![59, 64], vec![66], vec![71], vec![71]]);
        let bad = json!({"op":"nudge","staff":0,"slot":96 * U,"down":true}).to_string();
        assert!(e.request(bad.as_bytes()).get("error").is_some());
    }
}
