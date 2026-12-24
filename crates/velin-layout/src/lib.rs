//! Deterministic engraving for one grouped staff measure on an eighth-note grid.
//! All positions are relative to the first onset and middle staff line, in sp.
//! Invisible time gaps are filled graphically, without creating score events.
#![forbid(unsafe_code)]
use serde::Serialize;
use std::collections::BTreeMap;

const SPACE: f64 = 1120.0 * 1.75 / 210.0;

/// The same columns drive hit testing, playback cursor and engraving.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Bar {
    pub start: usize,
    pub ticks: u8,
    pub groups: Vec<u8>,
    pub numerator: u16,
    pub denominator: u16,
    pub changed: bool,
    /// Signed number of sharps, negative for flats.
    pub fifths: i8,
    /// Sounding alterations of C to B in this key.
    pub key: [i8; 7],
    /// Previous signature whose surplus signs need naturals, else 0.
    pub cancel: i8,
    /// Whether a signature is printed in front of this bar.
    pub signature: bool,
    pub key_x: f64,
    pub meter_x: f64,
    pub left: f64,
    pub right: f64,
    pub origin: f64,
    pub step: f64,
}
impl Bar {
    pub fn new(
        start: usize,
        groups: Vec<u8>,
        numerator: u16,
        denominator: u16,
    ) -> Result<Self, &'static str> {
        let ticks = groups.iter().map(|n| usize::from(*n)).sum::<usize>();
        if !(1..=12).contains(&ticks)
            || groups.contains(&0)
            || !matches!(denominator, 2 | 4 | 8)
            || usize::from(numerator) * 8 != ticks * usize::from(denominator)
        {
            return Err("Ungültige Zählgruppen");
        }
        Ok(Self {
            start,
            groups,
            ticks: ticks as u8,
            numerator,
            denominator,
            changed: false,
            fifths: 0,
            key: [0; 7],
            cancel: 0,
            signature: false,
            key_x: 119.,
            meter_x: 141.,
            left: 169.,
            right: 387.,
            origin: 190.,
            step: 25.,
        })
    }
    fn group_end(&self, slot: u8) -> u8 {
        let mut end = 0;
        for g in &self.groups {
            end += g;
            if end > slot {
                break;
            }
        }
        end
    }
}
fn advance(glyph: char) -> f64 {
    SPACE * if glyph == '\u{e261}' { 0.8 } else { 1.0 }
}
/// Diatonic offsets below the middle line in a treble staff, sharps first.
const SHARPS: [i8; 7] = [-4, -1, -5, -2, 1, -3, 0];
const FLATS: [i8; 7] = [0, -3, 1, -2, 2, -1, 3];

