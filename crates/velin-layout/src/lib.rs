//! Deterministic engraving for one grouped staff measure on the tick grid.
//! All positions are relative to the first onset and middle staff line, in sp.
//! Invisible time gaps are filled graphically, without creating score events.
#![forbid(unsafe_code)]
mod grace;
mod place;
mod sign;
pub use grace::Grace;
pub use place::{Arc, BETWEEN, End, FIRST, Frames, Outline, Room, Sheet, System};
use serde::Serialize;
pub use sign::Sign;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

/// Page units per staff space.
pub const SPACE: f64 = 1120.0 * 1.75 / 210.0;
/// Ticks of a whole and an eighth note, see `TickGrid`.
pub const WHOLE: u32 = 20_160;
/// Abstand zweier Punkte.
const DOT: f64 = 0.7;
const EIGHTH: u32 = WHOLE / 8;
const MAX_BAR: u32 = 4 * WHOLE;
/// Width of a stem.
const STEM: f64 = 0.1;
/// Thickness of a beam and distance between the middles of two.
const BEAM: f64 = 0.5;
/// Größe von Stichnoten und kleinen Köpfen.
pub const CUE: f64 = 0.7;
const LEVEL: f64 = 0.75;

/// A tie leaving or reaching a head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bow {
    pub step: i8,
    /// Names the head, also where the step means a string.
    pub key: i8,
    pub leaving: bool,
    /// Bulge upwards or downwards, none follows the stem.
    pub above: Option<bool>,
}
/// Lines of a staff in one bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub lines: u8,
    /// Distance of the lines in percent of the usual one.
    pub gap: u8,
    /// Numbers on strings instead of heads, with or without their rhythm.
    pub tab: Option<bool>,
}
impl Default for Rule {
    fn default() -> Self {
        Self {
            lines: 5,
            gap: 100,
            tab: None,
        }
    }
}
impl Rule {
    /// Step of the top line. Strings lie around the middle, other staves keep
    /// a line on it.
    #[must_use]
    pub fn first(self) -> i8 {
        let count = i8::try_from(self.lines).unwrap_or(5);
        match self.tab {
            Some(_) => 1 - count,
            None => -2 * (count / 2),
        }
    }
    #[must_use]
    pub fn last(self) -> i8 {
        self.first() + 2 * (i8::try_from(self.lines).unwrap_or(5) - 1)
    }
    /// Height of a step below the middle in spaces.
    #[must_use]
    pub fn y(self, step: i8) -> f64 {
        f64::from(step) * f64::from(self.gap) / 200.
    }
    /// Ends of a barline in spaces.
    #[must_use]
    pub fn reach(self) -> (f64, f64) {
        if self.lines == 1 {
            return (-1., 1.);
        }
        (self.y(self.first()), self.y(self.last()))
    }
    /// Heights of all lines in spaces.
    fn heights(self) -> impl Iterator<Item = f64> {
        let steps = (self.first()..=self.last()).step_by(2);
        steps.map(move |s| self.y(s))
    }
}
impl Serialize for Rule {
    /// Ends of a barline, all lines and 1 for a tablature, 2 with rhythm.
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let lines: Vec<_> = self.heights().collect();
        let tab = self.tab.map_or(0, |rhythm| 1 + u8::from(rhythm));
        (self.reach().0, self.reach().1, lines, tab).serialize(to)
    }
}
/// How a clef looks and which height its middle line has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ClefLook {
    pub glyph: char,
    /// Baseline below the middle line, in sp.
    pub y: i8,
    /// Diatonic height of the middle line, C4 being zero.
    pub middle: i8,
    /// Offset of key signatures against the treble clef.
    pub shift: i8,
}
/// Printed signature: a place in the circle of fifths or free signs as steps
/// from C with their alteration, in printed order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Signature {
    pub fifths: i8,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub free: Vec<(i8, i8)>,
}
impl Signature {
    pub const fn usual(fifths: i8) -> Self {
        Self {
            fifths,
            free: Vec::new(),
        }
    }
    /// Signs as steps from C with their alteration.
    fn signs(&self) -> Vec<(i8, i8)> {
        if !self.free.is_empty() {
            return self.free.clone();
        }
        let count = self.fifths.unsigned_abs().min(7) as i8;
        // F C G D A E H as steps, flats start at the other end.
        let step = |k: i8| match self.fifths > 0 {
            true => (3 + 4 * k) % 7,
            false => (6 + 3 * k) % 7,
        };
        (0..count)
            .map(|k| (step(k), self.fifths.signum()))
            .collect()
    }
}
/// Sign that warns of a change behind a jump or at the next system: staff,
/// glyphs, x and y. A clef and the numbers count in spaces, a signature in
/// half spaces and relative to its clef.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Ahead(pub usize, pub String, pub f64, pub f64, pub Warning);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Warning {
    Clef,
    Key,
    /// Centred around x.
    Meter,
}
/// Signature of one staff and the one it replaces.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Own {
    pub now: Signature,
    /// Previous signature whose surplus signs need naturals.
    pub old: Signature,
    /// Whether this staff prints its signature in front of the bar.
    pub shown: bool,
}
/// Meter one staff counts on its own within the common length of the bar.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Meter {
    pub numerator: u16,
    pub denominator: u16,
    pub classic: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face: Option<String>,
    /// Sounding beats.
    pub groups: Vec<u32>,
    /// Sounding against written length.
    pub share: (u32, u32),
    pub changed: bool,
}
/// The same columns drive hit testing, playback cursor and engraving.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Bar {
    pub start: usize,
    pub ticks: u32,
    pub groups: Vec<u32>,
    pub numerator: u16,
    pub denominator: u16,
    /// Ob C oder durchgestrichenes C statt der Zahlen steht.
    pub classic: bool,
    /// Printed text instead of the numbers, empty if nothing is printed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub face: Option<String>,
    pub changed: bool,
    /// Meter of every staff, empty while all count alike.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub meters: Vec<Meter>,
    /// Sounding against written length, set by `of_staff`.
    #[serde(skip)]
    pub share: (u32, u32),
    /// Signed number of sharps, negative for flats.
    pub fifths: i8,
    /// Sounding alterations of C to B in this key.
    pub key: [i8; 7],
    /// Previous signature whose surplus signs need naturals, else 0.
    pub cancel: i8,
    /// Signature of each staff. Empty when all staves agree on a usual one.
    pub staves: Vec<Own>,
    /// Free signs of this and the replaced signature, set by `of_staff`.
    #[serde(skip)]
    pub free: [Vec<(i8, i8)>; 2],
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
    pub columns: Vec<(u32, f64)>,
    /// Whether a repeat opens in front of this bar or closes behind it.
    pub open: bool,
    pub close: bool,
    /// Left edge of the opening sign.
    pub open_x: f64,
    /// Chord symbols as line, tick and width, only for spacing.
    #[serde(skip)]
    pub labels: Vec<(usize, u32, u16)>,
    /// Clef of every staff, empty while no staff ever changes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub clefs: Vec<ClefLook>,
    /// Lines of every staff, empty while all have the usual five.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Rule>,
    /// Lines of one staff, set by `of_staff`.
    #[serde(skip)]
    pub rule: Rule,
    /// Small clefs in front of the closing barline: staff, glyph, x and y.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub turns: Vec<(usize, char, f64, i8)>,
    /// Bar the music jumps to from here, for the warning signs.
    #[serde(skip)]
    pub goal: Option<usize>,
    /// Warning signs in front of the closing barline.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ahead: Vec<Ahead>,
    /// Room of these signs.
    #[serde(skip)]
    tail: f64,
    /// Staves whose empty bar carries a repeat sign instead of its rest.
    #[serde(skip)]
    pub again: Vec<usize>,
    #[serde(skip)]
    blank: bool,
    /// Bars of a multi-bar rest starting here, 0 within one, else 1.
    #[serde(skip_serializing_if = "alone")]
    pub block: u16,
    /// Count and both ends of the sign of a multi-bar rest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gathered: Option<(u16, f64, f64)>,
    /// Groups of the whole meter, longer than `groups` in a pickup.
    #[serde(skip)]
    whole: Vec<u32>,
    /// Shorter bar before the first counted one.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub pickup: bool,
    /// Shape of the closing barline, empty for a plain one.
    #[serde(skip_serializing_if = "str::is_empty")]
    pub line: &'static str,
    /// Printed count of this bar, 0 if it does not count.
    pub number: u32,
    /// Whether that count stands above the staff.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub numbered: bool,
    /// Wished break in front of this bar.
    #[serde(skip_serializing_if = "Wrap::is_free")]
    pub wrap: Wrap,
    /// Width against the usual one, 1 by default.
    #[serde(skip)]
    pub stretch: f64,
    /// Free width in front of this bar, the staves pause there.
    #[serde(skip_serializing_if = "none")]
    pub gap: f64,
    /// Opens a movement: signatures start afresh.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub opens: bool,
    /// The system starting here shows the full names of its instruments.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub fresh: bool,
}
#[allow(clippy::trivially_copy_pass_by_ref)]
fn none(width: &f64) -> bool {
    *width == 0.
}
/// Whether a system starts in front of a bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Wrap {
    /// Wherever the space ends.
    #[default]
    Free,
    Line,
    Page,
    /// Stays with the bar before as long as that remains readable.
    Keep,
}
impl Wrap {
    #[allow(clippy::trivially_copy_pass_by_ref)]
    fn is_free(&self) -> bool {
        *self == Self::Free
    }
}
/// Printable area in units of the staff, a tenth of it being about a space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    pub right: f64,
    /// Lowest middle line of a page.
    pub lowest: f64,
    /// One row without end, wishes are ignored.
    pub endless: bool,
    /// A new signature is printed without naturals for the old one.
    pub bare: bool,
    /// One large meter for each group of staves.
    pub large: bool,
    /// No warning of changes behind a jump or at the next system.
    pub quiet: bool,
    /// Further room below the title on the first page.
    pub head: f64,
    /// Fills a page: 0 not at all, 1 between systems, 2 between staves too.
    pub spread: u8,
    /// Only pages that are nearly full anyway.
    pub nearly: bool,
    /// Most that filling adds to a single gap.
    pub most: f64,
    /// Share of the usual distance between notes.
    pub density: f64,
    /// Share of the usual air between two heads at their closest.
    pub air: f64,
    /// Most bars of a system, zero leaves it to the width.
    pub bars: usize,
    /// Exactly that many bars instead, if need be closer together.
    pub exact: bool,
    /// Bars spread over the systems so that none is much emptier than others.
    pub balance: bool,
    /// The last system ends after its music instead of at the margin.
    pub ragged: bool,
    /// Share of the usual distance between systems.
    pub between: f64,
    /// First middle line of every page but the first.
    pub top: f64,
    /// Room for signs between the lowest middle line and the margin.
    pub below: f64,
}
impl Default for Page {
    fn default() -> Self {
        Self {
            right: 1040.,
            lowest: 1420.,
            endless: false,
            bare: false,
            large: false,
            quiet: false,
            head: 0.,
            spread: 0,
            nearly: false,
            most: 0.,
            density: 1.,
            air: 1.,
            bars: 0,
            exact: false,
            balance: false,
            ragged: false,
            between: 1.,
            top: FIRST,
            below: 84.,
        }
    }
}
#[allow(clippy::trivially_copy_pass_by_ref)]
fn alone(block: &u16) -> bool {
    *block == 1
}
impl Bar {
    pub fn new(
        start: usize,
        groups: Vec<u32>,
        numerator: u16,
        denominator: u16,
    ) -> Result<Self, &'static str> {
        let ticks = groups.iter().map(|n| *n as usize).sum::<usize>();
        if !(1..=(MAX_BAR as usize)).contains(&ticks)
            || groups.contains(&0)
            || !matches!(denominator, 2 | 4 | 8 | 16)
            || usize::from(numerator) * WHOLE as usize != ticks * usize::from(denominator)
        {
            return Err("Ungültige Zählgruppen");
        }
        let ticks = ticks as u32;
        Ok(Self {
            start,
            whole: groups.clone(),
            pickup: false,
            number: 0,
            numbered: false,
            line: "",
            groups,
            ticks,
            numerator,
            denominator,
            classic: false,
            face: None,
            changed: false,
            meters: Vec::new(),
            share: (1, 1),
            fifths: 0,
            key: [0; 7],
            cancel: 0,
            staves: Vec::new(),
            free: Default::default(),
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
            open: false,
            close: false,
            open_x: 169.,
            labels: Vec::new(),
            block: 1,
            gathered: None,
            wrap: Wrap::Free,
            stretch: 1.,
            gap: 0.,
            opens: false,
            fresh: false,
            clefs: Vec::new(),
            rules: Vec::new(),
            rule: Rule::default(),
            turns: Vec::new(),
            goal: None,
            ahead: Vec::new(),
            tail: 0.,
            again: Vec::new(),
            blank: false,
        })
    }
    /// The last `ticks` of this bar as a pickup.
    #[must_use]
    pub fn into_pickup(mut self, ticks: u32) -> Self {
        let mut drop = self.ticks.saturating_sub(ticks);
        while let Some(first) = self.groups.first_mut().filter(|_| drop > 0) {
            if *first > drop {
                *first -= drop;
                drop = 0;
            } else {
                drop -= *first;
                self.groups.remove(0);
            }
        }
        self.ticks = ticks;
        self.pickup = true;
        self.columns = vec![
            (0, 190.),
            (ticks, 190. + 25. * f64::from(ticks) / f64::from(EIGHTH)),
        ];
        self
    }
    /// This bar with the length and beats it really has.
    #[must_use]
    pub fn lasting(mut self, groups: Vec<u32>) -> Self {
        self.ticks = groups.iter().sum();
        self.groups = groups;
        self.columns = vec![
            (0, 190.),
            (
                self.ticks,
                190. + 25. * f64::from(self.ticks) / f64::from(EIGHTH),
            ),
        ];
        self
    }
    /// Height of the middle line in this bar.
    pub fn middle(&self, line: usize, usual: i8) -> i8 {
        self.clefs.get(line).map_or(usual, |c| c.middle)
    }
    fn group_end(&self, slot: u32) -> u32 {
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
    pub fn x(&self, tick: u32) -> f64 {
        let next = self.columns.partition_point(|c| c.0 <= tick);
        let next = next.clamp(1, self.columns.len() - 1);
        let ((a, from), (b, to)) = (self.columns[next - 1], self.columns[next]);
        from + (to - from) * (f64::from(tick) - f64::from(a)) / f64::from(b - a)
    }
}
fn advance(glyph: char) -> f64 {
    SPACE
        * match glyph {
            '\u{e261}' => 0.8,
            '\u{e264}' => 1.8,
            _ => 1.0,
        }
}
/// Diatonic offsets below the middle line in a treble staff, sharps first.
const SHARPS: [i8; 7] = [-4, -1, -5, -2, 1, -3, 0];
const FLATS: [i8; 7] = [0, -3, 1, -2, 2, -1, 3];

impl Bar {
    /// Room left of the closing barline that belongs to warning signs.
    #[must_use]
    pub const fn tail(&self) -> f64 {
        self.tail
    }
    /// Printed signature as glyphs with their offset and treble position.
    /// Naturals cancel surplus signs before the new signature follows.
    pub fn signature_glyphs(&self) -> Vec<(char, f64, i8)> {
        if !self.signature {
            return Vec::new();
        }
        let [now, old] = [(self.fifths, 0), (self.cancel, 1)].map(|(fifths, i)| Signature {
            fifths,
            free: self.free[i].clone(),
        });
        // Each step has its fixed height among sharps and among flats.
        let height = |step: i8, alter: i8| {
            let find = |k: &i8| {
                step == if alter > 0 {
                    (3 + 4 * k) % 7
                } else {
                    (6 + 3 * k) % 7
                }
            };
            let k = (0..7).find(find).unwrap_or(0) as usize;
            if alter > 0 { SHARPS[k] } else { FLATS[k] }
        };
        let signs = now.signs();
        let usual = now.free.is_empty() && old.free.is_empty();
        let same_side = old.fifths.signum() == now.fifths.signum();
        let kept = |step: i8| (!usual || same_side) && signs.iter().any(|s| s.0 == step);
        let naturals = old.signs().into_iter().filter(|s| !kept(s.0));
        let naturals = naturals.map(|(step, alter)| ('\u{e261}', height(step, alter)));
        let signs = signs.iter().map(|&(step, alter)| {
            let glyph = match alter {
                2.. => '\u{e263}',
                1 => '\u{e262}',
                0 => '\u{e261}',
                -1 => '\u{e260}',
                _ => '\u{e264}',
            };
            (glyph, height(step, alter))
        });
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
    /// The bar with the signature of one staff.
    pub fn of_staff(&self, line: usize) -> Cow<'_, Self> {
        let own = self.signed(line);
        match self
            .meters
            .get(line)
            .filter(|m| m.share != (1, 1) || m.groups != self.groups)
        {
            Some(meter) => Cow::Owned(own.into_owned().counted(meter)),
            None => own,
        }
    }
    /// This bar as a staff with its own meter counts it.
    #[must_use]
    pub fn counted(mut self, meter: &Meter) -> Self {
        self.numerator = meter.numerator;
        self.denominator = meter.denominator;
        self.groups.clone_from(&meter.groups);
        self.share = meter.share;
        self
    }
    /// The common meter of this bar.
    pub fn meter(&self) -> Meter {
        Meter {
            numerator: self.numerator,
            denominator: self.denominator,
            classic: self.classic,
            face: self.face.clone(),
            groups: self.groups.clone(),
            share: (1, 1),
            changed: false,
        }
    }
    fn signed(&self, line: usize) -> Cow<'_, Self> {
        let blank = self.again.contains(&line);
        let rule = self.rules.get(line).copied().unwrap_or_default();
        let Some(own) = self.staves.get(line) else {
            return match blank || rule != Rule::default() {
                false => Cow::Borrowed(self),
                true => Cow::Owned(Self {
                    blank,
                    rule,
                    ..self.clone()
                }),
            };
        };
        let mut key = [0; 7];
        for (step, alter) in own.now.signs() {
            key[step as usize % 7] = alter;
        }
        Cow::Owned(Self {
            fifths: own.now.fifths,
            cancel: own.old.fifths,
            free: [own.now.free.clone(), own.old.free.clone()],
            signature: self.signature && own.shown,
            key,
            blank,
            rule,
            ..self.clone()
        })
    }
    fn signature_width(&self) -> f64 {
        let width = |line: usize| {
            let glyphs = self.of_staff(line).signature_glyphs();
            glyphs.last().map_or(0., |g| g.1 + advance(g.0))
        };
        (0..self.staves.len().max(1)).map(width).fold(0., f64::max)
    }
}
/// Notes of one staff: height of its middle line and one list per bar.
pub type Line<'a> = (i8, &'a [Vec<Entry>]);

