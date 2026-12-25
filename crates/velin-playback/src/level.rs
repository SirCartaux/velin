//! Lautstärke je Instrument und, wo ausdrücklich zugewiesen, je Zeile oder
//! Stimme.
use crate::{Result, dynamic, wedge::Wedge};
use std::collections::{BTreeMap, HashMap};
use velin_model::{Mark, MarkParameters, MarkScope, ObjectId, Score};

/// Geltungsbereich: ein Instrument, eine Zeile oder nur eine Stimme darin.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Owner {
    Part(usize),
    Staff(usize),
    Voice(usize, usize),
}
#[derive(Clone, Copy)]
enum Attack {
    /// So viel stärker als der geltende Pegel.
    More(u8),
    /// Mit diesem Pegel, danach gilt der neue.
    Hit(u8),
}
/// Gabel nach der Auflösung: Verlauf und Ende ihrer Wirkung.
#[derive(Clone, Copy)]
struct Slope {
    from: usize,
    to: usize,
    /// Letzte Position, an der sie gilt.
    until: usize,
    initial: u8,
    target: u8,
}
#[derive(Default)]
struct Track {
    levels: BTreeMap<usize, u8>,
    attacks: HashMap<usize, Attack>,
    /// Beginn, Ende, lauter werdend und ob die leise Seite verstummt.
    ramps: Vec<(usize, usize, bool, bool)>,
    slopes: Vec<Slope>,
}
impl Track {
    /// Löst die Gabeln der Reihe nach auf. Eine gesetzte Dynamik oder eine
    /// frühere Gabel beendet ihre Wirkung.
    fn settle(&mut self) {
        self.ramps.sort_unstable();
        let ramps = std::mem::take(&mut self.ramps);
        for &(from, _, up, niente) in &ramps {
            if niente && up {
                self.levels.insert(from, SILENT);
            }
        }
        for (from, to, up, niente) in ramps {
            let initial = self.at(from).unwrap_or(NORMAL);
            let target = match self.exact(to) {
                _ if niente && !up => SILENT,
                Some(level) => level,
                None if up => initial.max(if niente { NORMAL - 16 } else { 0 }) + 16,
                None => initial.saturating_sub(16),
            }
            .min(127);
            let set = self.levels.range(from + 1..).next().map(|l| *l.0);
            let earlier = self.slopes.iter().filter(|s| s.until > from);
            let earlier = earlier.map(|s| s.from.max(from) + 1);
            let taken = earlier.chain(set).min().unwrap_or(usize::MAX);
            let until = to.min(taken - 1);
            if until > from {
                self.slopes.push(Slope {
                    from,
                    to,
                    until,
                    initial,
                    target,
                });
            }
        }
    }
    /// An dieser Position festgelegter Pegel.
    fn exact(&self, at: usize) -> Option<u8> {
        if let Some(level) = self.levels.get(&at) {
            return Some(*level);
        }
        let own = |s: &&Slope| s.from < at && at <= s.until;
        self.slopes.iter().find(own).map(|s| {
            let ratio = (at - s.from) as f64 / (s.to - s.from) as f64;
            let (initial, target) = (f64::from(s.initial), f64::from(s.target));
            (initial + (target - initial) * ratio).round_ties_even() as u8
        })
    }
    /// Zuletzt festgelegter Pegel.
    fn at(&self, at: usize) -> Option<u8> {
        let set = self.levels.range(..=at).next_back().map(|l| *l.0);
        let slopes = self.slopes.iter().filter(|s| s.from < at);
        let last = slopes.map(|s| s.until.min(at)).chain(set).max()?;
        self.exact(last)
    }
}
const NORMAL: u8 = 80;
/// Leisester Pegel, den eine Gabel aus dem oder ins Nichts erreicht.
const SILENT: u8 = 1;

