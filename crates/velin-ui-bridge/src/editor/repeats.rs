//! Taktwiederholungen, auch Faulenzer genannt. Ein Zeichen steht am Beginn
//! leerer Takte und gilt für einen, zwei oder vier davon. Für das Hören
//! schreibt eine flüchtige Kopie der Partitur die Vorbilder aus.
use super::*;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::{Mutex, PoisonError, Weak};
use velin_command::SetMarksCommand;
use velin_layout::{Bar, MARGIN, SPACE};
use velin_model::{
    Document, Mark, MarkAnchor, MarkKind, MarkParameters, MarkScope, MixerTarget, ObjectId, Score,
};

#[derive(Deserialize)]
pub(super) struct Again {
    staff: usize,
    #[serde(default)]
    to: Option<usize>,
    slot: usize,
    #[serde(default)]
    end: Option<usize>,
    /// 1, 2 oder 4 Takte, 0 entfernt die Zeichen.
    bars: usize,
}
/// Ein Zeichen mit Zeile, erstem Takt und Zahl der Takte.
#[derive(Clone, Copy)]
pub(super) struct Sign {
    id: ObjectId,
    pub(super) staff: usize,
    pub(super) bar: usize,
    pub(super) bars: usize,
}
fn all(score: &Score) -> Result<Vec<Sign>> {
    let grid = TickGrid::new(score)?;
    let mut list = Vec::new();
    for mark in score.marks.iter().filter(|m| m.kind == MarkKind::BarRepeat) {
        let (MarkAnchor::Position { time }, MarkScope::Staff { staff_id }) =
            (mark.anchor, mark.scope)
        else {
            continue;
        };
        let MarkParameters::Numeric(bars @ (1 | 2 | 4)) = mark.parameters else {
            continue;
        };
        let Some(staff) = score.staves().position(|s| s.id() == staff_id) else {
            continue;
        };
        list.push(Sign {
            id: mark.id(),
            staff,
            bar: grid.locate(grid.position(time)?)?.0,
            bars: bars as usize,
        });
    }
    list.sort_by_key(|s| (s.bar, s.staff));
    Ok(list)
}
/// Zeichen über leeren Takten. Stehen dort Noten, gelten diese.
pub(super) fn active(score: &Score) -> Result<Vec<Sign>> {
    let staves: Vec<_> = score.staves().collect();
    let mut list = all(score)?;
    list.retain(|s| {
        let own = staves[s.staff].measures.get(s.bar..s.bar + s.bars);
        own.is_some_and(|own| {
            own.iter()
                .all(|m| m.voices.voices.iter().all(Vec::is_empty))
        })
    });
    Ok(list)
}
/// Prüft, ob davor gleich viele und gleich lange Takte stehen.
pub(super) fn fits(grid: &TickGrid, bar: usize, bars: usize) -> Result<()> {
    let bounds = grid.bounds();
    if bar + bars >= bounds.len() {
        return Err("Dahinter fehlen Takte. Hänge zuerst welche an.".into());
    }
    if bar < bars {
        return Err(match bars {
            1 => "Vor dem ersten Takt steht nichts, was sich wiederholen lässt.".into(),
            n => format!("Davor müssen mindestens {n} Takte stehen.").into(),
        });
    }
    let long = |bar: usize| bounds[bar + 1] - bounds[bar];
    match (bar..bar + bars).all(|b| long(b) == long(b - bars)) {
        true => Ok(()),
        false => Err("Die Takte sind nicht so lang wie ihre Vorgänger.".into()),
    }
}
impl Editor {
    pub(super) fn again(&mut self, wish: &Again) -> Result<()> {
        if !matches!(wish.bars, 0 | 1 | 2 | 4) {
            return Err("Wiederholen lassen sich ein, zwei oder vier Takte.".into());
        }
        let score = &self.session.document().scores[0];
        let grid = TickGrid::new(score)?;
        let staves: Vec<_> = score.staves().map(velin_model::Staff::id).collect();
        let to = wish.to.unwrap_or(wish.staff);
        if wish.staff > to || to >= staves.len() {
            return Err("Diese Notenzeile gibt es nicht.".into());
        }
        let first = grid.locate(wish.slot)?.0;
        let end = wish.end.unwrap_or(0).clamp(wish.slot + 1, grid.end());
        let last = grid.locate(end - 1)?.0;
        let step = wish.bars.max(1);
        // Angebrochene Gruppen am Ende bleiben aus, eine entsteht immer.
        let count = ((last + 1 - first) / step).max(1);
        let stop = first + count * step;
        for own in 0..count * wish.bars.min(1) {
            fits(&grid, first + own * step, step)?;
        }
        let stop = stop.max(last + usize::from(wish.bars == 0));
        let gone: BTreeSet<_> = all(score)?
            .iter()
            .filter(|s| (wish.staff..=to).contains(&s.staff))
            .filter(|s| s.bar < stop && s.bar + s.bars > first)
            .map(|s| s.id)
            .collect();
        if wish.bars == 0 && gone.is_empty() {
            return Err("Hier steht keine Taktwiederholung.".into());
        }
        let order = self.session.revision().get();
        let order = order.checked_add(1).ok_or("Revision zu groß")?;
        let mut new = Vec::new();
        for staff in &staves[wish.staff..=to] {
            for own in 0..count * wish.bars.min(1) {
                let time = grid.anchor(grid.bounds()[first + own * step])?;
                let anchor = MarkAnchor::Position { time };
                let mut mark = Mark::new(id()?, MarkKind::BarRepeat, anchor, order)?;
                mark.scope = MarkScope::Staff { staff_id: *staff };
                mark.parameters = MarkParameters::Numeric(wish.bars as i64);
                new.push(mark);
            }
        }
        let region = (
            grid.bounds()[first],
            grid.bounds()[stop.min(grid.bounds().len() - 1)],
        );
        let name = match wish.bars {
            0 => "Taktwiederholung entfernen",
            _ => "Taktwiederholung",
        };
        self.at_once(name, |editor| {
            if wish.bars > 0 {
                let keep = ["dynamic", "chord", "text"].map(String::from);
                let staves = to + 1 - wish.staff;
                editor.empty(wish.staff, staves, region, &keep.into())?;
            }
            let score = &editor.session.document().scores[0];
            let mut marks = score.marks.clone();
            marks.retain(|m| !gone.contains(&m.id()));
            marks.extend(new);
            let command = SetMarksCommand::new(score.id(), marks);
            editor.session.execute(Box::new(command))?;
            Ok(())
        })
    }
}
/// Die Partitur, wie sie klingt.
pub(super) fn resolve(document: &Document) -> Result<Cow<'_, Document>> {
    resolve_for(document, None)
}
/// Zuletzt gehörte Partituren und wie sie klingen.
static KEPT: Mutex<Vec<(Weak<Document>, Arc<Document>)>> = Mutex::new(Vec::new());
/// Wie `resolve_for`, das Ganze bleibt bis zur nächsten Änderung liegen.
pub(super) fn kept(
    document: &Arc<Document>,
    only: Option<(usize, usize)>,
) -> Result<Arc<Document>> {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    // Wer schwach verwiesen ist, bekommt beim Ändern eine neue Adresse.
    kept.retain(|k| k.0.strong_count() > 0);
    let known = |k: &&(Weak<_>, _)| std::ptr::eq(k.0.as_ptr(), Arc::as_ptr(document));
    if let Some(known) = kept.iter().find(known) {
        return Ok(known.1.clone());
    }
    let ready = |own| match own {
        Cow::Borrowed(_) => document.clone(),
        Cow::Owned(own) => Arc::new(own),
    };
    if only.is_some() {
        drop(kept);
        return Ok(ready(resolve_for(document, only)?));
    }
    let own = ready(resolve_for(document, None)?);
    if !Arc::ptr_eq(&own, document) {
        kept.truncate(1);
        kept.insert(0, (Arc::downgrade(document), own.clone()));
    }
    Ok(own)
}
/// Rechnet nach dem Öffnen schon vor dem ersten Druck auf Wiedergabe.
pub(super) fn warm(document: Arc<Document>) {
    std::thread::spawn(move || drop(kept(&document, None)));
}
/// Dasselbe, auf Wunsch nur, was ein Instrument an einer Stelle braucht. Jeder
/// Schritt durchläuft die ganze Partitur, deshalb rechnet jedes Instrument in
/// einer eigenen kleinen.
pub(super) fn resolve_for(
    document: &Document,
    only: Option<(usize, usize)>,
) -> Result<Cow<'_, Document>> {
    let score = &document.scores[0];
    let mut list = active(score)?;
    let grid = TickGrid::new(score)?;
    // Nach einem Taktartwechsel davor schweigt das Zeichen.
    list.retain(|s| fits(&grid, s.bar, s.bars).is_ok());
    let parts = score.instruments.iter().enumerate();
    let owner: Vec<usize> = parts
        .flat_map(|(i, p)| p.staves.iter().map(move |_| i))
        .collect();
    if let Some((part, slot)) = only {
        let bar = grid.locate(slot)?.0;
        let lines = (0..owner.len()).filter(|s| owner[*s] == part);
        let mut needed: HashSet<_> = lines.map(|s| (s, bar)).collect();
        // Ein Vorbild kann selbst ein Faulenzer sein.
        list.reverse();
        list.retain(|s| {
            let own = (s.bar..s.bar + s.bars).any(|b| needed.contains(&(s.staff, b)));
            if own {
                needed.extend((s.bar - s.bars..s.bar).map(|b| (s.staff, b)));
            }
            own
        });
        list.reverse();
    }
    if list.is_empty() {
        return Ok(Cow::Borrowed(document));
    }
    let bounds = grid.bounds();
    if score.instruments.len() > 1
        && let Some(own) = apart(document, &list, &owner, bounds)
    {
        return Ok(Cow::Owned(own));
    }
    Ok(Cow::Owned(written(document.clone(), &list, 0, bounds)?))
}
/// Schreibt die Vorbilder aus, `first` ist die oberste Zeile des Auszugs.
fn written(document: Document, list: &[Sign], first: usize, bounds: &[usize]) -> Result<Document> {
    let mut editor = Editor::around(DocumentSession::draft(document), None);
    for sign in list {
        let from = (bounds[sign.bar - sign.bars], bounds[sign.bar]);
        let own = (bounds[sign.bar], bounds[sign.bar + sign.bars]);
        editor.repeat(sign.staff - first, from, own)?;
    }
    let own = editor.session.document().clone();
    own.validate()?;
    Ok(own)
}
/// Instrument jeder Zeile, jedes Ereignisses und jedes Kopfs.
fn homes(score: &Score) -> HashMap<ObjectId, usize> {
    let mut all = HashMap::new();
    for (index, part) in score.instruments.iter().enumerate() {
        all.insert(part.id(), index);
        for staff in &part.staves {
            all.insert(staff.id(), index);
            let events = staff.measures.iter().flat_map(|m| &m.voices.voices);
            for event in events.flatten() {
                all.insert(event.id(), index);
                if let EventKind::Chord { heads } = &event.kind {
                    all.extend(heads.iter().map(|h| (h.id(), index)));
                }
            }
        }
    }
    all
}
/// Instrument, zu dem ein Zeichen allein gehört.
fn home(homes: &HashMap<ObjectId, usize>, mark: &Mark) -> Option<usize> {
    let anchors = match mark.anchor {
        MarkAnchor::Head { head_id } => [Some(head_id), None],
        MarkAnchor::Event { event_id } => [Some(event_id), None],
        MarkAnchor::TwoHeads { first, second } => [Some(first), Some(second)],
        MarkAnchor::EventRange { first, last } => [Some(first), Some(last)],
        MarkAnchor::Position { .. } | MarkAnchor::TimeSpan { .. } => [None; 2],
    };
    let scope = match mark.scope {
        MarkScope::Instrument { instrument_id } => Some(instrument_id),
        MarkScope::Staff { staff_id } | MarkScope::Voice { staff_id, .. } => Some(staff_id),
        MarkScope::Default => None,
    };
    let mut all = anchors.into_iter().chain([scope]).flatten();
    let own = *homes.get(&all.next()?)?;
    all.all(|id| homes.get(&id) == Some(&own)).then_some(own)
}
/// Eine Partitur mit nur einem Instrument, dieselben Kennungen.
fn extract(document: &Document, index: usize, homes: &HashMap<ObjectId, usize>) -> Document {
    let score = &document.scores[0];
    let mut own = Score::new(score.id(), score.name.clone());
    own.measures.clone_from(&score.measures);
    own.instruments.push(score.instruments[index].clone());
    own.sections.clone_from(&score.sections);
    own.form_links.clone_from(&score.form_links);
    let here = |id: &ObjectId| homes.get(id) == Some(&index);
    let tuplets = score.tuplets.iter().filter(|t| here(&t.staff_id));
    own.tuplets = tuplets.cloned().collect();
    let marks = score.marks.iter().filter(|m| home(homes, m) == Some(index));
    own.marks = marks.cloned().collect();
    let mut all = Document::new(document.id(), document.metadata.clone());
    all.schema = document.schema;
    all.styles.clone_from(&document.styles);
    all.style = document.style;
    all.master_view = document.master_view;
    let views = document.views.iter();
    let views = views.filter(|v| Some(v.id()) == document.master_view);
    all.views = views.cloned().collect();
    for view in &mut all.views {
        view.position_overrides.clear();
        view.placements.clear();
        view.excluded.clear();
        view.local_breaks.clear();
        for source in &mut view.sources {
            source.staves.retain(|s| here(&s.staff_id));
        }
    }
    // Jedes Instrument verweist auf seinen Kanalzug.
    all.mixer.clone_from(&document.mixer);
    all.mixer.tracks.retain(|t| match t.target {
        MixerTarget::Instrument { instrument_id }
        | MixerTarget::InstrumentChange { instrument_id, .. } => here(&instrument_id),
        _ => true,
    });
    all.scores.push(own);
    all
}
/// Rechnet die Instrumente nebeneinander und setzt sie wieder ein. Geht eines
/// nicht für sich, gibt es nichts.
fn apart(
    document: &Document,
    list: &[Sign],
    owner: &[usize],
    bounds: &[usize],
) -> Option<Document> {
    let score = &document.scores[0];
    let homes = homes(score);
    let mut groups: BTreeMap<usize, Vec<Sign>> = BTreeMap::new();
    for sign in list {
        groups.entry(owner[sign.staff]).or_default().push(*sign);
    }
    let mut groups: Vec<_> = groups.into_iter().collect();
    // Die längste Arbeit zuerst, jeder nimmt sich die nächste.
    groups.sort_by_key(|g| std::cmp::Reverse(g.1.len()));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let crew = std::thread::available_parallelism().map_or(2, |n| n.get().min(6));
    let work = || {
        let mut done = Vec::new();
        while let Some((index, signs)) =
            groups.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
        {
            let first = owner.iter().position(|o| o == index)?;
            let own = extract(document, *index, &homes);
            let mut own = written(own, signs, first, bounds).ok()?;
            done.push((*index, own.scores.pop()?));
        }
        Some(done)
    };
    let done = std::thread::scope(|scope| {
        let crew = (0..crew.min(groups.len())).map(|_| scope.spawn(work));
        let crew: Vec<_> = crew.collect();
        let all = crew.into_iter().map(|c| c.join().ok().flatten());
        all.collect::<Option<Vec<_>>>()
    })?;
    let mut all = document.clone();
    let whole = &mut all.scores[0];
    let (mut marks, mut tuplets) = (HashMap::new(), HashMap::new());
    let (mut new_marks, mut new_tuplets) = (Vec::new(), Vec::new());
    let old: HashSet<_> = score.marks.iter().map(Mark::id).collect();
    let had: HashSet<_> = score.tuplets.iter().map(velin_model::Tuplet::id).collect();
    let mut ready = done.into_iter().flatten().collect::<Vec<_>>();
    ready.sort_by_key(|r| r.0);
    let changed: HashSet<usize> = ready.iter().map(|r| r.0).collect();
    for (index, own) in ready {
        whole.instruments[index] = own.instruments.into_iter().next()?;
        for mark in own.marks {
            if old.contains(&mark.id()) {
                marks.insert(mark.id(), mark);
            } else {
                new_marks.push(mark);
            }
        }
        for tuplet in own.tuplets {
            if had.contains(&tuplet.id()) {
                tuplets.insert(tuplet.id(), tuplet);
            } else {
                new_tuplets.push(tuplet);
            }
        }
    }
    let mine = |index: Option<usize>| index.is_some_and(|i| changed.contains(&i));
    whole.marks.retain_mut(|m| {
        if !mine(home(&homes, m)) {
            return true;
        }
        marks.remove(&m.id()).map(|own| *m = own).is_some()
    });
    whole.tuplets.retain_mut(|t| {
        if !mine(homes.get(&t.staff_id).copied()) {
            return true;
        }
        tuplets.remove(&t.id()).map(|own| *t = own).is_some()
    });
    whole.marks.extend(new_marks);
    whole.tuplets.extend(new_tuplets);
    Some(all)
}
/// Zeichen für die Seite, vor dem Umbruch noch ohne Lage.
pub(super) fn labels(score: &Score, grid: &TickGrid) -> Result<Vec<Value>> {
    let bounds = grid.bounds();
    let list = active(score)?.into_iter().map(|s| {
        json!({"id":s.id.to_string(),"kind":"again","staff":s.staff,"slot":bounds[s.bar],
            "end":bounds[s.bar + s.bars],"value":s.bars.to_string()})
    });
    Ok(list.collect())
}
fn cover(mark: &Value, bars: &[Bar]) -> (usize, std::ops::Range<usize>) {
    let number = |key: &str| mark[key].as_u64().unwrap_or(0) as usize;
    let at = |slot: usize| bars.partition_point(|b| b.start < slot);
    (number("staff"), at(number("slot"))..at(number("end")))
}
/// Unter einem Zeichen steht keine Ganztaktpause.
pub(super) fn blank(marks: &[Value], bars: &mut [Bar]) {
    for mark in marks.iter().filter(|m| m["kind"] == "again") {
        let (staff, range) = cover(mark, bars);
        bars[range].iter_mut().for_each(|b| b.again.push(staff));
    }
}
/// Mitte jedes Zeichens: die seines Takts oder der mittlere Strich.
pub(super) fn draw(marks: &mut [Value], bars: &[Bar]) {
    for mark in marks.iter_mut().filter(|m| m["kind"] == "again") {
        let (_, range) = cover(mark, bars);
        let count = range.len();
        let bar = &bars[range.start + count.div_ceil(2) - 1];
        let split = bars.get(range.start + count / 2).is_none_or(|b| b.first);
        mark["x"] = match count {
            1 => f64::midpoint(bar.origin - MARGIN, bar.right - bar.tail()),
            // Am Zeilenende bleibt das Zeichen vor dem Taktstrich.
            _ if split => bar.right - 2.5 * SPACE,
            _ => bar.right,
        }
        .into();
        mark["row"] = bar.row.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Jedes Instrument für sich ergibt dasselbe wie alle zusammen.
    #[test]
    fn instruments_resolve_apart_as_together() {
        const Q: usize = TickGrid::WHOLE / 4;
        const BAR: usize = TickGrid::WHOLE;
        let parts = ["flute", "piano", "violin"].map(str::to_owned);
        let mut e = Editor::create(12, "4/4", "", &parts).unwrap();
        let mut ask = |command: Value| {
            let reply = e.request(command.to_string().as_bytes());
            assert!(reply.get("error").is_none(), "{command}: {reply}");
        };
        for staff in 0..4 {
            for beat in 0..4 {
                ask(
                    json!({"op":"insert","staff":staff,"slot":beat * Q,"pitch":beat + staff,"length":-2}),
                );
            }
        }
        ask(json!({"op":"triplet","staff":2,"slot":0}));
        for (staff, slot, text) in [
            (0, 0, "p"),
            (0, Q, "staccato"),
            (1, 0, "triller"),
            (3, Q, "ff"),
        ] {
            ask(json!({"op":"expression","staff":staff,"slot":slot,"text":text}));
        }
        ask(json!({"op":"expression","staff":0,"slot":0,"end":2 * Q,"text":"bogen"}));
        for (staff, bar, bars) in [
            (0, 1, 1),
            (0, 2, 2),
            (1, 1, 1),
            (2, 1, 1),
            (2, 2, 1),
            (3, 4, 4),
        ] {
            ask(json!({"op":"again","staff":staff,"slot":bar * BAR,"bars":bars}));
        }
        let document = e.session.document();
        let score = &document.scores[0];
        let list = active(score).unwrap();
        assert_eq!(list.len(), 6);
        let grid = TickGrid::new(score).unwrap();
        let whole = written(document.clone(), &list, 0, grid.bounds()).unwrap();
        let owner = [0, 1, 1, 2];
        let own = apart(document, &list, &owner, grid.bounds()).unwrap();
        own.validate().unwrap();
        let heard = |d: &Document| {
            let line = velin_playback::Timeline::play(&d.scores[0], 0, 1., Default::default());
            let mut notes: Vec<_> = line
                .unwrap()
                .notes
                .iter()
                .map(|n| format!("{n:?}"))
                .collect();
            notes.sort();
            notes
        };
        assert!(heard(&whole).len() > heard(document).len() + 20);
        assert_eq!(heard(&own), heard(&whole));
        let size = |d: &Document| (d.scores[0].marks.len(), d.scores[0].tuplets.len());
        assert_eq!(size(&own), size(&whole));
        // Zum Vorhören reicht, was die Stelle braucht, hier Takt 3 und Takt 2.
        let one = resolve_for(document, Some((1, 2 * BAR))).unwrap();
        let near = resolve_for(document, Some((1, 0))).unwrap();
        assert!(matches!(near, Cow::Borrowed(_)));
        assert_eq!(one.scores[0].instruments[0], score.instruments[0]);
        let count = |staff: usize, bar: usize| {
            let own = &one.scores[0].instruments[1].staves[staff].measures[bar];
            own.voices.voices[0].len()
        };
        assert!(count(1, 0) > 3 && count(1, 1) == count(1, 0) && count(1, 2) == count(1, 0));
        assert_eq!(count(0, 1), 0);
    }
    /// Das Ergebnis gilt, bis sich etwas ändert.
    #[test]
    fn a_resolved_score_is_kept_until_the_next_change() {
        let mut e = Editor::create(4, "4/4", "", &["flute".into(), "piano".into()]).unwrap();
        let mut ask = |command: Value| {
            let reply = e.request(command.to_string().as_bytes());
            assert!(reply.get("error").is_none(), "{command}: {reply}");
            e.session.snapshot().shared_document()
        };
        ask(json!({"op":"insert","staff":0,"slot":0,"pitch":3,"length":0}));
        let first = ask(json!({"op":"again","staff":0,"slot":TickGrid::WHOLE,"bars":1}));
        let own = kept(&first, None).unwrap();
        assert!(Arc::ptr_eq(&own, &kept(&first, None).unwrap()));
        drop(first);
        let next = ask(json!({"op":"insert","staff":0,"slot":0,"pitch":5,"length":0}));
        let other = kept(&next, None).unwrap();
        assert!(!Arc::ptr_eq(&own, &other));
        let bar = |d: &Document| d.scores[0].instruments[0].staves[0].measures[1].clone();
        assert_ne!(bar(&own).voices, bar(&other).voices);
    }
    /// Derselbe Vergleich an einer Datei aus `VELIN_SCORE`.
    #[test]
    fn a_given_score_resolves_alike() {
        let Some(path) = std::env::var_os("VELIN_SCORE") else {
            return;
        };
        let (e, _) = foreign(Path::new(&path), musicxml::Take::default()).unwrap();
        let document = e.session.document();
        let score = &document.scores[0];
        let grid = TickGrid::new(score).unwrap();
        let mut list = active(score).unwrap();
        list.retain(|s| fits(&grid, s.bar, s.bars).is_ok());
        let parts = score.instruments.iter().enumerate();
        let owner: Vec<_> = parts
            .flat_map(|(i, p)| p.staves.iter().map(move |_| i))
            .collect();
        let whole = written(document.clone(), &list, 0, grid.bounds()).unwrap();
        let own = apart(document, &list, &owner, grid.bounds()).expect("geht für sich");
        own.validate().unwrap();
        let heard = |d: &Document| {
            let line = velin_playback::Timeline::play(&d.scores[0], 0, 1., Default::default());
            let mut notes: Vec<_> = line
                .unwrap()
                .notes
                .iter()
                .map(|n| format!("{n:?}"))
                .collect();
            notes.sort();
            notes
        };
        let (a, b) = (heard(&own), heard(&whole));
        println!("{} Zeichen, {} Noten", list.len(), a.len());
        assert!(a == b);
    }
}