/// Onsets of one bar over all staves with the space each one asks for.
#[derive(Clone)]
struct Demand {
    /// Tick, natural distance to the next column.
    gaps: Vec<(u32, f64)>,
    width: f64,
    /// Room in front of the first onset beyond the usual margin.
    lead: f64,
}
/// Room of a small clef in front of a barline.
const TURN: f64 = 24.;
/// Room of a repeat sign, in page units.
const GATE: f64 = 17.;
/// Room between a barline and the first onset, 1.25 sp.
pub const MARGIN: f64 = 1.25 * SPACE;
/// The same behind the last head, 1.5 sp.
const TAIL: f64 = 1.5 * SPACE;
/// Room between the signs of a system start and its music, less behind a
/// meter.
const HEADER: f64 = 2.5 * SPACE;
const METER: f64 = 2. * SPACE;
/// Width of one digit of a meter.
const DIGIT: f64 = 16.;
/// End of the clef and begin of the signature at the start of a system.
const CLEF: f64 = 114.;
const KEY: f64 = 119.;
/// A tie shorter than this between two heads runs from middle to middle.
const NARROW: f64 = 1.8;
/// Notehead with its minimum distance, in page units.
const HEAD: f64 = 15.;
/// The same in front of an accidental, whose room has a margin of its own.
const SIGNED: f64 = 13.;
/// Air inside of both that a view may change.
const AIR: f64 = 4.;
/// Natural width of an eighth.
const NATURAL: f64 = 17.5;
/// Natural width of a bar without any entry, about six in a row.
const EMPTY: f64 = 120.;

fn demand(bar: &Bar, lines: &[Line], index: usize, (density, air): (f64, f64)) -> Demand {
    // Je Einsatz der Platz links und rechts des Kopfes in sp.
    let mut onsets = BTreeMap::from([(0, (0., 0.))]);
    let mut extras = BTreeMap::<u32, f64>::new();
    // Einsätze mit Hilfslinien.
    let mut ledgers = std::collections::BTreeSet::new();
    for (line, &(middle, bars)) in lines.iter().enumerate() {
        let entries = bars.get(index).map_or(&[][..], |e| e);
        let middle = bar.middle(line, middle);
        let bar = &*bar.of_staff(line);
        let Ok(voices) = arrange(entries, bar, middle) else {
            continue;
        };
        let many = entries.iter().any(|e| e.voice > 0);
        let leaning = voices
            .iter()
            .flat_map(|v| v.iter().zip(leaning(v, bar, many)));
        for (note, lean) in leaning.filter(|n| !n.0.full) {
            let e = &note.entry;
            let signs = note.signs.iter().map(|a| a.2 + 1).max().unwrap_or(0);
            let left = if signs > 0 {
                1.25 * signs as f64 + note.pull
            } else {
                0.
            };
            let left = if e.rolled { note.front + 1.3 } else { left };
            let left = if e.wrapped {
                left.max(note.front + 0.8)
            } else {
                left
            };
            let wrap = if e.wrapped { 0.7 } else { 0. };
            let extra = f64::from(e.room) / 100.;
            if e.room > 0 {
                let own = extras.entry(e.start).or_default();
                *own = own.max(extra);
            }
            if !e.heads.is_empty() {
                let (high, low) = e.range();
                if (e.drop() - high).max(low - e.drop()) >= 3. {
                    ledgers.insert(e.start);
                }
            }
            let space: &mut (f64, f64) = onsets.entry(e.start).or_default();
            let own = sign::space(e);
            let small = grace::space(note);
            // Mehrstellige Bundzahlen stehen mittig und brauchen beide Seiten.
            let signs = e.heads.iter().map(|&(step, _)| match e.face(step) {
                Face::Fret(Some(fret), around) => {
                    usize::from(fret > 9)
                        + match around {
                            Around::Held | Around::Harmonic => 2,
                            _ => 0,
                        }
                }
                _ => 0,
            });
            let number = 0.45 * signs.max().unwrap_or(0) as f64;
            // Neben dem Kopf stehen Punkte, Haltebögen, das Fähnchen am Hals
            // nach oben und auf der Halsseite die Köpfe enger Akkorde.
            let dots = f64::from(e.dotted) * DOT;
            let bow = if e.ties.is_empty() { 0. } else { 0.5 };
            let flag = if lean.flag && lean.up { 0.8 } else { 0. };
            let beside = displaced(e);
            let (front, behind) = match (lean.up, lean.down) {
                (true, true) => (beside, beside),
                (true, false) => (0., beside),
                _ => (beside, 0.),
            };
            *space = (
                space
                    .0
                    .max(left.max(own.0).max(small.0).max(number).max(front) + extra),
                space.1.max(
                    note.room
                        + own.1
                        + small.1
                        + wrap
                        + number.max(behind.max(flag) + dots.max(bow)),
                ),
            );
        }
    }
    let starts: Vec<_> = onsets.into_iter().chain([(bar.ticks, (0., 0.))]).collect();
    let gaps: Vec<_> = starts
        .windows(2)
        .map(|w| {
            let time = f64::from(w[1].0 - w[0].0) / f64::from(EIGHTH);
            // Ein Vorzeichen bringt seine Luft schon mit.
            let signed = w[1].1.0 > 0.;
            let head = if signed { SIGNED } else { HEAD };
            // Es bleibt auch neben einer Hilfslinie frei.
            let ledger = signed && ledgers.contains(&w[0].0);
            let right = w[0].1.1.max(if ledger { 0.35 } else { 0. });
            let least = head + AIR * (air - 1.) + SPACE * (right + w[1].1.0);
            // Eigener Raum kommt zum natürlichen Abstand hinzu.
            let own = extras.get(&w[1].0).copied().unwrap_or(0.);
            let natural = NATURAL * density * time.powf(0.585) + own * SPACE;
            ((w[0].0, natural.max(least)), least)
        })
        .collect::<Vec<_>>();
    let (mut gaps, mut least): (Vec<_>, Vec<_>) = gaps.into_iter().unzip();
    // Vor dem Taktstrich steht mehr Luft als zwischen zwei Köpfen.
    let last = gaps.len() - 1;
    least[last] += TAIL - (HEAD - 1.18 * SPACE);
    if lines
        .iter()
        .all(|l| l.1.get(index).is_none_or(Vec::is_empty))
    {
        let bars = f64::from(bar.ticks) / f64::from(WHOLE);
        gaps[last].1 = gaps[last].1.max(EMPTY * density * bars);
    }
    let mut lead = (starts[0].1.0 * SPACE - MARGIN + 6.).max(0.);
    for &(_, bars) in lines {
        let entries = bars.get(index).map_or(&[][..], |e| e);
        let texts = entries.iter().filter(|e| e.text > 0);
        let texts = texts.map(|e| (e.start, f64::from(e.text) / 20., f64::from(e.text) / 20.));
        let room = spread(texts.collect(), bar.ticks, &mut gaps, &mut least);
        lead = lead.max(room);
    }
    for line in 0..lines.len() {
        let own = bar.labels.iter().filter(|l| l.0 == line);
        let texts = own.map(|l| (l.1, 0., f64::from(l.2)));
        spread(texts.collect(), bar.ticks, &mut gaps, &mut least);
    }
    if bar.block > 1 {
        let need = count_width(bar.block) + MARGIN;
        gaps[0].1 = need;
        least[0] = need;
    }
    if !bar.turns.is_empty() {
        let last = gaps.len() - 1;
        gaps[last].1 += TURN;
        least[last] += TURN;
    }
    if bar.close {
        // Zwei Punkte und der dicke Strich stehen noch im Takt.
        let last = gaps.len() - 1;
        gaps[last].1 += GATE;
        least[last] += GATE;
    }
    for (gap, least) in gaps.iter_mut().zip(&least) {
        gap.1 = (gap.1 * bar.stretch).max(*least);
    }
    Demand {
        lead,
        width: gaps.iter().map(|g| g.1).sum(),
        gaps,
    }
}

/// Widen the columns until no text touches the next one. `texts` holds onset,
/// room to the left and room to the right in page units. Returns the room the
/// first text needs left of its note.
fn spread(
    mut texts: Vec<(u32, f64, f64)>,
    end: u32,
    gaps: &mut [(u32, f64)],
    least: &mut [f64],
) -> f64 {
    texts.sort_by_key(|t| t.0);
    let Some(&(_, first, _)) = texts.first() else {
        return 0.;
    };
    let mut widen = |from: u32, to: u32, need: f64| {
        let start = gaps.partition_point(|g| g.0 < from);
        let stop = gaps.partition_point(|g| g.0 < to);
        let sum: f64 = gaps[start..stop].iter().map(|g| g.1).sum();
        if start == stop || need <= sum {
            return;
        }
        let extra = (need - sum) / (stop - start) as f64;
        for i in start..stop {
            gaps[i].1 += extra;
            least[i] = least[i].max(gaps[i].1);
        }
    };
    for pair in texts.windows(2) {
        widen(pair[0].0, pair[1].0, pair[0].2 + pair[1].1 + SYLLABLE);
    }
    let last = texts[texts.len() - 1];
    // Hinter dem Taktstrich liegt noch der Rand des nächsten Takts.
    widen(last.0, end, last.2 + SYLLABLE - 2.);
    (first - MARGIN + 2.).max(0.)
}
/// Least distance between two texts, 0.75 sp.
const SYLLABLE: f64 = 0.75 * SPACE;

