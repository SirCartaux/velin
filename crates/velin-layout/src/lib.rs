//! Deterministic engraving for one grouped staff measure on the tick grid.
//! All positions are relative to the first onset and middle staff line, in sp.
//! Invisible time gaps are filled graphically, without creating score events.
#![forbid(unsafe_code)]
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const SPACE: f64 = 1120.0 * 1.75 / 210.0;
/// Ticks of a whole and an eighth note, see `TickGrid`.
pub const WHOLE: u16 = 192;
const EIGHTH: u16 = WHOLE / 8;
const MAX_BAR: u16 = 12 * EIGHTH;
/// Bars per system unless dense music needs more room.
const ROW: usize = 4;

/// The same columns drive hit testing, playback cursor and engraving.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Bar {
    pub start: usize,
    pub ticks: u16,
    pub groups: Vec<u16>,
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
    /// System of this bar, counted from the start of the piece.
    pub row: usize,
    /// Whether this bar opens its system.
    pub first: bool,
    /// First column of the next bar, or the end of the system.
    pub after: f64,
    /// Rhythmic columns as tick and page position, including the bar's end.
    pub columns: Vec<(u16, f64)>,
}
impl Bar {
    pub fn new(
        start: usize,
        groups: Vec<u16>,
        numerator: u16,
        denominator: u16,
    ) -> Result<Self, &'static str> {
        let ticks = groups.iter().map(|n| usize::from(*n)).sum::<usize>();
        if !(1..=usize::from(MAX_BAR)).contains(&ticks)
            || groups.contains(&0)
            || !matches!(denominator, 2 | 4 | 8 | 16)
            || usize::from(numerator) * usize::from(WHOLE) != ticks * usize::from(denominator)
        {
            return Err("Ungültige Zählgruppen");
        }
        let ticks = ticks as u16;
        Ok(Self {
            start,
            groups,
            ticks,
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
            row: 0,
            first: true,
            after: 387.,
            columns: vec![(0, 190.), (ticks, 190. + 25. * f64::from(ticks / EIGHTH))],
        })
    }
    fn group_end(&self, slot: u16) -> u16 {
        let mut end = 0;
        for g in &self.groups {
            end += g;
            if end > slot {
                break;
            }
        }
        end
    }
    /// Page position of a tick, interpolated between columns.
    pub fn x(&self, tick: u16) -> f64 {
        let next = self.columns.partition_point(|c| c.0 <= tick);
        let next = next.clamp(1, self.columns.len() - 1);
        let ((a, from), (b, to)) = (self.columns[next - 1], self.columns[next]);
        from + (to - from) * (f64::from(tick) - f64::from(a)) / f64::from(b - a)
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
/// Notes of one staff: height of its middle line and one list per bar.
pub type Line<'a> = (i8, &'a [Vec<Entry>]);

/// Onsets of one bar over all staves with the space each one asks for.
struct Demand {
    /// Tick, natural distance to the next column.
    gaps: Vec<(u16, f64)>,
    width: f64,
    fine: bool,
}
/// Notehead with its minimum distance, in page units.
const HEAD: f64 = 13.;
/// Natural width of an eighth in dense systems.
const NATURAL: f64 = 19.;

fn demand(bar: &Bar, lines: &[Line], index: usize) -> Demand {
    let mut onsets = BTreeMap::from([(0, 0usize)]);
    let mut fine = false;
    for &(middle, bars) in lines {
        let Some(entries) = bars.get(index) else {
            continue;
        };
        let mut entries = entries.clone();
        entries.sort_by_key(|e| e.start);
        if entries.is_empty() {
            continue;
        }
        let Ok(entries) = fill(&entries, bar) else {
            continue;
        };
        let mut signs = BTreeMap::new();
        for e in &entries {
            fine |= !e.start.is_multiple_of(EIGHTH) || !e.ticks.is_multiple_of(EIGHTH);
            let columns = accidentals(e, &bar.key, middle, &mut signs)
                .iter()
                .map(|a| a.2 + 1)
                .max()
                .unwrap_or(0);
            let space = onsets.entry(e.start).or_default();
            *space = columns.max(*space);
        }
    }
    let starts: Vec<_> = onsets.into_iter().chain([(bar.ticks, 0)]).collect();
    let gaps: Vec<_> = starts
        .windows(2)
        .map(|w| {
            let time = f64::from(w[1].0 - w[0].0) / f64::from(EIGHTH);
            let least = HEAD + 1.25 * SPACE * w[1].1 as f64;
            (w[0].0, (NATURAL * time.powf(0.6)).max(least))
        })
        .collect();
    Demand {
        width: gaps.iter().map(|g| g.1).sum(),
        gaps,
        fine,
    }
}

