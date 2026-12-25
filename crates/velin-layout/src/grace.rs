//! Vorschläge und Nachschläge: kleine Noten ohne eigene Zeit. Sie stehen in
//! 70 % Größe vor den Vorzeichen oder hinter dem Kopf ihrer Hauptnote.
use super::{Note, Plan};

/// Eine kleine Note oder ein kleiner Akkord.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Grace {
    /// Geschriebener Wert als Zweierpotenz.
    pub base: i8,
    /// Schrägstrich des kurzen Vorschlags.
    pub slash: bool,
    /// Abstand unter der Mittellinie und Vorzeichen.
    pub heads: Vec<(i8, i8)>,
}
/// Gesetzte kleine Note mit den Vorzeichen, die sie zeigt.
pub(super) struct Small {
    pub own: Grace,
    pub signs: Vec<(i8, i8)>,
}
const STEP: f64 = 1.35;
const SIGN: f64 = 0.85;

/// Breite einer Gruppe in sp.
pub(super) fn width(list: &[Small]) -> f64 {
    list.iter()
        .map(|s| STEP + SIGN * s.signs.len() as f64)
        .sum()
}
/// Platz links und rechts der Hauptnote in sp.
pub(super) fn space(note: &Note) -> (f64, f64) {
    let left = if note.before.is_empty() {
        0.
    } else {
        note.front + 0.6 + width(&note.before)
    };
    let right = if note.after.is_empty() {
        0.
    } else {
        width(&note.after) + 0.5 + 0.8 * f64::from(note.entry.dotted)
    };
    (left, right)
}

/// Setzt beide Gruppen einer Hauptnote.
pub(super) fn draw(plan: &mut Plan, note: &Note, many: bool) {
    let up = !many || note.entry.voice.is_multiple_of(2);
    let onset = plan.x(note.entry.start);
    if !note.before.is_empty() {
        let from = onset - space(note).0;
        let owner = (note.entry.start, note.entry.voice, 0);
        let places = group(plan, &note.before, from, up, owner);
        let edge = edge(plan.rule, &note.before, up);
        plan.curve(places[0] + 0.4, onset + note.dx + 0.15, edge, !up);
    }
    if !note.after.is_empty() {
        let from = onset + note.room + 1.6 + 0.8 * f64::from(note.entry.dotted);
        let owner = (note.entry.start, note.entry.voice, 1);
        let places = group(plan, &note.after, from, up, owner);
        let (top, bottom) = note.entry.range();
        let edge = edge(plan.rule, &note.after, up);
        let edge = if up {
            edge.max(bottom + 0.6)
        } else {
            edge.min(top - 0.6)
        };
        let last = places[places.len() - 1];
        plan.curve(onset + note.dx + 0.6, last + 0.4, edge, !up);
    }
}
/// Höhe des Bogens gegenüber den Hälsen.
fn edge(rule: super::Rule, list: &[Small], up: bool) -> f64 {
    let steps = list.iter().flat_map(|s| &s.own.heads);
    let steps = steps.map(|h| rule.y(h.0));
    if up {
        steps.fold(f64::NEG_INFINITY, f64::max) + 0.6
    } else {
        steps.fold(f64::INFINITY, f64::min) - 0.6
    }
}
fn flags(grace: &Grace) -> usize {
    usize::from((-2 - grace.base).max(0).unsigned_abs())
}
/// Zeichnet eine Gruppe ab `x` und nennt die Lage ihrer Köpfe.
fn group(plan: &mut Plan, list: &[Small], mut x: f64, up: bool, owner: (u32, u8, u8)) -> Vec<f64> {
    let side = if up { -1. } else { 1. };
    let rule = plan.rule;
    let beamed = list.len() > 1 && list.iter().all(|s| flags(&s.own) > 0);
    let far = |s: &Small| {
        let steps = s.own.heads.iter().map(|h| side * rule.y(h.0));
        side * steps.fold(f64::NEG_INFINITY, f64::max)
    };
    let common = list.iter().map(|s| side * far(s));
    let common = side * (common.fold(f64::NEG_INFINITY, f64::max) + 2.4);
    let mut places = Vec::with_capacity(list.len());
    let mut stems = Vec::with_capacity(list.len());
    for (number, small) in (0..).zip(list) {
        for (i, &(step, sign)) in small.signs.iter().enumerate() {
            let glyph = match sign {
                -1 => '\u{e260}',
                1 => '\u{e262}',
                -2 => '\u{e264}',
                2 => '\u{e263}',
                _ => '\u{e261}',
            };
            plan.small(glyph, x + SIGN * i as f64, rule.y(step));
        }
        x += SIGN * small.signs.len() as f64;
        let near = head(plan, &small.own, x, up, (owner, number));
        let tip = if beamed {
            common
        } else {
            far(small) + side * 2.4
        };
        let stem = x + if up { 0.78 } else { 0.05 };
        if small.own.base < 0 {
            plan.line(stem, near, stem, tip, 0.09);
        }
        let count = flags(&small.own);
        if !beamed && count > 0 {
            let code = 0xe240 + 2 * (count as u32 - 1) + u32::from(!up);
            plan.small(char::from_u32(code).unwrap_or(' '), stem - 0.045, tip);
        }
        let steps = small.own.heads.iter().map(|h| rule.y(h.0));
        let (top, bottom) = steps.fold((tip, tip), |(a, b), y| (a.min(y - 0.4), b.max(y + 0.4)));
        plan.around.push((x + 0.4, top, bottom));
        places.push(x);
        stems.push(stem);
        x += STEP;
    }
    if beamed {
        for level in 0..4 {
            let y = common - side * (0.175 + 0.55 * level as f64);
            let has = |i: usize| list.get(i).is_some_and(|s| flags(&s.own) > level);
            for i in 0..list.len() {
                if has(i) && has(i + 1) {
                    plan.line(stems[i], y, stems[i + 1], y, 0.35);
                } else if has(i) && (i == 0 || !has(i - 1)) {
                    let by = if i == 0 { 0.6 } else { -0.6 };
                    plan.line(stems[i], y, stems[i] + by, y, 0.35);
                }
            }
        }
    }
    if list[0].own.slash {
        let tip = if beamed {
            common
        } else {
            far(&list[0]) + side * 2.4
        };
        let low = tip - side * 1.65;
        plan.line(stems[0] - 0.6, low, stems[0] + 0.75, tip - side * 0.55, 0.1);
    }
    places
}
/// Köpfe mit Hilfslinien, zurück kommt der Ansatz des Halses.
fn head(
    plan: &mut Plan,
    own: &Grace,
    x: f64,
    up: bool,
    ((start, voice, side), number): ((u32, u8, u8), u8),
) -> f64 {
    let mut steps: Vec<_> = own.heads.iter().map(|h| h.0).collect();
    steps.sort_unstable();
    if up {
        steps.reverse();
    }
    let (mut prior, mut shifted) = (None::<i8>, false);
    for &step in &steps {
        shifted = !shifted && prior.is_some_and(|p| p.abs_diff(step) == 1);
        let by = match (shifted, up) {
            (false, _) => 0.,
            (true, true) => 0.74,
            (true, false) => -0.74,
        };
        let glyph = match own.base {
            0 => '\u{e0a2}',
            -1 => '\u{e0a3}',
            _ => '\u{e0a4}',
        };
        let y = plan.rule.y(step);
        plan.small(glyph, x + by, y);
        let place = plan.small.len() - 1;
        plan.tiny.push((start, voice, side, number, step, place));
        for level in super::ledgers(plan.rule, step, step) {
            plan.line(x - 0.27, level, x + 1.1, level, 0.12);
        }
        prior = Some(step);
    }
    plan.rule.y(steps[0]) + if up { -0.12 } else { 0.12 }
}

