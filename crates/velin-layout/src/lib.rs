//! Deterministic engraving for one 4/4 staff measure on an eighth-note grid.
//! All positions are relative to the first onset and middle staff line, in sp.
//! Invisible time gaps are filled graphically, without creating score events.
#![forbid(unsafe_code)]
use serde::Serialize;
use std::collections::BTreeMap;

const STEP: f64 = 25.0 / (1120.0 * 1.75 / 210.0);
fn snap(v: f64) -> f64 {
    (v * 4096.).round_ties_even() / 4096.
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub start: u8,
    pub ticks: u8,
    /// Diatonic offsets down from the middle line and signed alterations.
    pub heads: Vec<(i8, i8)>,
}
impl Entry {
    fn x(&self) -> f64 {
        f64::from(self.start) * STEP
    }
    fn range(&self) -> (f64, f64) {
        (
            f64::from(self.heads[0].0) / 2.,
            f64::from(self.heads[self.heads.len() - 1].0) / 2.,
        )
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Plan {
    pub glyphs: Vec<(char, f64, f64)>,
    pub lines: Vec<(f64, f64, f64, f64, f64)>,
}
impl Plan {
    fn glyph(&mut self, c: char, x: f64, y: f64) {
        self.glyphs.push((c, snap(x), snap(y)));
    }
    fn line(&mut self, x: f64, y: f64, end_x: f64, end_y: f64, w: f64) {
        self.lines
            .push((snap(x), snap(y), snap(end_x), snap(end_y), snap(w)));
    }
    fn rest(&mut self, start: u8, ticks: u8) {
        let c = match ticks {
            1 => '\u{e4e6}',
            2 => '\u{e4e5}',
            4 => '\u{e4e4}',
            _ => '\u{e4e3}',
        };
        self.glyph(
            c,
            if ticks == 8 {
                8.75
            } else {
                f64::from(start) * STEP
            },
            if ticks == 8 { -1. } else { 0. },
        );
    }
    fn gap(&mut self, mut start: u8, end: u8) {
        while start < end {
            let ticks = [8, 4, 2, 1]
                .into_iter()
                .find(|t| start % t == 0 && start + t <= end)
                .unwrap_or(1);
            self.rest(start, ticks);
            start += ticks;
        }
    }
    fn heads(&mut self, event: &Entry, up: bool, signs: &mut BTreeMap<i8, i8>) {
        let x = event.x();
        let mut columns: Vec<i8> = Vec::new();
        for &(step, sign) in &event.heads {
            if signs.insert(step, sign).unwrap_or(0) != sign {
                let col = columns
                    .iter()
                    .position(|old| step.abs_diff(*old) >= 8)
                    .unwrap_or(columns.len());
                if col == columns.len() {
                    columns.push(step);
                } else {
                    columns[col] = step;
                }
                self.glyph(
                    match sign {
                        -1 => '\u{e260}',
                        1 => '\u{e262}',
                        _ => '\u{e261}',
                    },
                    x - 1.25 - col as f64 * 1.25,
                    f64::from(step) / 2.,
                );
            }
        }
        let (top, bottom) = event.range();
        for level in 3..=top.abs().max(bottom.abs()).floor() as i32 {
            let y = f64::from(level);
            if bottom >= y {
                self.line(x - 0.38, y, x + 1.56, y, 0.16);
            }
            if top <= -y {
                self.line(x - 0.38, -y, x + 1.56, -y, 0.16);
            }
        }
        let mut prior = None::<i8>;
        let mut shifted = false;
        for i in 0..event.heads.len() {
            let step = event.heads[if up { event.heads.len() - 1 - i } else { i }].0;
            shifted = !shifted && prior.is_some_and(|p| p.abs_diff(step) == 1);
            let dx = if shifted {
                if up { 1.06 } else { -1.06 }
            } else {
                0.
            };
            self.glyph(
                match event.ticks {
                    8 => '\u{e0a2}',
                    4 => '\u{e0a3}',
                    _ => '\u{e0a4}',
                },
                x + dx,
                f64::from(step) / 2.,
            );
            prior = Some(step);
        }
    }
    fn group(&mut self, entries: &[Entry], signs: &mut BTreeMap<i8, i8>) {
        let (top, bottom) = entries
            .iter()
            .map(Entry::range)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (c, d)| {
                (a.min(c), b.max(d))
            });
        let up = bottom + top > 0.;
        let mut stems = Vec::new();
        for e in entries {
            self.heads(e, up, signs);
            if e.ticks == 8 {
                continue;
            }
            let (a, b) = e.range();
            let x = e.x() + if up { 1.12 } else { 0.06 };
            let y = if up {
                (a - 3.5).min(0.)
            } else {
                (b + 3.5).max(0.)
            };
            stems.push((x, if up { b } else { a }, y));
        }
        match *stems.as_slice() {
            [(x1, y1, a), (x2, y2, b)] => {
                let slope = (x2 - x1) * 0.25;
                let (u, v) = if up {
                    (a.min(b + slope), b.min(a + slope))
                } else {
                    (a.max(b - slope), b.max(a - slope))
                };
                self.line(x1, y1, x1, u, 0.12);
                self.line(x2, y2, x2, v, 0.12);
                self.line(x1 - 0.06, u, x2 + 0.06, v, 0.50);
            }
            [(x, y, end)] => {
                self.line(x, y, x, end, 0.12);
                if entries[0].ticks == 1 {
                    self.glyph(if up { '\u{e240}' } else { '\u{e241}' }, x - 0.06, end);
                }
            }
            _ => {}
        }
    }
}
/// Reject invalid intervals before producing any graphics. Adjacent eighths
/// share a beam only when they belong to the same quarter-note beat.
pub fn engrave(input: &[Entry]) -> Result<Plan, &'static str> {
    let mut entries = input.to_vec();
    entries.sort_by_key(|e| e.start);
    let mut cursor = 0;
    for e in &mut entries {
        if e.start < cursor
            || e.start >= 8
            || !matches!(e.ticks, 1 | 2 | 4 | 8)
            || e.start + e.ticks > 8
        {
            return Err("Ungültige Taktbelegung");
        }
        e.heads.sort_unstable();
        if e.heads.windows(2).any(|p| p[0].0 == p[1].0)
            || e.heads.iter().any(|(_, a)| !(-1..=1).contains(a))
        {
            return Err("Ungültiger Akkord");
        }
        cursor = e.start + e.ticks;
    }
    let mut plan = Plan::default();
    let mut signs = BTreeMap::new();
    let mut i = 0;
    cursor = 0;
    while i < entries.len() {
        let e = &entries[i];
        plan.gap(cursor, e.start);
        let pair = e.start % 2 == 0
            && e.ticks == 1
            && !e.heads.is_empty()
            && entries
                .get(i + 1)
                .is_some_and(|n| n.start == e.start + 1 && n.ticks == 1 && !n.heads.is_empty());
        let next = i + 1 + usize::from(pair);
        if e.heads.is_empty() {
            plan.rest(e.start, e.ticks);
        } else {
            plan.group(&entries[i..next], &mut signs);
        }
        cursor = entries[next - 1].start + entries[next - 1].ticks;
        i = next;
    }
    plan.gap(cursor, 8);
    Ok(plan)
}

