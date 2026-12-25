//! Shared integer time grid of the piano editor, layout and playback.
//! One whole note has 20160 ticks: 64ths, dotted 32nds and divisions by 3, 5,
//! 7 and 9 are exact.
use crate::*;
use std::collections::HashMap;
use velin_time::Rational64;

type Result<T> = std::result::Result<T, &'static str>;

/// Cumulative tick boundaries for a score, including its exclusive end.
pub struct TickGrid<'a> {
    score: &'a Score,
    bounds: Vec<usize>,
    ratios: HashMap<ObjectId, TupletRatio>,
    /// Staves with their own meter by staff and measure.
    shares: HashMap<(ObjectId, ObjectId), (usize, usize)>,
}
impl<'a> TickGrid<'a> {
    /// Ticks in a whole note.
    pub const WHOLE: usize = 20_160;
    /// Ticks in an eighth note.
    pub const EIGHTH: usize = Self::WHOLE / 8;
    /// Longest supported measure, twelve eighths.
    pub const MAX_BAR: usize = 4 * Self::WHOLE;
    /// Exponent of the longest value, a longa.
    pub const LONGEST: i8 = 2;
    /// Shortest supported note value as a power of two, a 64th.
    pub const SHORTEST: i8 = -6;

    /// Reject measures that cannot be represented on this editor grid.
    pub fn new(score: &'a Score) -> Result<Self> {
        let mut bounds = vec![0usize];
        for m in &score.measures {
            let count = Self::ticks(m.effective_duration())?;
            if !(1..=Self::MAX_BAR).contains(&count) {
                return Err("Die Klavieransicht unterstützt Taktlängen bis vier Ganze.");
            }
            let last = bounds.last().copied().unwrap_or(0);
            bounds.push(last.checked_add(count).ok_or("Zeitüberlauf")?);
        }
        let ratios = score.tuplets.iter().map(|t| (t.id(), t.ratio)).collect();
        let mut shares = HashMap::new();
        for staff in score.staves() {
            for (own, measure) in staff.measures.iter().zip(&score.measures) {
                if own.local.is_none() {
                    continue;
                }
                let share = own.share(measure.nominal()).map_err(|_| "Zeitüberlauf")?;
                let part = |n: i64| usize::try_from(n).map_err(|_| "Zeitüberlauf");
                let share = (part(share.numerator())?, part(share.denominator())?);
                shares.insert((staff.id(), own.measure_id), share);
            }
        }
        Ok(Self {
            score,
            bounds,
            ratios,
            shares,
        })
    }
    /// How a written value sounds in this measure of a staff, as numerator and
    /// denominator. A staff with its own meter fills the common length.
    pub fn share(&self, staff: ObjectId, measure: ObjectId) -> (usize, usize) {
        self.shares
            .get(&(staff, measure))
            .copied()
            .unwrap_or((1, 1))
    }
    /// Sounding beats of a staff in one measure.
    pub fn beats_in(&self, staff: &Staff, bar: usize) -> Result<Vec<usize>> {
        let own = staff.measures.get(bar).ok_or("Takt außerhalb des Stücks")?;
        let Some(meter) = &own.local else {
            return Self::beats_of(self.score, bar);
        };
        let (over, under) = self.share(staff.id(), own.measure_id);
        let beats = Self::beats(meter)?.into_iter().map(|b| b * over / under);
        Ok(beats.collect())
    }
    /// Exact number of ticks in a duration.
    pub fn ticks(time: Rational64) -> Result<usize> {
        let n = time
            .checked_mul(Rational64::new(Self::WHOLE as i64, 1).map_err(|_| "Raster")?)
            .map_err(|_| "Zeitüberlauf")?;
        if n.denominator() != 1 {
            return Err("Diese Zeit liegt außerhalb des Rasters der Klavieransicht.");
        }
        usize::try_from(n.numerator()).map_err(|_| "Negative Zeit")
    }
    /// Exact time of a number of ticks.
    pub fn time(ticks: usize) -> Result<Rational64> {
        Rational64::new(
            i64::try_from(ticks).map_err(|_| "Zeitüberlauf")?,
            Self::WHOLE as i64,
        )
        .map_err(|_| "Zeitüberlauf")
    }
    /// Most dots a value may carry.
    pub const DOTS: u8 = 2;
    /// Ticks of a value with up to two dots outside any tuplet.
    pub fn value(exponent: i8, dots: u8) -> Result<usize> {
        if !(Self::SHORTEST..=Self::LONGEST).contains(&exponent) {
            return Err("Dieser Notenwert wird in der Klavieransicht nicht unterstützt.");
        }
        let plain = match exponent {
            1.. => Self::WHOLE << exponent,
            _ => Self::WHOLE >> exponent.unsigned_abs(),
        };
        if dots > Self::DOTS {
            Err("Ein Wert trägt höchstens zwei Punkte.")
        } else if exponent - (dots as i8) < Self::SHORTEST {
            Err("Punkte unter einer Vierundsechzigstel gibt es nicht.")
        } else {
            Ok(2 * plain - (plain >> dots))
        }
    }
    /// Sounding length of an event, including its tuplets.
    pub fn duration(&self, event: &Event) -> Result<usize> {
        let mut ticks = Self::value(event.base_value.exponent(), event.dots.count())?;
        for id in &event.tuplet_ids {
            let ratio = self.ratios.get(id).ok_or("Die Teilung fehlt.")?;
            let scaled = ticks * usize::from(ratio.normal());
            let actual = usize::from(ratio.actual());
            if !scaled.is_multiple_of(actual) {
                return Err("Diese Teilung liegt außerhalb des Rasters der Klavieransicht.");
            }
            ticks = scaled / actual;
        }
        let (over, under) = self.share(event.staff_id, event.measure_id);
        let scaled = ticks * over;
        if !scaled.is_multiple_of(under) {
            return Err("Dieser Wert liegt außerhalb des Rasters der Klavieransicht.");
        }
        Ok(scaled / under)
    }
    /// Length of every counted beat. Eighths and shorter count in threes or
    /// pairs unless the meter names its groups.
    pub fn beats(meter: &TimeSignature) -> Result<Vec<usize>> {
        let groups = meter.groups();
        let mut beats = Vec::new();
        for group in groups {
            let unit = Self::WHOLE / usize::from(group.denominator()).max(1);
            let count = usize::from(group.count());
            if group.denominator() < 8 || count == 1 {
                beats.extend(vec![unit; count]);
            } else if groups.len() > 1 {
                beats.push(count * unit);
            } else if count.is_multiple_of(3) {
                beats.extend(vec![3 * unit; count / 3]);
            } else {
                beats.extend(vec![2 * unit; count / 2]);
                if count % 2 == 1 {
                    *beats.last_mut().ok_or("Ungültige Zählgruppen")? += unit;
                }
            }
        }
        Ok(beats)
    }
    /// Beats of one measure. A pickup keeps the last ones of its meter, and so
    /// does a short bar that completes the one before. Any other short bar
    /// keeps the first ones, a longer bar starts over.
    pub fn beats_of(score: &Score, bar: usize) -> Result<Vec<usize>> {
        let measure = score.measures.get(bar).ok_or("Takt außerhalb des Stücks")?;
        let mut beats = Self::beats(measure.nominal())?;
        let whole = beats.iter().sum::<usize>();
        let own = Self::ticks(measure.effective_duration())?;
        if own == whole {
            return Ok(beats);
        }
        if own > whole {
            let mut left = own - whole;
            for i in 0.. {
                if left == 0 {
                    break;
                }
                let next = beats[i].min(left);
                beats.push(next);
                left -= next;
            }
            return Ok(beats);
        }
        let completes = || -> Result<bool> {
            let Some(before) = bar.checked_sub(1).map(|b| &score.measures[b]) else {
                return Ok(false);
            };
            let sum = Self::ticks(before.effective_duration())? + own;
            Ok(before.nominal() == measure.nominal() && sum == whole)
        };
        if measure.is_pickup() || completes()? {
            cut_front(&mut beats, own);
        } else {
            beats.reverse();
            cut_front(&mut beats, own);
            beats.reverse();
        }
        Ok(beats)
    }
    /// Measure boundaries.
    pub fn bounds(&self) -> &[usize] {
        &self.bounds
    }
    /// Exclusive end of the score.
    pub fn end(&self) -> usize {
        self.bounds.last().copied().unwrap_or(0)
    }
    /// Resolve an onset, assigning a barline to the following measure.
    pub fn locate(&self, slot: usize) -> Result<(usize, Rational64)> {
        if slot >= self.end() {
            return Err("Position außerhalb des Stücks");
        }
        let bar = self.bounds.partition_point(|&b| b <= slot) - 1;
        Ok((bar, Self::time(slot - self.bounds[bar])?))
    }
    /// Convert a cursor or a line endpoint to a stable anchor.
    pub fn anchor(&self, slot: usize) -> Result<TimeAnchor> {
        if slot == self.end() {
            return Ok(TimeAnchor::score_end(self.score.id()));
        }
        let (bar, offset) = self.locate(slot)?;
        Ok(TimeAnchor::measure_offset(
            self.score.measures[bar].id(),
            offset,
        ))
    }
    /// Translate a stable anchor to its current grid position.
    pub fn position(&self, time: TimeAnchor) -> Result<usize> {
        if time == TimeAnchor::score_end(self.score.id()) {
            return Ok(self.end());
        }
        let bar = self
            .score
            .measure_index(time.measure_id().ok_or("Takt fehlt")?)
            .ok_or("Unbekannter Takt")?;
        let offset = Self::ticks(time.offset().ok_or("Zeitpunkt fehlt")?)?;
        if offset >= self.bounds[bar + 1] - self.bounds[bar] {
            return Err("Zeichen würde hinter dem letzten Einsatz des Takts liegen.");
        }
        Ok(self.bounds[bar] + offset)
    }
}
/// Drops groups from the front until `left` ticks remain.
fn cut_front(groups: &mut Vec<usize>, left: usize) {
    let mut drop = groups.iter().sum::<usize>().saturating_sub(left);
    while drop > 0 && !groups.is_empty() {
        if groups[0] > drop {
            groups[0] -= drop;
            return;
        }
        drop -= groups.remove(0);
    }
}
