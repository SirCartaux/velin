//! Zeichen, die an einem Einsatz sitzen: Artikulationen, Spieltechniken,
//! Verzierungen, Tremolo, Atemzeichen und Fingersätze.
use super::{Entry, Extent, Plan};

/// Name im Dokument, Zeichen darüber und darunter, Breite und Höhe in sp.
struct Look(&'static str, char, char, f64, f64, Place);
#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// Nahe am Kopf, auch zwischen den Linien.
    Near,
    /// Auf der Seite der Artikulationen, außerhalb der Linien.
    Side,
    /// Immer über der Zeile.
    Above,
    /// Rechts hinter dem Einsatz.
    After,
    /// Offene Bögen, die an den Köpfen hängen.
    Ring,
}
/// In der Reihenfolge ab Kopf: Dauer, Akzent, Technik, Verzierung.
const LOOKS: [Look; 23] = [
    Look(
        "staccato",
        '\u{e4a2}',
        '\u{e4a3}',
        0.336,
        0.336,
        Place::Near,
    ),
    Look(
        "staccatissimo",
        '\u{e4a8}',
        '\u{e4a9}',
        0.36,
        1.16,
        Place::Side,
    ),
    Look(
        "staccatissimo-drop",
        '\u{e4a6}',
        '\u{e4a7}',
        0.4,
        1.18,
        Place::Side,
    ),
    Look(
        "staccatissimo-stroke",
        '\u{e4aa}',
        '\u{e4ab}',
        0.192,
        1.16,
        Place::Side,
    ),
    Look("tenuto", '\u{e4a4}', '\u{e4a5}', 1.35, 0.192, Place::Near),
    Look(
        "soft-accent",
        '\u{ed40}',
        '\u{ed41}',
        2.83,
        0.98,
        Place::Side,
    ),
    Look("stress", '\u{e4b6}', '\u{e4b7}', 0.94, 0.95, Place::Side),
    Look("accent", '\u{e4a0}', '\u{e4a1}', 1.356, 0.98, Place::Side),
    Look("marcato", '\u{e4ac}', '\u{e4ac}', 0.94, 1.012, Place::Above),
    Look("harmonic", '\u{e614}', '\u{e614}', 0.8, 0.8, Place::Above),
    Look("open", '\u{e5e7}', '\u{e5e7}', 1.216, 1.216, Place::Above),
    Look(
        "stopped",
        '\u{e5e5}',
        '\u{e5e5}',
        1.088,
        1.088,
        Place::Above,
    ),
    Look("snap", '\u{e631}', '\u{e631}', 0.8, 1.2, Place::Above),
    Look(
        "down-bow",
        '\u{e610}',
        '\u{e610}',
        1.248,
        1.272,
        Place::Above,
    ),
    Look("up-bow", '\u{e612}', '\u{e612}', 1., 1.98, Place::Above),
    Look("trill", '\u{e566}', '\u{e566}', 2.084, 1.56, Place::Above),
    Look(
        "short-trill",
        '\u{e56c}',
        '\u{e56c}',
        2.9,
        0.98,
        Place::Above,
    ),
    Look("mordent", '\u{e56d}', '\u{e56d}', 2.92, 1.276, Place::Above),
    Look("turn", '\u{e567}', '\u{e567}', 1.84, 0.872, Place::Above),
    Look(
        "turn-inverted",
        '\u{e568}',
        '\u{e568}',
        1.84,
        0.872,
        Place::Above,
    ),
    Look("breath", '\u{e4ce}', '\u{e4ce}', 0.61, 1., Place::After),
    Look("caesura", '\u{e4d1}', '\u{e4d1}', 1.54, 2.13, Place::After),
    Look("laissez-vibrer", ' ', ' ', 1.4, 0., Place::Ring),
];

/// Ein Zeichen als Nummer in der Reihenfolge ab Kopf.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Sign(u8, Option<i8>);
impl Sign {
    /// Das Zeichen dieses Namens.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        let place = LOOKS.iter().position(|l| l.0 == name)?;
        u8::try_from(place).ok().map(|p| Self(p, None))
    }
    /// Mit Vorzeichen für die Nebennote einer Verzierung.
    #[must_use]
    pub const fn with(self, alter: Option<i8>) -> Self {
        Self(self.0, alter)
    }
    #[must_use]
    pub fn name(self) -> &'static str {
        self.look().0
    }
    fn look(self) -> &'static Look {
        &LOOKS[usize::from(self.0)]
    }
}

/// Zusätzlicher Platz links und rechts des Kopfes in sp.
pub(super) fn space(entry: &Entry) -> (f64, f64) {
    let mut room = (0_f64, 0_f64);
    for sign in &entry.signs {
        let Look(.., width, _, place) = *sign.look();
        if matches!(place, Place::After | Place::Ring) {
            room.1 = room.1.max(width + 0.7);
        } else {
            let over = (width / 2. - 0.75).max(0.);
            room = (room.0.max(over), room.1.max(over));
        }
    }
    room
}

