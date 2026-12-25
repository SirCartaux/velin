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

/// Art zu spielen, für die General MIDI einen eigenen Klang kennt.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Play {
    #[default]
    Usual,
    Tremolo,
    Harmonics,
    Jazz,
    Overdrive,
    Distortion,
}

/// Ansagen, die ein Text enthält. Jede gilt, bis eine andere sie aufhebt.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Technique {
    /// Gezupft oder wieder gestrichen.
    pub plucked: Option<bool>,
    /// Mit oder wieder ohne Dämpfer.
    pub muted: Option<bool>,
    pub play: Option<Play>,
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
            "arco" | "gestrichen" => {
                found.plucked = Some(false);
                found.play = Some(Play::Usual);
            }
            "tremolo" | "trem" => found.play = Some(Play::Tremolo),
            "harmonics" | "flageolett" => found.play = Some(Play::Harmonics),
            "overdrive" | "overdriven" => found.play = Some(Play::Overdrive),
            "distort" | "distorted" | "distortion" | "verzerrt" => {
                found.play = Some(Play::Distortion);
            }
            "clean" => found.play = Some(Play::Usual),
            "tone" | "ton" if before == "jazz" => found.play = Some(Play::Jazz),
            // „P.M.“ auf der Gitarre: der Handballen liegt auf dem Steg.
            "m" if before == "p" => found.muted = Some(true),
            "pm" | "palm" => found.muted = Some(true),
            "mute" if words.len() == 1 => found.muted = Some(true),
            "sord" | "sordino" | "sordini" | "sordine" | "dämpfer" | "mute" => match before {
                "con" | "mit" | "with" => found.muted = Some(true),
                "senza" | "ohne" | "without" => found.muted = Some(false),
                _ => {}
            },
            "gedämpft" | "muted" | "gestopft" => found.muted = Some(true),
            "offen" | "open" | "aperto" => found.muted = Some(false),
            // „ord.“ und „nat.“ stellen die gewöhnliche Spielweise her.
            "normal" => {
                found = Technique {
                    plucked: Some(false),
                    muted: Some(false),
                    play: Some(Play::Usual),
                }
            }
            "ord" | "ordinario" | "nat" | "naturale" => {
                found = Technique {
                    plucked: Some(false),
                    muted: found.muted,
                    play: Some(Play::Usual),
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
/// Programm zu einer Spielweise und ob es die Dämpfung schon enthält.
const fn sound(base: u8, plucked: bool, muted: bool, play: Play) -> (u8, bool) {
    match (base, play) {
        _ if plucked && bowed(base) => (PIZZICATO, false),
        (_, Play::Tremolo) if bowed(base) => (44, false),
        (TRUMPET, _) if muted => (MUTED_TRUMPET, true),
        (24..=31, Play::Harmonics) => (31, false),
        (24..=31, Play::Distortion) => (30, false),
        (24..=31, Play::Overdrive) => (29, false),
        (24..=31, _) if muted => (28, true),
        (24..=31, Play::Jazz) => (26, false),
        _ => (base, false),
    }
}
/// Programme aller Spielweisen, die Texte dieses Instruments ansagen.
#[must_use]
pub fn announced(score: &Score, part: &Instrument) -> Vec<u8> {
    let own = MarkScope::Instrument {
        instrument_id: part.id(),
    };
    let texts = score.marks.iter().filter(|m| {
        let kind = matches!(m.kind, MarkKind::Text | MarkKind::Expression);
        kind && m.scope == own && m.playback != PlaybackMode::Off
    });
    let found = texts.filter_map(|m| match &m.parameters {
        MarkParameters::Text(text) => technique(text),
        _ => None,
    });
    let changes = part.change_lane.iter();
    let bases = changes.map(|c| velin_instruments::program(&c.profile_id));
    let bases: Vec<_> = [velin_instruments::program(&part.profile_id)]
        .into_iter()
        .chain(bases)
        .collect();
    let mut all = Vec::new();
    for found in found {
        for &base in &bases {
            let (plucked, muted) = (found.plucked == Some(true), found.muted == Some(true));
            let play = found.play.unwrap_or_default();
            for own in [
                sound(base, plucked, muted, play).0,
                sound(base, false, false, play).0,
            ] {
                if !bases.contains(&own) && !all.contains(&own) {
                    all.push(own);
                }
            }
        }
    }
    all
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
                    play: Some(Play::Usual),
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
            let mut play = Play::Usual;
            let mut list: Vec<(usize, Color)> = Vec::new();
            for (at, _, program, technique) in steps {
                base = program.unwrap_or(base);
                plucked = technique.plucked.unwrap_or(plucked);
                muted = technique.muted.unwrap_or(muted);
                play = technique.play.unwrap_or(play);
                let (program, within) = sound(base, plucked, muted, play);
                let color = Color {
                    program: Some(program).filter(|p| *p != usual),
                    muted: muted && !within,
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
        assert_eq!(say("P.M."), Some((None, Some(true))));
        assert_eq!(say("palm mute"), Some((None, Some(true))));
        assert_eq!(say("con sord., pizz."), Some((Some(true), Some(true))));
        assert_eq!(say("mute"), Some((None, Some(true))));
        let play = |text| technique(text).and_then(|t| t.play);
        assert_eq!(play("jazz tone"), Some(Play::Jazz));
        assert_eq!(play("Jazz"), None);
        assert_eq!(play("distort"), Some(Play::Distortion));
        assert_eq!(play("tremolo"), Some(Play::Tremolo));
        assert_eq!(play("normal"), Some(Play::Usual));
        // Die Dämpfung der Gitarre steckt schon im Klang.
        assert_eq!(sound(27, false, true, Play::Usual), (28, true));
        assert_eq!(sound(48, false, true, Play::Tremolo), (44, false));
        assert_eq!(sound(0, false, false, Play::Distortion), (0, false));
        assert_eq!(say("sord."), None);
        assert_eq!(say("dolce"), None);
    }
}
