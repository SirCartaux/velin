//! Aufnahmen für einzelne Musiker. Das eigene Instrument steht vorn, fehlt zum
//! Mitspielen oder klingt allein. Ein Wunsch gilt für die nächste Ausgabe und
//! ändert nichts an der Partitur.
use super::mixer;
use super::*;
use velin_audio::Front;
use velin_model::{MixerTarget, MixerTrack};
use velin_playback::{Note, Timeline};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Mode {
    #[default]
    Front,
    Without,
    Alone,
}
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default)]
pub(super) struct Practice {
    /// Nummer des Instruments, ohne sie klingt alles wie im Mischer.
    pub part: Option<usize>,
    mode: Mode,
    /// Wie deutlich es vorn steht, in Prozent.
    depth: u16,
    /// Zählt vor dem Stück und vor Einsätzen nach langen Pausen.
    pub cues: bool,
}
/// Halbe Breite der Bühne. In ihrer Mitte bleibt Platz für das Instrument.
const WIDE: f64 = 60.;
const FREE: f64 = 25.;
/// Metronom in Dezibel, wenn es sonst nicht zu hören wäre.
const COUNT: i64 = -12;

impl Practice {
    /// Das Instrument steht beim Hören vorn, so wie in einer Übefassung.
    pub fn ahead(part: usize, depth: u16) -> Self {
        Self {
            part: Some(part),
            depth,
            ..Self::default()
        }
    }
    /// Der Zug, der auf der Bühne vorn steht.
    pub fn front(self) -> Option<Front> {
        let strip = self.part.filter(|_| self.mode == Mode::Front)?;
        Some(Front {
            strip: u16::try_from(strip).ok()?,
            depth: f32::from(self.depth.min(200)) / 100.,
        })
    }
    /// Stellt den Mischer für diese eine Ausgabe um.
    pub fn arrange(self, list: &mut [MixerTrack]) -> Result<()> {
        if self.cues {
            let click = list.iter_mut();
            for track in click.filter(|t| t.target == MixerTarget::Metronome) {
                track.muted = false;
                track.volume_decibels = track.volume_decibels.max(Rational64::new(COUNT, 1)?);
            }
        }
        let Some(own) = self.part else { return Ok(()) };
        if !list
            .get(own)
            .is_some_and(|t| matches!(t.target, MixerTarget::Instrument { .. }))
        {
            return Err("Dieses Instrument gibt es nicht.".into());
        }
        // Solo gilt beim Hören, hier zählt nur der Wunsch.
        let mut seat = 0;
        let sits = |t: &MixerTrack| matches!(t.target, MixerTarget::Instrument { .. });
        let others = list.iter().filter(|t| sits(t)).count() - 1;
        for (i, track) in list.iter_mut().enumerate() {
            if !mixer::plays(track) {
                continue;
            }
            track.solo = false;
            match self.mode {
                Mode::Alone => track.muted = i != own,
                Mode::Without => track.muted |= i == own,
                Mode::Front => {
                    let depth = f64::from(self.depth.min(200)) / 100.;
                    let hall = mixer::number(track.hall_decibels.unwrap_or(mixer::usual()?));
                    let (level, share);
                    if i == own {
                        track.muted = false;
                        track.pan = Rational64::new(0, 1)?;
                        (level, share) = (2.5 * depth, -5. * depth);
                    } else {
                        (level, share) = (-1.5 * depth, 4. * depth);
                        // Wer schon einen Platz hat, behält ihn.
                        if sits(track) && mixer::number(track.pan).abs() < FREE {
                            let at = place(seat, others) * depth.min(1.);
                            track.pan = Rational64::new(at.round() as i64, 1)?;
                        }
                        seat += 1;
                    }
                    let level = mixer::number(track.volume_decibels) + level;
                    track.volume_decibels = Rational64::new((level * 10.).round() as i64, 10)?;
                    // Ein abgeschalteter Hall bleibt aus.
                    if hall > -60. {
                        let hall = ((hall + share) * 10.).round() as i64;
                        track.hall_decibels = Some(Rational64::new(hall.clamp(-590, 120), 10)?);
                    }
                }
            }
        }
        Ok(())
    }
}
/// Sitzplatz von links nach rechts, die Mitte bleibt frei.
fn place(seat: usize, others: usize) -> f64 {
    let part = match others {
        0 | 1 => 0.75,
        n => seat as f64 / (n - 1) as f64,
    };
    let at = WIDE * (2. * part - 1.);
    if at.abs() < FREE {
        // Wer in der Mitte säße, rückt abwechselnd zur Seite.
        return if seat.is_multiple_of(2) { -FREE } else { FREE };
    }
    at
}
/// Behält vom Klick nur, was einen Einsatz ankündigt: den Vorzähler und den
/// Takt vor jedem Einsatz nach mindestens zwei Takten Pause.
pub(super) fn announce(line: &mut Timeline, part: usize) {
    let mine = |n: &&Note| usize::from(n.channel) == part;
    let bars: Vec<u64> = line
        .clicks
        .iter()
        .filter(|c| c.1 > velin_playback::ACCENTED)
        .map(|c| c.0)
        .collect();
    let mut end = line.lead;
    let mut kept = vec![(0, line.lead)];
    // Die Noten stehen in der Reihenfolge ihres Beginns.
    for note in line.notes.iter().filter(mine) {
        let start = note.start;
        if start > end {
            let within = |c: &&u64| **c >= end.saturating_sub(BLUR) && **c + BLUR < start;
            let rest = bars.iter().filter(within).count();
            if rest >= 2 {
                let beats = |from: u64| {
                    let counted = line.clicks.iter();
                    counted
                        .filter(|c| c.0 >= from && c.0 + BLUR < start)
                        .count()
                };
                let from = bars.iter().filter(within).rev().find(|b| beats(**b) > 1);
                kept.extend(from.map(|from| (*from, start - BLUR)));
            }
        }
        end = end.max(note.end);
    }
    line.clicks
        .retain(|c| kept.iter().any(|k| (k.0..k.1).contains(&c.0)));
}
/// Gleichzeitig gemeinte Zeiten liegen höchstens so weit auseinander.
const BLUR: u64 = 1200;

