//! Gabeln: Eingabe, Bild und Länge. Eine Gabel steht als Zeichen oder als
//! „cresc.“ mit Verlängerungslinie, ihr Klang bleibt derselbe.
use super::*;
use expression::DYNAMICS;
use velin_command::SetMarksCommand;
use velin_playback::wedge::Wedge;

/// Ändert eine vorhandene Gabel. Ohne Angabe bleibt alles, wie es ist.
#[derive(Deserialize)]
pub(super) struct Change {
    id: String,
    words: Option<bool>,
    niente: Option<bool>,
    open: Option<u8>,
    tilt: Option<i8>,
    /// Neuer Beginn als Stelle im Stück.
    start: Option<usize>,
    /// Stufen am Beginn und am Ende, leer nimmt sie weg.
    from: Option<String>,
    to: Option<String>,
    #[serde(flatten)]
    reach: Reach,
}
/// Neues Ende einer Gabel oder Linie.
#[derive(Default, Deserialize)]
#[serde(default)]
pub(super) struct Reach {
    /// Neues Ende als Stelle im Stück.
    end: Option<usize>,
    /// Ende um so viele Einsätze weiter.
    by: Option<i32>,
    /// Ende um so viele Takte weiter.
    bars: Option<i32>,
}

/// Eine Seite der Gabel.
#[derive(Clone, Copy, PartialEq)]
enum Side<'a> {
    Free,
    Silent,
    Level(&'a str),
}
/// Zerlegt „p < f“, „cresc“, „o < mf“ oder „f dim p“.
fn parse(input: &str) -> Option<(&str, Wedge, &str)> {
    if let Some(at) = input.find(['<', '>']) {
        let wedge = Wedge::new(input[at..].starts_with('<'));
        return Some((input[..at].trim(), wedge, input[at + 1..].trim()));
    }
    let mut from = 0;
    for word in input.split(' ') {
        let up = match word {
            "cresc" | "cresc." | "crescendo" => Some(true),
            "dim" | "dim." | "diminuendo" | "decresc" | "decresc." | "decrescendo" => Some(false),
            _ => None,
        };
        let after = from + word.len();
        if let Some(up) = up {
            let mut wedge = Wedge::new(up);
            wedge.words = true;
            return Some((input[..from].trim(), wedge, input[after..].trim()));
        }
        from = after + 1;
    }
    None
}
fn side(text: &str) -> Result<Side<'_>> {
    match text {
        "" => Ok(Side::Free),
        "o" | "niente" => Ok(Side::Silent),
        level if DYNAMICS[..8].contains(&level) => Ok(Side::Level(level)),
        _ => Err("Gib Dynamikstufen von ppp bis fff an, etwa p < f oder f > o.".into()),
    }
}
/// Findet Gabeln desselben Geltungsbereichs, die sich mit der Spanne
/// überschneiden.
fn crossed(
    list: &[Mark],
    grid: &TickGrid<'_>,
    own: Option<ObjectId>,
    scope: MarkScope,
    (from, to): (usize, usize),
) -> Result<bool> {
    for mark in list {
        if let MarkAnchor::TimeSpan { start, end } = mark.anchor
            && mark.kind == MarkKind::Hairpin
            && mark.scope == scope
            && Some(mark.id()) != own
            && grid.position(start)? < to
            && grid.position(end)? > from
        {
            return Ok(true);
        }
    }
    Ok(false)
}
const CROSSED: &str = "Diese Gabel würde eine andere überlappen.";

