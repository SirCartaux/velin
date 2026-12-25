//! Besuchsfolge der Takte nach W02: Wiederholungen, Klammern und Sprünge.
//!
//! Blöcke und Klammern reichen von Taktanfang zu Taktanfang. Segno und Coda
//! gelten am Anfang ihres Takts, Fine, „Zur Coda“, D.C. und D.S. an dessen
//! Ende.
use std::collections::HashSet;
use velin_model::{FormLinkKind, JumpEnd, ObjectId, Score, TickGrid, TimeAnchor};

/// Mehr Taktbesuche gelten als Endlosschleife.
const MOST: usize = 1_000_000;

/// Befund der Formanalyse mit dem betroffenen Takt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub bar: usize,
    pub link: ObjectId,
    pub text: String,
    /// Nur ein Ziel fehlt, der Aufbau selbst ist eindeutig.
    pub open: bool,
}
type Result<T> = std::result::Result<T, Problem>;

/// Alternatives Ende eines Blocks.
#[derive(Clone, Debug)]
pub struct Ending {
    pub from: usize,
    pub to: usize,
    pub passes: Vec<u8>,
}
/// Wiederholter Bereich, `to` ist ausgeschlossen.
#[derive(Clone, Debug)]
pub struct Block {
    pub id: ObjectId,
    pub from: usize,
    pub to: usize,
    /// Durchläufe insgesamt.
    pub passes: u8,
    pub endings: Vec<Ending>,
}
impl Block {
    /// Ende einschließlich aller Klammern.
    #[must_use]
    pub fn region(&self) -> usize {
        self.endings.last().map_or(self.to, |e| e.to.max(self.to))
    }
}
struct Jump {
    id: ObjectId,
    bar: usize,
    target: Option<usize>,
    until: Option<JumpEnd>,
}
/// Geprüfter Aufbau eines Satzes.
pub struct Form {
    pub blocks: Vec<Block>,
    fines: HashSet<usize>,
    codas: Vec<Jump>,
    jumps: Vec<Jump>,
    /// Sprünge zu frei benannten Zielen mit deren Namen.
    gotos: Vec<(Jump, String)>,
    count: usize,
}
/// Zusammenhängend gespielte Takte. `skipped` nennt übersprungene Klammern,
/// deren Dynamik und Tempo hier nicht gelten.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub from: usize,
    pub to: usize,
    pub skipped: Vec<(usize, usize)>,
}

