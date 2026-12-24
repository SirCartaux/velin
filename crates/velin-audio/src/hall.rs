//! Vollständig nasser Hall nach W08: 20 ms Vorverzögerung, 1,4 s Nachhall,
//! Höhen ab 6 kHz abgesenkt. Rückkopplungsnetz aus acht Verzögerungen, dessen
//! Speicher vor dem ersten Ton bereitsteht.
use super::RATE;
use std::f32::consts::TAU;

const DECAY: f32 = 1.4;
const BEFORE: usize = RATE as usize / 50;
/// Teilerfremde Längen von 29 bis 66 ms.
const LINES: [usize; 8] = [1399, 1613, 1847, 2081, 2333, 2617, 2879, 3163];
/// Verdichten den Einsatz, je Seite drei.
const BLUR: [[usize; 3]; 2] = [[229, 557, 811], [263, 523, 853]];
/// Rauschen kommt so laut zurück, wie es hineingeht.
const LEVEL: f32 = 0.706;

struct Line {
    data: Box<[f32]>,
    at: usize,
}
impl Line {
    fn new(length: usize) -> Self {
        Self {
            data: vec![0.; length].into(),
            at: 0,
        }
    }
    /// Ältester Wert, noch ohne ihn zu ersetzen.
    fn out(&self) -> f32 {
        self.data[self.at]
    }
    fn push(&mut self, value: f32) {
        // Winzige Reste würden den Rechner bremsen, hörbar sind sie nie.
        self.data[self.at] = if value.abs() < 1e-12 { 0. } else { value };
        self.at = if self.at + 1 == self.data.len() {
            0
        } else {
            self.at + 1
        };
    }
    fn blur(&mut self, x: f32) -> f32 {
        let old = self.out();
        let inner = x + 0.6 * old;
        self.push(inner);
        old - 0.6 * inner
    }
}
/// Einfacher Tiefpass.
#[derive(Clone, Copy, Default)]
struct Soft(f32);
impl Soft {
    fn step(&mut self, x: f32, amount: f32) -> f32 {
        self.0 += amount * (x - self.0);
        if self.0.abs() < 1e-12 {
            self.0 = 0.;
        }
        self.0
    }
}
fn amount(cutoff: f32) -> f32 {
    1. - (-TAU * cutoff / RATE as f32).exp()
}