/// Least width of the sign for a multi-bar rest. It fills its bar, and more
/// bars get a somewhat wider one.
fn count_width(bars: u16) -> f64 {
    SPACE * (6. + (1.7 * (f64::from(bars) / 2.).log2()).clamp(0., 8.))
}
/// Allocate shared columns without notes, for previews and tests.
pub fn space_systems(bars: &mut [Bar]) {
    layout_systems(bars, &[], [0.; 2]);
}
/// Break the piece into systems and allocate one shared column grid per
/// grand staff. A key or meter change within a system reserves its own space
/// before any rhythmic columns. The width of a bar follows its
/// notes. `inset` moves the first and all further systems to the right, for instrument names.
pub fn layout_systems(bars: &mut [Bar], lines: &[Line], inset: [f64; 2]) {
    layout_page(bars, lines, inset, Page::default());
}
/// The same for any page, or one row with every bar at its natural width.
pub fn layout_page(bars: &mut [Bar], lines: &[Line], inset: [f64; 2], page: Page) {
    layout_again(bars, lines, inset, page, &mut Demands::default());
}
/// The same, reusing what unchanged bars asked for the last time.
pub fn layout_again(
    bars: &mut [Bar],
    lines: &[Line],
    inset: [f64; 2],
    page: Page,
    known: &mut Demands,
) {
    for i in 1..bars.len() {
        let (before, next) = bars.split_at_mut(i);
        let own = &mut before[i - 1];
        let pairs = own.clefs.iter().zip(&next[0].clefs).enumerate();
        let turns = pairs.filter(|(_, (a, b))| a != b);
        own.turns = turns.map(|(k, (_, b))| (k, b.glyph, 0., b.y)).collect();
    }
    if bars.iter().all(|b| b.block == 1) {
        return layout_rows(bars, lines, inset, page, known);
    }
    // Jeder Block wird wie ein Takt gesetzt, danach teilen sich seine Takte
    // die Breite. So bleiben Klick, Cursor und Wiedergabemarke eindeutig.
    let kept: Vec<_> = (0..bars.len()).filter(|&i| bars[i].block > 0).collect();
    let last = |i: usize| i + usize::from(bars[i].block) - 1;
    let mut heads: Vec<_> = kept.iter().map(|&i| bars[i].clone()).collect();
    for (head, &i) in heads.iter_mut().zip(&kept) {
        head.close = bars[last(i)].close;
        head.turns.clone_from(&bars[last(i)].turns);
        let goal = bars[last(i)].goal;
        head.goal = goal.map(|g| kept.partition_point(|&k| k <= g).max(1) - 1);
    }
    let own = |line: &[Vec<Entry>]| -> Vec<_> {
        let bars = kept.iter().map(|&i| line.get(i).cloned());
        bars.map(Option::unwrap_or_default).collect()
    };
    let entries: Vec<_> = lines.iter().map(|l| (l.0, own(l.1))).collect();
    let views: Vec<Line> = entries.iter().map(|l| (l.0, &l.1[..])).collect();
    layout_rows(&mut heads, &views, inset, page, known);
    for (head, &i) in heads.iter().zip(&kept) {
        let count = usize::from(head.block);
        if count == 1 {
            bars[i] = head.clone();
            continue;
        }
        let end = head.columns[head.columns.len() - 1].1;
        let edge = |k: usize| head.origin + (end - head.origin) * k as f64 / count as f64;
        let gate = if head.close { GATE } else { 0. };
        let turn = if head.turns.is_empty() { 0. } else { TURN };
        let wall = head.right - head.tail - gate - turn;
        // Der Balken reicht bis kurz vor beide Taktstriche.
        let (start, stop) = (head.origin, wall - MARGIN);
        for (k, bar) in bars[i..i + count].iter_mut().enumerate() {
            let mut part = head.clone();
            part.start = bar.start;
            part.block = bar.block;
            part.close = bar.close;
            part.origin = edge(k);
            part.columns = vec![(0, edge(k)), (bar.ticks, edge(k + 1))];
            if k == 0 {
                part.gathered = Some((head.block, start, stop));
            } else {
                part.left = edge(k);
                (part.first, part.open) = (false, false);
                (part.changed, part.signature, part.cancel) = (false, false, 0);
                part.staves
                    .iter_mut()
                    .for_each(|s| s.old = Signature::default());
                part.labels.clear();
            }
            if k + 1 < count {
                part.turns.clear();
                part.ahead.clear();
                part.tail = 0.;
                part.right = edge(k + 1);
                part.after = edge(k + 1);
            }
            *bar = part;
        }
    }
}
/// Room every bar asked for, with everything it depends on.
#[derive(Default)]
pub struct Demands(Vec<Asked>, (f64, f64));
struct Asked {
    bar: Bar,
    lines: Vec<(i8, Vec<Entry>)>,
    demand: Demand,
}
impl Demands {
    /// Bars move freely, so each one is looked up at its place.
    fn read(&mut self, bars: &[Bar], lines: &[Line], page: Page) -> Vec<Demand> {
        let room = (page.density, page.air);
        if self.1 != room {
            self.0.clear();
            self.1 = room;
        }
        let entries =
            |line: &Line, i: usize| -> Vec<Entry> { line.1.get(i).cloned().unwrap_or_default() };
        self.0.truncate(bars.len());
        for (i, bar) in bars.iter().enumerate() {
            let same = self.0.get(i).is_some_and(|own| {
                own.bar == *bar
                    && own.lines.len() == lines.len()
                    && own.lines.iter().zip(lines).all(|(a, b)| {
                        a.0 == b.0 && a.1[..] == b.1.get(i).map_or(&[][..], |e| &e[..])[..]
                    })
            });
            if same {
                continue;
            }
            let own = Asked {
                bar: bar.clone(),
                lines: lines.iter().map(|l| (l.0, entries(l, i))).collect(),
                demand: demand(bar, lines, i, room),
            };
            match self.0.get_mut(i) {
                Some(old) => *old = own,
                None => self.0.push(own),
            }
        }
        self.0.iter().map(|own| own.demand.clone()).collect()
    }
}
fn layout_rows(bars: &mut [Bar], lines: &[Line], inset: [f64; 2], page: Page, known: &mut Demands) {
    let endless = page.endless;
    let most = match page.bars {
        0 => usize::MAX / 2,
        own => own,
    };
    let demands = known.read(bars, lines, page);
    for i in 0..bars.len() {
        let opens = i == 0 || bars[i].opens;
        bars[i].changed = opens
            || bars[i].numerator != bars[i - 1].numerator
            || bars[i].denominator != bars[i - 1].denominator
            || bars[i].classic != bars[i - 1].classic
            || bars[i].face != bars[i - 1].face
            || bars[i].whole != bars[i - 1].whole;
        bars[i].changed &= bars[i].face.as_deref() != Some("");
        for line in 0..bars[i].meters.len() {
            let old = bars[..i].last().and_then(|b| b.meters.get(line));
            let old = old.filter(|_| !opens).map(|m| Meter {
                changed: false,
                ..m.clone()
            });
            let own = &mut bars[i].meters[line];
            own.changed = false;
            own.changed = old.as_ref() != Some(own) && own.face.as_deref() != Some("");
        }
        if !bars[i].meters.is_empty() {
            bars[i].changed = bars[i].meters.iter().any(|m| m.changed);
        }
        let before = if opens { 0 } else { bars[i - 1].fifths };
        // In C-Dur bleiben die Auflösungszeichen, sonst stünde dort nichts.
        let own = bars[i].fifths;
        bars[i].cancel = match own == before || (page.bare && own != 0) {
            true => 0,
            false => before,
        };
        bars[i].signature = before != bars[i].fifths;
        for line in 0..bars[i].staves.len() {
            let before = match opens {
                true => None,
                false => bars[i - 1].staves.get(line).map(|s| s.now.clone()),
            };
            let before = before.unwrap_or_default();
            let bare = page.bare;
            let own = &mut bars[i].staves[line];
            own.shown = before != own.now;
            own.old = match !own.shown || (bare && own.now != Signature::default()) {
                true => Signature::default(),
                false => before,
            };
        }
        if !bars[i].staves.is_empty() {
            bars[i].signature = bars[i].staves.iter().any(|s| s.shown);
        }
    }
    for i in 0..bars.len() {
        let goal = bars[i].goal.filter(|&g| !page.quiet && g < bars.len());
        (bars[i].ahead, bars[i].tail) = goal.map_or((Vec::new(), 0.), |goal| {
            warning(&bars[i], &bars[goal], (lines.len(), true))
        });
    }
    // Der dicke Schlussstrich steht noch im letzten Takt.
    if let Some(last) = bars.last_mut().filter(|b| !b.close) {
        last.tail += 0.9 * SPACE;
    }
    let size = if page.large { 1.9 } else { 1. };
    // Breite der Ziffern einer Taktart.
    let meter = |b: &Bar| {
        let long = |face: &Option<String>, numerator: u16| match face {
            Some(face) => face.split('/').map(str::len).max().unwrap_or(1),
            None => numerator.to_string().len(),
        };
        let own = b.meters.iter().filter(|m| m.changed);
        let own = own.map(|m| long(&m.face, m.numerator)).max();
        let longest = own.unwrap_or_else(|| long(&b.face, b.numerator));
        let width = DIGIT * longest.max(1) as f64;
        if b.changed { size * width } else { 0. }
    };
    let change = |b: &Bar| {
        let (signs, digits) = (b.signature_width(), meter(b));
        let signs = if signs > 0. { signs + 8. } else { 0. };
        signs + if digits > 0. { digits + 8. } else { 0. }
    };
    let gate = |b: &Bar| if b.open { GATE } else { 0. };
    let cost = |b: &Bar| change(b) + gate(b) + b.gap;
    // Mitte der Taktart und Beginn der Musik am Anfang einer Zeile.
    let header = |b: &Bar| {
        let signs = match b.signature_width() {
            0. => CLEF,
            width => KEY + width,
        };
        match meter(b) {
            0. => (signs, signs + HEADER),
            width => (signs + SPACE + width / 2., signs + SPACE + width + METER),
        }
    };
    // Mögliche Enden einer Zeile ab `begin`, das weiteste zuletzt, je mit dem
    // Anteil der Zeile, den die Musik von sich aus füllt.
    let reach = |bars: &[Bar], first: &Bar, begin: usize, row: usize| -> Vec<(usize, f64)> {
        let inset = inset[usize::from(row > 0 && !first.fresh)] + first.gap;
        let room = page.right - header(first).1 - inset;
        let mut used = gate(first) + demands[begin].lead;
        used += demands[begin].width + first.tail;
        let mut ends = vec![(begin + 1, used / room)];
        let more = |end: usize| match bars[end].wrap {
            _ if endless => true,
            Wrap::Free => end < begin + most,
            Wrap::Keep => true,
            Wrap::Line | Wrap::Page => false,
        };
        let mut end = begin + 1;
        while end < bars.len() && more(end) {
            used += cost(&bars[end]) + MARGIN + demands[end].lead + demands[end].width;
            used += bars[end].tail;
            // Ein gewünschter Zusammenhalt staucht auf höchstens 60 %.
            let limit = match bars[end].wrap {
                Wrap::Keep => room / 0.6,
                _ if page.exact => room / 0.6,
                _ => room,
            };
            if !endless && used > limit {
                break;
            }
            end += 1;
            ends.push((end, used / room));
        }
        ends
    };
    let opened = |bar: &mut Bar| {
        bar.signature = true;
        bar.staves.iter_mut().for_each(|s| s.shown = true);
    };
    let even = page.balance && !page.exact && !endless;
    let mut planned = std::collections::VecDeque::new();
    let mut pace = 1.4;
    let (mut begin, mut row) = (0, 0);
    while begin < bars.len() {
        if even && planned.is_empty() {
            let own = |i: usize, row: usize| {
                let mut first = bars[i].clone();
                opened(&mut first);
                reach(bars, &first, i, row)
            };
            planned = balanced(bars, begin, row, own);
        }
        opened(&mut bars[begin]);
        let inset = inset[usize::from(row > 0 && !bars[begin].fresh)] + bars[begin].gap;
        let (middle, start) = header(&bars[begin]);
        let room = page.right - start - inset;
        let end = planned.pop_front().unwrap_or_else(|| {
            let ends = reach(bars, &bars[begin], begin, row);
            ends[ends.len() - 1].0
        });
        // Am Zeilenende kündigt sich an, was die nächste Zeile ändert.
        if end < bars.len() && !page.quiet && !bars[end].opens && bars[end - 1].ahead.is_empty() {
            let own = warning(&bars[end - 1], &bars[end], (lines.len(), false));
            (bars[end - 1].ahead, bars[end - 1].tail) = own;
        }
        let tails = bars[begin..end].iter().map(|b| b.tail).sum::<f64>();
        let costs: Vec<_> = (begin..end)
            .map(|i| {
                demands[i].lead
                    + if i == begin {
                        gate(&bars[i])
                    } else {
                        cost(&bars[i]) + MARGIN
                    }
            })
            .collect();
        let natural = |i: usize| {
            demands[i]
                .width
                .max(115.2 * page.density * f64::from(bars[i].ticks) / f64::from(WHOLE))
        };
        let available = if endless {
            (begin..end).map(natural).sum()
        } else {
            room - tails - costs.iter().sum::<f64>()
        };
        // Eine kurze letzte Zeile steht so weit wie die davor.
        let own: f64 = demands[begin..end].iter().map(|d| d.width).sum();
        let closes = end == bars.len() || bars[end].opens;
        let available = if page.ragged && closes && !endless && own * pace < 0.9 * available {
            own * pace
        } else {
            pace = available / own;
            available
        };
        let weight = |i: usize| match endless {
            true => natural(i),
            false => demands[i].width,
        };
        let weights: Vec<_> = (begin..end).map(weight).collect();
        let total = weights.iter().sum::<f64>();
        let mut x = start + inset;
        for (k, b) in bars[begin..end].iter_mut().enumerate() {
            let span = available * weights[k] / total;
            b.row = row;
            b.first = k == 0;
            // Vor dem ersten Takt rückt schon das ganze System ein.
            let start = if k == 0 { x } else { x + b.gap };
            b.left = start;
            b.origin = x + costs[k];
            b.key_x = if k == 0 { KEY + inset } else { start + 8. };
            // Davor stehen Taktart und Wiederholungszeichen.
            let music = b.origin - demands[begin + k].lead - gate(b) - MARGIN;
            b.meter_x = if k == 0 {
                middle + inset
            } else {
                music - 1. - meter(b) / 2.
            };
            // Ohne Wechsel sitzt der Beginn auf dem Taktstrich.
            b.open_x = if k > 0 && change(b) == 0. {
                start
            } else {
                music
            };
            let need = &demands[begin + k];
            b.columns.clear();
            let mut at = b.origin;
            for &(tick, gap) in &need.gaps {
                b.columns.push((tick, at));
                at += gap * span / need.width;
            }
            b.columns.push((b.ticks, b.origin + span));
            x += span + costs[k] + b.tail;
            b.right = x;
            b.after = x;
            let wall = x - if b.close { GATE } else { 0. };
            b.turns.iter_mut().for_each(|t| t.2 = wall - TURN + 3.);
            let turn = if b.turns.is_empty() { 0. } else { TURN };
            let from = wall - turn - b.tail;
            b.ahead.iter_mut().for_each(|a| a.2 += from);
        }
        for i in begin + 1..end {
            bars[i - 1].after = bars[i].origin;
        }
        begin = end;
        row += 1;
    }
}
/// Ends of the systems from `begin` to the next wished break, as many as when
/// every one takes what it can, but filled as evenly as possible. `reach`
/// names the possible ends of a system from a bar on with their filling.
fn balanced(
    bars: &[Bar],
    begin: usize,
    row: usize,
    reach: impl Fn(usize, usize) -> Vec<(usize, f64)>,
) -> std::collections::VecDeque<usize> {
    let wished = |b: &Bar| matches!(b.wrap, Wrap::Line | Wrap::Page);
    let stop = bars[begin + 1..].iter().position(wished);
    let stop = stop.map_or(bars.len(), |i| begin + 1 + i);
    // Nur die erste Zeile kann anders eingerückt sein.
    let mut runs: Vec<_> = (begin..stop)
        .map(|i| reach(i, row + usize::from(i > begin)))
        .collect();
    for ends in &mut runs {
        ends.retain(|e| e.0 <= stop);
    }
    let mut count = 0;
    let mut at = begin;
    while at < stop {
        let ends = &runs[at - begin];
        at = ends[ends.len() - 1].0;
        count += 1;
    }
    // Je Takt die kleinste Summe bis hierher und die Zeile davor.
    let mut sums = vec![vec![(f64::INFINITY, 0); stop - begin + 1]; count + 1];
    sums[0][0].0 = 0.;
    for k in 0..count {
        for i in 0..stop - begin {
            let sum = sums[k][i].0;
            if sum.is_infinite() {
                continue;
            }
            let last = runs[i].len() - 1;
            for (n, &(end, part)) in runs[i].iter().enumerate() {
                // Was zusammenbleiben soll, trennt nur eine volle Zeile.
                if n < last && end < stop && bars[end].wrap == Wrap::Keep {
                    continue;
                }
                let own = sum + (1. - part).powi(2);
                let best = &mut sums[k + 1][end - begin];
                if own < best.0 {
                    *best = (own, i);
                }
            }
        }
    }
    let mut ends = std::collections::VecDeque::new();
    let mut at = stop - begin;
    for k in (1..=count).rev() {
        ends.push_front(begin + at);
        at = sums[k][at].1;
    }
    ends
}
/// Signs that warn of what `goal` changes against `bar`, and their room.
/// The next bar names its clef itself, so only a jump repeats it.
fn warning(bar: &Bar, goal: &Bar, (lines, jump): (usize, bool)) -> (Vec<Ahead>, f64) {
    let lines = 0..lines.max(goal.staves.len()).max(1);
    let (mut all, mut room) = (Vec::new(), 0.);
    if jump {
        let pairs = bar.clefs.iter().zip(&goal.clefs).enumerate();
        for (line, (_, new)) in pairs.filter(|(_, (a, b))| a != b) {
            let glyph = new.glyph.to_string();
            all.push(Ahead(
                line,
                glyph,
                room + 2.,
                f64::from(new.y),
                Warning::Clef,
            ));
        }
        room += if all.is_empty() { 0. } else { TURN };
    }
    let mut width = 0_f64;
    for line in lines.clone() {
        let [old, new] = [bar, goal].map(|b| {
            let own = b.staves.get(line).map(|s| s.now.clone());
            own.unwrap_or_else(|| Signature::usual(b.fifths))
        });
        if old == new {
            continue;
        }
        // Knapp gefasst: Auflösungszeichen nur, wo sonst nichts stünde.
        let old = match new == Signature::default() {
            true => old,
            false => Signature::default(),
        };
        let sign = Bar {
            signature: true,
            fifths: new.fifths,
            cancel: old.fifths,
            free: [new.free, old.free],
            ..common()
        };
        let shift = goal.clefs.get(line).map_or(0, |c| c.shift);
        for (glyph, x, y) in sign.signature_glyphs() {
            width = width.max(x + advance(glyph));
            let y = f64::from(y + shift);
            all.push(Ahead(
                line,
                glyph.to_string(),
                room + x + 4.,
                y,
                Warning::Key,
            ));
        }
    }
    room += if width > 0. { width + 8. } else { 0. };
    let meter = |b: &Bar| (b.numerator, b.denominator, b.classic, b.face.clone());
    if meter(bar) != meter(goal) && goal.face.as_deref() != Some("") {
        let digits = |text: &str| -> String {
            let digit = |c: char| match c.to_digit(10) {
                Some(n) => char::from_u32(0xe080 + n).unwrap_or(c),
                None => '\u{e08c}',
            };
            text.chars().map(digit).collect()
        };
        let rows = match &goal.face {
            Some(face) => face.split('/').map(digits).collect(),
            None if goal.classic && goal.denominator == 2 => vec!["\u{e08b}".to_owned()],
            None if goal.classic => vec!["\u{e08a}".to_owned()],
            None => vec![
                digits(&goal.numerator.to_string()),
                digits(&goal.denominator.to_string()),
            ],
        };
        let long = rows.iter().map(|r| r.chars().count()).max().unwrap_or(1);
        let wide = 17. * long as f64;
        for line in lines {
            for (i, row) in rows.iter().enumerate() {
                let y = if rows.len() == 1 {
                    0.
                } else {
                    i as f64 * 2. - 1.
                };
                let x = room + 4. + wide / 2.;
                all.push(Ahead(line, row.clone(), x, y, Warning::Meter));
            }
        }
        room += wide + 6.;
    }
    (all, room)
}
fn common() -> Bar {
    Bar::new(0, vec![2 * EIGHTH; 4], 4, 4).expect("common time")
}

fn snap(v: f64) -> f64 {
    (v * 4096.).round_ties_even() / 4096.
}

/// Look of a tuplet that lies inside another one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inner {
    /// Number within the bar and voice.
    pub tuplet: u8,
    pub share: (u8, u8),
    pub open: bool,
    pub side: Option<bool>,
}
/// One written event. A rest has no heads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub start: u32,
    /// Sounding length, including the tuplet.
    pub ticks: u32,
    /// Written value as a power of two, 0 being a whole note.
    pub base: i8,
    pub dotted: u8,
    /// Diatonic offsets down from the middle line and signed alterations.
    pub heads: Vec<(i8, i8)>,
    /// Lines tied to the next event and lines held from the previous one.
    pub ties: Vec<i8>,
    pub held: Vec<i8>,
    /// Heads with a tie from a place before the previous ending.
    pub entering: Vec<i8>,
    /// Number of the tuplet within the bar and voice, 0 outside.
    pub tuplet: u8,
    /// Printed number and what it replaces. Zero hides either.
    pub share: (u8, u8),
    /// Suppress the bracket of the tuplet.
    pub open: bool,
    /// Fixed side of the number, above if true.
    pub side: Option<bool>,
    /// Tuplet inside the tuplet.
    pub inner: Option<Inner>,
    /// Heads of a percussion stroke by their offset, others are oval.
    pub faces: Vec<(i8, Face)>,
    /// Fixed direction of the stem, upwards if true.
    pub stem: Option<bool>,
    /// Voice 0 to 3. Even voices have stems up as soon as others join.
    pub voice: u8,
    /// Ties at this event with their side, if it was set by hand.
    pub bows: Vec<Bow>,
    /// Signs in their order from the head outwards.
    pub signs: Vec<Sign>,
    /// Tremolo strokes, 0 to 4, or 5 for a buzz roll.
    pub strokes: u8,
    /// Fingers from the lowest to the highest head.
    pub fingers: Vec<u8>,
    /// Width of the widest syllable in tenths of a page unit.
    pub text: u16,
    /// Grace notes in front of the event and behind it.
    pub before: Vec<Grace>,
    pub after: Vec<Grace>,
    /// Room for the wave of a rolled chord.
    pub rolled: bool,
    /// Room for brackets around the whole chord.
    pub wrapped: bool,
    /// Beams shared with the next event of a two-note tremolo.
    pub pair: u8,
    /// Printed with twice its length, as both notes of such a tremolo.
    pub doubled: bool,
    /// No stem, flag or beam.
    pub bare: bool,
    /// Extra length of the stem in half spaces.
    pub longer: i8,
    pub beam: Beam,
    /// Rise of a beam from its first to its last stem in half spaces.
    pub tilt: Option<i8>,
    /// Beams that spread towards the end (1) or close (-1).
    pub fan: i8,
    /// The heads stand on another staff.
    pub cross: Option<Cross>,
    /// Faint while editing and missing from any output.
    pub hidden: bool,
    /// The written value reaches past the bar.
    pub over: bool,
    /// The bar before already shows this held value.
    pub carried: bool,
    /// Accidentals that do not follow key and bar.
    pub shows: Vec<(i8, Show)>,
    /// Heads moved to the other side of the stem.
    pub flipped: Vec<i8>,
    /// Stichnote: Kopf, Hals, Balken und Pause sind kleiner.
    pub small: bool,
    /// Einzelne kleine Köpfe eines gewöhnlichen Akkords.
    pub little: Vec<i8>,
    pub colors: Vec<(i8, [u8; 3])>,
    /// Further room in front of the event in hundredths of a space.
    pub room: u16,
    /// Height of a rest above its usual place in spaces.
    pub raise: i8,
    /// Lines of its staff, set while engraving.
    pub rule: Rule,
}
/// Place of a chord on a neighbouring staff.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cross {
    /// Distance of the middle lines downwards in thousandths of a space.
    pub down: i32,
    /// Diatonic height of the middle line over there.
    pub middle: i8,
}
/// Connection of a short value to the previous one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Beam {
    #[default]
    Auto,
    /// A new beam starts here.
    Break,
    /// Only the first beam goes on.
    Inner,
    /// The beam goes on, even across beats and rests.
    Join,
    /// A flag of its own.
    Alone,
}
/// Display of an accidental against the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Show {
    Always,
    Bracket,
    Never,
}
/// Shape of a head.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Face {
    #[default]
    Oval,
    Cross,
    Circled,
    Diamond,
    Triangle,
    Slash,
    Empty,
    /// Diamonds of white mensural notation, squares from a breve on.
    Mensural,
    /// Own glyphs for a whole, a half and a black head.
    Printed([char; 3]),
    /// Number on a string. Without a place on any string a question mark
    /// stands there.
    Fret(Option<u8>, Around),
}
/// What encloses the number on a string.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Around {
    #[default]
    Nothing,
    /// A tie still holds the note.
    Held,
    Harmonic,
    /// Gedämpft angeschlagen, ohne Tonhöhe.
    Dead,
}
impl Face {
    /// Glyph for a value of the given power.
    #[must_use]
    pub fn glyph(self, base: i8) -> char {
        let (whole, half, black) = match self {
            Self::Oval => ('\u{e0a2}', '\u{e0a3}', '\u{e0a4}'),
            Self::Cross => ('\u{e0a7}', '\u{e0a8}', '\u{e0a9}'),
            Self::Circled => ('\u{e0b1}', '\u{e0b2}', '\u{e0b3}'),
            Self::Diamond => ('\u{e0d8}', '\u{e0d9}', '\u{e0db}'),
            Self::Triangle => ('\u{e0bb}', '\u{e0bc}', '\u{e0be}'),
            Self::Slash => ('\u{e102}', '\u{e103}', '\u{e101}'),
            Self::Empty | Self::Fret(..) => ('\u{e0a5}', '\u{e0a5}', '\u{e0a5}'),
            Self::Mensural => ('\u{e93c}', '\u{e93c}', '\u{e93d}'),
            Self::Printed([whole, half, black]) => (whole, half, black),
        };
        match (base, self) {
            (2, Self::Oval) => return '\u{e0a1}',
            (1.., Self::Oval) => return '\u{e0a0}',
            (1.., Self::Cross) => return '\u{e0a6}',
            (1.., Self::Circled) => return '\u{e0b0}',
            (1.., Self::Diamond) => return '\u{e0d7}',
            (1.., Self::Triangle) => return '\u{e0ba}',
            (1.., Self::Mensural) => return '\u{e935}',
            _ => {}
        }
        match base {
            0.. => whole,
            -1 => half,
            _ => black,
        }
    }
    /// How far the stem stays off the middle of the head, up and down.
    fn gap(self, up: bool) -> f64 {
        match self {
            Self::Cross => 0.44,
            Self::Circled => 0.1,
            Self::Triangle if up => -0.45,
            Self::Triangle => 0.45,
            Self::Slash => 1.,
            // Der Hals steht auf der Spitze der Raute.
            Self::Mensural => 0.68,
            // Hier trifft der Hals die Rundung des Kopfs.
            Self::Oval | Self::Printed(_) => 0.168,
            _ => 0.,
        }
    }
    /// What the head is wider than an oval one.
    fn wider(self) -> f64 {
        if self == Self::Slash { 0.94 } else { 0. }
    }
}
impl Entry {
    fn face(&self, step: i8) -> Face {
        let own = self.faces.iter().find(|f| f.0 == step);
        own.map_or(Face::Oval, |f| f.1)
    }
    /// An event outside any tuplet.
    pub fn plain(start: u32, base: i8, dotted: u8, heads: Vec<(i8, i8)>) -> Self {
        let ticks = match base {
            1.. => WHOLE << base.min(2),
            _ => WHOLE >> base.unsigned_abs().min(15),
        };
        Self {
            start,
            ticks: ticks + (ticks - (ticks >> dotted.min(15))),
            base,
            dotted,
            heads,
            ..Default::default()
        }
    }
    /// Highest and lowest head on their own staff.
    fn reach(&self) -> (f64, f64) {
        (
            self.rule.y(self.heads[0].0),
            self.rule.y(self.heads[self.heads.len() - 1].0),
        )
    }
    /// The same, seen from the staff the voice belongs to.
    fn range(&self) -> (f64, f64) {
        let (top, bottom) = self.reach();
        (top + self.drop(), bottom + self.drop())
    }
    fn drop(&self) -> f64 {
        self.cross.map_or(0., |c| f64::from(c.down) / 1000.)
    }
    /// Whether this chord may share a beam at all.
    fn beamable(&self) -> bool {
        self.beams() > 0
            && self.beam != Beam::Alone
            && !self.hidden
            && !self.carried
            && !self.heads.is_empty()
    }
    fn end(&self) -> u32 {
        self.start + self.ticks
    }
    /// Size of its stem, beams and usual heads.
    fn size(&self) -> f64 {
        if self.small { CUE } else { 1. }
    }
    fn is_little(&self, step: i8) -> bool {
        self.small || self.little.contains(&step)
    }
    /// Width of an oval head of this value.
    fn broad(&self) -> f64 {
        let own = match self.base {
            2.. if self.mensural() => 1.33,
            1 if self.mensural() => 1.33,
            _ if self.mensural() => 1.28,
            2 => 1.66,
            1 => 2.4,
            0 => 1.7,
            _ => 1.15,
        };
        own * self.size()
    }
    fn mensural(&self) -> bool {
        self.faces.iter().any(|f| f.1 == Face::Mensural)
    }
    /// Beams or flags, 0 from a quarter upwards.
    fn beams(&self) -> usize {
        if self.bare {
            return 0;
        }
        usize::try_from(-2 - self.base).unwrap_or(0)
    }
    /// What its widest head is wider than an oval one.
    fn wider(&self) -> f64 {
        let all = self.heads.iter().map(|h| self.face(h.0).wider());
        all.fold(0., f64::max)
    }
}