#[cfg(test)]
mod tests {
    use crate::{Entry, Grace, engrave, layout_systems};

    fn small(base: i8, slash: bool, heads: &[(i8, i8)]) -> Grace {
        Grace {
            base,
            slash,
            heads: heads.to_vec(),
        }
    }
    /// Ein kurzer Vorschlag steht vor der Hauptnote und nimmt ihr nichts.
    #[test]
    fn grace_notes_stand_beside_their_note() {
        let mut main = Entry::plain(crate::EIGHTH, -2, 0, vec![(0, 1)]);
        let plain = engrave(std::slice::from_ref(&main)).unwrap();
        main.before = vec![small(-3, true, &[(-1, 1)])];
        main.after = vec![small(-4, false, &[(1, 0)]), small(-4, false, &[(0, 1)])];
        let plan = engrave(std::slice::from_ref(&main)).unwrap();
        let count = |c| plan.small.iter().filter(|g| g.0 == c).count();
        assert_eq!((count('\u{e0a4}'), count('\u{e240}')), (3, 1));
        // Nur der Vorschlag zeigt ein Kreuz, der Nachschlag danach nichts.
        assert_eq!(count('\u{e262}'), 1);
        assert_eq!(plan.glyphs, plain.glyphs);
        let onset = |p: &crate::Plan| p.glyphs.iter().find(|g| g.0 == '\u{e0a4}').unwrap().1;
        let x = onset(&plan);
        let sharp = plan.glyphs.iter().find(|g| g.0 == '\u{e262}').unwrap().1;
        let heads: Vec<_> = plan.small.iter().filter(|g| g.0 == '\u{e0a4}').collect();
        assert!(heads[0].1 + 0.83 < sharp && heads[1].1 > x + 1.18);
        assert!(heads[2].1 > heads[1].1 + 1.);
        // Zwei Bögen verbinden beide Gruppen mit der Hauptnote.
        assert_eq!(plan.curves.len(), 2);
    }
    /// Der Takt wächst um den Platz der kleinen Noten.
    #[test]
    fn grace_notes_widen_their_column() {
        let bar = || crate::Bar::new(0, vec![2 * crate::EIGHTH; 4], 4, 4).unwrap();
        let width = |graces: usize| {
            let mut entries: Vec<_> = (0..16)
                .map(|i| Entry::plain(crate::EIGHTH / 2 * i, -4, 0, vec![(0, 0)]))
                .collect();
            entries[5].before = vec![small(-4, false, &[(1, 0)]); graces];
            let list = [entries];
            let mut bars = [bar()];
            layout_systems(&mut bars, &[(6, &list[..])], [0., 0.]);
            let x = |n: u32| bars[0].x(crate::EIGHTH / 2 * n);
            (x(5) - x(4)) / (x(4) - x(3))
        };
        assert!((width(0) - 1.).abs() < 0.01);
        assert!(width(3) > 2.);
    }
}