impl Form {
    /// Takte zwischen einem Stammteil um `from` und der späteren Klammer, in
    /// der `to` liegt.
    #[must_use]
    pub fn leap(&self, from: usize, to: usize) -> Option<(usize, usize)> {
        self.blocks.iter().find_map(|b| {
            let fork = b.endings.first()?.from;
            let mut later = b.endings.iter().skip(1);
            let own = later.find(|e| (e.from..e.to).contains(&to))?;
            let inside = (b.from..fork).contains(&from);
            inside.then_some((fork, own.from))
        })
    }
    /// Liest den Aufbau.
    ///
    /// # Errors
    ///
    /// Liefert [`Problem`], wenn Blöcke oder Klammern nicht eindeutig sind.
    pub fn read(score: &Score, grid: &TickGrid<'_>) -> Result<Self> {
        let bounds = grid.bounds();
        let count = score.measures.len();
        let bar = |anchor: TimeAnchor| {
            let tick = grid.position(anchor).ok()?;
            bounds.binary_search(&tick).ok()
        };
        let mut form = Self {
            blocks: Vec::new(),
            fines: HashSet::new(),
            codas: Vec::new(),
            jumps: Vec::new(),
            gotos: Vec::new(),
            count,
        };
        let fault = |bar: usize, link: ObjectId, text: &str| Problem {
            bar,
            link,
            text: text.to_owned(),
            open: false,
        };
        let mut endings = Vec::new();
        for link in &score.form_links {
            let from = bar(link.start).filter(|&b| b < count);
            let from = from.ok_or_else(|| {
                fault(
                    0,
                    link.id(),
                    "Ein Formzeichen steht nicht am Anfang eines Takts.",
                )
            })?;
            let to = link.end.map(|end| {
                let to = bar(end).filter(|&to| to > from);
                to.ok_or_else(|| {
                    fault(
                        from,
                        link.id(),
                        "Ein Bereich endet nicht an einem Taktstrich.",
                    )
                })
            });
            let to = to.transpose()?.unwrap_or(from + 1);
            let goal = || {
                let id = link.target?;
                let target = score.form_links.iter().find(|l| l.id() == id)?;
                bar(target.start)
            };
            let jump = |target| Jump {
                id: link.id(),
                bar: from,
                target,
                until: link.until,
            };
            match link.kind {
                FormLinkKind::Repeat => form.blocks.push(Block {
                    id: link.id(),
                    from,
                    to,
                    passes: link.repeat_count.unwrap_or(2),
                    endings: Vec::new(),
                }),
                FormLinkKind::Volta => endings.push((link, from, to)),
                FormLinkKind::Fine => {
                    form.fines.insert(from);
                }
                FormLinkKind::ToCoda => form.codas.push(jump(goal())),
                FormLinkKind::DaCapo => form.jumps.push(jump(Some(0))),
                FormLinkKind::DalSegno => form.jumps.push(jump(goal())),
                FormLinkKind::Segno
                | FormLinkKind::Coda
                | FormLinkKind::DoubleSegno
                | FormLinkKind::DoubleCoda
                | FormLinkKind::Place => {}
                FormLinkKind::GoTo => {
                    let name = link.name.clone().unwrap_or_default();
                    form.gotos.push((jump(goal()), name));
                }
            }
        }
        endings.sort_by_key(|e| e.1);
        for (link, from, to) in endings {
            let block = form.blocks.iter_mut().find(|b| Some(b.id) == link.target);
            let block = block.ok_or_else(|| {
                fault(from, link.id(), "Zu dieser Klammer fehlt die Wiederholung.")
            })?;
            let fits = match block.endings.last() {
                Some(last) => from == last.to,
                None => from >= block.from && from <= block.to,
            };
            if !fits {
                return Err(fault(
                    from,
                    link.id(),
                    "Klammern einer Wiederholung müssen unmittelbar aufeinander folgen.",
                ));
            }
            let taken = |n: &u8| block.endings.iter().any(|e| e.passes.contains(n));
            if let Some(n) = link.volta_numbers.iter().find(|n| taken(n)) {
                let text = format!("Durchlauf {n} hat zwei verschiedene Klammern.");
                return Err(fault(from, link.id(), &text));
            }
            block.endings.push(Ending {
                from,
                to,
                passes: link.volta_numbers.clone(),
            });
            let most = link.volta_numbers.iter().max().copied().unwrap_or(1);
            block.passes = block.passes.max(most);
        }
        // Innere Blöcke zuerst, damit sie vor den äußeren zurückspringen.
        form.blocks.sort_by_key(|b| (b.region() - b.from, b.from));
        for (i, inner) in form.blocks.iter().enumerate() {
            for outer in &form.blocks[i + 1..] {
                let apart = inner.region() <= outer.from || outer.region() <= inner.from;
                let within = outer.from <= inner.from && inner.region() <= outer.region();
                let same = (inner.from, inner.region()) == (outer.from, outer.region());
                if same || !(apart || within) {
                    return Err(fault(
                        inner.from.max(outer.from),
                        inner.id,
                        "Zwei Wiederholungen überschneiden sich.",
                    ));
                }
            }
        }
        Ok(form)
    }