/// Allocate shared columns without notes, for previews and tests.
pub fn space_systems(bars: &mut [Bar]) {
    layout_systems(bars, &[]);
}
/// Break the piece into systems and allocate one shared column grid per
/// grand staff. A key or meter change within a system reserves its own space
/// before any rhythmic columns. Systems without values below an eighth keep
/// four bars and even spacing; denser ones follow the notes.
pub fn layout_systems(bars: &mut [Bar], lines: &[Line]) {
    let demands: Vec<_> = bars
        .iter()
        .enumerate()
        .map(|(i, bar)| demand(bar, lines, i))
        .collect();
    for i in 0..bars.len() {
        bars[i].changed = i == 0
            || bars[i].numerator != bars[i - 1].numerator
            || bars[i].denominator != bars[i - 1].denominator
            || bars[i].groups != bars[i - 1].groups;
        let before = if i == 0 { 0 } else { bars[i - 1].fifths };
        bars[i].cancel = if before == bars[i].fifths { 0 } else { before };
        bars[i].signature = before != bars[i].fifths;
    }
    let meter = |b: &Bar| match (b.changed, b.numerator >= 10) {
        (false, _) => 0.,
        (true, false) => 27.,
        (true, true) => 39.,
    };
    let cost = |b: &Bar| {
        let width = b.signature_width();
        meter(b) + if width > 0. { width + 8. } else { 0. }
    };
    // Clef and meter already reserve 50 units at the start of a system.
    let lead = |b: &Bar| match b.signature_width() {
        0. => 0.,
        width if b.changed => width + 6.,
        width => (width - 28.).max(0.),
    };
    let (mut begin, mut row) = (0, 0);
    while begin < bars.len() {
        bars[begin].signature = true;
        let lead = lead(&bars[begin]);
        let mut fine = demands[begin].fine;
        let mut used = lead + 46. + demands[begin].width;
        let mut end = begin + 1;
        while end < bars.len() && end < begin + ROW {
            fine |= demands[end].fine;
            used += cost(&bars[end]) + 46. + demands[end].width;
            if fine && used > 871. {
                fine = demands[begin..end].iter().any(|d| d.fine);
                break;
            }
            end += 1;
        }
        let costs: Vec<_> = (begin..end)
            .map(|i| if i == begin { 0. } else { cost(&bars[i]) })
            .collect();
        let available = 871. - lead - costs.iter().map(|c| c + 46.).sum::<f64>();
        let weight = |i: usize| {
            if fine {
                demands[i].width
            } else {
                f64::from(bars[i].ticks)
            }
        };
        let weights: Vec<_> = (begin..end).map(weight).collect();
        let total = weights.iter().sum::<f64>();
        let mut x = 169. + lead;
        for (k, b) in bars[begin..end].iter_mut().enumerate() {
            let width = 46. + available * weights[k] / total;
            b.row = row;
            b.first = k == 0;
            b.left = x;
            b.origin = x + costs[k] + 20.;
            b.key_x = if k == 0 { 119. } else { x + 8. };
            b.meter_x = if k == 0 {
                141. + lead
            } else {
                b.origin - (meter(b) + 20.) / 2. - 5.
            };
            let span = width - 22.;
            let need = &demands[begin + k];
            b.columns.clear();
            if fine {
                let mut at = b.origin;
                for &(tick, gap) in &need.gaps {
                    b.columns.push((tick, at));
                    at += gap * span / need.width;
                }
            } else {
                b.columns.push((0, b.origin));
            }
            b.columns.push((b.ticks, b.origin + span));
            x += width + costs[k];
            b.right = x;
            b.after = x;
        }
        for i in begin + 1..end {
            bars[i - 1].after = bars[i].origin;
        }
        begin = end;
        row += 1;
    }
}
fn common() -> Bar {
    Bar::new(0, vec![2 * EIGHTH; 4], 4, 4).expect("common time")
}

