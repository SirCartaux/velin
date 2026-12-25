//! Verbindliche Abnahmefälle NT01 bis NT15 und W10 aus dem Bauplan. Jeder Fall
//! läuft auch über Rückgängig, Wiederholen, Speichern und Öffnen.
use super::*;

/// Alle klingenden Noten mit Beginn, Ende, Höhe und Stärke.
type Sound = Vec<(u64, u64, u8, u8)>;
/// Die letzte Änderung zurück und wieder vor, danach neu geöffnet.
fn proven(e: &mut Editor) -> Editor {
    let (after, view) = (sounds(e), state(e)["events"].clone());
    ok(e, json!({"op":"undo"}));
    ok(e, json!({"op":"redo"}));
    assert_eq!((sounds(e), &state(e)["events"]), (after.clone(), &view));
    let mut again = reopened(e);
    assert_eq!(
        (sounds(&again), &state(&mut again)["events"]),
        (after, &view)
    );
    again
}
fn quarters(e: &mut Editor, count: usize) {
    for i in 0..count {
        put(e, 0, i * Q, 5, -2);
    }
}
fn starts(sound: &Sound) -> Vec<u64> {
    sound.iter().map(|n| n.0).collect()
}
fn first(e: &mut Editor, staff: usize) -> (i64, i64) {
    let state = state(e);
    let mut own = state["events"].as_array().unwrap().iter();
    let own = own.find(|e| e["staff"] == staff).unwrap();
    let of = |key: &str| own[key][0].as_i64().unwrap();
    (of("pitches"), of("alterations"))
}

