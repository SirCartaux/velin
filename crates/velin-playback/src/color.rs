//! Klangfarbe eines Instruments im Verlauf: Instrumentenwechsel und
//! Spielweisen, die ein Text wie „pizz.“ oder „con sord.“ ansagt.
use crate::Result;
use velin_model::{
    Instrument, MarkAnchor, MarkKind, MarkParameters, MarkScope, PlaybackMode, Score, TickGrid,
};

/// Farbe eines Tons, soweit sie von der seines Mischerzugs abweicht.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Color {
    /// Klangprogramm statt des üblichen.
    pub program: Option<u8>,
    /// Gedämpft, also leiser und dunkler.
    pub muted: bool,
}

/// Ansagen, die ein Text enthält. Jede gilt, bis eine andere sie aufhebt.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Technique {
    /// Gezupft oder wieder gestrichen.
    pub plucked: Option<bool>,
    /// Mit oder wieder ohne Dämpfer.
    pub muted: Option<bool>,
}
/// Liest die Spielweisen eines Textes. Fremde Worte bleiben ohne Wirkung.
#[must_use]
pub fn technique(text: &str) -> Option<Technique> {
    let plain: String = text
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphabetic() { c } else { ' ' })
        .collect();
    let words: Vec<_> = plain.split_whitespace().collect();
    let mut found = Technique::default();
    for (i, word) in words.iter().enumerate() {
        let before = i.checked_sub(1).map_or("", |i| words[i]);
        match *word {
            "pizz" | "pizzicato" | "gezupft" => found.plucked = Some(true),
            "arco" | "gestrichen" => found.plucked = Some(false),
            "sord" | "sordino" | "sordini" | "sordine" | "dämpfer" | "mute" => match before {
                "con" | "mit" | "with" => found.muted = Some(true),
                "senza" | "ohne" | "without" => found.muted = Some(false),
                _ => {}
            },
            "gedämpft" | "muted" | "gestopft" => found.muted = Some(true),
            "offen" | "open" | "aperto" => found.muted = Some(false),
            // „ord.“ und „nat.“ stellen die gewöhnliche Spielweise her.
            "ord" | "ordinario" | "nat" | "naturale" | "normal" => {
                found = Technique {
                    plucked: Some(false),
                    muted: found.muted,
                }
            }
            _ => {}
        }
    }
    (found != Technique::default()).then_some(found)
}
/// Streicher mit eigenem Pizzicato.
const fn bowed(program: u8) -> bool {
    matches!(program, 40..=44 | 48..=51)
}
/// Eigenes Programm einer Spieltechnik, die ein Text ansagen kann.
#[must_use]
pub const fn technique_of(program: u8) -> Option<u8> {
    match program {
        TRUMPET => Some(MUTED_TRUMPET),
        _ if bowed(program) => Some(PIZZICATO),
        _ => None,
    }
}
const PIZZICATO: u8 = 45;
const TRUMPET: u8 = 56;
const MUTED_TRUMPET: u8 = 59;

/// Farben je Mischerzug ab der jeweiligen Stelle.
pub(crate) struct Colors(Vec<Vec<(usize, Color)>>);
impl Colors {
    pub fn read(
        score: &Score,
        grid: &TickGrid<'_>,
        omitted: impl Fn(usize) -> bool,
    ) -> Result<Self> {
        let of = |part: &Instrument| -> Result<Vec<(usize, Color)>> {
            if part.kit.is_some() {
                return Ok(Vec::new());
            }
            let usual = velin_instruments::program(&part.profile_id);
            // Klangprogramm vor den Ansagen derselben Stelle.
            let mut steps: Vec<(usize, u64, Option<u8>, Technique)> = Vec::new();
            for change in &part.change_lane {
                let program = velin_instruments::program(&change.profile_id);
                let plain = Technique {
                    plucked: Some(false),
                    muted: Some(false),
                };
                steps.push((grid.position(change.start)?, 0, Some(program), plain));
                if let Some(end) = change.end {
                    steps.push((grid.position(end)?, 0, Some(usual), plain));
                }
            }
            let own = MarkScope::Instrument {
                instrument_id: part.id(),
            };
            for mark in &score.marks {
                let (MarkAnchor::Position { time }, MarkParameters::Text(text)) =
                    (mark.anchor, &mark.parameters)
                else {
                    continue;
                };
                let kind = matches!(mark.kind, MarkKind::Text | MarkKind::Expression);
                if !kind || mark.scope != own || mark.playback == PlaybackMode::Off {
                    continue;
                }
                let at = grid.position(time)?;
                if let Some(found) = technique(text).filter(|_| !omitted(at)) {
                    steps.push((at, 1 + mark.creation_order, None, found));
                }
            }
            steps.sort_by_key(|s| (s.0, s.1));
            let (mut base, mut plucked, mut muted) = (usual, false, false);
            let mut list: Vec<(usize, Color)> = Vec::new();
            for (at, _, program, technique) in steps {
                base = program.unwrap_or(base);
                plucked = technique.plucked.unwrap_or(plucked);
                muted = technique.muted.unwrap_or(muted);
                let brass = muted && base == TRUMPET;
                let program = match base {
                    _ if plucked && bowed(base) => PIZZICATO,
                    _ if brass => MUTED_TRUMPET,
                    other => other,
                };
                let color = Color {
                    program: Some(program).filter(|p| *p != usual),
                    muted: muted && !brass,
                };
                if list.last().is_some_and(|l| l.0 == at) {
                    list.pop();
                }
                list.push((at, color));
            }
            Ok(list)
        };
        let parts = score.instruments.iter().map(of);
        Ok(Self(parts.collect::<Result<_>>()?))
    }
    /// Farbe eines Mischerzugs an einer geschriebenen Stelle.
    pub fn at(&self, channel: u16, slot: usize) -> Color {
        let list = self.0.get(usize::from(channel)).map_or(&[][..], |l| l);
        let next = list.partition_point(|c| c.0 <= slot);
        next.checked_sub(1).map_or(Color::default(), |i| list[i].1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words_name_techniques() {
        let say = |text| technique(text).map(|t| (t.plucked, t.muted));
        assert_eq!(say("pizz."), Some((Some(true), None)));
        assert_eq!(say("Arco"), Some((Some(false), None)));
        assert_eq!(say("con sord."), Some((None, Some(true))));
        assert_eq!(say("ohne Dämpfer"), Some((None, Some(false))));
        assert_eq!(say("con sord., pizz."), Some((Some(true), Some(true))));
        assert_eq!(say("sord."), None);
        assert_eq!(say("dolce"), None);
    }
}
