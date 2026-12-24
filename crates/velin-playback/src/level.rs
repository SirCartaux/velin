//! Lautstärke je Instrument und, wo ausdrücklich zugewiesen, je Stimme.
use crate::{Result, dynamic};
use std::collections::HashMap;
use velin_model::{Mark, MarkParameters, MarkScope, ObjectId, Score};

/// Geltungsbereich: ein Instrument oder nur eine Stimme einer Zeile.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Owner {
    Part(usize),
    Voice(usize, usize),
}
#[derive(Clone, Copy)]
enum Attack {
    Sforzato,
    FortePiano,
}
#[derive(Default)]
struct Track {
    levels: Vec<Option<u8>>,
    attacks: HashMap<usize, Attack>,
    ramps: Vec<(usize, usize, bool)>,
}
impl Track {
    /// Grundwerte samt Zwischenstufen aller Gabeln.
    fn filled(&self) -> Vec<Option<u8>> {
        let mut levels = self.levels.clone();
        let mut ramps = self.ramps.clone();
        ramps.sort_unstable();
        for (from, to, up) in ramps {
            let initial = levels[..=from].iter().rev().flatten().next();
            let initial = initial.copied().unwrap_or(NORMAL);
            let target = levels[to].unwrap_or(if up {
                initial.saturating_add(16).min(127)
            } else {
                initial.saturating_sub(16)
            });
            for (i, item) in levels.iter_mut().enumerate().take(to + 1).skip(from + 1) {
                if item.is_some() {
                    break;
                }
                let ratio = (i - from) as f64 / (to - from) as f64;
                let level = f64::from(initial) + (f64::from(target) - f64::from(initial)) * ratio;
                *item = Some(level.round_ties_even() as u8);
            }
        }
        let mut level = None;
        for item in &mut levels {
            level = item.or(level);
            *item = level;
        }
        levels
    }
}
const NORMAL: u8 = 80;

pub(crate) struct Levels {
    parts: Vec<ObjectId>,
    lines: Vec<ObjectId>,
    /// Zu jeder Zeile ihr Instrument.
    owners: Vec<usize>,
    slots: usize,
    tracks: HashMap<Owner, Track>,
}
/// Fertige Werte zum Nachschlagen.
pub(crate) struct Heard<'a> {
    levels: &'a Levels,
    filled: HashMap<Owner, Vec<Option<u8>>>,
}
impl Levels {
    pub fn new(score: &Score, slots: usize) -> Self {
        let parts = score.instruments.iter().enumerate();
        Self {
            parts: score.instruments.iter().map(|i| i.id()).collect(),
            lines: score.staves().map(|s| s.id()).collect(),
            owners: parts
                .flat_map(|(i, part)| part.staves.iter().map(move |_| i))
                .collect(),
            slots,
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
            MarkScope::Voice { staff_id, voice } => {
                Owner::Voice(find(&self.lines, staff_id)?, voice.index())
            }
            _ => return Err(missing),
        };
        let slots = self.slots;
        Ok(self.tracks.entry(owner).or_insert_with(|| Track {
            levels: vec![None; slots + 1],
            ..Track::default()
        }))
    }
    pub fn set(&mut self, mark: &Mark, at: usize) -> Result<()> {
        let MarkParameters::Text(text) = &mark.parameters else {
            return Err("Unbekannte Dynamik");
        };
        let track = self.track(mark.scope)?;
        match text.as_str() {
            "sfz" => {
                track.attacks.insert(at, Attack::Sforzato);
            }
            "fp" => {
                track.attacks.insert(at, Attack::FortePiano);
                track.levels[at] = Some(dynamic("p")?);
            }
            _ => track.levels[at] = Some(dynamic(text)?),
        }
        Ok(())
    }
    pub fn ramp(&mut self, mark: &Mark, from: usize, to: usize) -> Result<()> {
        if from >= to {
            return Err("Ungültige Gabel");
        }
        let up = mark.parameters == MarkParameters::Text("<".into());
        self.track(mark.scope)?.ramps.push((from, to, up));
        Ok(())
    }
    pub fn heard(&self) -> Heard<'_> {
        Heard {
            levels: self,
            filled: self.tracks.iter().map(|(k, t)| (*k, t.filled())).collect(),
        }
    }
}
impl Heard<'_> {
    /// Anschlag und Pegel danach. `accent` zählt zur Dynamik.
    pub fn at(&self, staff: usize, voice: usize, slot: usize, accent: u8) -> (u8, u8) {
        let part = Owner::Part(self.levels.owners[staff]);
        let own = Owner::Voice(staff, voice);
        let level = |owner| self.filled.get(&owner).and_then(|l| l[slot]);
        // Eine ausdrücklich der Stimme gegebene Dynamik geht vor.
        let (owner, base) = match level(own) {
            Some(level) => (own, level),
            None => (part, level(part).unwrap_or(NORMAL)),
        };
        let attack = |owner| self.levels.tracks.get(&owner)?.attacks.get(&slot).copied();
        let more = |level: u8| level.saturating_add(accent).min(127);
        match attack(own).or_else(|| attack(owner)) {
            Some(Attack::Sforzato) => {
                let hit = base.saturating_add(20.max(accent)).min(127);
                (hit, hit)
            }
            Some(Attack::FortePiano) => (more(96), base),
            None => (more(base), more(base)),
        }
    }
}
