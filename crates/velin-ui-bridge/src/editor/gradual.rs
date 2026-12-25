//! Allmähliche Tempoänderungen: Eingabe, Länge und Ziel. Eine Angabe wie
//! „rit.“ gilt für alle und trägt eine gestrichelte Linie bis zu ihrem Ende.
use super::*;
use velin_command::SetMarksCommand;
use velin_playback::tempo::{Gradual, gradual};

/// Ändert einen vorhandenen Verlauf. Ohne Angabe bleibt alles, wie es ist.
#[derive(Deserialize)]
pub(super) struct Change {
    id: String,
    /// Neue Worte, auf Wunsch mit Zieltempo.
    text: Option<String>,
    /// Zieltempo in Vierteln je Minute, null leitet es aus den Worten ab.
    goal: Option<u16>,
    /// Tempo am Ende in Prozent des Anfangs, null wie beim Ziel.
    share: Option<u16>,
    /// Neuer Beginn als Stelle im Stück.
    start: Option<usize>,
    /// Setzt „a tempo“ an das Ende.
    restore: Option<bool>,
    #[serde(flatten)]
    reach: wedges::Reach,
}

const CROSSED: &str = "Dieser Verlauf würde einen anderen überlappen.";
const TURNED: &str = "Das Ziel muss nach dem Start liegen.";
const RETURN: &str = "a tempo";

/// Beginn, Ende und Inhalt. Eine ältere Angabe ohne Ende reicht bis zum
/// Taktstrich.
pub(super) fn span(mark: &Mark, grid: &TickGrid<'_>) -> Result<Option<(usize, usize, Gradual)>> {
    let MarkParameters::Text(text) = &mark.parameters else {
        return Ok(None);
    };
    Ok(match (mark.kind, mark.anchor) {
        (MarkKind::TempoLine, MarkAnchor::TimeSpan { start, end }) => {
            let own = gradual(text).ok_or("Dieser Tempoverlauf ist nicht lesbar.")?;
            Some((grid.position(start)?, grid.position(end)?, own))
        }
        (MarkKind::Tempo, MarkAnchor::Position { time })
            if text == "rit" || text.starts_with("rit ") || text.starts_with("accel ") =>
        {
            let start = grid.position(time)?;
            gradual(text).map(|own| (start, bar_end(grid, start), own))
        }
        _ => None,
    })
}
fn bar_end(grid: &TickGrid<'_>, slot: usize) -> usize {
    let next = grid.bounds().iter().find(|b| **b > slot);
    next.copied().unwrap_or(grid.end())
}
/// Schreibt Stelle und Inhalt, eine ältere Angabe bekommt dabei ihr Ende.
fn write(
    mark: &mut Mark,
    grid: &TickGrid<'_>,
    (from, to): (usize, usize),
    own: &Gradual,
) -> Result<()> {
    mark.kind = MarkKind::TempoLine;
    mark.line.get_or_insert_default();
    mark.anchor = MarkAnchor::TimeSpan {
        start: grid.anchor(from)?,
        end: grid.anchor(to)?,
    };
    mark.parameters = MarkParameters::Text(own.text());
    Ok(())
}
fn crossed(
    list: &[Mark],
    grid: &TickGrid<'_>,
    own: Option<ObjectId>,
    (from, to): (usize, usize),
) -> Result<bool> {
    for mark in list.iter().filter(|m| Some(m.id()) != own) {
        if span(mark, grid)?.is_some_and(|s| s.0 < to && s.1 > from) {
            return Ok(true);
        }
    }
    Ok(false)
}
/// Tempoangabe an einer Stelle. Swing und ältere Verläufe zählen nicht.
fn tempo_at(list: &[Mark], time: TimeAnchor) -> Option<usize> {
    list.iter().position(|m| {
        m.kind == MarkKind::Tempo
            && m.anchor == MarkAnchor::Position { time }
            && !matches!(&m.parameters, MarkParameters::Text(t)
                if velin_playback::swing::parse(t).is_some() || gradual(t).is_some())
    })
}