/// Setzt oder entfernt eine Gabel, sofern der Befehl eine meint.
pub(super) fn command(
    session: &mut DocumentSession,
    lane: Lane,
    reach: super::expression::Reach,
    slot: usize,
    end: Option<usize>,
    input: &str,
) -> Result<bool> {
    let wanted = parse(input);
    if wanted.is_none() && input != "ohne gabel" {
        return Ok(false);
    }
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    if slot >= grid.end() {
        return Err("Ungültige Auswahl".into());
    }
    let start = grid.anchor(slot)?;
    let scope = reach.scope(score, lane)?;
    let missing = "Diese Notenzeile gibt es nicht.";
    let line = score.staff_at(lane.staff).ok_or(missing)?;
    let mut list = score.marks.clone();
    list.retain(|m| {
        !matches!(m.anchor, MarkAnchor::TimeSpan { start: a, .. } if a == start)
            || m.kind != MarkKind::Hairpin
            || m.scope != scope
    });
    let Some((left, mut wedge, right)) = wanted else {
        if list == score.marks {
            return Err("Keine Gabel an dieser Stelle".into());
        }
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
        return Ok(true);
    };
    let (left, right) = (side(left)?, side(right)?);
    let rank = |side| match side {
        Side::Free => None,
        Side::Silent => Some(0),
        Side::Level(l) => DYNAMICS.iter().position(|d| *d == l).map(|i| i + 1),
    };
    if let (Some(a), Some(b)) = (rank(left), rank(right))
        && (a == b || (a < b) != wedge.up)
    {
        return Err("Richtung prüfen oder Gabel wenden.".into());
    }
    let quiet = if wedge.up { left } else { right };
    let loud = if wedge.up { right } else { left };
    if loud == Side::Silent {
        return Err("Nur die leise Seite einer Gabel endet im Nichts.".into());
    }
    wedge.niente = quiet == Side::Silent;
    let (bar, offset) = grid.locate(slot)?;
    let events = lane.at(line, bar)?;
    let event = events.iter().find(|e| e.offset == offset);
    let event = event.ok_or("Wähle zuerst einen Einsatz.")?;
    let target = end.unwrap_or(slot + grid.duration(event)?);
    if target <= slot || target > grid.end() {
        return Err("Das Ziel muss nach dem Start liegen.".into());
    }
    if crossed(&list, &grid, None, scope, (slot, target))? {
        return Err(CROSSED.into());
    }
    let order = session.revision().get().checked_add(1);
    let order = order.ok_or("Revision zu groß")?;
    let finish = grid.anchor(target)?;
    for (time, side) in [(start, left), (finish, right)] {
        let Side::Level(level) = side else { continue };
        let at = MarkAnchor::Position { time };
        let parameters = MarkParameters::Text(level.to_owned());
        let old = |m: &&mut Mark| m.kind == MarkKind::Dynamic && m.anchor == at && m.scope == scope;
        if let Some(old) = list.iter_mut().find(old) {
            old.parameters = parameters;
        } else {
            let mut mark = Mark::new(id()?, MarkKind::Dynamic, at, order)?;
            (mark.scope, mark.parameters) = (scope, parameters);
            list.push(mark);
        }
    }
    let span = MarkAnchor::TimeSpan { start, end: finish };
    let mut mark = Mark::new(id()?, MarkKind::Hairpin, span, order)?;
    (mark.scope, mark.parameters) = (scope, MarkParameters::Text(wedge.text()));
    list.push(mark);
    session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    Ok(true)
}

/// Neue Geltung einer Dynamik oder Gabel.
#[derive(Deserialize)]
pub(super) struct Reached {
    id: ObjectId,
    #[serde(flatten)]
    lane: Lane,
    /// „part“, „staff“ oder „voice“.
    to: String,
}
pub(super) fn reach(session: &mut DocumentSession, wish: &Reached) -> Result<()> {
    use super::expression::Reach;
    let score = &session.document().scores[0];
    let to = match wish.to.as_str() {
        "part" => Reach::Part,
        "staff" => Reach::Staff,
        "voice" => Reach::Voice(wish.lane.voice),
        _ => return Err("Diese Geltung gibt es nicht.".into()),
    };
    let scope = to.scope(score, wish.lane)?;
    let mut list = score.marks.clone();
    let own = list
        .iter()
        .position(|m| m.id() == wish.id && matches!(m.kind, MarkKind::Dynamic | MarkKind::Hairpin))
        .ok_or("Wähle zuerst eine Dynamik oder Gabel.")?;
    if list[own].scope == scope {
        return Ok(());
    }
    let (kind, anchor) = (list[own].kind, list[own].anchor);
    let twin = |m: &Mark| (m.kind, m.anchor, m.scope) == (kind, anchor, scope);
    if list.iter().any(twin) {
        return Err("Dort steht schon eine Dynamik mit dieser Geltung.".into());
    }
    list[own].scope = scope;
    let key = score.id();
    session.execute(Box::new(SetMarksCommand::new(key, list)))?;
    Ok(())
}