/// Cover every gap with rests. Values start on their own raster and never
/// hide the groups of a compound or additive meter.
fn fill(entries: &[Entry], bar: &Bar) -> Result<Vec<Entry>, &'static str> {
    let (over, under) = bar.share;
    if over != under {
        // Pausen entstehen in der eigenen Zählung der Zeile.
        let moved = |list: &[Entry], (up, down): (u32, u32)| -> Vec<Entry> {
            let own = list.iter().map(|e| Entry {
                start: e.start * up / down,
                ticks: e.ticks * up / down,
                ..e.clone()
            });
            own.collect()
        };
        let own = Bar {
            share: (1, 1),
            ticks: bar.ticks * under / over,
            groups: bar.groups.iter().map(|g| g * under / over).collect(),
            ..bar.clone()
        };
        let list = fill(&moved(entries, (under, over)), &own)?;
        return Ok(moved(&list, (over, under)));
    }
    let unit = WHOLE / u32::from(bar.denominator.max(8));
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
            let mut rest = if triple && limit - cursor == 3 * unit {
                Entry::plain(cursor, if unit == EIGHTH { -2 } else { -3 }, 1, vec![])
            } else {
                (-2..=6)
                    .map(|n| Entry::plain(cursor, -n, 0, vec![]))
                    .find(|r| cursor.is_multiple_of(r.ticks) && r.end() <= limit)
                    .ok_or("Ungültige Taktbelegung")?
            };
            cursor = rest.end();
            // Zwischen zwei Stichnoten pausiert die Stimme auch klein.
            let before = result.iter().rfind(|e: &&Entry| !e.heads.is_empty());
            rest.small = before.is_some_and(|e| e.small) && entry.is_some_and(|e| e.small);
            result.push(rest);
        }
        if let Some(e) = entry {
            cursor = e.end();
            result.push(e.clone());
        }
    }
    Ok(result)
}

/// End of the beam that starts with this chord, as the index behind it.
fn beam_end(notes: &[&Entry], i: usize, bar: &Bar) -> usize {
    let e = notes[i];
    let mut next = i + 1;
    if !e.beamable() {
        return next;
    }
    // Eine Gruppe aus lauter kurzen Werten teilt sich einen Balken.
    let mut members = notes.iter().filter(|n| n.tuplet == e.tuplet);
    let mut limit = if e.tuplet > 0 && members.all(|n| n.beams() > 0) {
        u32::MAX
    } else {
        bar.group_end(e.start)
    };
    let sounds = |k: &usize| !notes[*k].heads.is_empty();
    // Nur ausdrücklich verbundene Werte überspannen Pausen.
    while let Some(k) = (next..notes.len()).find(sounds) {
        let n = notes[k];
        let own = match n.beam {
            Beam::Break | Beam::Alone => false,
            Beam::Join => true,
            Beam::Auto | Beam::Inner => k == next && n.start < limit && n.tuplet == e.tuplet,
        };
        let short = (next..=k).all(|k| notes[k].beams() > 0);
        if !own || !short || n.hidden {
            break;
        }
        if n.start >= limit {
            limit = bar.group_end(n.start);
        }
        next = k + 1;
    }
    next
}
/// Short chords of one voice that share a beam, as indices into the events. A
/// chord with a flag of its own stands alone.
///
/// # Errors
///
/// The events have to fit into the bar.
pub fn beams(events: &[Entry], bar: &Bar) -> Result<Vec<Vec<usize>>, &'static str> {
    let filled = fill(events, bar)?;
    let notes: Vec<_> = filled.iter().collect();
    let mut all = Vec::new();
    let mut i = 0;
    while i < notes.len() {
        let next = beam_end(&notes, i, bar);
        let own = notes[i..next].iter().filter(|e| e.beamable());
        let own = own.filter_map(|e| events.iter().position(|o| o.start == e.start));
        let own: Vec<_> = own.collect();
        if !own.is_empty() {
            all.push(own);
        }
        i = next;
    }
    Ok(all)
}
/// Whether the last beam of a bar goes on into the next one.
///
/// # Errors
///
/// The events have to fit into the bar.
pub fn crosses(events: &[Entry], bar: &Bar, next: &[Entry]) -> Result<bool, &'static str> {
    if !reaches_back(next) || events.is_empty() {
        return Ok(false);
    }
    let filled = fill(events, bar)?;
    Ok(tail(&filled.iter().collect::<Vec<_>>(), bar).is_some())
}
/// A neighbouring bar of the same staff and system.
#[derive(Clone, Copy)]
pub struct Side<'a> {
    pub entries: &'a [Entry],
    pub bar: &'a Bar,
    pub middle: i8,
}
/// Whether a beam might cross the line in front of these events.
#[must_use]
pub fn reaches_back(entries: &[Entry]) -> bool {
    let mut first = entries.iter().filter(|e| e.start == 0);
    first.any(|e| e.beam == Beam::Join && e.beamable() && e.pair == 0)
}
/// Start of the last beam if it may go on into the next bar.
fn tail(entries: &[&Entry], bar: &Bar) -> Option<usize> {
    let mut i = 0;
    loop {
        let next = beam_end(entries, i, bar);
        if next >= entries.len() {
            break;
        }
        i = next;
    }
    let first = entries[i];
    // Ein Balken überspannt höchstens einen Taktstrich.
    let chained = i == 0 && first.beam == Beam::Join;
    let last = entries[entries.len() - 1];
    (first.beamable() && first.pair == 0 && !chained && last.end() == bar.ticks).then_some(i)
}

/// An event with everything that depends on the other voices of its staff.
struct Note {
    entry: Entry,
    /// Shift of the heads, and the largest shift at this onset.
    dx: f64,
    room: f64,
    /// Line, sign and column of printed accidentals left of the onset.
    signs: Vec<(i8, i8, usize, bool)>,
    /// Displaced heads left of the onset push accidentals further out.
    pull: f64,
    rest_y: f64,
    hidden: bool,
    /// Rest for a bar in which only this voice is silent.
    full: bool,
    /// Room of every accidental at this onset.
    front: f64,
    before: Vec<grace::Small>,
    after: Vec<grace::Small>,
    /// Position of a chord that belongs to a neighbouring bar.
    far: Option<f64>,
}
const SHIFT: f64 = 1.2;

/// Column of a head beside the stem: the nearest one free of heads on the same
/// or a neighbouring step.
fn beside(placed: &[(i8, usize)], step: i8) -> usize {
    let taken = |column: usize| {
        let near = |p: &&(i8, usize)| p.1 == column && p.0.abs_diff(step) <= 1;
        placed.iter().rev().find(near).is_some()
    };
    (0..).find(|&c| !taken(c)).unwrap_or(0)
}
/// Columns the displaced heads of a chord need.
fn columns(e: &Entry) -> usize {
    let close = |p: &[(i8, i8)]| p[0].0.abs_diff(p[1].0) <= 1;
    if !e.heads.windows(2).any(close) {
        return usize::from(!e.flipped.is_empty());
    }
    let mut placed = Vec::with_capacity(e.heads.len());
    for &(step, _) in &e.heads {
        placed.push((step, beside(&placed, step)));
    }
    placed.iter().map(|p| p.1).max().unwrap_or(0).max(1)
}
/// Distance of a column from the stem. Beyond the stem, and without one, whole
/// heads stand side by side.
fn away(e: &Entry, column: usize) -> f64 {
    let head = e.broad() + 0.05;
    match column {
        0 => 0.,
        _ if e.base >= 0 => head * column as f64,
        _ => 1.06 * e.size() + head * (column - 1) as f64,
    }
}
/// The room of these columns.
fn displaced(e: &Entry) -> f64 {
    away(e, columns(e))
}
/// Whether two simultaneous chords cannot share one column.
fn collide(a: &Entry, b: &Entry) -> bool {
    if a.cross.is_some() || b.cross.is_some() {
        return false;
    }
    if a.voice % 2 == b.voice % 2 {
        return true;
    }
    let (up, down) = if a.voice.is_multiple_of(2) {
        (a, b)
    } else {
        (b, a)
    };
    let alike = up.dotted == down.dotted && up.base.max(-2) == down.base.max(-2);
    let alike = alike && up.small == down.small;
    up.heads.iter().any(|u| {
        down.heads
            .iter()
            .any(|d| d.0 - u.0 < 2 && !(alike && u == d))
    })
}

/// Split a staff measure into complete voices, then settle heads, rests and
/// accidentals onset by onset. A lone first voice keeps its usual look.
fn arrange(input: &[Entry], bar: &Bar, middle: i8) -> Result<Vec<Vec<Note>>, &'static str> {
    if input.is_empty() {
        return Ok(Vec::new());
    }
    let many = input.iter().any(|e| e.voice > 0);
    let mut voices: Vec<Vec<Note>> = Vec::new();
    for voice in 0..4 {
        let mut own: Vec<_> = input.iter().filter(|e| e.voice == voice).cloned().collect();
        if own.is_empty() && voice > 0 {
            continue;
        }
        own.sort_by_key(|e| e.start);
        let full = own.is_empty();
        let own = if full {
            vec![Entry::plain(0, 0, 0, vec![])]
        } else {
            fill(&own, bar)?
        };
        let place = f64::from(2 + 3 * (voice / 2));
        voices.push(
            own.into_iter()
                .map(|entry| Note {
                    entry: Entry { voice, ..entry },
                    dx: 0.,
                    room: 0.,
                    signs: Vec::new(),
                    pull: 0.,
                    rest_y: match (many, voice % 2) {
                        (false, _) => 0.,
                        (true, 0) => -place,
                        (true, _) => place,
                    },
                    hidden: false,
                    full,
                    front: 0.,
                    before: Vec::new(),
                    after: Vec::new(),
                    far: None,
                })
                .collect(),
        );
    }
    let mut onsets: BTreeMap<u32, Vec<(usize, usize)>> = BTreeMap::new();
    for (v, notes) in voices.iter().enumerate() {
        for (i, note) in notes.iter().enumerate() {
            onsets.entry(note.entry.start).or_default().push((v, i));
        }
    }
    let mut state = BTreeMap::new();
    let mut abroad: BTreeMap<i8, i8> = BTreeMap::new();
    for places in onsets.values() {
        if many {
            settle(&mut voices, places);
        }
        // Auf der Nachbarzeile gilt deren Schlüssel, ihr Takt zählt für sich.
        let here = |cross: Option<Cross>| cross.map_or(middle, |c| c.middle);
        let up = |e: &Entry| {
            if let Some(up) = e.stem {
                up
            } else if many {
                e.voice.is_multiple_of(2)
            } else {
                stem_up(e)
            }
        };
        let mut pull = 0.;
        let mut heads = Vec::new();
        for &(v, i) in places {
            let note = &voices[v][i];
            if note.dx == 0. && !up(&note.entry) {
                pull = f64::max(pull, displaced(&note.entry));
            }
            if note.entry.cross.is_some() {
                continue;
            }
            for &(step, sign) in &note.entry.heads {
                heads.push((step, sign, note.entry.held.contains(&step), v, i));
            }
        }
        heads.sort_unstable();
        // Kleine Noten zeigen ihre Vorzeichen in Lesefolge.
        let small = |list: &[Grace], state: &mut BTreeMap<i8, i8>| {
            let set = |own: &Grace| {
                let mut signs = own.heads.clone();
                signs.retain(|&(step, sign)| {
                    let old = state.insert(step, sign);
                    old.unwrap_or(key_sign(bar, middle, step)) != sign || own.shows.contains(&step)
                });
                let own = own.clone();
                grace::Small { own, signs }
            };
            list.iter().map(set).collect::<Vec<_>>()
        };
        for &(v, i) in places {
            voices[v][i].before = small(&voices[v][i].entry.before, &mut state);
        }
        let mut columns: Vec<i8> = Vec::new();
        let mut printed = Vec::new();
        for &(step, sign, held, v, i) in &heads {
            let clash = heads.iter().any(|h| h.0 == step && h.1 != sign);
            let shows = &voices[v][i].entry.shows;
            let show = shows.iter().find(|s| s.0 == step).map(|s| s.1);
            // Ein gehaltener Ton wiederholt sein Vorzeichen nicht.
            if show == Some(Show::Never)
                || (held && show.is_none())
                || printed.contains(&(step, sign))
            {
                continue;
            }
            let regular = key_sign(bar, middle, step);
            let before = state.get(&step).copied().unwrap_or(regular);
            if !clash && before == sign && show.is_none() {
                continue;
            }
            printed.push((step, sign));
            let free = columns.iter().position(|old| step.abs_diff(*old) >= 8);
            let bracket = show == Some(Show::Bracket);
            let column = if sign == -2 || bracket {
                // Ein Doppel-Be ist breiter und belegt zwei Spalten, Klammern
                // brauchen ebenso viel.
                columns.push(step);
                columns.len()
            } else {
                free.unwrap_or(columns.len())
            };
            if column == columns.len() {
                columns.push(step);
            } else {
                columns[column] = step;
            }
            if bracket && sign == -2 {
                columns.push(step);
            }
            voices[v][i].signs.push((step, sign, column, bracket));
        }
        for &(v, i) in places {
            let entry = &voices[v][i].entry;
            if entry.cross.is_none() {
                continue;
            }
            let mut signs = Vec::new();
            for &(step, sign) in entry.heads.iter().filter(|h| !entry.held.contains(&h.0)) {
                let regular = key_sign(bar, here(entry.cross), step);
                let old = abroad.insert(step, sign).unwrap_or(regular);
                let show = entry.shows.iter().find(|s| s.0 == step).map(|s| s.1);
                if show != Some(Show::Never) && (old != sign || show.is_some()) {
                    signs.push((step, sign, signs.len(), show == Some(Show::Bracket)));
                }
            }
            columns.extend(signs.iter().map(|s| s.0));
            voices[v][i].signs = signs;
        }
        for &(step, sign, held, ..) in &heads {
            if heads.iter().any(|h| h.0 == step && h.1 != sign) {
                // Danach ist das Vorzeichen offen und steht erneut.
                state.insert(step, i8::MAX);
            } else if !held {
                state.insert(step, sign);
            }
        }
        for &(v, i) in places {
            voices[v][i].pull = pull;
            voices[v][i].front = pull + 1.25 * columns.len() as f64;
            voices[v][i].after = small(&voices[v][i].entry.after, &mut state);
        }
    }
    for note in voices.iter_mut().flatten() {
        note.rest_y -= f64::from(note.entry.raise);
    }
    Ok(voices)
}
/// Where the stem of a chord points, both ways between two staves.
#[derive(Clone, Copy, Default)]
struct Lean {
    up: bool,
    down: bool,
    flag: bool,
}
/// The stems of one voice as the engraver will draw them.
fn leaning(notes: &[Note], bar: &Bar, many: bool) -> Vec<Lean> {
    let entries: Vec<_> = notes.iter().map(|n| &n.entry).collect();
    let mut all = vec![Lean::default(); notes.len()];
    let mut i = 0;
    while i < notes.len() {
        let mut next = beam_end(&entries, i, bar);
        if entries[i].pair > 0 && next < notes.len() {
            next = next.max(i + 2);
        }
        let own: Vec<_> = (i..next)
            .filter(|&k| !entries[k].heads.is_empty())
            .collect();
        let between = own.iter().any(|&k| entries[k].cross.is_some());
        let sum = own
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |s, &k| {
                let (top, bottom) = entries[k].range();
                (s.0.min(top), s.1.max(bottom))
            });
        let above = entries[i].voice.is_multiple_of(2);
        let up = match own.iter().find_map(|&k| entries[k].stem) {
            Some(up) => up,
            None if entries[i].rule.tab.is_some() => many && above,
            None if many => above,
            None => sum.0 + sum.1 > 0.,
        };
        for &k in &own {
            all[k] = Lean {
                up: up || between,
                down: !up || between,
                flag: own.len() == 1 && entries[k].beams() > 0 && bar.rule.tab.is_none(),
            };
        }
        i = next;
    }
    all
}
fn key_sign(bar: &Bar, middle: i8, step: i8) -> i8 {
    bar.key[usize::from((middle - step).rem_euclid(7) as u8)]
}
fn stem_up(e: &Entry) -> bool {
    e.heads
        .first()
        .zip(e.heads.last())
        .is_some_and(|(a, b)| a.0 + b.0 > 0)
}
/// Shift colliding heads and move rests of several voices apart.
fn settle(voices: &mut [Vec<Note>], places: &[(usize, usize)]) {
    let mut placed: Vec<(usize, usize, usize)> = Vec::new();
    for &(v, i) in places {
        let entry = &voices[v][i].entry;
        if entry.heads.is_empty() {
            continue;
        }
        // Zahlen stören sich nur auf derselben Saite.
        let meets = |other: &Entry| match entry.rule.tab {
            Some(_) => entry
                .heads
                .iter()
                .any(|h| other.heads.iter().any(|o| o.0 == h.0)),
            None => collide(other, entry),
        };
        let taken = |level: usize| {
            let mut own = placed.iter().filter(|p| p.2 == level);
            own.any(|p| meets(&voices[p.0][p.1].entry))
        };
        let level = (0..4).find(|&level| !taken(level)).unwrap_or(3);
        placed.push((v, i, level));
    }
    // Sekunden im Akkord brauchen neben der anderen Stimme eigenen Platz.
    let wide = placed
        .iter()
        .map(|p| displaced(&voices[p.0][p.1].entry))
        .fold(0., f64::max);
    let whole = placed.iter().any(|p| voices[p.0][p.1].entry.base >= 0);
    let long = placed.iter().any(|p| voices[p.0][p.1].entry.base == 1);
    let width = SHIFT + wide + if whole { 0.6 } else { 0. } + if long { 0.7 } else { 0. };
    let room = placed.iter().map(|p| p.2).max().unwrap_or(0) as f64 * width;
    for &(v, i, level) in &placed {
        voices[v][i].dx = level as f64 * width;
    }
    for &(v, i) in places {
        voices[v][i].room = room;
    }
    let steps: Vec<_> = placed
        .iter()
        .filter(|p| voices[p.0][p.1].entry.cross.is_none())
        .map(|p| &voices[p.0][p.1].entry)
        .flat_map(|e| e.heads.iter().map(|h| e.rule.y(h.0)))
        .collect();
    let top = steps.iter().copied().fold(f64::INFINITY, f64::min);
    let bottom = steps.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let look = |n: &Note| {
        let own = &n.entry;
        (own.base, own.dotted, own.tuplet, n.full, own.raise)
    };
    let first = look(&voices[places[0].0][places[0].1]);
    // Gleiche Pausen aller Stimmen stehen nur einmal da.
    let shared = placed.is_empty()
        && places.len() == voices.len()
        && !first.3
        && places.iter().all(|&(v, i)| look(&voices[v][i]) == first);
    for (k, &(v, i)) in places.iter().enumerate() {
        let note = &mut voices[v][i];
        if shared {
            note.rest_y = 0.;
            note.hidden = k > 0;
        } else if !steps.is_empty() {
            let far = f64::from(2 + 3 * (note.entry.voice / 2));
            note.rest_y = if note.rest_y < 0. {
                note.rest_y.min((top - far).floor())
            } else {
                note.rest_y.max((bottom + far).ceil())
            };
        }
    }
}

