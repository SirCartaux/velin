//! Zeitverlauf aus Tempo, Fermaten und Atemzeichen. Er besteht aus wenigen
//! Abschnitten mit gleichem oder gleichmäßig wachsendem Tempo, jede Position
//! folgt daraus genau.
use crate::{RATE, Result};
use std::collections::{BTreeMap, BTreeSet};
use velin_model::TickGrid;

/// Seconds per tick at one quarter per minute.
const TICK: f64 = 240. / TickGrid::WHOLE as f64;
/// Vor einer Unterbrechung wandert die Anzeige noch über diese Strecke.
const LINGER: usize = TickGrid::WHOLE / 192;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Tempo {
    Bpm(f64),
    Restore,
    /// Factor on the tempo so far.
    Scale(f64),
    /// Back to the tempo of the opening.
    Primo,
}

/// Gleichmäßige Änderung bis zu einem Ende.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ramp {
    pub goal: Option<f64>,
    /// Faktor auf das bisherige Tempo, wenn kein Ziel genannt ist.
    pub factor: f64,
    /// Der Faktor ist gewählt, ein folgendes Tempo ändert ihn nicht.
    pub fixed: bool,
    /// Ohne Angabe reicht sie bis zum Taktstrich.
    pub end: Option<usize>,
}

/// Gesammelte Angaben des Stücks.
pub(crate) struct Timing {
    pub tempo: BTreeMap<usize, Tempo>,
    pub ramps: BTreeMap<usize, Ramp>,
    /// Gedehnte Strecken, die stärkste gilt.
    holds: Vec<(usize, usize, f64)>,
    /// Silence for everyone in seconds, inserted before a tick.
    pauses: BTreeMap<usize, f64>,
    boundaries: Vec<usize>,
}
/// Strecke, in der sich das Tempo gar nicht oder gleichmäßig ändert.
#[derive(Clone, Copy)]
struct Leg {
    from: usize,
    /// Frame des Beginns.
    begin: f64,
    bpm: f64,
    /// Änderung des Tempos je Tick.
    slope: f64,
    stretch: f64,
}
/// Frame of every tick, once as an onset and once as a release. They differ
/// only where a common interruption lies between both.
pub(crate) struct Clock {
    legs: Vec<Leg>,
    /// Frames je Sekunde im gewählten Übetempo.
    pace: f64,
}
/// Hörbarer Zeitpunkt, gespielte und geschriebene Position.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point {
    pub frame: f64,
    /// Seit Beginn gespielte Ticks.
    pub tick: usize,
    pub slot: usize,
}