/// Alle Einsätze der Zeilen, für die eine Gabel gilt, dazu das Ende.
fn onsets(score: &Score, grid: &TickGrid<'_>, scope: MarkScope) -> Result<Vec<usize>> {
    let mut list = vec![grid.end()];
    for (i, line) in score.staves().enumerate() {
        let inside = match scope {
            MarkScope::Voice { staff_id, .. } | MarkScope::Staff { staff_id } => {
                staff_id == line.id()
            }
            MarkScope::Instrument { instrument_id } => score
                .instrument_at(i)
                .is_some_and(|p| p.id() == instrument_id),
            // Tempo gilt für alle Zeilen.
            _ => true,
        };
        for (bar, measure) in line.measures.iter().enumerate().filter(|_| inside) {
            list.push(grid.bounds()[bar]);
            for event in measure.voices.voices.iter().flatten() {
                list.push(grid.bounds()[bar] + TickGrid::ticks(event.offset)?);
            }
        }
    }
    list.sort_unstable();
    list.dedup();
    Ok(list)
}
/// Neues Ende nach den Angaben der Anfrage.
pub(super) fn target(
    score: &Score,
    grid: &TickGrid<'_>,
    change: &Reach,
    scope: MarkScope,
    to: usize,
) -> Result<usize> {
    let mut to = change.end.unwrap_or(to);
    if let Some(bars) = change.bars {
        // Dieselbe Stelle in einem anderen Takt, höchstens dessen Ende.
        let (bar, inside) = match grid.bounds().iter().position(|b| *b == to) {
            Some(bar) => (bar, 0),
            None => {
                let bar = grid.locate(to)?.0;
                (bar, to - grid.bounds()[bar])
            }
        };
        let last = grid.bounds().len() - 1;
        let bar = bar.saturating_add_signed(bars as isize).min(last);
        let stop = grid.bounds().get(bar + 1).copied().unwrap_or(grid.end());
        to = (grid.bounds()[bar] + inside).min(stop);
    }
    if let Some(by) = change.by {
        let all = onsets(score, grid, scope)?;
        let next = all.partition_point(|s| *s < to);
        // Zwischen zwei Einsätzen zählt der nächste rechts als erster Schritt.
        let off = i32::from(all.get(next) != Some(&to) && by > 0);
        let at = next.saturating_add_signed((by - off) as isize);
        to = all[at.min(all.len() - 1)];
    }
    Ok(to)
}

/// Dynamik desselben Geltungsbereichs an einer Stelle.
fn level_at(list: &[Mark], scope: MarkScope, time: TimeAnchor) -> Option<usize> {
    let at = MarkAnchor::Position { time };
    list.iter()
        .position(|m| m.kind == MarkKind::Dynamic && m.scope == scope && m.anchor == at)
}
/// Ob außer der genannten eine Gabel an dieser Stelle beginnt oder endet.
fn touched(list: &[Mark], scope: MarkScope, own: ObjectId, time: TimeAnchor) -> bool {
    list.iter().any(|m| {
        m.kind == MarkKind::Hairpin
            && m.scope == scope
            && m.id() != own
            && matches!(m.anchor, MarkAnchor::TimeSpan { start, end } if start == time || end == time)
    })
}
const TAKEN: &str = "Dort steht schon eine Dynamik. Lösche sie zuerst.";
const TURNED: &str = "Das Ziel muss nach dem Start liegen.";

