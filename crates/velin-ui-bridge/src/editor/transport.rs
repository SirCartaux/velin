//! Schleife, Klick und Einzähler nach W06. Nichts davon gehört zur Partitur.
use serde::Deserialize;
use velin_playback::Options;

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(default)]
pub(super) struct Transport {
    cycle: bool,
    click: bool,
    /// Volle Takte vor dem Beginn, höchstens vier.
    count: u8,
    /// Ausgeschlossenes Ende eines gewählten Bereichs.
    stop: Option<usize>,
    /// Aufnahme in diese Zeile und Stimme.
    record: bool,
    staff: usize,
    voice: usize,
}
impl Transport {
    pub fn recorded(self) -> Option<super::Lane> {
        self.record.then_some(super::Lane {
            staff: self.staff,
            voice: self.voice,
        })
    }
    /// Ein Export folgt nur der Form, nie Klick, Schleife oder Auswahl.
    pub fn options(self, linear: bool, export: bool) -> Options {
        let wanted = if export { Self::default() } else { self };
        Options {
            linear,
            stop: wanted.stop,
            cycle: wanted.cycle,
            click: wanted.click,
            count: wanted.count,
            keys: false,
            blank: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use velin_playback::{Options, Timeline};
    const Q: usize = TickGrid::WHOLE / 4;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;
    const BEAT: u64 = 24_000;

    fn ok(e: &mut Editor, command: Value) {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
    }
    /// Zwei Takte Viertel in 4/4, bei 120 Vierteln je Minute.
    fn quarters() -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":2,"meter":"4/4","title":"Transport"}),
        );
        for beat in 0..8 {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":beat*Q,"pitch":beat,"length":-2}),
            );
        }
        e
    }
    fn line(e: &Editor, start: usize, speed: f64, options: Options) -> Timeline {
        Timeline::play(&e.session.document().scores[0], start, speed, options).unwrap()
    }
    fn sound_of(e: &Editor, line: Timeline) -> velin_audio::Player {
        velin_audio::Player::new(line, e.desk().unwrap().into())
    }
    fn starts(line: &Timeline) -> Vec<u64> {
        line.notes.iter().map(|n| n.start).collect()
    }

    /// W10.11 und MS-257: Schlag 2 bis vor Schlag 4, jede Runde gleich.
    #[test]
    fn a_loop_repeats_its_range_exactly() {
        let e = quarters();
        let options = Options {
            stop: Some(3 * Q),
            cycle: true,
            ..Options::default()
        };
        let plan = line(&e, Q, 1., options);
        assert_eq!(starts(&plan), [0, BEAT]);
        assert_eq!((plan.end, plan.cycle), (2 * BEAT, Some(48_000.)));
        let mut player = sound_of(&e, plan);
        assert_eq!(player.remaining(), u64::MAX);
        let mut rounds = vec![vec![0.; 96_000]; 3];
        for round in &mut rounds {
            assert_eq!(player.render(round), 48_000);
        }
        assert!(rounds[0].iter().any(|x| x.abs() > 0.05));
        assert!(rounds[0] == rounds[1] && rounds[1] == rounds[2]);
    }
    /// Summen exakter Längen statt gerundeter Runden.
    #[test]
    fn long_loops_do_not_drift() {
        let mut e = quarters();
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":0,"text":"tempo 131"}),
        );
        let options = Options {
            stop: Some(Q),
            cycle: true,
            ..Options::default()
        };
        let plan = line(&e, 0, 1., options);
        let exact = 48_000. * 60. / 131.;
        assert!((plan.cycle.unwrap() - exact).abs() < 1e-6);
        let mut player = sound_of(&e, plan);
        // Der Anschlag der 101. Runde liegt auf dem gerundeten Vielfachen.
        let edge = (100. * exact).round() as usize;
        let mut sound = vec![0.; 2 * (edge + 400)];
        player.render(&mut sound);
        let mut first = vec![0.; 800];
        sound_of(&e, line(&e, 0, 1., options)).render(&mut first);
        assert!(sound[2 * edge..] == first[..]);
    }
    /// MS-260: vier Schläge vor dem ersten Ton, der erste hervorgehoben.
    #[test]
    fn a_bar_is_counted_in() {
        let e = quarters();
        let options = Options {
            count: 1,
            ..Options::default()
        };
        let plan = line(&e, 0, 1., options);
        let tones = [1760., 1320., 1320., 1320.];
        let clicks: Vec<_> = (0..4).map(|k| (k * BEAT, tones[k as usize])).collect();
        assert_eq!(plan.clicks, clicks);
        assert_eq!((plan.lead, plan.notes[0].start), (4 * BEAT, 4 * BEAT));
        assert_eq!((plan.slot(10), plan.slot(5 * BEAT)), (0, Q));
        let mut sound = vec![0.; 192_000];
        sound_of(&e, plan).render(&mut sound);
        for beat in 0..4 {
            let at = 2 * 24_000 * beat;
            assert!(sound[at..at + 2400].iter().any(|x| x.abs() > 0.1));
            assert!(sound[at + 2400..at + 48_000].iter().all(|x| *x == 0.));
        }
    }
    /// Der Klick folgt Tempo und Zählgruppen, auch im Übetempo.
    #[test]
    fn the_click_follows_the_meter() {
        let mut e = quarters();
        let options = Options {
            click: true,
            ..Options::default()
        };
        let clicks = |e: &Editor, speed| -> Vec<u64> {
            let plan = line(e, 0, speed, options);
            plan.clicks.iter().map(|c| c.0 / BEAT).collect()
        };
        assert_eq!(clicks(&e, 1.), [0, 1, 2, 3, 4, 5, 6, 7]);
        // MS-259: Halbes Tempo, ein Takt dauert vier Sekunden.
        assert_eq!(clicks(&e, 0.5), [0, 2, 4, 6, 8, 10, 12, 14]);
        assert_eq!(starts(&line(&e, 0, 0.5, options))[4], 4 * 48_000);
        ok(
            &mut e,
            json!({"op":"create","count":2,"meter":"6/8","title":"Klick"}),
        );
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":0,"pitch":0,"length":-1,"dotted":true}),
        );
        let plan = line(&e, 0, 1., options);
        assert_eq!(plan.clicks[..2], [(0, 1760.), (36_000, 1320.)]);
    }
    /// W10.06 und MS-261: nur gerade Paare schwingen, Triolen nie.
    #[test]
    fn swing_moves_the_middle_of_a_pair() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":1,"meter":"4/4","title":"Swing"}),
        );
        for k in 0..2 {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":k*24 * U,"pitch":k,"length":-3}),
            );
        }
        for k in 0..3 {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":Q+k*16*U,"pitch":k,"length":-3,"triplet":true}),
            );
        }
        let played = |e: &Editor| starts(&line(e, 0, 1., Options::default()));
        assert_eq!(played(&e), [0, 12_000, 24_000, 32_000, 40_000]);
        let swing = |text| json!({"op":"expression","staff":0,"slot":0,"text":text});
        ok(&mut e, swing("swing"));
        assert_eq!(played(&e), [0, 14_400, 24_000, 32_000, 40_000]);
        ok(&mut e, swing("tempo 60"));
        ok(&mut e, swing("swing 2/3"));
        assert_eq!(played(&e), [0, 32_000, 48_000, 64_000, 80_000]);
        let marks = e.request(br#"{"op":"state"}"#)["marks"].clone();
        assert_eq!(marks.as_array().unwrap().len(), 2);
        ok(&mut e, swing("ohne swing"));
        assert_eq!(played(&e), [0, 24_000, 48_000, 64_000, 80_000]);
        let reply = e.request(swing("swing 90").to_string().as_bytes());
        assert!(reply["error"].as_str().unwrap().contains("50 bis 80"));
    }
    /// Eine Ausgabe als Datei bleibt frei von Klick, Schleife und Auswahl.
    #[test]
    fn exports_ignore_the_transport() {
        let mut e = quarters();
        ok(
            &mut e,
            json!({"op":"transport","cycle":true,"click":true,"count":2,"stop":Q}),
        );
        assert_eq!(
            e.player(0, 1., None, false, Guests::default())
                .unwrap()
                .remaining(),
            u64::MAX
        );
        let clean = e
            .player(0, 1., None, true, Guests::default())
            .unwrap()
            .remaining();
        assert_eq!(clean, 8 * BEAT);
    }
}
