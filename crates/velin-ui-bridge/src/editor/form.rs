//! Wiederholungen, Klammern und Sprünge. Bereiche gelten für ganze Takte,
//! die Besuchsfolge bestimmt `velin_playback::form`.
use super::*;
use velin_command::{EditCommand, SetFormCommand};
use velin_layout::Bar;
use velin_model::{FormLink, FormLinkKind, JumpEnd};
use velin_playback::form::{Form, Problem};

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Kind {
    Repeat,
    /// Nur der Anfang, nur das Ende oder Ende und neuer Anfang.
    Open,
    Close,
    Both,
    Volta,
    Segno,
    Coda,
    Fine,
    ToCoda,
    DaCapo,
    DalSegno,
    /// Benanntes Ziel und der Sprung dorthin.
    Place,
    #[serde(rename = "goto")]
    GoTo,
    /// Entfernt alle Formzeichen der Takte.
    Clear,
}
#[derive(Deserialize)]
pub(super) struct Change {
    kind: Kind,
    first: usize,
    last: usize,
    /// Durchläufe insgesamt.
    count: Option<u8>,
    /// Durchläufe einer Klammer.
    #[serde(default)]
    numbers: Vec<u8>,
    /// Ob die Klammer rechts schließt.
    closed: Option<bool>,
    /// Eine neue Wiederholung löst ab, was sie nur teilweise deckt.
    #[serde(default)]
    replace: bool,
    /// `fine` oder `coda`.
    until: Option<String>,
    /// Name eines freien Ziels oder das Zeichen hinter „Zur“.
    #[serde(default)]
    name: String,
}

/// Eintrag mit Taktnummern statt Ankern.
struct Entry {
    link: FormLink,
    from: usize,
    to: usize,
}
fn entries(score: &Score, grid: &TickGrid<'_>) -> Vec<Entry> {
    let bar = |anchor| {
        let tick = grid.position(anchor).ok()?;
        Some(grid.bounds().partition_point(|b| *b <= tick) - 1)
    };
    let links = score.form_links.iter();
    links
        .filter_map(|link| {
            let from = bar(link.start)?;
            let to = link.end.map_or(Some(from + 1), bar)?;
            Some(Entry {
                link: link.clone(),
                from,
                to,
            })
        })
        .collect()
}
/// Anfang eines Takts oder das Ende des Stücks.
fn start(grid: &TickGrid<'_>, bar: usize) -> Result<TimeAnchor> {
    Ok(grid.anchor(grid.bounds()[bar])?)
}
/// Verbindet offene Sprünge mit dem einzigen passenden Ziel.
fn connect(links: &mut [FormLink]) {
    let only = |kinds: [FormLinkKind; 2]| {
        let mut found = links.iter().filter(|l| kinds.contains(&l.kind));
        let first = found.next()?.id();
        found.next().is_none().then_some(first)
    };
    let places: Vec<_> = links
        .iter()
        .filter(|l| l.kind == FormLinkKind::Place)
        .map(|l| (l.name.clone(), l.id()))
        .collect();
    let segno = only([FormLinkKind::Segno, FormLinkKind::DoubleSegno]);
    let coda = only([FormLinkKind::Coda, FormLinkKind::DoubleCoda]);
    for link in links.iter_mut().filter(|l| l.target.is_none()) {
        match link.kind {
            FormLinkKind::DalSegno => link.target = segno,
            FormLinkKind::ToCoda => link.target = coda,
            FormLinkKind::GoTo => {
                link.target = places.iter().find(|p| p.0 == link.name).map(|p| p.1);
            }
            _ => {}
        }
    }
}
/// Ob eine Klammer von selbst schließt: alle außer der letzten ihrer Reihe.
fn shuts(links: &[FormLink], link: &FormLink) -> bool {
    let own = links
        .iter()
        .filter(|l| l.target.is_some() && l.target == link.target);
    let most = own.flat_map(|l| l.volta_numbers.iter().copied()).max();
    let most = most.unwrap_or(1).max(2);
    link.volta_numbers.iter().any(|n| *n < most)
}
pub(super) fn closed(links: &[FormLink], link: &FormLink) -> bool {
    link.closed.unwrap_or_else(|| shuts(links, link))
}
/// Setzt Anfang oder Ende einer Wiederholung an einen Taktstrich. Das
/// jeweils andere Ende folgt aus dem, was schon da ist.
fn bound(
    links: &mut Vec<FormLink>,
    known: &[Entry],
    grid: &TickGrid<'_>,
    kind: Kind,
    (first, last): (usize, usize),
) -> Result<()> {
    let count = grid.bounds().len() - 1;
    let blocks: Vec<_> = known
        .iter()
        .filter(|e| e.link.kind == FormLinkKind::Repeat)
        .map(|e| (e.link.id(), e.from, e.to))
        .collect();
    let bare = |id| !known.iter().any(|e| e.link.target == Some(id));
    let set =
        |links: &mut Vec<FormLink>, id, from: Option<usize>, to: Option<usize>| -> Result<()> {
            if let Some(own) = links.iter_mut().find(|l| l.id() == id) {
                if let Some(from) = from {
                    own.start = start(grid, from)?;
                }
                if let Some(to) = to {
                    own.end = Some(start(grid, to)?);
                }
            }
            Ok(())
        };
    let fresh = |from, to| -> Result<FormLink> {
        let mut own = FormLink::new(id()?, FormLinkKind::Repeat, start(grid, from)?);
        own.end = Some(start(grid, to)?);
        Ok(own)
    };
    let mut open;
    if kind == Kind::Open {
        if let Some(own) = blocks.iter().find(|b| b.1 == first) {
            let id = own.0;
            links.retain(|l| l.id() != id);
            release(links);
            return Ok(());
        }
        open = Some((first, None));
    } else {
        let to = last + 1;
        let around = blocks.iter().find(|b| (b.1..b.2).contains(&last));
        match around {
            Some(own) if own.2 == to && kind == Kind::Close => {
                let id = own.0;
                links.retain(|l| l.id() != id);
                release(links);
                return Ok(());
            }
            Some(own) if own.2 == to => open = Some((to, None)),
            Some(own) => {
                if !bare(own.0) {
                    return Err("In dieser Wiederholung stehen Klammern.".into());
                }
                set(links, own.0, None, Some(to))?;
                open = Some((to, Some(own.2)));
            }
            None => {
                let before = blocks.iter().map(|b| b.2).filter(|e| *e <= last).max();
                links.push(fresh(before.unwrap_or(0), to)?);
                open = Some((to, None));
            }
        }
        open = open.filter(|_| kind == Kind::Both);
        if kind == Kind::Both && to >= count {
            return Err("Hier endet das Stück.".into());
        }
    }
    let Some((from, rest)) = open else {
        return Ok(());
    };
    // Ein Anfang mitten in einer Wiederholung verschiebt deren Beginn.
    let around = blocks.iter().find(|b| b.1 < from && from < b.2);
    if let Some(own) = around.filter(|_| kind == Kind::Open) {
        return set(links, own.0, Some(from), None);
    }
    if blocks.iter().any(|b| b.1 == from) {
        return Ok(());
    }
    let next = blocks.iter().map(|b| b.1).filter(|b| *b > from).min();
    links.push(fresh(from, rest.or(next).unwrap_or(count))?);
    Ok(())
}
/// Löst Verweise auf entfernte Einträge. Klammern ohne Block entfallen.
fn release(links: &mut Vec<FormLink>) {
    let known: Vec<_> = links.iter().map(FormLink::id).collect();
    let gone = |l: &FormLink| l.target.is_some_and(|t| !known.contains(&t));
    links.retain(|l| l.kind != FormLinkKind::Volta || !gone(l));
    for link in links.iter_mut() {
        if link.target.is_some_and(|t| !known.contains(&t)) {
            link.target = None;
        }
    }
}

