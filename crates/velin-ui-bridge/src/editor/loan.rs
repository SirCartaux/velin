//! Einzelne Zeichen in der Zwischenablage: Sie lösen sich von ihrer Note oder
//! Zeitstelle und kommen an jede andere.
use super::*;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use velin_command::SetMarksCommand;
use velin_model::{Mark, MarkAnchor, MarkKind, MarkScope, ObjectId, Score, Staff, TimeAnchor};

/// Ein Ton im Stück: Zeile, Stimme, Beginn und Platz im Akkord von unten.
type Spot = (usize, usize, usize, usize);
/// Ein kopiertes Zeichen mit seiner alten Lage.
#[derive(Serialize, Deserialize)]
struct Sign {
    /// Zeile, sofern das Zeichen nicht für alle gilt.
    staff: Option<usize>,
    voice: usize,
    from: usize,
    to: usize,
    /// Zeile des zweiten Endes.
    other: usize,
    heads: (usize, usize),
    /// Kam nur mit seinem Akkordsymbol mit.
    bound: bool,
    mark: Mark,
}
/// Ein gewählter Vorschlagskopf.
#[derive(Deserialize)]
pub(super) struct Small {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    side: u8,
    note: usize,
    #[serde(default)]
    head: usize,
}
/// Die kleinen Noten vor oder hinter einer Note.
#[derive(Serialize, Deserialize)]
struct Flock {
    lane: Lane,
    from: usize,
    placement: GracePlacement,
    slashed: bool,
    kit: bool,
    transposition: Transposition,
    notes: Vec<GraceNote>,
}
#[derive(Default, Serialize, Deserialize)]
pub(super) struct Loan {
    signs: Vec<Sign>,
    flocks: Vec<Flock>,
}
/// Zielstelle, bei mehreren Noten mit dem letzten Einsatz.
#[derive(Deserialize)]
pub(super) struct Stick {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    last: Option<usize>,
}
fn free(kind: MarkKind) -> bool {
    !matches!(
        kind,
        MarkKind::Tie
            | MarkKind::TieIn
            | MarkKind::RestBreak
            | MarkKind::BarRepeat
            | MarkKind::TwoNoteTremolo
    )
}
fn ranked(heads: &[NoteHead]) -> Vec<&NoteHead> {
    let mut own: Vec<_> = heads.iter().collect();
    own.sort_by_key(|h| h.sounding.semitones());
    own
}
/// Wo Einsätze und Köpfe liegen.
fn spots(score: &Score, grid: &TickGrid<'_>) -> Result<HashMap<ObjectId, Spot>> {
    let mut all = HashMap::new();
    for (staff, line) in score.staves().enumerate() {
        for (bar, measure) in line.measures.iter().enumerate() {
            for event in measure.voices.voices.iter().flatten() {
                let slot = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                let voice = event.voice.index();
                all.insert(event.id(), (staff, voice, slot, 0));
                if let EventKind::Chord { heads } = &event.kind {
                    for (i, head) in ranked(heads).into_iter().enumerate() {
                        all.insert(head.id(), (staff, voice, slot, i));
                    }
                }
            }
        }
    }
    Ok(all)
}
fn staff_of(score: &Score, scope: MarkScope) -> Option<usize> {
    let mut lines = score.staves();
    match scope {
        MarkScope::Instrument { instrument_id } => {
            lines.position(|s| s.owner_instrument == instrument_id)
        }
        MarkScope::Staff { staff_id } | MarkScope::Voice { staff_id, .. } => {
            lines.position(|s| s.id() == staff_id)
        }
        MarkScope::Default => None,
    }
}
impl Loan {
    pub(super) fn marks(&self) -> impl Iterator<Item = &Mark> {
        self.signs.iter().map(|s| &s.mark)
    }
    pub(super) fn marks_mut(&mut self) -> impl Iterator<Item = &mut Mark> {
        self.signs.iter_mut().map(|s| &mut s.mark)
    }
    /// Hält ein Ausschnitt von außen zusammen?
    pub(super) fn is_sound(&self, limit: usize) -> bool {
        let signs = self.signs.iter().all(|s| {
            let rows = s.staff.unwrap_or(0).max(s.other) < limit;
            rows && s.voice < 4 && s.from <= s.to && s.to <= limit
        });
        let flocks = self.flocks.iter().all(|f| {
            let place = f.lane.staff < limit && f.lane.voice < 4 && f.from <= limit;
            place && !f.notes.is_empty()
        });
        signs && flocks
    }
    pub(super) fn count(&self) -> usize {
        self.signs.iter().filter(|s| !s.bound).count() + self.small()
    }
    /// Anzahl kleiner Noten.
    pub(super) fn small(&self) -> usize {
        self.flocks.iter().map(|f| f.notes.len()).sum()
    }
    /// Steht nur ein Zeichen oder eine Gruppe bereit?
    fn single(&self) -> bool {
        self.signs.iter().filter(|s| !s.bound).count() + self.flocks.len() == 1
    }
    fn flocks(score: &Score, grid: &TickGrid<'_>, small: &[Small]) -> Result<Vec<Flock>> {
        let mut groups: BTreeMap<_, BTreeMap<usize, BTreeSet<usize>>> = BTreeMap::new();
        for own in small {
            let key = (own.lane.staff, own.lane.voice, own.slot, own.side.min(1));
            let notes = groups.entry(key).or_default();
            notes.entry(own.note).or_default().insert(own.head);
        }
        let mut flocks = Vec::new();
        for ((staff, voice, from, side), wanted) in groups {
            let lost = "Diesen Vorschlag gibt es nicht mehr.";
            let lane = Lane { staff, voice };
            let (bar, offset) = grid.locate(from)?;
            let line = score.staff_at(staff).ok_or(lost)?;
            let event = lane.at(line, bar)?.iter().find(|e| e.offset == offset);
            let placement = match side {
                0 => GracePlacement::Before,
                _ => GracePlacement::After,
            };
            let all = event.ok_or(lost)?.grace.iter();
            let all: Vec<_> = all.filter(|g| g.placement == placement).collect();
            let notes: Vec<_> = all.iter().flat_map(|g| &g.notes).collect();
            let mut own = Vec::new();
            for (at, heads) in wanted {
                let mut note = (*notes.get(at).ok_or(lost)?).clone();
                let mut i = 0;
                note.heads.retain(|_| {
                    i += 1;
                    heads.contains(&(i - 1))
                });
                if note.heads.is_empty() {
                    return Err(lost.into());
                }
                own.push(note);
            }
            flocks.push(Flock {
                lane,
                from,
                placement,
                slashed: all.first().is_some_and(|g| g.slashed),
                kit: score.instrument_at(staff).is_some_and(|i| i.kit.is_some()),
                transposition: score.transposition_at(staff, bar),
                notes: own,
            });
        }
        Ok(flocks)
    }
    /// Setzt kleine Noten an andere Noten und ersetzt, was dort auf derselben
    /// Seite steht. Meldet, ob es eine passende Note gab.
    fn settle(
        &self,
        session: &mut DocumentSession,
        wish: &Stick,
        (base, top, voices): (usize, usize, bool),
        range: Option<usize>,
    ) -> Result<bool> {
        let mut hit = false;
        let names = (
            "note.grace_paste",
            "Vorschlag einsetzen",
            "Paste grace notes",
        );
        notes::run(session, names, |work| {
            for flock in &self.flocks {
                let lane = Lane {
                    staff: wish.lane.staff + flock.lane.staff - top,
                    voice: if voices {
                        wish.lane.voice
                    } else {
                        flock.lane.voice
                    },
                };
                if work.score.staff_at(lane.staff).is_none() {
                    return Err("Unter dieser Zeile fehlt eine weitere.".into());
                }
                let at = wish.slot + flock.from - base;
                let chords = links::chords(work.score, &work.grid, lane)?;
                let last = range.unwrap_or(at);
                for chord in chords.iter().filter(|c| (at..=last).contains(&c.0)) {
                    let place = notes::Place {
                        lane,
                        slot: chord.0,
                    };
                    let kit = work.kit(lane);
                    if flock.kit != kit.is_some() {
                        return Err(
                            "Zwischen Schlagwerk und anderen Instrumenten lassen sich Vorschläge nicht kopieren."
                                .into(),
                        );
                    }
                    let bar = work.grid.locate(chord.0)?.0;
                    let to = work.score.transposition_at(lane.staff, bar);
                    let mut group = GraceGroup::new(id()?, flock.placement);
                    group.slashed = flock.slashed;
                    for old in &flock.notes {
                        let own = id()?;
                        let mut heads = Vec::new();
                        if let Some(kit) = kit {
                            // Im Schlagwerk wiederholt er den Schlag seiner Note.
                            let ranked = ranked(chord.3);
                            let main = ranked.last().ok_or("Kein Notenkopf")?;
                            let mut head = work.head(place, own, main.written)?;
                            let stroke = kit.matching(main).ok_or("Unbekannter Schlag")?;
                            stroke.apply(&mut head);
                            heads.push(head);
                        } else {
                            for head in &old.heads {
                                let written =
                                    velin_notation::rewrite(head.written, flock.transposition, to)?;
                                heads.push(work.head(place, own, written)?);
                            }
                        }
                        let value = old.base_value;
                        group
                            .notes
                            .push(GraceNote::new(own, value, old.dots, heads, work.order)?);
                    }
                    let event = work.event_mut(place)?;
                    event.grace.retain(|g| g.placement != flock.placement);
                    event.grace.push(group);
                    hit = true;
                }
            }
            Ok(())
        })?;
        Ok(hit)
    }
    pub(super) fn take(score: &Score, ids: &[String], small: &[Small]) -> Result<Self> {
        let grid = TickGrid::new(score)?;
        let flocks = Self::flocks(score, &grid, small)?;
        let all = spots(score, &grid)?;
        let mut signs = Vec::new();
        for id in &grip::with_symbols(score, ids) {
            let mark = score.marks.iter().find(|m| m.id().to_string() == *id);
            let mark = mark
                .filter(|m| free(m.kind))
                .ok_or("Dieses Zeichen gehört zu seinem Takt und lässt sich nicht kopieren.")?;
            let lost = "Dieses Zeichen hat keine Note mehr.";
            let find = |id: ObjectId| all.get(&id).copied().ok_or(lost);
            let (a, b) = match mark.anchor {
                MarkAnchor::Event { event_id: id } | MarkAnchor::Head { head_id: id } => {
                    (find(id)?, find(id)?)
                }
                MarkAnchor::EventRange { first, last } => (find(first)?, find(last)?),
                MarkAnchor::TwoHeads { first, second } => (find(first)?, find(second)?),
                MarkAnchor::Position { time } => {
                    let at = grid.position(time)?;
                    ((0, 0, at, 0), (0, 0, at, 0))
                }
                MarkAnchor::TimeSpan { start, end } => (
                    (0, 0, grid.position(start)?, 0),
                    (0, 0, grid.position(end)?, 0),
                ),
            };
            let timed = matches!(
                mark.anchor,
                MarkAnchor::Position { .. } | MarkAnchor::TimeSpan { .. }
            );
            let staff = if timed {
                staff_of(score, mark.scope)
            } else {
                Some(a.0)
            };
            signs.push(Sign {
                staff,
                voice: a.1,
                from: a.2,
                to: b.2,
                other: if timed { staff.unwrap_or(0) } else { b.0 },
                heads: (a.3, b.3),
                bound: !ids.contains(id),
                mark: mark.clone(),
            });
        }
        if signs.is_empty() && flocks.is_empty() {
            return Err("Wähle zuerst ein Zeichen.".into());
        }
        Ok(Self { signs, flocks })
    }
    pub(super) fn stick(&self, session: &mut DocumentSession, wish: &Stick) -> Result<()> {
        if wish.slot >= TickGrid::new(&session.document().scores[0])?.end() {
            return Err("Außerhalb des Stücks".into());
        }
        let froms = self.signs.iter().map(|s| s.from);
        let base = froms.chain(self.flocks.iter().map(|f| f.from)).min();
        let base = base.unwrap_or(0);
        let tops = self.signs.iter().filter_map(|s| s.staff);
        let top = tops.chain(self.flocks.iter().map(|f| f.lane.staff)).min();
        let top = top.unwrap_or(0);
        let voices = self.signs.iter().map(|s| s.voice);
        let voices = voices.chain(self.flocks.iter().map(|f| f.lane.voice));
        let voices = voices.collect::<BTreeSet<_>>().len() < 2;
        // Ein einzelnes Zeichen füllt den gewählten Bereich.
        let range = wish.last.filter(|l| *l > wish.slot && self.single());
        let mut hit = self.settle(session, wish, (base, top, voices), range)?;
        let score = &session.document().scores[0];
        let grid = TickGrid::new(score)?;
        let order = session.revision().get().checked_add(1);
        let order = order.ok_or("Revision zu groß")?;
        let lines: Vec<_> = score.staves().collect();
        let mut list = score.marks.clone();
        for sign in &self.signs {
            let row = wish.lane.staff + sign.staff.unwrap_or(top) - top;
            let line = *lines
                .get(row)
                .ok_or("Unter dieser Zeile fehlt eine weitere.")?;
            let lane = Lane {
                staff: row,
                voice: if voices { wish.lane.voice } else { sign.voice },
            };
            let at = wish.slot + sign.from - base;
            if at < grid.end() && !grip::suits(score, row, grid.locate(at)?.0, &sign.mark) {
                continue;
            }
            let chords = links::chords(score, &grid, lane)?;
            let own: Vec<_> = match range {
                Some(last) => {
                    let own = chords.iter().filter(|c| (at..=last).contains(&c.0));
                    own.collect()
                }
                None => chords.iter().filter(|c| c.0 == at).collect(),
            };
            let time = |at: usize| -> Result<TimeAnchor> { Ok(grid.anchor(at)?) };
            let mut anchors = Vec::new();
            match sign.mark.anchor {
                MarkAnchor::Event { .. } => {
                    let own = own.iter().map(|c| c.2.id());
                    anchors.extend(own.map(|event_id| MarkAnchor::Event { event_id }));
                }
                MarkAnchor::Head { .. } => anchors.extend(own.iter().filter_map(|c| {
                    let heads = ranked(c.3);
                    let head = heads.get(sign.heads.0.min(heads.len().checked_sub(1)?))?;
                    Some(MarkAnchor::Head { head_id: head.id() })
                })),
                MarkAnchor::EventRange { .. } if sign.mark.kind == MarkKind::Arpeggio => {
                    // Über mehrere Zeilen reicht die Welle auch am Ziel.
                    let wide = sign.other - sign.staff.unwrap_or(0).min(sign.other);
                    let same = lines
                        .get(row + wide)
                        .filter(|l| wide > 0 && l.owner_instrument == line.owner_instrument);
                    let below = match same {
                        Some(_) => {
                            let staff = row + wide;
                            links::chords(score, &grid, Lane { staff, ..lane })?
                        }
                        None => Vec::new(),
                    };
                    anchors.extend(own.iter().map(|c| {
                        let last = below.iter().find(|b| b.0 == c.0).unwrap_or(c);
                        MarkAnchor::EventRange {
                            first: c.2.id(),
                            last: last.2.id(),
                        }
                    }));
                }
                MarkAnchor::EventRange { .. } | MarkAnchor::TwoHeads { .. } => {
                    let first = chords.iter().find(|c| c.0 == at);
                    let far = at + (sign.to - sign.from.min(sign.to)).max(1);
                    let last = match range {
                        Some(_) if sign.mark.kind == MarkKind::Slur => own.last().copied(),
                        _ if sign.mark.kind == MarkKind::Slur => chords.iter().find(|c| c.0 >= far),
                        _ => chords.iter().find(|c| c.0 > at),
                    };
                    let Some((a, b)) = first.zip(last).filter(|(a, b)| a.0 < b.0) else {
                        return Err("Dahinter fehlt eine zweite Note.".into());
                    };
                    let head = |heads: &[NoteHead], i: usize| {
                        let heads = ranked(heads);
                        heads[i.min(heads.len() - 1)].id()
                    };
                    let tone = |heads: &[NoteHead], i: usize| {
                        let heads = ranked(heads);
                        heads[i.min(heads.len() - 1)].sounding
                    };
                    if matches!(sign.mark.anchor, MarkAnchor::TwoHeads { .. })
                        && tone(a.3, sign.heads.0) == tone(b.3, sign.heads.1)
                    {
                        return Err("Zwischen gleichen Tönen gibt es keinen Übergang.".into());
                    }
                    anchors.push(match sign.mark.anchor {
                        MarkAnchor::TwoHeads { .. } => MarkAnchor::TwoHeads {
                            first: head(a.3, sign.heads.0),
                            second: head(b.3, sign.heads.1),
                        },
                        _ => MarkAnchor::EventRange {
                            first: a.2.id(),
                            last: b.2.id(),
                        },
                    });
                }
                MarkAnchor::TimeSpan { .. } => {
                    let end = match range {
                        Some(last) => {
                            let bar = grid.locate(last)?.0;
                            let mut all = lane.at(line, bar)?.iter();
                            let own = all.find(|e| {
                                TickGrid::ticks(e.offset)
                                    .is_ok_and(|t| grid.bounds()[bar] + t == last)
                            });
                            match own {
                                Some(event) => last + grid.duration(event)?,
                                None => grid.bounds()[bar + 1],
                            }
                        }
                        None => at + sign.to - sign.from,
                    };
                    let end = end.min(grid.end());
                    if at < end {
                        anchors.push(MarkAnchor::TimeSpan {
                            start: time(at)?,
                            end: time(end)?,
                        });
                    }
                }
                _ if at < grid.end() || sign.mark.kind == MarkKind::Dynamic => {
                    anchors.push(MarkAnchor::Position {
                        time: time(at.min(grid.end()))?,
                    });
                }
                _ => {}
            }
            for anchor in anchors {
                hit = true;
                let mut mark = block::copy(&sign.mark, anchor, line, order)?;
                if sign.mark.scope == MarkScope::Default {
                    mark.scope = MarkScope::Default;
                }
                if let MarkScope::Voice { staff_id, .. } = mark.scope {
                    mark.scope = MarkScope::Voice {
                        staff_id,
                        voice: VoiceNumber::new(u8::try_from(lane.voice)?)?,
                    };
                }
                put(&mut list, mark, &grid, score, line)?;
            }
        }
        if !hit {
            return Err("Wähle zuerst eine Note, an der das Zeichen stehen kann.".into());
        }
        if list != score.marks {
            session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
            expression::read(&session.document().scores[0], false)?;
        }
        Ok(())
    }
}
/// Fügt ein Zeichen ein und räumt weg, was sich mit ihm nicht verträgt.
fn put(
    list: &mut Vec<Mark>,
    mark: Mark,
    grid: &TickGrid<'_>,
    score: &Score,
    line: &Staff,
) -> Result<()> {
    let twin = |m: &Mark| {
        m.kind == mark.kind
            && m.anchor == mark.anchor
            && m.scope == mark.scope
            && m.parameters == mark.parameters
            && m.line == mark.line
    };
    if list.iter().any(twin) {
        return Ok(());
    }
    match mark.anchor {
        MarkAnchor::Event { .. } => {
            let lyric = |m: &Mark| match (&m.parameters, &mark.parameters) {
                (MarkParameters::Lyric(a), MarkParameters::Lyric(b)) => a.verse == b.verse,
                _ => false,
            };
            list.retain(|m| {
                m.anchor != mark.anchor
                    || match mark.kind {
                        MarkKind::Lyric => !lyric(m),
                        MarkKind::Symbol | MarkKind::Picture => true,
                        _ => signs::combine(m, &mark),
                    }
            });
        }
        MarkAnchor::EventRange { first, last } if mark.kind == MarkKind::Arpeggio => {
            list.retain(|m| match m.anchor {
                MarkAnchor::EventRange { first: a, last: b } if m.kind == mark.kind => {
                    ![a, b].iter().any(|e| [first, last].contains(e))
                }
                _ => true,
            });
        }
        MarkAnchor::TimeSpan { start, end } => {
            let (from, to) = (grid.position(start)?, grid.position(end)?);
            if let (MarkKind::OctaveLine, &MarkParameters::Numeric(by)) =
                (mark.kind, &mark.parameters)
            {
                let staff = score.staves().position(|s| s.id() == line.id());
                let staff = staff.ok_or("Notenzeile fehlt")?;
                spans::fits(score, grid, staff, (from, to), i8::try_from(by)?)?;
            }
            // Von diesen gilt immer nur eines. Das neue verkürzt das alte.
            if mark.kind != MarkKind::TechniqueLine {
                let mut left = Vec::with_capacity(list.len() + 1);
                for mut old in std::mem::take(list) {
                    if let MarkAnchor::TimeSpan { start: a, end: b } = old.anchor
                        && old.kind == mark.kind
                        && old.scope == mark.scope
                        && grid.position(a)? < to
                        && grid.position(b)? > from
                    {
                        if grid.position(a)? >= from {
                            continue;
                        }
                        old.anchor = MarkAnchor::TimeSpan {
                            start: a,
                            end: start,
                        };
                    }
                    left.push(old);
                }
                *list = left;
            }
        }
        // Der Griff des alten Akkords gilt für den neuen nicht mehr.
        _ => list.retain(|m| {
            !grip::belongs(m, &mark)
                && (m.kind != mark.kind
                    || m.anchor != mark.anchor
                    || m.scope != mark.scope
                    || mark.kind == MarkKind::Text)
        }),
    }
    list.push(mark);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    const Q: usize = 2 * TickGrid::EIGHTH;
    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply["error"].is_null(), "{command}: {}", reply["error"]);
        reply
    }
    fn full(e: &mut Editor, ensemble: &[&str]) {
        ok(
            e,
            json!({"op":"create","count":8,"meter":"4/4","title":"Zeichen","ensemble":ensemble}),
        );
        for staff in 0..2 {
            for beat in 0..16 {
                for pitch in [beat % 5, beat % 5 + 2] {
                    ok(
                        e,
                        json!({"op":"insert","staff":staff,"slot":beat * Q,"pitch":pitch,"length":-2}),
                    );
                }
            }
        }
    }
    fn say(e: &mut Editor, slot: usize, end: Option<usize>, text: &str) {
        ok(
            e,
            json!({"op":"expression","staff":0,"slot":slot,"end":end,"text":text}),
        );
    }
    /// Kennung des einzigen Zeichens dieser Art im Dokument.
    fn only(e: &Editor, kind: MarkKind) -> String {
        let marks = &e.session.document().scores[0].marks;
        let own: Vec<_> = marks.iter().filter(|m| m.kind == kind).collect();
        assert_eq!(own.len(), 1, "{kind:?}");
        own[0].id().to_string()
    }
    fn many(e: &Editor, kind: MarkKind) -> usize {
        let marks = &e.session.document().scores[0].marks;
        marks.iter().filter(|m| m.kind == kind).count()
    }
    fn stick(slot: usize, last: usize) -> Value {
        json!({"op":"stick","staff":0,"voice":0,"slot":slot,"last":last})
    }
    #[test]
    fn every_kind_of_sign_goes_to_another_note() {
        let list = [
            ("arpeggio auf", None, MarkKind::Arpeggio),
            ("staccato", None, MarkKind::Articulation),
            ("trill", None, MarkKind::Ornament),
            ("tremolo 3", None, MarkKind::Tremolo),
            ("breath", None, MarkKind::Breath),
            ("bogen", Some(2 * Q), MarkKind::Slur),
            ("glissando", None, MarkKind::Glissando),
            ("symbol pedal", None, MarkKind::Symbol),
            ("mf", None, MarkKind::Dynamic),
            ("cresc", Some(3 * Q), MarkKind::Hairpin),
            ("fermate 150", None, MarkKind::Fermata),
            ("tempo 90", None, MarkKind::Tempo),
            ("rit.", Some(4 * Q), MarkKind::TempoLine),
            ("pedal", Some(2 * Q), MarkKind::Pedal),
            ("8va", Some(Q), MarkKind::OctaveLine),
            (
                "linie gestrichelt sul tasto",
                Some(2 * Q),
                MarkKind::TechniqueLine,
            ),
        ];
        for (text, end, kind) in list {
            let mut e = Editor::new().unwrap();
            full(&mut e, &["piano"]);
            say(&mut e, 0, end, text);
            // An einem Zweiklang beginnen zwei Übergänge.
            let count = many(&e, kind);
            let marks = &e.session.document().scores[0].marks;
            let id = marks.iter().find(|m| m.kind == kind).unwrap().id();
            let id = id.to_string();
            let state = ok(&mut e, json!({"op":"lift","ids":[id]}));
            assert_eq!(state["clip"]["signs"], 1, "{text}");
            ok(&mut e, stick(8 * Q, 8 * Q));
            assert_eq!(many(&e, kind), count + 1, "{text}");
            // Zweimal dasselbe an derselben Stelle ändert nichts.
            ok(&mut e, stick(8 * Q, 8 * Q));
            assert_eq!(many(&e, kind), count + 1, "{text}");
            ok(&mut e, json!({"op":"undo"}));
            assert_eq!(many(&e, kind), count, "{text}");
        }
    }
    #[test]
    fn a_range_takes_signs_on_every_note_and_stretches_lines() {
        let mut e = Editor::new().unwrap();
        full(&mut e, &["piano"]);
        say(&mut e, 0, None, "arpeggio ab");
        let id = only(&e, MarkKind::Arpeggio);
        ok(&mut e, json!({"op":"lift","ids":[id]}));
        ok(&mut e, stick(4 * Q, 7 * Q));
        assert_eq!(many(&e, MarkKind::Arpeggio), 5);
        let state = ok(&mut e, json!({"op":"state"}));
        assert_eq!(state["events"][4]["signs"], json!(["arpeggio ab"]));
        // Eine Gabel über einen Schlag reicht am Ziel über den ganzen Bereich.
        say(&mut e, 0, Some(0), "pedal");
        let id = only(&e, MarkKind::Pedal);
        ok(&mut e, json!({"op":"lift","ids":[id]}));
        ok(&mut e, stick(4 * Q, 7 * Q));
        let state = ok(&mut e, json!({"op":"state"}));
        let marks = state["marks"].as_array().unwrap().iter();
        let own: Vec<_> = marks
            .filter(|m| m["kind"] == "pedal")
            .map(|m| (m["slot"].clone(), m["end"].clone()))
            .collect();
        assert_eq!(own, [(json!(0), json!(Q)), (json!(4 * Q), json!(8 * Q))]);
    }
    /// Ein Vorschlag geht an eine andere Note und ersetzt dort den alten.
    #[test]
    fn grace_notes_go_to_another_note() {
        let mut e = Editor::new().unwrap();
        full(&mut e, &["flute", "clarinet", "violin"]);
        let small = |e: &Editor, staff: usize, slot: usize| -> Vec<Vec<i64>> {
            let score = &e.session.document().scores[0];
            let grid = TickGrid::new(score).unwrap();
            let lane = Lane { staff, voice: 0 };
            let all = links::chords(score, &grid, lane).unwrap();
            let own = all.iter().find(|c| c.0 == slot).unwrap().2;
            let notes = own.grace.iter().flat_map(|g| &g.notes);
            let tone = |h: &NoteHead| h.sounding.semitones().numerator();
            let tones = |n: &GraceNote| n.heads.iter().map(tone).collect();
            notes.map(tones).collect()
        };
        say(&mut e, 0, None, "vorschlag cis d");
        say(&mut e, 2 * Q, None, "vorschlag g");
        let own = small(&e, 0, 0);
        assert_eq!(own.len(), 2);
        let pick =
            |note: usize| json!({"staff":0,"voice":0,"slot":0,"side":0,"note":note,"head":0});
        let state = ok(&mut e, json!({"op":"lift","graces":[pick(0), pick(1)]}));
        assert_eq!(state["clip"]["signs"], 2);
        assert_eq!(state["clip"]["graces"], 2);
        // Ohne Vorschlag kommt er dazu, ein vorhandener wird ersetzt.
        ok(&mut e, stick(Q, Q));
        assert_eq!(small(&e, 0, Q), own);
        ok(&mut e, stick(2 * Q, 2 * Q));
        assert_eq!(small(&e, 0, 2 * Q), own);
        assert_eq!(small(&e, 0, 0), own);
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(small(&e, 0, 2 * Q).len(), 1);
        // Ein Bereich bekommt ihn an jeder Note, die Klarinette klingt gleich.
        ok(&mut e, stick(3 * Q, 5 * Q));
        for slot in 3..=5 {
            assert_eq!(small(&e, 0, slot * Q), own);
        }
        ok(
            &mut e,
            json!({"op":"stick","staff":1,"voice":0,"slot":0,"last":0}),
        );
        assert_eq!(small(&e, 1, 0), own);
        // Einzeln gewählt kommt nur dieser eine mit.
        ok(&mut e, json!({"op":"lift","graces":[pick(1)]}));
        ok(&mut e, stick(6 * Q, 6 * Q));
        assert_eq!(small(&e, 0, 6 * Q), own[1..]);
    }
    #[test]
    fn several_signs_keep_their_distance_and_reach_other_documents() {
        let mut e = Editor::new().unwrap();
        full(&mut e, &["flute", "violin"]);
        say(&mut e, 0, None, "p");
        say(&mut e, Q, Some(3 * Q), "cresc");
        say(&mut e, 4 * Q, None, "f");
        let ids: Vec<_> = e.session.document().scores[0]
            .marks
            .iter()
            .map(|m| m.id().to_string())
            .collect();
        ok(&mut e, json!({"op":"lift","ids":ids}));
        full(&mut e, &["flute", "violin"]);
        ok(
            &mut e,
            json!({"op":"stick","staff":1,"voice":0,"slot":8 * Q,"last":8 * Q}),
        );
        let state = ok(&mut e, json!({"op":"state"}));
        let marks = state["marks"].as_array().unwrap().iter();
        let own: Vec<_> = marks
            .map(|m| (m["kind"].clone(), m["staff"].clone(), m["slot"].clone()))
            .collect();
        assert_eq!(own.len(), 3, "{own:?}");
        for (kind, slot) in [("dynamic", 8), ("hairpin", 9), ("dynamic", 12)] {
            assert!(
                own.contains(&(json!(kind), json!(1), json!(slot * Q))),
                "{own:?}"
            );
        }
        // Noten zu kopieren löst die Zeichen in der Ablage ab.
        let state = ok(
            &mut e,
            json!({"op":"copy","staff":0,"voice":0,"slot":0,"last":0}),
        );
        assert!(state["clip"]["signs"].is_null());
        let reply = e.request(stick(0, 0).to_string().as_bytes());
        assert!(reply["error"].is_string());
    }
}