pub(crate) struct Hall {
    before: [Line; 2],
    blur: [[Line; 3]; 2],
    lines: [Line; 8],
    keep: [f32; 8],
    inner: [Soft; 8],
    outer: [Soft; 2],
    damp: f32,
    dark: f32,
}
impl Hall {
    pub fn new() -> Self {
        Self {
            before: [0, 1].map(|_| Line::new(BEFORE)),
            blur: BLUR.map(|side| side.map(Line::new)),
            lines: LINES.map(Line::new),
            keep: LINES.map(|n| 10_f32.powf(-3. * n as f32 / (DECAY * RATE as f32))),
            inner: [Soft::default(); 8],
            outer: [Soft::default(); 2],
            damp: amount(14_000.),
            dark: amount(6000.),
        }
    }
    pub fn step(&mut self, dry: [f32; 2]) -> [f32; 2] {
        let mut feed = [0.; 2];
        for side in 0..2 {
            let mut x = self.before[side].out();
            self.before[side].push(dry[side]);
            for blur in &mut self.blur[side] {
                x = blur.blur(x);
            }
            feed[side] = x;
        }
        let mut now = [0.; 8];
        for (i, value) in now.iter_mut().enumerate() {
            *value = self.inner[i].step(self.lines[i].out() * self.keep[i], self.damp);
        }
        // Householder-Spiegelung: verteilt alles auf alle und erhält die Energie.
        let share = now.iter().sum::<f32>() / 4.;
        for (i, line) in self.lines.iter_mut().enumerate() {
            line.push(now[i] - share + feed[i % 2]);
        }
        let left = now[0] - now[2] + now[4] - now[6] + 0.5 * (now[1] - now[5]);
        let right = now[1] - now[3] + now[5] - now[7] + 0.5 * (now[2] - now[6]);
        [
            LEVEL * self.outer[0].step(left, self.dark),
            LEVEL * self.outer[1].step(right, self.dark),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Antwort auf einen einzelnen Impuls links.
    fn answer(seconds: usize) -> Vec<[f32; 2]> {
        let mut hall = Hall::new();
        let first = hall.step([1., 0.]);
        let rest = (1..seconds * RATE as usize).map(|_| hall.step([0.; 2]));
        std::iter::once(first).chain(rest).collect()
    }
    fn energy(part: &[[f32; 2]]) -> f64 {
        part.iter().flatten().map(|x| f64::from(x * x)).sum()
    }
    /// Mittlere Leistung in einem Frequenzband in Dezibel, nach Goertzel.
    fn band(part: &[[f32; 2]], from: f64, to: f64) -> f64 {
        let power = |i: u32| {
            let frequency = from + (to - from) * f64::from(i) / 40.;
            let turn = 2. * (std::f64::consts::TAU * frequency / f64::from(RATE)).cos();
            let (mut a, mut b) = (0., 0.);
            for pair in part {
                (a, b) = (f64::from(pair[0]) + turn * a - b, a);
            }
            a * a + b * b - turn * a * b
        };
        10. * ((0..40).map(power).sum::<f64>() / 40.).log10()
    }
    /// Sekunden bis −60 dB, nach Schroeder aus −5 bis −35 dB.
    fn decay(sound: &[[f32; 2]]) -> f64 {
        let mut left = energy(sound);
        let whole = left;
        let mut marks = [None; 2];
        for (i, pair) in sound.iter().enumerate() {
            let level = 10. * (left / whole).log10();
            for (mark, limit) in marks.iter_mut().zip([-5., -35.]) {
                if mark.is_none() && level <= limit {
                    *mark = Some(i);
                }
            }
            left -= energy(std::slice::from_ref(pair));
        }
        (marks[1].unwrap() - marks[0].unwrap()) as f64 / f64::from(RATE) * 2.
    }
    #[test]
    fn it_waits_rings_and_darkens_as_specified() {
        let sound = answer(4);
        // Nichts vor 20 ms, kein trockener Anteil.
        assert!(sound[..BEFORE].iter().flatten().all(|x| *x == 0.));
        let onset = sound.iter().position(|p| p[0].abs() + p[1].abs() > 1e-4);
        assert!(onset.unwrap() < BEFORE + 5000);
        // Die Höhen klingen kürzer, deshalb zählt die Zeit der Mitten.
        let mut soft = [[Soft::default(); 2]; 4];
        let middle = sound.iter().map(|pair| {
            soft.iter_mut().fold(*pair, |x, stage| {
                [0, 1].map(|i| stage[i].step(x[i], amount(3000.)))
            })
        });
        let time = decay(&middle.collect::<Vec<_>>());
        assert!((time - f64::from(DECAY)).abs() < 0.1, "{time}");
        // Ab 6 kHz fällt der Klang ab und verliert später noch mehr Höhen.
        let whole = &sound[..RATE as usize];
        let middle = band(whole, 500., 2500.);
        let edge = band(whole, 5500., 6500.) - middle;
        let top = band(whole, 11_000., 13_000.) - middle;
        assert!(
            (-7. ..=-2.).contains(&edge) && top < edge - 3.,
            "{edge} {top}"
        );
        let bright = |from: usize| {
            let part = &sound[from..from + 10_000];
            band(part, 5500., 6500.) - band(part, 500., 2500.)
        };
        assert!(bright(48_000) < bright(8000) - 3.);
        // Früh überwiegt die Seite der Quelle, nach 200 ms sind beide Seiten
        // gleich laut und trotzdem verschieden.
        let side =
            |part: &[[f32; 2]], i: usize| part.iter().map(|p| f64::from(p[i] * p[i])).sum::<f64>();
        let lean = |part| 10. * (side(part, 0) / side(part, 1)).log10();
        let (early, late) = sound.split_at(RATE as usize / 5);
        assert!((0. ..9.).contains(&lean(early)), "{}", lean(early));
        assert!(lean(late).abs() < 1.5, "{}", lean(late));
        let both: f64 = late.iter().map(|p| f64::from(p[0] * p[1])).sum();
        assert!((both / (side(late, 0) * side(late, 1)).sqrt()).abs() < 0.3);
        // Rauschen auf einer Seite kommt zusammen gleich laut zurück.
        let level = 10. * energy(&sound).log10();
        assert!(level.abs() < 1., "{level}");
    }
}
