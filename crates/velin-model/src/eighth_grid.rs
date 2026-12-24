//! Exact translation between editor positions and measure-relative time.
//! The document remains rational. No rounding of unsupported divisions.
use crate::{Score, TimeAnchor};
use velin_time::Rational64;

type Result<T> = std::result::Result<T, &'static str>;

/// Cumulative eighth-note boundaries for a score, including its exclusive end.
pub struct EighthGrid<'a> {
    score: &'a Score,
    bounds: Vec<usize>,
}
impl<'a> EighthGrid<'a> {
    /// Reject durations that cannot be represented on this editor grid.
    pub fn new(score: &'a Score) -> Result<Self> {
        let mut bounds = vec![0usize];
        for m in &score.measures {
            let count = Self::ticks(m.effective_duration())?;
            if !(1..=12).contains(&count) {
                return Err(
                    "Die Klavieransicht unterstützt Taktlängen von einem bis zwölf Achteln.",
                );
            }
            bounds.push(
                bounds
                    .last()
                    .copied()
                    .unwrap_or(0)
                    .checked_add(count)
                    .ok_or("Zeitüberlauf")?,
            );
        }
        Ok(Self { score, bounds })
    }
    /// Exact number of eighths in a duration.
    pub fn ticks(time: Rational64) -> Result<usize> {
        let n = time
            .checked_mul(Rational64::new(8, 1).map_err(|_| "Raster")?)
            .map_err(|_| "Zeitüberlauf")?;
        if n.denominator() != 1 {
            return Err("Zeit liegt außerhalb des Achtelrasters");
        }
        usize::try_from(n.numerator()).map_err(|_| "Negative Zeit")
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
        Ok((
            bar,
            Rational64::new((slot - self.bounds[bar]) as i64, 8).map_err(|_| "Zeitüberlauf")?,
        ))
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