/// Stufe oder Stelle einer Dynamik.
#[derive(Deserialize)]
pub(super) struct Level {
    id: String,
    value: Option<String>,
    #[serde(flatten)]
    reach: Reach,
}
/// Ändert eine Dynamik. Gabeln, die an ihr beginnen oder enden, strecken sich
/// vom anderen Ende aus mit.
pub(super) fn level(session: &mut DocumentSession, wish: &Level) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let mut list = score.marks.clone();
    let own = list
        .iter()
        .position(|m| m.kind == MarkKind::Dynamic && m.id().to_string() == wish.id);
    let own = own.ok_or("Diese Dynamik gibt es nicht mehr.")?;
    if let Some(value) = &wish.value {
        if !DYNAMICS.contains(&value.as_str()) {
            return Err("Diese Stufe gibt es nicht.".into());
        }
        list[own].parameters = MarkParameters::Text(value.clone());
    }
    let (scope, MarkAnchor::Position { time }) = (list[own].scope, list[own].anchor) else {
        return Err("Diese Dynamik ist nicht lesbar.".into());
    };
    let from = grid.position(time)?;
    let to = target(score, &grid, &wish.reach, scope, from)?;
    if to != from {
        let next = grid.anchor(to)?;
        if level_at(&list, scope, next).is_some() {
            return Err(TAKEN.into());
        }
        list[own].anchor = MarkAnchor::Position { time: next };
        let mut moved = Vec::new();
        for mark in list
            .iter_mut()
            .filter(|m| m.kind == MarkKind::Hairpin && m.scope == scope)
        {
            let MarkAnchor::TimeSpan { start, end } = mark.anchor else {
                continue;
            };
            let along = |edge| if edge == time { next } else { edge };
            let span = (along(start), along(end));
            if span != (start, end) {
                mark.anchor = MarkAnchor::TimeSpan {
                    start: span.0,
                    end: span.1,
                };
                moved.push((mark.id(), grid.position(span.0)?, grid.position(span.1)?));
            }
        }
        for (key, start, end) in moved {
            if start >= end {
                return Err(TURNED.into());
            }
            if crossed(&list, &grid, Some(key), scope, (start, end))? {
                return Err(CROSSED.into());
            }
        }
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(())
}

