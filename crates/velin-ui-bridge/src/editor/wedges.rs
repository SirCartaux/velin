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
    own: bool,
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
    let missing = "Diese Notenzeile gibt es nicht.";
    let line = score.staff_at(lane.staff).ok_or(missing)?;
    let start = grid.anchor(slot)?;
    let scope = if own {
        MarkScope::Voice {
            staff_id: line.id(),
            voice: lane.number()?,
        }
    } else {
        MarkScope::Instrument {
            instrument_id: score.instrument_at(lane.staff).ok_or(missing)?.id(),
        }
    };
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
            _ => false,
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

/// Ändert Bild oder Länge der genannten Gabel.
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
    list[own].parameters = MarkParameters::Text(wedge.text());
    let (key, scope) = (list[own].id(), list[own].scope);
    let MarkAnchor::TimeSpan { start, end } = list[own].anchor else {
        return Err("Diese Gabel ist nicht lesbar.".into());
    };
    let (from, to) = (grid.position(start)?, grid.position(end)?);
    let wanted = target(score, &grid, &change.reach, scope, to)?;
    if wanted != to {
        if wanted <= from || wanted > grid.end() {
            return Err("Das Ziel muss nach dem Start liegen.".into());
        }
        if crossed(&list, &grid, Some(key), scope, (from, wanted))? {
            return Err(CROSSED.into());
        }
        let finish = grid.anchor(wanted)?;
        list[own].anchor = MarkAnchor::TimeSpan { start, end: finish };
        // Die Zieldynamik wandert mit, außer eine weitere Gabel beginnt dort.
        let taken = list.iter().any(|m| {
            m.kind == MarkKind::Hairpin
                && m.scope == scope
                && matches!(m.anchor, MarkAnchor::TimeSpan { start, .. } if start == end)
        });
        let level = |time| {
            let at = MarkAnchor::Position { time };
            list.iter()
                .position(|m| m.kind == MarkKind::Dynamic && m.scope == scope && m.anchor == at)
        };
        if let (Some(goal), false) = (level(end), taken) {
            if level(finish).is_some() {
                return Err("Dort steht schon eine Dynamik. Lösche sie zuerst.".into());
            }
            list[goal].anchor = MarkAnchor::Position { time: finish };
        }
    }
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
