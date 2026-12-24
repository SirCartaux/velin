//! Fälle der Prüfmatrix, die mehrere Anfragen des Editors verbinden. Jeder
//! Test folgt dem Wortlaut seines Falls und trägt dessen Nummer im Namen.
use super::*;
use velin_playback::{Note, RATE, Timeline};
const E: usize = TickGrid::EIGHTH;
const Q: usize = 2 * E;

fn ok(e: &mut Editor, command: Value) -> Value {
    let reply = e.request(command.to_string().as_bytes());
    assert!(reply.get("error").is_none(), "{command}: {reply}");
    reply
}
fn new(count: usize, meter: &str, ensemble: &[&str]) -> Editor {
    let mut e = Editor::new().unwrap();
    ok(
        &mut e,
        json!({"op":"create","count":count,"meter":meter,"title":"Prüfung","ensemble":ensemble}),
    );
    e
}
/// Setzt eine Note oder ergänzt den Akkord. Ohne Höhe entsteht eine Pause.
fn put(e: &mut Editor, staff: usize, slot: usize, pitch: impl Into<Value>, length: i32) {
    ok(
        e,
        json!({"op":"insert","staff":staff,"slot":slot,"pitch":pitch.into(),"length":length}),
    );
}
fn say(e: &mut Editor, slot: usize, text: &str) {
    ok(
        e,
        json!({"op":"expression","staff":0,"slot":slot,"text":text}),
    );
}
fn state(e: &mut Editor) -> Value {
    ok(e, json!({"op":"state"}))
}
/// Beginn, Dauer und Tonhöhen aller Einsätze einer Zeile.
fn events(e: &mut Editor, staff: usize) -> Vec<(usize, usize, Vec<i64>)> {
    let state = state(e);
    let all = state["events"].as_array().unwrap().iter();
    let mut all: Vec<_> = all
        .filter(|e| e["staff"] == staff)
        .map(|e| {
            let number = |k: &str| e[k].as_u64().unwrap() as usize;
            let pitches = e["pitches"].as_array().unwrap().iter();
            let pitches = pitches.map(|p| p.as_i64().unwrap()).collect();
            (number("slot"), number("ticks"), pitches)
        })
        .collect();
    all.sort();
    all
}
fn line(e: &Editor) -> Timeline {
    Timeline::play(&e.session.document().scores[0], 0, 1., Default::default()).unwrap()
}
fn heard(e: &Editor) -> Vec<Note> {
    line(e).notes
}
/// Noch einmal vom Datenträger, damit nur Gespeichertes zählt.
fn reopened(e: &mut Editor) -> Editor {
    let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
    ok(e, json!({"op":"save","path":path}));
    let mut again = Editor::new().unwrap();
    ok(&mut again, json!({"op":"open","path":path}));
    std::fs::remove_file(path).unwrap();
    again
}

