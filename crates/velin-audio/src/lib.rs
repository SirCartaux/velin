//! Compact harmonic piano preview. All storage and pitch coefficients are
//! prepared on the control thread. Rendering uses fixed-size voice slots.
#![forbid(unsafe_code)]
mod desk;
pub use desk::Desk;
use desk::Strips;
use std::f64::consts::TAU;
use std::sync::Arc;
use velin_playback::{RATE, Timeline};

const VOICES: usize = 96;
const RELEASE: u64 = 1440;
const ATTACK: u64 = 192;
/// Frames from the attack of an fp to its quiet continuation.
const SETTLE: u32 = 4800;
/// Length of a metronome click.
const CLICK: u64 = 1200;
#[derive(Clone, Copy, Default)]
struct Voice {
    start: u64,
    end: u64,
    sine: f64,
    cosine: f64,
    ds: f64,
    dc: f64,
    gain: f32,
    /// Factor per frame and frames left until the level settles.
    fall: f32,
    falling: u32,
    left: f32,
    right: f32,
    /// Metronome click instead of a string.
    click: bool,
    /// Mixer strip.
    strip: usize,
}
impl Voice {
    fn sample(&mut self, frame: u64) -> (f32, f32) {
        let s = self.sine as f32;
        let c = self.cosine as f32;
        (self.sine, self.cosine) = (
            self.sine * self.dc + self.cosine * self.ds,
            self.cosine * self.dc - self.sine * self.ds,
        );
        if self.click {
            // 25 ms Sinus mit 1 ms Anstieg und linearem Abfall.
            let rise = (frame - self.start).min(48) as f32 / 48.;
            let fall = (self.end - frame) as f32 / CLICK as f32;
            let out = s * self.gain * rise * fall;
            return (out, out);
        }
        let attack = (frame - self.start).min(ATTACK) as f32 / ATTACK as f32;
        let release = (self.end - frame).min(RELEASE) as f32 / RELEASE as f32;
        let tone = s * (1. + 0.48 * c + 0.12 * (4. * c * c - 1.));
        let out = tone * self.gain * attack * release;
        self.gain *= 0.999982;
        if self.falling > 0 {
            self.falling -= 1;
            self.gain *= self.fall;
        }
        (out * self.left, out * self.right)
    }
}

pub struct Player {
    queue: Vec<Voice>,
    next: usize,
    active: [Voice; VOICES],
    count: usize,
    line: Timeline,
    frame: u64,
    end: u64,
    /// First voice behind the count-in and rounds already played.
    home: usize,
    round: u32,
    desk: Arc<Desk>,
    strips: Strips,
}
impl Player {
    /// Play through a desk whose controls may move meanwhile.
    pub fn new(mut timeline: Timeline, desk: Arc<Desk>) -> Self {
        let strips = Strips::new(&desk);
        let mut queue = Vec::with_capacity(timeline.notes.len() + timeline.clicks.len());
        for note in std::mem::take(&mut timeline.notes) {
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
                fall: (f32::from(note.settle.max(1)) / f32::from(note.velocity.max(1)))
                    .min(1.)
                    .powf(1. / SETTLE as f32),
                falling: if note.settle < note.velocity {
                    SETTLE
                } else {
                    0
                },
                left: 1. - pan,
                right: 1. + pan,
                click: false,
                strip: strips.index(note.channel),
            });
        }
        for &(start, frequency) in &timeline.clicks {
            let (ds, dc) = (TAU * frequency / f64::from(RATE)).sin_cos();
            queue.push(Voice {
                start,
                end: start + CLICK,
                cosine: 1.,
                ds,
                dc,
                gain: 1.,
                click: true,
                strip: strips.index(timeline.click_channel),
                ..Voice::default()
            });
        }
        queue.sort_by_key(|v| v.start);
        let home = queue.partition_point(|v| v.start < timeline.lead);
        Self {
            queue,
            next: 0,
            active: [Voice::default(); VOICES],
            count: 0,
            frame: 0,
            end: timeline.end,
            line: timeline,
            home,
            round: 0,
            desk,
            strips,
        }
    }
    /// Frames left, without end while looping.
    pub fn remaining(&self) -> u64 {
        if self.line.cycle.is_some() {
            return u64::MAX;
        }
        self.end.saturating_sub(self.frame)
    }
    /// Start the next round. Sums of exact lengths keep long loops in time.
    fn rewind(&mut self, length: f64) {
        self.round = self.round.wrapping_add(1);
        let edge = |round: u32| (f64::from(round) * length).round_ties_even() as u64;
        self.frame = self.line.lead;
        self.end = self.line.lead + (edge(self.round + 1) - edge(self.round)).max(1);
        self.next = self.home;
        self.count = 0;
    }
    pub fn slot(&self) -> usize {
        self.line.slot(self.frame)
    }
    /// Fill interleaved stereo frames. Any tail after the piece is silent.
    pub fn render(&mut self, buffer: &mut [f32]) -> usize {
        buffer.fill(0.);
        let n = (buffer.len() / 2).min(usize::try_from(self.remaining()).unwrap_or(usize::MAX));
        self.strips.load(&self.desk);
        for pair in buffer[..2 * n].as_chunks_mut::<2>().0 {
            if let Some(length) = self.line.cycle
                && self.frame >= self.end
            {
                self.rewind(length);
            }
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
                let sample = voice.sample(self.frame);
                self.strips.add(voice.strip, sample);
            }
            *pair = self.strips.mix();
            self.frame += 1;
        }
        self.strips.store(&self.desk);
        n
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use velin_playback::Note;
    fn player(velocity: u8) -> Player {
        fading(velocity, velocity)
    }
    fn fading(velocity: u8, settle: u8) -> Player {
        Player::new(
            Timeline {
                frames: vec![0; 129],
                spans: vec![(0, 0)],
                notes: vec![Note {
                    midi: 69,
                    start: 123,
                    end: 6123,
                    velocity,
                    settle,
                    channel: 0,
                }],
                end: 6200,
                ..Timeline::default()
            },
            Arc::new(Desk::new(&[[1.; 2]; 2])),
        )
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
    /// MS-134: Dem kräftigen Ansatz folgt ein leiserer Verlauf.
    #[test]
    fn forte_piano_settles_after_its_attack() {
        let energy = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>();
        let render = |mut player: Player| {
            let mut buffer = vec![0.; 13000];
            player.render(&mut buffer);
            (energy(&buffer[..2000]), energy(&buffer[11000..12000]))
        };
        let (loud, soft, both) = (
            render(player(96)),
            render(player(48)),
            render(fading(96, 48)),
        );
        assert!(both.0 > 3. * soft.0 && both.0 < loud.0);
        assert!(both.1 < 1.1 * soft.1);
    }
}
