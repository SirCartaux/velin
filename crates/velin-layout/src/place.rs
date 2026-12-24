//! Bögen und Beschriftungen über Taktgrenzen hinweg. Alles hier rechnet in
//! Seiteneinheiten, Höhen zählen ab der Mittellinie einer Zeile nach unten.
use super::{Bar, Plan, SPACE};

/// Fertig gesetzte Takte aller gezeigten Zeilen.
pub struct Sheet<'a> {
    bars: &'a [Bar],
    /// Je Zeile die Bilder ihrer Takte.
    plans: Vec<Vec<&'a Plan>>,
    placed: Vec<Placed>,
}
struct Placed {
    staff: usize,
    row: usize,
    above: bool,
    from: f64,
    to: f64,
    edge: f64,
}
/// Teilbogen in einem System: Anfang, Ende und Scheitelhöhe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arc {
    pub row: usize,
    pub from: (f64, f64),
    pub to: (f64, f64),
    /// Negativ nach oben.
    pub height: f64,
}
/// Einsatz als Bogenende.
#[derive(Clone, Copy)]
pub struct End {
    pub slot: usize,
    pub voice: u8,
}
const CLEAR: f64 = 0.35 * SPACE;

impl<'a> Sheet<'a> {
    #[must_use]
    pub fn new(bars: &'a [Bar], plans: Vec<Vec<&'a Plan>>) -> Self {
        Self {
            bars,
            plans,
            placed: Vec::new(),
        }
    }
    fn bar(&self, slot: usize) -> usize {
        let next = self.bars.partition_point(|b| b.start <= slot);
        next.saturating_sub(1)
    }
    /// System und waagerechte Lage eines Zeitpunkts.
    #[must_use]
    pub fn at(&self, slot: usize) -> (usize, f64) {
        let bar = &self.bars[self.bar(slot)];
        let tick = u16::try_from(slot - bar.start).unwrap_or(bar.ticks);
        (bar.row, bar.x(tick.min(bar.ticks)))
    }
    fn row(&self, row: usize) -> std::ops::Range<usize> {
        let start = self.bars.partition_point(|b| b.row < row);
        start..self.bars.partition_point(|b| b.row <= row)
    }
    /// Linker und rechter Rand der Musik eines Systems.
    #[must_use]
    pub fn edges(&self, row: usize) -> (f64, f64) {
        let bars = self.row(row);
        (self.bars[bars.start].origin, self.bars[bars.end - 1].right)
    }
    /// Lage und Ausdehnung der Einsätze eines Systems als x, oben, unten.
    fn spans(&self, staff: usize, row: usize) -> impl Iterator<Item = (f64, f64, f64)> + '_ {
        self.row(row).flat_map(move |i| {
            let origin = self.bars[i].origin;
            let plan = self.plans[staff][i];
            plan.spans.iter().map(move |s| {
                let x = origin + s.x * SPACE;
                (x, s.top * SPACE, s.bottom * SPACE)
            })
        })
    }
    /// Äußerste Kante von Noten und schon gesetzten Zeichen in einem Bereich.
    fn contour(&self, staff: usize, row: usize, (from, to): (f64, f64), above: bool) -> f64 {
        let head = 1.3 * SPACE;
        let notes = self
            .spans(staff, row)
            .filter(|s| s.0 < to && s.0 + head > from)
            .map(|s| if above { s.1 } else { s.2 });
        let signs = self.placed.iter().filter(|p| {
            (p.staff, p.row, p.above) == (staff, row, above) && p.from < to && p.to > from
        });
        let all = notes.chain(signs.map(|p| p.edge));
        if above {
            all.fold(-2. * SPACE, f64::min)
        } else {
            all.fold(2. * SPACE, f64::max)
        }
    }
    /// Grundlinie über oder unter allem, mindestens `least` von der Mitte.
    /// `ascent` und `descent` sind Höhe über und Tiefe unter der Grundlinie.
    #[must_use]
    pub fn free(
        &self,
        staff: usize,
        row: usize,
        range: (f64, f64),
        above: bool,
        (least, ascent, descent): (f64, f64, f64),
    ) -> f64 {
        let edge = self.contour(staff, row, range, above);
        if above {
            (edge - CLEAR - descent).min(-least)
        } else {
            (edge + CLEAR + ascent).max(least)
        }
    }
    /// Merkt eine Beschriftung vor, damit spätere ihr ausweichen.
    pub fn take(
        &mut self,
        staff: usize,
        row: usize,
        (from, to): (f64, f64),
        above: bool,
        edge: f64,
    ) {
        self.placed.push(Placed {
            staff,
            row,
            above,
            from,
            to,
            edge,
        });
    }

    /// Legatobogen zwischen zwei Einsätzen einer Zeile, je System ein Teil.
    pub fn slur(&mut self, staff: usize, first: End, last: End) -> Vec<Arc> {
        let find = |end: End| {
            let i = self.bar(end.slot);
            let bar = &self.bars[i];
            let tick = end.slot - bar.start;
            let spans = &self.plans[staff][i].spans;
            let many = spans.iter().any(|s| s.voice != spans[0].voice);
            let own = |s: &&super::Span| usize::from(s.start) == tick && s.voice == end.voice;
            let span = spans.iter().find(own)?;
            Some((bar.row, bar.origin + span.x * SPACE, *span, many))
        };
        let (Some(a), Some(b)) = (find(first), find(last)) else {
            return Vec::new();
        };
        // Stehen alle Hälse oben, liegt der Bogen darunter.
        let above = if a.3 || b.3 {
            first.voice.is_multiple_of(2)
        } else {
            let between = first.slot..=last.slot;
            let bars = self.bar(first.slot)..=self.bar(last.slot);
            !bars.into_iter().all(|i| {
                let start = self.bars[i].start;
                let spans = &self.plans[staff][i].spans;
                let inside = |s: &&super::Span| between.contains(&(start + usize::from(s.start)));
                spans.iter().filter(inside).all(|s| s.up == Some(true))
            })
        };
        let point = |(_, x, span, _): (usize, f64, super::Span, bool)| {
            let stem = span.up == Some(above);
            let shift = if stem && above { 0.95 } else { 0.55 };
            let edge = if above { span.top } else { span.bottom } * SPACE;
            (x + shift * SPACE, edge + if above { -CLEAR } else { CLEAR })
        };
        let (start, end) = (point(a), point(b));
        let mut arcs = Vec::new();
        for row in a.0..=b.0 {
            let (left, right) = self.edges(row);
            let from = if row == a.0 {
                start
            } else {
                (left - 12., end.1)
            };
            let to = if row == b.0 {
                end
            } else {
                (right - 4., from.1)
            };
            let to = (to.0.max(from.0 + SPACE), to.1);
            let width = to.0 - from.0;
            let mut height = (0.16 * width).clamp(SPACE, 3. * SPACE);
            for (x, top, bottom) in self.spans(staff, row) {
                let t = (x + 0.6 * SPACE - from.0) / width;
                if !(0.06..=0.94).contains(&t) {
                    continue;
                }
                let line = from.1 + (to.1 - from.1) * t;
                let need = if above { line - top } else { bottom - line } + 0.3 * SPACE;
                height = height.max(need / (4. * t * (1. - t)));
            }
            let height = height.min(6. * SPACE);
            let edge = if above {
                from.1.min(to.1) - height
            } else {
                from.1.max(to.1) + height
            };
            self.take(staff, row, (from.0, to.0), above, edge);
            arcs.push(Arc {
                row,
                from,
                to,
                height: if above { -height } else { height },
            });
        }
        arcs
    }
}