/// Setzt alle Zeichen eines Einsatzes und erweitert seinen Umriss.
pub(super) fn draw(plan: &mut Plan, entry: &Entry, dx: f64, extent: &mut Extent, many: bool) {
    let onset = plan.x(entry.start);
    let half = match entry.base {
        1 => 1.2,
        0 | 2 => 0.844,
        _ => 0.59,
    } * entry.size();
    let middle = onset + dx + half;
    let up = extent.up.unwrap_or(false);
    // Einstimmig gegenüber dem Hals, mehrstimmig auf der Halsseite.
    let strings = entry.rule.tab.is_some();
    // Ein Marcato steht immer oben und nimmt Punkt und Strich mit.
    let marcato = entry.signs.iter().any(|s| s.name() == "marcato");
    let above = up == many || strings && !many || marcato;
    if strings && !entry.signs.is_empty() {
        // Zwischen den Saiten stehen nur Zahlen.
        let (first, last) = entry.rule.reach();
        extent.top = extent.top.min(first - 0.2);
        extent.bottom = extent.bottom.max(last + 0.2);
    }
    let (top, bottom) = entry.range();
    if entry.strokes > 0 {
        let code = match entry.strokes {
            // Ein Wirbel trägt ein Z am Hals.
            5 => 0xe22a,
            n => 0xe21f + u32::from(n),
        };
        let (x, y) = match extent.stem {
            Some((x, tip)) => {
                let beams = entry.beams() as f64;
                let inner = if beams > 0. { 0.5 + 0.75 * beams } else { 0. };
                let head = if up { top - 0.5 } else { bottom + 0.5 };
                (x, (tip + if up { inner } else { -inner } + head) / 2.)
            }
            None => (middle, top - 1.6),
        };
        plan.glyph(char::from_u32(code).unwrap_or(' '), x, y);
        note(plan, entry, "tremolo".into());
        if extent.stem.is_none() {
            extent.top = extent.top.min(y - 1.2);
        }
    }
    // Neben einem Haltebogen rücken Akzente aus seinem Weg.
    let tied = !entry.ties.is_empty() || !entry.held.is_empty();
    let tied = tied && !many && !strings && entry.heads.len() == 1 && above != up;
    let off = if tied { 1.1 } else { 0. };
    for sign in &entry.signs {
        let Look(_, over, under, width, height, place) = *sign.look();
        let x = middle - width / 2.;
        match place {
            Place::Ring => {}
            Place::After => {
                let end = plan.x(entry.end());
                let y = if sign.name() == "caesura" { -1. } else { -1.8 };
                plan.glyph(over, end - width - 0.6, y);
                note(plan, entry, sign.name().into());
            }
            Place::Near => {
                let edge = if above { extent.top } else { extent.bottom };
                let away = if above { -1. } else { 1. };
                let mut center = edge + away * 0.5;
                if center.abs() < 2.4 && !strings {
                    // Zwischen den Linien nur in einem Zwischenraum.
                    center = away * ((away * center - 0.5).ceil() + 0.5);
                }
                let (glyph, y) = if above {
                    (over, center + height / 2.)
                } else {
                    (under, center - height / 2.)
                };
                plan.glyph(glyph, x, y);
                note(plan, entry, sign.name().into());
                extend(extent, center, height / 2.);
            }
            Place::Side if !above => {
                let y = extent.bottom.max(2.).max(bottom + off) + 0.4;
                plan.glyph(under, x, y);
                note(plan, entry, sign.name().into());
                extent.bottom = y + height;
            }
            Place::Side | Place::Above => {
                let y = extent.top.min(-2.).min(top - off) - 0.4;
                plan.glyph(over, x, y);
                note(plan, entry, sign.name().into());
                extent.top = y - height;
                if let Some(alter) = sign.1 {
                    // Kleines Zeichen über der Verzierung, Höhen bei 70 %.
                    let (glyph, wide, up, down) = match alter {
                        -2 => ('\u{e264}', 1.15, 1.23, 0.49),
                        -1 => ('\u{e260}', 0.63, 1.23, 0.49),
                        0 => ('\u{e261}', 0.47, 0.95, 0.94),
                        1 => ('\u{e262}', 0.7, 0.98, 0.97),
                        _ => ('\u{e263}', 0.69, 0.35, 0.35),
                    };
                    let y = extent.top - 0.25 - down;
                    plan.small(glyph, middle - wide / 2., y);
                    extent.top = y - up;
                }
            }
        }
    }
    // Fingersätze stehen in Akkordfolge übereinander.
    for (i, &finger) in entry.fingers.iter().enumerate() {
        let y = extent.top.min(-2.) - 0.4;
        let code = 0xed10 + u32::from(finger.min(5));
        plan.glyph(char::from_u32(code).unwrap_or(' '), middle - 0.45, y);
        note(plan, entry, format!("finger{i}"));
        extent.top = y - 1.3;
    }
}
/// Merkt sich das zuletzt gesetzte Zeichen, damit es sich anklicken lässt.
fn note(plan: &mut Plan, entry: &Entry, name: String) {
    let at = plan.glyphs.len() - 1;
    plan.signs.push((entry.start, entry.voice, name, at));
}
fn extend(extent: &mut Extent, center: f64, half: f64) {
    extent.top = extent.top.min(center - half);
    extent.bottom = extent.bottom.max(center + half);
}
