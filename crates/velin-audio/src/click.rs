//! Klänge des Metronoms. Alle entstehen aus wenigen Schwingungen und etwas
//! Rauschen, fertig gerechnet, bevor der Audiothread sie braucht.
use crate::RATE;
use std::f64::consts::TAU;
use std::sync::LazyLock;
use velin_playback::Click;

/// Längster Klang in Frames, eine Fünftelsekunde.
const MOST: usize = RATE as usize / 5;
/// Energie des Signaltons, 25 ms Sinus mit linearem Abfall. Kein Klang wird
/// kräftiger.
const ENERGY: f64 = 200.;

/// Eine Schwingung: Frequenz, Pegel und Zeit bis zu einem Drittel in Sekunden.
type Part = (f64, f64, f64);
/// Pegel und Abklingzeit des Rauschens und sein Tiefpass, 1 lässt alles durch.
type Noise = (f64, f64, f64);
struct Recipe {
    parts: &'static [Part],
    noise: Noise,
    /// Tonhöhe der übrigen Schläge gegen den ersten.
    lower: f64,
}
fn recipe(click: Click) -> Option<Recipe> {
    let own = |parts, noise, lower| {
        Some(Recipe {
            parts,
            noise,
            lower,
        })
    };
    match click {
        Click::Beep => None,
        // Pendel im Holzkasten: ein harter Anschlag und die Resonanz.
        Click::Clockwork => own(
            &[
                (2900., 0.7, 0.004),
                (1250., 0.8, 0.012),
                (610., 0.35, 0.018),
            ],
            (0.6, 0.0015, 0.8),
            0.8,
        ),
        Click::Woodblock => own(
            &[(1050., 1., 0.022), (1660., 0.4, 0.012), (2730., 0.2, 0.006)],
            (0.25, 0.001, 0.5),
            0.75,
        ),
        Click::Claves => own(
            &[(2500., 1., 0.032), (6850., 0.12, 0.007)],
            (0.1, 0.0008, 0.9),
            0.84,
        ),
        Click::Sticks => own(
            &[(1900., 0.6, 0.009), (3350., 0.55, 0.006), (820., 0.3, 0.01)],
            (0.8, 0.004, 0.75),
            0.85,
        ),
        Click::Rim => own(
            &[(1720., 0.8, 0.011), (485., 0.6, 0.02), (3900., 0.25, 0.004)],
            (0.5, 0.006, 0.6),
            0.88,
        ),
        // Zwei verstimmte Töne wie bei einer Kuhglocke.
        Click::Cowbell => own(
            &[
                (845., 0.8, 0.05),
                (1268., 0.75, 0.042),
                (2540., 0.3, 0.02),
                (3800., 0.18, 0.012),
            ],
            (0.15, 0.001, 0.8),
            0.84,
        ),
        Click::Hat => own(
            &[
                (8300., 0.15, 0.012),
                (10_700., 0.12, 0.01),
                (6100., 0.1, 0.014),
            ],
            (1., 0.018, 1.),
            0.9,
        ),
    }
}
fn render(own: &Recipe, first: bool) -> Vec<f32> {
    let rate = f64::from(RATE);
    let pitch = if first { 1. } else { own.lower };
    let (level, time, keep) = own.noise;
    let mut seed = 0x2545_f491_u32;
    let (mut low, mut slow) = (0., 0.);
    let longest = own.parts.iter().map(|p| p.2).fold(time, f64::max);
    // Nach sieben Abklingzeiten liegt der Klang unter −60 dB.
    let count = ((7. * longest * rate) as usize).min(MOST);
    let mut out: Vec<f64> = (0..count)
        .map(|i| {
            let at = i as f64 / rate;
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let raw = f64::from(seed) / f64::from(u32::MAX) * 2. - 1.;
            low += keep * (raw - low);
            // Dumpfes Rumpeln gehört nicht zu einem Klick.
            slow += 0.25 * (low - slow);
            let hiss = level * (low - slow) * (-at / time).exp();
            let ring = own
                .parts
                .iter()
                .map(|(hz, gain, fall)| gain * (TAU * hz * pitch * at).sin() * (-at / fall).exp());
            let rise = (at * 4000.).min(1.);
            let end = ((count - i) as f64 / 96.).min(1.);
            (ring.sum::<f64>() + hiss) * rise * end
        })
        .collect();
    let peak = out.iter().fold(1e-9_f64, |a, v| a.max(v.abs()));
    let energy = out.iter().map(|v| v * v).sum::<f64>().max(1e-9);
    // Die übrigen Schläge sind etwas leiser, wie auf einem echten Metronom.
    let gain = (1. / peak).min((ENERGY / energy).sqrt()) * if first { 1. } else { 0.75 };
    out.iter_mut().for_each(|v| *v *= gain);
    out.into_iter().map(|v| v as f32).collect()
}
type Pair = [Vec<f32>; 2];
static SOUNDS: LazyLock<Vec<Pair>> = LazyLock::new(|| {
    let both = |click| {
        recipe(click).map_or_else(Pair::default, |own| {
            [render(&own, true), render(&own, false)]
        })
    };
    Click::ALL.into_iter().map(both).collect()
});
/// Der fertige Klang des ersten oder eines anderen Schlags, nichts für den
/// Signalton. Der erste Aufruf rechnet, er gehört nicht auf den Audiothread.
pub(crate) fn sound(click: Click, first: bool) -> Option<&'static [f32]> {
    let own = SOUNDS.get(Click::ALL.iter().position(|c| *c == click)?)?;
    Some(&*own[usize::from(!first)]).filter(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Jeder Klang ist kurz, endet still, übersteuert nicht und ist auf dem
    /// ersten Schlag ein anderer.
    #[test]
    fn every_sound_is_short_and_clean() {
        assert!(sound(Click::Beep, true).is_none());
        for click in &Click::ALL[1..] {
            let [high, low] = [true, false].map(|first| sound(*click, first).unwrap());
            assert_ne!(high, low);
            for own in [high, low] {
                assert!(own.len() > 500 && own.len() <= MOST);
                let peak = own.iter().fold(0_f32, |a, v| a.max(v.abs()));
                assert!((0.2..=1.).contains(&peak), "{click:?} {peak}");
                assert!(own[own.len() - 1].abs() < 1e-3);
                let mean = own.iter().sum::<f32>() / own.len() as f32;
                assert!(mean.abs() < 0.02, "{click:?} {mean}");
            }
        }
    }
}
