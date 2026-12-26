//! Stereo limiter at 48 kHz. A sustained overload and an isolated transient
//! need different recovery times. Only the detector is smoothed, never the audio.

const HOLD: usize = 7;
const WINDOW: usize = 9;
/// Centre the peak hold and the triangular smoothing window on the audio.
pub(super) const DELAY: usize = HOLD / 2 + WINDOW - 1;

#[derive(Default)]
struct Average {
    ring: [f32; WINDOW],
    at: usize,
    sum: f64,
}

impl Average {
    fn push(&mut self, value: f32) -> f32 {
        self.sum += f64::from(value) - f64::from(self.ring[self.at]);
        self.ring[self.at] = value;
        self.at = (self.at + 1) % WINDOW;
        (self.sum / WINDOW as f64) as f32
    }
}

#[derive(Default)]
pub(super) struct Limiter {
    delay: [[f32; 2]; DELAY],
    at: usize,
    peaks: [f32; HOLD],
    pub(super) reduction: f32,
    first: Average,
    second: Average,
    sustained: f32,
}

impl Limiter {
    pub(super) fn render(&mut self, sound: &mut [[f32; 2]], values: [f32; 4]) {
        let [threshold, ceiling, release, _] = values;
        let drive = 10_f32.powf(-threshold / 200.);
        let top = 10_f32.powf(ceiling / 200.);
        // 45 ms at the nominal rate. Scaling both terms changes the time
        // response without shifting the equilibrium at a steady input.
        let rate = 100. / (release * 2160.);
        for frame in sound {
            let input = frame.map(|x| {
                if x.is_finite() {
                    x.clamp(-1e10, 1e10) * drive
                } else {
                    0.
                }
            });
            let peak = input[0].abs().max(input[1].abs());
            let over = if peak > 1. { 20. * peak.log10() } else { 0. };

            // Integrate the remaining excess. A high density of peaks raises
            // the common floor. Near silence the last fraction recovers quickly.
            let excess = (over - self.sustained).max(0.);
            let recovery = self.sustained * (0.010 + 0.043 / (0.15 + self.sustained));
            self.sustained = (self.sustained + rate * (excess - recovery)).max(0.);
            if self.sustained < 1e-7 {
                self.sustained = 0.;
            }

            // Hold, then smooth the gain demand symmetrically around each peak.
            self.peaks.rotate_right(1);
            self.peaks[0] = over.max(self.sustained);
            let held = self.peaks.iter().copied().fold(0., f32::max);
            let cut = self.second.push(self.first.push(held));
            let dry = std::mem::replace(&mut self.delay[self.at], input);
            self.at = (self.at + 1) % DELAY;
            // A single-sample spike can exceed the smoothed envelope. Catch
            // it with a common gain as well, preserving the stereo image.
            let demand = dry[0].abs().max(dry[1].abs());
            let attenuation = demand.max(10_f32.powf(cut / 20.));
            self.reduction = self.reduction.max(attenuation);
            let gain = top / attenuation;
            *frame = dry.map(|x| (x * gain).clamp(-top, top));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Slot, effect::Unit};

    #[test]
    fn gain_below_threshold_and_linked_peak_across_a_block_boundary() {
        let slot = Slot::new(Kind::Limiter, true, &[-60, -10, 100]);
        let mut unit = Unit::new(&slot, None);
        let mut sound = [[0.08, -0.02]; 512];
        sound[128] = [1.2, -0.3];
        for part in sound.chunks_mut(128) {
            unit.render(part, &mut [[0.; 2]; 128]);
        }
        let top = 10_f32.powf(-1. / 20.);
        let boosted = 0.08 * 10_f32.powf(5. / 20.);
        assert_eq!(sound[..DELAY], [[0.; 2]; DELAY]);
        assert!((sound[DELAY][0] - boosted).abs() < 1e-6);
        assert!(sound[128 + DELAY - 3][0] < boosted);
        assert!((sound[128 + DELAY][0] - top).abs() < 1e-6);
        for [left, right] in sound {
            assert!(left.abs() <= top);
            assert_eq!(left, -4. * right);
        }
        unit.report(&slot);
        assert_eq!(slot.reduction(), 76);
        assert_eq!(slot.reduction(), 0);
    }

    #[test]
    fn limiting_is_independent_of_buffer_size_and_recovers_from_bad_input() {
        let mut input: Vec<_> = (0..4351)
            .map(|i| {
                let v = (i as f32 * 0.37).sin();
                [v, v * (i as f32 * 0.11).cos()]
            })
            .collect();
        input[23] = [f32::NAN, f32::INFINITY];
        input[43] = [f32::MAX, f32::MIN];
        let play = |block| {
            let mut sound = input.clone();
            let mut limiter = Limiter::default();
            for part in sound.chunks_mut(block) {
                limiter.render(part, [-300., -60., 100., 0.]);
            }
            sound
        };
        let sound = play(1);
        assert_eq!(sound, play(128));
        assert_eq!(sound, play(511));
        assert!(sound.iter().flatten().all(|v| v.abs() <= 10_f32.powf(-0.3)));
        assert!(sound.last().unwrap()[0].abs() > 0.001);
    }

    #[test]
    fn sustained_sound_recovers_slower_than_a_spike() {
        let after = |duration, release| {
            let mut sound = vec![[0.01; 2]; duration + 4800];
            sound[..duration].fill([0.8; 2]);
            Limiter::default().render(&mut sound, [-120., 0., release, 0.]);
            sound.last().unwrap()[0]
        };
        assert!(after(1, 100.) > 2. * after(24000, 100.));
        assert!(after(24000, 20.) > after(24000, 100.));
    }
}
