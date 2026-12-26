//! Bögen und Beschriftungen über Taktgrenzen hinweg. Alles hier rechnet in
//! Seiteneinheiten, Höhen zählen ab der Mittellinie einer Zeile nach unten.
use super::{Bar, MARGIN, Page, Plan, SPACE, Wrap};

/// Fertig gesetzte Takte aller gezeigten Zeilen.
pub struct Sheet<'a> {
    bars: &'a [Bar],
    /// Je Zeile die Bilder ihrer Takte.
    plans: Vec<Vec<&'a Plan>>,
    placed: Vec<Placed>,
    /// Je System die ausgeblendeten Zeilen, leer solange alle stehen.
    hidden: Vec<Vec<bool>>,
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
/// Seite eines Systems, Mittellinien seiner Zeilen auf ihr und die Nummern
/// der ausgeblendeten. Diese nennen die Mittellinie einer Nachbarzeile.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct System(pub usize, pub Vec<f64>, pub Vec<usize>);
impl serde::Serialize for System {
    /// Die dritte Angabe steht nur, wo wirklich Zeilen fehlen.
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        if self.2.is_empty() {
            (self.0, &self.1).serialize(to)
        } else {
            (self.0, &self.1, &self.2).serialize(to)
        }
    }
}
/// Höhe der ersten Mittellinie einer Seite.
pub const FIRST: f64 = 205.;
/// Üblicher Abstand zwischen zwei Systemen.
pub const BETWEEN: f64 = 117.;
/// So nah rücken zwei Mittellinien höchstens, wenn ein System die Seite füllt.
const TIGHT: f64 = 80.;

/// Raum der Rahmen über jedem System und unter dem letzten.
#[derive(Clone, Copy, Default)]
pub struct Frames<'a> {
    pub above: &'a [f64],
    pub tail: f64,
    /// Eigener Raum an einzelnen Zeilen.
    pub rooms: &'a [Room],
}
/// Eigener Raum an einer Zeile eines Systems, gemessen von ihrer äußeren
/// Linie bis zur nächsten der Nachbarzeile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub row: usize,
    pub staff: usize,
    /// Über der Zeile statt darunter.
    pub above: bool,
    /// Genau so viel, auch wenn sich Zeichen berühren. Sonst mindestens.
    pub exact: bool,
    pub size: f64,
}
/// Verteilt den freien Raum jeder Seite auf ihre Lücken, höchstens
/// `page.most` je Lücke. `depths` nennt, wie weit Zeichen unter ein System
/// hinausragen, `rigid` die Zeilen, über denen der Raum genau bleibt.
fn fill(systems: &mut [System], depths: &[f64], rigid: &[(usize, usize)], page: Page) {
    let mut from = 0;
    while from < systems.len() {
        let own = systems[from].0;
        let count = systems[from..].iter().take_while(|s| s.0 == own).count();
        // Ob über einer sichtbaren Zeile Platz wachsen darf.
        let grows = |row: usize, system: &System, staff: usize| {
            let first = (0..staff).all(|s| system.2.contains(&s));
            let inside = if first { row > from } else { page.spread > 1 };
            inside && !system.2.contains(&staff) && !rigid.contains(&(row, staff))
        };
        let rows = from..from + count;
        let gaps: usize = rows
            .clone()
            .map(|row| {
                let own = &systems[row];
                (0..own.1.len()).filter(|&s| grows(row, own, s)).count()
            })
            .sum();
        let last = systems[from + count - 1].1.iter().copied();
        let free = page.lowest - last.fold(0., f64::max) - depths[from + count - 1];
        // Von selbst füllen sich nur Seiten, die schon fast voll sind.
        let sparse = page.nearly && free > 0.3 * page.lowest;
        if gaps > 0 && free > 0. && !sparse {
            let step = (free / gaps as f64).min(page.most);
            let mut above = 0.;
            for row in rows {
                let old = systems[row].clone();
                let mut moved = Vec::with_capacity(old.1.len());
                for (staff, y) in old.1.iter().enumerate() {
                    if grows(row, &old, staff) {
                        above += step;
                    }
                    moved.push(y + above);
                }
                // Ausgeblendete Zeilen nennen weiter die Lage ihrer Nachbarin.
                for &staff in &old.2 {
                    let near = old.1.iter().enumerate();
                    let mut near = near.filter(|(s, y)| **y == old.1[staff] && !old.2.contains(s));
                    if let Some((host, _)) = near.next() {
                        moved[staff] = moved[host];
                    }
                }
                systems[row].1 = moved;
            }
        }
        from += count;
    }
}

