//! Compact harmonic piano preview. All storage and pitch coefficients are
//! prepared on the control thread. Rendering uses fixed-size voice slots.
#![forbid(unsafe_code)]
use std::f64::consts::TAU;
use velin_playback::{RATE, Timeline};

const VOICES: usize = 96;
const RELEASE: u64 = 1440;
const ATTACK: u64 = 192;
#[derive(Clone, Copy, Default)]
struct Voice {
    start: u64,
    end: u64,
    sine: f64,
    cosine: f64,
    ds: f64,
    dc: f64,
    gain: f32,
    left: f32,
    right: f32,
}
impl Voice {
    fn sample(&mut self, frame: u64) -> (f32, f32) {
        let s = self.sine as f32;
        let c = self.cosine as f32;
        (self.sine, self.cosine) = (
            self.sine * self.dc + self.cosine * self.ds,
            self.cosine * self.dc - self.sine * self.ds,
        );
        let attack = (frame - self.start).min(ATTACK) as f32 / ATTACK as f32;
        let release = (self.end - frame).min(RELEASE) as f32 / RELEASE as f32;
        let tone = s * (1. + 0.48 * c + 0.12 * (4. * c * c - 1.));
        let out = tone * self.gain * attack * release;
        self.gain *= 0.999982;
        (out * self.left, out * self.right)
    }
}

pub struct Player {
    queue: Vec<Voice>,
    next: usize,
    active: [Voice; VOICES],
    count: usize,
    frames: Vec<u64>,
    frame: u64,
    end: u64,
}
impl Player {
    pub fn new(timeline: Timeline) -> Self {
        let mut queue = Vec::with_capacity(timeline.notes.len());
        for note in timeline.notes {
            let frequency = 440. * 2f64.powf((f64::from(note.midi) - 69.) / 12.);
            let (ds, dc) = (TAU * frequency / f64::from(RATE)).sin_cos();
            let pan = ((f32::from(note.midi) - 60.) / 96.).clamp(-0.4, 0.4);
            queue.push(Voice {
                start: note.start,
                end: note.end,
                sine: 0.,
                cosine: 1.,
                ds,
                dc,
                gain: 0.14 * f32::from(note.velocity) / 127.,
                left: 1. - pan,
                right: 1. + pan,
            });
        }
        Self {
            queue,
            next: 0,
            active: [Voice::default(); VOICES],
            count: 0,
            frames: timeline.frames,
            frame: 0,
            end: timeline.end,
        }
    }
    pub fn remaining(&self) -> u64 {
        self.end.saturating_sub(self.frame)
    }
    pub fn slot(&self) -> usize {
        self.frames
            .partition_point(|&f| f <= self.frame)
            .saturating_sub(1)
            .min(self.frames.len().saturating_sub(2))
    }
    /// Fill interleaved stereo frames. Any tail after the piece is silent.
    pub fn render(&mut self, buffer: &mut [f32]) -> usize {
        buffer.fill(0.);
        let n = (buffer.len() / 2).min(self.remaining() as usize);
        for pair in buffer[..2 * n].as_chunks_mut::<2>().0 {
            let mut j = 0;
            while j < self.count {
                if self.active[j].end <= self.frame {
                    self.count -= 1;
                    self.active[j] = self.active[self.count];
                } else {
                    j += 1;
                }
            }
            while self.next < self.queue.len() && self.queue[self.next].start <= self.frame {
                let voice = self.queue[self.next];
                self.next += 1;
                if self.count < VOICES && voice.end > self.frame {
                    self.active[self.count] = voice;
                    self.count += 1;
                }
            }
            for voice in &mut self.active[..self.count] {
                let (l, r) = voice.sample(self.frame);
                pair[0] += l;
                pair[1] += r;
            }
            for x in pair {
                *x /= 1. + x.abs();
            }
            self.frame += 1;
        }
        n
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use velin_playback::Note;
    fn player(velocity: u8) -> Player {
        Player::new(Timeline {
            frames: vec![0; 129],
            notes: vec![Note {
                midi: 69,
                start: 123,
                end: 6123,
                velocity,
            }],
            end: 6200,
        })
    }
    #[test]
    fn exact_boundaries_and_block_invariance() {
        let mut whole = vec![0.; 13000];
        assert_eq!(player(96).render(&mut whole), 6200);
        let mut blocks = vec![0.; 13000];
        let mut voice = player(96);
        for b in blocks.chunks_mut(256) {
            voice.render(b);
        }
        assert_eq!(blocks, whole);
        assert!(whole[..246].iter().chain(&whole[12246..]).all(|x| *x == 0.));
        assert!(whole.iter().all(|x| x.is_finite() && x.abs() < 1.));
        assert!(whole.iter().any(|x| x.abs() > 0.05));
        player(48).render(&mut blocks);
        let energy = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>();
        assert!(energy(&blocks) < energy(&whole) * 0.4);
    }
}