/// Space an event occupies, for ties and tuplets.
#[derive(Clone, Copy)]
struct Extent {
    top: f64,
    bottom: f64,
    up: Option<bool>,
    /// Position and end of the stem.
    stem: Option<(f64, f64)>,
}
/// Ein Zeichen mit Ort. Das letzte Feld meint ein kleines in `CUE`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph(pub char, pub f64, pub f64, pub bool);
impl Serialize for Glyph {
    /// Die Größe steht nur dabei, wenn sie abweicht.
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let Self(glyph, x, y, small) = *self;
        match small {
            true => (glyph, x, y, CUE).serialize(to),
            false => (glyph, x, y).serialize(to),
        }
    }
}
/// Ein farbiges Zeichen, sonst wie `Glyph`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tinted(pub char, pub f64, pub f64, pub [u8; 3], pub bool);
impl Serialize for Tinted {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let Self(glyph, x, y, color, small) = *self;
        match small {
            true => (glyph, x, y, color, CUE).serialize(to),
            false => (glyph, x, y, color).serialize(to),
        }
    }
}
/// Outline of a chord with its signs, for slurs and labels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Span {
    start: u32,
    voice: u8,
    x: f64,
    /// Left edge with accidentals, and the heads without signs.
    left: f64,
    right: f64,
    heads: (f64, f64),
    top: f64,
    bottom: f64,
    up: Option<bool>,
    /// Between two staves, their distance depends on nothing in here.
    between: bool,
}
/// Parts of a plan that only show up while editing.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Ghost {
    pub glyphs: Vec<Glyph>,
    pub lines: Vec<(f64, f64, f64, f64, f64)>,
}
impl Ghost {
    fn is_empty(&self) -> bool {
        self.glyphs.is_empty() && self.lines.is_empty()
    }
}
/// Stands for a whole event, as for its rest.
pub const WHOLE_EVENT: i8 = i8::MAX;
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Plan {
    #[serde(skip)]
    spans: Vec<Span>,
    #[serde(skip)]
    columns: Vec<(u32, f64)>,
    #[serde(skip)]
    rule: Rule,
    pub glyphs: Vec<Glyph>,
    /// Glyphs at 70 % for grace notes.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub small: Vec<(char, f64, f64)>,
    /// Which grace note a small head belongs to: onset, voice, 0 in front or 1 behind, number,
    /// step and place in the small glyphs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tiny: Vec<(u32, u8, u8, u8, i8, usize)>,
    /// Coloured heads.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tinted: Vec<Tinted>,
    /// Which note a head, rest or number belongs to: onset, voice, step or `WHOLE_EVENT`, list
    /// (0 glyphs, 1 lines, 2 tinted, 3 numbers) and place in it.
    #[serde(rename = "own", skip_serializing_if = "Vec::is_empty")]
    pub traces: Vec<(u32, u8, i8, u8, usize)>,
    /// Signs at a note: onset, voice, name and place in the glyphs.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub signs: Vec<(u32, u8, String, usize)>,
    /// Glyphs and lines of hidden notes.
    #[serde(skip_serializing_if = "Ghost::is_empty")]
    pub ghost: Ghost,
    /// Outline of grace notes as position, top and bottom.
    #[serde(skip)]
    around: Vec<(f64, f64, f64)>,
    pub lines: Vec<(f64, f64, f64, f64, f64)>,
    /// Numbers of a tablature as text, middle and height.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub numbers: Vec<(String, f64, f64)>,
    /// Ties as start, end, height of the ends and signed bulge.
    pub curves: Vec<(f64, f64, f64, f64)>,
    /// Ties to pick: onset, voice, key of the head and place in the curves.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bows: Vec<(u32, u8, i8, usize)>,
}
impl Plan {
    /// Drawn direction of each stem: onset, voice and whether it points up.
    pub fn stems(&self) -> impl Iterator<Item = (u32, u8, bool)> + '_ {
        let own = self.spans.iter();
        own.map(|s| (s.start, s.voice, s.up == Some(true)))
    }
    /// Position of an onset, which always owns a column in dense bars.
    fn x(&self, tick: u32) -> f64 {
        let next = self.columns.partition_point(|c| c.0 <= tick);
        let next = next.clamp(1, self.columns.len() - 1);
        let ((a, from), (b, to)) = (self.columns[next - 1], self.columns[next]);
        from + (to - from) * (f64::from(tick) - f64::from(a)) / f64::from(b - a)
    }
    fn glyph(&mut self, c: char, x: f64, y: f64) {
        self.sized(c, x, y, false);
    }
    fn sized(&mut self, c: char, x: f64, y: f64, small: bool) {
        self.glyphs.push(Glyph(c, snap(x), snap(y), small));
    }
    /// Notes the owner of the signs added last to one of the lists.
    fn trace(&mut self, e: &Entry, step: i8, list: u8, count: usize) {
        let end = match list {
            0 => self.glyphs.len(),
            1 => self.lines.len(),
            2 => self.tinted.len(),
            _ => self.numbers.len(),
        };
        let own = (end - count..end).map(|i| (e.start, e.voice, step, list, i));
        self.traces.extend(own);
    }
    fn small(&mut self, c: char, x: f64, y: f64) {
        self.small.push((c, snap(x), snap(y)));
    }
    fn line(&mut self, x: f64, y: f64, end_x: f64, end_y: f64, w: f64) {
        self.lines
            .push((snap(x), snap(y), snap(end_x), snap(end_y), snap(w)));
    }
    fn curve(&mut self, x: f64, end: f64, y: f64, up: bool) {
        // Kurze Bögen sind verhältnismäßig hoch, lange bleiben flach.
        let height = (0.4 * (end - x).max(0.).powf(0.42)).clamp(0.4, 1.5);
        self.curves.push((
            snap(x),
            snap(end),
            snap(y),
            snap(if up { -height } else { height }),
        ));
    }
    fn rest(&mut self, note: &Note) {
        if note.hidden || self.rule.tab == Some(false) {
            return;
        }
        let event = &note.entry;
        // Longa bis Vierundsechzigstel liegen im Zeichensatz hintereinander.
        let c = char::from_u32((0xe4e3 - i32::from(event.base)) as u32).unwrap_or(' ');
        // Ganze und halbe Pausen außerhalb der Linien bringen ihre eigene mit.
        let line = note.rest_y
            + if event.base == 0 {
                hang(event.rule)
            } else {
                0.
            };
        let c = match event.base {
            0 if event.raise != 0 && line.abs() > event.rule.reach().1 => '\u{e4f4}',
            -1 if event.raise != 0 && line.abs() > event.rule.reach().1 => '\u{e4f5}',
            _ => c,
        };
        let x = self.x(event.start);
        let y = note.rest_y
            + if event.base == 0 {
                hang(event.rule)
            } else {
                0.
            };
        let small = event.small;
        self.sized(c, x, y, small);
        for i in 0..event.dotted {
            let x = x + (1.55 + f64::from(i) * DOT) * event.size();
            self.sized('\u{e1e7}', x, note.rest_y - 0.5, small);
        }
        self.trace(event, WHOLE_EVENT, 0, 1 + usize::from(event.dotted));
    }
    fn heads(&mut self, note: &Note, up: bool, flag: bool, many: bool) {
        let event = &note.entry;
        let onset = self.x(event.start);
        let x = onset + note.dx;
        for &(step, sign, col, bracket) in &note.signs {
            let y = event.rule.y(step);
            let small = event.is_little(step);
            let size = if small { CUE } else { 1. };
            let mut left = onset - note.pull - 1.25 * size - col as f64 * 1.25;
            if bracket {
                self.sized('\u{e26b}', left + 0.55 * size, y, small);
                left -= 0.45 * size;
                let wide = if sign == -2 { 1.25 } else { 0. };
                self.sized('\u{e26a}', left - (0.75 + wide / 2.) * size, y, small);
            }
            self.sized(
                match sign {
                    -1 => '\u{e260}',
                    1 => '\u{e262}',
                    -2 => '\u{e264}',
                    2 => '\u{e263}',
                    _ => '\u{e261}',
                },
                left,
                y,
                small,
            );
        }
        let (low, high) = (event.heads[0].0, event.heads[event.heads.len() - 1].0);
        for y in ledgers(event.rule, low, high) {
            let size = event.size();
            self.line(x - 0.33 * size, y, x + 1.51 * size, y, 0.16);
        }
        let mut placed: Vec<(i8, usize)> = Vec::with_capacity(event.heads.len());
        for i in 0..event.heads.len() {
            let step = event.heads[if up { event.heads.len() - 1 - i } else { i }].0;
            let mut column = beside(&placed, step);
            placed.push((step, column));
            if event.flipped.contains(&step) {
                column = usize::from(column == 0);
            }
            let mut dx = if up { 1. } else { -1. } * away(event, column);
            let small = event.is_little(step);
            if small && !event.small {
                // Ein kleiner Kopf berührt den Hals des großen Akkords.
                let free = 1. - CUE;
                dx += match event.base {
                    0.. => free * event.broad() / 2.,
                    _ if up == (column == 0) => free * 1.18,
                    _ => 0.,
                };
            }
            if let Face::Fret(fret, around) = event.face(step) {
                let text = fret.map_or_else(|| "?".to_owned(), |f| f.to_string());
                let text = match around {
                    Around::Nothing => text,
                    Around::Held => format!("({text})"),
                    Around::Harmonic => format!("‹{text}›"),
                    Around::Dead => "X".to_owned(),
                };
                self.numbers
                    .push((text, snap(x + 0.59), snap(event.rule.y(step))));
                self.trace(event, step, 3, 1);
                continue;
            }
            let glyph = event.face(step).glyph(event.base);
            let y = event.rule.y(step);
            if let Some(color) = event.colors.iter().find(|c| c.0 == step) {
                let own = Tinted(glyph, snap(x + dx), snap(y), color.1, small);
                self.tinted.push(own);
                self.trace(event, step, 2, 1);
            } else {
                self.sized(glyph, x + dx, y, small);
                self.trace(event, step, 0, 1);
            }
        }
        if event.dotted > 0 && event.rule.tab == Some(true) && event.base < 0 {
            // Neben dem Hals, dort wo auch der Rhythmus steht.
            let y = STRING_GAP + event.rule.reach().1 + 0.4;
            for i in 0..event.dotted {
                let x = x + 1.05 + f64::from(i) * DOT;
                self.glyph('\u{e1e7}', x, if up { -y } else { y });
            }
        } else if event.dotted > 0 && event.rule.tab != Some(false) {
            let mut last = None;
            let x = onset
                + note.room
                + event.wider()
                + if event.base >= 0 {
                    event.broad() + 0.4
                } else if up && (flag || columns(event) > 0) {
                    1.54 * event.size() + displaced(event).max(1.06)
                } else {
                    1.55 * event.size()
                };
            let mut heads: Vec<_> = event.heads.iter().map(|h| h.0).collect();
            heads.dedup();
            for step in heads {
                let mut dot = i16::from(step);
                if dot % 2 == 0 {
                    // Die untere Stimme punktiert im Zwischenraum darunter.
                    dot += if many && !up { 1 } else { -1 };
                }
                if let Some(y) = last {
                    dot = dot.max(y + 2);
                }
                let y = event.rule.y(i8::try_from(dot).unwrap_or(step));
                for i in 0..event.dotted {
                    let x = x + f64::from(i) * DOT * event.size();
                    self.sized('\u{e1e7}', x, y, event.small);
                }
                last = Some(dot);
            }
        }
    }
    /// Curves away from the stem; chords split into upper and lower ones.
    /// Several voices keep their ties on the stem side.
    fn ties(&mut self, note: &Note, bar: &Bar, up: bool, many: bool) {
        let event = &note.entry;
        let x = self.x(event.start) + note.dx;
        let origin = bar.origin / SPACE;
        let count = event.heads.len();
        for (i, &(step, _)) in event.heads.iter().enumerate() {
            let above = match (many, count) {
                (true, _) => up,
                (false, 1) => !up,
                _ => 2 * i < count,
            };
            let own = |leaving| {
                let mut own = event.bows.iter();
                own.find(|b| b.step == step && b.leaving == leaving)
            };
            // Schrägstriche sind höher als Köpfe, der Bogen läuft außen vorbei.
            let slash = event.face(step) == Face::Slash;
            let far = if slash { 1.35 } else { 0.65 };
            let height = |above| event.rule.y(step) + if above { -far } else { far };
            let entering = own(false).and_then(|b| b.above).unwrap_or(above);
            let bow = own(true);
            let above = bow.and_then(|b| b.above).unwrap_or(above);
            let y = height(above);
            if event.ties.contains(&step) {
                let end = if event.end() < bar.ticks {
                    self.x(event.end()) - 0.1
                } else {
                    bar.after / SPACE - origin - if bar.after > bar.right { 0.1 } else { 0.3 }
                };
                let wall = event.end() >= bar.ticks && bar.after <= bar.right;
                let outside = |by: f64| y + if above { -by } else { by };
                let from = x + event.broad() + 0.1;
                let outer = if above { i == 0 } else { i + 1 == count };
                let (from, end, y) = match event.rule.tab {
                    _ if slash => (x + 0.8, end + if wall { 0. } else { 0.9 }, y),
                    // Von Zahl zu Zahl, knapp darüber oder darunter.
                    Some(_) => (x + 0.75, end + 0.45, outside(0.2)),
                    // Im engen Spalt zwischen zwei Köpfen wäre er kaum zu
                    // sehen, dann reicht er von Mitte zu Mitte.
                    // Einzelne Köpfe verbindet er von oben oder unten.
                    None if count == 1 && (above != up || event.base >= 0) => {
                        let end = end + if wall { 0. } else { 0.65 };
                        (x + 0.65 * event.broad(), end, outside(0.08))
                    }
                    None if end - from < NARROW && outer && !wall => {
                        let clear = if above == up { from } else { x + 0.6 };
                        (clear, end + 0.7, outside(0.3))
                    }
                    None => (from, end, y),
                };
                self.curve(from, end.max(from + 0.8), y, above);
                if let Some(bow) = bow {
                    let own = (event.start, event.voice, bow.key, self.curves.len() - 1);
                    self.bows.push(own);
                }
            }
            let open = event.signs.iter().any(|s| s.name() == "laissez-vibrer");
            if open && !event.ties.contains(&step) {
                let from = x + event.broad() + 0.1;
                self.curve(from, from + 1.7, y, above);
            }
            if event.entering.contains(&step)
                || event.held.contains(&step) && bar.first && event.start == 0
            {
                let single = count == 1 && event.rule.tab.is_none() && !slash;
                let (end, by) = match single && (entering != up || event.base >= 0) {
                    true => (x + 0.55, if entering { -0.08 } else { 0.08 }),
                    false => (x - 0.1, 0.),
                };
                self.curve(end - 1.9, end, height(entering) + by, entering);
            }
        }
    }
    /// Position of a chord, also in a neighbouring bar.
    fn place(&self, note: &Note) -> f64 {
        note.far.unwrap_or_else(|| self.x(note.entry.start)) + note.dx
    }
    /// Moves everything drawn since then to the staff the heads stand on.
    fn sink(&mut self, known: (usize, usize, usize, usize), entry: &Entry) {
        let by = entry.drop();
        if by == 0. {
            return;
        }
        for glyph in &mut self.glyphs[known.0..] {
            glyph.2 = snap(glyph.2 + by);
        }
        for line in &mut self.lines[known.1..] {
            line.1 = snap(line.1 + by);
            line.3 = snap(line.3 + by);
        }
        for glyph in &mut self.tinted[known.2..] {
            glyph.2 = snap(glyph.2 + by);
        }
        for curve in &mut self.curves[known.3..] {
            curve.2 = snap(curve.2 + by);
        }
    }
    fn known(&self) -> (usize, usize, usize, usize) {
        let (glyphs, lines) = (self.glyphs.len(), self.lines.len());
        (glyphs, lines, self.tinted.len(), self.curves.len())
    }
    fn group(&mut self, notes: &[&Note], (many, shared): (bool, bool)) -> Vec<Extent> {
        let entries: Vec<_> = notes.iter().map(|n| &n.entry).collect();
        let (top, bottom) = entries
            .iter()
            .map(|e| e.range())
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (c, d)| {
                (a.min(c), b.max(d))
            });
        // Unter einer Tabulatur steht der Rhythmus, eine zweite Stimme darüber.
        let strings = entries[0].rule.tab.is_some();
        let up = if let Some(up) = entries.iter().find_map(|e| e.stem) {
            up
        } else if strings {
            shared && entries[0].voice.is_multiple_of(2)
        } else if shared {
            entries[0].voice.is_multiple_of(2)
        } else if let Some(cross) = entries[0].cross {
            bottom + top > f64::from(cross.down) / 500.
        } else {
            bottom + top > 0.
        };
        // Steht die Gruppe auf zwei Zeilen, liegt der Balken dazwischen.
        let lowest = entries.iter().map(|e| e.drop()).fold(f64::MIN, f64::max);
        let mixed = entries.iter().any(|e| e.drop() < lowest);
        let up = up || mixed;
        let away = if up { -1. } else { 1. };
        let most = entries.iter().map(|e| e.beams()).max().unwrap_or(0);
        let fan = if entries.len() > 1 { entries[0].fan } else { 0 };
        let deep = if fan == 0 { most } else { most.max(3) };
        // Nur eine Gruppe ganz aus Stichnoten trägt kleine Balken.
        let size = if entries.iter().all(|e| e.small) {
            CUE
        } else {
            1.
        };
        let (thick, apart) = (BEAM * size, 0.75 * size);
        let mut stems = Vec::new();
        let mut extents = Vec::new();
        for note in notes {
            let e = &note.entry;
            let (a, b) = e.range();
            let up = if mixed { e.drop() == lowest } else { up };
            if note.far.is_none() {
                let known = self.known();
                self.heads(note, up, notes.len() == 1 && e.beams() > 0, many);
                self.sink(known, e);
            }
            extents.push(Extent {
                top: a - 0.5,
                bottom: b + 0.5,
                up: Some(up),
                stem: None,
            });
            if matches!(e.base, 0 | 1) || e.bare {
                continue;
            }
            let side = match (e.base, up) {
                // Der Hals einer Longa steht immer rechts.
                (2, _) => e.broad() - STEM / 2.,
                _ if e.mensural() => 0.64 * e.size(),
                (_, true) => (1.18 + e.wider()) * e.size() - STEM / 2.,
                (_, false) => STEM / 2.,
            };
            let x = self.place(note) + side;
            // Ab dem dritten Balken wächst der Hals mit.
            let deep = if fan == 0 { e.beams() } else { deep };
            // Wie weit der äußere Kopf schon über die Mitte hinausreicht.
            let far = if up { e.drop() - a } else { b - e.drop() };
            let length = match strings || e.pair > 0 || e.strokes > 0 {
                true => 3.5,
                false => stem_length(far, e.beams() > 0, notes.len() > 1),
            };
            let length = (length + LEVEL * deep.saturating_sub(2) as f64) * e.size();
            let length = (length + f64::from(e.longer) / 2.).max(1.);
            let y = match (up, e.longer) {
                (true, 0) if !e.small => (a - length).min(e.drop()),
                (false, 0) if !e.small => (b + length).max(e.drop()),
                (true, _) => a - length,
                (false, _) => b + length,
            };
            // Kreuze berührt der Hals nur an ihrer Spitze.
            let own = if up { e.heads.last() } else { e.heads.first() };
            let gap = own.map_or(0., |h| {
                let size = if e.is_little(h.0) { CUE } else { 1. };
                e.face(h.0).gap(up) * size
            });
            if e.rule.tab.is_some() {
                // Außerhalb der Saiten stehen alle Hälse gleich hoch. Eine
                // Halbe hat einen kurzen.
                let foot = STRING_GAP + e.rule.reach().1;
                let long = if e.base == -1 { 1.4 } else { length - 0.6 };
                // Am Schrägstrich setzt der Hals selbst an.
                let slash = own.is_some_and(|h| e.face(h.0) == Face::Slash);
                let (side, from) = match slash {
                    true => (side, away * gap.abs()),
                    false => (0.59, away * foot),
                };
                stems.push((self.place(note) + side, from, away * (foot + long)));
                continue;
            }
            stems.push((x, if up { b - gap } else { a + gap }, y));
        }
        match *stems.as_slice() {
            [(x1, _, a), .., (x2, _, b)] => {
                let free = !mixed && !strings && fan == 0 && entries[0].pair == 0;
                let free = free && entries[0].tilt.is_none();
                let mut slope = match entries[0].tilt {
                    Some(tilt) => f64::from(-tilt) / 2. / (x2 - x1),
                    None if mixed || strings || free => 0.,
                    None => ((b - a) / (x2 - x1)).clamp(-0.25, 0.25),
                };
                let stack = apart * deep.saturating_sub(1) as f64;
                let mut base = if mixed {
                    // Gleich weit von den nächsten Köpfen beider Zeilen.
                    let near = |low: bool| {
                        let own = stems.iter().zip(&entries);
                        own.filter(move |p| (p.1.drop() == lowest) == low)
                            .map(move |p| p.0.1 - slope * (p.0.0 - x1))
                    };
                    let upper = near(false).fold(f64::MIN, f64::max);
                    let lower = near(true).fold(f64::MAX, f64::min);
                    (upper + lower - stack) / 2.
                } else {
                    let all = stems.iter();
                    let all = all.map(|&(x, _, target)| target - slope * (x - x1));
                    // Die Neigung von Hand gilt ab dem kürzesten Hals.
                    let first = if entries[0].tilt.is_some() {
                        None
                    } else {
                        Some(a)
                    };
                    let most = if up { f64::min } else { f64::max };
                    first.into_iter().chain(all).reduce(most).unwrap_or(a)
                };
                if free {
                    let need = |rise: f64| {
                        let all = stems.iter();
                        let all = all.map(|&(x, _, y)| y - rise * (x - x1) / (x2 - x1));
                        all.reduce(if up { f64::min } else { f64::max })
                            .unwrap_or(a)
                    };
                    let rise = slant(&entries, up, x2 - x1);
                    let (y, rise) = settle_beam(rise, need, entries[0].drop(), up);
                    base = y;
                    slope = rise / (x2 - x1);
                }
                let at = |x: f64| base + slope * (x - x1);
                for ((&(x, y, _), extent), note) in stems.iter().zip(&mut extents).zip(notes) {
                    let rises = !mixed || note.entry.drop() == lowest;
                    let end = at(x) + if rises { 0. } else { stack };
                    if note.far.is_none() {
                        self.line(x, y, x, end, STEM);
                    }
                    extent.stem = Some((x, end));
                    if up && rises {
                        extent.top = end - 0.25;
                    } else {
                        extent.bottom = end + 0.25;
                    }
                }
                if notes[0].far.is_some() {
                    // Der vorige Takt zeichnet den gemeinsamen Balken.
                    return extents;
                }
                if entries[0].pair > 0 {
                    // Die Balken eines Wechseltremolos stehen frei zwischen den Hälsen.
                    let inset = 0.6_f64.min((x2 - x1) / 4.);
                    for level in 0..entries[0].pair {
                        let shift = -away * (0.75 * f64::from(level) + 0.5);
                        let (a, b) = (x1 + inset, x2 - inset);
                        self.line(a, at(a) + shift, b, at(b) + shift, thick);
                    }
                    return extents;
                }
                self.line(x1 - STEM / 2., at(x1), x2 + STEM / 2., at(x2), thick);
                if fan != 0 {
                    for level in 1..deep {
                        let wide = -away * apart * level as f64;
                        let (from, to) = if fan > 0 { (0., wide) } else { (wide, 0.) };
                        self.line(
                            x1 - STEM / 2.,
                            at(x1) + from,
                            x2 + STEM / 2.,
                            at(x2) + to,
                            thick,
                        );
                    }
                    return extents;
                }
                for level in 2..=most {
                    let shift = -away * apart * (level - 1) as f64;
                    let mut i = 0;
                    while i < entries.len() {
                        if entries[i].beams() < level {
                            i += 1;
                            continue;
                        }
                        let from = i;
                        i += 1;
                        while i < entries.len()
                            && entries[i].beams() >= level
                            && entries[i].beam != Beam::Inner
                            && (entries[i].start == entries[i - 1].end()
                                || notes[i].far.is_some() != notes[i - 1].far.is_some())
                        {
                            i += 1;
                        }
                        let (mut left, mut right) = (stems[from].0, stems[i - 1].0);
                        if i - from == 1 {
                            // Ein Teilbalken zeigt zu seiner Zählzeit.
                            let e = entries[from];
                            let late = !e.start.is_multiple_of(2 * e.ticks.max(1));
                            if from > 0 && (late || i == entries.len()) {
                                left = right - 1.1 * size;
                            } else {
                                right = left + 1.1 * size;
                            }
                        }
                        self.line(
                            left - STEM / 2.,
                            at(left) + shift,
                            right + STEM / 2.,
                            at(right) + shift,
                            thick,
                        );
                    }
                }
            }
            [(x, y, end)] => {
                self.line(x, y, x, end, STEM);
                extents[0].stem = Some((x, end));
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
                    let flag = char::from_u32(code).unwrap_or(' ');
                    self.sized(flag, x - STEM / 2., end, entries[0].small);
                }
            }
            _ if entries[0].pair > 0 && notes.len() == 2 => {
                // Ganze haben keinen Hals, ihre Balken liegen zwischen den Köpfen.
                let from = self.x(entries[0].start) + notes[0].dx + 2.2;
                let to = self.x(entries[1].start) + notes[1].dx - notes[1].front - 0.5;
                let middle = |e: &Entry| (e.range().0 + e.range().1) / 2.;
                let (a, b) = (middle(entries[0]), middle(entries[1]));
                let half = 0.375 * f64::from(entries[0].pair - 1);
                for level in 0..entries[0].pair {
                    let shift = 0.75 * f64::from(level) - half;
                    self.line(from, a + shift, to.max(from + 0.8), b + shift, BEAM);
                }
            }
            _ => {}
        }
        extents
    }
    /// Number on the stem side, with a bracket unless one beam spans all.
    /// `lift` keeps clear of an inner tuplet above and below. Returns the side.
    fn tuplet(
        &mut self,
        notes: &[Note],
        extents: &[Extent],
        beamed: bool,
        look: Inner,
        lift: [f64; 2],
    ) -> bool {
        let ups = extents.iter().filter(|e| e.up == Some(true)).count();
        let downs = extents.iter().filter(|e| e.up == Some(false)).count();
        let own = ups >= downs;
        let above = look.side.unwrap_or(own);
        let start = self.x(notes[0].entry.start) - 0.1;
        let end = self.x(notes[notes.len() - 1].entry.start) + 1.3;
        let middle = (start + end) / 2.;
        let edge = if above {
            extents.iter().map(|e| e.top).fold(-2., f64::min) - 0.9 - lift[0]
        } else {
            extents.iter().map(|e| e.bottom).fold(2., f64::max) + 0.9 + lift[1]
        };
        // Eine Ziffer ist gut einen Linienabstand breit, der Doppelpunkt halb.
        let digits = |n: u8| n.to_string().into_bytes();
        let digit = |d: u8| char::from_u32(0xe880 + u32::from(d - b'0')).unwrap_or(' ');
        let mut label: Vec<(char, f64)> = Vec::new();
        let (count, normal) = look.share;
        if count > 0 {
            label.extend(digits(count).into_iter().map(|d| (digit(d), 1.1)));
            if normal > 0 {
                label.push(('\u{e88a}', 0.6));
                label.extend(digits(normal).into_iter().map(|d| (digit(d), 1.1)));
            }
        }
        let half = label.iter().map(|l| l.1).sum::<f64>() / 2.;
        let mut x = middle - half;
        for (glyph, width) in label {
            self.glyph(glyph, x, edge + 0.7);
            x += width;
        }
        // Gegenüber dem Balken zeigt nur eine Klammer, was zusammengehört.
        if (beamed && above == own) || look.open {
            return above;
        }
        let gap = if half > 0. { half + 0.4 } else { 0. };
        let hook = edge + if above { 0.7 } else { -0.7 };
        self.line(start, hook, start, edge, 0.12);
        self.line(start, edge, middle - gap, edge, 0.12);
        self.line(middle + gap, edge, end, edge, 0.12);
        self.line(end, edge, end, hook, 0.12);
        above
    }
}
/// Length of a stem whose outer head lies `far` beyond the middle line in
/// its direction. The further out it points, the shorter it gets.
fn stem_length(far: f64, short: bool, beamed: bool) -> f64 {
    if beamed {
        // Bis zur Mitte des Balkens.
        return if far > -1. { 2.75 } else { 3. };
    }
    let length = 3.5 - (0.5 * (far + 1.)).clamp(0., 1.);
    if short { length.max(3.25) } else { length }
}
/// How far a beam falls from its first to its last stem: a quarter space for
/// every step between both heads, and less the shorter it is.
fn slant(entries: &[&Entry], up: bool, width: f64) -> f64 {
    let outer = |e: &Entry| if up { e.range().0 } else { e.range().1 };
    let out = |e: &Entry| if up { -outer(e) } else { outer(e) };
    let (first, last) = (entries[0], entries[entries.len() - 1]);
    let inner = entries[1..entries.len() - 1].iter().map(|e| out(e));
    // Ragt innen ein Kopf weiter hinaus, liegt der Balken waagerecht.
    if inner.fold(f64::MIN, f64::max) > out(first).max(out(last)) {
        return 0.;
    }
    let most = [3., 5., 7.5, 10., 15., 20.];
    let most = (1 + most.iter().filter(|w| width >= **w).count()) as f64 / 4.;
    ((outer(last) - outer(first)) / 2.).clamp(-most, most)
}
/// Moves a beam outwards until both ends sit on, hang from or cross a line.
/// `need` names the height it needs at its first stem for a given fall.
/// Returns that height and the fall.
fn settle_beam(rise: f64, need: impl Fn(f64) -> f64, middle: f64, up: bool) -> (f64, f64) {
    let away = if up { -0.25 } else { 0.25 };
    let snapped = |rise: f64| {
        let y = need(rise) * 4.;
        // Rundungsreste schieben den Balken nicht weiter hinaus.
        let y = match up {
            true => (y + 1e-6).floor(),
            false => (y - 1e-6).ceil(),
        };
        y / 4.
    };
    let sits = |y: f64| {
        let y = y - middle;
        y.abs() >= 2. || (y - y.floor() - 0.5).abs() > 0.1
    };
    let flatter = rise - rise.signum() * rise.abs().min(0.25);
    let ways = [
        (rise, 0.),
        (rise, 1.),
        (flatter, 0.),
        (flatter, 1.),
        (rise, 2.),
    ];
    let ways = ways.map(|(rise, more)| (snapped(rise) + more * away, rise));
    let own = ways.iter().find(|w| sits(w.0) && sits(w.0 + w.1));
    *own.unwrap_or(&ways[0])
}
/// Reject invalid intervals before producing any graphics. Adjacent short
/// notes share a beam only when they belong to the same beat.
/// Distance of a stem from the outer string of a tablature.
const STRING_GAP: f64 = 0.9;
/// Height a whole rest hangs from, in spaces.
fn hang(rule: Rule) -> f64 {
    rule.y((-2).max(rule.first()))
}
/// Ledger lines for heads between two steps.
fn ledgers(rule: Rule, top: i8, bottom: i8) -> Vec<f64> {
    if rule.tab.is_some() {
        return Vec::new();
    }
    let above = (top..rule.first()).rev().skip(1).step_by(2);
    let below = (rule.last()..=bottom).skip(2).step_by(2);
    above.chain(below).map(|s| rule.y(s)).collect()
}
pub fn engrave(input: &[Entry]) -> Result<Plan, &'static str> {
    engrave_bar(input, &common(), 6)
}
/// `middle` is the diatonic height of the middle line, C4 being zero.
pub fn engrave_bar(input: &[Entry], bar: &Bar, middle: i8) -> Result<Plan, &'static str> {
    engrave_joined(input, bar, middle, [None, None])
}
/// The same with the bars before and behind, whose notes may share a beam.
fn engrave_joined(
    input: &[Entry],
    bar: &Bar,
    middle: i8,
    [prior, next]: [Option<Side<'_>>; 2],
) -> Result<Plan, &'static str> {
    if bar.block != 1 {
        // Das gemeinsame Zeichen steht am Anfang des Blocks.
        return Ok(Plan::default());
    }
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
    entries.sort_by_key(|e| (e.voice, e.start));
    let mut cursor = (0, 0);
    for e in &mut entries {
        e.rule = bar.rule;
        if cursor.0 != e.voice {
            cursor = (e.voice, 0);
        }
        let written = Entry::plain(0, e.base, e.dotted, vec![]).ticks >> u8::from(e.doubled);
        if e.start < cursor.1
            || e.voice > 3
            || !(-6..=2).contains(&e.base)
            || e.dotted > 2
            || e.base - (e.dotted as i8) < -6
            || e.ticks == 0
            || (e.tuplet == 0 && !e.over && e.ticks * bar.share.1 != written * bar.share.0)
            || e.start
                .checked_add(e.ticks)
                .is_none_or(|end| end > bar.ticks)
        {
            return Err("Ungültige Taktbelegung");
        }
        e.signs.sort_unstable();
        e.signs.dedup();
        e.heads.sort_unstable();
        // Mehrere Saiten dürfen denselben Ton greifen.
        if e.heads.iter().any(|(_, a)| !(-2..=2).contains(a)) {
            return Err("Ungültiger Akkord");
        }
        cursor.1 = e.end();
    }
    let mut plan = Plan {
        columns: bar
            .columns
            .iter()
            .map(|&(tick, x)| (tick, (x - bar.origin) / SPACE))
            .collect(),
        rule: bar.rule,
        ..Default::default()
    };
    let center = (bar.right - bar.tail - bar.origin - MARGIN) / (2. * SPACE) - 0.58;
    if entries.is_empty() && (bar.blank || bar.rule.tab == Some(false)) {
        plan.strings(bar);
        return Ok(plan);
    }
    if entries.is_empty() {
        // Auch die Pause eines leeren Takts lässt sich anklicken.
        plan.traces.push((0, 0, WHOLE_EVENT, 0, plan.glyphs.len()));
        plan.glyph('\u{e4e3}', center, hang(bar.rule));
        plan.strings(bar);
        return Ok(plan);
    }
    let voices = arrange(&entries, bar, middle)?;
    let many = entries.iter().any(|e| e.voice > 0);
    let neighbour = |side: Option<Side<'_>>| -> Result<Vec<Vec<Note>>, &'static str> {
        let Some(side) = side else {
            return Ok(Vec::new());
        };
        let mut own = side.entries.to_vec();
        for entry in &mut own {
            entry.rule = side.bar.rule;
            entry.heads.sort_unstable();
        }
        let mut voices = arrange(&own, side.bar, side.middle)?;
        for note in voices.iter_mut().flatten() {
            note.far = Some((side.bar.x(note.entry.start) - bar.origin) / SPACE);
        }
        Ok(voices)
    };
    let (prior_bar, next_bar) = (prior.map(|s| s.bar), next.map(|s| s.bar));
    let mut prior = neighbour(prior.filter(|_| reaches_back(&entries)))?;
    let mut next = neighbour(next.filter(|n| reaches_back(n.entries)))?;
    let several = |side: &[Vec<Note>]| side.iter().flatten().any(|n| n.entry.voice > 0);
    let shared = [several(&prior), several(&next)];
    let mut of = |voice: u8, behind: bool| -> Vec<Note> {
        let side = if behind { &mut next } else { &mut prior };
        let own = side.iter().position(|v| v[0].entry.voice == voice);
        own.map_or(Vec::new(), |i| side.swap_remove(i))
    };
    fn only(notes: &[Note]) -> Vec<&Entry> {
        notes.iter().map(|n| &n.entry).collect()
    }
    for notes in &voices {
        if notes[0].full && bar.rule.tab == Some(false) {
            continue;
        }
        if notes[0].full {
            plan.glyph('\u{e4e3}', center, notes[0].rest_y + hang(bar.rule));
            plan.trace(&notes[0].entry, WHOLE_EVENT, 0, 1);
            continue;
        }
        let voice = notes[0].entry.voice;
        let (mut before, mut after) = (Vec::new(), of(voice, true));
        if notes[0].entry.beam == Beam::Join && notes[0].entry.beamable() {
            before = of(voice, false);
            let from = tail(&only(&before), prior_bar.unwrap_or(bar));
            before.drain(..from.unwrap_or(before.len()));
        }
        let joins = after
            .first()
            .is_some_and(|n| n.entry.beam == Beam::Join && n.entry.beamable());
        if joins && tail(&only(notes), bar).is_some() {
            let all: Vec<_> = after.iter().map(|n| &n.entry).collect();
            let end = beam_end(&all, 0, next_bar.unwrap_or(bar));
            after.truncate(end);
        } else {
            after.clear();
        }
        plan.voice(notes, bar, many, ([&before, &after], shared));
    }
    plan.strings(bar);
    Ok(plan)
}
impl Plan {
    /// Lines of a tablature, open around its numbers.
    fn strings(&mut self, bar: &Bar) {
        if bar.rule.tab.is_none() {
            return;
        }
        let (left, right) = (bar.left - bar.origin, bar.right - bar.origin);
        for y in bar.rule.heights() {
            let own = self.numbers.iter().filter(|n| (n.2 - y).abs() < 0.1);
            let mut holes: Vec<_> = own
                .map(|n| {
                    let half = 0.32 + 0.53 * n.0.chars().count() as f64;
                    (n.1 - half, n.1 + half)
                })
                .collect();
            holes.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut from = left / SPACE;
            for (start, end) in holes {
                if start > from {
                    self.line(from, y, start, y, 0.1);
                }
                from = from.max(end);
            }
            self.line(from, y, right / SPACE, y, 0.1);
        }
    }
    fn voice(
        &mut self,
        notes: &[Note],
        bar: &Bar,
        many: bool,
        (sides, shared): ([&[Note]; 2], [bool; 2]),
    ) {
        let entries: Vec<_> = notes.iter().map(|n| &n.entry).collect();
        let mut extents: Vec<Extent> = Vec::with_capacity(notes.len());
        let mut beams = BTreeSet::new();
        let mut i = 0;
        while i < notes.len() {
            let e = &notes[i].entry;
            if e.heads.is_empty() {
                self.rest(&notes[i]);
                extents.push(Extent {
                    top: notes[i].rest_y - 1.5,
                    bottom: notes[i].rest_y + 1.5,
                    up: many.then_some(e.voice.is_multiple_of(2)),
                    stem: None,
                });
                i += 1;
                continue;
            }
            let mut next = beam_end(&entries, i, bar);
            if e.pair > 0 && notes.get(i + 1).is_some_and(|n| !n.entry.heads.is_empty()) {
                next = i + 2;
            }
            let known = self.known();
            let (traced, signed) = (self.traces.len(), self.signs.len());
            let bowed = self.bows.len();
            let all = &notes[i..next];
            let before = if i == 0 { sides[0] } else { &[] };
            let after = if next == notes.len() { sides[1] } else { &[] };
            let members = before.iter().chain(all).chain(after);
            let members: Vec<_> = members.filter(|n| !n.entry.heads.is_empty()).collect();
            let shared = many || shared[0] && !before.is_empty() || shared[1] && !after.is_empty();
            let between = members.iter().any(|n| n.entry.cross.is_some());
            let own = self.group(&members, (many, shared));
            let own = members.iter().zip(own).filter(|m| m.0.far.is_none());
            let mut own = own.map(|m| m.1);
            let mut group = Vec::with_capacity(all.len());
            for note in all {
                let extent = if note.entry.heads.is_empty() {
                    self.rest(note);
                    None
                } else {
                    own.next()
                };
                group.push(extent.unwrap_or(Extent {
                    top: note.rest_y - 1.5,
                    bottom: note.rest_y + 1.5,
                    up: many.then_some(note.entry.voice.is_multiple_of(2)),
                    stem: None,
                }));
            }
            for (note, extent) in all.iter().zip(&mut group) {
                let e = &note.entry;
                if e.heads.is_empty() {
                    continue;
                }
                sign::draw(self, e, note.dx, extent, many);
                grace::draw(self, note, many);
                self.spans.push(Span {
                    start: e.start,
                    voice: e.voice,
                    x: self.x(e.start) + note.dx,
                    left: self.x(e.start) - note.front,
                    right: self.x(e.start)
                        + note.dx
                        + 1.2
                        + 0.6 * f64::from(e.dotted)
                        + displaced(e),
                    heads: e.range(),
                    top: extent.top,
                    bottom: extent.bottom,
                    up: extent.up,
                    between,
                });
            }
            for (note, extent) in all.iter().zip(&group) {
                if !note.entry.hidden && !note.entry.heads.is_empty() {
                    let known = self.known();
                    self.ties(note, bar, extent.up == Some(true), many);
                    self.sink(known, &note.entry);
                }
            }
            extents.append(&mut group);
            if notes[i].entry.carried {
                self.traces.truncate(traced);
                self.signs.truncate(signed);
                self.glyphs.truncate(known.0);
                self.lines.truncate(known.1);
                self.tinted.truncate(known.2);
                self.curves.truncate(known.3);
                self.bows.truncate(bowed);
            } else if notes[i].entry.hidden {
                self.traces.truncate(traced);
                self.signs.truncate(signed);
                self.ghost.glyphs.extend(self.glyphs.drain(known.0..));
                self.ghost.lines.extend(self.lines.drain(known.1..));
                let tinted = self.tinted.drain(known.2..);
                self.ghost
                    .glyphs
                    .extend(tinted.map(|t| Glyph(t.0, t.1, t.2, t.4)));
            }
            beams.insert((i, next));
            i = next;
        }
        let mut i = 0;
        while i < notes.len() {
            let mut next = i + 1;
            if notes[i].entry.tuplet > 0 {
                while notes
                    .get(next)
                    .is_some_and(|n| n.entry.tuplet == notes[i].entry.tuplet)
                {
                    next += 1;
                }
                let beamed = next - i > 1 && beams.contains(&(i, next));
                // Innere Gruppen stehen näher an den Noten.
                let mut lift = [0.; 2];
                let mut from = i;
                while from < next {
                    let own = notes[from].entry.inner;
                    let same = |n: &Note| n.entry.inner.map(|t| t.tuplet) == own.map(|t| t.tuplet);
                    let more = notes[from..next].iter().take_while(|n| same(n)).count();
                    let to = from + more;
                    if let Some(own) = own {
                        let beamed = more > 1 && beams.contains(&(from, to));
                        let above =
                            self.tuplet(&notes[from..to], &extents[from..to], beamed, own, [0.; 2]);
                        lift[usize::from(!above)] = 1.9;
                    }
                    from = to;
                }
                let own = &notes[i].entry;
                let look = Inner {
                    tuplet: own.tuplet,
                    share: own.share,
                    open: own.open,
                    side: own.side,
                };
                self.tuplet(&notes[i..next], &extents[i..next], beamed, look, lift);
            }
            i = next;
        }
    }
}

