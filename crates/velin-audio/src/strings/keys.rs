//! Anschläge ohne Schleife. Eine Taste, Saite oder Platte klingt aus
//! der Aufnahme heraus und folgt nach dem Anschlag keiner neuen Dynamik.
use super::{Attack, Bowed, Kind, OWN, Part, Seat, Take, chance, mixed};
use velin_playback::{Note, RATE};

impl Bowed {
    pub(super) fn hit(
        take: &Take,
        note: &Note,
        by: f64,
        hold: u64,
        force: f32,
        gain: f32,
        layers: u8,
    ) -> Self {
        let rate = f64::from(RATE);
        Self {
            start: take.start,
            wide: take.wide.into(),
            len: f64::from(take.len),
            cycle: None,
            at: 0.,
            base: OWN / rate * 2f64.powf(by / 12.),
            step: 0.,
            age: 0,
            hold,
            whole: hold,
            rise: 0,
            fall: RATE / 10,
            gone: 0,
            course: [force; 5],
            settle: None,
            layer: take.layer,
            layers,
            alone: true,
            group: false,
            speed: 0.,
            phase: 0.,
            depth: 0.,
            gain,
            sides: [1.; 2],
            level: 0.,
            grow: 0.,
            shine: 1.,
            tilt: 1.,
            touch: 0.,
            low: [0.; 2],
            joined: false,
            glide: f32::from(note.glide),
            curve: note.bend,
        }
    }
}

impl Seat {
    pub(super) fn strike(&self, note: &Note, offset: f64, turn: usize, emit: &mut dyn FnMut(Part)) {
        let key = f64::from(note.midi) + offset;
        let force = f32::from(note.velocity) / 127.;
        let layers = self.set.layers[Kind::Plucked as usize]
            .iter()
            .rposition(|l| l.1 > 0)
            .map_or(1, |l| l as u8 + 1);
        let layer = mixed(force, layers, false).round() as u8;
        let takes = self.set.layer(Kind::Plucked, layer);
        // Gleich gestimmte Wiederholungen derselben Taste, auch wenn die
        // gemessenen Grundfrequenzen der Aufnahmen leicht abweichen.
        let distance = |t: &Take| (f64::from(t.root.round()) - key).abs();
        let Some(best) = takes
            .iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        else {
            return;
        };
        let same = || takes.iter().filter(|t| t.root.round() == best.root.round());
        let index = turn.wrapping_add(usize::from(self.desk)) % same().count();
        let take = same().nth(index).unwrap_or(best);
        let hold = if note.rings || note.end == u64::MAX {
            u64::MAX
        } else {
            note.end.saturating_sub(note.start).max(1)
        };
        // Tiefe Klaviersaiten dämpfen langsamer, im Diskant fehlen die
        // Dämpfer. Harfensaiten und Metallplatten schwingen lange nach.
        let seconds = match self.attack {
            Attack::Piano if key >= 88. => 1.6,
            Attack::Piano => (0.155 - (key - 48.) * 0.002).clamp(0.075, 0.22),
            Attack::Harp => 0.85,
            Attack::Marimba => 0.45,
            Attack::Xylophone => 0.24,
            Attack::Glockenspiel => 1.65,
            _ => return,
        };
        let mut tone = Bowed::hit(
            take,
            note,
            key - f64::from(take.root),
            hold,
            force,
            0.73 * self.gain,
            layers,
        );
        // Leichter Unterschied zwischen den Händen beim Schlägelspiel
        // und den Fingern der Harfe. Der Einsatz selbst bleibt samplegenau.
        if self.attack != Attack::Piano {
            let hand = if turn.is_multiple_of(2) { -0.07 } else { 0.07 };
            let seed = note.start ^ u64::from(note.midi) << 40;
            tone.touch = hand + 0.08 * (chance(seed) as f32 - 0.5);
        }
        tone.fall = (seconds * f64::from(RATE)) as u32;
        if self.attack == Attack::Piano {
            let pan = ((key - 63.) / 225.).clamp(-0.2, 0.2) as f32;
            tone.sides = [1. - pan, 1. + pan];
        }
        emit(Part {
            start: note.start,
            tone,
        });
    }
}
