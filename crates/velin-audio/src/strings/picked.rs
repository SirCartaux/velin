//! Gitarren. Jede Saite trägt immer nur einen Ton: Ein neuer Anschlag beendet
//! den alten, und die Hand streicht nacheinander über die Saiten.
use super::{Attack, Bowed, Kind, LAYERS, OWN, Part, Seat, Take, chance, damped, mixed};
use velin_playback::{Note, RATE};

/// Zeit zwischen zwei Saiten eines geschriebenen Akkords.
const SWEEP: f64 = 0.0065;
/// So lange darf eine Saite nach ihrem Ende bis zum nächsten Anschlag
/// weiterklingen, statt vorher zu verstummen.
const BRIDGE: u64 = RATE as u64 / 12;

/// Schläge, die enger beieinander liegen, sind ein Zug über die Saiten.
const TOGETHER: u64 = RATE as u64 / 40;

/// Was eine Note von den anderen auf ihrer Saite weiß.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Stroke {
    /// Frames, um die ihre Saite nach der ersten des Akkords klingt.
    pub late: u64,
    /// Saiten, auf die sich die Kraft dieses Zugs verteilt, 0 ohne Angabe.
    pub along: u8,
    /// Nächster Anschlag auf derselben Saite.
    pub next: Option<u64>,
    /// Die Saite klingt bis zu diesem Ton noch vom vorigen.
    pub warm: bool,
    /// Der wievielte Anschlag dieser Saite, für wechselnde Aufnahmen.
    pub turn: usize,
}
/// Anschläge aller Noten in ihrer Reihenfolge, ohne Gitarre leere.
pub(crate) fn strokes(notes: &[Note], seats: &[Seat]) -> Vec<Stroke> {
    let mut all = vec![Stroke::default(); notes.len()];
    for seat in seats.iter().filter(|s| s.attack.guitar()) {
        let own = |i: &usize| notes[*i].channel == seat.channel;
        let mut order: Vec<_> = (0..notes.len()).filter(own).collect();
        // Tiefe Saiten zuerst, so geht ein Abschlag darüber.
        order.sort_by_key(|&i| (notes[i].start, std::cmp::Reverse(notes[i].pick.string)));
        for chord in order.chunk_by(|&a, &b| notes[a].start == notes[b].start) {
            if chord.len() < 3 {
                continue;
            }
            let shortest = chord.iter().map(|&i| notes[i].end - notes[i].start);
            let room = shortest.min().unwrap_or(0) / (2 * chord.len() as u64);
            let step = ((SWEEP * f64::from(RATE)) as u64).min(room);
            for (k, &i) in (0_u64..).zip(chord) {
                all[i].late = k * step;
            }
        }
        order.sort_by_key(|&i| notes[i].start + all[i].late);
        let begin: Vec<_> = (0..notes.len())
            .map(|i| notes[i].start + all[i].late)
            .collect();
        let near =
            |&a: &usize, &b: &usize| begin[b] - begin[a] < TOGETHER && notes[a].pick.string > 0;
        for sweep in order.chunk_by(near) {
            let along = u8::try_from(sweep.len()).unwrap_or(u8::MAX);
            for &i in sweep {
                all[i].along = along;
            }
        }
        let mut last: [Option<(usize, usize)>; 16] = [None; 16];
        for i in order {
            let string = usize::from(notes[i].pick.string);
            if string == 0 {
                continue;
            }
            let start = notes[i].start + all[i].late;
            let Some(place) = last.get_mut(string) else {
                continue;
            };
            if let Some((before, turn)) = *place {
                all[before].next = Some(start);
                all[i].warm =
                    notes[before].end.saturating_add(BRIDGE) >= start && !notes[before].pick.dead;
                all[i].turn = turn + 1;
            }
            *place = Some((i, all[i].turn));
        }
    }
    all
}
impl Seat {
    /// Aufnahme einer Saite. Nah am Ton zählt am meisten, dann dieselbe Saite.
    fn string(&self, kind: Kind, layer: u8, key: f64, string: u8, turn: usize) -> Option<&Take> {
        let cost = |t: &Take| {
            let away = match (t.string, string) {
                (0, _) | (_, 0) => 0.,
                (a, b) => 0.9 * f64::from(a.abs_diff(b)),
            };
            (f64::from(t.root) - key).abs() + away
        };
        let near = (0..LAYERS).filter(|&l| !self.set.layer(kind, l).is_empty());
        let own = self
            .set
            .layer(kind, near.min_by_key(|l| l.abs_diff(layer))?);
        let best = own.iter().min_by(|a, b| cost(a).total_cmp(&cost(b)))?;
        // Fassungen desselben Tons sind kaum verschieden gestimmt.
        let same = |t: &&Take| (t.root - best.root).abs() < 0.4 && t.string == best.string;
        let count = own.iter().filter(same).count();
        own.iter().filter(same).nth(turn % count.max(1))
    }
    /// Stimmen eines gezupften Tons.
    pub(crate) fn pluck(
        &self,
        note: &Note,
        offset: f64,
        stroke: Stroke,
        emit: &mut dyn FnMut(Part),
    ) {
        let rate = f64::from(RATE);
        let frames = |seconds: f64| (seconds * rate) as u64;
        let pick = note.pick;
        let key = f64::from(note.midi) + offset;
        let seed = note.start ^ u64::from(note.midi) << 40 ^ u64::from(pick.string) << 48;
        // Keine Hand trifft jede Saite gleich stark und genau zugleich.
        let force = (f32::from(note.velocity) / 127.) * (0.94 + 0.1 * chance(seed ^ 1) as f32);
        let force = if note.bow.accent { force * 1.06 } else { force }.min(1.);
        let start = note.start + stroke.late + frames(0.0016 * chance(seed ^ 2));
        let mute = damped(note) || note.color.program == Some(28);
        let mut end = if note.rings { u64::MAX } else { note.end };
        // Eine neu angeschlagene Saite verliert ihren alten Ton.
        let next = stroke.next.filter(|&n| n <= end.saturating_add(BRIDGE));
        end = next.unwrap_or(end).max(start + frames(0.02));
        if mute {
            end = end.min(start + frames(0.07));
        }
        let hold = if end == u64::MAX { end } else { end - start };
        // Wer über alle Saiten streicht, trifft jede einzelne schwächer.
        let share = f32::from(stroke.along.max(1)).powf(-0.36);
        let turn = stroke.turn + usize::from(pick.string);
        let kind = if pick.dead { Kind::Dead } else { Kind::Plucked };
        let count = |kind| {
            let own = (0..LAYERS)
                .rev()
                .find(|&l| !self.set.layer(kind, l).is_empty());
            own.map_or(1, |l| l + 1)
        };
        let layers = count(kind);
        let layer = mixed(force, layers, false).round() as u8;
        // Gedämpft zählt die Saite, nicht der gegriffene Bund.
        let wanted = match pick.dead {
            true => key - f64::from(pick.fret),
            false => key,
        };
        let Some(take) = self.string(kind, layer, wanted, pick.string, turn) else {
            return;
        };
        let by = match pick.dead {
            // Weiter oben klopft die Saite kürzer und heller.
            true => 0.12 * f64::from(pick.fret.min(12)) + 0.5 * (chance(seed ^ 3) - 0.5),
            false => key - f64::from(take.root) + 0.05 * (chance(seed ^ 3) - 0.5),
        };
        let side = match pick.string {
            0 => 0.,
            string => 0.035 * (3.5 - f32::from(string.min(6))),
        };
        let plain = |take: &Take, by: f64, gain: f32| {
            let mut tone = Bowed::hit(
                take,
                note,
                by,
                hold,
                force,
                gain * share * self.gain,
                layers,
            );
            tone.sides = [1. - side, 1. + side];
            // Hohe Bünde verkürzen die Saite, sie klingt runder.
            tone.tilt = 1. - 0.012 * f32::from(pick.fret.min(20));
            tone
        };
        if pick.dead {
            let mut tone = plain(take, by, 0.62);
            // Der Anschlag ist schon kurz, nur ein neuer schneidet ihn ab.
            tone.hold = next.map_or(u64::MAX, |n| n.saturating_sub(start).max(1));
            tone.whole = tone.hold;
            tone.fall = frames(0.012) as u32;
            (tone.glide, tone.curve) = (0., None);
            emit(Part { start, tone });
            return;
        }
        let mut tone = plain(take, by, 0.6);
        if !note.bow.from {
            tone.touch = 0.17 * (chance(seed ^ 9) as f32 - 0.5);
        }
        if note.bow.from && stroke.warm {
            // Unter einem Bogen schlägt nur ein Finger der linken Hand auf.
            tone.at = f64::from(take.body) + 0.004 * OWN;
            tone.rise = frames(0.006) as u32;
            tone.gain *= 0.78;
        }
        if mute {
            tone.fall = frames(0.17) as u32;
            tone.tilt *= 0.4;
            tone.gain *= 1.15;
        } else if next == Some(end) {
            tone.fall = frames(0.014) as u32;
        }
        if self.attack == Attack::TwelveString {
            // Vier tiefe Chöre mit Oktavsaite, H und hohes E im Einklang.
            // Bei fehlender Saitenzuordnung nach der üblichen offenen Lage.
            let high = if pick.string == 0 {
                note.midi < 59
            } else {
                pick.string >= 3
            };
            // Der gemeinsame Griff verstimmt beide Saiten gleich.
            let above = f64::from(take.root) + by + if high { 12. } else { 0. };
            if let Some(other) = self.string(kind, layer, above, 0, turn + 1) {
                let lag = frames(0.001 + 0.0018 * chance(seed ^ 5));
                let cents = 2.5 + 2. * chance(seed ^ 6);
                let by = above - f64::from(other.root) + cents / 100.;
                let mut pair = plain(other, by, 0.6);
                pair.hold = if hold == u64::MAX {
                    hold
                } else {
                    hold.saturating_sub(lag).max(1)
                };
                pair.whole = pair.hold;
                pair.fall = tone.fall;
                pair.tilt = tone.tilt;
                pair.rise = tone.rise;
                if tone.rise > 0 {
                    pair.at = f64::from(other.body) + 0.004 * OWN;
                }
                tone.gain *= 0.76;
                pair.gain = tone.gain * if high { 0.66 } else { 0.85 };
                emit(Part {
                    start: start + lag,
                    tone: pair,
                });
            }
        }
        emit(Part { start, tone });
        // Beim Loslassen streift der Finger die Saite, je leiser der Ton
        // schon ist, desto weniger.
        let long = hold as f64 / rate;
        if next.is_none()
            && !mute
            && hold < u64::MAX
            && long > 0.12
            && let Some(take) = self.string(Kind::Lift, 0, key, 0, turn)
        {
            let gain = 0.5 * (-long / 2.5).exp() as f32;
            let mut tone = plain(take, key - f64::from(take.root), gain);
            (tone.hold, tone.whole) = (u64::MAX, u64::MAX);
            (tone.glide, tone.curve) = (0., None);
            emit(Part { start: end, tone });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Set;
    use super::*;
    use std::sync::Arc;
    use velin_playback::{Bow, Pick};

    /// Je Saite ein reiner Ton, dazu ein gedämpfter Anschlag.
    fn seat() -> Seat {
        let mut data = Vec::new();
        let mut takes = Vec::new();
        for (kind, root, string) in [
            (Kind::Plucked, 40., 6),
            (Kind::Plucked, 45., 5),
            (Kind::Plucked, 45., 6),
            (Kind::Dead, 45., 0),
            (Kind::Lift, 45., 0),
        ] {
            let start = data.len();
            let step = 440. * 2f64.powf((root - 69.) / 12.) / OWN * std::f64::consts::TAU;
            let tone = (0..88_200).map(|i| (f64::from(i) * step).sin() * 8000.);
            data.extend(tone.map(|v| v as i16));
            takes.push(Take {
                kind,
                layer: 0,
                plain: true,
                string,
                wide: 1,
                root: root as f32,
                start,
                len: 88_200,
                body: 200,
                cycle: None,
            });
        }
        Seat {
            channel: 0,
            set: Arc::new(Set::new(data, takes)),
            desk: 0,
            group: false,
            attack: Attack::Guitar,
            place: (0, 1),
            gain: 1.,
        }
    }
    fn note(start: u64, end: u64, midi: u8, string: u8) -> Note {
        Note {
            start,
            end,
            midi,
            velocity: 100,
            settle: 100,
            channel: 0,
            staff: 0,
            rings: false,
            glide: 0,
            bend: None,
            color: velin_playback::Color::default(),
            bow: Bow::default(),
            pick: Pick {
                string,
                fret: 0,
                dead: false,
            },
        }
    }
    fn parts(seat: &Seat, note: &Note, stroke: Stroke) -> Vec<Part> {
        let mut all = Vec::new();
        seat.pluck(note, 0., stroke, &mut |p| all.push(p));
        all
    }
    /// Frames, die ein Ton hörbar bleibt.
    fn length(seat: &Seat, part: &Part) -> usize {
        let mut tone = part.tone;
        std::iter::from_fn(|| tone.next(&seat.set)).count()
    }

    #[test]
    fn a_chord_sweeps_from_the_low_string() {
        let seat = seat();
        let chord = [
            note(0, 48_000, 52, 4),
            note(0, 48_000, 40, 6),
            note(0, 48_000, 47, 5),
        ];
        let all = strokes(&chord, std::slice::from_ref(&seat));
        assert_eq!(all[1].late, 0);
        assert!(all[2].late > 0 && all[0].late == 2 * all[2].late);
        // Zwei Töne zupfen zwei Finger zugleich.
        let two = strokes(&chord[..2], std::slice::from_ref(&seat));
        assert!(two.iter().all(|s| s.late == 0));
        // Sechs Saiten klingen lauter als eine, aber keine sechsmal so laut.
        assert!(all.iter().all(|s| s.along == 3));
        let loud = |stroke| parts(&seat, &chord[1], stroke)[0].tone.gain;
        assert!(loud(all[1]) < loud(Stroke::default()));
        assert!(3. * loud(all[1]) > 1.5 * loud(Stroke::default()));
        // Sehr kurze Akkorde bleiben beisammen.
        let brief = chord.map(|n| Note { end: 600, ..n });
        let all = strokes(&brief, std::slice::from_ref(&seat));
        assert!(all.iter().all(|s| s.late <= 200));
    }
    #[test]
    fn a_new_stroke_ends_the_old_tone_of_its_string() {
        let seat = seat();
        let line = [
            note(0, 40_000, 45, 5),
            note(20_000, 60_000, 47, 5),
            note(30_000, 60_000, 40, 6),
        ];
        let all = strokes(&line, std::slice::from_ref(&seat));
        assert_eq!(all[0].next, Some(20_000));
        assert_eq!((all[1].next, all[2].next), (None, None));
        assert!(all[1].warm && !all[2].warm);
        let first = parts(&seat, &line[0], all[0]);
        // Kein Griffgeräusch, der nächste Ton löst diesen sofort ab.
        assert_eq!(first.len(), 1);
        let end = first[0].start as usize + length(&seat, &first[0]);
        assert!((20_000..21_500).contains(&end), "{end}");
        let last = parts(&seat, &line[1], all[1]);
        assert_eq!(last.len(), 2);
        assert_eq!(last[1].start, 60_000);
    }
    #[test]
    fn every_string_has_its_own_recording() {
        let seat = seat();
        let start = |string| {
            let own = note(0, 9_000, 45, string);
            parts(&seat, &own, Stroke::default())[0].tone.start
        };
        assert_ne!(start(5), start(6));
    }
    #[test]
    fn twelve_strings_pair_octaves_and_unisons_with_one_release() {
        let mut own = seat();
        own.attack = Attack::TwelveString;
        for (string, midi, octave) in [(6, 40, 2.), (3, 55, 2.), (2, 59, 1.), (1, 64, 1.)] {
            let n = note(0, 24_000, midi, string);
            let mut chord = parts(&own, &n, Stroke::default());
            assert_eq!(chord.len(), 3); // zwei Saiten und ein Griffgeräusch
            chord.sort_by_key(|p| p.start);
            let pitch = |p: &Part| {
                let t = own
                    .set
                    .takes
                    .iter()
                    .find(|t| t.start == p.tone.start)
                    .unwrap();
                2f64.powf(f64::from(t.root) / 12.) * p.tone.base
            };
            assert!((pitch(&chord[1]) / pitch(&chord[0]) - octave).abs() < 0.007);
            assert!((48..=135).contains(&(chord[1].start - chord[0].start)));
            assert_eq!(chord[1].start + chord[1].tone.hold, 24_000);
            assert_eq!(chord[2].start, 24_000);
        }
    }

    /// Ein Kreuz klopft kurz auf der Saite, gleich in welchem Bund.
    #[test]
    fn a_cross_strikes_the_muted_string() {
        let seat = seat();
        let mut own = note(0, 9_000, 52, 5);
        own.pick.fret = 7;
        let open = parts(&seat, &own, Stroke::default());
        own.pick.dead = true;
        let dead = parts(&seat, &own, Stroke::default());
        assert_eq!(dead.len(), 1);
        assert_ne!(open[0].tone.start, dead[0].tone.start);
        // Der Handballen lässt einen Ton übrig, aber nur kurz.
        own.pick.dead = false;
        own.end = 90_000;
        own.color.program = Some(28);
        let palm = parts(&seat, &own, Stroke::default());
        assert!(length(&seat, &palm[0]) < 12_500);
    }
}