/// Ändert Bild, Länge oder Stufen der genannten Gabel.
pub(super) fn change(session: &mut DocumentSession, change: &Change) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let mut list = score.marks.clone();
    let own = list
        .iter()
        .position(|m| m.kind == MarkKind::Hairpin && m.id().to_string() == change.id);
    let own = own.ok_or("Diese Gabel gibt es nicht mehr.")?;
    let MarkParameters::Text(text) = &list[own].parameters else {
        return Err("Diese Gabel ist nicht lesbar.".into());
    };
    let mut wedge = Wedge::parse(text).ok_or("Diese Gabel ist nicht lesbar.")?;
    wedge.words = change.words.unwrap_or(wedge.words);
    wedge.niente = change.niente.unwrap_or(wedge.niente);
    wedge.open = change.open.unwrap_or(wedge.open);
    wedge.tilt = change.tilt.unwrap_or(wedge.tilt);
    if !wedge.sound() {
        return Err(
            "Die Weite liegt zwischen 0,4 und 4 Linienabständen, die Neigung bis 4.".into(),
        );
    }
    // Eine Stufe an der verstummenden Seite ersetzt den Kreis.
    let silent = if wedge.up { &change.from } else { &change.to };
    if silent.as_ref().is_some_and(|s| !s.is_empty()) {
        wedge.niente = false;
    }
    list[own].parameters = MarkParameters::Text(wedge.text());
    let (key, scope) = (list[own].id(), list[own].scope);
    let MarkAnchor::TimeSpan { start, end } = list[own].anchor else {
        return Err("Diese Gabel ist nicht lesbar.".into());
    };
    let (from, to) = (grid.position(start)?, grid.position(end)?);
    let wanted = (
        change.start.unwrap_or(from),
        target(score, &grid, &change.reach, scope, to)?,
    );
    let mut edges = (start, end);
    if wanted != (from, to) {
        if wanted.1 <= wanted.0 || wanted.1 > grid.end() {
            return Err(TURNED.into());
        }
        if crossed(&list, &grid, Some(key), scope, wanted)? {
            return Err(CROSSED.into());
        }
        edges = (grid.anchor(wanted.0)?, grid.anchor(wanted.1)?);
        list[own].anchor = MarkAnchor::TimeSpan {
            start: edges.0,
            end: edges.1,
        };
        // Eine Dynamik am Rand wandert mit, außer eine weitere Gabel nutzt sie.
        for (old, new) in [(start, edges.0), (end, edges.1)] {
            if old == new || touched(&list, scope, key, old) {
                continue;
            }
            if let Some(level) = level_at(&list, scope, old) {
                if level_at(&list, scope, new).is_some() {
                    return Err(TAKEN.into());
                }
                list[level].anchor = MarkAnchor::Position { time: new };
            }
        }
    }
    let order = session.revision().get().checked_add(1);
    let order = order.ok_or("Revision zu groß")?;
    for (time, value) in [(edges.0, &change.from), (edges.1, &change.to)] {
        let Some(value) = value else { continue };
        let old = level_at(&list, scope, time);
        if value.is_empty() {
            old.map(|i| list.remove(i));
            continue;
        }
        if !DYNAMICS.contains(&value.as_str()) {
            return Err("Diese Stufe gibt es nicht.".into());
        }
        let parameters = MarkParameters::Text(value.clone());
        if let Some(old) = old {
            list[old].parameters = parameters;
        } else {
            let at = MarkAnchor::Position { time };
            let mut mark = Mark::new(id()?, MarkKind::Dynamic, at, order)?;
            (mark.scope, mark.parameters) = (scope, parameters);
            list.push(mark);
        }
    }
    let own = list.iter().position(|m| m.id() == key);
    let own = own.ok_or("Diese Gabel gibt es nicht mehr.")?;
    if change.niente == Some(true)
        && let MarkAnchor::TimeSpan { start, end } = list[own].anchor
    {
        // Eine Dynamik an der verstummenden Seite widerspräche dem Kreis,
        // außer sie eröffnet schon die nächste Gabel.
        let time = if wedge.up { start } else { end };
        let next =
            |m: &Mark| matches!(m.anchor, MarkAnchor::TimeSpan { start, .. } if start == time);
        let shared = list
            .iter()
            .any(|m| m.id() != key && m.kind == MarkKind::Hairpin && m.scope == scope && next(m));
        let at = MarkAnchor::Position { time };
        list.retain(|m| {
            shared || m.kind != MarkKind::Dynamic || m.scope != scope || m.anchor != at
        });
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(())
}
/// Angaben einer Gabel für Satz und Fenster.
pub(super) fn describe(text: &str) -> Option<Value> {
    let own = Wedge::parse(text)?;
    Some(json!({
        "kind": "hairpin", "value": if own.up { "<" } else { ">" },
        "words": own.words, "niente": own.niente, "open": own.open, "tilt": own.tilt
    }))
}
/// Schlägt an freien Enden der Gabeln Stufen vor. Sie stehen nicht im Stück,
/// bis jemand sie annimmt.
pub(super) fn suggest(marks: &mut [Value]) {
    let number = |m: &Value, key: &str| m[key].as_u64().unwrap_or(0);
    let mut levels: Vec<(u64, u64, usize)> = marks
        .iter()
        .filter(|m| m["kind"] == "dynamic")
        .filter_map(|m| {
            let rank = match m["value"].as_str()? {
                "sfz" | "sf" | "fz" | "rf" | "rfz" | "pf" => 5,
                "sff" | "sffz" => 6,
                "fp" | "sfp" => 2,
                own => DYNAMICS.iter().position(|d| *d == own)?,
            };
            Some((number(m, "staff"), number(m, "slot"), rank))
        })
        .collect();
    levels.sort_unstable();
    for mark in marks.iter_mut().filter(|m| m["kind"] == "hairpin") {
        let (staff, start, end) = (
            number(mark, "staff"),
            number(mark, "slot"),
            number(mark, "end"),
        );
        let up = mark["value"] == "<";
        let at = |slot| {
            levels
                .iter()
                .find(|l| (l.0, l.1) == (staff, slot))
                .map(|l| l.2)
        };
        let before = levels.iter().rev().find(|l| l.0 == staff && l.1 <= start);
        let first = before.map_or(if up { 2 } else { 5 }, |l| l.2);
        // Ganz außen beginnt der Vorschlag zwei Stufen weiter innen.
        let first = match at(start) {
            Some(own) => own,
            None if up => first.min(6),
            None => first.max(1),
        };
        let last = if up {
            (first + 2).min(7)
        } else {
            first.saturating_sub(2)
        };
        let silent = mark["niente"] == true;
        let mut offer = serde_json::Map::new();
        if at(start).is_none() && !(silent && up) {
            offer.insert("from".into(), json!({"value": DYNAMICS[first]}));
        }
        if at(end).is_none() && !(silent && !up) {
            offer.insert("to".into(), json!({"value": DYNAMICS[last]}));
        }
        mark["offer"] = offer.into();
    }
}