#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = TickGrid::EIGHTH;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    /// Violine durchgehend, Bratsche erst im fünften Takt.
    fn duo() -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":6,"meter":"4/4","title":"Probe","ensemble":["violin","viola"]}),
        );
        for i in 0..24 {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":2*i*E,"pitch":4,"length":-2}),
            );
        }
        for i in 16..24 {
            ok(
                &mut e,
                json!({"op":"insert","staff":1,"slot":2*i*E,"pitch":-4,"length":-2}),
            );
        }
        e
    }
    fn sound(e: &mut Editor, wish: Value) -> Vec<f32> {
        let mut wish = wish;
        wish["op"] = "practice".into();
        ok(e, wish);
        let mut player = e.player(0, 1., None, true, Guests::default()).unwrap();
        let mut all = vec![0.; 2 * usize::try_from(player.remaining()).unwrap()];
        player.render(&mut all);
        all
    }
    fn power(part: &[f32]) -> f64 {
        part.iter().map(|x| f64::from(x * x)).sum()
    }
    /// Zwei Sekunden je Takt bei 120 Vierteln in der Minute.
    fn bar(all: &[f32], i: usize) -> &[f32] {
        &all[2 * 96_000 * i..2 * 96_000 * (i + 1)]
    }
    #[test]
    fn everybody_gets_an_own_mix() {
        let mut e = duo();
        let before = e.snapshot().unwrap();
        let mix = sound(&mut e, json!({"part":null}));
        // Allein und ohne ergänzen sich zum gewöhnlichen Klang.
        let alone = sound(&mut e, json!({"part":1,"mode":"alone"}));
        let without = sound(&mut e, json!({"part":1,"mode":"without"}));
        assert_eq!(power(bar(&alone, 1)), 0.);
        assert!(power(bar(&alone, 4)) > 0.);
        let apart = mix.iter().zip(&alone).zip(&without);
        assert!(
            apart
                .map(|((m, a), w)| (m - a - w).abs())
                .fold(0., f32::max)
                < 1e-3
        );
        // Vorn: In der Pause klingt die Violine fast wie sonst, beim Einsatz
        // der Bratsche tritt sie zurück.
        let front = sound(&mut e, json!({"part":1,"mode":"front","depth":100}));
        let change = |i| 10. * (power(bar(&front, i)) / power(bar(&mix, i))).log10();
        assert!((-5. ..0.).contains(&change(1)), "{}", change(1));
        let left = |all: &[f32], i| {
            let own: Vec<_> = bar(all, i).iter().step_by(2).copied().collect();
            power(&own)
        };
        let right = |all: &[f32], i| {
            let own: Vec<_> = bar(all, i).iter().skip(1).step_by(2).copied().collect();
            power(&own)
        };
        let lean = 10. * (right(&front, 1) / left(&front, 1)).log10();
        assert!(lean > 1., "{lean}");
        // Ein Wunsch gilt genau einmal und lässt die Partitur in Ruhe.
        let mut player = e.player(0, 1., None, true, Guests::default()).unwrap();
        let mut again = vec![0.; mix.len()];
        player.render(&mut again);
        assert_eq!(again, mix);
        assert_eq!(e.snapshot().unwrap(), before);
        let wrong = json!({"op":"practice","part":7,"mode":"front"});
        ok(&mut e, wrong);
        assert!(e.player(0, 1., None, true, Guests::default()).is_none());
    }
    #[test]
    fn entries_are_counted_in() {
        let e = duo();
        let score = &e.session.document().scores[0];
        let options = velin_playback::Options {
            click: true,
            count: 1,
            ..Default::default()
        };
        let line = Timeline::play(score, 0, 1., options).unwrap();
        let count = |part| {
            let mut own = line.clone();
            announce(&mut own, part);
            let bars = own.clicks.iter().map(|c| c.0 / 96_000);
            bars.fold([0; 8], |mut all, bar| {
                all[bar as usize] += 1;
                all
            })
        };
        // Der Vorzähler verschiebt alles um einen Takt.
        assert_eq!(count(0), [4, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(count(1), [4, 0, 0, 0, 4, 0, 0, 0]);
    }
    #[test]
    fn the_middle_of_the_stage_stays_free() {
        for others in 1..12 {
            for seat in 0..others {
                let at = place(seat, others);
                assert!((FREE..=WIDE).contains(&at.abs()), "{seat}/{others}: {at}");
            }
        }
    }
}