impl Timing {
    pub fn new(bounds: &[usize]) -> Self {
        Self {
            tempo: BTreeMap::new(),
            ramps: BTreeMap::new(),
            holds: Vec::new(),
            pauses: BTreeMap::new(),
            boundaries: bounds.to_vec(),
        }
    }
    pub fn hold(&mut self, from: usize, to: usize, factor: f64) {
        self.holds.push((from, to, factor));
    }
    /// Mehrere Zeilen an derselben Stelle atmen gemeinsam.
    pub fn pause(&mut self, at: usize, seconds: f64) {
        let own = self.pauses.entry(at).or_default();
        *own = own.max(seconds);
    }
    fn stretch(&self, at: usize) -> f64 {
        let own = self.holds.iter().filter(|h| (h.0..h.1).contains(&at));
        own.fold(1., |most, h| most.max(h.2))
    }
    pub fn map(&self, speed: f64) -> Result<Clock> {
        if !(0.25..=4.).contains(&speed) {
            return Err("Ungültiges Übetempo");
        }
        let end = self.boundaries.last().copied().unwrap_or(0);
        let mut edges: BTreeSet<usize> = self.boundaries.iter().copied().collect();
        edges.extend(self.tempo.keys());
        edges.extend(self.pauses.keys());
        edges.extend(self.ramps.keys());
        edges.extend(self.ramps.values().filter_map(|r| r.end));
        edges.extend(self.holds.iter().flat_map(|h| [h.0, h.1]));
        let edges: Vec<_> = edges.into_iter().filter(|e| *e <= end).collect();
        let pace = f64::from(RATE) / speed;
        let mut legs = Vec::with_capacity(edges.len());
        let mut bar = 0;
        let mut total: f64 = 0.;
        let mut bpm: f64 = 120.;
        let mut prior = bpm;
        let mut opening = bpm;
        let mut slope = 0.;
        // Ende des laufenden Verlaufs, und ob er das Tempo noch bestimmt.
        let mut until = usize::MAX;
        let mut drifted = false;
        for pair in edges.windows(2) {
            let (at, next) = (pair[0], pair[1]);
            if at == self.boundaries[bar + 1] {
                bar += 1;
            }
            if at >= until {
                slope = 0.;
            }
            let change = self.tempo.get(&at);
            let settled = !drifted;
            if change.is_some() {
                slope = 0.;
                drifted = false;
            }
            match change {
                Some(Tempo::Bpm(n)) => {
                    bpm = *n;
                    // Ohne Verlauf davor führt „a tempo“ hierher zurück.
                    if settled {
                        prior = bpm;
                    }
                }
                Some(Tempo::Restore) => bpm = prior,
                Some(Tempo::Scale(by)) => bpm = (bpm * by).clamp(1., 1000.),
                Some(Tempo::Primo) => bpm = opening,
                None => {}
            }
            if let Some(ramp) = self.ramps.get(&at) {
                // Nach mehreren Verläufen führt „a tempo“ vor den ersten.
                if !std::mem::replace(&mut drifted, true) {
                    prior = bpm;
                }
                until = ramp.end.unwrap_or(self.boundaries[bar + 1]);
                let usual = (bpm * ramp.factor).clamp(1., 1000.);
                let next = match self.tempo.get(&until) {
                    Some(Tempo::Bpm(n)) => Some(*n),
                    _ => None,
                };
                // Ein neues Tempo am Ende zieht, wenn die Richtung stimmt.
                let along = next.filter(|n| !ramp.fixed && (*n > bpm) == (ramp.factor > 1.));
                let target = match ramp.end {
                    None => next.or(ramp.goal).unwrap_or(usual),
                    Some(_) => ramp.goal.or(along).unwrap_or(usual),
                };
                slope = (target - bpm) / until.saturating_sub(at).max(1) as f64;
            }
            if at == 0 {
                opening = bpm;
            }
            let leg = Leg {
                from: at,
                begin: total,
                bpm,
                slope,
                stretch: self.stretch(at),
            };
            total += leg.after(next - at, pace);
            if !total.is_finite() || total <= 0. {
                return Err("Ungültiger Zeitverlauf");
            }
            total += self.pauses.get(&next).map_or(0., |p| p * pace);
            bpm += slope * (next - at) as f64;
            legs.push(leg);
        }
        // Am Schlussstrich beginnt nichts mehr, seine Zeit steht trotzdem fest.
        legs.push(Leg {
            from: end,
            begin: total,
            bpm,
            slope: 0.,
            stretch: 1.,
        });
        Ok(Clock { legs, pace })
    }
    /// Neither tempo nor hold changes inside a stretch.
    pub fn steady(&self, from: usize, to: usize) -> bool {
        let inside = from + 1..to;
        let holds = self.holds.iter().flat_map(|h| [h.0, h.1]);
        let turns = self.ramps.iter();
        let mut turns = turns.flat_map(|(at, r)| [*at, r.end.unwrap_or(*at)]);
        self.tempo.range(inside.clone()).next().is_none()
            && !turns.any(|at| inside.contains(&at))
            && self.pauses.range(inside.clone()).all(|p| *p.1 == 0.)
            && holds
                .filter(|at| inside.contains(at))
                .all(|at| self.stretch(at) == self.stretch(from))
    }
}
impl Leg {
    /// Frames der ersten `ticks` dieser Strecke, das Integral über 60 / Tempo.
    fn after(&self, ticks: usize, pace: f64) -> f64 {
        let n = ticks as f64;
        let seconds = if self.slope.abs() < 1e-12 {
            TICK * n / self.bpm
        } else {
            TICK * (self.slope * n / self.bpm).ln_1p() / self.slope
        };
        seconds * self.stretch * pace
    }
}
impl Clock {
    /// Tempo am Beginn einer Stelle und kurz vor ihrem Ende.
    pub fn pace(&self, from: usize, to: usize) -> (f64, f64) {
        let bpm = |own: usize, at: usize| {
            let leg = self.legs[own.max(1) - 1];
            leg.bpm + leg.slope * (at - leg.from) as f64
        };
        (
            bpm(self.legs.partition_point(|l| l.from <= from), from),
            bpm(self.legs.partition_point(|l| l.from < to), to),
        )
    }
    /// Unrounded onset of a tick.
    pub fn onset(&self, tick: usize) -> f64 {
        let own = self.legs.partition_point(|l| l.from <= tick).max(1) - 1;
        let leg = self.legs[own];
        leg.begin + leg.after(tick - leg.from, self.pace)
    }
    /// Unrounded release at a tick.
    pub fn release(&self, tick: usize) -> f64 {
        let own = self.legs.partition_point(|l| l.from < tick);
        own.checked_sub(1).map_or(0., |own| {
            let leg = self.legs[own];
            leg.begin + leg.after(tick - leg.from, self.pace)
        })
    }
    pub fn start(&self, tick: usize) -> u64 {
        self.onset(tick).round_ties_even() as u64
    }
    pub fn stop(&self, tick: usize) -> u64 {
        self.release(tick).round_ties_even() as u64
    }
    /// Frames per tick by tempo alone.
    pub fn rate(&self, tick: usize) -> f64 {
        let own = self.legs.partition_point(|l| l.from <= tick).max(1) - 1;
        let leg = self.legs[own];
        TICK / (leg.bpm + leg.slope * (tick - leg.from) as f64) * self.pace
    }
    /// Stützpunkte von `from` bis `to`. Dazwischen läuft die Zeit gerade.
    pub fn points(&self, from: usize, to: usize) -> Vec<(f64, usize)> {
        let mut ticks = vec![from];
        for pair in self.legs.windows(2) {
            let (a, b) = (pair[0].from.max(from), pair[1].from.min(to));
            if a >= b {
                continue;
            }
            if pair[0].slope != 0. {
                ticks.extend((a..b).step_by(TickGrid::EIGHTH / 8).skip(1));
            }
            if self.onset(b) > self.release(b) {
                ticks.push(b.saturating_sub(LINGER).max(a));
            }
            ticks.push(b);
        }
        ticks.sort_unstable();
        ticks.dedup();
        ticks.into_iter().map(|t| (self.onset(t), t)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = TickGrid::EIGHTH;
    #[test]
    fn w10_01_and_02_linear_ritardando() {
        let mut timing = Timing::new(&[0, 8 * E, 16 * E]);
        let ramp = |goal, factor, end| Ramp {
            goal,
            factor,
            fixed: false,
            end,
        };
        timing.ramps.insert(0, ramp(Some(90.), 0.75, None));
        let clock = timing.map(1.).unwrap();
        assert_eq!((clock.start(4 * E), clock.start(8 * E)), (51276, 110470));
        assert_eq!(timing.map(0.5).unwrap().start(8 * E), 220940);
        timing.tempo.insert(8 * E, Tempo::Restore);
        assert_eq!(timing.map(1.).unwrap().start(16 * E), 206470);
        // Ein eigenes Ende reicht über den Taktstrich oder davor.
        let mut timing = Timing::new(&[0, 8 * E, 16 * E]);
        timing.ramps.insert(4 * E, ramp(None, 0.75, Some(12 * E)));
        let clock = timing.map(1.).unwrap();
        assert_eq!(clock.start(4 * E), 48_000);
        assert_eq!(clock.start(12 * E) - 48_000, 110_470);
        assert_eq!(clock.pace(4 * E, 12 * E), (120., 90.));
        assert_eq!(clock.start(16 * E) - clock.start(12 * E), 64_000);
        // Zwei Verläufe hintereinander, „a tempo“ führt vor den ersten.
        timing.ramps.insert(12 * E, ramp(None, 0.6, Some(14 * E)));
        timing.tempo.insert(14 * E, Tempo::Restore);
        let clock = timing.map(1.).unwrap();
        assert_eq!(clock.start(16 * E) - clock.start(14 * E), 24_000);
        // Ohne Verlauf davor bleibt „a tempo“ beim zuletzt genannten Tempo.
        let mut plain = Timing::new(&[0, 8 * E, 16 * E]);
        plain.tempo.insert(0, Tempo::Bpm(60.));
        plain.tempo.insert(8 * E, Tempo::Restore);
        assert_eq!(plain.map(1.).unwrap().start(16 * E), 2 * 192_000);
        // Ein schnelleres Tempo danach zieht kein Ritardando nach oben.
        timing.tempo.insert(12 * E, Tempo::Bpm(160.));
        assert_eq!(timing.map(1.).unwrap().pace(4 * E, 12 * E), (120., 90.));
        timing.tempo.insert(12 * E, Tempo::Bpm(60.));
        assert_eq!(timing.map(1.).unwrap().pace(4 * E, 12 * E), (120., 60.));
    }
    #[test]
    fn w10_03_duplicate_fermata() {
        let mut timing = Timing::new(&[0, 8 * E, 16 * E]);
        timing.hold(2 * E, 4 * E, 1.5);
        timing.hold(2 * E, 4 * E, 1.5);
        let clock = timing.map(1.).unwrap();
        assert_eq!((clock.start(4 * E), clock.start(8 * E)), (60000, 108000));
    }
    #[test]
    fn a_pause_separates_release_and_onset() {
        let mut timing = Timing::new(&[0, 8 * E]);
        timing.pause(4 * E, 0.5);
        let clock = timing.map(1.).unwrap();
        assert_eq!((clock.stop(4 * E), clock.start(4 * E)), (48_000, 72_000));
        assert_eq!(clock.stop(8 * E), 120_000);
        // Die Anzeige bleibt vor der Unterbrechung und springt nie zurück.
        let points = clock.points(0, 8 * E);
        assert_eq!(points.len(), 4);
        assert!(points.windows(2).all(|w| w[0].0 < w[1].0));
    }
}