#[test]
fn ms003_start_values_survive_reopening() {
    let mut e = Editor::new().unwrap();
    ok(
        &mut e,
        json!({"op":"create","count":12,"meter":"6/8","title":"Anfang","key":"d-Moll","ensemble":["piano"]}),
    );
    say(&mut e, 0, "tempo 4.=60");
    put(&mut e, 0, 0, 1, -2);
    put(&mut e, 0, 11 * 6 * E, 1, -2);
    let mut e = reopened(&mut e);
    let state = state(&mut e);
    let bars = state["bars"].as_array().unwrap();
    assert_eq!(bars.len(), 12);
    for i in [0, 11] {
        assert_eq!(bars[i]["ticks"], 6 * E);
        assert_eq!(bars[i]["key_name"], "d-Moll", "{}", bars[i]);
    }
    // Zwei punktierte Viertel je Takt, also zwei Sekunden.
    let notes = heard(&e);
    assert_eq!(notes[1].start, 22 * u64::from(RATE));
}
#[test]
fn ms038_midi_spelling_follows_the_wish() {
    let mut e = new(2, "4/4", &["piano"]);
    for (slot, wish) in [(0, "sharps"), (Q, "flats")] {
        ok(
            &mut e,
            json!({"op":"enter","staff":0,"slot":slot,"length":-2,"midi":[61],"spelling":wish}),
        );
    }
    let state = state(&mut e);
    let look = |i: usize| {
        let own = &state["events"][i];
        (own["pitches"][0].clone(), own["alterations"][0].clone())
    };
    assert_eq!(
        (look(0), look(1)),
        ((json!(0), json!(1)), (json!(1), json!(-1)))
    );
    assert!(heard(&e).iter().all(|n| n.midi == 61));
}
#[test]
fn ms041_a_half_rest_takes_time_without_sound() {
    let mut e = new(2, "4/4", &["piano"]);
    put(&mut e, 0, 0, Value::Null, -1);
    put(&mut e, 0, 2 * Q, 4, -1);
    assert_eq!(events(&mut e, 0)[0], (0, 2 * Q, vec![]));
    let notes = heard(&e);
    assert_eq!((notes.len(), notes[0].start), (1, u64::from(RATE)));
}
#[test]
fn ms042_an_octave_up_and_down_returns_exactly() {
    let mut e = new(2, "4/4", &["piano"]);
    put(&mut e, 0, 0, 3, -2);
    ok(
        &mut e,
        json!({"op":"move","staff":0,"slot":0,"pitch":3,"delta":0,"alter":1}),
    );
    let before = state(&mut e)["events"].clone();
    for (pitch, delta) in [(3, 7), (10, -7)] {
        ok(
            &mut e,
            json!({"op":"move","staff":0,"slot":0,"pitch":pitch,"delta":delta}),
        );
    }
    assert_eq!(state(&mut e)["events"], before);
}
#[test]
fn ms051_removing_heads_keeps_the_time() {
    let mut e = new(2, "4/4", &["piano"]);
    for pitch in [0, 2, 4] {
        put(&mut e, 0, 0, pitch, -2);
    }
    let erase = |pitch: i32| json!({"op":"erase","staff":0,"slot":0,"pitch":pitch});
    ok(&mut e, erase(2));
    assert_eq!(events(&mut e, 0), [(0, Q, vec![0, 4])]);
    ok(&mut e, erase(0));
    ok(&mut e, erase(4));
    let left = events(&mut e, 0);
    assert!(left.is_empty() || left == [(0, Q, vec![])], "{left:?}");
    put(&mut e, 0, Q, 5, -2);
    assert_eq!(heard(&e)[0].start, u64::from(RATE) / 2);
}
#[test]
fn ms052_growing_into_a_rest_leaves_the_next_onset() {
    let mut e = new(2, "4/4", &["piano"]);
    put(&mut e, 0, 0, 4, -2);
    put(&mut e, 0, Q, Value::Null, -2);
    put(&mut e, 0, 2 * Q, 5, -2);
    ok(
        &mut e,
        json!({"op":"resize","staff":0,"slot":0,"length":-1}),
    );
    assert_eq!(
        events(&mut e, 0),
        [(0, 2 * Q, vec![4]), (2 * Q, Q, vec![5])]
    );
}
#[test]
fn ms054_ms058_copies_and_cuts_stand_alone() {
    let mut e = new(6, "4/4", &["flute", "violin"]);
    put(&mut e, 0, 3 * Q, 4, -2);
    put(&mut e, 0, 4 * Q, 4, -2);
    ok(
        &mut e,
        json!({"op":"tie","staff":0,"slot":3 * Q,"length":-2}),
    );
    ok(
        &mut e,
        json!({"op":"copy","staff":0,"slot":3 * Q,"last":4 * Q}),
    );
    ok(&mut e, json!({"op":"paste","staff":1,"slot":3 * Q}));
    let score = &e.session.document().scores[0];
    let own: Vec<_> = score
        .marks
        .iter()
        .filter(|m| m.kind == MarkKind::Tie)
        .collect();
    assert_eq!(own.len(), 2);
    let heads = |staff: usize| {
        let line = score.staff_at(staff).unwrap();
        let events = line
            .measures
            .iter()
            .flat_map(|m| m.voices.voices.iter().flatten());
        let heads = events.flat_map(|e| match &e.kind {
            EventKind::Chord { heads } => heads.iter().map(NoteHead::id).collect(),
            EventKind::Rest(_) => Vec::new(),
        });
        heads.collect::<Vec<_>>()
    };
    let MarkAnchor::TwoHeads { first, second } = own[1].anchor else {
        panic!()
    };
    assert_eq!(heads(1), [first, second]);
    // Ausschneiden lässt Pausen und klingt nur noch am Ziel.
    ok(
        &mut e,
        json!({"op":"cut","staff":0,"slot":3 * Q,"last":4 * Q,"keep":true}),
    );
    ok(&mut e, json!({"op":"paste","staff":0,"slot":15 * Q}));
    let notes = heard(&e);
    let own: Vec<_> = notes.iter().filter(|n| n.channel == 0).collect();
    assert_eq!(own.len(), 1);
    assert_eq!(own[0].start, 15 * u64::from(RATE) / 2);
    let left = events(&mut e, 0);
    assert!(left.iter().filter(|e| e.0 < 8 * Q).all(|e| e.2.is_empty()));
}
#[test]
fn ms057_a_repeat_is_independent() {
    let mut e = new(2, "4/4", &["piano"]);
    for pitch in [0, 2, 4] {
        put(&mut e, 0, 0, pitch, -2);
    }
    ok(&mut e, json!({"op":"repeat","staff":0,"slot":0,"last":0}));
    ok(
        &mut e,
        json!({"op":"move","staff":0,"slot":Q,"pitch":4,"delta":1}),
    );
    assert_eq!(
        events(&mut e, 0),
        [(0, Q, vec![0, 2, 4]), (Q, Q, vec![0, 2, 5])]
    );
}
#[test]
fn ms084_ms086_bars_move_with_their_notes() {
    let mut e = new(6, "4/4", &["flute", "violin"]);
    let bar = 4 * Q;
    for staff in [0, 1] {
        for i in 0..6 {
            put(&mut e, staff, i * bar, i as i32, -2);
        }
    }
    say(&mut e, 2 * bar, "ff");
    ok(&mut e, json!({"op":"extend","after":1,"count":2}));
    let after = state(&mut e);
    assert_eq!(after["bars"].as_array().unwrap().len(), 8);
    let own: Vec<_> = events(&mut e, 0)
        .into_iter()
        .filter(|e| !e.2.is_empty())
        .collect();
    assert_eq!(own[2], (4 * bar, Q, vec![2]));
    let marks = after["marks"].as_array().unwrap();
    let loud = marks.iter().find(|m| m["value"] == "ff").unwrap();
    assert_eq!(loud["slot"], 4 * bar);
    for _ in 0..2 {
        ok(&mut e, json!({"op":"removebar","bar":2,"full":true}));
    }
    for _ in 0..2 {
        ok(&mut e, json!({"op":"removebar","bar":1,"full":true}));
    }
    for staff in [0, 1] {
        let own = events(&mut e, staff).into_iter();
        let own: Vec<_> = own
            .filter(|e| !e.2.is_empty())
            .map(|e| (e.0 / bar, e.2[0]))
            .collect();
        assert_eq!(own, [(0, 0), (1, 3), (2, 4), (3, 5)]);
    }
}
#[test]
fn ms085_new_bars_keep_the_meter() {
    let mut e = new(2, "5/8", &["piano"]);
    ok(&mut e, json!({"op":"extend","after":1,"count":3}));
    let state = state(&mut e);
    let bars = state["bars"].as_array().unwrap();
    assert_eq!(bars.len(), 5);
    assert!(bars.iter().all(|b| b["ticks"] == 5 * E));
    let score = &e.session.document().scores[0];
    let nominal = score.measures[4].nominal().duration();
    assert_eq!(nominal, Rational64::new(5, 8).unwrap());
}
#[test]
fn ms091_a_new_meter_keeps_time_and_ties_over() {
    let mut e = new(4, "4/4", &["piano"]);
    put(&mut e, 0, 0, 1, -1);
    put(&mut e, 0, 4 * Q, 4, 0);
    let starts = |e: &Editor| heard(e).iter().map(|n| n.start).collect::<Vec<_>>();
    let before = starts(&e);
    ok(
        &mut e,
        json!({"op":"meter","first":1,"last":3,"text":"3/4","flow":true}),
    );
    let own: Vec<_> = events(&mut e, 0)
        .into_iter()
        .filter(|e| !e.2.is_empty())
        .collect();
    assert_eq!(own[1..], [(4 * Q, 3 * Q, vec![4]), (7 * Q, Q, vec![4])]);
    assert_eq!(starts(&e), before);
    // Zurück und wieder vor bleibt es bei einem Schritt.
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(events(&mut e, 0)[1], (4 * Q, 4 * Q, vec![4]));
    ok(&mut e, json!({"op":"redo"}));
    let mut fresh = reopened(&mut e);
    assert_eq!(state(&mut fresh)["bars"][1]["numerator"], 3);
}
#[test]
fn ms092_additive_meters_beam_by_group() {
    let mut e = new(2, "2+2+3/8", &["flute"]);
    for i in 0..7 {
        put(&mut e, 0, i * E, 4, -3);
    }
    let mut fresh = reopened(&mut e);
    let plan = state(&mut fresh)["plans"][0].clone();
    let lines = plan["lines"].as_array().unwrap().iter();
    let mut beams: Vec<_> = lines
        .filter(|l| l[4] == 0.5)
        .map(|l| (l[0].as_f64().unwrap(), l[2].as_f64().unwrap()))
        .collect();
    beams.sort_by(|a, b| a.0.total_cmp(&b.0));
    let heads = plan["glyphs"].as_array().unwrap().iter();
    let heads: Vec<_> = heads
        .filter(|g| g[0] == "\u{e0a4}")
        .map(|g| g[1].as_f64().unwrap())
        .collect();
    let within = |b: &(f64, f64)| {
        heads
            .iter()
            .filter(|x| **x > b.0 - 1.5 && **x < b.1)
            .count()
    };
    assert_eq!(beams.iter().map(within).collect::<Vec<_>>(), [2, 2, 3]);
}
#[test]
fn ms111_an_empty_bar_shows_one_centered_rest() {
    let mut e = new(1, "7/8", &["flute"]);
    put(&mut e, 0, 0, 4, -3);
    ok(&mut e, json!({"op":"delete","staff":0,"slot":0}));
    let mut fresh = reopened(&mut e);
    let state = state(&mut fresh);
    let glyphs = state["plans"][0]["glyphs"].as_array().unwrap();
    assert_eq!(glyphs.len(), 1);
    assert_eq!(glyphs[0][0], "\u{e4e3}");
    assert_eq!(state["bars"][0]["ticks"], 7 * E);
    assert!(events(&mut fresh, 0).is_empty());
}
#[test]
fn ms129_one_range_prefers_flats() {
    let mut e = new(5, "4/4", &["piano"]);
    let bar = 4 * Q;
    for i in 0..5 {
        put(&mut e, 0, i * bar, 3, -2);
        ok(
            &mut e,
            json!({"op":"move","staff":0,"slot":i * bar,"pitch":3,"delta":0,"alter":1}),
        );
        put(&mut e, 0, i * bar + Q, 4, -2);
    }
    let sound = |e: &Editor| {
        heard(e)
            .iter()
            .map(|n| (n.start, n.midi))
            .collect::<Vec<_>>()
    };
    let before = sound(&e);
    ok(
        &mut e,
        json!({"op":"respell","staff":0,"slot":2 * bar,"last":4 * bar - E,"flats":true}),
    );
    assert_eq!(sound(&e), before);
    let state = state(&mut e);
    let signs: Vec<_> = state["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["alterations"][0].as_i64().unwrap())
        .collect();
    assert_eq!(signs, [1, 0, 1, 0, -1, 0, -1, 0, 1, 0]);
}
#[test]
fn ms130_every_accidental_looks_different() {
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 4, -2);
    let mut seen = Vec::new();
    for (alter, sign) in [(2, "auto"), (-2, "auto"), (0, "show"), (0, "bracket")] {
        ok(
            &mut e,
            json!({"op":"move","staff":0,"slot":0,"pitch":4,"delta":0,"alter":alter}),
        );
        ok(
            &mut e,
            json!({"op":"look","staff":0,"slot":0,"action":"sign","sign":sign}),
        );
        let mut fresh = reopened(&mut e);
        let plan = state(&mut fresh)["plans"][0].clone();
        let signs = plan["glyphs"].as_array().unwrap().iter();
        let signs = signs.filter_map(|g| {
            g[0].as_str()
                .filter(|c| ("\u{e260}".."\u{e26c}").contains(c))
        });
        seen.push(signs.map(str::to_owned).collect::<Vec<_>>());
    }
    assert_eq!(seen[0], ["\u{e263}"]);
    assert_eq!(seen[1], ["\u{e264}"]);
    assert_eq!(seen[2], ["\u{e261}"]);
    seen[3].sort();
    assert_eq!(seen[3], ["\u{e261}", "\u{e26a}", "\u{e26b}"]);
}
#[test]
fn ms133_a_new_dynamic_replaces_the_old() {
    let mut e = new(2, "4/4", &["piano"]);
    put(&mut e, 0, 0, 4, -2);
    say(&mut e, 0, "p");
    let soft = heard(&e)[0].velocity;
    say(&mut e, 0, "ff");
    assert!(heard(&e)[0].velocity > soft);
    let marks = &e.session.document().scores[0].marks;
    assert_eq!(
        marks.iter().filter(|m| m.kind == MarkKind::Dynamic).count(),
        1
    );
}
#[test]
fn ms136_ms137_hairpins_move_towards_their_goal() {
    let mut e = new(4, "4/4", &["piano"]);
    for i in 0..9 {
        put(&mut e, 0, i * Q, 4, -2);
    }
    let pin =
        |to: usize, text: &str| json!({"op":"expression","staff":0,"slot":0,"end":to,"text":text});
    let force = |e: &Editor| heard(e).iter().map(|n| n.velocity).collect::<Vec<_>>();
    ok(&mut e, pin(4 * Q, "p < f"));
    let up = force(&e);
    assert!(up[..5].windows(2).all(|p| p[0] < p[1]), "{up:?}");
    assert_eq!((up[0], up[4]), (48, 96));
    ok(&mut e, pin(4 * Q, "ff > p"));
    let short = force(&e);
    assert_eq!((short[0], short[4]), (112, 48));
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, pin(8 * Q, "ff > p"));
    let long = force(&e);
    assert!(
        long.windows(2).all(|p| p[0] > p[1]) && long[4] > 48,
        "{long:?}"
    );
    assert_eq!(long[8], 48);
}
#[test]
fn ms140_ms141_ties_join_only_their_heads() {
    let mut e = new(2, "4/4", &["piano"]);
    put(&mut e, 0, 0, 4, -2);
    put(&mut e, 0, Q, 4, -2);
    ok(&mut e, json!({"op":"tie","staff":0,"slot":0,"length":-2}));
    let notes = heard(&e);
    assert_eq!(notes.len(), 1);
    // Notiert 48 000 Frames, das letzte Glied gibt nach 92 % seiner Dauer frei.
    assert_eq!(notes[0].end, 46_080);
    let mut e = new(2, "4/4", &["piano"]);
    for (slot, own) in [(0, [0, 2, 4]), (Q, [1, 3, 4])] {
        for pitch in own {
            put(&mut e, 0, slot, pitch, -2);
        }
    }
    ok(&mut e, json!({"op":"tie","staff":0,"slot":0,"length":-2}));
    let half = u64::from(RATE) / 2;
    let notes = heard(&e);
    assert_eq!(notes.iter().filter(|n| n.start == half).count(), 2);
    assert_eq!(notes.iter().filter(|n| n.start == 0).count(), 3);
}
#[test]
fn ms145_ms146_fermatas_hold_longer() {
    let mut e = new(2, "4/4", &["piano"]);
    say(&mut e, 0, "tempo 60");
    for i in 0..4 {
        put(&mut e, 0, i * Q, 4, -2);
    }
    for (i, text) in ["fermate 120%", "fermate 150%", "fermate 200%"]
        .iter()
        .enumerate()
    {
        say(&mut e, i * Q, text);
    }
    let at: Vec<_> = heard(&e).iter().map(|n| n.start).collect();
    let long: Vec<_> = at.windows(2).map(|p| p[1] - p[0]).collect();
    assert!(long[0] < long[1] && long[1] < long[2], "{long:?}");
    let mut e = new(2, "4/4", &["piano"]);
    say(&mut e, 0, "tempo 60");
    put(&mut e, 0, 0, Value::Null, -2);
    for staff in [0, 1] {
        put(&mut e, staff, Q, 4, -2);
    }
    say(&mut e, 0, "fermate 200%");
    assert!(heard(&e).iter().all(|n| n.start == 2 * u64::from(RATE)));
}
#[test]
fn ms155_afternotes_sound_before_the_next_onset() {
    let mut e = new(2, "4/4", &["piano"]);
    put(&mut e, 0, 0, 0, -2);
    put(&mut e, 0, Q, 4, -2);
    say(&mut e, 0, "nachschlag d e");
    let notes = heard(&e);
    assert_eq!(
        notes.iter().map(|n| n.midi).collect::<Vec<_>>(),
        [60, 62, 64, 67]
    );
    assert!(notes.windows(2).all(|p| p[0].start < p[1].start));
    assert_eq!(notes[3].start, u64::from(RATE) / 2);
}
#[test]
fn ms346_scaled_pastes_take_half_and_twice_the_time() {
    let mut e = new(6, "4/4", &["piano"]);
    for i in 0..4 {
        put(&mut e, 0, i * Q, i as i32, -2);
    }
    ok(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":3 * Q}));
    let paste = |slot: usize, scale: i8| json!({"op":"paste","staff":0,"slot":slot,"scale":scale});
    ok(&mut e, paste(4 * Q, -1));
    ok(&mut e, paste(8 * Q, 1));
    let own: Vec<_> = events(&mut e, 0)
        .into_iter()
        .filter(|e| !e.2.is_empty())
        .collect();
    let length = |from: usize| own[from..from + 4].iter().map(|e| e.1).sum::<usize>();
    assert_eq!((length(4), length(8)), (2 * Q, 8 * Q));
}

#[test]
fn ms040_dots_reach_seven_sixteenths() {
    let mut e = new(2, "4/4", &["piano"]);
    put(&mut e, 0, 0, 4, -2);
    for (dots, ticks) in [(1, 3 * E), (2, 7 * E / 2), (0, Q), (2, 7 * E / 2)] {
        ok(
            &mut e,
            json!({"op":"resize","staff":0,"slot":0,"length":-2,"dotted":dots}),
        );
        assert_eq!(events(&mut e, 0), [(0, ticks, vec![4])]);
    }
    let plan = state(&mut e)["plans"][0].clone();
    let glyphs = plan["glyphs"].as_array().unwrap().iter();
    assert_eq!(glyphs.filter(|g| g[0] == "\u{e1e7}").count(), 2);
    let text = musicxml::export(e.session.document()).unwrap();
    assert_eq!(text.matches("<dot/>").count(), 2);
    let path = std::env::temp_dir().join(format!("{}.musicxml", id().unwrap()));
    std::fs::write(&path, text).unwrap();
    let mut again = Editor::new().unwrap();
    ok(&mut again, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(events(&mut again, 0)[0], (0, 7 * E / 2, vec![4]));
    // Drei Punkte und Punkte unter dem kürzesten Wert gibt es nicht.
    for (length, dots) in [(-2, 3), (-5, 2), (-6, 1)] {
        let wish = json!({"op":"resize","staff":0,"slot":0,"length":length,"dotted":dots});
        let reply = e.request(wish.to_string().as_bytes());
        assert!(reply.get("error").is_some(), "{wish}");
    }
}
#[test]
fn ms095_old_meter_signs_keep_the_length() {
    for (plain, sign, unit) in [("4/4", "C", 4), ("2/2", "C|", 2)] {
        let mut e = new(2, plain, &["piano"]);
        put(&mut e, 0, 4 * Q, 4, -2);
        let sound = |e: &Editor| {
            heard(e)
                .iter()
                .map(|n| (n.start, n.end))
                .collect::<Vec<_>>()
        };
        let before = sound(&e);
        for (text, classic) in [(sign, true), (plain, false), (sign, true)] {
            ok(&mut e, json!({"op":"meter","first":0,"last":1,"text":text}));
            let bar = state(&mut e)["bars"][0].clone();
            assert_eq!(bar["classic"] == true, classic);
            assert_eq!(
                (&bar["ticks"], &bar["denominator"]),
                (&json!(4 * Q), &json!(unit))
            );
            assert_eq!(sound(&e), before);
        }
        let text = musicxml::export(reopened(&mut e).session.document()).unwrap();
        assert!(text.contains(if unit == 4 { "\"common\"" } else { "\"cut\"" }));
    }
}

#[test]
fn ms056_a_trade_keeps_the_displaced_phrase() {
    let mut e = new(4, "4/4", &["piano"]);
    for (i, pitch) in [0, 1, 7, 8].into_iter().enumerate() {
        put(&mut e, 0, [0, Q, 4 * Q, 5 * Q][i], pitch, -2);
    }
    say(&mut e, 0, "mf");
    ok(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":Q}));
    let before = events(&mut e, 0);
    ok(
        &mut e,
        json!({"op":"trade","staff":0,"slot":4 * Q,"last":5 * Q}),
    );
    ok(&mut e, json!({"op":"trade","staff":0,"slot":0,"last":Q}));
    let pitches = |e: &mut Editor| {
        let own = events(e, 0).into_iter().filter(|e| !e.2.is_empty());
        own.map(|e| (e.0, e.2[0])).collect::<Vec<_>>()
    };
    assert_eq!(pitches(&mut e), [(0, 7), (Q, 8), (4 * Q, 0), (5 * Q, 1)]);
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(events(&mut e, 0), before);
    // Beim Einsetzen kommt die verdrängte Phrase unverändert zurück.
    ok(&mut e, json!({"op":"paste","staff":1,"slot":0}));
    let own = events(&mut e, 1);
    assert_eq!((own[0].2.clone(), own[1].2.clone()), (vec![0], vec![1]));
    let wrong = json!({"op":"trade","staff":0,"slot":0,"last":0});
    assert!(e.request(wrong.to_string().as_bytes())["error"].is_string());
}
#[test]
fn ms347_removed_time_closes_the_bar_in_every_staff() {
    let mut e = new(3, "4/4", &["flute", "violin"]);
    for i in 0..5 {
        put(&mut e, 0, i * Q, i as i32, -2);
    }
    // Eine Halbe über dem Schnitt wird kürzer.
    put(&mut e, 1, 0, 2, -1);
    put(&mut e, 1, 2 * Q, 4, -1);
    say(&mut e, 2 * Q, "ff");
    ok(&mut e, json!({"op":"trim","staff":0,"slot":Q,"end":2 * Q}));
    let sounding = |e: &mut Editor, staff: usize| {
        let own = events(e, staff).into_iter();
        own.filter(|e| !e.2.is_empty()).collect::<Vec<_>>()
    };
    assert_eq!(
        sounding(&mut e, 0),
        [
            (0, Q, vec![0]),
            (Q, Q, vec![2]),
            (2 * Q, Q, vec![3]),
            (4 * Q, Q, vec![4])
        ]
    );
    assert_eq!(sounding(&mut e, 1), [(0, Q, vec![2]), (Q, 2 * Q, vec![4])]);
    let marks = state(&mut e)["marks"].clone();
    let loud = marks
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["value"] == "ff");
    assert_eq!(loud.unwrap()["slot"], Q);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(sounding(&mut e, 0).len(), 5);
}
#[test]
fn ms349_an_inserted_eighth_moves_what_follows() {
    let mut e = new(4, "4/4", &["piano"]);
    for i in 0..5 {
        put(&mut e, 0, i * Q, i as i32, -2);
    }
    put(&mut e, 0, 5 * Q, 6, -1);
    put(&mut e, 1, 0, -7, 0);
    say(&mut e, 2 * Q, "nachschlag c");
    let before = events(&mut e, 0);
    let starts = |e: &Editor| {
        let mut all = heard(e);
        all.retain(|n| n.midi >= 60);
        all.iter().map(|n| (n.midi, n.start)).collect::<Vec<_>>()
    };
    let old = starts(&e);
    let push = |e: &mut Editor, slot: usize| {
        ok(
            e,
            json!({"op":"insert","staff":0,"slot":slot,"pitch":9,"length":-3,"push":true}),
        );
    };
    push(&mut e, Q);
    assert_eq!(events(&mut e, 0)[1], (Q, E, vec![9]));
    // Alles Folgende klingt genau eine Achtel später, auch über Taktstriche.
    let step = u64::from(RATE) / 4;
    let mut wanted: Vec<_> = old
        .iter()
        .map(|&(m, t)| (m, if t < 24_000 { t } else { t + step }))
        .collect();
    wanted.push((76, 24_000));
    wanted.sort_by_key(|n| n.1);
    assert_eq!(starts(&e), wanted);
    assert_eq!(events(&mut e, 1), [(0, 4 * Q, vec![-7])]);
    // Die zweite Achtel rückt die geteilten Noten wieder an ihren Platz.
    push(&mut e, Q);
    let own = events(&mut e, 0);
    let moved: Vec<_> = before
        .iter()
        .skip(1)
        .map(|e| (e.0 + Q, e.1, e.2.clone()))
        .collect();
    let sounding = |own: &[(usize, usize, Vec<i64>)]| {
        own.iter()
            .filter(|e| !e.2.is_empty())
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(sounding(&own)[3..], sounding(&moved));
    for _ in 0..2 {
        ok(
            &mut e,
            json!({"op":"trim","alone":true,"staff":0,"slot":Q,"end":Q + E}),
        );
    }
    assert_eq!(sounding(&events(&mut e, 0)), sounding(&before));
    assert_eq!(starts(&e), old);
}
