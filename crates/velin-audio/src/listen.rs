//! Hört eine einstimmige Aufnahme ab: Tonhöhen, Einsätze und Tempo.
//!
//! Die Grundfrequenz jedes Ausschnitts findet das YIN-Verfahren
//! (de Cheveigné und Kawahara 2002). Alles rechnet außerhalb des Tonfadens.

/// Abtastrate, mit der die Aufnahme ankommen soll.
pub const HEARD_RATE: f64 = 22_050.;
/// Länge eines Ausschnitts und Abstand zum nächsten.
const WINDOW: usize = 1024;
const HOP: usize = 256;
/// Tiefster hörbarer Ton etwa bei 55 Hz.
const LAGS: usize = 400;
/// So deutlich muss sich ein Ausschnitt wiederholen.
const CLEAR: f32 = 0.2;
/// Kürzester Ton in Ausschnitten, etwa 70 ms.
const SHORT: usize = 6;

/// Ein gehörter Ton.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tone {
    /// MIDI-Taste.
    pub key: u8,
    /// Beginn in Sekunden.
    pub from: f64,
    /// Ende in Sekunden.
    pub to: f64,
    /// Anteil der Ausschnitte, die klar auf dieser Taste lagen.
    pub sure: f64,
}
/// Ergebnis des Abhörens.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    /// Töne in zeitlicher Folge.
    pub tones: Vec<Tone>,
    /// Geschätzte Viertel je Minute.
    pub tempo: f64,
    /// Anteil der lauten Zeit mit erkennbarer Tonhöhe. Kleine Werte sprechen
    /// für Mehrklang, Sprache oder Geräusch.
    pub clear: f64,
}
#[derive(Clone, Copy, Default)]
struct Frame {
    level: f32,
    /// Tonhöhe in Halbtönen, wenn sie klar ist.
    pitch: Option<f32>,
}
/// Tonhöhe und Lautstärke eines Ausschnitts von `WINDOW + LAGS` Werten.
fn frame(own: &[f32]) -> Frame {
    let (head, _) = own.split_at(WINDOW);
    let power = head.iter().map(|v| v * v).sum::<f32>() / WINDOW as f32;
    let level = power.sqrt();
    if level < 1e-4 {
        return Frame { level, pitch: None };
    }
    let mut away = [1f32; LAGS];
    let mut sum = 0.;
    for (lag, out) in away.iter_mut().enumerate().skip(1) {
        let late = &own[lag..lag + WINDOW];
        // Acht Teilsummen lassen sich gemeinsam rechnen.
        let mut parts = [0f32; 8];
        for (a, b) in head.as_chunks::<8>().0.iter().zip(late.as_chunks::<8>().0) {
            for k in 0..8 {
                let d = a[k] - b[k];
                parts[k] += d * d;
            }
        }
        let own: f32 = parts.iter().sum();
        sum += own;
        *out = if sum > 0. { own * lag as f32 / sum } else { 1. };
    }
    // Das erste Tal unter der Schwelle, sonst wäre es leicht die Oktave tiefer.
    let mut lag = (6..LAGS - 1).find(|l| away[*l] < CLEAR);
    while let Some(l) = lag
        && l + 2 < LAGS
        && away[l + 1] < away[l]
    {
        lag = Some(l + 1);
    }
    let pitch = lag.map(|l| {
        let (a, b, c) = (away[l - 1], away[l], away[l + 1]);
        let bow = a - 2. * b + c;
        let shift = if bow > 0. { (a - c) / (2. * bow) } else { 0. };
        let lag = l as f32 + shift.clamp(-1., 1.);
        69. + 12. * (HEARD_RATE as f32 / lag / 440.).log2()
    });
    Frame { level, pitch }
}
fn middle(mut all: Vec<f32>) -> Option<f32> {
    all.sort_by(f32::total_cmp);
    all.get(all.len() / 2).copied()
}
/// Abweichung der ganzen Aufnahme vom Kammerton, zwischen −0,5 und 0,5.
fn tuning(frames: &[Frame]) -> f32 {
    let (mut x, mut y) = (0f32, 0f32);
    for pitch in frames.iter().filter_map(|f| f.pitch) {
        let turn = pitch.fract() * std::f32::consts::TAU;
        x += turn.cos();
        y += turn.sin();
    }
    y.atan2(x) / std::f32::consts::TAU
}
/// Wandelt eine Aufnahme mit [`HEARD_RATE`] in Töne.
#[must_use]
pub fn listen(samples: &[f32]) -> Heard {
    let mut own = vec![0.; WINDOW / 2];
    own.extend_from_slice(samples);
    own.resize(own.len() + WINDOW + LAGS, 0.);
    let count = samples.len() / HOP;
    let mut frames: Vec<_> = (0..count)
        .map(|i| frame(&own[i * HOP..i * HOP + WINDOW + LAGS]))
        .collect();
    let loud = frames.iter().map(|f| f.level).fold(0., f32::max);
    // Was 36 dB unter der lautesten Stelle liegt, ist Raum oder Ausklang.
    let floor = (loud / 64.).max(1e-3);
    let heard = frames.iter().filter(|f| f.level > floor).count();
    for frame in &mut frames {
        frame.pitch = frame.pitch.filter(|_| frame.level > floor);
    }
    let known = frames.iter().filter(|f| f.pitch.is_some()).count();
    let off = tuning(&frames);
    let keys: Vec<Option<i32>> = (0..count)
        .map(|i| {
            frames[i].pitch?;
            // Der mittlere von fünf Werten übergeht einzelne Ausreißer.
            let near = &frames[i.saturating_sub(2)..(i + 3).min(count)];
            let own = middle(near.iter().filter_map(|f| f.pitch).collect())? - off;
            (12. ..=120.).contains(&own).then(|| own.round() as i32)
        })
        .collect();
    let struck = |i: usize| {
        // Ein neuer Anschlag derselben Taste hebt die Lautstärke wieder.
        let before = frames[i.saturating_sub(4)..i].iter();
        let before = before.map(|f| f.level).fold(f32::MAX, f32::min);
        let after = frames[i..(i + 3).min(count)].iter();
        after.map(|f| f.level).fold(0., f32::max) > 1.7 * before
    };
    let mut tones: Vec<(i32, usize, usize)> = Vec::new();
    let mut i = 0;
    while i < count {
        let Some(key) = keys[i] else {
            i += 1;
            continue;
        };
        let from = i;
        let mut gap = 0;
        i += 1;
        while i < count {
            if keys[i] == Some(key) {
                gap = 0;
                if i - from >= SHORT && struck(i) {
                    break;
                }
            } else {
                gap += 1;
                // Kurze Lücken und Vibrato gehören noch zum Ton.
                if gap >= SHORT {
                    break;
                }
            }
            i += 1;
        }
        i -= gap.min(i - from - 1);
        tones.push((key, from, i));
    }
    tones.retain(|t| t.2 - t.1 >= SHORT);
    let time = |i: usize| (i * HOP) as f64 / HEARD_RATE;
    let tones: Vec<_> = tones
        .into_iter()
        .map(|(key, from, to)| {
            let on = keys[from..to].iter().filter(|k| **k == Some(key));
            Tone {
                key: u8::try_from(key).unwrap_or(0),
                from: time(from),
                to: time(to),
                sure: on.count() as f64 / (to - from) as f64,
            }
        })
        .collect();
    Heard {
        tempo: tempo(&tones),
        clear: if heard == 0 {
            0.
        } else {
            known as f64 / heard as f64
        },
        tones,
    }
}
/// Schätzt die Viertel je Minute aus den Abständen der Einsätze. Bevorzugt
/// einfache Notenwerte und mittlere Tempi.
fn tempo(tones: &[Tone]) -> f64 {
    let gaps: Vec<_> = tones.windows(2).map(|t| t[1].from - t[0].from).collect();
    let gaps: Vec<_> = gaps.into_iter().filter(|g| *g < 4.).collect();
    if gaps.is_empty() {
        return 90.;
    }
    let cost = |bpm: f64| {
        let unit = 15. / bpm;
        let own = gaps.iter().map(|gap| {
            let long = gap / unit;
            let near = long.round().max(1.);
            let plain = match near as i64 {
                4 | 8 | 16 => 0.,
                2 | 12 => 0.2,
                6 => 0.35,
                1 | 3 => 0.6,
                _ => 1.,
            };
            ((long - near) / 0.3).powi(2).min(4.) + plain
        });
        own.sum::<f64>() / gaps.len() as f64 + 0.15 * (bpm / 100.).log2().powi(2)
    };
    let all = (100..=400).map(|b| f64::from(b) / 2.);
    let best = all.min_by(|a, b| cost(*a).total_cmp(&cost(*b)));
    let best = best.unwrap_or(90.);
    // Ausgleichsgerade durch die gerundeten Abstände.
    let unit = 15. / best;
    let (mut top, mut low) = (0., 0.);
    for gap in &gaps {
        let near = (gap / unit).round().max(1.);
        top += near * gap;
        low += near * near;
    }
    (15. * low / top).clamp(30., 300.)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Töne mit Obertönen, Anschlag und Ausklang. `cents` verstimmt alles.
    fn played(tones: &[(u8, f64, f64)], cents: f64, vibrato: f64) -> Vec<f32> {
        let end = tones.iter().map(|t| t.1 + t.2).fold(0., f64::max) + 0.3;
        let mut out = vec![0f32; (end * HEARD_RATE) as usize];
        for &(key, from, long) in tones {
            let mut phase = 0.;
            for i in 0..(long * HEARD_RATE) as usize {
                let t = i as f64 / HEARD_RATE;
                let sway = vibrato * (t * 5.5 * std::f64::consts::TAU).sin();
                let pitch = f64::from(key) - 69. + (cents + sway) / 100.;
                phase += 440. * (pitch / 12.).exp2() / HEARD_RATE;
                let edge = (t / 0.01).min((long - t) / 0.02).clamp(0., 1.);
                let tone: f64 = (1..=6)
                    .map(|k| (phase * f64::from(k) * std::f64::consts::TAU).sin() / f64::from(k))
                    .sum();
                out[(from * HEARD_RATE) as usize + i] +=
                    (0.3 * edge * (-1.5 * t).exp() * tone) as f32;
            }
        }
        out
    }
    fn keys(heard: &Heard) -> Vec<u8> {
        heard.tones.iter().map(|t| t.key).collect()
    }

    #[test]
    fn four_quarters_keep_pitch_place_and_tempo() {
        let line = [60, 62, 64, 65].map(|k| (k, f64::from(k - 60) * 0.1, 0.5));
        let line: Vec<_> = line
            .iter()
            .enumerate()
            .map(|(i, t)| (t.0, i as f64 * 0.5, 0.48))
            .collect();
        let heard = listen(&played(&line, 0., 0.));
        assert_eq!(keys(&heard), [60, 62, 64, 65]);
        assert!((heard.tempo - 120.).abs() < 1.5, "{}", heard.tempo);
        for (tone, own) in heard.tones.iter().zip(&line) {
            assert!((tone.from - own.1).abs() < 0.03, "{tone:?}");
            assert!((tone.to - own.1 - own.2).abs() < 0.05, "{tone:?}");
        }
        assert!(heard.clear > 0.9);
    }
    #[test]
    fn range_tuning_vibrato_and_repeats_are_understood() {
        // Vom tiefen A bis zum dreigestrichenen C.
        let wide: Vec<_> = [36, 45, 57, 69, 81, 84]
            .iter()
            .enumerate()
            .map(|(i, k)| (*k, i as f64 * 0.6, 0.55))
            .collect();
        assert_eq!(
            keys(&listen(&played(&wide, 0., 0.))),
            [36, 45, 57, 69, 81, 84]
        );
        // Ein Viertelton zu hoch gestimmt und mit Vibrato gesungen.
        let song = [(62, 0., 0.7), (64, 0.75, 0.7), (62, 1.5, 0.7)];
        assert_eq!(keys(&listen(&played(&song, 40., 30.))), [62, 64, 62]);
        // Derselbe Ton viermal angeschlagen.
        let same: Vec<_> = (0..4).map(|i| (67, f64::from(i) * 0.4, 0.38)).collect();
        assert_eq!(keys(&listen(&played(&same, 0., 0.))), [67; 4]);
    }
    #[test]
    fn mixed_values_find_the_beat() {
        // Viertel, zwei Achtel, Viertel, Halbe bei 96.
        let beat = 60. / 96.;
        let line = [
            (60, 0., 1.),
            (62, 1., 0.5),
            (64, 1.5, 0.5),
            (65, 2., 1.),
            (67, 3., 2.),
            (60, 5., 1.),
        ];
        let line = line.map(|(k, at, long): (u8, f64, f64)| (k, at * beat, long * beat * 0.95));
        let heard = listen(&played(&line, 0., 0.));
        assert_eq!(keys(&heard), [60, 62, 64, 65, 67, 60]);
        assert!((heard.tempo - 96.).abs() < 1.5, "{}", heard.tempo);
    }
    #[test]
    fn noise_and_chords_are_no_melody() {
        let mut seed = 1u32;
        let noise: Vec<f32> = (0..22_050)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (f64::from(seed) / f64::from(u32::MAX) - 0.5) as f32
            })
            .collect();
        assert!(listen(&noise).clear < 0.2);
        assert_eq!(
            listen(&[]),
            Heard {
                tempo: 90.,
                ..Heard::default()
            }
        );
        assert!(listen(&vec![0.; 9000]).tones.is_empty());
    }
}