/// Setzt, ändert oder entfernt einen Verlauf, sofern der Text einen meint.
pub(super) fn command(
    session: &mut DocumentSession,
    slot: usize,
    end: Option<usize>,
    text: &str,
) -> Result<bool> {
    let lower = text.to_lowercase();
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let mut list = score.marks.clone();
    let mut here = None;
    let mut next = grid.end();
    for (i, mark) in list.iter().enumerate() {
        match span(mark, &grid)? {
            Some(own) if own.0 == slot => here = Some((i, own)),
            Some(own) if own.0 > slot => next = next.min(own.0),
            _ => {}
        }
    }
    if matches!(lower.as_str(), "ohne tempo" | "ohne verlauf") {
        // „ohne tempo“ nimmt zuerst eine feste Angabe an dieser Stelle.
        let Some((i, _)) = here else {
            return Ok(false);
        };
        if lower == "ohne tempo" && tempo_at(&list, grid.anchor(slot)?).is_some() {
            return Ok(false);
        }
        list.remove(i);
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
        return Ok(true);
    }
    let bare = match lower.strip_prefix("tempo ") {
        Some(_) => text[6..].trim(),
        None => text,
    };
    let Some(mut own) = gradual(bare) else {
        return Ok(false);
    };
    if slot >= grid.end() {
        return Err("Außerhalb des Stücks".into());
    }
    if let Some((i, (_, old, before))) = here {
        // Neue Worte an derselben Stelle behalten Länge und Ziel.
        if own.goal.or(own.share).is_none() && own.up == before.up {
            (own.goal, own.share) = (before.goal, before.share);
        }
        let to = end.unwrap_or(old);
        if to <= slot || to > grid.end() {
            return Err(TURNED.into());
        }
        if crossed(&list, &grid, Some(list[i].id()), (slot, to))? {
            return Err(CROSSED.into());
        }
        write(&mut list[i], &grid, (slot, to), &own)?;
    } else {
        let to = end.unwrap_or_else(|| bar_end(&grid, slot).min(next));
        if to <= slot || to > grid.end() {
            return Err(TURNED.into());
        }
        if crossed(&list, &grid, None, (slot, to))? {
            return Err(CROSSED.into());
        }
        let order = session.revision().get().checked_add(1);
        let order = order.ok_or("Revision zu groß")?;
        let anchor = MarkAnchor::TimeSpan {
            start: grid.anchor(slot)?,
            end: grid.anchor(to)?,
        };
        let mut mark = Mark::new(id()?, MarkKind::TempoLine, anchor, order)?;
        mark.scope = MarkScope::Default;
        mark.parameters = MarkParameters::Text(own.text());
        list.push(mark);
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(true)
}

/// Ändert Worte, Ziel oder Enden. Ein „a tempo“ am Ende wandert mit.
pub(super) fn change(session: &mut DocumentSession, change: &Change) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let mut list = score.marks.clone();
    let gone = "Diesen Tempoverlauf gibt es nicht mehr.";
    let at = list.iter().position(|m| m.id().to_string() == change.id);
    let at = at.ok_or(gone)?;
    let (from, to, mut own) = span(&list[at], &grid)?.ok_or(gone)?;
    if let Some(text) = &change.text {
        let next = gradual(text.trim());
        own = next.ok_or("Schreibe zum Beispiel rit., poco a poco accel. oder rall. 80.")?;
    }
    match change.goal {
        Some(0) => (own.goal, own.share) = (None, None),
        Some(goal @ 1..=1000) => (own.goal, own.share) = (Some(goal), None),
        Some(_) => return Err("Tempo von 1 bis 1000 wählen.".into()),
        None => {}
    }
    match change.share {
        Some(0) => (own.goal, own.share) = (None, None),
        Some(share @ 10..=400) => (own.goal, own.share) = (None, Some(share)),
        Some(_) => return Err("Wähle 10 bis 400 % des bisherigen Tempos.".into()),
        None => {}
    }
    let wanted = (
        change.start.unwrap_or(from),
        wedges::target(score, &grid, &change.reach, MarkScope::Default, to)?,
    );
    if wanted.1 <= wanted.0 || wanted.1 > grid.end() {
        return Err(TURNED.into());
    }
    if crossed(&list, &grid, Some(list[at].id()), wanted)? {
        return Err(CROSSED.into());
    }
    write(&mut list[at], &grid, wanted, &own)?;
    if wanted.1 != to
        && to < grid.end()
        && let Some(back) = tempo_at(&list, grid.anchor(to)?)
        && list[back].parameters == MarkParameters::Text(RETURN.into())
    {
        let next = grid.anchor(wanted.1)?;
        if wanted.1 == grid.end() || tempo_at(&list, next).is_some() {
            // Am Schlussstrich oder vor einem neuen Tempo kehrt nichts zurück.
            list.remove(back);
        } else {
            list[back].anchor = MarkAnchor::Position { time: next };
        }
    }
    if change.restore == Some(true) {
        if wanted.1 == grid.end() {
            return Err("Nach dem Schlussstrich kehrt kein Tempo zurück.".into());
        }
        let time = grid.anchor(wanted.1)?;
        if tempo_at(&list, time).is_some() {
            return Err("Dort steht schon ein Tempo.".into());
        }
        let order = session.revision().get().checked_add(1);
        let order = order.ok_or("Revision zu groß")?;
        let anchor = MarkAnchor::Position { time };
        let mut mark = Mark::new(id()?, MarkKind::Tempo, anchor, order)?;
        mark.scope = MarkScope::Default;
        mark.parameters = MarkParameters::Text(RETURN.into());
        list.push(mark);
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(())
}

/// Angaben eines Verlaufs für Satz und Fenster.
pub(super) fn describe(mark: &Mark, grid: &TickGrid<'_>) -> Result<Option<Value>> {
    let Some((from, to, own)) = span(mark, grid)? else {
        return Ok(None);
    };
    Ok(Some(json!({
        "id": mark.id().to_string(), "kind": "gradual", "staff": 0, "all": true,
        "slot": from, "end": to, "value": own.words, "up": own.up, "goal": own.goal,
        "share": own.share
    })))
}
/// Ergänzt das Tempo an beiden Enden und schlägt die Rückkehr vor, solange
/// am Ende nichts anderes steht.
pub(super) fn complete(score: &Score, grid: &TickGrid<'_>, marks: &mut [Value]) -> Result<()> {
    if !marks.iter().any(|m| m["kind"] == "gradual") {
        return Ok(());
    }
    let paces = velin_playback::paces(score, grid)?;
    let taken: Vec<u64> = marks
        .iter()
        .filter(|m| m["kind"] == "gradual" || m["kind"] == "tempo" && m["text"].is_null())
        .filter_map(|m| m["slot"].as_u64())
        .collect();
    for mark in marks.iter_mut().filter(|m| m["kind"] == "gradual") {
        let slot = mark["slot"].as_u64().unwrap_or(0) as usize;
        if let Some((from, to)) = paces.get(&slot) {
            mark["pace"] = json!([from.round(), to.round()]);
        }
        let end = mark["end"].as_u64().unwrap_or(0);
        mark["offer"] = match end < grid.end() as u64 && !taken.contains(&end) {
            true => json!({"to": {"value": RETURN}}),
            false => json!({}),
        };
    }
    Ok(())
}