impl Bar {
    /// Printed signature as glyphs with their offset and treble position.
    /// Naturals cancel surplus signs before the new signature follows.
    pub fn signature_glyphs(&self) -> Vec<(char, f64, i8)> {
        if !self.signature {
            return Vec::new();
        }
        let order = |fifths: i8| if fifths > 0 { SHARPS } else { FLATS };
        let count = |fifths: i8| usize::from(fifths.unsigned_abs());
        let same_side = self.cancel.signum() == self.fifths.signum();
        let kept = if same_side { count(self.fifths) } else { 0 };
        let naturals = order(self.cancel)
            .into_iter()
            .take(count(self.cancel))
            .skip(kept)
            .map(|y| ('\u{e261}', y));
        let sign = if self.fifths > 0 {
            '\u{e262}'
        } else {
            '\u{e260}'
        };
        let signs = order(self.fifths)
            .into_iter()
            .take(count(self.fifths))
            .map(|y| (sign, y));
        let mut x = 0.;
        naturals
            .chain(signs)
            .map(|(glyph, y)| {
                let at = x;
                x += advance(glyph);
                (glyph, at, y)
            })
            .collect()
    }
    fn signature_width(&self) -> f64 {
        let glyphs = self.signature_glyphs();
        glyphs.last().map_or(0., |g| g.1 + advance(g.0))
    }
}
/// Allocate one shared column grid per grand staff. A key or meter change
/// within a system reserves its own space before any rhythmic columns.
pub fn space_systems(bars: &mut [Bar]) {
    for i in 0..bars.len() {
        bars[i].changed = i == 0
            || bars[i].numerator != bars[i - 1].numerator
            || bars[i].denominator != bars[i - 1].denominator
            || bars[i].groups != bars[i - 1].groups;
        let before = if i == 0 { 0 } else { bars[i - 1].fifths };
        bars[i].cancel = if before == bars[i].fifths { 0 } else { before };
        bars[i].signature = before != bars[i].fifths || i % 4 == 0;
    }
    for row in bars.chunks_mut(4) {
        let key = Bar::signature_width;
        let meter = |i: usize, b: &Bar| {
            if i > 0 && b.changed {
                if b.numerator >= 10 { 39. } else { 27. }
            } else {
                0.
            }
        };
        let cost = |i: usize, b: &Bar| {
            let width = key(b);
            meter(i, b) + if i > 0 && width > 0. { width + 8. } else { 0. }
        };
        // Clef and meter already reserve 50 units at the start of a system.
        let lead = match key(&row[0]) {
            0. => 0.,
            width if row[0].changed => width + 6.,
            width => (width - 28.).max(0.),
        };
        let available = 871.
            - lead
            - row
                .iter()
                .enumerate()
                .map(|(i, b)| cost(i, b) + 46.)
                .sum::<f64>();
        let weight = row.iter().map(|b| f64::from(b.ticks)).sum::<f64>();
        let mut x = 169. + lead;
        for (i, b) in row.iter_mut().enumerate() {
            let width = 46. + available * f64::from(b.ticks) / weight;
            let before = cost(i, b);
            b.left = x;
            b.origin = x + before + 20.;
            b.key_x = if i == 0 { 119. } else { x + 8. };
            b.meter_x = if i == 0 {
                141. + lead
            } else {
                b.origin - (meter(i, b) + 20.) / 2. - 5.
            };
            b.step = (width - 22.) / f64::from(b.ticks);
            x += width + before;
            b.right = x;
        }
    }
}
fn common() -> Bar {
    Bar::new(0, vec![2; 4], 4, 4).expect("common time")
}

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
    fn x(&self, step: f64) -> f64 {
        f64::from(self.start) * step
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
    #[serde(skip)]
    step: f64,
    /// Alterations by line position, derived from key and clef.
    #[serde(skip)]
    key: [i8; 7],
    #[serde(skip)]
    middle: i8,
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
            2 | 3 => '\u{e4e5}',
            4 | 6 => '\u{e4e4}',
            _ => '\u{e4e3}',
        };
        let x = f64::from(start) * self.step;
        self.glyph(c, x, if ticks >= 8 { -1. } else { 0. });
        if matches!(ticks, 3 | 6 | 12) {
            self.glyph('\u{e1e7}', x + 1.55, -0.5);
        }
    }
    fn gap(&mut self, mut start: u8, end: u8, bar: &Bar) {
        while start < end {
            let group_end = bar.group_end(start);
            let triple = bar.groups.contains(&3);
            let limit = if triple { group_end.min(end) } else { end };
            let ticks = if triple && limit - start == 3 {
                3
            } else {
                [8, 4, 2, 1]
                    .into_iter()
                    .find(|t| start.is_multiple_of(*t) && start + t <= limit)
                    .unwrap_or(1)
            };
            self.rest(start, ticks);
            start += ticks;
        }
    }
    fn heads(&mut self, event: &Entry, up: bool, signs: &mut BTreeMap<i8, i8>) {
        let x = event.x(self.step);
        let mut columns: Vec<i8> = Vec::new();
        for &(step, sign) in &event.heads {
            let regular = self.key[usize::from((self.middle - step).rem_euclid(7) as u8)];
            if signs.insert(step, sign).unwrap_or(regular) != sign {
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
                    8 | 12 => '\u{e0a2}',
                    4 | 6 => '\u{e0a3}',
                    _ => '\u{e0a4}',
                },
                x + dx,
                f64::from(step) / 2.,
            );
            prior = Some(step);
        }
        if matches!(event.ticks, 3 | 6 | 12) {
            let mut last = None;
            let x = x + if event.ticks == 12 {
                2.1
            } else if up && event.heads.windows(2).any(|p| p[0].0.abs_diff(p[1].0) == 1) {
                2.6
            } else {
                1.55
            };
            for &(step, _) in &event.heads {
                let mut dot = i16::from(step);
                if dot % 2 == 0 {
                    dot -= 1;
                }
                if let Some(y) = last {
                    dot = dot.max(y + 2);
                }
                self.glyph('\u{e1e7}', x, f64::from(dot) / 2.);
                last = Some(dot);
            }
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
            if e.ticks >= 8 {
                continue;
            }
            let (a, b) = e.range();
            let x = e.x(self.step) + if up { 1.12 } else { 0.06 };
            let y = if up {
                (a - 3.5).min(0.)
            } else {
                (b + 3.5).max(0.)
            };
            stems.push((x, if up { b } else { a }, y));
        }
        match *stems.as_slice() {
            [(x1, _, a), .., (x2, _, b)] => {
                let slope = ((b - a) / (x2 - x1)).clamp(-0.25, 0.25);
                let base = stems
                    .iter()
                    .map(|&(x, _, target)| target - slope * (x - x1))
                    .fold(a, if up { f64::min } else { f64::max });
                let at = |x: f64| base + slope * (x - x1);
                for &(x, y, _) in &stems {
                    self.line(x, y, x, at(x), 0.12);
                }
                self.line(x1 - 0.06, at(x1), x2 + 0.06, at(x2), 0.50);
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
    engrave_bar(input, &common(), 6)
}
/// `middle` is the diatonic height of the middle line, C4 being zero.
pub fn engrave_bar(input: &[Entry], bar: &Bar, middle: i8) -> Result<Plan, &'static str> {
    if bar.groups.is_empty() || bar.ticks == 0 || bar.ticks > 12 || bar.step <= 0. {
        return Err("Ungültiges Taktbild");
    }
    let mut entries = input.to_vec();
    entries.sort_by_key(|e| e.start);
    let mut cursor = 0;
    for e in &mut entries {
        if e.start < cursor
            || e.start >= bar.ticks
            || !matches!(e.ticks, 1 | 2 | 3 | 4 | 6 | 8 | 12)
            || e.start + e.ticks > bar.ticks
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
    let mut plan = Plan {
        step: bar.step / SPACE,
        key: bar.key,
        middle,
        ..Default::default()
    };
    if entries.is_empty() {
        plan.glyph(
            '\u{e4e3}',
            (bar.right - bar.origin - 19.) / (2. * SPACE) - 0.58,
            -1.,
        );
        return Ok(plan);
    }
    let mut signs = BTreeMap::new();
    let mut i = 0;
    cursor = 0;
    while i < entries.len() {
        let e = &entries[i];
        plan.gap(cursor, e.start, bar);
        let mut next = i + 1;
        if e.ticks == 1 && !e.heads.is_empty() {
            let limit = bar.group_end(e.start);
            while next < entries.len() {
                let n = &entries[next];
                if n.start >= limit
                    || n.start != entries[next - 1].start + 1
                    || n.ticks != 1
                    || n.heads.is_empty()
                {
                    break;
                }
                next += 1;
            }
        }
        if e.heads.is_empty() {
            plan.rest(e.start, e.ticks);
        } else {
            plan.group(&entries[i..next], &mut signs);
        }
        cursor = entries[next - 1].start + entries[next - 1].ticks;
        i = next;
    }
    plan.gap(cursor, bar.ticks, bar);
    Ok(plan)
}

/// One slot per visible staff measure. A cache entry is replaced only upon
/// successful engraving, so a failed read cannot leave a partial plan.
#[derive(Default)]
pub struct MeasureCache(Option<(Vec<Entry>, Plan, Bar, i8)>);
impl MeasureCache {
    pub fn update(&mut self, events: &[Entry]) -> Result<&Plan, &'static str> {
        self.update_bar(events, &common(), 6)
    }
    pub fn update_bar(
        &mut self,
        events: &[Entry],
        bar: &Bar,
        middle: i8,
    ) -> Result<&Plan, &'static str> {
        if self
            .0
            .as_ref()
            .is_none_or(|(key, _, old, line)| key != events || old != bar || *line != middle)
        {
            self.0 = Some((
                events.to_vec(),
                engrave_bar(events, bar, middle)?,
                bar.clone(),
                middle,
            ));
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
    fn compound_and_additive_beams_obey_the_grouping() {
        let input: Vec<_> = (0..7).map(|i| eighth(i, 3)).collect();
        let mut bars = [
            Bar::new(0, vec![2, 2, 3], 7, 8).unwrap(),
            Bar::new(7, vec![3, 2, 2], 7, 8).unwrap(),
            Bar::new(14, vec![3, 3], 6, 8).unwrap(),
            common(),
        ];
        space_systems(&mut bars);
        let mut cache = MeasureCache::default();
        for b in &bars[..3] {
            let plan = cache
                .update_bar(&input[..usize::from(b.ticks)], b, 6)
                .unwrap();
            let beams: Vec<_> = plan.lines.iter().filter(|l| l.4 == 0.5).collect();
            assert_eq!(beams.len(), b.groups.len());
            for (beam, g) in beams.iter().zip(&b.groups) {
                assert!(
                    ((beam.2 - beam.0 - 0.12) * SPACE / b.step - f64::from(*g - 1)).abs() < 0.001
                );
            }
        }
        assert!((bars[3].right - 1040.).abs() < 0.001);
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
    #[test]
    fn signatures_reserve_space_and_cancel_surplus_signs() {
        let glyphs = |cancel: i8, fifths: i8| {
            let mut bar = common();
            (bar.signature, bar.cancel, bar.fifths) = (true, cancel, fifths);
            let glyphs = bar.signature_glyphs();
            let count = |c| glyphs.iter().filter(|g| g.0 == c).count();
            (count('\u{e261}'), count('\u{e262}'), count('\u{e260}'))
        };
        assert_eq!(glyphs(0, 2), (0, 2, 0));
        assert_eq!(glyphs(2, -1), (2, 0, 1));
        assert_eq!(glyphs(5, 2), (3, 2, 0));
        assert_eq!(glyphs(-3, 0), (3, 0, 0));
        assert_eq!(glyphs(1, 4), (0, 4, 0));
        // Jede Kombination passt ins System, Takte überschneiden sich nie.
        for from in -7..=7 {
            for to in -7..=7 {
                let mut bars: Vec<_> = (0..8)
                    .map(|i| {
                        let mut bar = Bar::new(8 * i, vec![2; 4], 4, 4).unwrap();
                        bar.fifths = if i % 2 == 0 { from } else { to };
                        bar
                    })
                    .collect();
                space_systems(&mut bars);
                for row in bars.chunks(4) {
                    assert!((row[3].right - 1040.).abs() < 0.001);
                    for (i, bar) in row.iter().enumerate() {
                        assert!(bar.step >= 8., "{from} {to}: {}", bar.step);
                        let width = bar.signature_width();
                        let end = bar.key_x + width;
                        assert!(end <= bar.origin - 11.9, "{from} {to} {i}");
                        assert!(i == 0 || bar.key_x > row[i - 1].right);
                    }
                }
            }
        }
    }
    #[test]
    fn accidentals_are_relative_to_the_signature() {
        let mut bar = common();
        bar.key = [1, 0, 0, 1, 0, 0, 0];
        let note = |start, sign| Entry {
            start,
            ticks: 1,
            heads: vec![(3, sign)],
        };
        // Zeile 3 unter der Mitte ist F4 im Violinschlüssel.
        let count = |notes: &[Entry], middle| {
            let plan = engrave_bar(notes, &bar, middle).unwrap();
            let signs = plan
                .glyphs
                .iter()
                .filter(|g| ('\u{e260}'..='\u{e262}').contains(&g.0));
            signs.count()
        };
        assert_eq!(count(&[note(0, 1), note(1, 1)], 6), 0);
        assert_eq!(count(&[note(0, 0), note(1, 0), note(2, 1)], 6), 2);
        // Dieselbe Linie ist im Bassschlüssel ein A2.
        assert_eq!(count(&[note(0, 0)], -6), 0);
    }
}
