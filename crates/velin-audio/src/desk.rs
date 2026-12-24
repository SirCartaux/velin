//! Gemeinsame Werte von Oberfläche und Audiothread. Alles ist atomar, der
//! Audiothread wartet nie.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Frames, über die ein geänderter Regler gleitet: 5 ms.
const GLIDE: u32 = 240;
/// Bis hierher bleibt die Summe unverändert.
const KNEE: f32 = 0.8;

type Pair = [AtomicU32; 2];

/// Verstärkung und Spitzenwert je Kanalzug, der letzte ist die Summe.
#[derive(Debug)]
pub struct Desk {
    gains: Box<[Pair]>,
    peaks: Box<[Pair]>,
}
fn pair(values: [f32; 2]) -> Pair {
    values.map(|v| AtomicU32::new(v.to_bits()))
}
fn read(pair: &Pair) -> [f32; 2] {
    [0, 1].map(|i| f32::from_bits(pair[i].load(Relaxed)))
}
impl Desk {
    /// Faktoren für links und rechts je Kanalzug, zuletzt die Summe.
    #[must_use]
    pub fn new(gains: &[[f32; 2]]) -> Self {
        Self {
            gains: gains.iter().map(|g| pair(*g)).collect(),
            peaks: gains.iter().map(|_| pair([0.; 2])).collect(),
        }
    }
    /// Übernimmt neue Faktoren, solange die Zahl der Züge gleich bleibt.
    pub fn set(&self, gains: &[[f32; 2]]) -> bool {
        if gains.len() != self.gains.len() {
            return false;
        }
        for (own, new) in self.gains.iter().zip(gains) {
            own[0].store(new[0].to_bits(), Relaxed);
            own[1].store(new[1].to_bits(), Relaxed);
        }
        true
    }
    /// Spitzen seit der letzten Abfrage.
    pub fn peaks(&self) -> Vec<[f32; 2]> {
        let take = |p: &Pair| [0, 1].map(|i| f32::from_bits(p[i].swap(0, Relaxed)));
        self.peaks.iter().map(take).collect()
    }
}

/// Ein Kanalzug im Audiothread.
struct Strip {
    sum: [f32; 2],
    gain: [f32; 2],
    target: [f32; 2],
    left: u32,
    peak: [f32; 2],
}
impl Strip {
    fn take(&mut self) -> [f32; 2] {
        if self.left > 0 {
            for i in 0..2 {
                self.gain[i] += (self.target[i] - self.gain[i]) / self.left as f32;
            }
            self.left -= 1;
        }
        let sum = std::mem::take(&mut self.sum);
        let out = [sum[0] * self.gain[0], sum[1] * self.gain[1]];
        self.peak = [
            self.peak[0].max(out[0].abs()),
            self.peak[1].max(out[1].abs()),
        ];
        out
    }
}
pub(crate) struct Strips(Vec<Strip>);
impl Strips {
    pub fn new(desk: &Desk) -> Self {
        let strips = desk.gains.iter().map(read).map(|gain| Strip {
            sum: [0.; 2],
            gain,
            target: gain,
            left: 0,
            peak: [0.; 2],
        });
        Self(strips.collect())
    }
    /// Kanalzug eines Tons, unbekannte gehen direkt in die Summe.
    pub fn index(&self, channel: u16) -> usize {
        usize::from(channel).min(self.0.len() - 1)
    }
    pub fn load(&mut self, desk: &Desk) {
        for (strip, gains) in self.0.iter_mut().zip(&desk.gains) {
            let wanted = read(gains);
            if wanted != strip.target {
                strip.target = wanted;
                strip.left = GLIDE;
            }
        }
    }
    pub fn add(&mut self, index: usize, (left, right): (f32, f32)) {
        self.0[index].sum[0] += left;
        self.0[index].sum[1] += right;
    }
    /// Ein Frame hinter dem Summenregler.
    pub fn mix(&mut self) -> [f32; 2] {
        let last = self.0.len() - 1;
        for i in 0..last {
            let [left, right] = self.0[i].take();
            self.add(last, (left, right));
        }
        self.0[last].take().map(limit)
    }
    pub fn store(&mut self, desk: &Desk) {
        for (strip, peaks) in self.0.iter_mut().zip(&desk.peaks) {
            for (own, shared) in strip.peak.iter_mut().zip(peaks) {
                // Positive Zahlen ordnen sich wie ihre Bitmuster.
                shared.fetch_max(std::mem::take(own).to_bits(), Relaxed);
            }
        }
    }
}
/// Fängt nur Spitzen über dem Knie weich ab, darunter bleibt alles linear.
fn limit(x: f32) -> f32 {
    let over = x.abs() - KNEE;
    if over <= 0. {
        return x;
    }
    let room = 1. - KNEE;
    (KNEE + room * over / (room + over)).copysign(x)
}
