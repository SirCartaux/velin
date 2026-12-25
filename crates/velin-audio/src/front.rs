//! Ein Instrument steht vorn, zum Üben und Mitspielen. Lauter allein hilft
//! wenig, deshalb machen die anderen Platz: Sie treten zurück, kurz bevor es
//! einsetzt, geben die Lage frei, in der man es erkennt, und klingen etwas
//! ferner. In seinen Pausen sind sie wieder ganz da, so hört man, was vor dem
//! nächsten Einsatz geschieht.
use super::RATE;
use super::effect::{Band, Shape};
use velin_playback::Note;

/// So früh machen die anderen Platz, und so lange warten sie danach.
const BEFORE: u64 = RATE as u64 / 4;
const AFTER: u64 = RATE as u64 * 2 / 5;
/// Kürzere Lücken gelten nicht als Pause.
const GAP: u64 = RATE as u64;
/// Der Wechsel dauert 250 ms.
const GLIDE: f32 = 1. / (RATE as f32 / 4.);
/// Dezibel bei voller Tiefe: wie weit die anderen zurücktreten, wie viel sie
/// in der Lage des Instruments freigeben, was es dort gewinnt und wie viel
/// Höhen die Ferne nimmt.
const BACK: f32 = 4.5;
const ROOM: f32 = 5.;
const CLEAR: f32 = 3.;
const FAR: f32 = 3.;