pub(crate) struct Levels {
    parts: Vec<ObjectId>,
    lines: Vec<ObjectId>,
    /// Zu jeder Zeile ihr Instrument.
    owners: Vec<usize>,
    tracks: HashMap<Owner, Track>,
}
/// Fertige Werte zum Nachschlagen.
pub(crate) struct Heard {
    levels: Levels,
}
impl Levels {
    pub fn new(score: &Score) -> Self {
        let parts = score.instruments.iter().enumerate();
        Self {
            parts: score.instruments.iter().map(|i| i.id()).collect(),
            lines: score.staves().map(|s| s.id()).collect(),
            owners: parts
                .flat_map(|(i, part)| part.staves.iter().map(move |_| i))
                .collect(),
            tracks: HashMap::new(),
        }
    }
    fn track(&mut self, scope: MarkScope) -> Result<&mut Track> {
        let missing = "Instrument fehlt";
        let find = |list: &[ObjectId], id| list.iter().position(|x| *x == id).ok_or(missing);
        let owner = match scope {
            MarkScope::Instrument { instrument_id } => {
                Owner::Part(find(&self.parts, instrument_id)?)
            }
            MarkScope::Staff { staff_id } => Owner::Staff(find(&self.lines, staff_id)?),
            MarkScope::Voice { staff_id, voice } => {
                Owner::Voice(find(&self.lines, staff_id)?, voice.index())
            }
            _ => return Err(missing),
        };
        Ok(self.tracks.entry(owner).or_default())
    }
    pub fn set(&mut self, mark: &Mark, at: usize) -> Result<()> {
        let MarkParameters::Text(text) = &mark.parameters else {
            return Err("Unbekannte Dynamik");
        };
        let track = self.track(mark.scope)?;
        match text.as_str() {
            "sfz" | "sf" | "fz" => {
                track.attacks.insert(at, Attack::More(20));
            }
            "rf" | "rfz" => {
                track.attacks.insert(at, Attack::More(14));
            }
            "sff" | "sffz" => {
                track.attacks.insert(at, Attack::More(32));
            }
            "fp" | "sfp" => {
                let hit = if text == "fp" { 96 } else { 112 };
                track.attacks.insert(at, Attack::Hit(hit));
                track.levels.insert(at, dynamic("p")?);
            }
            // Leise angesetzt, dann sofort stark.
            "pf" => {
                track.attacks.insert(at, Attack::Hit(48));
                track.levels.insert(at, dynamic("f")?);
            }
            _ => {
                track.levels.insert(at, dynamic(text)?);
            }
        }
        Ok(())
    }
    pub fn ramp(&mut self, mark: &Mark, from: usize, to: usize) -> Result<()> {
        if from >= to {
            return Err("Ungültige Gabel");
        }
        let MarkParameters::Text(text) = &mark.parameters else {
            return Err("Ungültige Gabel");
        };
        let wedge = Wedge::parse(text).ok_or("Ungültige Gabel")?;
        let ramp = (from, to, wedge.up, wedge.niente);
        self.track(mark.scope)?.ramps.push(ramp);
        Ok(())
    }
    pub fn heard(mut self) -> Heard {
        self.tracks.values_mut().for_each(Track::settle);
        Heard { levels: self }
    }
}
impl Heard {
    /// Anschlag und Pegel danach. `accent` zählt zur Dynamik.
    pub fn at(&self, staff: usize, voice: usize, slot: usize, accent: u8) -> (u8, u8) {
        let part = Owner::Part(self.levels.owners[staff]);
        let chain = [Owner::Voice(staff, voice), Owner::Staff(staff), part];
        let level = |owner| self.levels.tracks.get(&owner)?.at(slot);
        // Eine ausdrücklich der Stimme gegebene Dynamik geht vor, dann die
        // der Zeile.
        let found = chain
            .iter()
            .enumerate()
            .find_map(|(i, &o)| Some((i, level(o)?)));
        let (place, base) = found.unwrap_or((2, NORMAL));
        let attack = |owner| self.levels.tracks.get(&owner)?.attacks.get(&slot).copied();
        let more = |level: u8| level.saturating_add(accent).min(127);
        match chain[..=place].iter().find_map(|&o| attack(o)) {
            Some(Attack::More(by)) => {
                let hit = base.saturating_add(by.max(accent)).min(127);
                (hit, hit)
            }
            Some(Attack::Hit(level)) => (more(level), base),
            None => (more(base), more(base)),
        }
    }
}
