//! Taktwiederholungen, auch Faulenzer genannt. Ein Zeichen steht am Beginn
//! leerer Takte und gilt für einen, zwei oder vier davon. Für das Hören
//! schreibt eine flüchtige Kopie der Partitur die Vorbilder aus.
use super::*;
use std::borrow::Cow;
use std::collections::BTreeSet;
use velin_command::SetMarksCommand;
use velin_layout::{Bar, SPACE};
use velin_model::{
    Document, Mark, MarkAnchor, MarkKind, MarkParameters, MarkScope, ObjectId, Score,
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
    let score = &document.scores[0];
    let list = active(score)?;
    if list.is_empty() {
        return Ok(Cow::Borrowed(document));
    }
    let grid = TickGrid::new(score)?;
    let bounds = grid.bounds().to_vec();
    let mut editor = Editor::around(DocumentSession::new(document.clone())?, None);
    for sign in list {
        // Nach einem Taktartwechsel davor schweigt das Zeichen.
        if fits(&grid, sign.bar, sign.bars).is_err() {
            continue;
        }
        let from = (bounds[sign.bar - sign.bars], bounds[sign.bar]);
        let own = (bounds[sign.bar], bounds[sign.bar + sign.bars]);
        editor.repeat(sign.staff, from, own)?;
    }
    Ok(Cow::Owned(editor.session.document().clone()))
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
            1 => f64::midpoint(bar.origin - 10., bar.right - bar.tail()),
            // Am Zeilenende bleibt das Zeichen vor dem Taktstrich.
            _ if split => bar.right - 2.5 * SPACE,
            _ => bar.right,
        }
        .into();
        mark["row"] = bar.row.into();
    }
}