pub(super) fn change(session: &mut DocumentSession, wanted: &Change) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let (first, last) = (wanted.first, wanted.last);
    if first > last || last >= score.measures.len() {
        return Err("Ungültiger Taktbereich".into());
    }
    let (from, to) = (first, last + 1);
    let known = entries(score, &grid);
    let mut links = score.form_links.clone();
    let same = |kind: FormLinkKind| {
        let mut own = known.iter().filter(|e| e.link.kind == kind);
        own.find(|e| e.from == from && (e.link.end.is_none() || e.to == to))
            .map(|e| e.link.id())
    };
    let point =
        |kind, bar| -> Result<FormLink> { Ok(FormLink::new(id()?, kind, start(&grid, bar)?)) };
    let toggle = |links: &mut Vec<FormLink>, old: Option<ObjectId>, new: FormLink| match old {
        Some(old) => links.retain(|l| l.id() != old),
        None => links.push(new),
    };
    match wanted.kind {
        Kind::Clear => {
            let within = |e: &Entry| e.from < to && e.to > from;
            let gone: Vec<_> = known.iter().filter(|e| within(e)).collect();
            links.retain(|l| !gone.iter().any(|e| e.link.id() == l.id()));
            release(&mut links);
        }
        Kind::Repeat => {
            let count = wanted.count.filter(|&n| n != 2);
            if wanted.count.is_some_and(|n| !(2..=99).contains(&n)) {
                return Err("Eine Wiederholung hat 2 bis 99 Durchläufe.".into());
            }
            let old = same(FormLinkKind::Repeat);
            let old = links.iter_mut().find(|l| Some(l.id()) == old);
            match old {
                Some(old) if old.repeat_count != count => old.repeat_count = count,
                Some(old) => {
                    let old = old.id();
                    links.retain(|l| l.id() != old);
                    release(&mut links);
                }
                None => {
                    // Auf Wunsch weichen schlichte Wiederholungen, die der
                    // Bereich nur teilweise deckt. Verschachtelt bleiben sie.
                    let bare = |e: &Entry| {
                        let own = Some(e.link.id());
                        e.link.kind == FormLinkKind::Repeat
                            && e.from < to
                            && e.to > from
                            && (e.from < from) == (e.to < to)
                            && (e.from, e.to) != (from, to)
                            && !known.iter().any(|k| k.link.target == own)
                    };
                    let gone: Vec<_> = known.iter().filter(|e| wanted.replace && bare(e)).collect();
                    links.retain(|l| !gone.iter().any(|e| e.link.id() == l.id()));
                    let mut link = point(FormLinkKind::Repeat, from)?;
                    link.end = Some(start(&grid, to)?);
                    link.repeat_count = count;
                    links.push(link);
                }
            }
        }
        Kind::Open | Kind::Close | Kind::Both => {
            bound(&mut links, &known, &grid, wanted.kind, (first, last))?;
        }
        Kind::Volta => {
            let mut numbers = wanted.numbers.clone();
            numbers.sort_unstable();
            numbers.dedup();
            if numbers.is_empty() || numbers.iter().any(|n| !(1..=99).contains(n)) {
                return Err("Nenne die Durchläufe der Klammer, etwa 1 oder 1 3.".into());
            }
            let old = same(FormLinkKind::Volta);
            if let Some(old) = links.iter_mut().find(|l| Some(l.id()) == old) {
                let turns = wanted
                    .closed
                    .is_some_and(|c| c != closed(&score.form_links, old));
                if turns {
                    old.volta_numbers = numbers;
                    old.closed = wanted.closed;
                } else if old.volta_numbers == numbers {
                    let old = old.id();
                    links.retain(|l| l.id() != old);
                } else {
                    old.volta_numbers = numbers;
                }
            } else {
                let form = Form::read(score, &grid).map_err(|p| p.text)?;
                let block = form.blocks.iter().find(|b| {
                    let free = !b.endings.iter().any(|e| e.from < to && from < e.to);
                    free && from >= b.from && from <= b.region()
                });
                let block = if let Some(block) = block {
                    // Mit der ersten Klammer endet der Bereich, gleich ob er
                    // vorher kürzer oder länger war.
                    if block.endings.is_empty() && to != block.to {
                        let own = links.iter_mut().find(|l| l.id() == block.id);
                        own.ok_or("Die Wiederholung fehlt.")?.end = Some(start(&grid, to)?);
                    }
                    block.id
                } else {
                    // Ohne Anfang gilt der Beginn des Stücks oder das Ende
                    // der vorigen Wiederholung.
                    let ends = form.blocks.iter().map(|b| b.region());
                    let begin = ends.filter(|&r| r <= from).max().unwrap_or(0);
                    let mut repeat = point(FormLinkKind::Repeat, begin)?;
                    repeat.end = Some(start(&grid, to)?);
                    let block = repeat.id();
                    links.push(repeat);
                    block
                };
                let mut volta = point(FormLinkKind::Volta, from)?;
                volta.end = Some(start(&grid, to)?);
                volta.volta_numbers = numbers;
                volta.closed = wanted.closed;
                volta.target = Some(block);
                links.push(volta);
            }
        }
        Kind::Segno | Kind::Coda => {
            let kind = match wanted.kind {
                Kind::Segno => FormLinkKind::Segno,
                _ => FormLinkKind::Coda,
            };
            toggle(&mut links, same(kind), point(kind, from)?);
            release(&mut links);
        }
        Kind::Place | Kind::GoTo => {
            let name = wanted.name.trim();
            if name.is_empty() || name.chars().count() > 40 {
                return Err("Nenne das Sprungziel, etwa: ziel Refrain.".into());
            }
            let (kind, bar) = match wanted.kind {
                Kind::Place => (FormLinkKind::Place, from),
                _ => (FormLinkKind::GoTo, last),
            };
            let taken = |l: &&FormLink| l.kind == kind && l.name.as_deref() == Some(name);
            let old = known.iter().find(|e| e.link.kind == kind && e.from == bar);
            let equal = old.is_some_and(|o| o.link.name.as_deref() == Some(name));
            if kind == FormLinkKind::Place && !equal && links.iter().any(|l| taken(&l)) {
                return Err(format!("Ein Ziel „{name}“ gibt es schon.").into());
            }
            if let Some(old) = old {
                links.retain(|l| l.id() != old.link.id());
            }
            if !equal {
                let mut link = point(kind, bar)?;
                link.name = Some(name.to_owned());
                links.push(link);
            }
            release(&mut links);
        }
        // Diese Zeichen wirken am Ende des letzten gewählten Takts.
        Kind::Fine | Kind::ToCoda | Kind::DaCapo | Kind::DalSegno => {
            let kind = match wanted.kind {
                Kind::Fine => FormLinkKind::Fine,
                Kind::ToCoda => FormLinkKind::ToCoda,
                Kind::DaCapo => FormLinkKind::DaCapo,
                _ => FormLinkKind::DalSegno,
            };
            let returns = matches!(wanted.kind, Kind::DaCapo | Kind::DalSegno);
            let until = match wanted.until.as_deref() {
                Some("fine") if returns => Some(JumpEnd::Fine),
                Some("coda") if returns => Some(JumpEnd::Coda),
                None => None,
                _ => return Err("Unbekanntes Sprungziel".into()),
            };
            let old = known.iter().find(|e| {
                let jump = matches!(e.link.kind, FormLinkKind::DaCapo | FormLinkKind::DalSegno);
                e.from == last && (e.link.kind == kind || (returns && jump))
            });
            let sign = Some(wanted.name.trim()).filter(|n| !n.is_empty());
            let sign = sign
                .filter(|_| kind == FormLinkKind::ToCoda)
                .map(|_| "coda");
            let equal = old.is_some_and(|o| {
                let same = o.link.name.as_deref() == sign;
                o.link.kind == kind && o.link.until == until && same
            });
            if let Some(old) = old {
                links.retain(|l| l.id() != old.link.id());
            }
            if !equal {
                let mut link = point(kind, last)?;
                link.until = until;
                link.name = sign.map(str::to_owned);
                links.push(link);
            }
        }
    }
    if wanted.kind != Kind::Clear {
        connect(&mut links);
    }
    // Was sich von selbst ergibt, bleibt ohne Angabe.
    let usual: Vec<_> = links.iter().map(|l| shuts(&links, l)).collect();
    for (link, usual) in links.iter_mut().zip(usual) {
        link.closed = link.closed.filter(|c| *c != usual);
    }
    // Ein widersprüchlicher Aufbau wird gar nicht erst übernommen.
    let mut probe = score.clone();
    probe.form_links.clone_from(&links);
    if let Err(problem) = Form::read(&probe, &grid) {
        return Err(problem.text.into());
    }
    if links != score.form_links {
        session.execute(Box::new(SetFormCommand::new(score.id(), links)))?;
    }
    Ok(())
}
/// Ein gezogenes Ende einer Klammer. Es rastet am nächsten Taktstrich ein.
#[derive(Deserialize)]
pub(super) struct Stretch {
    id: String,
    start: Option<usize>,
    end: Option<usize>,
    /// So viele Takte weiter rechts endet sie.
    #[serde(default)]
    bars: isize,
}
/// Zieht eine Klammer länger oder kürzer. Was am selben Taktstrich beginnt
/// oder endet, geht mit: das Wiederholungszeichen und die nächste Klammer.
pub(super) fn stretch(session: &mut DocumentSession, wish: &Stretch) -> Result<()> {
    const SHORT: &str = "Eine Klammer umfasst mindestens einen Takt.";
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let count = score.measures.len();
    let mut known = entries(score, &grid);
    let at = known
        .iter()
        .position(|e| e.link.kind == FormLinkKind::Volta && e.link.id().to_string() == wish.id);
    let at = at.ok_or("Diese Klammer gibt es nicht mehr.")?;
    let near = |slot: usize| {
        let bounds = grid.bounds().iter().enumerate();
        bounds.min_by_key(|b| b.1.abs_diff(slot)).map_or(0, |b| b.0)
    };
    let (from, to) = (known[at].from, known[at].to);
    let (old, new) = match (wish.start, wish.end) {
        (Some(slot), _) => (from, near(slot)),
        (_, Some(slot)) => (to, near(slot)),
        _ => (to, to.saturating_add_signed(wish.bars).min(count)),
    };
    if old == new {
        return Ok(());
    }
    if (old == from && new >= to) || (old == to && new <= from) {
        return Err(SHORT.into());
    }
    let block = known[at].link.target;
    let own = |e: &Entry| {
        let volta = e.link.kind == FormLinkKind::Volta && e.link.target == block;
        block.is_some() && (volta || Some(e.link.id()) == block)
    };
    // Die Klammern dahinter weichen aus, statt zu verschwinden.
    let mut edge = new;
    let mut order: Vec<_> = (0..known.len()).filter(|&i| own(&known[i])).collect();
    order.sort_by_key(|&i| known[i].from);
    if order.is_empty() {
        order.push(at);
    }
    for i in order {
        let own = &mut known[i];
        let long = own.to - own.from;
        if own.from == old && (i == at || own.link.kind == FormLinkKind::Volta) {
            own.from = new;
        } else if i != at && own.link.kind == FormLinkKind::Volta && old < new && own.from >= old {
            own.from = own.from.max(edge);
        }
        if own.to == old && (i != at || old == to) {
            own.to = new;
        } else if own.to <= own.from && i != at && old < new {
            own.to = own.from + long;
        }
        if own.from >= own.to {
            return Err(SHORT.into());
        }
        if own.to > count {
            return Err("Hier endet das Stück.".into());
        }
        if own.link.kind == FormLinkKind::Volta && own.from >= old.min(new) {
            edge = edge.max(own.to);
        }
    }
    let mut links = score.form_links.clone();
    for own in &known {
        let link = links.iter_mut().find(|l| l.id() == own.link.id());
        if let Some(link) = link.filter(|l| l.end.is_some()) {
            link.start = start(&grid, own.from)?;
            link.end = Some(start(&grid, own.to)?);
        }
    }
    let mut probe = score.clone();
    probe.form_links.clone_from(&links);
    if let Err(problem) = Form::read(&probe, &grid) {
        return Err(problem.text.into());
    }
    if links != score.form_links {
        session.execute(Box::new(SetFormCommand::new(score.id(), links)))?;
    }
    Ok(())
}
/// Formzeichen ohne den Takt `bar`, bevor dieser entfernt wird.
pub(super) fn without(score: &Score, bar: usize) -> Result<Option<Box<dyn EditCommand>>> {
    if score.form_links.is_empty() {
        return Ok(None);
    }
    let grid = TickGrid::new(score)?;
    let mut links = Vec::new();
    for mut entry in entries(score, &grid) {
        let whole = entry.from == bar && entry.to == bar + 1;
        if whole {
            continue;
        }
        if entry.from == bar {
            entry.link.start = start(&grid, bar + 1)?;
        }
        if entry.to == bar && entry.link.end.is_some() {
            entry.link.end = Some(start(&grid, bar + 1)?);
        }
        links.push(entry.link);
    }
    release(&mut links);
    let command = SetFormCommand::new(score.id(), links);
    Ok(Some(Box::new(command)))
}