fn snap(v: f64) -> f64 {
    (v * 4096.).round_ties_even() / 4096.
}

/// One written event. A rest has no heads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub start: u16,
    /// Sounding length, including the tuplet.
    pub ticks: u16,
    /// Written value as a power of two, 0 being a whole note.
    pub base: i8,
    pub dotted: bool,
    /// Diatonic offsets down from the middle line and signed alterations.
    pub heads: Vec<(i8, i8)>,
    /// Lines tied to the next event and lines held from the previous one.
    pub ties: Vec<i8>,
    pub held: Vec<i8>,
    /// Number of the tuplet within the bar, 0 outside.
    pub tuplet: u8,
}
impl Entry {
    /// An event outside any tuplet.
    pub fn plain(start: u16, base: i8, dotted: bool, heads: Vec<(i8, i8)>) -> Self {
        let ticks = WHOLE >> base.unsigned_abs().min(15);
        Self {
            start,
            ticks: if dotted { ticks / 2 * 3 } else { ticks },
            base,
            dotted,
            heads,
            ..Default::default()
        }
    }
    fn range(&self) -> (f64, f64) {
        (
            f64::from(self.heads[0].0) / 2.,
            f64::from(self.heads[self.heads.len() - 1].0) / 2.,
        )
    }
    fn end(&self) -> u16 {
        self.start + self.ticks
    }
    /// Beams or flags, 0 from a quarter upwards.
    fn beams(&self) -> usize {
        usize::try_from(-2 - self.base).unwrap_or(0)
    }
}

/// Cover every gap with rests. Values start on their own raster and never
/// hide the groups of a compound or additive meter.
fn fill(entries: &[Entry], bar: &Bar) -> Result<Vec<Entry>, &'static str> {
    let unit = WHOLE / bar.denominator.max(8);
    let triple = bar.groups.contains(&(3 * unit));
    let mut result = Vec::with_capacity(entries.len() + 4);
    let mut cursor = 0;
    let starts = entries.iter().map(|e| (e.start, Some(e)));
    for (until, entry) in starts.chain([(bar.ticks, None)]) {
        while cursor < until {
            let limit = if triple {
                bar.group_end(cursor).min(until)
            } else {
                until
            };
            let rest = if triple && limit - cursor == 3 * unit {
                Entry::plain(cursor, if unit == EIGHTH { -2 } else { -3 }, true, vec![])
            } else {
                (0..=6)
                    .map(|n| Entry::plain(cursor, -n, false, vec![]))
                    .find(|r| cursor.is_multiple_of(r.ticks) && r.end() <= limit)
                    .ok_or("Ungültige Taktbelegung")?
            };
            cursor = rest.end();
            result.push(rest);
        }
        if let Some(e) = entry {
            cursor = e.end();
            result.push(e.clone());
        }
    }
    Ok(result)
}

/// Accidentals of a chord as line, sign and column left of the head.
fn accidentals(
    event: &Entry,
    key: &[i8; 7],
    middle: i8,
    signs: &mut BTreeMap<i8, i8>,
) -> Vec<(i8, i8, usize)> {
    let mut columns: Vec<i8> = Vec::new();
    let mut result = Vec::new();
    for &(step, sign) in &event.heads {
        // Ein gehaltener Ton wiederholt sein Vorzeichen nicht.
        if event.held.contains(&step) {
            continue;
        }
        let regular = key[usize::from((middle - step).rem_euclid(7) as u8)];
        if signs.insert(step, sign).unwrap_or(regular) == sign {
            continue;
        }
        let free = columns.iter().position(|old| step.abs_diff(*old) >= 8);
        let column = free.unwrap_or(columns.len());
        if column == columns.len() {
            columns.push(step);
        } else {
            columns[column] = step;
        }
        result.push((step, sign, column));
    }
    result
}