struct Cached {
    events: Vec<Entry>,
    plan: Plan,
    bar: Bar,
    middle: i8,
    /// Neighbours as they were, only kept where a beam may cross.
    sides: [Option<(Vec<Entry>, Bar, i8)>; 2],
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
        self.update_joined(events, bar, middle, [None, None])
    }
    /// The same with the neighbours in the same system.
    pub fn update_joined(
        &mut self,
        events: &[Entry],
        bar: &Bar,
        middle: i8,
        sides: [Option<Side<'_>>; 2],
    ) -> Result<&Plan, &'static str> {
        let sides = [
            sides[0].filter(|_| reaches_back(events)),
            sides[1].filter(|s| reaches_back(s.entries)),
        ];
        let same = |old: &Option<(Vec<Entry>, Bar, i8)>, new: &Option<Side<'_>>| match (old, new) {
            (None, None) => true,
            (Some(old), Some(new)) => {
                old.0 == new.entries && old.1 == *new.bar && old.2 == new.middle
            }
            _ => false,
        };
        if self.0.as_ref().is_none_or(|c| {
            c.events != events
                || c.bar != *bar
                || c.middle != middle
                || !c.sides.iter().zip(&sides).all(|(old, new)| same(old, new))
        }) {
            self.0 = Some(Cached {
                events: events.to_vec(),
                plan: engrave_joined(events, bar, middle, sides)?,
                bar: bar.clone(),
                middle,
                sides: sides.map(|s| s.map(|s| (s.entries.to_vec(), s.bar.clone(), s.middle))),
                fresh: true,
            });
        }
        Ok(&self.0.as_ref().expect("populated above").plan)
    }
    /// Reports the plan as changed once more, for a reader that starts over.
    pub fn refresh(&mut self) {
        if let Some(cached) = &mut self.0 {
            cached.fresh = true;
        }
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
    const E: u32 = EIGHTH;
    fn eighth(start: u32, step: i8) -> Entry {
        Entry::plain(start * E, -3, 0, vec![(step, 0)])
    }
    /// Hälse außerhalb der Zeile werden kürzer, mit Fähnchen weniger.
    #[test]
    fn stems_shorten_outside_the_staff() {
        let single = [-2., -1., 0., 1., 2.].map(|far| stem_length(far, false, false));
        assert_eq!(single, [3.5, 3.5, 3., 2.5, 2.5]);
        assert_eq!(stem_length(2., true, false), 3.25);
        assert_eq!(
            [-2., 0.].map(|far| stem_length(far, false, true)),
            [3., 2.75]
        );
    }
    /// Ein Balken fällt mit der Musik und endet nie mitten in einem
    /// Zwischenraum, sonst bliebe dort ein schmaler weißer Streifen.
    #[test]
    fn beams_follow_the_notes_and_sit_on_the_lines() {
        for first in -5_i8..=5 {
            for last in -5_i8..=5 {
                let plan = engrave(&[eighth(0, 3 + first), eighth(1, 3 + last)]).unwrap();
                let beam = plan.lines.iter().find(|l| l.4 == 0.5).unwrap();
                let fall = beam.3 - beam.1;
                // Größere Schritte stehen weiter unten.
                let way = f64::from(last - first);
                let flat = fall.abs() <= way.abs() / 4. + 1e-3;
                assert!(fall * way >= 0. && flat, "{first} {last}: {fall}");
                for y in [beam.1, beam.3] {
                    let part = y - y.floor();
                    let free = y.abs() >= 2. || (part - 0.5).abs() > 0.1;
                    assert!(free, "{first} {last}: {y}");
                }
            }
        }
    }
    /// Der Balken einer Mehrtaktpause füllt den Takt bis kurz vor beide Striche.
    #[test]
    fn a_gathered_rest_fills_its_bar() {
        let mut bars: Vec<_> = (0..3)
            .map(|i| Bar {
                start: WHOLE as usize * i,
                ..common()
            })
            .collect();
        bars[1].block = 2;
        bars[2].block = 0;
        space_systems(&mut bars);
        let (count, from, to) = bars[1].gathered.unwrap();
        assert_eq!(count, 2);
        assert!((from - bars[1].left - MARGIN).abs() < 1e-6);
        let wall = bars[1].right.max(bars[2].right);
        assert!(
            to > from + 6. * SPACE && to <= wall - MARGIN + 1e-6,
            "{to} {wall}"
        );
    }
    /// Ein Vorzeichen hält Abstand zur Hilfslinie der Note davor.
    #[test]
    fn accidentals_stay_clear_of_ledger_lines() {
        let least = |step: i8| {
            let notes = vec![eighth(0, step), Entry::plain(E, -3, 0, vec![(3, 1)])];
            demand(&common(), &[(6, &[notes])], 0, (0.1, 1.)).gaps[0].1
        };
        assert!(least(14) > least(5) + 0.3 * SPACE);
    }
    /// Gleiche Töne stehen in eigenen Spalten, Vorzeichen und Punkt nur einmal.
    #[test]
    fn equal_heads_stand_side_by_side() {
        let of = |heads: &[(i8, i8)]| {
            let plan = engrave(&[Entry::plain(0, -1, 1, heads.to_vec())]).unwrap();
            let find = |c: char| -> Vec<f64> {
                let all = plan.glyphs.iter().filter(|g| g.0 == c);
                all.map(|g| g.1).collect()
            };
            let mut heads = find('\u{e0a3}');
            heads.sort_by(f64::total_cmp);
            (heads, find('\u{e262}').len(), find('\u{e1e7}'))
        };
        let (one, _, dot) = of(&[(3, 1)]);
        for count in 2..=4 {
            let (heads, signs, dots) = of(&vec![(3, 1); count]);
            let apart = heads.windows(2).map(|w| w[1] - w[0]);
            assert_eq!((heads.len(), signs, dots.len()), (count, 1, 1));
            assert!(
                apart.clone().all(|d| (1.05..1.21).contains(&d)),
                "{heads:?}"
            );
            assert!((heads[0] - one[0]).abs() < 0.01);
            assert!(dots[0] > heads[count - 1] + 1.2 && dots[0] > dot[0]);
        }
        // Eine Sekunde neben einem Einklang findet eine dritte Spalte.
        assert_eq!(of(&[(3, 0), (3, 0), (4, 0)]).0.len(), 3);
        assert_eq!(
            columns(&Entry::plain(0, -1, 0, vec![(3, 0), (3, 0), (4, 0)])),
            2
        );
        assert_eq!(
            columns(&Entry::plain(0, -1, 0, vec![(2, 0), (3, 0), (4, 0)])),
            1
        );
        // Der nächste Einsatz rückt so weit ab, dass nichts kollidiert.
        let chord = |start| Entry::plain(start, -4, 0, vec![(3, 0); 4]);
        let all: Vec<_> = (0..16).map(|i| chord(i * E / 2)).collect();
        let mut bars = vec![Bar::new(0, vec![2 * E; 4], 4, 4).unwrap()];
        layout_systems(&mut bars, &[(6, &[all])], [160., 160.]);
        assert!((bars[0].x(E / 2) - bars[0].x(0)) / SPACE > 4. * 1.06);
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
                .update_bar(&input[..(b.ticks / E) as usize], b, 6)
                .unwrap();
            let beams: Vec<_> = plan.lines.iter().filter(|l| l.4 == 0.5).collect();
            assert_eq!(beams.len(), b.groups.len());
            for (beam, g) in beams.iter().zip(&b.groups) {
                assert!(
                    ((beam.2 - beam.0 - STEM) * SPACE / step(b) - f64::from(*g / E - 1)).abs()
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
        assert!(engrave(&[Entry::plain(u32::MAX - WHOLE, -3, 0, vec![(1, 0)])]).is_err());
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
                        let mut bar = Bar::new(WHOLE as usize * i, vec![2 * E; 4], 4, 4).unwrap();
                        bar.fifths = if i % 2 == 0 { from } else { to };
                        bar
                    })
                    .collect();
                space_systems(&mut bars);
                for row in bars.chunk_by(|a, b| a.row == b.row) {
                    assert!((row[row.len() - 1].right - 1040.).abs() < 0.001);
                    for (i, bar) in row.iter().enumerate() {
                        assert!(step(bar) >= 8., "{from} {to}: {}", step(bar));
                        let width = bar.signature_width();
                        let end = bar.key_x + width;
                        assert!(
                            width == 0. || end <= bar.origin - MARGIN + 0.1,
                            "{from} {to} {i}"
                        );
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
        let note = |start: u32, sign| Entry::plain(start * E, -3, 0, vec![(3, sign)]);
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
        let plan = engrave(&[0, 1, 2, 3].map(|t| note(t * E / 2, -4, 0))).unwrap();
        let bars = beams(&plan);
        assert_eq!(bars.len(), 2);
        assert_eq!(bars[0], bars[1]);
        // Punktierte Achtel und Sechzehntel: Stummel zeigt zurück.
        let plan = engrave(&[note(0, -3, 1), note(3 * E / 2, -4, 0)]).unwrap();
        let bars = beams(&plan);
        assert!(bars[1].0 > bars[0].0 && (bars[1].1 - bars[0].1).abs() < 0.001);
        // Umgekehrt zeigt er nach vorn.
        let plan = engrave(&[note(0, -4, 0), note(E / 2, -3, 1)]).unwrap();
        let bars = beams(&plan);
        assert!((bars[1].0 - bars[0].0).abs() < 0.001 && bars[1].1 < bars[0].1);
        // Einzeln trägt jeder Wert sein Fähnchen, der Rest wird Pause.
        for (base, flag, rest) in [
            (-4, '\u{e242}', '\u{e4e7}'),
            (-5, '\u{e244}', '\u{e4e8}'),
            (-6, '\u{e246}', '\u{e4e9}'),
        ] {
            let plan = engrave(&[note(0, base, 0)]).unwrap();
            assert_eq!((count(&plan, flag), count(&plan, rest)), (1, 1));
            assert_eq!(count(&plan, '\u{e4e4}'), 1);
        }
        assert!(engrave(&[note(0, -6, 1)]).is_err());
    }
    #[test]
    fn dense_bars_widen_and_break_systems_earlier() {
        let bar = |i: usize| Bar::new(WHOLE as usize * i, vec![2 * E; 4], 4, 4).unwrap();
        let mut bars: Vec<_> = (0..12).map(bar).collect();
        let mut notes = vec![Vec::new(); 12];
        space_systems(&mut bars);
        assert_eq!(bars.iter().map(|b| b.row).max(), Some(1));
        // Eine einzelne Sechzehntel verändert den Umbruch noch nicht.
        notes[5] = vec![Entry::plain(E / 2, -4, 0, vec![(3, 1)])];
        layout_systems(&mut bars, &[(6, &notes)], [0.; 2]);
        assert_eq!(bars.iter().map(|b| b.row).max(), Some(1));
        // Dichte Takte: kein Zusammenstoß, jeder Takt in genau einem System.
        for base in [-4, -5, -6] {
            let size = WHOLE >> i8::abs(base);
            for list in &mut notes[4..8] {
                *list = (0..WHOLE / size)
                    .map(|i| {
                        Entry::plain(
                            i * size,
                            base,
                            0,
                            vec![(3, if base == -6 { 0 } else { i as i8 % 2 })],
                        )
                    })
                    .collect();
            }
            layout_systems(&mut bars, &[(6, &notes), (-6, &[])], [0.; 2]);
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
                assert!(b.columns.last().unwrap().1 <= b.right + 1e-6, "{base} {i}");
                engrave_bar(&notes[i], b, 6).unwrap();
            }
        }
    }
    #[test]
    fn ties_reach_the_next_bar_and_hide_repeated_signs() {
        let mut bars = [common(), common()];
        bars[1].start = WHOLE as usize;
        space_systems(&mut bars);
        let mut first = Entry::plain(6 * E, -2, 0, vec![(3, 1)]);
        first.ties = vec![3];
        let mut second = Entry::plain(0, -2, 0, vec![(3, 1)]);
        second.held = vec![3];
        let plan = engrave_bar(&[first], &bars[0], 6).unwrap();
        assert_eq!((plan.curves.len(), count(&plan, '\u{e262}')), (1, 1));
        let reach = bars[0].origin + plan.curves[0].1 * SPACE;
        // Er reicht bis über die Mitte des nächsten Kopfs.
        let middle = bars[1].origin + 0.55 * SPACE;
        assert!((reach - middle).abs() < 0.02 * SPACE, "{reach} {middle}");
        // Hals nach oben, Bogen nach unten.
        assert!(plan.curves[0].3 > 0.);
        let again = Entry::plain(2 * E, -2, 0, vec![(3, 1)]);
        let plan = engrave_bar(&[second.clone(), again], &bars[1], 6).unwrap();
        assert_eq!((plan.curves.len(), count(&plan, '\u{e262}')), (0, 1));
        // Am Systemanfang bleibt ein offenes Ende sichtbar.
        bars[1].first = true;
        let plan = engrave_bar(&[second], &bars[1], 6).unwrap();
        assert_eq!(plan.curves.len(), 1);
    }
    #[test]
    fn triplets_show_a_number_and_a_bracket_when_needed() {
        let part = |i: u32, base: i8, heads: Vec<(i8, i8)>| Entry {
            start: i * 2 * E / 3,
            ticks: 2 * E / 3,
            share: (3, 0),
            base,
            heads,
            tuplet: 1,
            ..Default::default()
        };
        let notes = [0, 1, 2].map(|i| part(i, -3, vec![(3, 0)]));
        let plan = engrave(&notes).unwrap();
        assert_eq!((beams(&plan).len(), count(&plan, '\u{e883}')), (1, 1));
        let thin = |plan: &Plan| {
            plan.lines
                .iter()
                .filter(|l| [STEM, 0.12].map(snap).contains(&l.4))
                .count()
        };
        assert_eq!(thin(&plan), 3);
        let mixed = [notes[0].clone(), part(1, -3, vec![]), notes[2].clone()];
        let plan = engrave(&mixed).unwrap();
        // Zwei Hälse und vier Klammerlinien.
        assert_eq!((beams(&plan).len(), thin(&plan)), (0, 6));
        assert_eq!(count(&plan, '\u{e4e6}'), 1);
        assert_eq!(count(&plan, '\u{e4e5}') + 2 * count(&plan, '\u{e4e4}'), 3);
    }
    /// Fünf Achtel auf einer Halben hängen an einem Balken.
    #[test]
    fn a_tuplet_across_beats_keeps_one_beam() {
        let notes: Vec<_> = (0..5)
            .map(|i| Entry {
                start: i * 4 * E / 5,
                ticks: 4 * E / 5,
                share: (5, 0),
                tuplet: 1,
                ..Entry::plain(0, -3, 0, vec![(3, 0)])
            })
            .collect();
        assert_eq!(beams(&engrave(&notes).unwrap()).len(), 1);
    }
    /// MS-107: Zahl, Verhältnis oder nichts, die Klammer lässt sich verstecken.
    #[test]
    fn tuplets_show_their_ratio_or_nothing() {
        let bar = |share: (u8, u8), open: bool| {
            let notes: Vec<_> = (0..7)
                .map(|i| Entry {
                    start: i * 2 * E / 7,
                    ticks: 2 * E / 7,
                    share,
                    open,
                    tuplet: 1,
                    ..Entry::plain(0, -4, 0, vec![(3, 0)])
                })
                .collect();
            let mut mixed = notes.clone();
            mixed[2].heads.clear();
            (engrave(&notes).unwrap(), engrave(&mixed).unwrap())
        };
        let digits = |plan: &Plan| {
            let own = plan.glyphs.iter().map(|g| g.0);
            own.filter(|g| ('\u{e880}'..='\u{e88a}').contains(g))
                .collect::<String>()
        };
        let thin = |plan: &Plan| plan.lines.iter().filter(|l| l.4 == snap(0.12)).count();
        let (even, broken) = bar((7, 0), false);
        assert_eq!(
            (digits(&even).as_str(), beams(&even).len()),
            ("\u{e887}", 2)
        );
        let (_, ratio) = bar((7, 4), false);
        assert_eq!(digits(&ratio), "\u{e887}\u{e88a}\u{e884}");
        assert_eq!(thin(&ratio), thin(&broken));
        let (_, bare) = bar((7, 0), true);
        assert_eq!(thin(&bare) + 4, thin(&broken));
        assert_eq!(digits(&bar((0, 0), false).1), "");
    }

    fn voiced(start: u32, base: i8, voice: u8, heads: &[(i8, i8)]) -> Entry {
        let entry = Entry::plain(start * E, base, 0, heads.to_vec());
        Entry { voice, ..entry }
    }
    fn at(plan: &Plan, glyph: char) -> Vec<(f64, f64)> {
        let found = plan.glyphs.iter().filter(|g| g.0 == glyph);
        found.map(|g| (g.1, g.2)).collect()
    }
    #[test]
    fn stems_part_and_silent_voices_rest() {
        let bar = common();
        let plan = engrave(&[voiced(0, -2, 0, &[(4, 0)]), voiced(0, -2, 1, &[(6, 0)])]).unwrap();
        let stems: Vec<_> = plan.lines.iter().filter(|l| l.4 < 0.13).collect();
        // Beide Köpfe liegen unter der Mitte, dennoch zeigt Stimme 2 abwärts.
        assert!(stems[0].3 < stems[0].1 && stems[1].3 > stems[1].1);
        // Die restlichen Pausen beider Stimmen stehen nur einmal da.
        assert_eq!(
            at(&plan, '\u{e4e5}'),
            [(snap((bar.x(2 * E) - 190.) / SPACE), 0.)]
        );
        assert_eq!(at(&plan, '\u{e4e4}').len(), 1);
        // Schweigt Stimme 1 ganz, steht ihre Taktpause über der Zeile.
        let plan = engrave(&[voiced(0, 0, 1, &[(6, 0)])]).unwrap();
        assert_eq!(at(&plan, '\u{e4e3}')[0].1, -3.);
        // Eine Pause weicht hohen Tönen der anderen Stimme aus.
        let plan = engrave(&[voiced(4, -1, 0, &[(0, 0)]), voiced(0, 0, 1, &[(-4, 0)])]).unwrap();
        assert_eq!(at(&plan, '\u{e4e4}')[0].1, -4.);
    }
    #[test]
    fn heads_of_two_voices_share_or_shift() {
        let x = |a: Entry, b: Entry, glyph| {
            let plan = engrave(&[a, b]).unwrap();
            at(&plan, glyph).iter().map(|g| g.0).collect::<Vec<_>>()
        };
        let black = '\u{e0a4}';
        let q = |voice, step| voiced(0, -2, voice, &[(step, 0)]);
        // Einklang gleicher Werte teilt sich den Kopf, auch mit Achteln.
        assert_eq!(x(q(0, 2), q(1, 2), black), [0., 0.]);
        assert_eq!(x(voiced(0, -3, 0, &[(2, 0)]), q(1, 2), black), [0., 0.]);
        // Sekunde, Stimmkreuzung und andere Kopfform weichen nach rechts aus.
        assert_eq!(x(q(0, 2), q(1, 3), black), [0., snap(SHIFT)]);
        assert_eq!(x(q(0, 6), q(1, 2), black), [0., snap(SHIFT)]);
        assert_eq!(
            x(q(0, 2), voiced(0, -1, 1, &[(2, 0)]), '\u{e0a3}'),
            [snap(SHIFT)]
        );
        assert_eq!(x(q(0, 2), q(1, 4), black), [0., 0.]);
        assert_eq!(x(q(0, 0), q(2, 4), black), [0., snap(SHIFT)]);
    }
    /// NT03: F und Fis zugleich, danach wieder F.
    #[test]
    fn clashing_accidentals_print_together_and_again() {
        let plan = engrave(&[
            voiced(0, -2, 0, &[(3, 1)]),
            voiced(0, -2, 1, &[(3, 0)]),
            voiced(2, -2, 0, &[(3, 0)]),
        ])
        .unwrap();
        assert_eq!(at(&plan, '\u{e262}').len(), 1);
        assert_eq!(at(&plan, '\u{e261}').len(), 2);
        let first = [at(&plan, '\u{e262}')[0].0, at(&plan, '\u{e261}')[0].0];
        assert!((first[0] - first[1]).abs() >= 1.25);
        // Ein gemeinsames Kreuz beider Stimmen steht nur einmal da.
        let both = [voiced(0, -2, 0, &[(3, 1)]), voiced(0, -2, 1, &[(3, 1)])];
        assert_eq!(at(&engrave(&both).unwrap(), '\u{e262}').len(), 1);
    }
    #[test]
    fn stacked_accidentals_stay_clear_of_the_barline() {
        let mut bars: Vec<_> = (0..4)
            .map(|i| Bar {
                start: WHOLE as usize * i,
                ..common()
            })
            .collect();
        let quiet: Vec<Vec<Entry>> = (0..4).map(|_| vec![voiced(0, -2, 0, &[(3, 0)])]).collect();
        layout_systems(&mut bars, &[(6, &quiet)], [0.; 2]);
        let even = bars.clone();
        let mut chords = quiet.clone();
        chords[1] = vec![voiced(0, -2, 0, &[(1, 1), (3, 1), (5, 1)])];
        layout_systems(&mut bars, &[(6, &chords)], [0.; 2]);
        let plan = engrave_bar(&chords[1], &bars[1], 6).unwrap();
        let first = plan.glyphs.iter().map(|g| g.1).fold(0., f64::min);
        assert!(bars[1].origin + first * SPACE > bars[1].left + 4.);
        // Ein einzelnes Vorzeichen braucht viel weniger Platz als drei.
        let width = |bars: &[Bar]| bars[1].right - bars[1].left;
        let stacked = width(&bars);
        chords[1] = vec![voiced(0, -2, 0, &[(3, 1)])];
        layout_systems(&mut bars, &[(6, &chords)], [0.; 2]);
        assert!(width(&bars) - width(&even) < 0.5 * (stacked - width(&even)));
        // Enge Achtel mit zwei Vorzeichen rücken auseinander.
        chords[1] = (0..8)
            .map(|i| {
                voiced(
                    i,
                    -3,
                    0,
                    &[(1, i8::from(i % 2 == 0)), (3, i8::from(i % 2 == 0))],
                )
            })
            .collect();
        layout_systems(&mut bars, &[(6, &chords)], [0.; 2]);
        let gap = bars[1].columns[2].1 - bars[1].columns[1].1;
        assert!(gap >= SIGNED + 2.5 * SPACE - 1e-6, "{gap}");
    }
    /// Zwei enge Akkorde aus Sechzehntel, Fähnchen, Haltebogen und Punkt.
    #[test]
    fn close_chords_leave_their_neighbours_alone() {
        for low in [2, -6] {
            // Beide Halsrichtungen, jeder Akkord enthält eine Sekunde.
            let heads = |by: i8| vec![(low + by, 0), (low + by + 1, 0), (low + by + 4, 0)];
            let mut notes = vec![
                Entry::plain(3 * E / 2, -4, 0, heads(0)),
                Entry::plain(2 * E, -2, 0, heads(0)),
                Entry::plain(4 * E, -4, 0, heads(0)),
                Entry::plain(4 * E + E / 2, -4, 0, heads(1)),
                Entry::plain(5 * E, -4, 0, heads(0)),
                Entry::plain(5 * E + E / 2, -4, 0, heads(1)),
            ];
            notes[0].ties = heads(0).iter().map(|h| h.0).collect();
            notes[1].held = notes[0].ties.clone();
            let mut bars: Vec<_> = (0..4)
                .map(|i| Bar::new(WHOLE as usize * i, vec![2 * E; 4], 4, 4).unwrap())
                .collect();
            let list = vec![notes.clone(); 4];
            layout_systems(&mut bars, &[(6, &list)], [0.; 2]);
            let plan = engrave_bar(&notes, &bars[1], 6).unwrap();
            let edges = |start: u32| {
                let own = plan.traces.iter().filter(|t| t.0 == start && t.3 == 0);
                let own = own.filter(|t| (low..low + 6).contains(&t.2));
                let places: Vec<_> = own.map(|t| plan.glyphs[t.4].1).collect();
                let left = places.iter().copied().fold(f64::MAX, f64::min);
                (left, places.iter().copied().fold(f64::MIN, f64::max) + 1.18)
            };
            for pair in notes.windows(2) {
                let (one, two) = (edges(pair[0].start), edges(pair[1].start));
                let free = two.0 - one.1;
                assert!(free > 0.25, "{low}: {one:?} {two:?}");
            }
            // Der Bogen hat Platz zwischen den Köpfen.
            assert!(edges(2 * E).0 - edges(3 * E / 2).1 > 0.7);
        }
    }
}
