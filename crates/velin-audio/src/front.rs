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
/// So lange blendet ein Wechsel des Instruments oder der Tiefe: 60 ms.
const SWAP: f32 = 1. / (RATE as f32 * 0.06);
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
    /// Wer gerade vorn steht und wer es soll.
    now: Option<Front>,
    wanted: Option<Front>,
    /// Anteil der Bühne am Klang, 0 lässt ihn unberührt.
    share: f32,
    /// Je Zug, wann er spielt und in welcher Lage. Alles liegt bereit, damit
    /// der Audiothread beim Wechsel nur umschaltet.
    parts: Vec<(Vec<(u64, u64)>, f32)>,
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
    pub fn new(front: Option<Front>, notes: &[Note], strips: usize) -> Self {
        let mut own: Vec<Vec<&Note>> = vec![Vec::new(); strips];
        for note in notes {
            if let Some(list) = own.get_mut(usize::from(note.channel)) {
                list.push(note);
            }
        }
        let parts = own.iter().map(|n| (spans(n.iter().copied()), place(n)));
        let mut stage = Self {
            now: None,
            wanted: front,
            share: 0.,
            parts: parts.collect(),
            next: 0,
            frame: 0,
            level: 0.,
            bands: vec![[Band::default(); 2]; strips],
        };
        if front.is_some() {
            stage.swap();
            stage.share = 1.;
        }
        stage
    }
    /// Ein anderer Wunsch, auch mitten im Spielen.
    pub fn want(&mut self, front: Option<Front>) {
        self.wanted = front;
    }
    /// Stellt um, solange die Bühne nicht zu hören ist.
    fn swap(&mut self) {
        self.now = self.wanted;
        let Some(front) = self.now else { return };
        let Some((spans, place)) = self.parts.get(usize::from(front.strip)) else {
            (self.now, self.wanted) = (None, None);
            return;
        };
        let depth = front.depth.clamp(0., 2.);
        for (i, pair) in self.bands.iter_mut().enumerate() {
            let mine = i == usize::from(front.strip);
            let (far, room) = if mine { (0., CLEAR) } else { (-FAR, -ROOM) };
            pair[0].tune(&Shape::High, 5000., 10. * far * depth);
            pair[1].tune(&Shape::Peak, *place, 10. * room * depth);
        }
        self.next = spans.partition_point(|s| s.1 <= self.frame);
        let playing = spans.get(self.next).is_some_and(|s| s.0 < self.frame);
        self.level = f32::from(u8::from(playing));
    }
    /// Bearbeitet die ersten `count` Frames jedes Zugs ab der Stelle `start`.
    /// `sums` liefert den Klang eines Zugs vor seinem Regler.
    pub fn render<'a>(
        &mut self,
        sums: impl Iterator<Item = &'a mut [[f32; 2]]>,
        count: usize,
        start: u64,
    ) {
        let jumped = start != self.frame;
        self.frame = start + count as u64;
        if self.share == 0. && self.now != self.wanted {
            self.frame = start;
            self.swap();
            self.frame = start + count as u64;
        }
        let Some(front) = self.now else { return };
        let own = usize::from(front.strip);
        let depth = front.depth.clamp(0., 2.);
        let spans = &self.parts[own].0;
        if jumped {
            self.next = spans.partition_point(|s| s.1 <= start);
        }
        let aim = f32::from(u8::from(self.now == self.wanted));
        let (level, next, share) = (self.level, self.next, self.share);
        for (i, (sum, bands)) in sums.zip(&mut self.bands).enumerate() {
            // Jeder Zug geht denselben Weg durch die Zeit.
            (self.level, self.next, self.share) = (level, next, share);
            for (at, frame) in sum[..count].iter_mut().enumerate() {
                let now = start + at as u64;
                while spans.get(self.next).is_some_and(|s| s.1 <= now) {
                    self.next += 1;
                }
                let playing = spans.get(self.next).is_some_and(|s| s.0 <= now);
                let goal = f32::from(u8::from(playing));
                self.level += (goal - self.level).clamp(-GLIDE, GLIDE);
                self.share += (aim - self.share).clamp(-SWAP, SWAP);
                let gain = match i == own {
                    true => 1.,
                    false => 10_f32.powf(-BACK * depth * self.level / 20.),
                };
                for (side, x) in frame.iter_mut().enumerate() {
                    let far = bands[0].step(side, f64::from(*x));
                    let clear = bands[1].step(side, far);
                    let wet = (far + (clear - far) * f64::from(self.level)) as f32 * gain;
                    *x = match self.share {
                        1. => wet,
                        share => *x + (wet - *x) * share,
                    };
                }
            }
        }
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
        let mut stage = Stage::new(Some(front), &notes, 2);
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
            stage.render(sums.iter_mut().map(|s| &mut s[..]), count, at as u64);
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
    /// Der Mischer schaltet mitten im Spielen, ohne zu knacken.
    #[test]
    fn it_steps_up_and_back_while_playing() {
        let notes = [note(0, 20 * SECOND, 69, 0), note(0, 20 * SECOND, 57, 1)];
        let mut stage = Stage::new(None, &notes, 2);
        let run = |stage: &mut Stage, from: u64| {
            let mut last = [[0.; 2]; 2];
            for block in 0..100 {
                let at = from + block * 480;
                let mut sums = [vec![[0.5f32; 2]; 480], vec![[0.5f32; 2]; 480]];
                stage.render(sums.iter_mut().map(|s| &mut s[..]), 480, at);
                for (sum, last) in sums.iter().zip(&mut last) {
                    for frame in sum {
                        let step = (frame[0] - last[0]).abs();
                        assert!(last[0] == 0. || step < 2e-3, "{step}");
                        *last = *frame;
                    }
                }
            }
            last.map(|l| 20. * (l[0] / 0.5).log10())
        };
        assert_eq!(run(&mut stage, 0), [0.; 2]);
        let front = |strip, depth| Some(Front { strip, depth });
        stage.want(front(0, 1.));
        let [own, other] = run(&mut stage, SECOND);
        assert!(
            own.abs() < 0.1 && (other + BACK).abs() < 0.1,
            "{own} {other}"
        );
        // Ein anderes Instrument, eine andere Tiefe und ein Sprung zurück.
        stage.want(front(1, 1.6));
        let [other, own] = run(&mut stage, 0);
        assert!(
            own.abs() < 0.1 && (other + 1.6 * BACK).abs() < 0.1,
            "{own} {other}"
        );
        stage.want(None);
        assert_eq!(run(&mut stage, 5 * SECOND), [0.; 2]);
        // Ein unbekannter Zug ändert nichts.
        stage.want(front(9, 1.));
        assert_eq!(run(&mut stage, 6 * SECOND), [0.; 2]);
    }
}
