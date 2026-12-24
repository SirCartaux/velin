//! Swing nach W03: verschiebt nur die Mitte zweier gleich langer, ungeteilter
//! Achtel oder Sechzehntel. Anfang und Ende des Paars bleiben fest.
use crate::{Result, Timing, realize::Piece};
use velin_model::{Event, Score, TickGrid};

/// Verhältnis des ersten Werts und Länge eines Werts in Schritten.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    pub ratio: f64,
    pub unit: usize,
}
/// Liest „swing 8 60“, „swing 16 2/3“ oder „gerade“. Anderes ist kein Swing.
#[must_use]
pub fn parse(text: &str) -> Option<Option<Swing>> {
    if text == "gerade" {
        return Some(None);
    }
    let mut words = text.strip_prefix("swing ")?.split(' ');
    let unit = match words.next()? {
        "8" => TickGrid::EIGHTH,
        "16" => TickGrid::EIGHTH / 2,
        _ => return None,
    };
    let ratio = match words.next()? {
        "2/3" => 2. / 3.,
        percent => f64::from(percent.parse::<u8>().ok()?) / 100.,
    };
    let valid = (0.5..=0.8).contains(&ratio) && words.next().is_none();
    valid.then_some(Some(Swing { ratio, unit }))
}

pub(crate) fn apply(
    piece: &mut Piece<'_>,
    score: &Score,
    grid: &TickGrid<'_>,
    timing: &Timing,
    changes: &mut [(usize, Option<Swing>)],
) -> Result<()> {
    if changes.is_empty() {
        return Ok(());
    }
    changes.sort_by_key(|c| c.0);
    for (bar, measure) in score.measures.iter().enumerate() {
        let start = grid.bounds()[bar];
        let beats = TickGrid::beats(measure.nominal())?;
        for line in score.staves() {
            for voice in &line.measures[bar].voices.voices {
                for pair in voice.windows(2) {
                    let offset = TickGrid::ticks(pair[0].offset)?;
                    let at = start + offset;
                    let state = changes.partition_point(|c| c.0 <= at);
                    let Some(swing) = state.checked_sub(1).and_then(|i| changes[i].1) else {
                        continue;
                    };
                    let unit = swing.unit;
                    let plain = |e: &Event| -> Result<bool> {
                        Ok(e.tuplet_ids.is_empty() && grid.duration(e)? == unit)
                    };
                    let next = TickGrid::ticks(pair[1].offset)?;
                    if !(plain(&pair[0])? && plain(&pair[1])? && next == offset + unit) {
                        continue;
                    }
                    // Das Paar liegt ganz in einer geraden Zählzeit.
                    let mut begin = 0;
                    let inside = beats.iter().any(|beat| {
                        let own = offset >= begin && offset + 2 * unit <= begin + beat;
                        let fits = own
                            && beat.is_multiple_of(2 * unit)
                            && (offset - begin).is_multiple_of(2 * unit);
                        begin += beat;
                        fits
                    });
                    if inside && timing.steady(at, at + 2 * unit) {
                        piece.swing(pair[0].id(), pair[1].id(), swing);
                    }
                }
            }
        }
    }
    Ok(())
}