/// Wunsch: dieser Zug steht vorn. Tiefe 1 ist deutlich, 0 lässt alles gleich.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Front {
    pub strip: u16,
    pub depth: f32,
}
pub(crate) struct Stage {
    own: usize,
    depth: f32,
    /// Abschnitte, in denen das Instrument spielt.
    spans: Vec<(u64, u64)>,
    next: usize,
    frame: u64,
    /// Anteil, zu dem die anderen Platz gemacht haben.
    level: f32,
    /// Je Zug Ferne und freigegebene Lage, beim eigenen nur die Lage.
    bands: Vec<[Band; 2]>,
}
/// Zusammenhängende Abschnitte mit Vorlauf und Nachlauf.
fn spans<'a>(notes: impl Iterator<Item = &'a Note>) -> Vec<(u64, u64)> {
    let mut all: Vec<_> = notes
        .map(|n| (n.start.saturating_sub(BEFORE), n.end.max(n.start) + AFTER))
        .collect();
    all.sort_unstable();
    let mut list: Vec<(u64, u64)> = Vec::new();
    for (start, end) in all {
        match list.last_mut() {
            Some(last) if start <= last.1 + GAP => last.1 = last.1.max(end),
            _ => list.push((start, end)),
        }
    }
    list
}
/// Lage, in der man ein Instrument aus anderen heraushört: die ersten
/// Obertöne über seiner mittleren Tonhöhe.
fn place(notes: &[&Note]) -> f32 {
    if notes.is_empty() {
        return 1500.;
    }
    let mean = notes.iter().map(|n| f32::from(n.midi)).sum::<f32>() / notes.len() as f32;
    (4. * 440. * 2f32.powf((mean - 69.) / 12.)).clamp(700., 3500.)
}
impl Stage {
    /// `strips` zählt alle Züge ohne die Summe.
    pub fn new(front: Front, notes: &[Note], strips: usize) -> Self {
        let own: Vec<_> = notes.iter().filter(|n| n.channel == front.strip).collect();
        let depth = front.depth.clamp(0., 2.);
        let place = place(&own);
        let bands = (0..strips).map(|i| {
            let mut pair = [Band::default(); 2];
            let mine = i == usize::from(front.strip);
            let (far, room) = if mine { (0., CLEAR) } else { (-FAR, -ROOM) };
            pair[0].tune(&Shape::High, 5000., 10. * far * depth);
            pair[1].tune(&Shape::Peak, place, 10. * room * depth);
            pair
        });
        Self {
            own: usize::from(front.strip),
            depth,
            spans: spans(own.into_iter()),
            next: 0,
            frame: 0,
            level: 0.,
            bands: bands.collect(),
        }
    }
    /// Bearbeitet die ersten `strips` Züge eines Blocks, danach geht die Zeit
    /// weiter. `sums` liefert den Klang eines Zugs vor seinem Regler.
    pub fn render<'a>(&mut self, sums: impl Iterator<Item = &'a mut [[f32; 2]]>, count: usize) {
        let (level, next) = (self.level, self.next);
        for (i, (sum, bands)) in sums.zip(&mut self.bands).enumerate() {
            // Jeder Zug geht denselben Weg durch die Zeit.
            (self.level, self.next) = (level, next);
            for (at, frame) in sum[..count].iter_mut().enumerate() {
                let now = self.frame + at as u64;
                while self.spans.get(self.next).is_some_and(|s| s.1 <= now) {
                    self.next += 1;
                }
                let playing = self.spans.get(self.next).is_some_and(|s| s.0 <= now);
                let goal = f32::from(u8::from(playing));
                self.level += (goal - self.level).clamp(-GLIDE, GLIDE);
                let gain = match i == self.own {
                    true => 1.,
                    false => 10_f32.powf(-BACK * self.depth * self.level / 20.),
                };
                for (side, x) in frame.iter_mut().enumerate() {
                    let far = bands[0].step(side, f64::from(*x));
                    let clear = bands[1].step(side, far);
                    let share = f64::from(self.level);
                    *x = (far + (clear - far) * share) as f32 * gain;
                }
            }
        }
        self.frame += count as u64;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const SECOND: u64 = RATE as u64;

    fn note(start: u64, end: u64, midi: u8, channel: u16) -> Note {
        Note {
            midi,
            start,
            end,
            velocity: 90,
            settle: 90,
            channel,
            staff: channel,
            rings: false,
            glide: 0,
            bend: None,
            color: velin_playback::Color::default(),
            bow: velin_playback::Bow::default(),
            pick: velin_playback::Pick::default(),
        }
    }
    #[test]
    fn short_gaps_are_no_rest() {
        let notes = [
            note(SECOND, 2 * SECOND, 60, 0),
            note(3 * SECOND, 4 * SECOND, 62, 0),
            note(9 * SECOND, 10 * SECOND, 64, 0),
        ];
        let list = spans(notes.iter());
        assert_eq!(
            list,
            [
                (SECOND - BEFORE, 4 * SECOND + AFTER),
                (9 * SECOND - BEFORE, 10 * SECOND + AFTER)
            ]
        );
    }
    /// Pegel eines Sinus nach dem Weg durch die Bühne, je Sekunde und Zug.
    fn levels(frequency: f64, block: usize) -> [Vec<f32>; 2] {
        let notes = [note(3 * SECOND, 6 * SECOND, 69, 0)];
        let front = Front {
            strip: 0,
            depth: 1.,
        };
        let mut stage = Stage::new(front, &notes, 2);
        let turn = std::f64::consts::TAU * frequency / f64::from(RATE);
        let mut out = [Vec::new(), Vec::new()];
        let total = 10 * RATE as usize;
        let mut at = 0;
        while at < total {
            let count = block.min(total - at);
            let wave: Vec<_> = (at..at + count)
                .map(|i| [(turn * i as f64).sin() as f32; 2])
                .collect();
            let mut sums = [wave.clone(), wave];
            stage.render(sums.iter_mut().map(|s| &mut s[..]), count);
            for (own, sum) in out.iter_mut().zip(sums) {
                own.extend(sum.iter().map(|f| f[0]));
            }
            at += count;
        }
        out.map(|own| {
            let seconds = own.chunks(RATE as usize);
            let half = |s: &[f32]| s[s.len() / 2..].iter().fold(0f32, |p, x| p.max(x.abs()));
            seconds.map(|s| 20. * half(s).log10()).collect()
        })
    }
    #[test]
    fn others_step_back_only_while_it_plays() {
        // In der Lage des Instruments (a¹, also 1760 Hz).
        let [own, others] = levels(1760., 480);
        for rest in [1, 8] {
            assert!(own[rest].abs() < 0.2, "{own:?}");
            assert!((-1. ..=0.1).contains(&others[rest]), "{others:?}");
        }
        assert!((own[4] - CLEAR).abs() < 0.4, "{own:?}");
        assert!((others[4] + BACK + ROOM).abs() < 1., "{others:?}");
        // Schon beim Einsatz ist Platz.
        assert!(others[3] < -8., "{others:?}");
        // Tiefe Töne der anderen tragen weiter.
        let [_, low] = levels(110., 480);
        assert!((low[4] + BACK).abs() < 0.4, "{low:?}");
    }
    #[test]
    fn the_size_of_a_block_changes_nothing() {
        let [a, b] = [levels(900., 512), levels(900., 77)];
        for (a, b) in a.iter().flatten().zip(b.iter().flatten()) {
            assert!((a - b).abs() < 1e-3);
        }
    }
}