/// One slot per visible staff measure. A cache entry is replaced only upon
/// successful engraving, so a failed read cannot leave a partial plan.
#[derive(Default)]
pub struct MeasureCache(Option<(Vec<Entry>, Plan)>);
impl MeasureCache {
    pub fn update(&mut self, events: &[Entry]) -> Result<&Plan, &'static str> {
        if self.0.as_ref().is_none_or(|(key, _)| key != events) {
            self.0 = Some((events.to_vec(), engrave(events)?));
        }
        Ok(&self.0.as_ref().expect("populated above").1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn eighth(start: u8, step: i8) -> Entry {
        Entry {
            start,
            ticks: 1,
            heads: vec![(step, 0)],
        }
    }
    #[test]
    fn all_eighth_masks_cover_the_measure_and_reuse_matches_full_layout() {
        let mut cache = MeasureCache::default();
        for mask in 0u16..=255 {
            let input: Vec<_> = (0..8)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| eighth(i, 3))
                .collect();
            let plan = engrave(&input).unwrap();
            assert_eq!(cache.update(&input).unwrap(), &plan);
            assert_eq!(cache.update(&input).unwrap(), &plan);
            let rests: u32 = plan
                .glyphs
                .iter()
                .map(|g| match g.0 {
                    '\u{e4e6}' => 1,
                    '\u{e4e5}' => 2,
                    '\u{e4e4}' => 4,
                    '\u{e4e3}' => 8,
                    _ => 0,
                })
                .sum();
            assert_eq!(rests + mask.count_ones(), 8);
            let beams = plan.lines.iter().filter(|l| l.4 == 0.5).count();
            assert_eq!(beams, (0..4).filter(|i| (mask >> (2 * i)) & 3 == 3).count());
            let mut reversed = input;
            reversed.reverse();
            assert_eq!(engrave(&reversed).unwrap(), plan);
        }
    }
    #[test]
    fn invalid_overlap_does_not_replace_cache() {
        let mut cache = MeasureCache::default();
        let original = cache.update(&[eighth(0, 0)]).unwrap().clone();
        assert!(cache.update(&[eighth(0, 0), eighth(0, 2)]).is_err());
        assert_eq!(cache.0.unwrap().1, original);
        assert!(engrave(&[eighth(255, 1)]).is_err());
    }
    #[test]
    fn accidentals_cancel_and_beam_slope_is_bounded() {
        let mut notes = [eighth(0, -8), eighth(1, 8), eighth(2, -8), eighth(3, -8)];
        notes[0].heads[0].1 = 1;
        notes[2].heads[0].1 = 1;
        let plan = engrave(&notes).unwrap();
        for glyph in ['\u{e262}', '\u{e261}'] {
            assert_eq!(plan.glyphs.iter().filter(|g| g.0 == glyph).count(), 1);
        }
        for &(x, y, u, v, w) in &plan.lines {
            if w == 0.5 {
                assert!((v - y).abs() <= (u - x) * 0.25);
            }
        }
    }
}