/// Einsatz als Bogenende.
#[derive(Clone, Copy)]
pub struct End {
    pub slot: usize,
    pub voice: u8,
}
const CLEAR: f64 = 0.35 * SPACE;

/// Lage eines Akkords auf der Seite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Outline {
    pub row: usize,
    /// Linker Rand der Köpfe und davor der Vorzeichen.
    pub x: f64,
    pub left: f64,
    /// Rechter Rand mit versetzten Köpfen und Punkten.
    pub right: f64,
    /// Oberster und unterster Kopf.
    pub top: f64,
    pub bottom: f64,
}
/// Where a slur touches a note: beside the stem or centred on the head.
fn tip(x: f64, span: &super::Span, above: bool) -> (f64, f64) {
    let shift = if span.up == Some(above) && above {
        0.95
    } else {
        0.55
    };
    let edge = if above { span.top } else { span.bottom } * SPACE;
    let y = edge + if above { -CLEAR } else { CLEAR };
    (x + shift * SPACE, y)
}
impl<'a> Sheet<'a> {
    #[must_use]
    pub fn new(bars: &'a [Bar], plans: Vec<Vec<&'a Plan>>) -> Self {
        Self {
            bars,
            plans,
            placed: Vec::new(),
            hidden: Vec::new(),
        }
    }
    /// Blendet Zeilen in einzelnen Systemen aus. Mindestens eine bleibt.
    pub fn hide(&mut self, hidden: Vec<Vec<bool>>) {
        self.hidden = hidden;
    }
    fn is_hidden(&self, staff: usize, row: usize) -> bool {
        let own = self.hidden.get(row).and_then(|r| r.get(staff));
        own.copied().unwrap_or(false)
    }
    /// Zeile, an der die Zeichen einer ausgeblendeten stehen: die nächste
    /// sichtbare darüber, sonst die erste darunter.
    fn host(&self, staff: usize, row: usize) -> usize {
        let open = |s: &usize| !self.is_hidden(*s, row);
        let above = (0..=staff).rev().find(open);
        let below = || (staff..self.plans.len()).find(open);
        above.or_else(below).unwrap_or(staff)
    }
    fn bar(&self, slot: usize) -> usize {
        let next = self.bars.partition_point(|b| b.start <= slot);
        next.saturating_sub(1)
    }
    /// System und waagerechte Lage eines Zeitpunkts.
    #[must_use]
    pub fn at(&self, slot: usize) -> (usize, f64) {
        let bar = &self.bars[self.bar(slot)];
        let tick = u32::try_from(slot - bar.start).unwrap_or(bar.ticks);
        (bar.row, bar.x(tick.min(bar.ticks)))
    }
    /// Endet hier ein System?
    #[must_use]
    pub fn closes(&self, slot: usize) -> bool {
        let next = self.bars.iter().find(|b| b.start == slot);
        next.map_or_else(
            || {
                self.bars
                    .last()
                    .is_none_or(|b| slot > b.start + (b.ticks as usize) - 1)
            },
            |b| b.first,
        )
    }
    /// System und Taktstriche links und rechts eines Zeitpunkts.
    #[must_use]
    pub fn walls(&self, slot: usize) -> (usize, f64, f64) {
        let bar = &self.bars[self.bar(slot)];
        let left = if bar.first {
            bar.origin - MARGIN
        } else {
            bar.left
        };
        (bar.row, left, bar.right)
    }
    /// Beginn und erster Einsatz der Mehrtaktpause um diesen Zeitpunkt.
    #[must_use]
    pub fn gathered(&self, slot: usize) -> Option<(f64, usize)> {
        let bars = &self.bars[..=self.bar(slot)];
        let head = bars.iter().rev().find(|b| b.block > 0)?;
        head.gathered.map(|g| (g.1, head.start))
    }
    fn row(&self, row: usize) -> std::ops::Range<usize> {
        let start = self.bars.partition_point(|b| b.row < row);
        start..self.bars.partition_point(|b| b.row <= row)
    }
    /// Beginn eines Systems und des folgenden als Stellen im Stück.
    #[must_use]
    pub fn slots(&self, row: usize) -> (usize, usize) {
        let bars = self.row(row);
        let last = &self.bars[bars.end - 1];
        let end = last.start + (last.ticks as usize);
        (self.bars[bars.start].start, end)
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
            let notes = plan.spans.iter().filter(|s| !s.between);
            let notes = notes.map(|s| (s.x, s.top, s.bottom));
            let all = notes.chain(plan.around.iter().copied());
            all.map(move |s| (origin + s.0 * SPACE, s.1 * SPACE, s.2 * SPACE))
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
        let half = self.half(staff, row, above);
        if above {
            all.fold(-half, f64::min)
        } else {
            all.fold(half, f64::max)
        }
    }
    /// Abstand der äußersten Linie einer Zeile von ihrer Mitte.
    fn half(&self, staff: usize, row: usize, above: bool) -> f64 {
        let own = self.row(row).map(|i| {
            let (top, bottom) = self.plans[staff][i].rule.reach();
            if above { -top } else { bottom }
        });
        own.fold(0., f64::max) * SPACE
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
        let host = self.host(staff, row);
        let edge = self.contour(host, row, range, above);
        // Ein höheres System schiebt auch den üblichen Platz hinaus.
        let least = least + (self.half(host, row, above) - 2. * SPACE).max(0.);
        if above {
            (edge - CLEAR - descent).min(-least)
        } else {
            (edge + CLEAR + ascent).max(least)
        }
    }
    /// Umrisse einer Zeile als Beginn, Ende und Kante, samt Beschriftungen.
    fn outline(&self, staff: usize, row: usize, above: bool) -> Vec<(f64, f64, f64)> {
        let notes = self.spans(staff, row);
        let notes = notes.map(|s| {
            let edge = if above { s.1 } else { s.2 };
            (s.0 - 0.5 * SPACE, s.0 + 1.8 * SPACE, edge)
        });
        let half = self.half(staff, row, above);
        let own = |p: &&Placed| (p.staff, p.row, p.above) == (staff, row, above);
        let signs = self.placed.iter().filter(own);
        notes
            .chain(signs.map(|p| (p.from, p.to, p.edge)))
            .filter(|o| o.2.abs() > half)
            .chain((half > 2. * SPACE).then(|| {
                let (from, to) = self.edges(row);
                (from - 10. * SPACE, to, if above { -half } else { half })
            }))
            .collect()
    }
    /// Verteilt alle Systeme auf Seiten. Zeilen rücken nur auseinander, wo
    /// sich Umrisse sonst berührten. `base` nennt die üblichen Mittellinien
    /// ab der ersten Zeile, `most` die höchste Zahl von Systemen je Seite und
    /// `spacers` weiteren Raum über den Systemen, `frames` den ihrer Rahmen.
    /// Die zweite Angabe sagt, wie viel dem höchsten System auf seiner Seite
    /// fehlt. Unter null bleibt so viel übrig.
    #[must_use]
    pub fn stack(
        &self,
        base: &[f64],
        most: usize,
        page: Page,
        spacers: &[f64],
        frames: Frames<'_>,
    ) -> (Vec<System>, f64) {
        let lowest = page.lowest;
        // Kleinster Abstand zweier Zeilen, damit sich nichts berührt.
        let apart = |lower: &[(f64, f64, f64)], upper: &[(f64, f64, f64)]| {
            let staff = 2. * SPACE;
            let mut need = 0_f64;
            for a in lower {
                need = need.max(a.2 + staff);
                for b in upper.iter().filter(|b| a.0 < b.1 && b.0 < a.1) {
                    need = need.max(a.2 - b.2);
                }
            }
            for b in upper {
                need = need.max(staff - b.2);
            }
            (need + SPACE).ceil()
        };
        // Wunsch zwischen zwei Mittellinien: mindestens und genau.
        let wished = |upper: (usize, usize), lower: (usize, usize)| {
            let lines = self.half(upper.1, upper.0, false) + self.half(lower.1, lower.0, true);
            let (mut least, mut exact) = (0_f64, None::<f64>);
            for room in frames.rooms {
                let at = (room.row, room.staff);
                if at != if room.above { lower } else { upper } {
                    continue;
                }
                if room.exact {
                    exact = Some(room.size + lines);
                } else {
                    least = least.max(room.size + lines);
                }
            }
            (least, exact)
        };
        let mut rigid = Vec::new();
        let mut short = f64::MIN;
        let mut foot_before = 0;
        let count = base.len();
        let rows = self.bars.last().map_or(0, |b| b.row + 1);
        let mut systems: Vec<System> = Vec::with_capacity(rows);
        let mut below = Vec::new();
        let mut depths = Vec::with_capacity(rows);
        let (mut sheet, mut used) = (0, 0);
        for row in 0..rows {
            let tops: Vec<_> = (0..count).map(|s| self.outline(s, row, true)).collect();
            let bottoms: Vec<_> = (0..count).map(|s| self.outline(s, row, false)).collect();
            let shown: Vec<_> = (0..count).filter(|&s| !self.is_hidden(s, row)).collect();
            let (head, foot) = (shown[0], shown[shown.len() - 1]);
            // Je sichtbarer Zeile ihr Abstand zur vorigen und der kleinste.
            let mut gaps = Vec::with_capacity(shown.len());
            for pair in shown.windows(2) {
                let usual = base[pair[1]] - base[pair[1] - 1];
                let (least, exact) = wished((row, pair[0]), (row, pair[1]));
                rigid.extend(exact.map(|_| (row, pair[1])));
                gaps.push(match exact {
                    Some(exact) => (exact, exact),
                    None => {
                        let need = apart(&bottoms[pair[0]], &tops[pair[1]]).max(least);
                        (usual.max(need), need.max(TIGHT).min(usual.max(need)))
                    }
                });
            }
            let wish = self.bars.iter().find(|b| b.row == row).map(|b| b.wrap);
            let forced = !page.endless && wish == Some(Wrap::Page);
            let reach =
                |list: &[(f64, f64, f64)]| list.iter().map(|o| o.2.abs()).fold(0., f64::max);
            let above = (reach(&tops[head]) - 62.).max(0.).ceil();
            let tail = if row + 1 == rows { frames.tail } else { 0. };
            let extra = if tail > 0. {
                self.clear(row, false).1 + tail
            } else {
                (reach(&bottoms[foot]) - page.below - 6.).max(0.)
            };
            let frame = frames.above.get(row).copied().unwrap_or(0.);
            // Neben Kopf, Rahmen und ausladenden Zeichen bleibt so viel Platz.
            // Auch bei knappem Kopfraum ragt nichts über den Rand des Blatts.
            let edge = (reach(&tops[head]) + SPACE).max(3. * SPACE);
            let first = match systems.is_empty() {
                true => (FIRST + page.head).max(edge - above),
                false => page.top.max(edge - above),
            };
            let room = lowest - first - above - extra - frame.min(0.4 * lowest);
            let wide: f64 = gaps.iter().map(|g| g.0).sum();
            let narrow: f64 = gaps.iter().map(|g| g.1).sum();
            short = short.max(narrow - room);
            if wide > room {
                // Zuerst schwindet nur leerer Raum. Reicht das nicht, bleibt
                // das System trotzdem vollständig auf der Seite.
                let part = ((wide - room) / (wide - narrow).max(1e-9)).min(1.);
                let squeeze = (room / narrow.max(1e-9)).clamp(0.2, 1.);
                for (gap, least) in &mut gaps {
                    *gap = (*gap - (*gap - *least) * part) * squeeze;
                }
            }
            let mut lines = vec![0.; count];
            for (pair, (gap, _)) in shown.windows(2).zip(&gaps) {
                lines[pair[1]] = lines[pair[0]] + gap;
            }
            for staff in 0..count {
                lines[staff] = lines[self.host(staff, row)];
            }
            let height = lines[count - 1];
            let next = systems.last().map(|s| {
                let last = s.1[count - 1];
                let (least, exact) = wished((row - 1, foot_before), (row, head));
                if let Some(exact) = exact.filter(|_| frame == 0.) {
                    rigid.push((row, head));
                    return last + exact;
                }
                let extra = spacers.get(row).copied().unwrap_or(0.);
                let air = 1.5 * SPACE * page.between.min(1.);
                let usual = (BETWEEN * page.between).max(apart(&below, &tops[head]) + air);
                // Ein Rahmen steht frei zwischen beiden Systemen.
                let between = match frame > 0. {
                    true => self.clear(row - 1, false).1 + frame + self.clear(row, true).1,
                    false => 0.,
                };
                last + (usual.max(between).max(least) + extra).ceil()
            });
            let top = match next {
                Some(top) if !forced && used < most && top + height + extra <= lowest => top,
                None => first + above + frame,
                Some(_) => {
                    sheet += 1;
                    used = 0;
                    (page.top + (above - 60.).max(0.)).max(edge) + frame
                }
            };
            used += 1;
            let gone = (0..count).filter(|&s| self.is_hidden(s, row)).collect();
            let lines = lines.iter().map(|y| top + y).collect();
            systems.push(System(sheet, lines, gone));
            depths.push(extra);
            below.clone_from(&bottoms[foot]);
            foot_before = foot;
        }
        if page.spread > 0 && !page.endless {
            fill(&mut systems, &depths, &rigid, page);
        }
        (systems, short)
    }
    /// Äußerste sichtbare Zeile eines Systems und wie weit ihre Zeichen von
    /// der Mittellinie reichen, samt etwas Luft.
    pub fn clear(&self, row: usize, above: bool) -> (usize, f64) {
        let mut shown = (0..self.plans.len()).filter(|&s| !self.is_hidden(s, row));
        let staff = if above {
            shown.next()
        } else {
            shown.next_back()
        };
        let staff = staff.unwrap_or(0);
        let own = self.outline(staff, row, above);
        // Über der ersten Zeile steht noch die Taktzahl.
        let least = if above { 5. } else { 2. } * SPACE;
        let far = own.iter().map(|o| o.2.abs()).fold(least, f64::max);
        (staff, far + SPACE)
    }
    /// Hält den Platz über den Zahlen der Mehrtaktpausen frei.
    pub fn reserve_counts(&mut self) {
        for bar in self.bars {
            let Some((_, from, to)) = bar.gathered else {
                continue;
            };
            let middle = f64::midpoint(from, to);
            for staff in 0..self.plans.len() {
                let range = (middle - 2. * SPACE, middle + 2. * SPACE);
                self.take(staff, bar.row, range, true, -4.6 * SPACE);
            }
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
            staff: self.host(staff, row),
            row,
            above,
            from,
            to,
            edge,
        });
    }

    /// Mitte der Ganztaktpause, wenn sie allein im Takt steht.
    pub fn silence(&self, staff: usize, slot: usize) -> Option<f64> {
        let i = self.bar(slot);
        match self.plans[staff][i].glyphs[..] {
            [super::Glyph('\u{e4e3}', x, ..)] => Some(self.bars[i].origin + (x + 0.56) * SPACE),
            _ => None,
        }
    }
    /// Umriss eines Einsatzes in Einheiten der Seite, die Höhen der Köpfe
    /// zählen ab der Mittellinie.
    pub fn chord(&self, staff: usize, end: End) -> Option<Outline> {
        let i = self.bar(end.slot);
        let bar = &self.bars[i];
        let tick = end.slot - bar.start;
        let own = |s: &&super::Span| (s.start as usize) == tick && s.voice == end.voice;
        let span = self.plans[staff][i].spans.iter().find(own)?;
        Some(Outline {
            row: bar.row,
            x: bar.origin + span.x * SPACE,
            left: bar.origin + span.left * SPACE,
            right: bar.origin + span.right * SPACE,
            top: span.heads.0 * SPACE,
            bottom: span.heads.1 * SPACE,
        })
    }

    /// Legatobogen zwischen zwei Einsätzen, je System ein Teil. `over` nennt
    /// die Zeile des zweiten und wie viel tiefer sie liegt.
    pub fn slur(
        &mut self,
        staff: usize,
        first: End,
        last: End,
        over: Option<(usize, f64)>,
        side: Option<bool>,
    ) -> Vec<Arc> {
        let find = |staff: usize, end: End| {
            let i = self.bar(end.slot);
            let bar = &self.bars[i];
            let tick = end.slot - bar.start;
            let spans = &self.plans[staff][i].spans;
            let many = spans.iter().any(|s| s.voice != spans[0].voice);
            let own = |s: &&super::Span| (s.start as usize) == tick && s.voice == end.voice;
            let span = spans.iter().find(own)?;
            Some((bar.row, bar.origin + span.x * SPACE, *span, many))
        };
        let (Some(a), Some(b)) = (find(staff, first), find(over.map_or(staff, |o| o.0), last))
        else {
            return Vec::new();
        };
        // Stehen alle Hälse oben, liegt der Bogen darunter.
        let above = if let Some(side) = side {
            side
        } else if over.is_some() || a.3 || b.3 {
            first.voice.is_multiple_of(2)
        } else {
            let between = first.slot..=last.slot;
            let bars = self.bar(first.slot)..=self.bar(last.slot);
            !bars.into_iter().all(|i| {
                let start = self.bars[i].start;
                let spans = &self.plans[staff][i].spans;
                let inside = |s: &&super::Span| between.contains(&(start + (s.start as usize)));
                spans.iter().filter(inside).all(|s| s.up == Some(true))
            })
        };
        let (start, mut end) = (tip(a.1, &a.2, above), tip(b.1, &b.2, above));
        end.1 += over.map_or(0., |o| o.1);
        self.arch(staff, (a.0, start), (b.0, end), above)
    }
    /// Part of a slur from a note to the barline at `wall`.
    pub fn slur_out(
        &mut self,
        staff: usize,
        first: End,
        wall: usize,
        side: Option<bool>,
    ) -> Vec<Arc> {
        let Some((row, x, span)) = self.find(staff, first) else {
            return Vec::new();
        };
        let above = side.unwrap_or(span.up != Some(true));
        let start = tip(x, &span, above);
        let bar = &self.bars[self.bar(wall - 1)];
        let end = (bar.right - bar.tail() - 4., start.1);
        self.arch(staff, (row, start), (bar.row, end), above)
    }
    /// Part of a slur from the barline at `wall` to a note.
    pub fn slur_in(
        &mut self,
        staff: usize,
        wall: usize,
        last: End,
        side: Option<bool>,
    ) -> Vec<Arc> {
        let Some((row, x, span)) = self.find(staff, last) else {
            return Vec::new();
        };
        let above = side.unwrap_or(span.up != Some(true));
        let end = tip(x, &span, above);
        let bar = &self.bars[self.bar(wall)];
        let start = (bar.origin - MARGIN + 2., end.1);
        self.arch(staff, (bar.row, start), (row, end), above)
    }
    fn find(&self, staff: usize, end: End) -> Option<(usize, f64, super::Span)> {
        let i = self.bar(end.slot);
        let bar = &self.bars[i];
        let tick = end.slot - bar.start;
        let mut spans = self.plans[staff][i].spans.iter();
        let span = spans.find(|s| s.start as usize == tick && s.voice == end.voice)?;
        Some((bar.row, bar.origin + span.x * SPACE, *span))
    }
    /// One arc for every system between both ends, clear of what it spans.
    fn arch(
        &mut self,
        staff: usize,
        a: (usize, (f64, f64)),
        b: (usize, (f64, f64)),
        above: bool,
    ) -> Vec<Arc> {
        let (start, end) = (a.1, b.1);
        let mut arcs = Vec::new();
        for row in a.0..=b.0 {
            let (left, right) = self.edges(row);
            let from = if row == a.0 {
                start
            } else {
                (left - MARGIN, end.1)
            };
            let to = if row == b.0 {
                end
            } else {
                (right - 4., from.1)
            };
            let to = (to.0.max(from.0 + SPACE), to.1);
            let width = to.0 - from.0;
            let mut height = (0.16 * width).clamp(0.65 * SPACE, 3. * SPACE);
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