    /// Spielt den Satz ab `start` und liefert die Abschnitte in Hörfolge.
    ///
    /// # Errors
    ///
    /// Liefert [`Problem`], wenn ein Sprung kein Ziel hat.
    pub fn runs(&self, start: usize) -> Result<Vec<Run>> {
        let mut runs: Vec<Run> = Vec::new();
        let mut pass = vec![1_u8; self.blocks.len()];
        let mut used = HashSet::new();
        // Rückweg nach D.C. oder D.S. mit seinem Endpunkt.
        let mut back: Option<(&Jump, Option<JumpEnd>)> = None;
        let mut skipped: Vec<(usize, usize)> = Vec::new();
        let mut bar = start;
        let mut visits = 0;
        loop {
            // Unpassende Klammern samt ihren Sprüngen überspringen.
            while let Some(ending) = self.unfit(bar, &pass) {
                skipped.push((ending.from, ending.to));
                bar = ending.to;
            }
            if bar >= self.count {
                break;
            }
            match runs.last_mut() {
                Some(run) if run.to == bar => run.to += 1,
                _ => runs.push(Run {
                    from: bar,
                    to: bar + 1,
                    skipped: skipped.clone(),
                }),
            }
            visits += 1;
            if visits > MOST {
                return Err(Problem {
                    bar,
                    link: self.blocks[0].id,
                    text: "Diese Form endet nicht.".into(),
                    open: false,
                });
            }
            let mut goto = None;
            if let Some((_, until)) = back {
                if until == Some(JumpEnd::Fine) && self.fines.contains(&bar) {
                    return Ok(runs);
                }
                let coda = self.codas.iter().find(|c| c.bar == bar);
                if let (Some(JumpEnd::Coda), Some(coda)) = (until, coda) {
                    goto = Some(coda.target.ok_or_else(|| {
                        missing(coda, "„Zur Coda“ hat kein Ziel. Setze eine Coda.")
                    })?);
                    back = None;
                    pass.fill(1);
                }
            }
            if goto.is_none() {
                goto = self.again(bar, &mut pass);
            }
            if goto.is_none()
                && let Some(jump) = self.jumps.iter().find(|j| j.bar == bar)
            {
                if used.insert(jump.id) {
                    goto = Some(jump.target.ok_or_else(|| {
                        missing(jump, "Dieser Sprung hat kein Ziel. Setze ein Segno.")
                    })?);
                    back = Some((jump, jump.until));
                    // Nach dem Sprung gilt die letzte Klammer jedes Blocks.
                    for (pass, block) in pass.iter_mut().zip(&self.blocks) {
                        *pass = block.passes;
                    }
                } else if let Some((_, None)) = back {
                    return Ok(runs);
                }
            }
            if goto.is_none()
                && let Some((jump, name)) = self.gotos.iter().find(|(j, _)| j.bar == bar)
                && used.insert(jump.id)
            {
                goto = Some(jump.target.ok_or_else(|| {
                    missing(jump, &format!("Das Sprungziel „{name}“ gibt es nicht."))
                })?);
            }
            match goto {
                Some(target) => {
                    if target <= bar {
                        skipped.clear();
                    }
                    bar = target;
                }
                None => bar += 1,
            }
        }
        if let Some((jump, Some(until))) = back {
            let text = match until {
                JumpEnd::Fine => "Nach diesem Sprung fehlt ein Fine.",
                JumpEnd::Coda => "Nach diesem Sprung fehlt „Zur Coda“.",
            };
            return Err(missing(jump, text));
        }
        Ok(runs)
    }
    fn unfit(&self, bar: usize, pass: &[u8]) -> Option<&Ending> {
        let blocks = self.blocks.iter().zip(pass);
        let mut endings = blocks.flat_map(|(b, p)| b.endings.iter().map(move |e| (e, p)));
        let found = endings.find(|(e, p)| e.from == bar && !e.passes.contains(p));
        found.map(|f| f.0)
    }
    /// Rücklauf am Ende von `bar`, falls noch Durchläufe ausstehen.
    fn again(&self, bar: usize, pass: &mut [u8]) -> Option<usize> {
        for (i, block) in self.blocks.iter().enumerate() {
            let ends = match block.endings.is_empty() {
                true => block.to == bar + 1,
                false => block
                    .endings
                    .iter()
                    .any(|e| e.to == bar + 1 && e.passes.contains(&pass[i])),
            };
            if !ends || pass[i] >= block.passes {
                continue;
            }
            pass[i] += 1;
            for (inner, own) in self.blocks[..i].iter().zip(pass.iter_mut()) {
                if block.from <= inner.from && inner.region() <= block.region() {
                    *own = 1;
                }
            }
            return Some(block.from);
        }
        None
    }
    /// Erster Befund, sonst nichts.
    #[must_use]
    pub fn check(score: &Score, grid: &TickGrid<'_>) -> Option<Problem> {
        Self::read(score, grid).and_then(|f| f.runs(0)).err()
    }
}
fn missing(jump: &Jump, text: &str) -> Problem {
    Problem {
        bar: jump.bar,
        link: jump.id,
        text: text.to_owned(),
        open: true,
    }
}