/// Space an event occupies, for ties and tuplets.
#[derive(Clone, Copy)]
struct Extent {
    top: f64,
    bottom: f64,
    up: Option<bool>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Plan {
    #[serde(skip)]
    columns: Vec<(u16, f64)>,
    /// Alterations by line position, derived from key and clef.
    #[serde(skip)]
    key: [i8; 7],
    #[serde(skip)]
    middle: i8,
    pub glyphs: Vec<(char, f64, f64)>,
    pub lines: Vec<(f64, f64, f64, f64, f64)>,
    /// Ties as start, end, height of the ends and signed bulge.
    pub curves: Vec<(f64, f64, f64, f64)>,
}
impl Plan {
    /// Position of an onset, which always owns a column in dense bars.
    fn x(&self, tick: u16) -> f64 {
        let next = self.columns.partition_point(|c| c.0 <= tick);
        let next = next.clamp(1, self.columns.len() - 1);
        let ((a, from), (b, to)) = (self.columns[next - 1], self.columns[next]);
        from + (to - from) * (f64::from(tick) - f64::from(a)) / f64::from(b - a)
    }
    fn glyph(&mut self, c: char, x: f64, y: f64) {
        self.glyphs.push((c, snap(x), snap(y)));
    }
    fn line(&mut self, x: f64, y: f64, end_x: f64, end_y: f64, w: f64) {
        self.lines
            .push((snap(x), snap(y), snap(end_x), snap(end_y), snap(w)));
    }
    fn curve(&mut self, x: f64, end: f64, y: f64, up: bool) {
        let height = (0.12 * (end - x)).clamp(0.5, 1.5);
        self.curves.push((
            snap(x),
            snap(end),
            snap(y),
            snap(if up { -height } else { height }),
        ));
    }
    fn rest(&mut self, event: &Entry) {
        // Ganze bis Vierundsechzigstel liegen im Zeichensatz hintereinander.
        let c = char::from_u32(0xe4e3 + u32::from(event.base.unsigned_abs())).unwrap_or(' ');
        let x = self.x(event.start);
        self.glyph(c, x, if event.base == 0 { -1. } else { 0. });
        if event.dotted {
            self.glyph('\u{e1e7}', x + 1.55, -0.5);
        }
    }
    fn heads(&mut self, event: &Entry, up: bool, flag: bool, signs: &mut BTreeMap<i8, i8>) {
        let x = self.x(event.start);
        for (step, sign, col) in accidentals(event, &self.key, self.middle, signs) {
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
                match event.base {
                    0 => '\u{e0a2}',
                    -1 => '\u{e0a3}',
                    _ => '\u{e0a4}',
                },
                x + dx,
                f64::from(step) / 2.,
            );
            prior = Some(step);
        }
        if event.dotted {
            let mut last = None;
            let x = x + if event.base == 0 {
                2.1
            } else if up && (flag || event.heads.windows(2).any(|p| p[0].0.abs_diff(p[1].0) == 1)) {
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
    /// Curves away from the stem; chords split into upper and lower ones.
    fn ties(&mut self, event: &Entry, bar: &Bar, up: bool) {
        let x = self.x(event.start);
        let origin = bar.origin / SPACE;
        let count = event.heads.len();
        for (i, &(step, _)) in event.heads.iter().enumerate() {
            let above = if count == 1 { !up } else { 2 * i < count };
            let y = f64::from(step) / 2. + if above { -0.65 } else { 0.65 };
            if event.ties.contains(&step) {
                let end = if event.end() < bar.ticks {
                    self.x(event.end()) - 0.1
                } else {
                    bar.after / SPACE - origin - if bar.after > bar.right { 0.1 } else { 0.3 }
                };
                let from = x + if event.base == 0 { 1.8 } else { 1.25 };
                self.curve(from, end.max(from + 0.8), y, above);
            }
            if event.held.contains(&step) && bar.first && event.start == 0 {
                self.curve(x - 1.9, x - 0.1, y, above);
            }
        }
    }
    fn group(&mut self, entries: &[Entry], signs: &mut BTreeMap<i8, i8>) -> (bool, Vec<Extent>) {
        let (top, bottom) = entries
            .iter()
            .map(Entry::range)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (c, d)| {
                (a.min(c), b.max(d))
            });
        let up = bottom + top > 0.;
        let away = if up { -1. } else { 1. };
        let mut stems = Vec::new();
        let mut extents = Vec::new();
        for e in entries {
            let (a, b) = e.range();
            self.heads(e, up, entries.len() == 1 && e.beams() > 0, signs);
            extents.push(Extent {
                top: a - 0.5,
                bottom: b + 0.5,
                up: Some(up),
            });
            if e.base == 0 {
                continue;
            }
            let x = self.x(e.start) + if up { 1.12 } else { 0.06 };
            // Ab dem dritten Balken wächst der Hals mit.
            let length = 3.5 + 0.75 * e.beams().saturating_sub(2) as f64;
            let y = if up {
                (a - length).min(0.)
            } else {
                (b + length).max(0.)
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
                for (&(x, y, _), extent) in stems.iter().zip(&mut extents) {
                    self.line(x, y, x, at(x), 0.12);
                    if up {
                        extent.top = at(x) - 0.25;
                    } else {
                        extent.bottom = at(x) + 0.25;
                    }
                }
                self.line(x1 - 0.06, at(x1), x2 + 0.06, at(x2), 0.50);
                let most = entries.iter().map(Entry::beams).max().unwrap_or(0);
                for level in 2..=most {
                    let shift = -away * 0.75 * (level - 1) as f64;
                    let mut i = 0;
                    while i < entries.len() {
                        if entries[i].beams() < level {
                            i += 1;
                            continue;
                        }
                        let from = i;
                        while i < entries.len() && entries[i].beams() >= level {
                            i += 1;
                        }
                        let (mut left, mut right) = (stems[from].0, stems[i - 1].0);
                        if i - from == 1 {
                            // Ein Teilbalken zeigt zu seiner Zählzeit.
                            let e = &entries[from];
                            let late = !e.start.is_multiple_of(2 * e.ticks.max(1));
                            if from > 0 && (late || i == entries.len()) {
                                left = right - 1.1;
                            } else {
                                right = left + 1.1;
                            }
                        }
                        self.line(
                            left - 0.06,
                            at(left) + shift,
                            right + 0.06,
                            at(right) + shift,
                            0.50,
                        );
                    }
                }
            }
            [(x, y, end)] => {
                self.line(x, y, x, end, 0.12);
                if up {
                    extents[0].top = end;
                } else {
                    extents[0].bottom = end;
                }
                if let Some(level) = u32::try_from(entries[0].beams())
                    .ok()
                    .and_then(|l| l.checked_sub(1))
                {
                    // Fähnchen wechseln je Wert zwischen oben und unten ab.
                    let code = 0xe240 + 2 * level + u32::from(!up);
                    self.glyph(char::from_u32(code).unwrap_or(' '), x - 0.06, end);
                }
            }
            _ => {}
        }
        (up, extents)
    }
    /// Number on the stem side, with a bracket unless one beam spans all.
    fn tuplet(&mut self, entries: &[Entry], extents: &[Extent], beamed: bool) {
        let ups = extents.iter().filter(|e| e.up == Some(true)).count();
        let downs = extents.iter().filter(|e| e.up == Some(false)).count();
        let above = ups >= downs;
        let start = self.x(entries[0].start) - 0.1;
        let end = self.x(entries[entries.len() - 1].start) + 1.3;
        let middle = (start + end) / 2.;
        let edge = if above {
            extents.iter().map(|e| e.top).fold(-2., f64::min) - 0.9
        } else {
            extents.iter().map(|e| e.bottom).fold(2., f64::max) + 0.9
        };
        self.glyph('\u{e883}', middle - 0.55, edge + 0.7);
        if beamed {
            return;
        }
        let hook = edge + if above { 0.7 } else { -0.7 };
        self.line(start, hook, start, edge, 0.12);
        self.line(start, edge, middle - 0.95, edge, 0.12);
        self.line(middle + 0.95, edge, end, edge, 0.12);
        self.line(end, edge, end, hook, 0.12);
    }
}
/// Reject invalid intervals before producing any graphics. Adjacent short
/// notes share a beam only when they belong to the same beat.
pub fn engrave(input: &[Entry]) -> Result<Plan, &'static str> {
    engrave_bar(input, &common(), 6)
}
/// `middle` is the diatonic height of the middle line, C4 being zero.
pub fn engrave_bar(input: &[Entry], bar: &Bar, middle: i8) -> Result<Plan, &'static str> {
    if bar.groups.is_empty()
        || bar.ticks == 0
        || bar.ticks > MAX_BAR
        || bar.columns.len() < 2
        || bar
            .columns
            .windows(2)
            .any(|c| c[0].0 >= c[1].0 || c[0].1 >= c[1].1)
    {
        return Err("Ungültiges Taktbild");
    }
    let mut entries = input.to_vec();
    entries.sort_by_key(|e| e.start);
    let mut cursor = 0;
    for e in &mut entries {
        let written = Entry::plain(0, e.base, e.dotted, vec![]).ticks;
        if e.start < cursor
            || !(-6..=0).contains(&e.base)
            || (e.dotted && e.base == -6)
            || e.ticks == 0
            || (e.tuplet == 0 && e.ticks != written)
            || e.start
                .checked_add(e.ticks)
                .is_none_or(|end| end > bar.ticks)
        {
            return Err("Ungültige Taktbelegung");
        }
        e.heads.sort_unstable();
        if e.heads.windows(2).any(|p| p[0].0 == p[1].0)
            || e.heads.iter().any(|(_, a)| !(-1..=1).contains(a))
        {
            return Err("Ungültiger Akkord");
        }
        cursor = e.end();
    }
    let mut plan = Plan {
        columns: bar
            .columns
            .iter()
            .map(|&(tick, x)| (tick, (x - bar.origin) / SPACE))
            .collect(),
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
    let entries = fill(&entries, bar)?;
    let mut signs = BTreeMap::new();
    let mut extents: Vec<Extent> = Vec::with_capacity(entries.len());
    let mut beams = BTreeSet::new();
    let mut i = 0;
    while i < entries.len() {
        let e = &entries[i];
        if e.heads.is_empty() {
            plan.rest(e);
            extents.push(Extent {
                top: -1.5,
                bottom: 1.5,
                up: None,
            });
            i += 1;
            continue;
        }
        let mut next = i + 1;
        if e.beams() > 0 {
            let limit = bar.group_end(e.start);
            while entries.get(next).is_some_and(|n| {
                n.start < limit && n.beams() > 0 && !n.heads.is_empty() && n.tuplet == e.tuplet
            }) {
                next += 1;
            }
        }
        let (up, mut group) = plan.group(&entries[i..next], &mut signs);
        extents.append(&mut group);
        for event in &entries[i..next] {
            plan.ties(event, bar, up);
        }
        beams.insert((i, next));
        i = next;
    }
    let mut i = 0;
    while i < entries.len() {
        let mut next = i + 1;
        if entries[i].tuplet > 0 {
            while entries
                .get(next)
                .is_some_and(|n| n.tuplet == entries[i].tuplet)
            {
                next += 1;
            }
            let beamed = next - i > 1 && beams.contains(&(i, next));
            plan.tuplet(&entries[i..next], &extents[i..next], beamed);
        }
        i = next;
    }
    Ok(plan)
}

struct Cached {
    events: Vec<Entry>,
    plan: Plan,
    bar: Bar,
    middle: i8,
    fresh: bool,
}
/// One slot per visible staff measure. A cache entry is replaced only upon
/// successful engraving, so a failed read cannot leave a partial plan.
#[derive(Default)]
pub struct MeasureCache(Option<Cached>);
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
            .is_none_or(|c| c.events != events || c.bar != *bar || c.middle != middle)
        {
            self.0 = Some(Cached {
                events: events.to_vec(),
                plan: engrave_bar(events, bar, middle)?,
                bar: bar.clone(),
                middle,
                fresh: true,
            });
        }
        Ok(&self.0.as_ref().expect("populated above").plan)
    }
    /// The current plan, if any.
    pub fn plan(&self) -> Option<&Plan> {
        self.0.as_ref().map(|c| &c.plan)
    }
    /// The plan if it changed since the last call.
    pub fn take_fresh(&mut self) -> Option<&Plan> {
        let cached = self.0.as_mut()?;
        std::mem::take(&mut cached.fresh).then_some(&cached.plan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: u16 = EIGHTH;
    fn eighth(start: u16, step: i8) -> Entry {
        Entry::plain(start * E, -3, false, vec![(step, 0)])
    }
    /// Width of one eighth in an evenly spaced bar.
    fn step(bar: &Bar) -> f64 {
        bar.x(E) - bar.x(0)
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
            Bar::new(0, vec![2 * E, 2 * E, 3 * E], 7, 8).unwrap(),
            Bar::new(7 * 24, vec![3 * E, 2 * E, 2 * E], 7, 8).unwrap(),
            Bar::new(14 * 24, vec![3 * E, 3 * E], 6, 8).unwrap(),
            common(),
        ];
        space_systems(&mut bars);
        let mut cache = MeasureCache::default();
        for b in &bars[..3] {
            let plan = cache
                .update_bar(&input[..usize::from(b.ticks / E)], b, 6)
                .unwrap();
            let beams: Vec<_> = plan.lines.iter().filter(|l| l.4 == 0.5).collect();
            assert_eq!(beams.len(), b.groups.len());
            for (beam, g) in beams.iter().zip(&b.groups) {
                assert!(
                    ((beam.2 - beam.0 - 0.12) * SPACE / step(b) - f64::from(*g / E - 1)).abs()
                        < 0.001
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
        assert_eq!(cache.plan(), Some(&original));
        assert!(engrave(&[eighth(2000, 1)]).is_err());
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
                        let mut bar = Bar::new(192 * i, vec![2 * E; 4], 4, 4).unwrap();
                        bar.fifths = if i % 2 == 0 { from } else { to };
                        bar
                    })
                    .collect();
                space_systems(&mut bars);
                for row in bars.chunks(4) {
                    assert!((row[3].right - 1040.).abs() < 0.001);
                    for (i, bar) in row.iter().enumerate() {
                        assert!(step(bar) >= 8., "{from} {to}: {}", step(bar));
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
        let note = |start: u16, sign| Entry::plain(start * E, -3, false, vec![(3, sign)]);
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
    fn count(plan: &Plan, glyph: char) -> usize {
        plan.glyphs.iter().filter(|g| g.0 == glyph).count()
    }
    fn beams(plan: &Plan) -> Vec<(f64, f64)> {
        let thick = plan.lines.iter().filter(|l| l.4 == 0.5);
        thick.map(|l| (l.0, l.2)).collect()
    }
    #[test]
    fn short_values_get_beams_stubs_flags_and_rests() {
        let note = |start, base, dotted| Entry::plain(start, base, dotted, vec![(3, 0)]);
        // Vier Sechzehntel: zwei durchgehende Balken.
        let plan = engrave(&[0, 12, 24, 36].map(|t| note(t, -4, false))).unwrap();
        let bars = beams(&plan);
        assert_eq!(bars.len(), 2);
        assert_eq!(bars[0], bars[1]);
        // Punktierte Achtel und Sechzehntel: Stummel zeigt zurück.
        let plan = engrave(&[note(0, -3, true), note(36, -4, false)]).unwrap();
        let bars = beams(&plan);
        assert!(bars[1].0 > bars[0].0 && (bars[1].1 - bars[0].1).abs() < 0.001);
        // Umgekehrt zeigt er nach vorn.
        let plan = engrave(&[note(0, -4, false), note(12, -3, true)]).unwrap();
        let bars = beams(&plan);
        assert!((bars[1].0 - bars[0].0).abs() < 0.001 && bars[1].1 < bars[0].1);
        // Einzeln trägt jeder Wert sein Fähnchen, der Rest wird Pause.
        for (base, flag, rest) in [
            (-4, '\u{e242}', '\u{e4e7}'),
            (-5, '\u{e244}', '\u{e4e8}'),
            (-6, '\u{e246}', '\u{e4e9}'),
        ] {
            let plan = engrave(&[note(0, base, false)]).unwrap();
            assert_eq!((count(&plan, flag), count(&plan, rest)), (1, 1));
            assert_eq!(count(&plan, '\u{e4e4}'), 1);
        }
        assert!(engrave(&[note(0, -6, true)]).is_err());
    }
    #[test]
    fn dense_bars_widen_and_break_systems_earlier() {
        let bar = |i: usize| Bar::new(192 * i, vec![2 * E; 4], 4, 4).unwrap();
        let mut bars: Vec<_> = (0..12).map(bar).collect();
        let mut notes = vec![Vec::new(); 12];
        space_systems(&mut bars);
        assert_eq!(bars.iter().map(|b| b.row).max(), Some(2));
        // Eine einzelne Sechzehntel verändert den Umbruch noch nicht.
        notes[5] = vec![Entry::plain(12, -4, false, vec![(3, 1)])];
        layout_systems(&mut bars, &[(6, &notes)]);
        assert_eq!(bars.iter().map(|b| b.row).max(), Some(2));
        // Dichte Takte: kein Zusammenstoß, jeder Takt in genau einem System.
        for base in [-4, -5, -6] {
            let size = WHOLE >> i8::abs(base);
            for list in &mut notes[4..8] {
                *list = (0..WHOLE / size)
                    .map(|i| {
                        Entry::plain(
                            i * size,
                            base,
                            false,
                            vec![(3, if base == -6 { 0 } else { i as i8 % 2 })],
                        )
                    })
                    .collect();
            }
            layout_systems(&mut bars, &[(6, &notes), (-6, &[])]);
            assert_eq!((bars[3].row, bars[4].row), (0, 1));
            assert_eq!(bars[8].row, if base == -4 { 3 } else { 5 });
            for (i, b) in bars.iter().enumerate() {
                let next = bars.get(i + 1);
                if next.is_none_or(|n| n.first) {
                    assert!((b.right - 1040.).abs() < 0.001);
                } else {
                    assert!((b.right - next.unwrap().left).abs() < 0.001);
                }
                let least = if base == -6 { 11. } else { HEAD - 0.001 };
                for pair in b.columns.windows(2) {
                    assert!(pair[1].1 - pair[0].1 >= least, "{base} {i}: {pair:?}");
                }
                assert!(b.columns.last().unwrap().1 <= b.right);
                engrave_bar(&notes[i], b, 6).unwrap();
            }
        }
    }
    #[test]
    fn ties_reach_the_next_bar_and_hide_repeated_signs() {
        let mut bars = [common(), common()];
        bars[1].start = 192;
        space_systems(&mut bars);
        let mut first = Entry::plain(144, -2, false, vec![(3, 1)]);
        first.ties = vec![3];
        let mut second = Entry::plain(0, -2, false, vec![(3, 1)]);
        second.held = vec![3];
        let plan = engrave_bar(&[first], &bars[0], 6).unwrap();
        assert_eq!((plan.curves.len(), count(&plan, '\u{e262}')), (1, 1));
        let reach = bars[0].origin + plan.curves[0].1 * SPACE;
        assert!(reach < bars[1].origin && reach > bars[0].right);
        // Hals nach oben, Bogen nach unten.
        assert!(plan.curves[0].3 > 0.);
        let again = Entry::plain(48, -2, false, vec![(3, 1)]);
        let plan = engrave_bar(&[second.clone(), again], &bars[1], 6).unwrap();
        assert_eq!((plan.curves.len(), count(&plan, '\u{e262}')), (0, 1));
        // Am Systemanfang bleibt ein offenes Ende sichtbar.
        bars[1].first = true;
        let plan = engrave_bar(&[second], &bars[1], 6).unwrap();
        assert_eq!(plan.curves.len(), 1);
    }
    #[test]
    fn triplets_show_a_number_and_a_bracket_when_needed() {
        let part = |i: u16, base: i8, heads: Vec<(i8, i8)>| Entry {
            start: i * 16,
            ticks: 16,
            base,
            heads,
            tuplet: 1,
            ..Default::default()
        };
        let notes = [0, 1, 2].map(|i| part(i, -3, vec![(3, 0)]));
        let plan = engrave(&notes).unwrap();
        assert_eq!((beams(&plan).len(), count(&plan, '\u{e883}')), (1, 1));
        let thin = |plan: &Plan| plan.lines.iter().filter(|l| l.4 == snap(0.12)).count();
        assert_eq!(thin(&plan), 3);
        let mixed = [notes[0].clone(), part(1, -3, vec![]), notes[2].clone()];
        let plan = engrave(&mixed).unwrap();
        // Zwei Hälse und vier Klammerlinien.
        assert_eq!((beams(&plan).len(), thin(&plan)), (0, 6));
        assert_eq!(count(&plan, '\u{e4e6}'), 1);
        assert_eq!(count(&plan, '\u{e4e5}') + 2 * count(&plan, '\u{e4e4}'), 3);
    }
}