/// Trägt Wiederholungsstriche in die Takte ein.
pub(super) fn barlines(score: &Score, grid: &TickGrid<'_>, bars: &mut [Bar]) {
    let Ok(form) = Form::read(score, grid) else {
        return;
    };
    for block in &form.blocks {
        // Am Anfang des Stücks versteht sich der Beginn von selbst.
        bars[block.from].open |= block.from > 0;
        if block.endings.is_empty() {
            bars[block.to - 1].close = true;
        }
        for ending in &block.endings {
            let returns = ending.passes.iter().any(|p| *p < block.passes);
            bars[ending.to - 1].close |= returns;
        }
    }
}
/// Erste Takte aller Klammern, die nicht unmittelbar auf ihren Stammteil folgen.
pub(super) fn later(score: &Score, grid: &TickGrid<'_>) -> Vec<usize> {
    let Ok(form) = Form::read(score, grid) else {
        return Vec::new();
    };
    let endings = form.blocks.iter().flat_map(|b| b.endings.iter().skip(1));
    endings.map(|e| e.from).collect()
}
/// Beginn der weiteren Klammern, wenn an `slot` die erste einer Reihe beginnt.
pub(super) fn others(score: &Score, grid: &TickGrid<'_>, slot: usize) -> Vec<usize> {
    let bounds = grid.bounds();
    let Ok(form) = Form::read(score, grid) else {
        return Vec::new();
    };
    let own = |e: &velin_playback::form::Ending| bounds[e.from] == slot;
    let block = form
        .blocks
        .iter()
        .find(|b| b.endings.first().is_some_and(own));
    let rest = block.into_iter().flat_map(|b| b.endings.iter().skip(1));
    rest.map(|e| bounds[e.from]).collect()
}
/// Beginn des Stammteils, Beginn der ersten Klammer und alle Klammern.
type Fork = (usize, usize, Vec<(usize, usize)>);
/// Verlauf über die Klammern hinweg, in Ticks.
pub(super) struct Ways {
    blocks: Vec<Fork>,
}
impl Ways {
    pub(super) fn read(score: &Score, grid: &TickGrid<'_>) -> Self {
        let bounds = grid.bounds();
        let form = Form::read(score, grid).ok();
        let blocks = form.iter().flat_map(|f| &f.blocks);
        let blocks = blocks.filter_map(|b| {
            let first = b.endings.first()?.from;
            let all = b.endings.iter().map(|e| (bounds[e.from], bounds[e.to]));
            Some((bounds[b.from], bounds[first], all.collect()))
        });
        Self {
            blocks: blocks.collect(),
        }
    }
    /// Führt etwas aus dem Stammteil in eine spätere Klammer: das Ende des
    /// Stammteils und der Beginn dieser Klammer.
    pub(super) fn leap(&self, from: usize, to: usize) -> Option<(usize, usize)> {
        self.blocks.iter().find_map(|(start, fork, all)| {
            let own = all.iter().skip(1).find(|e| (e.0..e.1).contains(&to))?;
            (*start..*fork).contains(&from).then_some((*fork, own.0))
        })
    }
    /// Bis hierhin geht es ab `slot` ohne Sprung weiter.
    pub(super) fn stop(&self, slot: usize) -> usize {
        let stops = self.blocks.iter().filter_map(|(start, fork, all)| {
            if (*start..*fork).contains(&slot) {
                return all.first().map(|e| e.1);
            }
            let returns = all.iter().rev().skip(1);
            let mut returns = returns.filter(|e| (e.0..e.1).contains(&slot));
            returns.next().map(|e| e.1)
        });
        stops.min().unwrap_or(usize::MAX)
    }
    /// Ende des Stammteils um `slot` und seine weiteren Klammern.
    pub(super) fn further(&self, slot: usize) -> Option<(usize, &[(usize, usize)])> {
        let mut own = self.blocks.iter();
        let own = own.find(|b| (b.0..b.1).contains(&slot))?;
        Some((own.1, own.2.get(1..).unwrap_or(&[])))
    }
}
/// Trägt je Takt ein, wohin die Musik von dort springt.
pub(super) fn goals(score: &Score, grid: &TickGrid<'_>, bars: &mut [Bar]) {
    let runs = Form::read(score, grid).and_then(|f| Ok((f.runs(0)?, f)));
    let Ok((runs, form)) = runs else { return };
    for pair in runs.windows(2) {
        let (from, to) = (pair[0].to - 1, pair[1].from);
        // Eine übersprungene Klammer ist kein Sprung im Notenbild.
        if form.leap(from, to).is_none() {
            bars[from].goal.get_or_insert(to);
        }
    }
}
/// Klammern und Sprungzeichen für Satz und Fenster.
pub(super) fn labels(score: &Score, grid: &TickGrid<'_>) -> Vec<Value> {
    let known = entries(score, grid);
    let passes = |id| {
        let own = known.iter().filter(|e| e.link.target == Some(id));
        let numbers = own.flat_map(|e| e.link.volta_numbers.iter().copied());
        numbers.max()
    };
    let known = known.iter().filter_map(|entry| {
        let Entry { link, from, to } = entry;
        let bounds = grid.bounds();
        let (slot, end) = (bounds[*from], bounds[*to]);
        let base = json!({"id":link.id().to_string(),"all":true,"staff":0,"slot":slot,"end":end});
        let with = |kind: &str, value: String| {
            let mut mark = base.clone();
            mark["kind"] = kind.into();
            mark["value"] = value.into();
            Some(mark)
        };
        let until = match link.until {
            Some(JumpEnd::Fine) => " al Fine",
            Some(JumpEnd::Coda) => " al Coda",
            None => "",
        };
        match link.kind {
            FormLinkKind::Repeat => {
                let count = link.repeat_count.filter(|_| passes(link.id()).is_none())?;
                with("times", format!("{count}×"))
            }
            FormLinkKind::Volta => {
                let numbers = link.volta_numbers.iter().map(|n| format!("{n}."));
                let mut mark = with("volta", numbers.collect::<Vec<_>>().join(" "))?;
                mark["closed"] = closed(&score.form_links, link).into();
                Some(mark)
            }
            FormLinkKind::Segno | FormLinkKind::DoubleSegno => with("segno", "\u{E047}".into()),
            FormLinkKind::Coda | FormLinkKind::DoubleCoda => with("coda", "\u{E048}".into()),
            FormLinkKind::Fine => with("jump", "Fine".into()),
            FormLinkKind::ToCoda if link.name.is_some() => {
                let mut mark = with("jump", "Zur Coda".into())?;
                mark["sign"] = "\u{E048}".into();
                Some(mark)
            }
            FormLinkKind::ToCoda => with("jump", "Zur Coda".into()),
            FormLinkKind::Place => with("place", link.name.clone()?),
            FormLinkKind::GoTo => with("jump", format!("Weiter bei {}", link.name.clone()?)),
            FormLinkKind::DaCapo => with("jump", format!("D.C.{until}")),
            FormLinkKind::DalSegno => with("jump", format!("D.S.{until}")),
        }
    });
    known.collect()
}
/// Befund für die Oberfläche.
pub(super) fn problem(score: &Score) -> Value {
    if score.form_links.is_empty() {
        return Value::Null;
    }
    let found = TickGrid::new(score).ok().and_then(|g| {
        let Problem { bar, text, .. } = Form::check(score, &g)?;
        Some(json!({"bar":bar,"text":text}))
    });
    found.unwrap_or(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Beide Enden einer Klammer lassen sich ziehen, die nächste weicht aus.
    #[test]
    fn endings_are_dragged_from_bar_to_bar() {
        let mut e = piece(9);
        let state = set(&mut e, "repeat", 1, 3, json!({}));
        assert!(state["marks"].as_array().unwrap().is_empty());
        set(&mut e, "volta", 3, 3, json!({"numbers":[1]}));
        let state = set(&mut e, "volta", 4, 4, json!({"numbers":[2]}));
        let spans = |state: &Value| -> Vec<(usize, usize)> {
            let marks = state["marks"].as_array().unwrap().iter();
            let own = marks.filter(|m| m["kind"] == "volta");
            let bar = |v: &Value| v.as_u64().unwrap() as usize / BAR;
            let mut all: Vec<_> = own.map(|m| (bar(&m["slot"]), bar(&m["end"]))).collect();
            all.sort_unstable();
            all
        };
        let marks = state["marks"].as_array().unwrap();
        let id = |value: &str| {
            let own = marks.iter().find(|m| m["value"] == value).unwrap();
            assert_eq!(own["edges"].as_array().unwrap().len(), 2);
            own["id"].clone()
        };
        let (one, two) = (id("1."), id("2."));
        let pull = |e: &mut Editor, id: &Value, side: &str, to: usize| {
            ok(e, json!({"op":"volta","id":id,side:to}))
        };
        // Ein Drittel neben dem Strich zählt noch zu ihm.
        let state = pull(&mut e, &one, "end", 5 * BAR + BAR / 3);
        assert_eq!(spans(&state), [(2, 5), (5, 6)]);
        assert_eq!(state["bars"][4]["close"], true);
        assert_eq!(state["bars"][2]["close"], false);
        let state = pull(&mut e, &two, "end", 8 * BAR);
        assert_eq!(spans(&state), [(2, 5), (5, 8)]);
        // Der gemeinsame Strich gehört beiden.
        let state = pull(&mut e, &two, "start", 4 * BAR);
        assert_eq!(spans(&state), [(2, 4), (4, 8)]);
        assert_eq!(state["bars"][3]["close"], true);
        let state = pull(&mut e, &one, "start", BAR);
        assert_eq!(spans(&state), [(1, 4), (4, 8)]);
        let state = ok(&mut e, json!({"op":"volta","id":two,"bars":-1}));
        assert_eq!(spans(&state), [(1, 4), (4, 7)]);
        for (id, side, to) in [(&one, "end", BAR), (&two, "start", 8 * BAR)] {
            let reply = ask(&mut e, json!({"op":"volta","id":id,side:to}));
            assert!(reply["error"].is_string());
        }
        let state = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(spans(&state), [(1, 4), (4, 8)]);
    }
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;
    const BAR: usize = TickGrid::WHOLE;
    fn options(repeats: bool) -> velin_playback::Options {
        velin_playback::Options {
            linear: !repeats,
            ..Default::default()
        }
    }

    fn ask(e: &mut Editor, command: Value) -> Value {
        e.request(command.to_string().as_bytes())
    }
    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = ask(e, command.clone());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    /// Jeder Takt trägt eine Ganze mit eigener Höhe, C4 bis H4 und weiter.
    fn piece(count: usize) -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":count,"meter":"4/4","title":"Form"}),
        );
        for bar in 0..count {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":bar*BAR,"pitch":bar,"length":0}),
            );
        }
        e
    }
    /// Setzt ein Zeichen, Takte zählen ab 1.
    fn set(e: &mut Editor, kind: &str, first: usize, last: usize, more: Value) -> Value {
        let mut command = json!({"op":"form","kind":kind,"first":first-1,"last":last-1});
        for (key, value) in more.as_object().into_iter().flatten() {
            command[key] = value.clone();
        }
        ok(e, command)
    }
    fn heard(e: &Editor, repeats: bool) -> Vec<(usize, u8)> {
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::play(score, 0, 1., options(repeats)).unwrap();
        for (k, note) in line.notes.iter().enumerate() {
            assert_eq!(note.start, k as u64 * 96_000);
        }
        assert_eq!(line.end, line.notes.len() as u64 * 96_000);
        let visit = |n: &velin_playback::Note| (line.slot(n.start) / BAR + 1, n.velocity);
        line.notes.iter().map(visit).collect()
    }
    fn order(e: &Editor) -> Vec<usize> {
        heard(e, true).into_iter().map(|v| v.0).collect()
    }

    /// MS-162, MS-163 und MS-258.
    #[test]
    fn repeats_count_their_passes() {
        let mut e = piece(4);
        let state = set(&mut e, "repeat", 2, 3, json!({}));
        assert_eq!(state["bars"][1]["open"], true);
        assert_eq!(state["bars"][2]["close"], true);
        assert_eq!(order(&e), [1, 2, 3, 2, 3, 4]);
        let state = set(&mut e, "repeat", 2, 3, json!({"count":3}));
        assert_eq!(state["marks"][0]["value"], "3×");
        assert_eq!(order(&e), [1, 2, 3, 2, 3, 2, 3, 4]);
        let once: Vec<_> = heard(&e, false).into_iter().map(|v| v.0).collect();
        assert_eq!(once, [1, 2, 3, 4]);
        // Verschachtelt zählt der innere Block je Durchlauf neu.
        set(&mut e, "repeat", 1, 4, json!({}));
        let inner = [1, 2, 3, 2, 3, 2, 3, 4];
        assert_eq!(order(&e), [inner, inner].concat());
        let reply = ask(
            &mut e,
            json!({"op":"form","kind":"repeat","first":2,"last":3}),
        );
        assert!(reply["error"].as_str().unwrap().contains("überschneiden"));
        // Auf Wunsch löst der neue Bereich den alten ab, der äußere bleibt.
        set(&mut e, "repeat", 3, 4, json!({"replace":true}));
        assert_eq!(order(&e), [1, 2, 3, 4, 3, 4, 1, 2, 3, 4, 3, 4]);
        let state = set(&mut e, "clear", 1, 4, json!({}));
        assert_eq!(state["bars"][2]["close"], false);
        assert_eq!(order(&e), [1, 2, 3, 4]);
    }
    /// MS-164, MS-165 und W10.08.
    #[test]
    fn endings_belong_to_their_passes() {
        let mut e = piece(3);
        set(&mut e, "volta", 2, 2, json!({"numbers":[1]}));
        let state = set(&mut e, "volta", 3, 3, json!({"numbers":[2]}));
        assert_eq!(order(&e), [1, 2, 1, 3]);
        assert_eq!(state["bars"][1]["close"], true);
        assert_eq!(state["bars"][2]["close"], false);
        let mut e = piece(4);
        set(&mut e, "volta", 2, 2, json!({"numbers":[3,1]}));
        set(&mut e, "volta", 3, 3, json!({"numbers":[2]}));
        assert_eq!(order(&e), [1, 2, 1, 3, 1, 2, 4]);
        // Dynamik nur in der ersten Klammer färbt die zweite nicht.
        let mut e = piece(5);
        set(&mut e, "repeat", 1, 3, json!({}));
        set(&mut e, "volta", 3, 3, json!({"numbers":[1]}));
        set(&mut e, "volta", 4, 4, json!({"numbers":[2]}));
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":2*BAR,"text":"ff"}),
        );
        let heard = heard(&e, true);
        let bars: Vec<_> = heard.iter().map(|v| v.0).collect();
        assert_eq!(bars, [1, 2, 3, 1, 2, 4, 5]);
        let loud: Vec<_> = heard.iter().map(|v| v.1).collect();
        assert_eq!(loud, [80, 80, 112, 80, 80, 80, 80]);
    }
    /// MS-166, MS-167 und W10.07.
    #[test]
    fn jumps_return_and_end() {
        let mut e = piece(4);
        set(&mut e, "fine", 2, 2, json!({}));
        let state = set(&mut e, "dacapo", 4, 4, json!({"until":"fine"}));
        assert_eq!(order(&e), [1, 2, 3, 4, 1, 2]);
        assert!(
            state["marks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m["value"] == "D.C. al Fine")
        );
        for (coda, count, expected) in [
            (7, 8, &[1, 2, 3, 4, 5, 2, 3, 7, 8][..]),
            (6, 7, &[1, 2, 3, 4, 5, 2, 3, 6, 7]),
        ] {
            let mut e = piece(count);
            set(&mut e, "segno", 2, 2, json!({}));
            set(&mut e, "tocoda", 3, 3, json!({}));
            set(&mut e, "dalsegno", 5, 5, json!({"until":"coda"}));
            let state = set(&mut e, "coda", coda, coda, json!({}));
            assert_eq!(state["form"], Value::Null);
            assert_eq!(order(&e), expected);
        }
    }
    /// Wiederholungen gelten auf dem Rückweg nur mit ihrer letzten Klammer.
    #[test]
    fn the_way_back_takes_the_last_ending() {
        let mut e = piece(5);
        set(&mut e, "volta", 2, 2, json!({"numbers":[1]}));
        set(&mut e, "volta", 3, 3, json!({"numbers":[2]}));
        set(&mut e, "fine", 4, 4, json!({}));
        set(&mut e, "dacapo", 5, 5, json!({"until":"fine"}));
        assert_eq!(order(&e), [1, 2, 1, 3, 4, 5, 1, 3, 4]);
    }
    /// MS-168 und W10.14: Der offene Sprung wird benannt, nichts läuft endlos.
    #[test]
    fn a_missing_target_is_reported() {
        let mut e = piece(6);
        set(&mut e, "segno", 2, 2, json!({}));
        set(&mut e, "tocoda", 3, 3, json!({}));
        set(&mut e, "coda", 6, 6, json!({}));
        let state = set(&mut e, "dalsegno", 5, 5, json!({"until":"coda"}));
        assert_eq!(state["form"], Value::Null);
        let state = set(&mut e, "clear", 6, 6, json!({}));
        assert_eq!(state["form"]["bar"], 2);
        assert!(state["form"]["text"].as_str().unwrap().contains("Coda"));
        let score = &e.session.document().scores[0];
        assert!(velin_playback::Timeline::play(score, 0, 1., options(true)).is_err());
        assert!(velin_playback::Timeline::play(score, 0, 1., options(false)).is_ok());
        let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        let again = ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!(again["form"], state["form"]);
        // Ein neues Ziel schließt den Sprung wieder.
        let state = set(&mut e, "coda", 6, 6, json!({}));
        assert_eq!(state["form"], Value::Null);
        assert_eq!(order(&e), [1, 2, 3, 4, 5, 2, 3, 6]);
    }
    /// Entfernte Takte nehmen ihre Zeichen mit, Bereiche schrumpfen.
    #[test]
    fn removing_bars_keeps_the_form_valid() {
        let mut e = piece(2);
        ok(&mut e, json!({"op":"extend","after":0,"count":3}));
        set(&mut e, "repeat", 2, 4, json!({}));
        set(&mut e, "segno", 3, 3, json!({}));
        set(&mut e, "dalsegno", 5, 5, json!({}));
        let state = ok(&mut e, json!({"op":"removebar","bar":2}));
        assert_eq!(state["form"]["bar"], 3);
        let state = ok(&mut e, json!({"op":"removebar","bar":1}));
        assert_eq!(state["bars"][1]["open"], true);
        assert_eq!(state["bars"][1]["close"], true);
        let state = ok(&mut e, json!({"op":"removebar","bar":1}));
        assert_eq!(state["bars"][0]["close"], false);
        ok(&mut e, json!({"op":"undo"}));
        ok(&mut e, json!({"op":"undo"}));
        let state = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(state["form"], Value::Null);
    }
    /// Gehaltene Töne enden am Sprung, ein gebundener Kopf erklingt neu.
    #[test]
    fn ties_across_a_return_start_again() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":3,"meter":"4/4","title":"Bindung"}),
        );
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":144 * U,"pitch":3,"length":0}),
        );
        set(&mut e, "repeat", 2, 2, json!({}));
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::play(score, 0, 1., options(true)).unwrap();
        let notes: Vec<_> = line.notes.iter().map(|n| (n.start, n.end)).collect();
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[0].0, 72_000);
        assert_eq!(notes[1].0, 192_000);
        assert!(notes[0].1 <= 192_000);
        // Ab der Mitte zählt der erste Besuch.
        let line = velin_playback::Timeline::play(score, BAR, 1., options(true)).unwrap();
        assert_eq!(line.slot(0), BAR);
        assert_eq!(line.slot(96_000), BAR);
    }
}