#[test]
fn nt01_a_clarinet_reads_c_and_sounds_b_flat() {
    let mut e = new(1, "4/4", &["bb-clarinet"]);
    let lens = |on: bool| json!({"op":"lens","part":null,"written":on});
    // Geschrieben ohne Vorzeichen, damit die Tonart kein Kreuz ergänzt.
    ok(
        &mut e,
        json!({"op":"key","text":"B-Dur","first":0,"last":0,"notes":"keep"}),
    );
    ok(&mut e, lens(true));
    put(&mut e, 0, 0, 0, -2);
    assert_eq!((first(&mut e, 0), keys(&e)), ((0, 0), vec![58]));
    ok(&mut e, lens(false));
    let mut again = reopened(&mut e);
    assert_eq!((first(&mut again, 0), keys(&again)), ((-1, -1), vec![58]));
    ok(&mut again, lens(true));
    assert_eq!((first(&mut again, 0), keys(&again)), ((0, 0), vec![58]));
}
#[test]
fn nt02_a_guitar_clef_shifts_only_once() {
    let mut e = guitar(1);
    fret(&mut e, 0, 1, 0);
    assert_eq!(
        (frets(&mut e, 1, 0), keys(&e)),
        (vec![at("0", 1)], vec![64])
    );
    let again = proven(&mut e);
    assert_eq!(keys(&again), [64]);
}
#[test]
fn nt04_a_chord_spreads_over_transposing_lines() {
    let mut e = new(1, "4/4", &["violin", "bb-clarinet", "violoncello", "piano"]);
    for pitch in [0, 2, 4] {
        put(&mut e, 3, 0, pitch, -1);
    }
    ok(
        &mut e,
        json!({"op":"arrange","action":"distribute","staff":3,"lines":[0,1,2],"first":0,"last":0,"chords":true,"clear":true}),
    );
    let own = [first(&mut e, 0), first(&mut e, 1), first(&mut e, 2)];
    assert_eq!(own, [(4, 0), (2, 0), (0, 0)]);
    let mut again = proven(&mut e);
    ok(&mut again, json!({"op":"lens","part":null,"written":true}));
    assert_eq!(first(&mut again, 1), (3, 1));
    let mut all = keys(&again);
    all.sort_unstable();
    assert_eq!(all, [60, 64, 67]);
}
#[test]
fn nt05_a_tremolo_joins_two_quarters_and_lets_go() {
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 0, -2);
    put(&mut e, 0, Q, 4, -2);
    say(&mut e, 0, "wechseltremolo 3");
    // Gezeichnet stehen zwei Halbe, zusammen dauern sie eine.
    let halves = |e: &mut Editor| {
        let plan = drawn(e)[0]["glyphs"].clone();
        let own = plan.as_array().unwrap().iter();
        own.filter(|g| g[0] == "\u{e0a3}").count()
    };
    assert_eq!(halves(&mut e), 2);
    assert_eq!(heard(&e).iter().map(|n| n.end).max(), Some(46_080));
    proven(&mut e);
    say(&mut e, 0, "wechseltremolo 3");
    assert_eq!(halves(&mut e), 0);
    let own: Vec<_> = events(&mut e, 0).iter().map(|e| (e.0, e.1)).collect();
    assert_eq!(own, [(0, Q), (Q, Q)]);
    assert_eq!(starts(&sounds(&e)), [0, 24_000]);
}
#[test]
fn nt06_two_eighths_move_to_the_lower_staff() {
    let mut e = new(1, "4/4", &["piano"]);
    for i in 0..4 {
        put(&mut e, 0, i * E, 0, -3);
    }
    let before = sounds(&e);
    look(&mut e, 2 * E, 3 * E, &json!({"action":"staff","to":1}));
    look(&mut e, E, 3 * E, &json!({"action":"beam","beam":"join"}));
    assert_eq!((sounds(&e), events(&mut e, 0).len()), (before, 4));
    // Ein Hauptbalken verbindet alle vier Hälse.
    let wide = |e: &mut Editor| {
        let all = drawn(e)[0].clone();
        let own = beams_in(&all).into_iter().map(|b| b[2] - b[0]);
        own.fold(0., f64::max)
    };
    let own = wide(&mut e);
    assert_eq!(beams_in(&drawn(&e)[0]).len(), 1);
    let mut again = proven(&mut e);
    assert!((wide(&mut again) - own).abs() < 1e-6 && own > 4.);
}
#[test]
fn nt07_a_closed_hat_ends_the_open_one() {
    let mut e = new(1, "4/4", &["drumset"]);
    for (slot, keys) in [(0, json!([46])), (Q, json!([42, 36]))] {
        ok(
            &mut e,
            json!({"op":"strike","staff":0,"slot":slot,"length":-2,"midi":keys}),
        );
    }
    let voices = |e: &mut Editor| {
        let state = state(e);
        let all = state["events"].as_array().unwrap().iter();
        let own = all.filter(|e| e["slot"] == Q);
        let mut own: Vec<_> = own
            .map(|e| (e["voice"].as_u64().unwrap(), e["strokes"][0].clone()))
            .collect();
        own.sort_by_key(|v| v.0);
        own
    };
    let own = voices(&mut e);
    assert_eq!(
        own,
        [(0, json!("Hi-Hat geschlossen")), (1, json!("Bassdrum"))]
    );
    let open = heard(&e).into_iter().find(|n| n.midi == 46).unwrap();
    assert_eq!((open.end, open.rings), (24_000, false));
    assert_eq!(voices(&mut proven(&mut e)), own);
}
#[test]
fn nt08_a_capo_shows_either_count() {
    let mut e = guitar(1);
    ok(&mut e, json!({"op":"strings","staff":1,"capo":2}));
    fret(&mut e, 0, 1, 0);
    assert_eq!(
        (frets(&mut e, 1, 0), keys(&e)),
        (vec![at("0", 1)], vec![66])
    );
    ok(&mut e, json!({"op":"strings","staff":1,"fixed":true}));
    assert_eq!(
        (frets(&mut e, 1, 0), keys(&e)),
        (vec![at("2", 1)], vec![66])
    );
    proven(&mut e);
}
#[test]
fn nt09_one_of_two_equal_strings_bends() {
    let mut e = guitar(1);
    fret(&mut e, 0, 1, 0);
    fret(&mut e, 0, 2, 5);
    assert_eq!(keys(&e), [64, 64]);
    let bend = json!({"op":"expression","staff":1,"slot":0,"string":1,"text":"bend 1"});
    ok(&mut e, bend);
    let ends = |e: &Editor| {
        let mut own: Vec<_> = heard(e)
            .iter()
            .map(|n| n.bend.as_ref().map_or(0., |b| b.at(1.)))
            .collect();
        own.sort_by(f64::total_cmp);
        own
    };
    assert_eq!(ends(&e), [0., 200.]);
    let mut again = proven(&mut e);
    assert_eq!(ends(&again), [0., 200.]);
    // Zwei Zahlen in der Tabulatur, zwei Köpfe nebeneinander in den Noten.
    assert_eq!(frets(&mut again, 1, 0).len(), 2);
    let plan = drawn(&again)[0]["glyphs"].clone();
    let heads = plan.as_array().unwrap().iter();
    let mut heads = heads.filter(|g| g[0] == "\u{e0a4}");
    let place = |g: &Value| (g[1].as_f64().unwrap(), g[2].as_f64().unwrap());
    let (a, b) = (place(heads.next().unwrap()), place(heads.next().unwrap()));
    assert!(heads.next().is_none() && (a.0 - b.0).abs() > 0.9 && a.1 == b.1);
}
#[test]
fn nt10_a_chord_symbol_accompanies_until_n_c() {
    let mut e = new(2, "4/4", &["piano"]);
    for (slot, text) in [(0, "Cmaj7/E"), (4 * Q, "N.C.")] {
        ok(
            &mut e,
            json!({"op":"text","kind":"chord","staff":0,"slot":slot,"text":text}),
        );
    }
    ok(&mut e, json!({"op":"listen","on":true}));
    let own = sounds(&e);
    let mut all: Vec<_> = own.iter().map(|n| n.2).collect();
    all.sort_unstable();
    assert_eq!(all, [40, 48, 52, 55, 59]);
    assert!(
        own.iter()
            .all(|n| n.0 == 0 && n.1 <= 96_000 && n.1 > 90_000)
    );
    proven(&mut e);
}
#[test]
fn nt11_a_melisma_stops_before_the_rest() {
    let mut e = new(2, "4/4", &["soprano"]);
    for slot in [0, Q, 2 * Q, 3 * Q] {
        put(&mut e, 0, slot, 4, -2);
    }
    put(&mut e, 0, 4 * Q, Value::Null, -2);
    for (slot, text) in [(0, "Mor-"), (Q, "gen_"), (2 * Q, "_"), (3 * Q, "_")] {
        ok(
            &mut e,
            json!({"op":"lyrics","staff":0,"voice":0,"slot":slot,"verse":1,"text":text}),
        );
    }
    let own = found(&mut e, "lyric");
    let words: Vec<_> = own.iter().map(|m| m["value"].clone()).collect();
    assert_eq!(words, ["Mor", "gen"]);
    // Die Linie endet unter der vierten Note, vor dem Taktstrich.
    let right = own[1]["strokes"].as_array().or(own[1]["lines"].as_array());
    let right = right.into_iter().flatten().filter_map(|l| l[2].as_f64());
    let bar = state(&mut e)["bars"][0]["right"].as_f64().unwrap();
    let last = state(&mut e)["bars"][0]["columns"].clone();
    let last = last
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c[0] == 3 * Q)
        .unwrap()[1]
        .as_f64()
        .unwrap();
    let right = right.fold(0., f64::max);
    assert!(
        right > last && right < bar,
        "{last} {right} {bar} {:?}",
        own[1]
    );
    proven(&mut e);
}
#[test]
fn nt12_a_tie_opened_at_its_target_returns_whole() {
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 0, -2);
    put(&mut e, 0, Q, 0, -2);
    ok(&mut e, json!({"op":"tie","staff":0,"slot":0,"length":-2}));
    let ties = |e: &Editor| {
        let all = e.session.document().scores[0].marks.iter();
        let own = all.filter(|m| m.kind == velin_model::MarkKind::Tie);
        own.map(|m| m.id()).collect::<Vec<_>>()
    };
    let (before, own) = (sounds(&e), ties(&e));
    assert_eq!((before.len(), own.len()), (1, 1));
    ok(
        &mut e,
        json!({"op":"nudge","staff":0,"voice":0,"slot":Q,"last":Q,"pitch":0,"steps":2,"alone":true}),
    );
    assert_eq!((keys(&e), ties(&e).len()), (vec![60, 64], 0));
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!((sounds(&e), ties(&e)), (before, own));
}
#[test]
fn nt14_werckmeister_raises_c_and_keeps_a() {
    let mut e = new(1, "4/4", &["violin"]);
    ok(
        &mut e,
        json!({"op":"tuning","reference":4400,"temperament":"werckmeister"}),
    );
    let hertz = |e: &mut Editor, pitch: i64| {
        put(e, 0, 0, pitch, 0);
        let mut player = e.player(0, 0.5, None, true, Guests::default()).unwrap();
        let mut sound = vec![0.; 2 * 96_000];
        player.render(&mut sound);
        ok(e, json!({"op":"undo"}));
        let left: Vec<f32> = sound.iter().step_by(2).copied().collect();
        let zero = |i: usize| {
            let (a, b) = (f64::from(left[i]), f64::from(left[i + 1]));
            (a <= 0. && b > 0.).then(|| i as f64 - a / (b - a))
        };
        let all: Vec<_> = (4800..90_000).filter_map(zero).collect();
        48_000. * (all.len() - 1) as f64 / (all[all.len() - 1] - all[0])
    };
    let cents = |own: f64, equal: f64| 1200. * (own / equal).log2();
    assert!(cents(hertz(&mut e, 5), 440.).abs() < 0.3);
    let equal = 440. * 2_f64.powf(3. / 12.);
    assert!((cents(hertz(&mut e, 7), equal) - 11.73).abs() < 0.3);
}
/// Jede der 71 Tabellen klingt messbar mit ihrem größten Ausschlag, das A
/// bleibt beim Kammerton.
#[test]
fn every_reference_tuning_is_heard() {
    let mut e = new(1, "4/4", &["violin"]);
    // Ein Ton je Stufe ab C, in Stufen und Halbtönen über dem C der Mitte.
    let named = [
        (0, 0),
        (0, 1),
        (1, 0),
        (2, -1),
        (2, 0),
        (3, 0),
        (3, 1),
        (4, 0),
        (4, 1),
        (5, 0),
        (6, -1),
        (6, 0),
    ];
    for preset in velin_tuning::PRESETS.iter() {
        ok(&mut e, json!({"op":"tuning","preset":preset.id}));
        let known = ok(&mut e, json!({"op":"mixer"}));
        let steps = preset.steps.map(|s| s - preset.steps[9]);
        let far = (0..12).max_by_key(|i| steps[*i].unsigned_abs()).unwrap();
        // Das erste Profil gleicher Werte steht für alle.
        let shown = known["tuning"]["preset"].as_str().unwrap();
        let shown = velin_tuning::PRESETS.iter().find(|p| p.id == shown);
        if preset.id != "w01" {
            assert_eq!(shown.unwrap().steps, preset.steps, "{}", preset.id);
        }
        let (pitch, alter) = named[far];
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":0,"pitch":pitch + 7,"alter":alter,"length":0}),
        );
        let mut player = e.player(0, 0.5, None, true, Guests::default()).unwrap();
        let mut sound = vec![0.; 2 * 48_000];
        player.render(&mut sound);
        ok(&mut e, json!({"op":"undo"}));
        let left: Vec<f32> = sound.iter().step_by(2).copied().collect();
        let zero = |i: usize| {
            let (a, b) = (f64::from(left[i]), f64::from(left[i + 1]));
            (a <= 0. && b > 0.).then(|| i as f64 - a / (b - a))
        };
        let all: Vec<_> = (4800..47_000).filter_map(zero).collect();
        let hertz = 48_000. * (all.len() - 1) as f64 / (all[all.len() - 1] - all[0]);
        let equal = 440. * 2_f64.powf((far as f64 + 3.) / 12.);
        let heard = 1200. * (hertz / equal).log2();
        let wanted = f64::from(steps[far]) / 10.;
        assert!(
            (heard - wanted).abs() < 0.6,
            "{}: {heard} statt {wanted}",
            preset.id
        );
    }
}
#[test]
fn nt15_an_octave_line_shifts_old_and_new_heads() {
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 7, -2);
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":2 * Q,"text":"8va"}),
    );
    let shown = |e: &mut Editor| -> Vec<i64> { events(e, 0).iter().map(|e| e.2[0]).collect() };
    let own = shown(&mut e);
    put(&mut e, 0, Q, own[0], -2);
    assert_eq!((shown(&mut e), keys(&e)), (vec![0, 0], vec![72, 72]));
    let mut again = proven(&mut e);
    let line = found(&mut again, "octave")[0]["id"].clone();
    ok(&mut again, json!({"op":"remove","id":line}));
    assert_eq!(
        (shown(&mut again), keys(&again)),
        (vec![7, 7], vec![72, 72])
    );
}
#[test]
fn w10_01_and_02_a_ritardando_has_exact_frames() {
    let mut e = new(2, "4/4", &["piano"]);
    quarters(&mut e, 5);
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":4 * Q,"text":"rit 90"}),
    );
    let own = starts(&sounds(&e));
    assert_eq!((own[2], own[4]), (51_276, 110_470));
    let half = Timeline::play(&e.session.document().scores[0], 0, 0.5, Default::default());
    let half = half.unwrap().notes;
    assert_eq!(half[4].start, 220_940);
    assert_eq!(found(&mut e, "gradual").len(), 1);
    proven(&mut e);
}
#[test]
fn w10_03_a_fermata_holds_both_staves() {
    let mut e = new(2, "4/4", &["piano"]);
    quarters(&mut e, 5);
    for i in 0..5 {
        put(&mut e, 1, i * Q, -7, -2);
    }
    say(&mut e, Q, "fermate");
    for midi in [69, 48] {
        let own = heard(&e).into_iter().filter(|n| n.midi == midi);
        let own: Vec<_> = own.map(|n| n.start).collect();
        assert_eq!(own, [0, 24_000, 60_000, 84_000, 108_000], "{midi}");
    }
    proven(&mut e);
}
#[test]
fn w10_13_the_display_changes_no_sound() {
    let mut e = new(1, "4/4", &["bb-clarinet", "guitar-nylon"]);
    ok(
        &mut e,
        json!({"op":"ensemble","action":"couple","index":1,"tab":true}),
    );
    put(&mut e, 0, 0, 3, -2);
    ok(
        &mut e,
        json!({"op":"fret","staff":2,"slot":0,"string":2,"fret":3,"length":-2}),
    );
    let own = sounds(&e);
    assert_eq!(own.len(), 2);
    for written in [true, false] {
        for part in [json!(null), json!(0), json!(1)] {
            ok(&mut e, json!({"op":"lens","part":part,"written":written}));
            assert_eq!(sounds(&e), own);
        }
    }
    ok(&mut e, json!({"op":"lens","part":null,"written":false}));
    ok(&mut e, json!({"op":"strings","staff":2,"rhythm":true}));
    assert_eq!(sounds(&e), own);
}
