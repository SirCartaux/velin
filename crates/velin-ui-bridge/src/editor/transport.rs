//! Schleife, Klick und Einzähler nach W06. Nichts davon gehört zur Partitur.
use serde::Deserialize;
use velin_playback::{Click, Options};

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
    /// Zeilen, die allein zu hören sind.
    #[serde(deserialize_with = "bits")]
    pub solo: u128,
    /// Klang des Metronoms.
    #[serde(deserialize_with = "knock")]
    pub sound: Click,
}
fn knock<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Click, D::Error> {
    Ok(Click::named(&String::deserialize(from)?))
}
pub(super) fn bits<'de, D: serde::Deserializer<'de>>(from: D) -> Result<u128, D::Error> {
    let all = Vec::<usize>::deserialize(from)?;
    // Zeilen hinter dem letzten Bit sind nie solo.
    let bit = |staff| u32::try_from(staff).ok().and_then(|n| 1u128.checked_shl(n));
    Ok(all.into_iter().filter_map(bit).fold(0, |a, b| a | b))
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
    /// Klick und Begleitung einer Aufnahme: jeder Takt einmal, bis zum Ende.
    pub fn along(
        self,
        score: &velin_model::Score,
        start: usize,
        speed: f64,
    ) -> Result<velin_playback::Timeline, &'static str> {
        let end = super::TickGrid::new(score).map(|g| g.end())?;
        let options = Options {
            stop: Some(end),
            cycle: false,
            blank: true,
            ..self.options(true, false)
        };
        velin_playback::Timeline::play(score, start, speed, options)
    }
}
impl super::Editor {
    /// Stelle einer Zeit von außen, gerundet auf Zweiunddreißigstel. Viele
    /// Programme beginnen bei einer Stunde statt bei null.
    pub(super) fn moment(&self, seconds: f64) -> super::Result<super::Value> {
        const STEP: usize = super::TickGrid::WHOLE / 32;
        let sounding = super::repeats::resolve(self.session.document())?;
        let score = &sounding.scores[0];
        let options = Options {
            blank: true,
            ..Options::default()
        };
        let play = |from, options| velin_playback::Timeline::play(score, from, 1., options);
        let line = play(0, options)?;
        let end = super::TickGrid::new(score)?.end();
        let rate = f64::from(velin_playback::RATE);
        let long = |l: &velin_playback::Timeline| l.points.last().map_or(0., |p| p.frame) / rate;
        let sounding = long(&line);
        // Hinter dem letzten Ton geht es wie geschrieben bis zum Schlussstrich.
        let last = line.points.last().map_or(0, |p| p.slot);
        let stop = Some(end);
        let rest = (last < end).then(|| play(last, Options { stop, ..options }));
        let rest = rest.transpose()?;
        let whole = sounding + rest.as_ref().map_or(0., long);
        let hour = 3600.;
        let seconds = if seconds >= hour && whole < hour {
            seconds - hour
        } else {
            seconds
        };
        if !(0. ..=whole + 1.).contains(&seconds) {
            return Err("Diese Zeit liegt hinter dem Ende des Stücks.".into());
        }
        let slot = match &rest {
            Some(rest) if seconds > sounding => rest.place(((seconds - sounding) * rate) as u64).0,
            _ => line.place((seconds * rate) as u64).0,
        };
        let near = (slot / STEP as f64).round() as usize * STEP;
        Ok(serde_json::json!({"slot":near.min(end - STEP),"exact":slot}))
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
    /// MS-277: Zeiten von außen, auch mit Tempowechsel, Wiederholung und Stunde.
    #[test]
    fn outside_times_find_their_place() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":4,"meter":"4/4","title":"Zeit"}),
        );
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":0,"text":"tempo 120"}),
        );
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":8*Q,"text":"tempo 60"}),
        );
        let at = |e: &mut Editor, seconds: f64| {
            e.request(
                json!({"op":"moment","seconds":seconds})
                    .to_string()
                    .as_bytes(),
            )
        };
        assert_eq!(at(&mut e, 0.)["slot"], 0);
        assert_eq!(at(&mut e, 1.5)["slot"], 3 * Q);
        assert_eq!(at(&mut e, 5.)["slot"], 9 * Q);
        // Knapp daneben wegen der Bildrate.
        assert_eq!(at(&mut e, 1.49)["slot"], 3 * Q);
        assert_eq!(at(&mut e, 3601.5)["slot"], 3 * Q);
        assert!(at(&mut e, 60.)["error"].is_string());
        // Ein Ton am Ende, denn leere Durchgänge am Schluss werden nicht gespielt.
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":12*Q,"pitch":0,"length":-2}),
        );
        // Im zweiten Durchgang der ersten zwei Takte.
        ok(
            &mut e,
            json!({"op":"form","kind":"repeat","first":0,"last":1}),
        );
        assert_eq!(at(&mut e, 5.)["slot"], 2 * Q);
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
        velin_audio::Player::new(line, e.desk(Default::default(), false).unwrap().into())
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
    /// Wer beim Hören ein anderes Tempo wählt, bleibt im selben Durchgang.
    #[test]
    fn a_new_tempo_goes_on_in_the_same_round() {
        let mut e = quarters();
        ok(
            &mut e,
            json!({"op":"form","kind":"repeat","first":0,"last":1}),
        );
        // Schlag 2 im zweiten Durchgang.
        let at = 9 * 24_000 + 12_000;
        for (old, new) in [(1., 0.5), (1., 1.5), (0.5, 1.25)] {
            let player = |speed| sound_of(&e, line(&e, 0, speed, Options::default()));
            let mut first = player(old);
            first.render(&mut vec![0.; 2 * (f64::from(at) / old) as usize]);
            let mut second = player(new);
            let roll = second.seek(first.place().0, first.elapsed()).unwrap();
            second.render(&mut vec![0.; 2 * roll as usize]);
            assert!((first.place().0 - second.place().0).abs() < 2.);
            assert!((first.travelled() - second.travelled()).abs() < 2.);
            assert!(second.travelled() > 8. * Q as f64);
        }
    }
    /// Der gewählte Klang gilt für jeden Klick, ohne Angabe der Signalton.
    #[test]
    fn the_metronome_has_several_sounds() {
        let mut e = quarters();
        let mut heard = |sound: Value| {
            let command = json!({"op":"transport","click":true,"solo":[1],"sound":sound});
            ok(&mut e, command);
            let mut player = e.player(0, 1., None, false, Default::default()).unwrap();
            let mut out = vec![0.; 2 * 1200];
            player.render(&mut out);
            assert!(out.iter().any(|v| v.abs() > 0.02), "{sound}");
            out
        };
        let usual = heard(json!("beep"));
        assert_eq!(usual, heard(json!("gibt es nicht")));
        let all = velin_playback::Click::ALL.map(|c| heard(json!(c.id())));
        for (i, own) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|other| other != own));
        }
        // Zum Aussuchen klingt ein Takt, danach ist wieder alles wie vorher.
        ok(&mut e, json!({"op":"audition","click":"claves"}));
        let guests = Default::default;
        let sample = e.player(0, 1., Some(0), false, guests()).unwrap();
        assert!(sample.remaining() < 2 * 48_000 + 2 * 48_000);
        let next = e.player(0, 1., Some(0), false, guests()).unwrap();
        assert_ne!(sample.remaining(), next.remaining());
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
