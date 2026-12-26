//! Fälle der Prüfmatrix, die mehrere Anfragen des Editors verbinden. Jeder
//! Test folgt dem Wortlaut seines Falls und trägt dessen Nummer im Namen.
use super::*;
mod acceptance;
mod course;
mod entry;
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

/// Gabel als Beginn, Ende und Angaben.
fn wedge(e: &mut Editor) -> Value {
    let state = state(e);
    let mut all = state["marks"].as_array().unwrap().iter();
    all.find(|m| m["kind"] == "hairpin").unwrap().clone()
}
/// Beginn, Ende, Höhe und Anschlag aller Töne.
fn sounds(e: &Editor) -> Vec<(u64, u64, u8, u8)> {
    let note = |n: &Note| (n.start, n.end, n.midi, n.velocity);
    heard(e).iter().map(note).collect()
}
fn velocities(e: &Editor) -> Vec<u8> {
    heard(e).iter().map(|n| n.velocity).collect()
}
#[test]
fn ms137_a_longer_diminuendo_ends_at_its_new_anchor() {
    let mut e = new(4, "4/4", &["flute"]);
    for i in 0..12 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":4*Q,"text":"ff > p"}),
    );
    let before = velocities(&e);
    assert_eq!(
        (before[0], before[2], before[4], before[8]),
        (112, 80, 48, 48)
    );
    let own = wedge(&mut e);
    ok(&mut e, json!({"op":"wedge","id":own["id"],"bars":1}));
    assert_eq!(wedge(&mut e)["end"], 8 * Q);
    let after = velocities(&e);
    assert_eq!((after[0], after[4], after[8]), (112, 80, 48));
    assert!(after.windows(2).all(|p| p[0] >= p[1]), "{after:?}");
    // Um einen Einsatz zurück, die Zieldynamik wandert mit.
    ok(&mut e, json!({"op":"wedge","id":own["id"],"by":-1}));
    assert_eq!(wedge(&mut e)["end"], 7 * Q);
    assert_eq!(velocities(&e)[7], 48);
    let far = json!({"op":"wedge","id":own["id"],"by":-50});
    assert!(e.request(far.to_string().as_bytes())["error"].is_string());
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(velocities(&e), before);
}
#[test]
fn ms138_the_look_of_a_hairpin_survives_a_page_break() {
    let mut e = new(8, "4/4", &["flute"]);
    for i in 0..32 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":8*Q,"end":24*Q,"text":"f > o"}),
    );
    let own = wedge(&mut e);
    assert_eq!((&own["niente"], &own["open"]), (&json!(true), &json!(12)));
    ok(
        &mut e,
        json!({"op":"wedge","id":own["id"],"open":24,"tilt":-10}),
    );
    ok(
        &mut e,
        json!({"op":"breaks","list":[{"bar":4,"kind":"page"}]}),
    );
    let mut e = reopened(&mut e);
    let own = wedge(&mut e);
    assert_eq!(
        (&own["niente"], &own["open"], &own["tilt"]),
        (&json!(true), &json!(24), &json!(-10))
    );
    let lines: Vec<Vec<f64>> = serde_json::from_value(own["strokes"].clone()).unwrap();
    // Zwei Schenkel je Seite, ohne Sprung in Weite und Neigung.
    assert_eq!(lines.len(), 4);
    assert!(lines[0][0] < lines[2][0]);
    let wide = |a: &[f64], b: &[f64], i: usize| b[i] - a[i];
    let sp = 28. / 3.;
    assert!((wide(&lines[0], &lines[1], 2) - 2.4 * sp).abs() < 0.01);
    let (left, right) = (wide(&lines[0], &lines[1], 4), wide(&lines[2], &lines[3], 2));
    assert!((left - 1.2 * sp).abs() < 0.01 && (left - right).abs() < 0.01);
    assert!(wide(&lines[2], &lines[3], 4).abs() < 0.01);
    let middle = |a: &[f64], b: &[f64], i: usize| (a[i] + b[i]) / 2.;
    let rise = middle(&lines[0], &lines[1], 4) - middle(&lines[0], &lines[1], 2);
    assert!((rise + 0.5 * sp).abs() < 0.01, "{rise}");
    assert_eq!(own["runs"].as_array().unwrap().len(), 1);
    // Im Nichts bleibt nur der leiseste Anschlag.
    assert_eq!(velocities(&e)[24], 1);
}
#[test]
fn a_silent_side_replaces_its_dynamic() {
    let mut e = new(1, "4/4", &["flute"]);
    for i in 0..4 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":3*Q,"text":"p < f"}),
    );
    let own = wedge(&mut e);
    ok(&mut e, json!({"op":"wedge","id":own["id"],"niente":true}));
    let state = state(&mut e);
    let all = state["marks"].as_array().unwrap().iter();
    let levels: Vec<_> = all.filter(|m| m["kind"] == "dynamic").collect();
    assert_eq!(levels.len(), 1);
    assert_eq!(levels[0]["value"], "f");
    let heard = velocities(&e);
    assert_eq!((heard[0], heard[3]), (1, 96));
    assert!(heard.windows(2).all(|p| p[0] < p[1]), "{heard:?}");
}
#[test]
fn ms139_words_and_hairpin_sound_alike() {
    let mut e = new(2, "4/4", &["flute"]);
    for i in 0..8 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":4*Q,"text":"p < f"}),
    );
    let before = velocities(&e);
    let own = wedge(&mut e);
    ok(&mut e, json!({"op":"wedge","id":own["id"],"words":true}));
    let own = wedge(&mut e);
    assert_eq!(own["runs"][0][3], "cresc.");
    assert_eq!(own["strokes"], json!([]));
    assert!(!own["dashed"].as_array().unwrap().is_empty());
    assert_eq!(velocities(&e), before);
    // Dasselbe in Worten eingegeben.
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, json!({"op":"undo"}));
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":4*Q,"text":"p cresc. f"}),
    );
    assert_eq!(velocities(&e), before);
    assert_eq!(wedge(&mut e)["words"], true);
}
#[test]
fn ms144_an_open_tie_needs_no_target() {
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 5, -1);
    put(&mut e, 0, 2 * Q, 5, -1);
    let plain = sounds(&e);
    let ink = |e: &mut Editor| state(e)["plans"][0]["curves"].as_array().unwrap().len();
    assert_eq!(ink(&mut e), 0);
    say(&mut e, 2 * Q, "l.v.");
    assert_eq!(ink(&mut e), 1);
    let ringing = sounds(&e);
    assert_eq!(ringing.len(), plain.len());
    assert_eq!(ringing[0], plain[0]);
    assert!(ringing[1].1 >= plain[1].1 + 2 * u64::from(RATE));
    let score = &e.session.document().scores[0];
    assert!(score.marks.iter().all(|m| m.kind != MarkKind::Tie));
    e.session.document().validate().unwrap();
    // Am ersten Ton endet das Ausklingen am nächsten gleichen Anschlag.
    say(&mut e, 0, "laissez vibrer");
    let both = sounds(&e);
    assert_eq!(both[0].1, both[1].0);
    assert_eq!(events(&mut e, 0).len(), 2);
}
#[test]
fn ms150_only_the_neighbour_of_a_trill_changes() {
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 5, 0);
    say(&mut e, 0, "triller");
    let tones = |e: &Editor| {
        let mut all: Vec<_> = heard(e).iter().map(|n| n.midi).collect();
        let count = all.len();
        all.sort_unstable();
        all.dedup();
        (count, all)
    };
    let (count, plain) = tones(&e);
    assert_eq!(plain, [69, 71]);
    say(&mut e, 0, "triller b");
    assert_eq!(tones(&e), (count, vec![69, 70]));
    let small = |e: &mut Editor| state(e)["plans"][0]["small"][0][0].clone();
    assert_eq!(small(&mut e), "\u{e260}");
    say(&mut e, 0, "triller #");
    assert_eq!(tones(&e), (count, vec![69, 72]));
    assert_eq!(small(&mut e), "\u{e262}");
    let mut e = reopened(&mut e);
    assert_eq!(tones(&e), (count, vec![69, 72]));
    // Noch einmal „triller“ nimmt ihn samt Nebennote fort.
    say(&mut e, 0, "triller");
    assert_eq!(tones(&e), (1, vec![69]));
}
#[test]
fn ms150_the_accidental_follows_the_transposition() {
    let mut e = new(1, "4/4", &["bb-clarinet"]);
    ok(&mut e, json!({"op":"lens","part":0,"written":true}));
    put(&mut e, 0, 0, 6, 0);
    let small = |e: &mut Editor| state(e)["plans"][0]["small"][0][0].clone();
    say(&mut e, 0, "triller #");
    assert_eq!(small(&mut e), "\u{e262}");
    let mut heard: Vec<_> = heard(&e).iter().map(|n| n.midi).collect();
    heard.sort_unstable();
    heard.dedup();
    // Geschrieben h und cis, klingend a und h.
    assert_eq!(heard, [69, 71]);
    ok(&mut e, json!({"op":"lens","part":0}));
    assert_eq!(small(&mut e), "\u{e261}");
}
#[test]
fn a_value_too_long_for_its_bar_is_split_and_tied() {
    let shape = |e: &mut Editor| -> Vec<(usize, i64, i64, bool)> {
        let state = state(e);
        let own = state["events"].as_array().unwrap().iter();
        own.map(|x| {
            let of = |k: &str| x[k].as_i64().unwrap();
            let slot = x["slot"].as_u64().unwrap() as usize;
            (slot, of("length"), of("dotted"), x["tied"] == true)
        })
        .collect()
    };
    let split = [(3 * Q, -2, 0, true), (4 * Q, -1, 1, false)];
    // Eine Ganze auf Schlag 4 wird Viertel und punktierte Halbe.
    let mut e = new(2, "4/4", &["flute"]);
    put(&mut e, 0, 3 * Q, 5, 0);
    assert_eq!(shape(&mut e), split);
    assert_eq!(sounds(&e).len(), 1);
    // Ebenso, wenn eine vorhandene Viertel länger wird, auch mit Zeichen.
    let mut e = new(2, "4/4", &["flute"]);
    put(&mut e, 0, 3 * Q, 5, -2);
    say(&mut e, 3 * Q, "akzent");
    let longer = |length: i32| json!({"op":"resize","staff":0,"voice":0,"slot":3 * Q,"length":length,"dotted":0});
    ok(&mut e, longer(0));
    assert_eq!(shape(&mut e), split);
    assert_eq!(state(&mut e)["events"][0]["signs"], json!(["accent"]));
    // Der übergebundene Rest gehört zum Wert und folgt ihm.
    ok(&mut e, longer(-1));
    let half = [(3 * Q, -2, 0, true), (4 * Q, -2, 0, false)];
    assert_eq!(shape(&mut e), half);
    ok(&mut e, longer(0));
    assert_eq!(shape(&mut e), split);
    let wish = longer(1).to_string();
    assert!(e.request(wish.as_bytes())["error"].is_string());
    assert_eq!(shape(&mut e), split);
    // Pausen im nächsten Takt weichen, Töne nicht.
    let mut e = new(2, "4/4", &["flute"]);
    put(&mut e, 0, 4 * Q, Value::Null, 0);
    put(&mut e, 0, 3 * Q, 5, 0);
    assert_eq!(shape(&mut e), [split[0], split[1], (7 * Q, -2, 0, false)]);
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, json!({"op":"undo"}));
    put(&mut e, 0, 4 * Q, 7, -2);
    let wish = json!({"op":"insert","staff":0,"slot":3 * Q,"pitch":5,"length":0});
    assert!(e.request(wish.to_string().as_bytes())["error"].is_string());
    // Auf einer Pause gilt der gewählte Wert, nicht die Länge der Pause.
    let mut e = new(2, "4/4", &["flute"]);
    put(&mut e, 0, 0, Value::Null, -2);
    put(&mut e, 0, 0, 5, -1);
    assert_eq!(shape(&mut e), [(0, -1, 0, false)]);
}
#[test]
fn chosen_heads_climb_by_steps_and_notes_split_when_moved() {
    let mut e = new(2, "4/4", &["flute"]);
    ok(
        &mut e,
        json!({"op":"key","text":"D-Dur","first":0,"last":1,"notes":"keep"}),
    );
    for pitch in [0, 2, 4] {
        put(&mut e, 0, 2 * Q, pitch, -1);
    }
    let heads = |e: &mut Editor| {
        let own = state(e)["events"][0].clone();
        (own["pitches"].clone(), own["alterations"].clone())
    };
    // Nur der mittlere Ton steigt, Fis und Cis folgen der Tonart.
    let climb = |pitch: Value, steps: i32| json!({"op":"nudge","staff":0,"voice":0,"slot":2 * Q,"last":2 * Q,"pitch":pitch,"steps":steps,"down":steps < 0});
    ok(&mut e, climb(json!(2), 1));
    assert_eq!(heads(&mut e), (json!([0, 3, 4]), json!([1, 1, 0])));
    ok(&mut e, climb(Value::Null, 3));
    assert_eq!(heads(&mut e), (json!([3, 6, 7]), json!([1, 0, 1])));
    ok(&mut e, json!({"op":"undo"}));
    // Gleiche Töne werden ein Einklang, G und Gis passen nicht auf einen Platz.
    ok(&mut e, climb(json!(3), 1));
    assert_eq!(heads(&mut e), (json!([0, 4, 4]), json!([1, 0, 0])));
    ok(&mut e, json!({"op":"undo"}));
    ok(
        &mut e,
        json!({"op":"move","staff":0,"slot":2 * Q,"pitch":4,"delta":0,"alter":1}),
    );
    let wish = climb(json!(3), 1).to_string();
    assert!(e.request(wish.as_bytes())["error"].is_string());
    ok(&mut e, json!({"op":"undo"}));
    // Eine Halbe auf Schlag 4 wird geteilt und behält ihre Töne.
    let shift = |from: usize, to: usize| json!({"op":"shift","staff":0,"voice":0,"slot":from,"last":from,"target":to});
    ok(&mut e, shift(2 * Q, 3 * Q));
    let now = state(&mut e)["events"].clone();
    assert_eq!(now.as_array().unwrap().len(), 2, "{now}");
    for (at, slot) in [(0, 3 * Q), (1, 4 * Q)] {
        assert_eq!(now[at]["slot"], slot);
        assert_eq!(now[at]["length"], -2);
        assert_eq!(now[at]["pitches"], json!([0, 3, 4]));
    }
    assert_eq!(sounds(&e).len(), 3);
    reopened(&mut e);
}
#[test]
fn ms094_one_staff_counts_its_own_meter() {
    let mut e = new(3, "3/4", &["flute", "violin"]);
    let wish = |text: &str| json!({"op":"meter","first":0,"last":0,"text":text,"alone":0});
    let mut preview = wish("18/16");
    preview["preview"] = true.into();
    assert_eq!(ok(&mut e, preview)["changed"], 1);
    ok(&mut e, wish("18/16"));
    let part = 3 * Q / 18;
    for i in 0..18 {
        put(&mut e, 0, i * part, 5, -4);
    }
    for i in 0..3 {
        put(&mut e, 1, i * Q, -7, -2);
    }
    let ends = |e: &mut Editor, staff: u64| -> Vec<u64> {
        let state = state(e);
        let own = state["events"].as_array().unwrap().iter();
        let own = own.filter(|x| x["staff"] == staff);
        own.map(|x| x["slot"].as_u64().unwrap() + x["ticks"].as_u64().unwrap())
            .collect()
    };
    let check = |e: &mut Editor| {
        let (above, below) = (ends(e, 0), ends(e, 1));
        assert_eq!((above.len(), below.len()), (18, 3));
        // Achtzehn eigene Sechzehntel und drei Viertel enden gleichzeitig.
        assert_eq!(above[17], below[2]);
        assert_eq!(above[17], 3 * Q as u64);
        let bars = state(e)["bars"].clone();
        let meter = |bar: usize, staff: usize| {
            let own = &bars[bar]["meters"][staff];
            (own["numerator"].as_u64().unwrap(), own["changed"] == true)
        };
        assert_eq!([meter(0, 0), meter(0, 1)], [(18, true), (3, true)]);
        // Danach zählt die Zeile wieder wie alle und sagt es auch.
        assert_eq!([meter(1, 0), meter(1, 1)], [(3, true), (3, false)]);
    };
    check(&mut e);
    let before = sounds(&e);
    let mut back = reopened(&mut e);
    check(&mut back);
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut read = Editor::new().unwrap();
    ok(&mut read, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    check(&mut read);
    assert_eq!(sounds(&read), before);
    let mut fails = |command: Value| {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply["error"].is_string(), "{command}: {reply}");
    };
    // Besetzte Takte, krumme Verhältnisse und fremde Ziele ändern nichts.
    fails(wish("3/4"));
    fails(json!({"op":"meter","first":1,"last":1,"text":"11/8","alone":0}));
    fails(json!({"op":"meter","first":0,"last":2,"text":"4/4"}));
    fails(json!({"op":"splitbar","slot":Q}));
    ok(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":part}));
    let paste = json!({"op":"paste","staff":0,"slot":3 * Q});
    assert!(e.request(paste.to_string().as_bytes())["error"].is_string());
    // Ein längerer Wert über den Taktstrich teilt sich in beide Zählungen.
    let mut e = new(2, "3/4", &["flute"]);
    ok(&mut e, wish("18/16"));
    put(&mut e, 0, 2 * Q, 5, -1);
    // Halbe = punktierte Viertel der eigenen Zählung und eine Achtel danach.
    let own: Vec<_> = {
        let state = state(&mut e);
        let own = state["events"].as_array().unwrap().iter();
        own.map(|x| {
            let of = |k: &str| x[k].as_i64().unwrap();
            (of("length"), of("dotted"), of("ticks"))
        })
        .collect()
    };
    assert_eq!(own, [(-2, 1, Q as i64), (-3, 0, E as i64)]);
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, wish("3/4"));
    assert!(state(&mut e)["bars"][0].get("meters").is_none());
}
#[test]
fn ms106_a_tuplet_divides_a_part_of_a_tuplet() {
    let mut e = new(2, "4/4", &["flute"]);
    let third = Q / 3;
    for i in 0..3 {
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":i * third,"pitch":5 + i,"length":-3,"tuplet":[3,2]}),
        );
    }
    let five = json!({"op":"triplet","staff":0,"slot":third,"tuplet":[5,4]});
    let state = ok(&mut e, five.clone());
    let spans = |state: &Value| -> Vec<(u64, u64, i64)> {
        let own = state["events"].as_array().unwrap().iter();
        own.map(|e| {
            let of = |k: &str| e[k].as_u64().unwrap();
            (of("slot"), of("ticks"), e["length"].as_i64().unwrap())
        })
        .collect()
    };
    // Eine Ganze hat 60 solche Werte, die äußere Gruppe endet weiter bei 1/4.
    let part = TickGrid::WHOLE / 60;
    let mut wanted = vec![(0, third as u64, -3)];
    wanted.extend((0..5).map(|i| ((third + i * part) as u64, part as u64, -5)));
    wanted.push((2 * third as u64, third as u64, -3));
    assert_eq!(spans(&state), wanted);
    for i in 1..5 {
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":third + i * part,"pitch":6,"length":-5,"tuplet":[5,4]}),
        );
    }
    let state = self::state(&mut e);
    assert_eq!(spans(&state), wanted);
    let glyphs = state["plans"][0]["glyphs"].as_array().unwrap().clone();
    let height = |digit: &str| {
        let own = glyphs.iter().find(|g| g[0] == digit).unwrap();
        own[2].as_f64().unwrap()
    };
    // Die innere Zahl steht näher an den Noten als die äußere.
    assert!((height("\u{e883}") - height("\u{e885}")).abs() > 1.5);
    assert_eq!(heard(&e).len(), 7);
    let before = sounds(&e);
    let mut back = reopened(&mut e);
    assert_eq!(spans(&self::state(&mut back)), wanted);
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut read = Editor::new().unwrap();
    ok(&mut read, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(spans(&self::state(&mut read)), wanted);
    assert_eq!(sounds(&read), before);
    // Kopieren nimmt beide Ebenen mit.
    ok(
        &mut e,
        json!({"op":"copy","staff":0,"slot":0,"last":2 * third}),
    );
    ok(&mut e, json!({"op":"paste","staff":0,"slot":4 * Q}));
    assert_eq!(heard(&e).len(), 14);
    ok(&mut e, json!({"op":"undo"}));
    // Eine dritte Ebene gibt es nicht.
    let deeper = json!({"op":"triplet","staff":0,"slot":third,"tuplet":[3,2]});
    assert!(e.request(deeper.to_string().as_bytes())["error"].is_string());
    // Ist nur noch ein Ton übrig, fasst dieselbe Teilung ihn zusammen.
    for i in 1..5 {
        ok(
            &mut e,
            json!({"op":"erase","staff":0,"slot":third + i * part,"pitch":6}),
        );
    }
    let state = ok(&mut e, five);
    let plain: Vec<_> = (0..3u64)
        .map(|i| (i * third as u64, third as u64, -3))
        .collect();
    assert_eq!(spans(&state), plain);
}
#[test]
fn ms107_the_number_of_a_tuplet_keeps_its_side() {
    let mut e = new(1, "4/4", &["flute"]);
    for i in 0..3 {
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":i * 2 * E / 3,"pitch":5,"length":-3,"triplet":true}),
        );
    }
    let before = sounds(&e);
    let height = |e: &mut Editor| {
        let plan = state(e)["plans"][0].clone();
        let glyphs = plan["glyphs"].as_array().unwrap().clone();
        let own = glyphs.iter().find(|g| g[0] == "\u{e883}").unwrap();
        own[2].as_f64().unwrap()
    };
    for (side, above) in [("above", true), ("below", false)] {
        ok(
            &mut e,
            json!({"op":"tupletnumber","staff":0,"slot":0,"side":side}),
        );
        assert_eq!(height(&mut e) < 0., above);
        assert_eq!(sounds(&e), before);
    }
    assert!(height(&mut reopened(&mut e)) > 0.);
}
#[test]
fn ms110_numbers_follow_the_counting_rule() {
    let mut e = new(14, "4/4", &["flute"]);
    ok(&mut e, json!({"op":"paging","every":5}));
    ok(&mut e, json!({"op":"count","bar":2,"counted":false}));
    ok(&mut e, json!({"op":"count","bar":8,"from":1}));
    let mut e = reopened(&mut e);
    let state = state(&mut e);
    let bars = state["bars"].as_array().unwrap();
    let numbers: Vec<_> = bars.iter().map(|b| b["number"].as_u64().unwrap()).collect();
    assert_eq!(numbers, [1, 2, 0, 3, 4, 5, 6, 7, 1, 2, 3, 4, 5, 6]);
    let shown: Vec<_> = (0..14).filter(|&i| bars[i]["numbered"] == true).collect();
    assert_eq!(shown, [5, 12]);
}
#[test]
fn ms116_the_display_rule_decides_about_naturals() {
    let mut e = new(4, "4/4", &["piano"]);
    ok(
        &mut e,
        json!({"op":"key","first":0,"last":3,"text":"D-Dur","notes":"keep"}),
    );
    ok(
        &mut e,
        json!({"op":"key","first":2,"last":3,"text":"F-Dur","notes":"keep"}),
    );
    let signs = |e: &mut Editor| {
        let bar = state(e)["bars"][2].clone();
        let list = bar["key_glyphs"].as_array().unwrap().clone();
        let glyphs = list.iter().map(|g| g[0].as_str().unwrap().to_owned());
        glyphs.collect::<Vec<_>>()
    };
    assert_eq!(signs(&mut e), ["\u{e261}", "\u{e261}", "\u{e260}"]);
    ok(&mut e, json!({"op":"paging","bare":1}));
    assert_eq!(signs(&mut e), ["\u{e260}"]);
    // C-Dur braucht die Auflösungszeichen, sonst stünde dort nichts.
    ok(
        &mut e,
        json!({"op":"key","first":2,"last":3,"text":"C-Dur","notes":"keep"}),
    );
    assert_eq!(signs(&mut e), ["\u{e261}", "\u{e261}"]);
}
#[test]
fn new_signs_survive_musicxml() {
    let mut e = new(2, "4/4", &["flute"]);
    for i in 0..8 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    say(&mut e, 0, "triller b");
    say(&mut e, 7 * Q, "lv");
    for (slot, end, text) in [(0, 2, "o < f"), (2, 4, "f dim p"), (4, 6, "p < ff")] {
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":slot*Q,"end":end*Q,"text":text}),
        );
    }
    let path = std::env::temp_dir().join(format!("{}.musicxml", id().unwrap()));
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("let-ring") && text.contains("<accidental-mark>flat"));
    let mut again = Editor::new().unwrap();
    ok(&mut again, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    let looks = |e: &mut Editor| {
        let state = state(e);
        let all = state["marks"].as_array().unwrap().iter();
        let own = all.filter(|m| m["kind"] == "hairpin");
        let mut own: Vec<_> = own
            .map(|m| {
                json!([
                    m["slot"],
                    m["end"],
                    m["value"],
                    m["words"],
                    m["niente"],
                    m["open"]
                ])
            })
            .collect();
        own.sort_by_key(|m| m[0].as_u64());
        own
    };
    assert_eq!(looks(&mut again), looks(&mut e));
    assert_eq!(sounds(&again), sounds(&e));
}
/// Seite, Mittellinien und ausgeblendete Zeilen je System.
fn systems(e: &mut Editor) -> Vec<(usize, Vec<f64>, Vec<usize>)> {
    let state = state(e);
    let all = state["systems"].as_array().unwrap().iter();
    let read = |s: &Value| {
        let page = s[0].as_u64().unwrap() as usize;
        let lines = serde_json::from_value(s[1].clone()).unwrap();
        let hidden = s.get(2).cloned().unwrap_or(json!([]));
        (page, lines, serde_json::from_value(hidden).unwrap())
    };
    all.map(read).collect()
}
/// Flöte, Klavier und Cello in drei Systemen zu je vier Takten. Die Flöte
/// schweigt im zweiten, das Klavier überall außer im ersten.
fn sparse() -> Editor {
    let mut e = new(12, "4/4", &["flute", "piano", "violoncello"]);
    let whole = 4 * Q;
    for bar in 0..12 {
        put(&mut e, 3, bar * whole, -7, 0);
        if !(4..8).contains(&bar) {
            put(&mut e, 0, bar * whole, 7, 0);
        }
    }
    put(&mut e, 1, 0, 2, 0);
    let rows = json!([{"bar":4,"kind":"line"},{"bar":8,"kind":"line"}]);
    ok(&mut e, json!({"op":"breaks","list":rows}));
    e
}
#[test]
fn ms068_silent_staves_leave_only_where_they_rest() {
    let mut e = sparse();
    let full = systems(&mut e);
    assert_eq!(full.len(), 3);
    assert!(full.iter().all(|s| s.2.is_empty()));
    let heard = sounds(&e);
    ok(&mut e, json!({"op":"paging","sparing":1}));
    let mut e = reopened(&mut e);
    let own = systems(&mut e);
    let hidden: Vec<_> = own.iter().map(|s| s.2.clone()).collect();
    assert_eq!(hidden, [vec![], vec![0, 1, 2], vec![1, 2]]);
    // Übrige Zeilen rücken zusammen, ausgeblendete nennen ihre Nachbarn.
    assert!(own[1].1.iter().all(|y| *y == own[1].1[3]));
    assert!(own[2].1[3] - own[2].1[0] < full[2].1[3] - full[2].1[0]);
    assert_eq!(own[2].1[1], own[2].1[0]);
    assert_eq!(sounds(&e), heard);
    // Eine Note holt die Zeile zurück, eine Dynamik ebenso.
    put(&mut e, 0, 20 * Q, 7, 0);
    assert_eq!(systems(&mut e)[1].2, [1, 2]);
    ok(
        &mut e,
        json!({"op":"expression","staff":1,"slot":32*Q,"text":"p"}),
    );
    // Dynamik des Klaviers ohne Noten hält beide Zeilen.
    assert!(systems(&mut e)[2].2.is_empty());
    // Auszug und fortlaufende Ansicht zeigen immer alles.
    ok(&mut e, json!({"op":"lens","endless":true}));
    assert!(systems(&mut e).iter().all(|s| s.2.is_empty()));
}
#[test]
fn ms069_a_kept_piano_stays_while_others_leave() {
    let mut e = sparse();
    ok(&mut e, json!({"op":"paging","sparing":1}));
    ok(&mut e, json!({"op":"keep","index":1,"on":true}));
    let mut e = reopened(&mut e);
    let hidden: Vec<_> = systems(&mut e).into_iter().map(|s| s.2).collect();
    assert_eq!(hidden, [vec![], vec![0], vec![]]);
    let list = ok(&mut e, json!({"op":"instruments"}));
    let kept: Vec<_> = (0..3)
        .map(|i| list["instruments"][i]["kept"].clone())
        .collect();
    assert_eq!(kept, [json!(false), json!(true), json!(false)]);
    ok(&mut e, json!({"op":"undo"}));
}
#[test]
fn a_tempo_over_a_hidden_flute_clears_the_notes_below() {
    let mut e = sparse();
    // Hohe Noten im Cello des zweiten Systems, darüber das Tempo.
    put(&mut e, 3, 16 * Q, 12, 0);
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":16*Q,"text":"tempo 90"}),
    );
    let height = |e: &mut Editor| {
        let state = state(e);
        let mut all = state["marks"].as_array().unwrap().iter();
        let own = all.find(|m| m["kind"] == "tempo").unwrap();
        own["y"].as_f64().unwrap()
    };
    let before = height(&mut e);
    ok(&mut e, json!({"op":"paging","sparing":1}));
    assert!(height(&mut e) < before - 28.);
}

/// Eigener Ordner eines Tests, er verschwindet am Ende.
struct Folder(std::path::PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let own = format!("velin-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(own);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn file(&self, name: &str) -> std::path::PathBuf {
        self.0.join(name)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
#[test]
fn ms005_own_fields_survive_saving_and_exchange() {
    let folder = Folder::new("ms005");
    let mut e = new(2, "4/4", &["flute"]);
    let wish = json!({
        "op":"details","title":"Morgen","subtitle":"Drei Skizzen","author":"A. Bach",
        "lyricist":"B. Feld","rights":"© 2026 & „frei“",
        "fields":[["Werkverzeichnis"," Op. 12 Nr. 3 "],["",""],["Anlass","<Feier>"]]
    });
    ok(&mut e, wish);
    let about = ok(&mut e, json!({"op":"about"}));
    let fields = json!([["Werkverzeichnis", "Op. 12 Nr. 3"], ["Anlass", "<Feier>"]]);
    assert_eq!(about["fields"], fields);
    let path = folder.file("Morgen.velin");
    ok(&mut e, json!({"op":"save","path":path}));
    let mut next = Editor::new().unwrap();
    let state = ok(&mut next, json!({"op":"open","path":path}));
    assert_eq!(ok(&mut next, json!({"op":"about"})), about);
    // Die Seite zeigt dieselben Texte und rückt neben dem Namen auf.
    let texts = json!(["Drei Skizzen", "B. Feld", "© 2026 & „frei“"]);
    assert_eq!(state["frame"]["page"]["texts"], texts);
    // MusicXML trägt alle Angaben mit.
    let file = folder.file("Morgen.musicxml");
    ok(&mut next, json!({"op":"musicxml","path":file}));
    let mut third = Editor::new().unwrap();
    ok(&mut third, json!({"op":"import","path":file}));
    assert_eq!(ok(&mut third, json!({"op":"about"})), about);
    // Ein Schritt nimmt alles zurück, Fehler ändern nichts.
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(ok(&mut e, json!({"op":"about"}))["fields"], json!([]));
    for bad in [
        json!({"op":"details","title":" "}),
        json!({"op":"details","title":"A","fields":[["","x"]]}),
        json!({"op":"details","title":"A","fields":[["a","x"],["a","y"]]}),
    ] {
        assert!(e.request(bad.to_string().as_bytes())["error"].is_string());
    }
    assert_eq!(ok(&mut e, json!({"op":"about"}))["title"], "Prüfung");
}
#[test]
fn ms009_an_earlier_version_comes_back_from_the_same_file() {
    let folder = Folder::new("ms009");
    let path = folder.file("Werk.velin");
    let mut e = new(2, "4/4", &["piano"]);
    let name = |e: &mut Editor, title: &str| {
        ok(e, json!({"op":"credits","title":title,"author":""}));
        ok(e, json!({"op":"save","path":path}));
    };
    let none = ok(&mut e, json!({"op":"versions"}));
    assert_eq!(none["versions"], json!([]));
    name(&mut e, "Erste Fassung");
    put(&mut e, 0, 0, 3, -2);
    name(&mut e, "Zweite Fassung");
    let list = ok(&mut e, json!({"op":"versions"}));
    assert_eq!(list["versions"].as_array().unwrap().len(), 1);
    assert_eq!(list["versions"][0]["title"], "Erste Fassung");
    let back = ok(&mut e, json!({"op":"restore","index":1}));
    assert_eq!(back["title"], "Erste Fassung");
    assert_eq!(back["dirty"], true);
    assert!(events(&mut e, 0).iter().all(|e| e.2.is_empty()));
    // Bis zum Speichern bleibt die Datei unberührt, danach ist sie die ältere.
    let file = velin_format::read_velin(&path).unwrap().document;
    assert_eq!(file.metadata.title, "Zweite Fassung");
    ok(&mut e, json!({"op":"save","path":path}));
    let list = ok(&mut e, json!({"op":"versions"}));
    assert_eq!(list["versions"][0]["title"], "Zweite Fassung");
    assert!(e.request(br#"{"op":"restore","index":9}"#)["error"].is_string());
}
#[test]
fn ms323_two_works_from_one_template_stay_apart() {
    let folder = Folder::new("ms323");
    let path = folder.file("Vorlagen/Meine Band.velin");
    let mut e = new(3, "3/4", &["alto-saxophone", "piano", "drumset"]);
    ok(
        &mut e,
        json!({"op":"ensemble","action":"name","index":0,"name":"Sax solo","short":"Sx."}),
    );
    put(&mut e, 0, 0, 3, -2);
    say(&mut e, 0, "mf");
    ok(&mut e, json!({"op":"paging","size":80}));
    ok(&mut e, json!({"op":"lens","part":1}));
    ok(&mut e, json!({"op":"paging","size":120}));
    ok(&mut e, json!({"op":"lens"}));
    ok(&mut e, json!({"op":"template","path":path}));
    ok(&mut e, json!({"op":"template","path":path}));
    let list = ok(
        &mut e,
        json!({"op":"templates","path":folder.file("Vorlagen")}),
    );
    assert_eq!(list["templates"].as_array().unwrap().len(), 1);
    assert_eq!(list["templates"][0]["name"], "Meine Band");
    assert_eq!(list["templates"][0]["parts"][0], "Sax solo");
    let start = |title: &str, count: usize| {
        let mut own = Editor::new().unwrap();
        let state = ok(
            &mut own,
            json!({"op":"create","count":count,"meter":"5/4","title":title,"key":"D-Dur","template":path}),
        );
        assert_eq!(state["bars"].as_array().unwrap().len(), count);
        assert_eq!(state["title"], title);
        assert_eq!(state["frame"]["page"]["size"], 80);
        assert_eq!(state["marks"], json!([]));
        assert_eq!(state["path"], Value::Null);
        assert_eq!(state["dirty"], false);
        let part = ok(&mut own, json!({"op":"lens","part":1}));
        assert_eq!(part["frame"]["page"]["size"], 120);
        ok(&mut own, json!({"op":"lens"}));
        own
    };
    let (mut one, mut two) = (start("Eins", 2), start("Zwei", 7));
    // „Mit Musik“ bringt auch Noten, Takte und Tonart mit, aber nicht den Titel.
    let full = folder.file("Vorlagen/Mit Musik.velin");
    ok(&mut e, json!({"op":"template","path":full,"music":true}));
    let mut own = Editor::new().unwrap();
    let state = ok(
        &mut own,
        json!({"op":"create","count":9,"meter":"5/4","title":"Drei","key":"D-Dur","template":full}),
    );
    assert_eq!(state["title"], "Drei");
    assert_eq!(state["bars"].as_array().unwrap().len(), 3);
    assert_eq!(events(&mut own, 0), events(&mut e, 0));
    assert_eq!(state["undo"], false);
    let list = ok(
        &mut e,
        json!({"op":"templates","path":folder.file("Vorlagen")}),
    );
    assert_eq!(list["templates"][1]["music"], true);
    let about = ok(&mut own, json!({"op":"about"}));
    assert_eq!(about["fields"], json!([]));
    let id = |e: &Editor| e.session.document().id();
    assert_ne!(id(&one), id(&two));
    let before = std::fs::read(&path).unwrap();
    put(&mut one, 0, 0, 5, -2);
    assert!(events(&mut two, 0).iter().all(|e| e.2.is_empty()));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    ok(
        &mut two,
        json!({"op":"save","path":folder.file("Zwei.velin")}),
    );
    reopened(&mut one);
}
#[test]
fn ms324_a_style_moves_without_music() {
    let folder = Folder::new("ms324");
    let path = folder.file("Quelle.velin");
    let mut source = new(2, "4/4", &["piano"]);
    let paging = json!({"op":"paging","size":75,"face":1,"weight":140,"paper":"A3","margin":20});
    let wanted = ok(&mut source, paging)["frame"]["page"].clone();
    ok(&mut source, json!({"op":"save","path":path}));
    let mut e = sparse();
    ok(&mut e, json!({"op":"paging","sparing":1}));
    let before = (0..5).map(|s| events(&mut e, s)).collect::<Vec<_>>();
    let names = state(&mut e)["frame"]["staves"].as_array().unwrap().len();
    let new = ok(&mut e, json!({"op":"style","path":path}))["frame"]["page"].clone();
    for key in ["size", "face", "weight", "paper", "margin", "mm"] {
        assert_eq!(new[key], wanted[key], "{key}");
    }
    assert_eq!(new["sparing"], 1);
    let after = (0..5).map(|s| events(&mut e, s)).collect::<Vec<_>>();
    assert_eq!(after, before);
    let state = state(&mut e);
    assert_eq!(state["frame"]["staves"].as_array().unwrap().len(), names);
    ok(&mut e, json!({"op":"undo"}));
    let mut e = reopened(&mut e);
    assert_eq!(
        ok(&mut e, json!({"op":"state"}))["frame"]["page"]["size"],
        100
    );
}

fn marks_of(e: &mut Editor, kind: &str) -> Vec<(u64, u64, String)> {
    let state = state(e);
    let all = state["marks"].as_array().unwrap().iter();
    let own = all.filter(|m| m["kind"] == kind);
    let mut list: Vec<_> = own
        .map(|m| {
            let text = m["text"].as_str().or(m["value"].as_str()).unwrap_or("");
            let number = |key: &str| m[key].as_u64().unwrap_or(0);
            (number("staff"), number("slot"), text.to_owned())
        })
        .collect();
    list.sort();
    list
}
#[test]
fn ms050_a_filter_leaves_lyrics_and_the_second_voice_alone() {
    let mut e = new(4, "4/4", &["soprano", "alto", "piano"]);
    let whole = 4 * Q;
    for staff in 0..2 {
        for beat in 0..4 {
            put(&mut e, staff, beat * Q, 4 + beat as i64, -2);
            put(&mut e, staff, whole + beat * Q, 8, -2);
        }
    }
    let second = |e: &mut Editor, slot: usize, pitch: i64| {
        ok(
            e,
            json!({"op":"insert","staff":1,"voice":1,"slot":slot,"pitch":pitch,"length":0}),
        );
    };
    second(&mut e, 0, -2);
    second(&mut e, whole, -4);
    let sing = |e: &mut Editor, slot: usize, text: &str| {
        ok(
            e,
            json!({"op":"lyrics","staff":0,"voice":0,"slot":slot,"verse":1,"text":text}),
        );
    };
    sing(&mut e, 0, "neu");
    sing(&mut e, whole, "alt");
    say(&mut e, 0, "mf");
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":Q,"text":"staccato"}),
    );
    let copy = json!({"op":"block","action":"copy","staff":0,"to":1,"slot":0,"end":whole,
        "skip":["lyric","voice2"]});
    let state = ok(&mut e, copy);
    assert_eq!(state["clip"]["staves"], 2);
    let before = state["events"].clone();
    ok(
        &mut e,
        json!({"op":"block","action":"paste","staff":0,"slot":whole}),
    );
    let own = |e: &mut Editor, staff: usize| {
        let all = events(e, staff).into_iter();
        let own = all.filter(|e| (whole..2 * whole).contains(&e.0));
        own.map(|e| e.2[0]).collect::<Vec<_>>()
    };
    assert_eq!(own(&mut e, 0), [4, 5, 6, 7]);
    let mut lower = own(&mut e, 1);
    lower.sort_unstable();
    assert_eq!(lower, [-4, 4, 5, 6, 7]);
    let texts: Vec<_> = marks_of(&mut e, "lyric").into_iter().map(|m| m.2).collect();
    assert_eq!(texts, ["neu", "alt"]);
    let loud = marks_of(&mut e, "dynamic");
    assert_eq!(
        loud.iter().map(|m| m.1).collect::<Vec<_>>(),
        [0, whole as u64]
    );
    // Alles war ein einziger Schritt.
    let back = ok(&mut e, json!({"op":"undo"}));
    assert_eq!(back["events"], before);
    ok(&mut e, json!({"op":"redo"}));
    reopened(&mut e);
}
#[test]
fn a_block_moves_between_staves_as_one_step() {
    let mut e = new(4, "4/4", &["flute", "bb-clarinet", "violoncello"]);
    for staff in 0..2 {
        for beat in 0..3 {
            put(&mut e, staff, beat * Q, 5 + staff as i64, -2);
        }
    }
    let first = state(&mut e)["events"].clone();
    let heard = sounds(&e);
    ok(
        &mut e,
        json!({"op":"block","action":"cut","staff":0,"to":1,"slot":0,"end":4*Q}),
    );
    let silent = |e: &mut Editor| {
        let all = (0..3).flat_map(|s| events(e, s)).collect::<Vec<_>>();
        all.iter().all(|e| e.2.is_empty())
    };
    assert!(silent(&mut e));
    // Unter der zweiten Zeile steht nur noch eine.
    let bad = e.request(br#"{"op":"block","action":"paste","staff":2,"slot":0}"#);
    assert!(bad["error"].as_str().unwrap().contains("fehlt eine"));
    ok(
        &mut e,
        json!({"op":"block","action":"paste","staff":1,"slot":4*Q}),
    );
    // Der Klang bleibt, die Klarinette liest ihn einen Ton höher.
    assert_eq!(sounds(&e).len(), heard.len());
    ok(&mut e, json!({"op":"undo"}));
    assert!(silent(&mut e));
    let back = ok(&mut e, json!({"op":"undo"}));
    assert_eq!(back["events"], first);
    ok(&mut e, json!({"op":"redo"}));
    ok(&mut e, json!({"op":"redo"}));
    assert_eq!(sounds(&e).len(), heard.len());
}
#[test]
fn ms048_a_list_of_notes_changes_in_one_step() {
    let mut e = new(2, "4/4", &["piano"]);
    for i in 0..8 {
        put(&mut e, 0, i * Q, 4, -2);
    }
    let list: Vec<_> = [0, 3, 6]
        .iter()
        .map(|i| json!({"op":"expression","staff":0,"voice":0,"slot":i*Q,"text":"accent"}))
        .collect();
    let signed = |state: &Value| {
        let all = state["events"].as_array().unwrap().iter();
        let own = all.filter(|e| e["signs"].as_array().is_some_and(|s| !s.is_empty()));
        own.map(|e| e["slot"].as_u64().unwrap() as usize / Q)
            .collect::<Vec<_>>()
    };
    let state = ok(&mut e, json!({"op":"each","list":list}));
    assert_eq!(signed(&state), [0, 3, 6]);
    let state = ok(&mut e, json!({"op":"undo"}));
    assert!(signed(&state).is_empty());
    assert_eq!(state["redo"], true);
    // Ein Fehler mittendrin ändert nichts und behält auch das Wiederholen.
    let half = json!([list[0], {"op":"expression","staff":9,"voice":0,"slot":0,"text":"accent"}]);
    let bad = e.request(json!({"op":"each","list":half}).to_string().as_bytes());
    assert!(bad["error"].is_string());
    let state = ok(&mut e, json!({"op":"state"}));
    assert!(signed(&state).is_empty());
    assert_eq!(state["redo"], true);
}
#[test]
fn ms055_signs_move_without_their_notes() {
    let mut e = new(1, "4/4", &["piano"]);
    for (i, pitch) in [4, 5, 6, 7].into_iter().enumerate() {
        put(&mut e, 0, i * Q, pitch, -2);
    }
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"text":"staccato"}),
    );
    let heights = |e: &mut Editor| events(e, 0).into_iter().map(|e| e.2).collect::<Vec<_>>();
    let before = heights(&mut e);
    ok(
        &mut e,
        json!({"op":"block","action":"copy","staff":0,"to":0,"slot":0,"end":Q,"skip":["notes"]}),
    );
    let state = ok(
        &mut e,
        json!({"op":"block","action":"paste","staff":0,"slot":2*Q}),
    );
    assert_eq!(heights(&mut e), before);
    let signs = |i: usize| state["events"][i]["signs"].clone();
    assert_eq!(signs(0), signs(2));
    assert_ne!(signs(0), signs(1));
}

/// Töne des ersten Instruments in einem Ausschnitt, bezogen auf dessen Beginn.
fn sounding(e: &Editor, from: usize, to: usize) -> Vec<(u64, u8)> {
    let whole = repeats::resolve(e.session.document()).unwrap();
    let line = Timeline::play(&whole.scores[0], 0, 1., Default::default()).unwrap();
    // Viertel bei 120 Schlägen dauern eine halbe Sekunde.
    let frame = |slot: usize| (slot * RATE as usize / 2 / Q) as u64;
    let own = line.notes.iter();
    let own = own.filter(|n| n.channel == 0 && (frame(from)..frame(to)).contains(&n.start));
    let mut all: Vec<_> = own.map(|n| (n.start - frame(from), n.midi)).collect();
    all.sort_unstable();
    all
}
#[test]
fn duplicating_brings_every_sign_along() {
    const BAR: usize = 4 * Q;
    let mut e = new(2, "4/4", &["flute", "violoncello"]);
    for beat in 0..4 {
        put(&mut e, 0, beat * Q, beat as i64, -2);
    }
    put(&mut e, 0, BAR, 5, 0);
    say(&mut e, 0, "p");
    say(&mut e, 0, "staccato");
    let double = |slot: usize, end: usize| json!({"op":"block","action":"double","staff":0,"to":0,"slot":slot,"end":end});
    let undo = e.session.undo_len();
    ok(&mut e, double(0, BAR));
    assert_eq!(e.session.undo_len(), undo + 1);
    let slots = |s: &Value| -> Vec<u64> {
        let events = s["events"].as_array().unwrap().iter();
        events.filter_map(|e| e["slot"].as_u64()).collect()
    };
    let all: Vec<u64> = (0..8).map(|b| b * Q as u64).collect();
    assert_eq!(slots(&state(&mut e)), all);
    let loud = |e: &mut Editor| -> Vec<u64> {
        let marks = found(e, "dynamic");
        marks.iter().filter_map(|m| m["slot"].as_u64()).collect()
    };
    assert_eq!(loud(&mut e), [0, BAR as u64]);
    // Am Ende wächst das Stück, alles in einem Schritt.
    ok(&mut e, double(BAR, 2 * BAR));
    assert_eq!(state(&mut e)["end"], 3 * BAR);
    assert_eq!(slots(&state(&mut e)).len(), 12);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(state(&mut e)["end"], 2 * BAR);
    ok(&mut e, json!({"op":"redo"}));
    // Ein Faulenzer kommt mit und klingt wie sein Vorbild.
    ok(&mut e, json!({"op":"extend","after":2,"count":3}));
    ok(
        &mut e,
        json!({"op":"again","staff":0,"slot":3*BAR,"bars":1}),
    );
    ok(&mut e, double(2 * BAR, 4 * BAR));
    let signs = found(&mut e, "again");
    assert_eq!(signs.len(), 2);
    assert_eq!(signs[1]["slot"], 5 * BAR);
    assert_eq!(sounding(&e, 5 * BAR, 6 * BAR).len(), 4);
    // Zwei Viertel weiter gibt es keinen ganzen Takt.
    let wish = json!({"op":"block","action":"copy","staff":0,"to":0,"slot":2*BAR,"end":4*BAR});
    ok(&mut e, wish);
    ok(&mut e, json!({"op":"extend","after":5,"count":3}));
    ok(
        &mut e,
        json!({"op":"block","action":"paste","staff":0,"slot":6*BAR+2*Q}),
    );
    assert_eq!(found(&mut e, "again").len(), 2);
}
/// Eine Änderung an vielen Stellen gilt überall, wo sie passt.
#[test]
fn many_places_change_at_once_and_the_rest_is_told() {
    let mut e = new(2, "4/4", &["flute", "piano"]);
    // Oben einzelne Töne, darunter Akkorde und dazwischen ein einzelner.
    for beat in 0..4 {
        put(&mut e, 0, beat * Q, beat as i64, -2);
        put(&mut e, 1, beat * Q, 2, -2);
        if beat != 2 {
            put(&mut e, 1, beat * Q, 4, -2);
        }
    }
    let at = |staff: usize, slot: usize, text: &str| json!({"op":"expression","staff":staff,"voice":0,"slot":slot,"end":null,"text":text});
    let spread = |list: Vec<Value>| json!({"op":"spread","list":list});
    let signs = |e: &mut Editor, staff: usize, name: &str| -> Vec<usize> {
        let all = state(e)["events"].as_array().unwrap().clone();
        let own = all.into_iter().filter(|e| e["staff"] == staff);
        own.filter(|e| {
            let signs = e["signs"].as_array().cloned().unwrap_or_default();
            signs.iter().any(|s| s == name)
        })
        .map(|e| e["slot"].as_u64().unwrap() as usize / Q)
        .collect()
    };
    let both = |text: &str| -> Vec<Value> {
        let all = (0..2).flat_map(|staff| (0..4).map(move |beat| (staff, beat * Q)));
        all.map(|(staff, slot)| at(staff, slot, text)).collect()
    };
    // Zwei Zeilen gewählt: Die Akkorde bekommen ihr Arpeggio, der Rest wird
    // gemeldet, und ein Schritt nimmt alles zurück.
    let steps = e.session.undo_len();
    let reply = ok(&mut e, spread(both("arpeggio")));
    assert_eq!(signs(&mut e, 1, "arpeggio"), [0, 1, 3]);
    assert_eq!(reply["selection"]["skipped"], 5);
    assert_eq!(reply["selection"]["of"], 8);
    let why = reply["selection"]["why"].as_str().unwrap();
    assert_eq!(why, "Ein Arpeggio braucht einen Akkord.");
    assert_eq!(e.session.undo_len(), steps + 1);
    ok(&mut e, json!({"op":"undo"}));
    assert!(signs(&mut e, 1, "arpeggio").is_empty());
    // Hat es einer schon, bekommen es die anderen dazu. Danach geht es weg.
    ok(&mut e, at(1, Q, "arpeggio"));
    ok(&mut e, spread(both("arpeggio")));
    assert_eq!(signs(&mut e, 1, "arpeggio"), [0, 1, 3]);
    ok(&mut e, spread(both("arpeggio")));
    assert!(signs(&mut e, 1, "arpeggio").is_empty());
    // Passt es nirgends, bleibt alles stehen, mit Begründung.
    let steps = e.session.undo_len();
    let list: Vec<_> = (0..4).map(|b| at(0, b * Q, "arpeggio")).collect();
    let reply = e.request(spread(list).to_string().as_bytes());
    assert_eq!(reply["error"], "Ein Arpeggio braucht einen Akkord.");
    assert_eq!(e.session.undo_len(), steps);

    // Dynamik steht je Instrument und Stelle einmal.
    ok(
        &mut e,
        spread(vec![at(1, 0, "mf"), at(2, 0, "mf"), at(0, 0, "mf")]),
    );
    assert_eq!(found(&mut e, "dynamic").len(), 2);
    // Eine Gabel, ein Pedal und ein Bogen spannen sich über die Auswahl.
    let row = |staff: usize, text: &str| -> Vec<Value> {
        (0..4).map(|b| at(staff, b * Q, text)).collect()
    };
    ok(&mut e, spread(row(0, "cresc")));
    let wedges = found(&mut e, "hairpin");
    assert_eq!(wedges.len(), 1, "{wedges:?}");
    assert_eq!(wedges[0]["slot"], 0);
    assert!(wedges[0]["end"].as_u64().unwrap() as usize >= 3 * Q);
    ok(&mut e, spread(row(0, "bogen")));
    assert_eq!(found(&mut e, "slur").len(), 1);
    // Ein Tempo steht nur einmal.
    ok(&mut e, spread(both("allegro")));
    assert_eq!(found(&mut e, "tempo").len(), 1);

    // Haltebögen, Vorzeichen und Teilungen gehen ebenso.
    let ties =
        (0..4).map(|b| json!({"op":"tie","staff":1,"voice":0,"slot":b * Q,"length":-2,"dotted":0}));
    ok(&mut e, spread(ties.collect()));
    let tied = |e: &mut Editor| {
        let all = state(e)["events"].as_array().unwrap().clone();
        let own = all.iter().filter(|e| e["staff"] == 1 && e["tied"] == true);
        own.count()
    };
    assert_eq!(tied(&mut e), 3);
    let raise = (0..4).map(
        |b| json!({"op":"move","staff":0,"voice":0,"slot":b * Q,"pitch":b,"delta":0,"alter":1}),
    );
    ok(&mut e, spread(raise.collect()));
    let all = state(&mut e)["events"].as_array().unwrap().clone();
    let own = all.iter().filter(|e| e["staff"] == 0);
    assert!(own.clone().count() >= 4);
    assert!(own.take(4).all(|e| e["alterations"] == json!([1])));
}
/// ⌘D schreibt Noten ohne alles Geschriebene, ⇧⌘D wirklich alles.
#[test]
fn duplicating_leaves_words_behind_unless_all_is_wanted() {
    const BAR: usize = 4 * Q;
    let mut e = new(2, "4/4", &["flute"]);
    for beat in 0..4 {
        put(&mut e, 0, beat * Q, beat as i64, -2);
        put(&mut e, 0, BAR + beat * Q, 4, -2);
    }
    for text in ["p", "staccato", "tempo 90"] {
        say(&mut e, 0, text);
    }
    let fork = json!({"op":"expression","staff":0,"slot":Q,"end":3*Q,"text":"p < f"});
    ok(&mut e, fork);
    for (kind, text) in [
        ("text", "INTRO"),
        ("score", "Alle"),
        ("expression", "dolce"),
    ] {
        write(&mut e, kind, 0, text);
    }
    write(&mut e, "chord", 0, "Dm7");
    write(&mut e, "mark", 0, "");
    let sung = json!({"op":"lyrics","staff":0,"voice":0,"slot":0,"verse":1,"text":"la"});
    ok(&mut e, sung);
    // Im Ziel steht schon ein eigenes Wort.
    write(&mut e, "text", BAR + 2 * Q, "bleibt");
    let count = |e: &mut Editor| -> std::collections::BTreeMap<String, usize> {
        let mut all = std::collections::BTreeMap::new();
        for mark in state(e)["marks"].as_array().unwrap() {
            if mark["slot"].as_u64().is_some_and(|s| s >= BAR as u64) {
                let kind = mark["kind"].as_str().unwrap().to_owned();
                *all.entry(kind).or_default() += 1;
            }
        }
        all
    };
    let signs = |e: &mut Editor| {
        let all = state(e)["events"].as_array().unwrap().clone();
        let own = all.into_iter().find(|e| e["slot"] == BAR).unwrap();
        own["signs"].as_array().unwrap().len()
    };
    let double = |skip: &[&str], whole: bool| json!({"op":"block","action":"double","staff":0,"to":0,"slot":0,"end":BAR,"skip":skip,"whole":whole});
    let before = count(&mut e);
    ok(&mut e, double(&["words"], false));
    let plain = count(&mut e);
    println!("{before:?}\n{plain:?}");
    // Nur das Akkordsymbol kommt dazu, das eigene Wort bleibt.
    let gained: Vec<_> = plain
        .iter()
        .filter(|k| before.get(k.0) != Some(k.1))
        .map(|k| k.0.as_str())
        .collect();
    assert_eq!(gained, ["chord"]);
    assert_eq!(signs(&mut e), 1);
    ok(&mut e, json!({"op":"undo"}));
    let undo = e.session.undo_len();
    ok(&mut e, double(&[], true));
    assert_eq!(e.session.undo_len(), undo + 1);
    let all = |e: &mut Editor, from: usize| -> Vec<String> {
        let state = state(e);
        let own = state["marks"].as_array().unwrap().iter();
        let own = own.filter(|m| {
            let slot = m["slot"].as_u64().unwrap() as usize;
            (from..from + BAR).contains(&slot)
        });
        let mut own: Vec<_> = own.map(|m| m["kind"].to_string()).collect();
        own.sort();
        own
    };
    let (first, second) = (all(&mut e, 0), all(&mut e, BAR));
    println!("{first:?}");
    assert!(first.len() >= 8);
    assert_eq!(first, second);
    assert_eq!(signs(&mut e), 1);
}
#[test]
fn one_copied_voice_fits_into_another() {
    let mut e = new(4, "4/4", &["piano"]);
    put(&mut e, 0, 0, 0, -2);
    put(&mut e, 0, Q, 2, -2);
    say(&mut e, 0, "f");
    let copy = json!({"op":"block","action":"copy","staff":0,"to":0,"slot":0,"end":2*Q,"skip":["voice2","voice3","voice4"]});
    ok(&mut e, copy);
    ok(
        &mut e,
        json!({"op":"block","action":"paste","staff":0,"slot":0,"voice":1}),
    );
    let events = state(&mut e)["events"].clone();
    let count = |v: u64| {
        events
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["voice"] == v)
            .count()
    };
    assert_eq!((count(0), count(1)), (2, 2));
    // Eine einzelne Stimme lässt sich auch gedehnt einsetzen.
    ok(&mut e, json!({"op":"paste","staff":1,"slot":4*Q,"scale":1}));
    let long = self::events(&mut e, 1);
    assert_eq!(long.iter().map(|n| n.1).collect::<Vec<_>>(), [2 * Q, 2 * Q]);
    ok(&mut e, json!({"op":"undo"}));
    // Danach passt sie weiterhin in die erste.
    ok(
        &mut e,
        json!({"op":"block","action":"paste","staff":1,"slot":0,"voice":0}),
    );
    let events = state(&mut e)["events"].clone();
    let below = events
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["staff"] == 1);
    assert_eq!(below.count(), 2);
}
#[test]
fn ms172_bar_repeats_sound_like_their_models() {
    const BAR: usize = 4 * Q;
    let mut e = new(16, "4/4", &["flute", "violoncello"]);
    for beat in 0..16 {
        put(&mut e, 0, beat * Q, (beat % 7) as i64, -2);
    }
    put(&mut e, 1, 0, -7, 0);
    say(&mut e, 0, "staccato");
    let again = |e: &mut Editor, bar: usize, bars: usize| {
        ok(
            e,
            json!({"op":"again","staff":0,"slot":bar*BAR,"bars":bars}),
        )
    };
    // Vier Takte, danach zwei und einer, jeweils auf das Vorige bezogen.
    again(&mut e, 4, 4);
    again(&mut e, 8, 2);
    again(&mut e, 10, 1);
    let models = [(0, 4, 4), (6, 8, 2), (9, 10, 1)];
    for (from, to, bars) in models {
        let model = sounding(&e, from * BAR, (from + bars) * BAR);
        assert_eq!(model.len(), 4 * bars);
        assert_eq!(sounding(&e, to * BAR, (to + bars) * BAR), model, "{bars}");
    }
    assert!(sounding(&e, 11 * BAR, 16 * BAR).is_empty());
    let whole = repeats::resolve(e.session.document()).unwrap();
    let line = Timeline::play(&whole.scores[0], 0, 1., Default::default()).unwrap();
    assert_eq!(line.notes.iter().filter(|n| n.channel != 0).count(), 1);
    // Auf der Seite bleiben die Takte leer und tragen ihr Zeichen.
    let written = state(&mut e);
    let signs = |state: &Value| -> Vec<(u64, String)> {
        let marks = state["marks"].as_array().unwrap().iter();
        let marks = marks.filter(|m| m["kind"] == "again");
        let mut all: Vec<_> = marks
            .map(|m| {
                (
                    m["slot"].as_u64().unwrap() / BAR as u64,
                    m["value"].as_str().unwrap().to_owned(),
                )
            })
            .collect();
        all.sort();
        all
    };
    let expected = vec![(4, "4".into()), (8, "2".into()), (10, "1".into())];
    assert_eq!(signs(&written), expected);
    assert_eq!(events(&mut e, 0).len(), 16);
    let mut back = reopened(&mut e);
    assert_eq!(signs(&state(&mut back)), expected);
    // MusicXML nennt Beginn, Länge und Ende.
    let path = std::env::temp_dir().join(format!("{}.musicxml", id().unwrap()));
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches("<measure-repeat type=\"start\"").count(), 3);
    assert_eq!(text.matches("<measure-repeat type=\"stop\"/>").count(), 1);
    let mut read = Editor::new().unwrap();
    ok(&mut read, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(signs(&state(&mut read)), expected);
    assert_eq!(
        sounding(&read, 4 * BAR, 11 * BAR),
        sounding(&e, 4 * BAR, 11 * BAR)
    );
    // Eigene Noten gehen vor, Zurücknehmen bringt das Zeichen wieder.
    put(&mut e, 0, 10 * BAR, 3, 0);
    assert_eq!(signs(&state(&mut e)).len(), 2);
    assert_eq!(sounding(&e, 10 * BAR, 11 * BAR).len(), 1);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(signs(&state(&mut e)), expected);
    ok(
        &mut e,
        json!({"op":"again","staff":0,"slot":4*BAR,"end":12*BAR,"bars":0}),
    );
    assert!(signs(&state(&mut e)).is_empty());
}
#[test]
fn a_bar_repeat_needs_an_equal_model() {
    const BAR: usize = 4 * Q;
    let mut e = new(8, "4/4", &["flute"]);
    put(&mut e, 0, 0, 3, 0);
    let refuse = |e: &mut Editor, bar: usize, bars: usize| {
        let wish = json!({"op":"again","staff":0,"slot":bar*BAR,"bars":bars});
        let reply = e.request(wish.to_string().as_bytes());
        reply["error"].as_str().expect("refused").to_owned()
    };
    refuse(&mut e, 0, 1);
    refuse(&mut e, 1, 2);
    refuse(&mut e, 6, 4);
    refuse(&mut e, 2, 3);
    assert!(state(&mut e)["marks"].as_array().unwrap().is_empty());
    // Eine Strecke bekommt je Takt ein Zeichen und ersetzt Vorhandenes.
    put(&mut e, 0, 2 * BAR, 5, 0);
    ok(
        &mut e,
        json!({"op":"again","staff":0,"slot":BAR,"end":5*BAR,"bars":1}),
    );
    assert_eq!(state(&mut e)["marks"].as_array().unwrap().len(), 4);
    assert_eq!(events(&mut e, 0).len(), 1);
    assert_eq!(sounding(&e, 0, 8 * BAR).len(), 5);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(events(&mut e, 0).len(), 2);
    // Hinter einem Taktartwechsel passt das Vorbild nicht.
    ok(
        &mut e,
        json!({"op":"meter","first":4,"last":7,"text":"3/4"}),
    );
    refuse(&mut e, 4, 1);
}

/// Über MusicXML in ein neues Stück und zurück als Text.
fn exchanged(e: &mut Editor) -> (Editor, String) {
    let path = std::env::temp_dir().join(format!("{}.musicxml", id().unwrap()));
    ok(e, json!({"op":"musicxml","path":path}));
    let text = std::fs::read_to_string(&path).unwrap();
    let mut read = Editor::new().unwrap();
    let reply = ok(&mut read, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(reply["report"].as_array().map_or(0, Vec::len), 0, "{reply}");
    (read, text)
}
#[test]
fn ms350_breve_and_longa_last_two_and_four_wholes() {
    const W: usize = TickGrid::WHOLE;
    let mut e = new(4, "16/4", &["flute"]);
    put(&mut e, 0, 0, 3, 2);
    put(&mut e, 0, 4 * W, 3, 1);
    put(&mut e, 0, 6 * W, 4, 0);
    let own = events(&mut e, 0);
    let spans: Vec<_> = own.iter().map(|e| (e.0, e.1)).collect();
    assert_eq!(spans, [(0, 4 * W), (4 * W, 2 * W), (6 * W, W)]);
    let whole = 2 * u64::from(RATE);
    let notes = heard(&e);
    let starts: Vec<_> = notes.iter().map(|n| n.start).collect();
    assert_eq!(starts, [0, 4 * whole, 6 * whole]);
    assert!(notes[0].end > 3 * whole && notes[0].end <= 4 * whole);
    // Danach folgt im selben Takt eine ganze Pause, der leere Takt behält seine.
    let (mut read, text) = exchanged(&mut e);
    assert!(text.contains("<type>long</type>") && text.contains("<type>breve</type>"));
    assert_eq!(events(&mut read, 0), own);
    let mut back = reopened(&mut e);
    assert_eq!(events(&mut back, 0), own);
    // Mehr als der Takt fasst, geht nicht hinein.
    let long = json!({"op":"insert","staff":0,"slot":9*W,"pitch":1,"length":3});
    assert!(e.request(long.to_string().as_bytes())["error"].is_string());
}
#[test]
fn ms168_a_jump_without_its_target_is_named_and_stops_playback() {
    const BAR: usize = 4 * Q;
    let mut e = new(8, "4/4", &["flute"]);
    for bar in 0..8 {
        put(&mut e, 0, bar * BAR, bar as i64 - 2, 0);
    }
    let form = |e: &mut Editor, kind: &str, bar: usize, name: &str| {
        ok(
            e,
            json!({"op":"form","kind":kind,"first":bar,"last":bar,"name":name}),
        )
    };
    form(&mut e, "goto", 3, "Schluss & Ende");
    form(&mut e, "place", 6, "Schluss & Ende");
    assert!(state(&mut e)["form"].is_null());
    let bars = |e: &Editor| -> Vec<u64> {
        let all = heard(e);
        let first = all.iter().map(|n| n.midi).min().unwrap();
        let scale = [0, 2, 3, 5, 7, 8, 10, 12];
        all.iter()
            .map(|n| scale.iter().position(|s| *s == n.midi - first).unwrap() as u64)
            .collect()
    };
    assert_eq!(bars(&e), [0, 1, 2, 3, 6, 7]);
    let (mut read, _) = exchanged(&mut e);
    assert_eq!(bars(&read), [0, 1, 2, 3, 6, 7]);
    assert!(
        state(&mut read)["marks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["kind"] != "text")
    );
    // Rückwärts gilt der Sprung einmal, danach geht es weiter.
    form(&mut e, "place", 1, "Refrain");
    form(&mut e, "goto", 7, "Refrain");
    assert_eq!(bars(&e), [0, 1, 2, 3, 6, 7, 1, 2, 3, 4, 5, 6, 7]);
    // Ohne Ziel nennt die Diagnose Takt und Namen, die Wiedergabe endet.
    form(&mut e, "place", 6, "Schluss & Ende");
    let found = state(&mut e)["form"].clone();
    assert_eq!(found["bar"], 3);
    assert!(
        found["text"].as_str().unwrap().contains("Schluss & Ende"),
        "{found}"
    );
    let score = &e.session.document().scores[0];
    assert!(Timeline::play(score, 0, 1., Default::default()).is_err());
    // Ein neues Ziel gleichen Namens schließt den offenen Sprung.
    form(&mut e, "place", 5, "Schluss & Ende");
    assert!(state(&mut e)["form"].is_null());
    let twice = json!({"op":"form","kind":"place","first":2,"last":2,"name":"Refrain"});
    assert!(e.request(twice.to_string().as_bytes())["error"].is_string());
}
#[test]
fn ms169_only_the_entered_ending_continues_the_tie() {
    const BAR: usize = 4 * Q;
    let mut e = new(5, "4/4", &["flute"]);
    for (bar, pitch) in [(0, 1), (1, 3), (2, 3), (3, 3), (4, 5)] {
        put(&mut e, 0, bar * BAR, pitch, 0);
    }
    ok(
        &mut e,
        json!({"op":"form","kind":"volta","first":2,"last":2,"numbers":[1]}),
    );
    ok(
        &mut e,
        json!({"op":"form","kind":"volta","first":3,"last":3,"numbers":[2]}),
    );
    let bar = 2 * u64::from(RATE);
    let tones = |e: &Editor| -> Vec<(u64, u64)> {
        heard(e)
            .iter()
            .map(|n| (n.start / bar, (n.end - n.start).div_ceil(bar)))
            .collect()
    };
    let apart = (0..7).map(|k| (k, 1)).collect::<Vec<_>>();
    assert_eq!(tones(&e), apart);
    let tie = json!({"op":"tie","staff":0,"slot":BAR,"length":0});
    ok(&mut e, tie.clone());
    // Stammteil und erste Klammer, dann Stammteil und zweite Klammer.
    let joined = [(0, 1), (1, 2), (3, 1), (4, 2), (6, 1)];
    assert_eq!(tones(&e), joined);
    let (read, text) = exchanged(&mut e);
    assert_eq!(text.matches("<tie type=\"stop\"/>").count(), 2);
    assert_eq!(tones(&read), joined);
    assert_eq!(tones(&reopened(&mut e)), joined);
    // Ohne erste Klammer mit gleichem Ton bleibt nur der Bogen in die zweite.
    ok(&mut e, tie);
    assert_eq!(tones(&e), apart);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(tones(&e), joined);
}
/// Alle Zeilen der gezeigten Ansicht mit ihren Tonhöhen.
fn shown(state: &Value) -> Vec<(u64, u64, Vec<i64>)> {
    let all = state["events"].as_array().unwrap().iter();
    all.filter(|e| e["pitches"] != json!([]))
        .map(|e| {
            let pitches = e["pitches"].as_array().unwrap().iter();
            (
                e["staff"].as_u64().unwrap(),
                e["slot"].as_u64().unwrap(),
                pitches.map(|p| p.as_i64().unwrap()).collect(),
            )
        })
        .collect()
}
#[test]
fn ms077_two_chosen_instruments_share_one_part() {
    let mut e = new(4, "4/4", &["flute", "bb-clarinet", "oboe", "violoncello"]);
    for (staff, pitch) in [(0, 7), (1, 4), (2, 5), (3, -7)] {
        put(&mut e, staff, 0, pitch, -2);
    }
    let sound = heard(&e);
    let wish = json!({"op":"lens","part":{"parts":[2,0]},"written":true});
    let state = ok(&mut e, wish.clone());
    let frame = &state["frame"];
    assert_eq!(frame["part"], json!({"parts":[0,2]}));
    assert_eq!(frame["title"], "Flöte, Oboe");
    assert_eq!(frame["staves"].as_array().unwrap().len(), 2);
    assert_eq!(shown(&state), [(0, 0, vec![7]), (1, 0, vec![5])]);
    // Die zweite gezeigte Zeile ist die dritte der Partitur.
    put(&mut e, 1, Q, 6, -2);
    // Eine Auswahl über beide Zeilen träfe die verdeckte Klarinette mit.
    let cut = json!({"op":"block","action":"clear","staff":0,"to":1,"slot":0,"end":4 * Q});
    let reply = e.request(cut.to_string().as_bytes());
    assert!(reply["error"].as_str().unwrap().contains("ausgeblendete"));
    // Eine Zeile, die nicht gezeigt wird, gibt es hier nicht.
    let far = json!({"op":"insert","staff":2,"slot":0,"pitch":0,"length":-2});
    assert!(e.request(far.to_string().as_bytes())["error"].is_string());
    // Papier und Größe gehören nur diesem Auszug.
    ok(&mut e, json!({"op":"paging","size":80}));
    let page = |state: &Value| state["frame"]["page"]["size"].clone();
    let all = ok(&mut e, json!({"op":"lens","part":null}));
    assert_eq!(page(&all), 100);
    assert_eq!(shown(&all).len(), 5);
    assert!(shown(&all).contains(&(2, Q as u64, vec![6])));
    let alone = ok(&mut e, json!({"op":"lens","part":0,"written":true}));
    assert_eq!(page(&alone), 100);
    let mut e = reopened(&mut e);
    let state = ok(&mut e, wish);
    assert_eq!((page(&state), shown(&state).len()), (json!(80), 3));
    assert_eq!(heard(&e).len(), sound.len() + 1);
}
#[test]
fn ms078_one_voice_of_a_staff_stands_alone() {
    let mut e = new(4, "4/4", &["piano", "flute"]);
    let voice = |e: &mut Editor, voice: usize, slot: usize, pitch: i64| {
        let own =
            json!({"op":"insert","staff":0,"voice":voice,"slot":slot,"pitch":pitch,"length":-2});
        ok(e, own);
    };
    for i in 0..4 {
        voice(&mut e, 0, i * Q, 9 + i as i64);
        voice(&mut e, 1, i * Q, 2 - i as i64);
    }
    for (own, text) in [(0, "so-pran"), (1, "al-to")] {
        ok(
            &mut e,
            json!({"op":"lyrics","staff":0,"voice":own,"slot":0,"text":text}),
        );
    }
    let tones = |e: &Editor| -> Vec<_> { heard(e).iter().map(|n| (n.start, n.midi)).collect() };
    let sound = tones(&e);
    let wish = json!({"op":"lens","part":{"parts":[0],"voice":2}});
    let state = ok(&mut e, wish.clone());
    let altos: Vec<_> = (0..4)
        .map(|i| (0, i * Q as u64, vec![2 - i as i64]))
        .collect();
    assert_eq!(shown(&state), altos);
    assert_eq!(state["frame"]["label"], "Klavier, Stimme 2");
    let marks = state["marks"].as_array().unwrap().iter();
    let sung: Vec<_> = marks
        .filter(|m| m["kind"] == "lyric")
        .map(|m| m["value"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(sung, ["al", "to"]);
    // Eine Änderung trifft den Alt, auch wenn das Fenster Stimme 1 nennt.
    ok(
        &mut e,
        json!({"op":"move","staff":0,"voice":0,"slot":0,"pitch":2,"delta":1}),
    );
    let all = ok(&mut e, json!({"op":"lens","part":null}));
    let first: Vec<_> = shown(&all).into_iter().filter(|n| n.1 == 0).collect();
    assert_eq!(first, [(0, 0, vec![9]), (0, 0, vec![3])]);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(tones(&e), sound);
    // Mehrere Instrumente zeigen immer alle Stimmen.
    let wrong = json!({"op":"lens","part":{"parts":[0,1],"voice":2}});
    assert!(e.request(wrong.to_string().as_bytes())["error"].is_string());
}
#[test]
fn ms079_part_and_score_are_one_piece() {
    let mut e = new(4, "4/4", &["flute", "bb-clarinet"]);
    for (slot, pitch) in [(0, 4), (Q, 5)] {
        put(&mut e, 1, slot, pitch, -2);
    }
    let part = json!({"op":"lens","part":1,"written":true});
    ok(&mut e, part.clone());
    ok(
        &mut e,
        json!({"op":"move","staff":0,"slot":0,"pitch":5,"delta":1}),
    );
    let all = ok(&mut e, json!({"op":"lens","part":null}));
    assert_eq!(shown(&all), [(1, 0, vec![5]), (1, Q as u64, vec![5])]);
    ok(&mut e, json!({"op":"erase","staff":1,"slot":Q,"pitch":5}));
    let own = ok(&mut e, part);
    assert_eq!(shown(&own), [(0, 0, vec![6])]);
}
/// Länge, Taktart und Zahl jedes Takts.
fn lengths(state: &Value) -> Vec<(u64, u64, u64)> {
    let bars = state["bars"].as_array().unwrap().iter();
    let own = |b: &Value, key: &str| b[key].as_u64().unwrap();
    bars.map(|b| (own(b, "ticks"), own(b, "numerator"), own(b, "number")))
        .collect()
}
#[test]
fn ms087_a_split_bar_joins_again() {
    let mut e = new(3, "4/4", &["piano", "flute"]);
    for i in 0..12 {
        put(&mut e, 0, i * Q, i as i64 % 7, -2);
    }
    put(&mut e, 2, 4 * Q, 7, -2);
    say(&mut e, 6 * Q, "f");
    let (before, sound) = (state(&mut e), heard(&e).len());
    let document = e.session.document().scores[0].clone();
    let (whole, q) = (4 * Q as u64, Q as u64);
    let split = ok(&mut e, json!({"op":"splitbar","slot":5 * Q}));
    assert_eq!(
        lengths(&split),
        [(whole, 4, 1), (q, 4, 2), (3 * q, 4, 0), (whole, 4, 3)]
    );
    // Jeder Einsatz bleibt, wo er war, auch nach dem Speichern.
    assert_eq!(split["events"], before["events"]);
    assert_eq!(heard(&e).len(), sound);
    let mut again = reopened(&mut e);
    assert_eq!(lengths(&state(&mut again)), lengths(&split));
    let (mut again, _) = exchanged(&mut e);
    assert_eq!(lengths(&state(&mut again)), lengths(&split));
    let joined = ok(&mut e, json!({"op":"joinbars","bar":1}));
    assert_eq!(joined["events"], before["events"]);
    let own = &e.session.document().scores[0];
    assert_eq!(own.measures, document.measures);
    assert!(own.staves().eq(document.staves()));
    assert_eq!(own.marks, document.marks);
    // Teilen und Verbinden sind je ein Schritt.
    ok(&mut e, json!({"op":"undo"}));
    let undone = ok(&mut e, json!({"op":"undo"}));
    assert_eq!(lengths(&undone), lengths(&before));
    // Ein klingender Ton wird nicht zerschnitten.
    let half = json!({"op":"splitbar","slot":E});
    assert!(e.request(half.to_string().as_bytes())["error"].is_string());
}
#[test]
fn ms088_a_shortened_bar_keeps_its_meter() {
    let mut e = new(3, "3/4", &["piano"]);
    for i in 0..9 {
        put(&mut e, 0, i * Q, 0, -2);
    }
    let short = json!({"op":"lasting","bar":1,"text":"2/4"});
    // Erst muss der letzte Ton weichen.
    assert!(e.request(short.to_string().as_bytes())["error"].is_string());
    ok(
        &mut e,
        json!({"op":"erase","staff":0,"slot":5 * Q,"pitch":0}),
    );
    let state = ok(&mut e, short);
    let (q, own) = (Q as u64, lengths(&state));
    assert_eq!(own, [(3 * q, 3, 1), (2 * q, 3, 2), (3 * q, 3, 3)]);
    assert!(e.session.document().scores[0].measures[1].is_compensation());
    let notes = heard(&e);
    assert_eq!(notes.len(), 8);
    // Der nächste Takt beginnt zwei Viertel später, also nach 2,5 Sekunden.
    assert_eq!(notes[5].start, 5 * u64::from(RATE) / 2);
    let (again, text) = exchanged(&mut e);
    assert_eq!(text.matches("<beats>").count(), 1);
    assert_eq!(heard(&again)[5].start, notes[5].start);
    let state = ok(&mut e, json!({"op":"lasting","bar":1,"text":""}));
    assert_eq!(lengths(&state)[1], (3 * q, 3, 2));
}
#[test]
fn ms281_an_open_folder_holds_the_same_piece() {
    let mut e = new(20, "4/4", &["flute", "piano"]);
    put(&mut e, 0, 0, 7, -2);
    put(&mut e, 2, 70 * Q, -7, -1);
    say(&mut e, 0, "tempo 96");
    let folder = std::env::temp_dir().join(id().unwrap().to_string());
    ok(&mut e, json!({"op":"folder","path":folder}));
    assert!(std::fs::read_dir(&folder).unwrap().count() > 1);
    // Ein vorhandener Ordner wird nie überschrieben.
    let twice = json!({"op":"folder","path":folder});
    assert!(e.request(twice.to_string().as_bytes())["error"].is_string());
    let mut open = Editor::new().unwrap();
    let state = ok(&mut open, json!({"op":"import","path":folder}));
    assert_eq!(state["selection"]["report"], json!([]));
    std::fs::remove_dir_all(folder).unwrap();
    let packed = reopened(&mut e);
    assert_eq!(open.session.document(), packed.session.document());
}

#[test]
fn ms336_names_follow_the_chosen_language() {
    let mut e = new(1, "4/4", &["piano"]);
    // B3, H3 und C4 in deutscher Benennung.
    for (at, pitch, alter) in [(0, -1, -1), (1, -1, 0), (2, 0, 0)] {
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":at * Q,"pitch":pitch,"length":-2,"alter":alter}),
        );
    }
    let names = |e: &mut Editor| -> Vec<String> {
        (0..3)
            .map(|at| {
                let plan = ok(e, json!({"op":"transpose","staff":0,"slot":at * Q,"last":at * Q,
                    "mode":"interval","number":8,"quality":"perfect","down":false,"spelling":"","preview":true}));
                plan["examples"][0]["before"].as_str().unwrap().to_owned()
            })
            .collect()
    };
    assert_eq!(names(&mut e), ["B3", "H3", "C4"]);
    ok(&mut e, json!({"op":"prefer","english":true,"delay":500}));
    assert_eq!(names(&mut e), ["B♭3", "B3", "C4"]);
    ok(&mut e, json!({"op":"prefer","english":false,"delay":500}));
    assert_eq!(names(&mut e), ["B3", "H3", "C4"]);
}

/// Beginn, Ende und Tonhöhe alles Klingenden.
fn rings(e: &Editor) -> Vec<(u64, u64, u8)> {
    let all = heard(e).into_iter();
    all.map(|n| (n.start, n.end, n.midi)).collect()
}
/// Vollständiges Bild jedes Takts, unabhängig vom Stand der Übertragung.
fn drawn(e: &Editor) -> Vec<Value> {
    let mut fresh = Editor::new().unwrap();
    fresh.session = DocumentSession::new(e.session.document().clone()).unwrap();
    state(&mut fresh)["plans"].as_array().unwrap().clone()
}
/// Balken eines Takts als Anfang, Höhe, Ende und Höhe.
fn beams_in(plan: &Value) -> Vec<[f64; 4]> {
    let lines = plan["lines"].as_array().unwrap().iter();
    let thick = lines.filter(|l| l[4] == 0.5);
    thick
        .map(|l| [0, 1, 2, 3].map(|i| l[i].as_f64().unwrap()))
        .collect()
}
fn look(e: &mut Editor, slot: usize, last: usize, more: &Value) {
    let mut command = json!({"op":"look","staff":0,"slot":slot,"last":last});
    for (key, value) in more.as_object().unwrap() {
        command[key] = value.clone();
    }
    ok(e, command);
}

#[test]
fn ms101_a_beam_crosses_the_barline() {
    let mut e = new(2, "4/4", &["flute"]);
    for (i, pitch) in [(6, 4), (7, 5), (8, 6), (9, 5)] {
        put(&mut e, 0, i * E, pitch, -3);
    }
    let (sound, before) = (rings(&e), drawn(&e));
    assert_eq!(beams_in(&before[0]).len(), 1);
    assert_eq!(beams_in(&before[1]).len(), 1);
    look(
        &mut e,
        8 * E,
        8 * E,
        &json!({"action":"beam","beam":"join"}),
    );
    let after = drawn(&e);
    // Ein einziger Balken im ersten Takt, er reicht über den Taktstrich.
    let long = beams_in(&after[0]);
    assert_eq!(long.len(), 1);
    assert!(long[0][2] > beams_in(&before[0])[0][2] + 3.);
    assert!(beams_in(&after[1]).is_empty());
    // Köpfe und Hälse der zweiten Hälfte bleiben in ihrem Takt.
    let count = |p: &Value, key: &str| p[key].as_array().unwrap().len();
    assert_eq!(count(&after[1], "glyphs"), count(&before[1], "glyphs"));
    let stems = |p: &Value| {
        let lines = p["lines"].as_array().unwrap().iter();
        lines.filter(|l| l[4].as_f64().unwrap() < 0.13).count()
    };
    assert_eq!(stems(&after[1]), 2);
    // Die Taktgrenze bleibt, alles klingt wie zuvor.
    assert_eq!(rings(&e), sound);
    assert_eq!(state(&mut e)["bars"].as_array().unwrap().len(), 2);
    assert_eq!(drawn(&reopened(&mut e)), after);
    // Im laufenden Editor steht dasselbe wie in einem frischen Bild.
    assert_eq!(state(&mut e)["plans"], json!(after));
    look(
        &mut e,
        8 * E,
        8 * E,
        &json!({"action":"beam","beam":"auto"}),
    );
    assert_eq!(drawn(&e), before);
}

#[test]
fn ms102_slope_and_fan_change_only_the_look() {
    let mut e = new(1, "4/4", &["flute"]);
    for i in 0..4 {
        put(&mut e, 0, i * E / 2, 3 + i as i64, -4);
    }
    let (sound, lengths) = (rings(&e), events(&mut e, 0));
    let rise = |e: &Editor| {
        let beam = beams_in(&drawn(e)[0])[0];
        beam[1] - beam[3]
    };
    let usual = rise(&e);
    // Die mittlere Note genügt, gemeint ist der ganze Balken.
    look(&mut e, E, E, &json!({"action":"tilt","tilt":-4}));
    assert!((rise(&e) + 2.).abs() < 0.1, "{}", rise(&e));
    look(&mut e, 0, 0, &json!({"action":"tilt","tilt":null}));
    assert!((rise(&e) - usual).abs() < 1e-6);
    look(&mut e, E, E, &json!({"action":"fan","fan":"spread"}));
    let gaps = |e: &Editor| {
        let all = beams_in(&drawn(e)[0]);
        assert_eq!(all.len(), 3);
        let ends = |i: usize| {
            let own: Vec<_> = all.iter().map(|b| b[i]).collect();
            own.iter().copied().fold(f64::MIN, f64::max)
                - own.iter().copied().fold(f64::MAX, f64::min)
        };
        (ends(1), ends(3))
    };
    let (left, right) = gaps(&e);
    assert!(left < 0.01 && (right - 1.5).abs() < 0.01);
    look(&mut e, 0, 0, &json!({"action":"fan","fan":"close"}));
    let (left, right) = gaps(&e);
    assert!(right < 0.01 && (left - 1.5).abs() < 0.01);
    assert_eq!(rings(&e), sound);
    assert_eq!(events(&mut e, 0), lengths);
    assert_eq!(drawn(&reopened(&mut e)), drawn(&e));
}

#[test]
fn ms103_a_value_shows_the_beats_of_its_meter() {
    // Anschläge mit ihrer notierten Gesamtdauer. Die kleine Lücke vor dem
    // Folgeton richtet sich nach dem letzten Teilwert und zählt hier nicht.
    fn strikes(e: &mut Editor) -> (usize, usize, Vec<(u64, u8)>) {
        let written = events(e, 0);
        let end = written.iter().map(|e| e.0 + e.1).max().unwrap();
        let all = rings(e).into_iter().map(|n| (n.0, n.2)).collect();
        (written.iter().map(|e| e.1).sum(), end, all)
    }
    let mut e = new(1, "6/8", &["flute"]);
    put(&mut e, 0, 0, 2, -2);
    // Eine Viertel über die Mitte des Takts.
    put(&mut e, 0, 2 * E, 4, -2);
    let sound = strikes(&mut e);
    let regroup = |e: &mut Editor, slot: usize, last: usize| {
        ok(
            e,
            json!({"op":"phrase","staff":0,"slot":slot,"last":last,"action":"regroup"}),
        );
    };
    regroup(&mut e, 2 * E, 2 * E);
    assert_eq!(
        events(&mut e, 0),
        [
            (0, 2 * E, vec![2]),
            (2 * E, E, vec![4]),
            (3 * E, E, vec![4])
        ]
    );
    assert_eq!(strikes(&mut e), sound);
    // Erneutes Ausführen ändert nichts mehr.
    let once = events(&mut e, 0);
    regroup(&mut e, 0, 5 * E);
    assert_eq!(events(&mut e, 0), once);
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, json!({"op":"undo"}));
    // Im Viervierteltakt bleibt die dritte Zählzeit sichtbar, eine
    // punktierte Viertel am Anfang bleibt ganz.
    let mut e = new(1, "4/4", &["flute"]);
    put(&mut e, 0, 0, 2, -2);
    put(&mut e, 0, Q, 4, -1);
    put(&mut e, 0, 3 * Q, 2, -2);
    let sound = strikes(&mut e);
    regroup(&mut e, 0, 3 * Q);
    let lengths: Vec<_> = events(&mut e, 0).iter().map(|e| e.1).collect();
    assert_eq!(lengths, [Q, Q, Q, Q]);
    assert_eq!(strikes(&mut e), sound);
}

#[test]
fn ms175_a_beam_connects_both_piano_staves() {
    let mut e = new(1, "4/4", &["piano"]);
    for (i, pitch) in [(0, 7), (1, -7), (2, -5), (3, 7)] {
        put(&mut e, 0, i * E, pitch, -3);
        if i == 1 {
            look(&mut e, E, E, &json!({"action":"beam","beam":"join"}));
        }
    }
    look(
        &mut e,
        2 * E,
        2 * E,
        &json!({"action":"beam","beam":"join"}),
    );
    let (sound, times) = (rings(&e), events(&mut e, 0));
    look(&mut e, E, 2 * E, &json!({"action":"staff","to":1}));
    let plan = drawn(&e)[0].clone();
    let beams = beams_in(&plan);
    assert_eq!(beams.len(), 1);
    // Der Balken liegt zwischen den Köpfen beider Zeilen.
    let heads: Vec<f64> = plan["glyphs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g[0] == "\u{e0a4}")
        .map(|g| g[2].as_f64().unwrap())
        .collect();
    assert_eq!(heads.len(), 4);
    assert!(heads[0] < beams[0][1] && beams[0][1] < heads[1]);
    // C3 steht im Bassschlüssel im zweiten Zwischenraum.
    let state = state(&mut e);
    let lines = state["systems"][0][1].as_array().unwrap();
    let gap = (lines[1].as_f64().unwrap() - lines[0].as_f64().unwrap()) / (28. / 3.);
    assert!((heads[1] - gap - 0.5).abs() < 0.01, "{} {gap}", heads[1]);
    assert_eq!(rings(&e), sound);
    assert_eq!(events(&mut e, 0), times);
    assert_eq!(drawn(&reopened(&mut e)), drawn(&e));
    // Ohne Nachbarzeile gibt es eine klare Absage.
    let mut flute = new(1, "4/4", &["flute"]);
    put(&mut flute, 0, 0, 2, -3);
    let reply = flute.request(
        json!({"op":"look","staff":0,"slot":0,"last":0,"action":"staff","to":1})
            .to_string()
            .as_bytes(),
    );
    assert!(reply["error"].as_str().unwrap().contains("keine Zeile"));
}

#[test]
fn beams_set_by_hand_survive_musicxml() {
    let mut e = new(2, "4/4", &["piano"]);
    for (i, pitch) in [7, -7, -5, 7, 4, 5, 6, 7].into_iter().enumerate() {
        put(&mut e, 0, i * E, pitch, -3);
    }
    for i in 0..8 {
        put(&mut e, 0, 8 * E + i * E / 2, 4 + (i % 3) as i64, -4);
    }
    for (slot, beam) in [
        (E, "join"),
        (2 * E, "join"),
        (5 * E, "break"),
        (8 * E, "join"),
        (9 * E, "inner"),
        (11 * E, "alone"),
    ] {
        look(&mut e, slot, slot, &json!({"action":"beam","beam":beam}));
    }
    look(&mut e, E, 2 * E, &json!({"action":"staff","to":1}));
    look(
        &mut e,
        10 * E,
        10 * E,
        &json!({"action":"fan","fan":"spread"}),
    );
    let text = musicxml::export(e.session.document()).unwrap();
    assert!(text.contains("<beam number=\"1\" fan=\"accel\">begin</beam>"));
    let node = velin_format::xml::parse(&text).unwrap();
    let (again, report) = musicxml::import(&node).unwrap();
    assert_eq!(report, Vec::<String>::new());
    assert_eq!(drawn(&again), drawn(&e));
    assert_eq!(musicxml::export(again.session.document()).unwrap(), text);
    // Ohne jede Balkenangabe entscheidet wieder die Taktart.
    let plain: String = text
        .lines()
        .filter(|l| !l.contains("<beam"))
        .collect::<Vec<_>>()
        .join("\n");
    let node = velin_format::xml::parse(&plain).unwrap();
    let (mut free, _) = musicxml::import(&node).unwrap();
    let state = state(&mut free);
    let own = state["events"].as_array().unwrap().iter();
    assert!(
        own.filter_map(|e| e.get("look"))
            .all(|l| l["beam"] == "auto")
    );
}

/// Alle Zeichen der Ansicht dieser Art.
fn found(e: &mut Editor, kind: &str) -> Vec<Value> {
    let all = state(e)["marks"].as_array().unwrap().clone();
    all.into_iter().filter(|m| m["kind"] == kind).collect()
}
fn write(e: &mut Editor, kind: &str, slot: usize, text: &str) {
    ok(
        e,
        json!({"op":"text","kind":kind,"staff":0,"slot":slot,"text":text}),
    );
}
/// MS-158: Eine Linie über zwei Systeme trägt ihre Texte am richtigen Teil.
#[test]
fn ms158_lines_carry_their_texts_across_systems() {
    let mut e = new(12, "4/4", &["piano"]);
    paging(&mut e, json!({"bars":4}));
    for bar in 0..8 {
        put(&mut e, 0, bar * 4 * Q, 3, 0);
    }
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":28 * Q,"text":"linie gestrichelt rit. … a tempo"}),
    );
    let line = found(&mut e, "line").remove(0);
    let texts = |line: &Value| -> Vec<(u64, String)> {
        let runs = line["runs"].as_array().unwrap().iter();
        runs.map(|r| (r[5].as_u64().unwrap(), r[3].as_str().unwrap().to_owned()))
            .collect()
    };
    assert_eq!(
        texts(&line),
        [
            (0, "rit.".into()),
            (1, "(rit.)".into()),
            (1, "a tempo".into())
        ]
    );
    let rows: Vec<_> = line["dashed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d[0].as_u64().unwrap())
        .collect();
    assert_eq!(rows, [0, 1]);
    let id = line["id"].clone();
    for (style, key) in [
        ("solid", "strokes"),
        ("dotted", "strokes"),
        ("dashed", "dashed"),
    ] {
        ok(&mut e, json!({"op":"line","id":id,"style":style}));
        let line = found(&mut e, "line").remove(0);
        assert!(!line[key].as_array().unwrap().is_empty(), "{style}");
        assert_eq!(line["style"], style);
    }
    // Der Klang bleibt von der Linie unberührt.
    assert_eq!(rings(&e).len(), 8);
}
/// MS-159: Der Pfeil sitzt am letzten Abschnitt, auch nach dem Verlängern.
#[test]
fn ms159_arrow_and_bracket_follow_their_notes() {
    let mut e = new(12, "4/4", &["piano"]);
    paging(&mut e, json!({"bars":4}));
    for bar in 0..8 {
        put(&mut e, 0, bar * 4 * Q, 3, 0);
    }
    put(&mut e, 0, 0, 5, 0);
    say(&mut e, 0, "pfeil zum Steg");
    let line = found(&mut e, "line").remove(0);
    assert_eq!(line["right"], "arrow");
    let rows = |line: &Value| -> Vec<u64> {
        line["strokes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s[0].as_u64().unwrap())
            .collect()
    };
    assert_eq!(rows(&line), [0, 0, 0]);
    ok(&mut e, json!({"op":"line","id":line["id"],"bars":6}));
    let line = found(&mut e, "line").remove(0);
    // Zeile 0 trägt nur den Strich, Zeile 1 Strich und Spitze.
    let mut all = rows(&line);
    all.sort_unstable();
    assert_eq!(all, [0, 1, 1, 1]);
    ok(
        &mut e,
        json!({"op":"line","id":line["id"],"right":"hook","left":"circle"}),
    );
    say(&mut e, 0, "akkordklammer");
    let bracket = found(&mut e, "enclosure").remove(0);
    let strokes = bracket["strokes"].as_array().unwrap();
    assert_eq!(strokes.len(), 3);
    let (top, bottom) = (
        strokes[0][2].as_f64().unwrap(),
        strokes[0][4].as_f64().unwrap(),
    );
    put(&mut e, 0, 0, 9, 0);
    let bracket = found(&mut e, "enclosure").remove(0);
    assert!(bracket["strokes"][0][2].as_f64().unwrap() < top);
    assert_eq!(bracket["strokes"][0][4].as_f64().unwrap(), bottom);
}
/// MS-160: Runde Klammern umfassen auch einen später ergänzten Ton.
#[test]
fn ms160_round_brackets_enclose_the_whole_chord() {
    let mut e = new(4, "4/4", &["piano"]);
    for pitch in [0, 2, 4] {
        put(&mut e, 0, 0, pitch, -2);
    }
    say(&mut e, 0, "einklammern");
    let reach = |e: &mut Editor| {
        let own = found(e, "enclosure");
        assert_eq!(own.len(), 1);
        let all = own[0]["strokes"].as_array().unwrap().clone();
        let y = |i: usize| all.iter().map(move |s| s[i].as_f64().unwrap());
        (y(2).fold(f64::MAX, f64::min), y(4).fold(f64::MIN, f64::max))
    };
    let before = reach(&mut e);
    put(&mut e, 0, 0, 8, -2);
    let after = reach(&mut e);
    // Vier Stufen höher sind zwei Linienabstände.
    assert!((before.0 - after.0 - 2. * velin_layout::SPACE).abs() < 0.01);
    assert!((before.1 - after.1).abs() < 0.01);
    say(&mut e, 0, "einklammern");
    assert!(found(&mut e, "enclosure").is_empty());
}
/// MS-161: Ein Symbol hängt an der Note und behält seinen Versatz.
#[test]
fn ms161_a_symbol_keeps_its_distance_to_the_note() {
    let mut e = new(4, "4/4", &["piano"]);
    put(&mut e, 0, 0, 5, -2);
    say(&mut e, 0, "symbol segno");
    let own = found(&mut e, "symbol").remove(0);
    let part = format!("mark/{}", own["id"].as_str().unwrap());
    ok(&mut e, json!({"op":"place","part":part,"x":120,"y":-80}));
    let placed = |e: &mut Editor| state(e)["placements"][&part].clone();
    let before = placed(&mut e);
    assert!(!before.is_null());
    ok(
        &mut e,
        json!({"op":"shift","staff":0,"slot":0,"last":0,"target":4 * Q}),
    );
    let moved = found(&mut e, "symbol").remove(0);
    assert_eq!(moved["slot"], 4 * Q);
    assert_eq!(placed(&mut e), before);
    assert!(moved["runs"][0][0].as_f64() > own["runs"][0][0].as_f64());
    assert!(
        e.request(
            json!({"op":"expression","staff":0,"slot":4 * Q,"text":"symbol quatsch"})
                .to_string()
                .as_bytes()
        )
        .get("error")
        .is_some()
    );
    let names = ok(&mut e, json!({"op":"symbols"}));
    assert!(names.as_array().unwrap().len() >= 80);
}
/// MS-176 und MS-177: Register und Harfenpedale.
#[test]
fn ms176_ms177_registers_and_harp_pedals() {
    let mut e = new(4, "4/4", &["flute", "piano"]);
    for staff in 0..3 {
        put(&mut e, staff, 0, 5, -2);
    }
    for (staff, text) in [(1, "symbol akkordeon"), (2, "symbol bass 8")] {
        ok(
            &mut e,
            json!({"op":"expression","staff":staff,"slot":0,"text":text}),
        );
    }
    let shown = |e: &mut Editor| -> Vec<Value> {
        let all = found(e, "symbol").into_iter();
        all.map(|m| m["runs"][0][3].clone()).collect()
    };
    assert_eq!(shown(&mut e), ["\u{E8AC}", "\u{E8BB}"]);
    // Der Auszug zeigt beide Register, der einer anderen Stimme keines.
    ok(&mut e, json!({"op":"lens","part":1}));
    assert_eq!(shown(&mut e), ["\u{E8AC}", "\u{E8BB}"]);
    ok(&mut e, json!({"op":"lens","part":0}));
    assert_eq!(shown(&mut e), Vec::<Value>::new());
    let mut e = new(4, "4/4", &["piano"]);
    put(&mut e, 0, 0, 5, -2);
    ok(
        &mut e,
        json!({"op":"key","first":0,"last":3,"text":"d-dur","notes":"keep"}),
    );
    say(&mut e, 0, "pedale b");
    let value = |e: &mut Editor| found(e, "harp")[0]["value"].as_str().unwrap().to_owned();
    // D-Dur mit B: D natur, C und F Kreuz, H erniedrigt.
    assert_eq!(value(&mut e), "0+-0+00");
    assert_eq!(
        found(&mut e, "harp")[0]["runs"].as_array().unwrap().len(),
        8
    );
    say(&mut e, 0, "pedale text");
    let text: Vec<_> = found(&mut e, "harp")[0]["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r[3].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(text.concat(), "D C\u{ED62} B\u{ED60}E F\u{ED62} G A");
    say(&mut e, 0, "pedale diagramm");
    assert_eq!(value(&mut e), "0+-0+00");
}
/// MS-204 und MS-205: Wirbel, Doppelschlag und Handsatz.
#[test]
fn ms204_ms205_rolls_diddles_and_sticking() {
    let mut e = new(12, "4/4", &["piano"]);
    for i in 0..40 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    say(&mut e, 0, "wirbel");
    say(&mut e, Q, "diddle");
    say(&mut e, 2 * Q, "tremolo 3");
    let glyphs = serde_json::to_string(&drawn(&e)[0]).unwrap();
    assert!(
        ['\u{E22A}', '\u{E220}', '\u{E222}']
            .iter()
            .all(|g| glyphs.contains(*g)),
        "{glyphs}"
    );
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":39*Q,"text":"handsatz R L L"}),
    );
    let hands = found(&mut e, "sticking");
    assert_eq!(hands.len(), 40);
    for (i, hand) in hands.iter().enumerate() {
        assert_eq!(hand["slot"], i * Q);
        assert_eq!(hand["value"], ["R", "L", "L"][i % 3]);
    }
    // Nach einem neuen Zeilenumbruch steht jede Hand wieder über ihrer Note.
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":39*Q,"text":"pedal"}),
    );
    let apart = |e: &mut Editor| -> Vec<(Value, f64)> {
        let state = state(e);
        let heads: Vec<_> = state["events"].as_array().unwrap().clone();
        let hands = found(e, "sticking");
        assert_eq!(found(e, "pedal").len(), 1);
        assert_eq!(hands.len(), 40);
        assert!(
            hands
                .iter()
                .all(|h| heads.iter().any(|n| n["slot"] == h["slot"]))
        );
        let own = hands.into_iter();
        own.map(|h| (h["slot"].clone(), h["runs"][0][0].as_f64().unwrap()))
            .collect()
    };
    let before = apart(&mut e);
    ok(
        &mut e,
        json!({"op":"breaks","list":[{"bar":2,"kind":"line"}]}),
    );
    let after = apart(&mut e);
    // Takt 3 beginnt jetzt eine Zeile, seine erste Hand steht weiter links.
    assert!(after[8].1 < before[8].1);
    assert_eq!(after[8].0, before[8].0);
}
/// MS-206 bis MS-211: Zeilen, Auszeichnung, Symbole und Anführungszeichen.
#[test]
fn ms206_to_ms211_rich_texts() {
    let mut e = new(4, "4/4", &["piano"]);
    write(&mut e, "text", 0, "sehr zart\nund ruhig");
    let text = |e: &mut Editor| found(e, "text").remove(0);
    let own = text(&mut e);
    assert_eq!(own["runs"].as_array().unwrap().len(), 2);
    assert!(own["runs"][1][1].as_f64() > own["runs"][0][1].as_f64());
    assert_eq!(own["runs"][0][0], own["runs"][1][0]);
    // Drei Auszeichnungen überstehen das Öffnen.
    write(&mut e, "text", 0, "ein *freies* Wort **96** 1^mo^");
    let styles = |e: &mut Editor| -> Vec<(String, i64, f64)> {
        let own = text(e);
        let runs = own["runs"].as_array().unwrap().iter();
        runs.map(|r| {
            (
                r[3].as_str().unwrap().into(),
                r[4].as_i64().unwrap(),
                r[2].as_f64().unwrap(),
            )
        })
        .collect()
    };
    let own = styles(&mut e);
    let find = |name: &str| own.iter().find(|r| r.0 == name).unwrap().clone();
    assert_eq!((find("freies").1, find("96").1), (0, 4));
    assert!(find("mo").2 < find("96").2);
    let mut again = reopened(&mut e);
    assert_eq!(styles(&mut again), own);
    // Symbole: Größe ändern lässt die Wörter unberührt.
    write(&mut e, "text", 0, "nur {viertel} hier");
    let small = styles(&mut e);
    write(&mut e, "text", 0, "nur {viertel 200} hier");
    let large = styles(&mut e);
    assert_eq!((&small[0], &small[2]), (&large[0], &large[2]));
    assert!((large[1].2 - 2. * small[1].2).abs() < 1e-9);
    // Tempo mit Zeichen, unverändert nach dem Lesen.
    say(&mut e, 0, "tempo Schwungvoll {achtel}{achtel} 120");
    let tempo = found(&mut e, "tempo").remove(0);
    assert_eq!(tempo["value"], "Schwungvoll {achtel}{achtel} 4=120");
    assert!(
        tempo["runs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r[3] == "\u{E1D7}")
            .count()
            == 2
    );
    // Einmal rückgängig stellt die geraden Anführungszeichen her.
    write(&mut e, "score", 0, "\"Los\"");
    let value = |e: &mut Editor| found(e, "score")[0]["value"].clone();
    assert_eq!(value(&mut e), "„Los“");
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(value(&mut e), "\"Los\"");
}
/// MS-221: Drei Rollen am selben Ton.
#[test]
fn ms221_left_hand_right_hand_and_string() {
    let mut e = new(4, "4/4", &["piano"]);
    put(&mut e, 0, 0, 5, -2);
    for text in ["finger 2", "zupfen m", "saite 3"] {
        say(&mut e, 0, text);
    }
    let own = |e: &mut Editor, kind: &str| {
        found(e, kind)
            .iter()
            .map(|m| m["value"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        (own(&mut e, "pluck"), own(&mut e, "string")),
        (vec![json!("m")], vec![json!("3")])
    );
    assert_eq!(state(&mut e)["events"][0]["fingers"], json!([2]));
    say(&mut e, 0, "saite 2");
    say(&mut e, 0, "finger");
    assert_eq!(
        (own(&mut e, "pluck"), own(&mut e, "string")),
        (vec![json!("m")], vec![json!("2")])
    );
    assert!(state(&mut e)["events"][0]["fingers"].is_null());
}
/// MS-225 bis MS-227: Stufen, Nashville-Zahlen und Generalbass.
#[test]
fn ms225_to_ms227_analysis_numbers_and_figured_bass() {
    let mut e = new(4, "4/4", &["piano"]);
    for i in 0..4 {
        put(&mut e, 0, i * Q, i as i64, -2);
    }
    for (i, text) in ["I", "ii⁶", "V7", "I"].iter().enumerate() {
        write(&mut e, "analysis", i * Q, text);
    }
    let own = found(&mut e, "analysis");
    let shown: Vec<_> = own
        .iter()
        .map(|m| {
            let runs = m["runs"].as_array().unwrap().iter();
            runs.map(|r| r[3].as_str().unwrap())
                .collect::<Vec<_>>()
                .join("|")
        })
        .collect();
    assert_eq!(shown, ["I", "ii|6", "V|7", "I"]);
    // Die Ziffer steht höher und kleiner, alle Stufen auf einer Linie unter dem Bass.
    assert!(own[1]["runs"][1][1].as_f64() < own[1]["runs"][0][1].as_f64());
    assert!(own.iter().all(|m| m["y"] == own[0]["y"] && m["staff"] == 1));
    for (i, text) in ["1", "4", "5"].iter().enumerate() {
        write(&mut e, "chord", i * Q, text);
    }
    let means = |e: &mut Editor| {
        found(e, "chord")
            .iter()
            .map(|m| m["means"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(means(&mut e), ["C", "F", "G"]);
    ok(&mut e, json!({"op":"listen","on":true}));
    let low = |e: &Editor| {
        let score = &e.session.document().scores[0];
        let all = velin_playback::Timeline::piano(score, 0, 1., None)
            .unwrap()
            .notes;
        all.iter().map(|n| n.midi).min().unwrap()
    };
    let before = low(&e);
    ok(
        &mut e,
        json!({"op":"key","first":0,"last":3,"text":"d-dur","notes":"up"}),
    );
    assert_eq!(means(&mut e), ["D", "G", "A"]);
    let values: Vec<_> = found(&mut e, "chord")
        .iter()
        .map(|m| m["value"].clone())
        .collect();
    assert_eq!(values, ["1", "4", "5"]);
    assert_eq!(low(&e), before + 2);
    // Generalbass: übereinander, mit Vorzeichen und Haltelinie.
    write(&mut e, "figures", 0, "#6 4_");
    let bass = found(&mut e, "figures").remove(0);
    let runs = bass["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 3);
    assert!(runs[2][1].as_f64() > runs[1][1].as_f64());
    assert_eq!(bass["strokes"].as_array().unwrap().len(), 1);
    let x = |e: &mut Editor| found(e, "figures")[0]["runs"][1][0].as_f64().unwrap();
    let from = x(&mut e);
    ok(
        &mut e,
        json!({"op":"shift","staff":0,"slot":0,"last":3*Q,"target":4 * Q}),
    );
    let bass = found(&mut e, "figures").remove(0);
    assert_eq!(bass["slot"], 4 * Q);
    assert!(x(&mut e) > from);
    assert!(
        e.request(
            json!({"op":"text","kind":"figures","staff":0,"slot":0,"text":"sechs"})
                .to_string()
                .as_bytes()
        )
        .get("error")
        .is_some()
    );
}
/// Alles Neue übersteht den Weg über MusicXML.
#[test]
fn texts_lines_and_figures_survive_musicxml() {
    let mut e = new(4, "4/4", &["piano"]);
    for i in 0..8 {
        put(&mut e, 0, i * Q, 2, -2);
    }
    put(&mut e, 0, 0, 5, -2);
    for text in [
        "einklammern",
        "zupfen p m",
        "saite 5 2",
        "finger 1 3",
        "symbol coda unten",
        "handsatz L",
        "pedale fis b",
    ] {
        say(&mut e, 0, text);
    }
    say(&mut e, Q, "akkordklammer");
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":Q,"end":5*Q,"text":"linie gepunktet unten haken zart … frei"}),
    );
    write(&mut e, "text", 0, "ein *freies* Wort\n**96** {segno 150}");
    write(&mut e, "expression", 2 * Q, "*nicht* eilen");
    for (i, text) in ["I", "V65/V", "bVII", "Sp"].iter().enumerate() {
        write(&mut e, "analysis", i * Q, text);
    }
    write(&mut e, "chord", Q, "b7");
    write(&mut e, "chord", 2 * Q, "2-7/5");
    write(&mut e, "figures", 0, "6 4");
    write(&mut e, "figures", E, "5 #3_");
    let kinds = [
        "enclosure",
        "pluck",
        "string",
        "symbol",
        "sticking",
        "harp",
        "line",
        "text",
        "expression",
        "analysis",
        "chord",
        "figures",
    ];
    let told = |e: &mut Editor| -> Vec<Value> {
        let mut all = Vec::new();
        for kind in kinds {
            for m in found(e, kind) {
                all.push(json!([
                    kind,
                    m["slot"],
                    m["end"],
                    m["value"],
                    m["next"],
                    m["finish"],
                    m["style"],
                    m["right"],
                    m["below"]
                ]));
            }
        }
        all.sort_by_key(Value::to_string);
        all
    };
    let before = told(&mut e);
    assert_eq!(before.len(), 20, "{before:#?}");
    let xml = musicxml::export(e.session.document()).unwrap();
    let node = velin_format::xml::parse(&xml).unwrap();
    let (mut again, report) = musicxml::import(&node).unwrap();
    assert_eq!(report, Vec::<String>::new());
    let after = told(&mut again);
    for (a, b) in before.iter().zip(&after) {
        assert_eq!(a, b);
    }
    assert_eq!(before.len(), after.len());
    assert_eq!(state(&mut again)["events"][0]["fingers"], json!([1, 3]));
}
fn paging(e: &mut Editor, wish: Value) -> Value {
    let mut command = json!({"op":"paging"});
    for (key, value) in wish.as_object().unwrap() {
        command[key] = value.clone();
    }
    ok(e, command);
    ok(e, json!({"op":"state"}))
}
/// MS-233: Innen- und Außenrand, gespiegelt auf geraden Seiten.
#[test]
fn ms233_mirrored_margins_swap_on_even_pages() {
    let mut e = new(80, "4/4", &["piano"]);
    let state = paging(&mut e, json!({"margin":20,"outer":12,"mirror":1}));
    let page = &ok(&mut e, json!({"op":"state"}))["frame"]["page"].clone();
    let page = if page.is_null() {
        &state["frame"]["page"]
    } else {
        page
    };
    let mm = |v: f64| v * 210. / 1120.;
    let number = |key: &str| page[key].as_f64().unwrap();
    assert!((mm(number("left")) - 20.).abs() < 1e-9);
    assert!((mm(number("width") - number("right")) - 12.).abs() < 1e-9);
    // Gerade Seiten rücken um acht Millimeter nach links, dann liegt innen rechts.
    assert!((mm(number("turn")) + 8.).abs() < 1e-9);
    // Jedes System füllt genau den Satzspiegel.
    for bar in state["bars"].as_array().unwrap() {
        assert!(bar["right"].as_f64().unwrap() <= number("right") + 1e-6);
    }
    let last = state["bars"].as_array().unwrap().last().unwrap()["right"].clone();
    assert!((last.as_f64().unwrap() - number("right")).abs() < 1e-6);
    let state = paging(&mut e, json!({"mirror":0}));
    assert_eq!(state["frame"]["page"]["turn"], 0.0);
}
/// MS-239: Raum vor einer Note und Breite eines Takts, danach zurück.
#[test]
fn ms239_room_before_a_note_and_wider_bars_return() {
    let mut e = new(8, "4/4", &["piano"]);
    for i in 0..16 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    let columns = |e: &mut Editor| state(e)["bars"].clone();
    let before = columns(&mut e);
    let width = |bars: &Value, i: usize| {
        bars[i]["right"].as_f64().unwrap() - bars[i]["left"].as_f64().unwrap()
    };
    let room = |e: &mut Editor, kind: &str, slot: usize, wish: Value| {
        let mut command = json!({"op":"room","kind":kind,"staff":0,"voice":0,"slot":slot});
        for (key, value) in wish.as_object().unwrap() {
            command[key] = value.clone();
        }
        ok(e, command);
    };
    room(&mut e, "bar", 4 * Q, json!({"by":50}));
    let wide = columns(&mut e);
    assert!(width(&wide, 1) > 1.2 * width(&before, 1));
    room(&mut e, "bar", 4 * Q, json!({"to":0}));
    assert_eq!(columns(&mut e), before);
    room(&mut e, "note", Q, json!({"to":300}));
    let own = state(&mut e);
    assert_eq!(own["events"][1]["room"], 300);
    let at = |bars: &Value, slot: usize| {
        let list = bars[0]["columns"].as_array().unwrap().clone();
        let own = list.iter().find(|c| c[0] == slot);
        own.map(|c| c[1].as_f64().unwrap())
    };
    let gap = |slot: usize| at(&own["bars"], slot + Q).unwrap() - at(&own["bars"], slot).unwrap();
    // Der Abstand vor der zweiten Note wächst gegenüber dem vor der dritten.
    assert!(gap(0) > gap(Q) + velin_layout::SPACE);
    assert_eq!(rings(&e).len(), 16);
    room(&mut e, "note", Q, json!({"to":0}));
    assert_eq!(columns(&mut e), before);
}
/// MS-241: Mehr Raum zwischen zwei Systemen gilt auch bei dichtem Umbruch.
#[test]
fn ms241_a_spacer_holds_its_minimum() {
    let mut e = new(40, "4/4", &["piano"]);
    // Ohne Füllen bleibt jeder andere Abstand, wie er war.
    paging(&mut e, json!({"spread":0}));
    let gap = |e: &mut Editor, row: usize| {
        let all = state(e)["systems"].clone();
        assert_eq!(all[row - 1][0], all[row][0]);
        let last = all[row - 1][1].as_array().unwrap().last().unwrap().clone();
        all[row][1][0].as_f64().unwrap() - last.as_f64().unwrap()
    };
    let slot = |e: &mut Editor, row: usize| {
        let bars = state(e)["bars"].clone();
        let bar = bars.as_array().unwrap().iter().find(|b| b["row"] == row);
        bar.unwrap()["start"].as_u64().unwrap()
    };
    let (usual, other) = (gap(&mut e, 1), gap(&mut e, 2));
    let at = slot(&mut e, 1);
    ok(
        &mut e,
        json!({"op":"room","kind":"row","staff":0,"voice":0,"slot":at,"to":500}),
    );
    let own = 5. * velin_layout::SPACE;
    assert!(gap(&mut e, 1) >= usual + own - 1.);
    assert!((gap(&mut e, 2) - other).abs() < 1e-9);
    // Kleinere Noten und mehr Takte je Zeile ändern die Untergrenze nicht.
    paging(&mut e, json!({"size":60}));
    let bars = state(&mut e)["bars"].clone();
    let bar = bars.as_array().unwrap().iter().find(|b| b["start"] == at);
    let row = bar.unwrap()["row"].clone();
    let row = row.as_u64().unwrap() as usize;
    if row > 0 {
        assert!(gap(&mut e, row) >= usual + own - 1.);
    }
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, json!({"op":"undo"}));
    assert!((gap(&mut e, 1) - usual).abs() < 1e-9);
}
/// MS-242: Drei Systeme füllen die Seite, höchstens bis zur Obergrenze.
#[test]
fn ms242_a_page_fills_within_its_limit() {
    let mut e = new(12, "4/4", &["piano"]);
    paging(&mut e, json!({"bars":4}));
    let lines = |state: &Value| -> Vec<Vec<f64>> {
        let all = state["systems"].as_array().unwrap().iter();
        let own = |s: &Value| {
            let own = s[1].as_array().unwrap().iter();
            own.map(|y| y.as_f64().unwrap()).collect()
        };
        all.map(own).collect()
    };
    let plain = lines(&paging(&mut e, json!({"most":4,"spread":0})));
    assert_eq!(plain.len(), 3);
    let limit = 4. * velin_layout::SPACE;
    for mode in [1, 2] {
        let own = lines(&paging(&mut e, json!({"spread":mode})));
        assert_eq!(own[0][0], plain[0][0]);
        for row in 0..3 {
            let inner = |all: &[Vec<f64>]| all[row][1] - all[row][0];
            let grown = inner(&own) - inner(&plain);
            let wanted = if mode == 2 { limit } else { 0. };
            assert!((grown - wanted).abs() < 1e-6, "{mode} {grown}");
            if row > 0 {
                let between = |all: &[Vec<f64>]| all[row][0] - all[row - 1][1];
                let grown = between(&own) - between(&plain);
                assert!((grown - limit).abs() < 1e-6, "{mode} {grown}");
            }
        }
    }
    // Ohne enge Obergrenze schließt das letzte System unten ab.
    let state = paging(&mut e, json!({"spread":1,"most":60}));
    let own = lines(&state);
    let bottom = own[2][1];
    let page = &state["frame"]["page"];
    let height = page["height"].as_f64().unwrap() - 84. - page["left"].as_f64().unwrap();
    assert!((bottom - height).abs() < 1., "{bottom} {height}");
    let even = own[1][0] - own[0][1] - (own[2][0] - own[1][1]);
    assert!(even.abs() < 1e-6);
}
/// MS-229: Kolumnentitel gehören zur Ansicht und überstehen das Öffnen.
#[test]
fn ms229_heads_differ_between_odd_and_even_pages() {
    let mut e = new(80, "4/4", &["piano"]);
    let state = state(&mut e);
    assert_eq!(
        state["frame"]["page"]["odd"],
        json!(["", "{titel}", "{seite}"])
    );
    let odd = json!(["{auszug}", "", "{seite}"]);
    let even = json!(["{seite}", "", "{titel}"]);
    paging(&mut e, json!({"odd":odd,"even":even,"headFirst":1}));
    let mut again = reopened(&mut e);
    let page = ok(&mut again, json!({"op":"state"}))["frame"]["page"].clone();
    assert_eq!((&page["odd"], &page["even"]), (&odd, &even));
    assert_eq!(page["headFirst"], 1);
    ok(&mut e, json!({"op":"undo"}));
    let page = ok(&mut e, json!({"op":"state"}))["frame"]["page"].clone();
    assert_eq!(page["odd"], json!(["", "{titel}", "{seite}"]));
}
fn numbers(value: &Value) -> Vec<f64> {
    let all = value.as_array().unwrap().iter();
    all.filter_map(Value::as_f64).collect()
}
/// Abstand zwischen der letzten Zeile eines Systems und dem nächsten.
fn between(e: &mut Editor, row: usize) -> f64 {
    let all = state(e)["systems"].clone();
    assert_eq!(all[row][0], all[row + 1][0], "{all}");
    numbers(&all[row + 1][1])[0] - numbers(&all[row][1]).last().unwrap()
}
/// MS-209: Die Zeilen einer Spalte teilen ihre linke Kante, die Spalte
/// selbst steht in der Mitte des Satzspiegels.
#[test]
fn ms209_a_text_column_is_anchored_in_the_middle() {
    let mut e = new(8, "4/4", &["piano"]);
    let text = "Kurz\nEine deutlich längere Zeile\nMittel lang";
    let made = json!({"op":"frame","kind":"text","end":true,"text":text,"align":"column"});
    ok(&mut e, made);
    let look = |e: &mut Editor| {
        let own = found(e, "frame")[0].clone();
        let runs = own["runs"].as_array().unwrap().iter();
        let starts: Vec<_> = runs.map(|r| r[0].as_f64().unwrap()).collect();
        (starts, own)
    };
    let (starts, own) = look(&mut e);
    assert_eq!(starts.len(), 3);
    assert!(starts.iter().all(|x| (x - starts[0]).abs() < 1e-9));
    let area = numbers(&own["area"]);
    let middle = area[0] + area[2] / 2.;
    let width = fonts::width("Eine deutlich längere Zeile", 20., fonts::Style::Roman);
    assert!((starts[0] + width / 2. - middle).abs() < 0.01);
    // Eine kürzere längste Zeile rückt die ganze Spalte wieder in die Mitte.
    let id = own["id"].clone();
    ok(
        &mut e,
        json!({"op":"frame","id":id,"text":"Kurz\nMittel lang"}),
    );
    let (moved, _) = look(&mut e);
    assert!(moved[0] > starts[0] && (moved[0] - moved[1]).abs() < 1e-9);
    ok(&mut e, json!({"op":"frame","id":id,"align":"center"}));
    let (centred, _) = look(&mut e);
    assert!(centred[0] > centred[1]);
}
/// MS-230: Strophen nach dem Ende bleiben, was auch am letzten Takt geschieht.
#[test]
fn ms230_stanzas_stay_apart_from_the_last_bar() {
    let mut e = new(8, "4/4", &["voice"]);
    let text = "2. Der Mond ist *aufgegangen*,\ndie goldnen Sternlein prangen\n\n3. Wie ist die Welt so stille";
    ok(
        &mut e,
        json!({"op":"frame","kind":"text","end":true,"text":text}),
    );
    let block = found(&mut e, "frame")[0].clone();
    let bottom = |e: &mut Editor| {
        let all = state(e)["systems"].clone();
        let last = all.as_array().unwrap().len() - 1;
        (last, numbers(&all[last][1])[0])
    };
    assert_eq!(block["row"], bottom(&mut e).0);
    put(&mut e, 0, 7 * 4 * Q, 3, -2);
    put(&mut e, 0, 7 * 4 * Q + Q, -9, -2);
    ok(&mut e, json!({"op":"extend","after":7,"count":3}));
    ok(&mut e, json!({"op":"removebar","bar":10,"full":true}));
    ok(&mut e, json!({"op":"removebar","bar":9,"full":true}));
    let now = found(&mut e, "frame")[0].clone();
    assert_eq!((&now["value"], &now["bar"]), (&json!(text), &Value::Null));
    assert_eq!(now["row"], bottom(&mut e).0);
    // Der Block beginnt unter allem, was am letzten System hängt.
    assert!(numbers(&now["area"])[1] >= 3. * velin_layout::SPACE);
    let mut again = reopened(&mut e);
    assert_eq!(found(&mut again, "frame")[0]["runs"], now["runs"]);
}
/// MS-244: Jeder Rahmen belegt seinen Raum und geht wieder ohne Rest.
#[test]
fn ms244_frames_take_their_room_and_leave_alone() {
    let mut e = new(12, "4/4", &["piano"]);
    ok(
        &mut e,
        json!({"op":"breaks","list":[{"bar":4,"kind":"line"},{"bar":8,"kind":"line"}]}),
    );
    let before = state(&mut e);
    let usual = [between(&mut e, 0), between(&mut e, 1)];
    let space = velin_layout::SPACE;
    ok(
        &mut e,
        json!({"op":"frame","kind":"above","bar":4,"size":2000}),
    );
    let above = found(&mut e, "frame")[0].clone();
    let area = numbers(&above["area"]);
    assert!((area[3] - 20. * space).abs() < 0.01);
    assert!(between(&mut e, 0) >= 20. * space + 4. * space);
    assert!((between(&mut e, 1) - usual[1]).abs() < 1e-9);
    ok(
        &mut e,
        json!({"op":"frame","kind":"text","bar":8,"text":"Eins\nZwei"}),
    );
    let text = found(&mut e, "frame")[1].clone();
    let high = numbers(&text["area"])[3];
    assert!((high - (2. * 25. + 1.5 * space)).abs() < 0.01);
    ok(
        &mut e,
        json!({"op":"frame","id":text["id"],"text":"Eins\nZwei\nDrei\nVier\nFünf\nSechs"}),
    );
    let taller = found(&mut e, "frame")[1].clone();
    assert!((numbers(&taller["area"])[3] - high - 100.).abs() < 0.01);
    assert!(between(&mut e, 1) >= high + 100. + 4. * space);
    // Waagerecht: Zwischen beiden Takten enden die Linien.
    ok(
        &mut e,
        json!({"op":"frame","kind":"beside","bar":2,"size":1200}),
    );
    let bars = state(&mut e)["bars"].clone();
    let (left, right) = (bars[2]["left"].as_f64(), bars[1]["right"].as_f64());
    assert!((left.unwrap() - right.unwrap() - 12. * space).abs() < 0.01);
    assert!((bars[3]["right"].as_f64().unwrap() - 1040.).abs() < 0.01);
    let beside = found(&mut e, "frame")[2].clone();
    let own = numbers(&beside["area"]);
    assert!((own[0] - right.unwrap()).abs() < 0.01 && (own[2] - 12. * space).abs() < 0.01);
    // Am Zeilenanfang rückt das ganze System ein.
    ok(
        &mut e,
        json!({"op":"frame","kind":"beside","bar":8,"size":800}),
    );
    let indented = state(&mut e)["bars"][8]["key_x"].as_f64().unwrap();
    let usual_x = before["bars"][8]["key_x"].as_f64().unwrap();
    assert!((indented - usual_x - 8. * space).abs() < 0.01);
    let all = found(&mut e, "frame");
    assert_eq!(all.len(), 4);
    ok(&mut e, json!({"op":"remove","id":above["id"]}));
    assert!((between(&mut e, 0) - usual[0]).abs() < 1e-9);
    assert_eq!(found(&mut e, "frame")[0]["area"], taller["area"]);
    for frame in &all[1..] {
        ok(&mut e, json!({"op":"remove","id":frame["id"]}));
    }
    let after = state(&mut e);
    assert_eq!(after["bars"], before["bars"]);
    assert_eq!(after["systems"], before["systems"]);
    // Ein Rahmen wandert mit, wenn sein Takt verschwindet.
    ok(
        &mut e,
        json!({"op":"frame","kind":"text","bar":8,"text":"Bleibt"}),
    );
    ok(&mut e, json!({"op":"removebar","bar":8,"full":true}));
    assert_eq!(found(&mut e, "frame")[0]["bar"], 8);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(state(&mut e)["bars"].as_array().unwrap().len(), 12);
    let wrong = json!({"op":"frame","kind":"beside","end":true});
    assert!(e.request(wrong.to_string().as_bytes())["error"].is_string());
}
/// Kleinste Dateien mit bekannten Maßen.
fn drawings(folder: &std::path::Path) -> [PathBuf; 3] {
    std::fs::create_dir_all(folder).unwrap();
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend([0, 0, 0, 40, 0, 0, 0, 20, 8, 6, 0, 0, 0]);
    let jpg = [
        0xff, 0xd8, 0xff, 0xe0, 0, 4, 1, 2, 0xff, 0xc0, 0, 17, 8, 0, 30, 0, 10, 3,
    ];
    let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 30 10\"/>";
    let all = ["wappen.png", "foto.jpg", "zeichnung.svg"].map(|n| folder.join(n));
    let data: [&[u8]; 3] = [&png, &jpg, svg];
    for (path, bytes) in all.iter().zip(data) {
        std::fs::write(path, bytes).unwrap();
    }
    all
}
/// MS-245: PNG, JPEG und SVG im Rahmen und an einer Note überstehen das
/// Verschwinden ihrer Dateien.
#[test]
fn ms245_embedded_pictures_outlive_their_files() {
    let folder = std::env::temp_dir().join(id().unwrap().to_string());
    let files = drawings(&folder);
    let mut e = new(8, "4/4", &["piano"]);
    put(&mut e, 0, 0, 4, -2);
    for (path, ratio) in files.iter().zip([0.5, 3., 1. / 3.]) {
        ok(
            &mut e,
            json!({"op":"frame","kind":"text","end":true,"path":path,"width":900}),
        );
        let own = found(&mut e, "frame").last().unwrap().clone();
        let place = numbers(&own["pictures"][0]);
        assert!((place[4] / place[3] - ratio).abs() < 0.01, "{own}");
        ok(
            &mut e,
            json!({"op":"pin","staff":0,"voice":0,"slot":0,"path":path,"width":600}),
        );
    }
    // Dieselbe Datei liegt nur einmal im Stück.
    let known = ok(&mut e, json!({"op":"pictures"}))["own"].clone();
    assert_eq!(known.as_array().unwrap().len(), 3);
    let pinned = found(&mut e, "picture");
    assert_eq!(pinned.len(), 3);
    let tops: Vec<_> = pinned.iter().map(|p| numbers(&p["pictures"][0])).collect();
    // Alle drei stehen übereinander über der Note, ohne sich zu berühren.
    assert!(tops.windows(2).all(|t| t[1][2] + t[1][4] <= t[0][2]));
    std::fs::remove_dir_all(&folder).unwrap();
    let mut again = reopened(&mut e);
    assert_eq!(ok(&mut again, json!({"op":"pictures"}))["own"], known);
    assert_eq!(found(&mut again, "picture"), found(&mut e, "picture"));
    // Ohne Verwendung verschwindet auch der Inhalt.
    let ids = found(&mut again, "frame").into_iter();
    for own in ids.chain(found(&mut again, "picture")) {
        ok(&mut again, json!({"op":"remove","id":own["id"]}));
    }
    assert_eq!(ok(&mut again, json!({"op":"pictures"}))["own"], json!([]));
}
/// MS-246: Halbe Breite, Palette und erneutes Platzieren behalten das
/// Verhältnis der Seiten.
#[test]
fn ms246_scaled_pictures_return_from_the_palette() {
    let folder = std::env::temp_dir().join(id().unwrap().to_string());
    let [png, ..] = drawings(&folder);
    let mut e = new(8, "4/4", &["piano"]);
    ok(
        &mut e,
        json!({"op":"frame","kind":"above","bar":4,"size":4000,"path":png,"width":3000}),
    );
    let own = found(&mut e, "frame")[0].clone();
    let full = numbers(&own["pictures"][0]);
    ok(&mut e, json!({"op":"frame","id":own["id"],"width":1500}));
    let own = found(&mut e, "frame")[0].clone();
    let half = numbers(&own["pictures"][0]);
    assert!((half[3] * 2. - full[3]).abs() < 0.01 && (half[4] * 2. - full[4]).abs() < 0.01);
    let palette = folder.join("Palette");
    let list = ok(
        &mut e,
        json!({"op":"palette","picture":own["picture"]["id"],"width":own["picture"]["width"],"path":palette}),
    );
    let kept = &list["kept"][0];
    assert_eq!(
        (&kept["name"], &kept["width"]),
        (&json!("wappen"), &json!(1500))
    );
    // In einem anderen Stück, die ursprüngliche Datei fehlt längst.
    std::fs::remove_file(png).unwrap();
    let mut other = new(8, "4/4", &["piano"]);
    ok(
        &mut other,
        json!({"op":"frame","kind":"text","end":true,"path":kept["path"]}),
    );
    let again = numbers(&found(&mut other, "frame")[0]["pictures"][0]);
    assert!((again[3] - half[3]).abs() < 0.01 && (again[4] - half[4]).abs() < 0.01);
    std::fs::remove_dir_all(&folder).unwrap();
}
/// MS-247: Titel, Takt 1 und Pause des neuen Satzes, davor der Schlussstrich.
#[test]
fn ms247_a_second_movement_starts_afresh() {
    let mut e = new(12, "4/4", &["piano"]);
    ok(
        &mut e,
        json!({"op":"key","first":0,"last":5,"text":"Es-Dur","notes":"keep"}),
    );
    put(&mut e, 0, 5 * 4 * Q, 3, 0);
    put(&mut e, 0, 6 * 4 * Q, 3, 0);
    let slot = 6 * 4 * Q;
    let starts = |e: &Editor| {
        let all = heard(e);
        (all[1].start - all[0].start) as f64 / f64::from(RATE)
    };
    let usual = starts(&e);
    ok(
        &mut e,
        json!({"op":"movement","bar":6,"title":"II. Adagio","pause":4.5}),
    );
    let now = state(&mut e);
    let bars = &now["bars"];
    assert_eq!(
        (&bars[5]["number"], &bars[5]["line"]),
        (&json!(6), &json!("end"))
    );
    assert_eq!(
        (&bars[6]["number"], &bars[7]["number"]),
        (&json!(1), &json!(2))
    );
    assert_eq!(
        (&bars[6]["first"], &bars[6]["changed"]),
        (&json!(true), &json!(true))
    );
    // Ein neuer Satz löst die alte Vorzeichnung nicht auf.
    assert_eq!(bars[6]["cancel"], 0);
    let title = found(&mut e, "movement")[0].clone();
    assert_eq!(
        (&title["value"], &title["slot"]),
        (&json!("II. Adagio"), &json!(slot))
    );
    assert_eq!(title["runs"][0][3], "II. Adagio");
    assert!((starts(&e) - usual - 4.5).abs() < 0.001);
    ok(
        &mut e,
        json!({"op":"movement","bar":6,"pause":0,"numbers":false}),
    );
    assert_eq!(state(&mut e)["bars"][6]["number"], 7);
    assert!((starts(&e) - usual).abs() < 0.001);
    ok(&mut e, json!({"op":"undo"}));
    let mut again = reopened(&mut e);
    assert_eq!(found(&mut again, "movement"), found(&mut e, "movement"));
    // Mit seinem ersten Takt geht der Satz auf den nächsten über.
    ok(&mut e, json!({"op":"removebar","bar":6,"full":true}));
    assert_eq!(state(&mut e)["bars"][6]["number"], 1);
    ok(&mut e, json!({"op":"remove","id":title["id"]}));
    let now = state(&mut e);
    assert_eq!(
        (&now["bars"][6]["number"], &now["bars"][5]["line"]),
        (&json!(7), &json!("end"))
    );
}
/// MS-293: Wiederholung, Pedal, Tempowechsel und zwei Instrumente stehen in
/// der MIDI-Datei in der Reihenfolge des Spiels.
#[test]
fn ms293_midi_files_carry_everything_in_playing_order() {
    use velin_midi::Message;
    let mut e = new(4, "4/4", &["piano", "violoncello"]);
    for beat in 0..16 {
        put(&mut e, 0, beat * Q, beat as i32 % 7, -2);
        put(&mut e, 2, beat * Q, -7, -2);
    }
    for command in [
        json!({"op":"form","kind":"repeat","first":0,"last":1,"count":2}),
        json!({"op":"expression","staff":0,"slot":0,"end":3 * Q,"text":"pedal"}),
        json!({"op":"expression","staff":0,"slot":4 * Q,"end":5 * Q,"text":"pedal"}),
        json!({"op":"expression","staff":0,"slot":8 * Q,"text":"tempo 60"}),
        json!({"op":"expression","staff":0,"slot":0,"text":"tempo 120"}),
    ] {
        ok(&mut e, command);
    }
    let path = std::env::var_os("VELIN_MIDI").map_or_else(
        || std::env::temp_dir().join(format!("{}.mid", id().unwrap())),
        PathBuf::from,
    );
    ok(&mut e, json!({"op":"midi","path":path}));
    let file = velin_midi::File::read(&std::fs::read(&path).unwrap()).unwrap();
    if std::env::var_os("VELIN_MIDI").is_none() {
        std::fs::remove_file(path).unwrap();
    }
    let quarter = u64::from(file.division);
    // Das Tempo zählt gespielte Viertel: Takt 3 beginnt nach vier Takten.
    let tempi = file.tracks[0].iter().filter_map(|m| match m.1 {
        Message::Tempo(t) => Some((m.0 / quarter, t)),
        _ => None,
    });
    let tempi: Vec<_> = tempi.collect();
    assert_eq!(tempi, [(0, 500_000), (16, 1_000_000)]);
    let onsets = |track: usize| {
        let all = file.tracks[track].iter().filter_map(|m| match m.1 {
            Message::Note(_, pitch, 1..) => Some((m.0, pitch)),
            _ => None,
        });
        all.collect::<Vec<_>>()
    };
    let order = [0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7]
        .into_iter()
        .chain(8..16);
    let scale = [60, 62, 64, 65, 67, 69, 71];
    let wanted = order.enumerate();
    let wanted: Vec<_> = wanted
        .map(|(i, n)| (i as u64 * quarter, scale[n % 7]))
        .collect();
    assert_eq!(onsets(1), wanted);
    assert_eq!(onsets(2).len(), 24);
    assert!(onsets(2).iter().all(|n| n.1 == 48));
    // Zweimal zwei Pedale nur beim Klavier. Beim Wechsel hebt es sich, bevor
    // der neue Ton klingt, und senkt sich danach.
    let pedal = |track: usize| {
        let all = file.tracks[track].iter().filter_map(|m| match m.1 {
            Message::Control(_, 64, value) => Some((m.0 / quarter, value)),
            _ => None,
        });
        all.collect::<Vec<_>>()
    };
    let once = [(0, 127), (4, 0), (4, 127), (6, 0)];
    let again = once.map(|p| (p.0 + 8, p.1));
    assert_eq!(pedal(1), [once, again].concat());
    assert_eq!(pedal(2), []);
    let at = |wanted: &dyn Fn(&Message) -> bool| {
        let mut own = file.tracks[1].iter();
        own.position(|m| m.0 == 4 * quarter && wanted(&m.1))
            .unwrap()
    };
    let up = at(&|m| matches!(m, Message::Control(_, 64, 0)));
    let strike = at(&|m| matches!(m, Message::Note(_, _, 1..)));
    let down = at(&|m| matches!(m, Message::Control(_, 64, 127)));
    assert!(up < strike && strike < down);
    // Die Taste selbst geht am Ende ihres Notenwerts hoch.
    let release = file.tracks[1].iter().find_map(|m| match m.1 {
        Message::Note(_, 60, 0) => Some(m.0),
        _ => None,
    });
    assert!(release.unwrap() <= quarter);
}
/// MS-280: Ein Projekt mit Bildern und zwei Auszügen kommt ohne Netz und
/// ohne die ursprünglichen Dateien auf einem zweiten Rechner an.
#[test]
fn ms280_a_package_carries_pictures_and_excerpts() {
    let folder = std::env::temp_dir().join(id().unwrap().to_string());
    let files = drawings(&folder);
    let mut e = new(12, "4/4", &["violin", "violoncello"]);
    for bar in 0..12 {
        put(&mut e, 0, bar * 4 * Q, bar as i32 % 5, 0);
        put(&mut e, 1, bar * 4 * Q, -9, 0);
    }
    for (i, file) in files.iter().enumerate() {
        ok(
            &mut e,
            json!({"op":"frame","bar":4 * i,"kind":"above","size":10,"path":file}),
        );
    }
    // Jeder Auszug hat eine eigene Einrichtung.
    for part in 0..2 {
        ok(&mut e, json!({"op":"lens","part":part,"written":true}));
        ok(
            &mut e,
            json!({"op":"paging","size":if part == 0 { 80 } else { 120 }}),
        );
    }
    let seen = |e: &mut Editor| {
        let mut all = Vec::new();
        for part in [Value::Null, json!(0), json!(1)] {
            ok(
                e,
                json!({"op":"lens","part":part,"written":!part.is_null()}),
            );
            let now = state(e);
            all.push(json!([
                now["frame"]["page"],
                now["events"],
                now["marks"],
                now["bars"]
            ]));
        }
        ok(e, json!({"op":"lens","part":null,"written":false}));
        all
    };
    let own = seen(&mut e);
    assert_eq!(own[1][0]["size"], 80);
    assert_eq!(own[2][0]["size"], 120);
    let path = folder.join("Projekt.velin");
    ok(&mut e, json!({"op":"save","path":path}));
    for file in &files {
        std::fs::remove_file(file).unwrap();
    }
    // Der zweite Rechner kennt nur die eine Datei in einem anderen Ordner.
    let other = std::env::temp_dir().join(id().unwrap().to_string());
    std::fs::create_dir_all(&other).unwrap();
    std::fs::rename(&path, other.join("Kopie.velin")).unwrap();
    std::fs::remove_dir_all(&folder).unwrap();
    let mut again = Editor::new().unwrap();
    ok(
        &mut again,
        json!({"op":"open","path":other.join("Kopie.velin")}),
    );
    std::fs::remove_dir_all(&other).unwrap();
    assert_eq!(seen(&mut again), own);
    let bytes = |e: &Editor| {
        let all = e.session.document().resources.iter();
        let own = all.filter_map(|r| r.content.as_ref());
        let mut own: Vec<_> = own.map(|c| (c.name.clone(), c.bytes.clone())).collect();
        own.sort();
        own
    };
    assert_eq!(bytes(&again).len(), 3);
    assert_eq!(bytes(&again), bytes(&e));
}
/// MS-287: Zwei Stimmen, Quintole, Text, Gabel und Überbindung behalten auf
/// dem Weg durch MusicXML jeden Anker und jede rationale Dauer.
#[test]
fn ms287_musicxml_keeps_anchors_and_rational_lengths() {
    let mut e = new(3, "4/4", &["piano"]);
    for i in 0..5 {
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"voice":0,"slot":i * E * 4 / 5,"pitch":7 + i,"length":-3,"tuplet":[5,4]}),
        );
    }
    put(&mut e, 0, 2 * Q, 9, -1);
    put(&mut e, 0, 4 * Q, 9, -1);
    ok(
        &mut e,
        json!({"op":"tie","staff":0,"voice":0,"slot":2 * Q,"length":-1}),
    );
    for beat in 0..8 {
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"voice":1,"slot":beat * Q,"pitch":0,"length":-2}),
        );
    }
    write(&mut e, "text", 2 * Q, "dolce");
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":2 * Q,"text":"<"}),
    );
    // Alles Rationale aus dem Dokument selbst, ohne Umweg über das Raster.
    let content = |e: &Editor| {
        let score = &e.session.document().scores[0];
        let mut all = Vec::new();
        for (row, staff) in score.staves().enumerate() {
            for (bar, measure) in staff.measures.iter().enumerate() {
                for (voice, events) in measure.voices.voices.iter().enumerate() {
                    for event in events {
                        let ties = match &event.kind {
                            EventKind::Chord { heads } => heads
                                .iter()
                                .map(|h| {
                                    let tied = score.marks.iter().any(|m| {
                                        m.kind == MarkKind::Tie
                                            && matches!(m.anchor, MarkAnchor::TwoHeads { first, .. } if first == h.id())
                                    });
                                    (h.sounding.semitones(), tied)
                                })
                                .collect(),
                            _ => Vec::new(),
                        };
                        let ratio = event.tuplet_ids.iter().filter_map(|id| {
                            let own = score.tuplets.iter().find(|t| t.id() == *id)?;
                            Some((own.ratio, own.start.offset(), own.end.offset()))
                        });
                        let ratio: Vec<_> = ratio.collect();
                        all.push(format!(
                            "{row}/{bar}/{voice} {} {:?} {:?} {ties:?} {ratio:?}",
                            event.offset, event.base_value, event.dots
                        ));
                    }
                }
            }
        }
        all
    };
    let marks = |e: &mut Editor| {
        let all = state(e)["marks"].as_array().unwrap().clone();
        let own = all.iter().map(|m| {
            let part = |name: &str| m[name].to_string();
            [
                part("kind"),
                part("slot"),
                part("end"),
                part("staff"),
                part("value"),
            ]
            .join(" ")
        });
        // Die Reihenfolge im Speicher sagt nichts über die Musik.
        let mut own: Vec<_> = own.collect();
        own.sort();
        own
    };
    let path = std::env::temp_dir().join(format!("{}.musicxml", id().unwrap()));
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut again = Editor::new().unwrap();
    let report = ok(&mut again, json!({"op":"import","path":path}));
    std::fs::remove_file(&path).unwrap();
    assert_eq!(report["selection"]["report"], json!([]));
    let (own, back) = (content(&e), content(&again));
    assert!(own[1].contains("1/10"), "{own:#?}");
    assert_eq!(back, own);
    assert_eq!(marks(&mut again), marks(&mut e));
    assert!(marks(&mut e).len() >= 2);
    assert_eq!(events(&mut again, 0), events(&mut e, 0));
    // Und ein zweites Mal hinaus ergibt dieselbe Datei.
    let text = |e: &Editor| super::musicxml::export(e.session.document()).unwrap();
    assert_eq!(text(&again), text(&e));
}
/// Eine MusicXML-Datei im Ordner für Zwischenstände.
fn sheet_file(text: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("{}.musicxml", id().unwrap()));
    std::fs::write(&path, text).unwrap();
    path
}
/// MS-289: Dieselbe Datei kommt mit und ohne ihre Umbrüche herein.
#[test]
fn ms289_breaks_come_along_only_when_wanted() {
    let mut e = new(16, "4/4", &["piano"]);
    ok(
        &mut e,
        json!({"op":"breaks","list":[{"bar":3,"kind":"line"},{"bar":7,"kind":"page"}]}),
    );
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let take = |take: Value| {
        let mut own = Editor::new().unwrap();
        let mut wish = json!({"op":"import","path":path});
        if !take.is_null() {
            wish["take"] = take;
        }
        ok(&mut own, wish);
        let bars = state(&mut own)["bars"].as_array().unwrap().clone();
        let set = bars.iter().enumerate();
        let set = set.filter(|b| b.1["wrap"].is_string() && b.1["wrap"] != "free");
        let set: Vec<_> = set.map(|b| (b.0, b.1["wrap"].clone())).collect();
        (set, bars[3]["first"].clone(), bars[7]["first"].clone())
    };
    let own = vec![(3, json!("line")), (7, json!("page"))];
    assert_eq!(
        take(json!("breaks")),
        (own.clone(), json!(true), json!(true))
    );
    assert_eq!(take(Value::Null).0, own);
    let bare = take(json!("music"));
    assert_eq!(bare.0, []);
    assert_ne!((&bare.1, &bare.2), (&json!(true), &json!(true)));
    std::fs::remove_file(path).unwrap();
}
/// MS-290: Hälse, Lagen, Abstände und Umbrüche einer Vorlage gehen einzeln
/// zurück, die anderen Arten bleiben.
#[test]
fn ms290_each_kind_of_wish_resets_alone() {
    let tone = |step: &str, stem: &str| {
        format!(
            "<note><pitch><step>{step}</step><octave>5</octave></pitch><duration>1</duration>\
             <type>quarter</type><stem>{stem}</stem></note>"
        )
    };
    let words = "<direction><direction-type><words relative-x=\"15\" relative-y=\"-20\">dolce</words>\
                 </direction-type></direction>";
    let bar = |head: &str, body: &str| format!("<measure>{head}{body}</measure>");
    let four = ["C", "D", "E", "F"].map(|s| tone(s, "up")).concat();
    let time = "<attributes><divisions>1</divisions><time><beats>4</beats><beat-type>4</beat-type></time></attributes>";
    let text = format!(
        "<score-partwise><part-list><score-part id='P1'><part-name>Violine</part-name></score-part>\
         </part-list><part id='P1'>{}{}</part></score-partwise>",
        bar(time, &format!("{words}{four}")),
        bar("<print new-system='yes'/>", &four),
    );
    let path = sheet_file(&text);
    let mut e = Editor::new().unwrap();
    ok(&mut e, json!({"op":"import","path":path}));
    let wishes = |e: &mut Editor| ok(e, json!({"op":"wishes"}))["wishes"].clone();
    assert_eq!(
        wishes(&mut e),
        json!({"stems":0,"texts":0,"spaces":0,"breaks":1})
    );
    ok(&mut e, json!({"op":"import","path":path,"take":"look"}));
    std::fs::remove_file(path).unwrap();
    ok(
        &mut e,
        json!({"op":"room","kind":"note","staff":0,"slot":0,"to":300}),
    );
    let full = json!({"stems":8,"texts":1,"spaces":1,"breaks":1});
    assert_eq!(wishes(&mut e), full);
    let text = found(&mut e, "text")
        .into_iter()
        .chain(found(&mut e, "expression"));
    let part = format!("mark/{}", text.last().unwrap()["id"].as_str().unwrap());
    // 15 und 20 Zehntel nach rechts und unten.
    assert_eq!(state(&mut e)["placements"][&part], json!([150, 200]));
    let music = events(&mut e, 0);
    for class in ["stems", "texts", "spaces", "breaks"] {
        ok(&mut e, json!({"op":"clean","class":class}));
        let mut left = full.clone();
        left[class] = json!(0);
        assert_eq!(wishes(&mut e), left, "{class}");
        assert_eq!(events(&mut e, 0), music);
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(wishes(&mut e), full);
    }
    // Nur im zweiten Takt.
    ok(
        &mut e,
        json!({"op":"clean","class":"stems","first":1,"last":1}),
    );
    assert_eq!(wishes(&mut e)["stems"], 4);
}
/// MS-065: Namen und Tonumfang gehören dem Instrument.
#[test]
fn ms065_names_and_range_belong_to_the_instrument() {
    let mut e = new(24, "4/4", &["violin", "violoncello"]);
    ok(
        &mut e,
        json!({"op":"ensemble","action":"name","index":0,"name":"Solovioline","short":"Solo"}),
    );
    ok(
        &mut e,
        json!({"op":"ensemble","action":"range","index":0,"low":60,"high":72}),
    );
    put(&mut e, 0, 0, 7, -2);
    put(&mut e, 0, Q, 8, -2);
    put(&mut e, 0, 2 * Q, -1, -2);
    let beyond = |e: &mut Editor| -> Vec<Value> {
        let all = state(e)["events"].as_array().unwrap().clone();
        let own = all.iter().filter(|n| n["staff"] == 0);
        own.map(|n| n["beyond"].clone()).collect()
    };
    assert_eq!(beyond(&mut e)[..3], [json!(0), json!(2), json!(2)]);
    let mut again = reopened(&mut e);
    let own = state(&mut again);
    let staff = &own["frame"]["staves"][0];
    assert_eq!(
        (&staff["name"], &staff["short"]),
        (&json!("Solovioline"), &json!("Solo"))
    );
    let list = ok(&mut again, json!({"op":"instruments"}));
    assert_eq!(list["instruments"][0]["range"], json!([60, 72]));
    assert_eq!(beyond(&mut again)[..3], [json!(0), json!(2), json!(2)]);
    ok(
        &mut e,
        json!({"op":"ensemble","action":"range","index":0,"low":55,"high":100}),
    );
    assert_eq!(beyond(&mut e)[..3], [json!(0), json!(0), json!(0)]);
    let bad = json!({"op":"ensemble","action":"range","index":0,"low":80,"high":70});
    assert!(e.request(bad.to_string().as_bytes())["error"].is_string());
}
/// MS-066: Ein Klavier bekommt eine dritte, unabhängige Zeile.
#[test]
fn ms066_a_third_staff_stands_on_its_own() {
    let mut e = new(4, "4/4", &["piano", "violin"]);
    put(&mut e, 0, 0, 4, 0);
    put(&mut e, 1, 0, -7, 0);
    put(&mut e, 2, 0, 9, 0);
    ok(&mut e, json!({"op":"ensemble","action":"staff","index":0}));
    let staves = state(&mut e)["frame"]["staves"].as_array().unwrap().clone();
    let parts: Vec<_> = staves.iter().map(|s| s["parts"].clone()).collect();
    assert_eq!(parts, [3, 3, 3, 1]);
    put(&mut e, 2, 4 * Q, -5, 0);
    assert_eq!(events(&mut e, 0).len(), 1);
    assert_eq!(events(&mut e, 1).len(), 1);
    assert_eq!(events(&mut e, 2).len(), 1);
    // Die Geige rückt samt ihrer Note eine Zeile weiter.
    assert_eq!(events(&mut e, 3).len(), 1);
    assert_eq!(heard(&e).len(), 4);
    let mut again = reopened(&mut e);
    assert_eq!(events(&mut again, 2), events(&mut e, 2));
    // Auch MusicXML trägt drei Zeilen.
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut back = Editor::new().unwrap();
    ok(&mut back, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    for staff in 0..4 {
        assert_eq!(events(&mut back, staff), events(&mut e, staff));
    }
    write_on(&mut e, 2, 4 * Q, "sotto");
    ok(
        &mut e,
        json!({"op":"ensemble","action":"unstaff","index":0}),
    );
    assert_eq!(
        state(&mut e)["frame"]["staves"].as_array().unwrap().len(),
        3
    );
    assert_eq!(events(&mut e, 2).len(), 1);
    assert_eq!(heard(&e).len(), 3);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(heard(&e).len(), 4);
}
fn write_on(e: &mut Editor, staff: usize, slot: usize, text: &str) {
    ok(
        e,
        json!({"op":"text","kind":"text","staff":staff,"slot":slot,"text":text}),
    );
}
/// Vorzeichen einer Zeile vor einem Takt als Zeichen.
fn key_signs(e: &mut Editor, line: usize, bar: usize) -> Vec<String> {
    let bar = state(e)["bars"][bar].clone();
    let own = match bar["key_lines"].is_null() {
        true => bar["key_glyphs"].clone(),
        false => bar["key_lines"][line].clone(),
    };
    let all = own.as_array().unwrap().iter();
    all.map(|g| g[0].as_str().unwrap().to_owned()).collect()
}
const SHARP: &str = "\u{e262}";
const FLAT: &str = "\u{e260}";
/// MS-117: Nur die Oboe erhält eine eigene Tonart.
#[test]
fn ms117_a_local_key_stays_with_its_staff() {
    let mut e = new(8, "4/4", &["flute", "oboe", "bb-clarinet"]);
    ok(
        &mut e,
        json!({"op":"key","first":0,"last":7,"text":"F-Dur","notes":"keep"}),
    );
    ok(
        &mut e,
        json!({"op":"key","first":2,"last":4,"staff":1,"to":1,"text":"D-Dur","notes":"keep"}),
    );
    assert_eq!(key_signs(&mut e, 0, 0), [FLAT]);
    assert_eq!(key_signs(&mut e, 1, 0), [FLAT]);
    // Nur die Oboe löst auf und zeigt zwei Kreuze, danach wieder ein Be.
    assert_eq!(key_signs(&mut e, 0, 2), Vec::<String>::new());
    assert_eq!(key_signs(&mut e, 1, 2), ["\u{e261}", SHARP, SHARP]);
    assert_eq!(key_signs(&mut e, 1, 5), ["\u{e261}", "\u{e261}", FLAT]);
    let names = state(&mut e)["bars"][2]["key_names"].clone();
    assert_eq!(names, json!(["F-Dur", "D-Dur", "F-Dur"]));
    // Dieselbe Stufe F klingt in der Oboe als Fis.
    for staff in 0..3 {
        put(&mut e, staff, 8 * Q, 3, -2);
    }
    let mut tones: Vec<_> = heard(&e).iter().map(|n| n.midi).collect();
    tones.sort_unstable();
    assert_eq!(tones, [65, 65, 66]);
    let shows = |e: &mut Editor| -> Vec<Vec<String>> {
        let bars = [0, 2, 5].iter().flat_map(|&b| (0..3).map(move |s| (s, b)));
        let bars: Vec<_> = bars.collect();
        bars.into_iter().map(|(s, b)| key_signs(e, s, b)).collect()
    };
    let before = shows(&mut e);
    let mut again = reopened(&mut e);
    assert_eq!(shows(&mut again), before);
    // Auch MusicXML trägt die eigene Tonart, samt transponierender Klarinette.
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut back = Editor::new().unwrap();
    ok(&mut back, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(shows(&mut back), before);
    let line = |e: &Editor| {
        heard(e)
            .iter()
            .map(|n| (n.start, n.midi))
            .collect::<Vec<_>>()
    };
    assert_eq!(line(&back), line(&e));
    // Geschrieben hat die Klarinette zwei Kreuze mehr, hier also eines.
    ok(&mut e, json!({"op":"lens","part":null,"written":true}));
    assert_eq!(key_signs(&mut e, 2, 0), [SHARP]);
    assert_eq!(key_signs(&mut e, 1, 2), ["\u{e261}", SHARP, SHARP]);
    ok(&mut e, json!({"op":"lens","part":null,"written":false}));
    // Mitgenommen werden nur die Noten der Oboe.
    ok(
        &mut e,
        json!({"op":"key","first":2,"last":4,"staff":1,"text":"E-Dur","notes":"up"}),
    );
    let mut tones: Vec<_> = heard(&e).iter().map(|n| n.midi).collect();
    tones.sort_unstable();
    assert_eq!(tones, [65, 65, 68]);
    // Zurück bis vor die drei Noten.
    for _ in 0..4 {
        ok(&mut e, json!({"op":"undo"}));
    }
    // Ein gelöschter Takt ändert die Tonarten rechts davon nicht.
    ok(&mut e, json!({"op":"removebar","bar":2}));
    let names = state(&mut e)["bars"][2]["key_names"].clone();
    assert_eq!(names, json!(["F-Dur", "D-Dur", "F-Dur"]));
}
/// MS-118: Atonal und frei zusammengesetzt, beide verschieden von C-Dur.
#[test]
fn ms118_open_and_custom_signatures_differ_from_c_major() {
    let mut e = new(6, "4/4", &["violin", "bb-clarinet"]);
    let key = |e: &mut Editor, first: usize, text: &str| {
        ok(
            e,
            json!({"op":"key","first":first,"last":5,"text":text,"notes":"keep"}),
        )
    };
    key(&mut e, 1, "atonal");
    key(&mut e, 3, "fis b");
    let names = |e: &mut Editor| -> Vec<Value> {
        let bars = state(e)["bars"].as_array().unwrap().clone();
        bars.iter().map(|b| b["key_name"].clone()).collect()
    };
    let all = [
        "C-Dur",
        "Atonal",
        "Atonal",
        "Vorzeichen Fis B",
        "Vorzeichen Fis B",
        "Vorzeichen Fis B",
    ];
    assert_eq!(names(&mut e), all);
    assert_eq!(key_signs(&mut e, 0, 3), [SHARP, FLAT]);
    // Die Eingabe folgt beiden Zeichen: F, H und C.
    for (i, pitch) in [3, 6, 7].into_iter().enumerate() {
        put(&mut e, 0, 12 * Q + i * Q, pitch, -2);
    }
    let tones = |e: &Editor| heard(e).iter().map(|n| n.midi).collect::<Vec<_>>();
    assert_eq!(tones(&e), [66, 70, 72]);
    assert!(drawn_signs(&mut e).is_empty());
    // Die geschriebene Klarinette: Gis und C statt Fis und B, atonal ohne Zeichen.
    ok(&mut e, json!({"op":"lens","part":null,"written":true}));
    assert_eq!(key_signs(&mut e, 1, 0), [SHARP, SHARP]);
    assert_eq!(key_signs(&mut e, 1, 1), ["\u{e261}", "\u{e261}"]);
    assert_eq!(key_signs(&mut e, 1, 3), [SHARP, SHARP]);
    ok(&mut e, json!({"op":"lens","part":null,"written":false}));
    let mut again = reopened(&mut e);
    assert_eq!(names(&mut again), all);
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("<mode>none</mode>") && text.contains("<key-step>F</key-step>"));
    let mut back = Editor::new().unwrap();
    ok(&mut back, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(names(&mut back), all);
    assert_eq!(tones(&back), [66, 70, 72]);
    // Auch Doppelzeichen stehen in der gewählten Reihenfolge.
    key(&mut e, 4, "heses cisis es");
    assert_eq!(
        key_signs(&mut e, 0, 4),
        ["\u{e261}", "\u{e264}", "\u{e263}", FLAT]
    );
    for bad in ["fis fis", "xis", "c"] {
        let wish = json!({"op":"key","first":0,"last":0,"text":bad,"notes":"keep"});
        assert!(
            e.request(wish.to_string().as_bytes())["error"].is_string(),
            "{bad}"
        );
    }
}
/// Vorzeichen vor Noten in der ersten Zeile.
fn drawn_signs(e: &mut Editor) -> Vec<String> {
    let view = state(e);
    let count = view["bars"].as_array().unwrap().len();
    let plans = view["plans"].as_array().unwrap()[..count].iter();
    let glyphs = plans.flat_map(|p| p["glyphs"].as_array().unwrap().clone());
    let names = glyphs.map(|g| g[0].as_str().unwrap().to_owned());
    names
        .filter(|g| ("\u{e260}".."\u{e265}").contains(&g.as_str()))
        .collect()
}
/// MS-064: Ein Tempo steht über Holz und Streichern und bleibt ein Zeichen.
#[test]
fn ms064_one_tempo_stands_above_several_groups() {
    let mut e = new(8, "4/4", &["flute", "oboe", "violin", "violoncello"]);
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"text":"tempo 96"}),
    );
    ok(
        &mut e,
        json!({"op":"keep","index":2,"on":true,"above":true}),
    );
    let tempo = |e: &mut Editor| found(e, "tempo");
    let both = tempo(&mut e);
    let rows: Vec<_> = both.iter().map(|m| m["staff"].clone()).collect();
    assert_eq!(rows, [0, 2]);
    assert_eq!(both[0]["id"], both[1]["id"]);
    assert_ne!(both[0]["y"], Value::Null);
    // Eine Änderung trifft beide, gespielt wird nur ein Tempo.
    ok(
        &mut e,
        json!({"op":"expression","staff":2,"slot":0,"text":"tempo 60"}),
    );
    let both = tempo(&mut e);
    assert_eq!(both.len(), 2);
    assert!(both.iter().all(|m| m["value"] == "60"), "{both:?}");
    let marks = &e.session.document().scores[0].marks;
    let count = |k: MarkKind| marks.iter().filter(|m| m.kind == k).count();
    assert_eq!(count(MarkKind::Tempo), 1);
    // Im Auszug der Geige steht es einmal, nach dem Öffnen wieder zweimal.
    ok(&mut e, json!({"op":"lens","part":2,"written":false}));
    assert_eq!(tempo(&mut e).len(), 1);
    ok(&mut e, json!({"op":"lens","part":null,"written":false}));
    let mut again = reopened(&mut e);
    assert_eq!(tempo(&mut again).len(), 2);
    ok(
        &mut e,
        json!({"op":"keep","index":2,"on":false,"above":true}),
    );
    assert_eq!(tempo(&mut e).len(), 1);
}
/// MS-081: Ein Text löst sich im Auszug und folgt danach wieder der Partitur.
#[test]
fn ms081_a_text_leaves_the_score_position_and_returns() {
    let mut e = new(4, "4/4", &["flute", "violin"]);
    put(&mut e, 1, 0, 4, -2);
    write_on(&mut e, 1, 0, "dolce");
    let id = found(&mut e, "text")[0]["id"].as_str().unwrap().to_owned();
    let part = format!("mark/{id}");
    let lens = |e: &mut Editor, part: Value| {
        ok(e, json!({"op":"lens","part":part,"written":false}));
    };
    let at = |e: &mut Editor| state(e)["placements"][&part].clone();
    let place = |e: &mut Editor, x: i32| {
        ok(e, json!({"op":"place","part":part,"x":x,"y":0}));
    };
    place(&mut e, 100);
    lens(&mut e, json!(1));
    assert_eq!(at(&mut e), json!([100, 0]));
    assert_eq!(state(&mut e)["unlinked"], json!([]));
    // Gelöst bleibt der Text stehen, auch wenn die Partitur sich ändert.
    ok(&mut e, json!({"op":"place","part":part,"link":false}));
    assert_eq!(at(&mut e), json!([100, 0]));
    lens(&mut e, Value::Null);
    place(&mut e, 250);
    lens(&mut e, json!(1));
    assert_eq!(at(&mut e), json!([100, 0]));
    place(&mut e, -300);
    assert_eq!(at(&mut e), json!([-300, 0]));
    assert_eq!(state(&mut e)["unlinked"], json!([part]));
    lens(&mut e, Value::Null);
    assert_eq!(at(&mut e), json!([250, 0]));
    lens(&mut e, json!(1));
    ok(&mut e, json!({"op":"place","part":part,"link":true}));
    assert_eq!(at(&mut e), json!([250, 0]));
    lens(&mut e, Value::Null);
    place(&mut e, 40);
    lens(&mut e, json!(1));
    assert_eq!(at(&mut e), json!([40, 0]));
}
/// MS-082: Zwei von drei Auszügen teilen einen Stil.
#[test]
fn ms082_two_of_three_parts_share_a_style() {
    let mut e = new(4, "4/4", &["flute", "oboe", "violin"]);
    let lens = |e: &mut Editor, part: usize| {
        ok(e, json!({"op":"lens","part":part,"written":false}));
    };
    let size = |e: &mut Editor, part: usize| {
        lens(e, part);
        let page = state(e)["frame"]["page"].clone();
        (page["size"].as_i64().unwrap(), page["style"].clone())
    };
    lens(&mut e, 0);
    ok(&mut e, json!({"op":"share","name":"Stimmen"}));
    ok(&mut e, json!({"op":"share","name":"Stimmen","part":1}));
    ok(&mut e, json!({"op":"paging","size":120}));
    assert_eq!(size(&mut e, 0), (120, json!("Stimmen")));
    assert_eq!(size(&mut e, 1), (120, json!("Stimmen")));
    assert_eq!(size(&mut e, 2), (100, Value::Null));
    let mut again = reopened(&mut e);
    assert_eq!(size(&mut again, 1), (120, json!("Stimmen")));
    // Gelöst behält ein Auszug sein Aussehen und folgt nicht mehr.
    ok(&mut e, json!({"op":"share","name":null,"part":1}));
    lens(&mut e, 0);
    ok(&mut e, json!({"op":"paging","size":90}));
    assert_eq!(size(&mut e, 0).0, 90);
    assert_eq!(size(&mut e, 1), (120, Value::Null));
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(size(&mut e, 0).0, 120);
    ok(&mut e, json!({"op":"lens","part":null,"written":false}));
    assert_eq!(state(&mut e)["frame"]["page"]["size"], 100);
}
/// MS-083: Ein Bogen über mehrere Systeme behält im Auszug gültige Enden.
#[test]
fn ms083_a_long_slur_shortens_inside_a_part() {
    let mut e = new(12, "4/4", &["flute", "violin"]);
    for bar in 0..12 {
        put(&mut e, 1, bar * 4 * Q, 4, 0);
    }
    ok(&mut e, json!({"op":"lens","part":1,"written":false}));
    paging(&mut e, json!({"bars":4}));
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"voice":0,"slot":0,"end":11 * 4 * Q,"text":"bogen"}),
    );
    let ends = |e: &Editor| {
        let score = &e.session.document().scores[0];
        let known: Vec<_> = score.staves().nth(1).unwrap().measures.iter().collect();
        let own = score.marks.iter().filter(|m| m.kind == MarkKind::Slur);
        let bars = own.map(|m| {
            let MarkAnchor::EventRange { first, last } = m.anchor else {
                panic!("{:?}", m.anchor)
            };
            [first, last].map(|id| {
                let has = |m: &&StaffMeasure| {
                    let mut all = m.voices.voices.iter().flatten();
                    all.any(|e| e.id() == id)
                };
                known.iter().position(has).unwrap()
            })
        });
        bars.collect::<Vec<_>>()
    };
    assert_eq!(ends(&e), [[0, 11]]);
    let row = |e: &mut Editor, bar: usize| state(e)["bars"][bar]["row"].clone();
    assert_ne!(row(&mut e, 0), row(&mut e, 11));
    let id = found(&mut e, "slur")[0]["id"].clone();
    let bow = |e: &mut Editor, wish: Value| {
        let mut own = wish;
        (own["op"], own["id"]) = ("bow".into(), id.clone());
        ok(e, own);
    };
    bow(&mut e, json!({"bars":-6}));
    assert_eq!(ends(&e), [[0, 5]]);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(ends(&e), [[0, 11]]);
    bow(&mut e, json!({"by":-6}));
    assert_eq!(ends(&e), [[0, 5]]);
    bow(&mut e, json!({"by":-20}));
    assert_eq!(ends(&e), [[0, 1]]);
    ok(&mut e, json!({"op":"undo"}));
    let mut again = reopened(&mut e);
    ok(&mut again, json!({"op":"lens","part":1,"written":false}));
    assert_eq!(ends(&again), [[0, 5]]);
    assert_eq!(found(&mut again, "slur").len(), 1);
}
/// MS-090: Ein freier Takt aus neun Vierteln, danach geht es gebunden weiter.
#[test]
fn ms090_a_free_bar_lasts_exactly_its_nine_quarters() {
    let mut e = new(4, "4/4", &["violin"]);
    ok(
        &mut e,
        json!({"op":"meter","first":1,"last":1,"text":"9/4 frei"}),
    );
    let bars = state(&mut e)["bars"].clone();
    assert_eq!(bars[1]["ticks"], 9 * Q);
    assert_eq!(
        (&bars[1]["face"], &bars[1]["changed"]),
        (&json!(""), &json!(false))
    );
    assert_eq!(bars[2]["start"], (4 + 9) * Q);
    assert_eq!(
        (&bars[2]["face"], &bars[2]["changed"]),
        (&Value::Null, &json!(true))
    );
    for beat in 0..9 {
        put(&mut e, 0, (4 + beat) * Q, 4, -2);
    }
    put(&mut e, 0, 13 * Q, 7, -2);
    let starts: Vec<_> = heard(&e).iter().map(|n| n.start).collect();
    // Zehn gleiche Schritte, der letzte fällt auf den gebundenen Takt.
    assert_eq!(starts.len(), 10);
    assert!(
        starts
            .windows(2)
            .all(|w| w[1] - w[0] == starts[1] - starts[0])
    );
    let mut again = reopened(&mut e);
    assert_eq!(state(&mut again)["bars"][1]["face"], "");
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut back = Editor::new().unwrap();
    ok(&mut back, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(state(&mut back)["bars"][1]["face"], "");
    assert_eq!(heard(&back).len(), 10);
}
/// MS-093: Das Druckbild einer Taktart ändert keine Einsatzzeit.
#[test]
fn ms093_a_printed_meter_moves_no_onset() {
    let mut e = new(3, "5/8", &["violin"]);
    for i in 0..5 {
        put(&mut e, 0, i * E, 4, -3);
    }
    let sound = |e: &Editor| {
        heard(e)
            .iter()
            .map(|n| (n.start, n.end))
            .collect::<Vec<_>>()
    };
    let before = sound(&e);
    for (text, face) in [("5/8 als 3+2/8", "3+2/8"), ("5/8 als 5", "5")] {
        ok(&mut e, json!({"op":"meter","first":0,"last":2,"text":text}));
        let bar = state(&mut e)["bars"][0].clone();
        assert_eq!(
            (&bar["face"], &bar["changed"]),
            (&json!(face), &json!(true))
        );
        assert_eq!(
            (&bar["numerator"], &bar["ticks"]),
            (&json!(5), &json!(5 * E))
        );
        if face.contains('+') {
            assert_eq!(bar["groups"], json!([3 * E, 2 * E]));
        }
        assert_eq!(sound(&e), before);
    }
    for bad in ["5/8 als x", "5/8 als 3+/8", "5/8 als "] {
        let wish = json!({"op":"meter","first":0,"last":0,"text":bad});
        assert!(
            e.request(wish.to_string().as_bytes())["error"].is_string(),
            "{bad}"
        );
    }
}
/// MS-096: Groß je Gruppe und in einem Instrument unsichtbar, überall gilt
/// dasselbe Metrum.
#[test]
fn ms096_large_and_hidden_meters_share_one_time() {
    let mut e = new(4, "3/4", &["flute", "oboe", "violin"]);
    let start = |e: &mut Editor| state(e)["bars"][0]["columns"][0][1].as_f64().unwrap();
    let small = start(&mut e);
    ok(&mut e, json!({"op":"paging","large":1}));
    ok(
        &mut e,
        json!({"op":"keep","index":1,"on":true,"meterless":true}),
    );
    assert!(start(&mut e) > small);
    let mut again = reopened(&mut e);
    for e in [&mut e, &mut again] {
        let view = state(e);
        assert_eq!(view["frame"]["page"]["large"], 1);
        let rows = view["frame"]["staves"].as_array().unwrap();
        let hidden: Vec<_> = rows.iter().map(|r| r["meterless"] == true).collect();
        assert_eq!(hidden, [false, true, false]);
        assert_eq!(view["bars"][1]["start"], 3 * Q);
    }
}
/// MS-126: Formnoten und Buchstaben ändern nur die Köpfe.
#[test]
fn ms126_shapes_and_letters_keep_every_pitch() {
    let mut e = new(4, "4/4", &["violin"]);
    ok(
        &mut e,
        json!({"op":"key","first":0,"last":3,"text":"B-Dur","notes":"keep"}),
    );
    // Tonleiter vom kleinen B aufwärts.
    for (i, pitch) in (-1..7).enumerate() {
        put(&mut e, 0, i * Q, pitch, -2);
    }
    let tones = |e: &Editor| heard(e).iter().map(|n| n.midi).collect::<Vec<_>>();
    let scale = tones(&e);
    let heads = |e: &mut Editor| {
        let plans = state(e)["plans"].as_array().unwrap()[..2].to_vec();
        let all = plans
            .iter()
            .flat_map(|p| p["glyphs"].as_array().unwrap().clone());
        let all = all.map(|g| g[0].as_str().unwrap().chars().next().unwrap());
        all.filter(|c| {
            ('\u{e0a0}'..='\u{e0ff}').contains(c) || ('\u{e150}'..='\u{e1cf}').contains(c)
        })
        .map(u32::from)
        .collect::<Vec<_>>()
    };
    assert_eq!(scale, [58, 60, 62, 63, 65, 67, 69, 70]);
    assert_eq!(heads(&mut e), [0xe0a4; 8]);
    ok(&mut e, json!({"op":"paging","heads":1}));
    // Do Dreieck, Re Mond, Mi Raute, Fa halbes Dreieck, So rund, La Quadrat,
    // Ti Fächer.
    let shapes = [
        0xe1bb, 0xe1bd, 0xe1b9, 0xe1b5, 0xe1b1, 0xe1b3, 0xe1bf, 0xe1bb,
    ];
    assert_eq!(heads(&mut e), shapes);
    assert_eq!(tones(&e), scale);
    ok(&mut e, json!({"op":"paging","heads":2}));
    // B C D Es F G A B: das deutsche B ist das erniedrigte H.
    let letters = [4, 7, 10, 12, 16, 19, 1, 4].map(|i| 0xe196 + i);
    assert_eq!(heads(&mut e), letters);
    assert_eq!(tones(&e), scale);
    assert_eq!(heads(&mut reopened(&mut e)), letters);
}
/// MS-127: Der Ambitus folgt der geänderten Spitzennote.
#[test]
fn ms127_the_ambitus_follows_the_highest_note() {
    let mut e = new(4, "4/4", &["violin", "bb-clarinet"]);
    for (i, pitch) in [1, 4, 11, 6].into_iter().enumerate() {
        put(&mut e, 0, i * Q, pitch, -2);
    }
    let range = |e: &mut Editor| {
        let own = ok(e, json!({"op":"ambitus"}))["ambitus"].clone();
        assert_eq!(own.as_array().unwrap().len(), 1);
        (own[0]["low"].clone(), own[0]["high"].clone())
    };
    assert_eq!(range(&mut e), (json!("D4"), json!("G5")));
    ok(
        &mut e,
        json!({"op":"move","staff":0,"slot":2 * Q,"pitch":11,"delta":1}),
    );
    assert_eq!(range(&mut e), (json!("D4"), json!("A5")));
    let part = ok(&mut e, json!({"op":"ambitus","from":0,"to":2 * Q}));
    assert_eq!(part["ambitus"][0]["high"], "G4");
}
/// MS-143: Ein Bogen von der oberen in die untere Klavierzeile.
#[test]
fn ms143_a_slur_reaches_the_other_staff() {
    let mut e = new(12, "4/4", &["piano"]);
    put(&mut e, 0, 8 * Q, 9, -2);
    put(&mut e, 1, 11 * Q, -5, -2);
    ok(
        &mut e,
        json!({"op":"insert","staff":1,"voice":1,"slot":11 * Q,"pitch":-9,"length":-2}),
    );
    ok(
        &mut e,
        json!({"op":"span","staff":0,"voice":0,"slot":8 * Q,"to":1,"to_voice":1,"last":11 * Q}),
    );
    let anchor = |e: &Editor| {
        let marks = &e.session.document().scores[0].marks;
        marks
            .iter()
            .find(|m| m.kind == MarkKind::Slur)
            .unwrap()
            .anchor
    };
    let before = anchor(&e);
    let drop = |e: &mut Editor| {
        let slur = found(e, "slur")[0].clone();
        let arcs = slur["arcs"].as_array().unwrap().clone();
        (arcs.len(), arcs.last().unwrap()[4].as_f64().unwrap())
    };
    // Kürzen endet hinter dem Anfang, auch in der anderen Zeile.
    ok(
        &mut e,
        json!({"op":"insert","staff":1,"voice":1,"slot":4 * Q,"pitch":-9,"length":-2}),
    );
    let slur = found(&mut e, "slur")[0]["id"].clone();
    ok(&mut e, json!({"op":"bow","id":slur,"by":-1}));
    // Eine Notenänderung lässt ihn stehen.
    assert_eq!(anchor(&e), before);
    ok(&mut e, json!({"op":"undo"}));
    // Das Ende liegt eine Zeile tiefer als die obere Mittellinie.
    let (arcs, end) = drop(&mut e);
    assert_eq!(arcs, 1);
    assert!(end > 80., "{end}");
    ok(
        &mut e,
        json!({"op":"breaks","list":[{"bar":2,"kind":"line"}]}),
    );
    ok(&mut e, json!({"op":"extend","after":0,"count":2}));
    assert_eq!(anchor(&e), before);
    assert!(drop(&mut e).1 > 80.);
    assert_eq!(heard(&e).len(), 3);
    let mut again = reopened(&mut e);
    assert_eq!(anchor(&again), before);
    assert!(drop(&mut again).1 > 80.);
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut back = Editor::new().unwrap();
    ok(&mut back, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert!(drop(&mut back).1 > 80.);
}
/// MS-060: Zwei Zeichen verschiedener Größe bekommen gemeinsam 90 %.
#[test]
fn ms060_two_sizes_become_one_and_return() {
    let mut e = new(4, "4/4", &["violin"]);
    put(&mut e, 0, 0, 4, 0);
    write(&mut e, "text", 0, "dolce");
    write(&mut e, "text", 4 * Q, "cantabile");
    let marks = found(&mut e, "text");
    let [one, two] = [0, 1].map(|i| format!("mark/{}", marks[i]["id"].as_str().unwrap()));
    let size = |part: &str, size: u16| json!({"op":"place","part":part,"size":size});
    let all = |e: &mut Editor| state(e)["placements"].clone();
    ok(&mut e, json!({"op":"place","part":one,"x":30,"y":-40}));
    ok(&mut e, size(&one, 120));
    ok(&mut e, size(&two, 70));
    let before = json!({one.as_str():[30,-40,120],two.as_str():[0,0,70]});
    assert_eq!(all(&mut e), before);
    ok(
        &mut e,
        json!({"op":"each","list":[size(&one, 90),size(&two, 90)]}),
    );
    let both = json!({one.as_str():[30,-40,90],two.as_str():[0,0,90]});
    assert_eq!(all(&mut e), both);
    assert_eq!(all(&mut reopened(&mut e)), both);
    // Ein Rückgängig stellt beide Größen her.
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(all(&mut e), before);
    // 100 % hinterlässt keinen Eintrag, die Lage bleibt.
    ok(&mut e, size(&one, 100));
    ok(&mut e, size(&two, 100));
    assert_eq!(all(&mut e), json!({one.as_str():[30,-40]}));
    assert!(e.request(size(&one, 5).to_string().as_bytes())["error"].is_string());
}
/// MS-059: Fermate auf einer Note und auf der Pause eines leeren Takts.
#[test]
fn ms059_a_fermata_holds_a_note_and_an_empty_bar() {
    let mut e = new(3, "4/4", &["violin"]);
    put(&mut e, 0, 0, 4, -2);
    put(&mut e, 0, 8 * Q, 4, -2);
    let last = |e: &Editor| heard(e).last().unwrap().start;
    let plain = last(&e);
    say(&mut e, 0, "fermate 150%");
    let held = last(&e);
    assert!(held > plain);
    // Irgendwo im leeren Takt gesetzt, gehört sie zu seiner Pause.
    say(&mut e, 6 * Q, "fermate 150%");
    assert!(last(&e) > held);
    let marks = found(&mut e, "fermata");
    let slots: Vec<_> = marks.iter().map(|m| m["slot"].clone()).collect();
    assert_eq!(slots, [json!(0), json!(4 * Q)]);
    // Sie steht über der Mitte des Takts.
    let bar = state(&mut e)["bars"][1].clone();
    let [left, right] = ["left", "right"].map(|k| bar[k].as_f64().unwrap());
    let x = marks[1]["x"].as_f64().unwrap();
    assert!(
        (x - f64::midpoint(left, right)).abs() < 0.2 * (right - left),
        "{x}"
    );
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut back = Editor::new().unwrap();
    ok(&mut back, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    let again = found(&mut back, "fermata");
    let again: Vec<_> = again.iter().map(|m| m["slot"].clone()).collect();
    assert_eq!(again, slots);
}
/// MS-070: Ab Takt 3 spielt die Flöte Piccolo.
#[test]
fn ms070_a_flute_turns_to_piccolo() {
    let mut e = new(4, "4/4", &["flute", "bb-clarinet"]);
    for bar in 0..4 {
        put(&mut e, 0, bar * 4 * Q, 7, 0);
        put(&mut e, 1, bar * 4 * Q, 2, 0);
    }
    let keys = |e: &Editor| -> Vec<_> {
        let notes = heard(e).into_iter();
        notes
            .map(|n| (n.midi, n.channel, n.color.program))
            .collect()
    };
    let before = keys(&e);
    ok(
        &mut e,
        json!({"op":"switch","staff":0,"slot":9 * Q,"profile":"piccolo"}),
    );
    let after = keys(&e);
    // Die Tonhöhen bleiben, der Klang wechselt in Takt 3.
    for (old, new) in before.iter().zip(&after) {
        assert_eq!((old.0, old.1), (new.0, new.1));
    }
    let flute = |list: &[(u8, u16, Option<u8>)]| -> Vec<_> {
        list.iter().filter(|n| n.1 == 0).map(|n| n.2).collect()
    };
    assert_eq!(flute(&after), [None, None, Some(72), Some(72)]);
    let height = |e: &mut Editor, bar: usize| {
        let events = state(e)["events"].as_array().unwrap().clone();
        let own = |v: &&Value| v["staff"] == 0 && v["slot"] == json!(bar * 4 * Q);
        events.iter().find(own).unwrap()["pitches"][0]
            .as_i64()
            .unwrap()
    };
    // Piccolo klingt eine Oktave höher, als es geschrieben ist.
    let heights: Vec<_> = (0..4).map(|b| height(&mut e, b)).collect();
    assert_eq!(heights, [7, 7, 0, 0]);
    let label = found(&mut e, "switch");
    assert_eq!(
        (&label[0]["value"], &label[0]["slot"]),
        (&json!("Piccoloflöte"), &json!(8 * Q))
    );
    // Neue Noten klingen in der Lage des gespielten Instruments.
    ok(
        &mut e,
        json!({"op":"erase","staff":0,"slot":12 * Q,"pitch":0}),
    );
    put(&mut e, 0, 12 * Q, 0, 0);
    assert_eq!(keys(&e), after);
    // Eine Notenfolge über den Wechsel hinweg behält beim Kopieren ihren Klang.
    ok(
        &mut e,
        json!({"op":"copy","staff":0,"slot":4 * Q,"last":8 * Q}),
    );
    for slot in [0, 4 * Q] {
        ok(
            &mut e,
            json!({"op":"erase","staff":0,"slot":slot,"pitch":0}),
        );
        ok(
            &mut e,
            json!({"op":"erase","staff":0,"slot":slot,"pitch":0}),
        );
    }
    ok(&mut e, json!({"op":"paste","staff":0,"slot":0}));
    assert_eq!(keys(&e), after);
    // Klarinette in B wechselt nach A, die geschriebene Ansicht folgt.
    ok(&mut e, json!({"op":"lens","written":true}));
    let written = |e: &mut Editor| {
        let bars = state(e)["bars"].clone();
        [0, 3].map(|b| bars[b]["staves"][1]["now"]["fifths"].clone())
    };
    assert_eq!(written(&mut e), [json!(2), json!(2)]);
    ok(
        &mut e,
        json!({"op":"switch","staff":1,"slot":12 * Q,"profile":"a-clarinet"}),
    );
    assert_eq!(written(&mut e), [json!(2), json!(-3)]);
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, json!({"op":"lens","written":false}));
    for file in [true, false] {
        let path = sheet_file("");
        ok(&mut e, json!({"op":"musicxml","path":path}));
        let mut back = if file {
            reopened(&mut e)
        } else {
            let mut own = Editor::new().unwrap();
            ok(&mut own, json!({"op":"import","path":path}));
            own
        };
        std::fs::remove_file(path).unwrap();
        assert_eq!(keys(&back), after, "{file}");
        assert_eq!(height(&mut back, 2), 0);
        let label = found(&mut back, "switch");
        assert_eq!(label.len(), 1);
        assert_eq!(label[0]["profile"], "piccolo");
    }
    // Zurück und wieder vor.
    let id = found(&mut e, "switch")[0]["id"].clone();
    ok(&mut e, json!({"op":"remove","id":id}));
    assert_eq!(
        keys(&e).iter().map(|n| n.0).collect::<Vec<_>>(),
        before.iter().map(|n| n.0).collect::<Vec<_>>()
    );
    assert_eq!(height(&mut e, 2), 7);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(height(&mut e, 2), 0);
    // Am Anfang tauscht das ganze Stück, auch Name und Schlüssel.
    ok(
        &mut e,
        json!({"op":"switch","staff":1,"slot":0,"profile":"violoncello"}),
    );
    let list = ok(&mut e, json!({"op":"instruments"}))["instruments"].clone();
    assert_eq!(list[1]["long"], "Violoncello");
    // Takte löschen, einfügen und umrechnen lassen den Wechsel am Taktstrich.
    ok(&mut e, json!({"op":"removebar","bar":1,"full":true}));
    assert_eq!(found(&mut e, "switch")[0]["slot"], json!(4 * Q));
    ok(&mut e, json!({"op":"removebar","bar":1,"full":true}));
    assert_eq!(found(&mut e, "switch")[0]["slot"], json!(4 * Q));
    assert_eq!(height(&mut e, 1), 0);
    let joined = e.request(br#"{"op":"joinbars","bar":0}"#);
    assert!(joined["error"].as_str().unwrap().contains("wechselt"));
}
/// MS-272: Pizzicato ab Takt 3, arco ab 5, auch beim Einstieg in Takt 4.
#[test]
fn ms272_a_written_technique_sounds() {
    let mut e = new(6, "4/4", &["violin"]);
    for bar in 0..6 {
        put(&mut e, 0, bar * 4 * Q, 4, 0);
    }
    write(&mut e, "text", 8 * Q, "pizz.");
    write(&mut e, "text", 16 * Q, "arco");
    let programs = |start: usize| -> Vec<_> {
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, start, 1., None).unwrap();
        line.notes.iter().map(|n| n.color.program).collect()
    };
    let (bow, pluck) = (None, Some(45));
    assert_eq!(programs(0), [bow, bow, pluck, pluck, bow, bow]);
    assert_eq!(programs(12 * Q), [pluck, bow, bow]);
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(text.contains("<sound pizzicato=\"yes\"/>") && text.contains("pizzicato=\"no\""));
    // Im MIDI wechselt das Programm, die Töne bleiben beim Import eine Stimme.
    let path = std::env::temp_dir().join(format!("{}.mid", id().unwrap()));
    ok(&mut e, json!({"op":"midi","path":path}));
    let bytes = std::fs::read(&path).unwrap();
    let programs: Vec<_> = bytes
        .windows(2)
        .filter(|w| w[0] == 0xC0 && matches!(w[1], 40 | 45))
        .map(|w| w[1])
        .collect();
    assert_eq!(programs, [40, 45, 40]);
    let mut back = Editor::new().unwrap();
    ok(&mut back, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    let list = ok(&mut back, json!({"op":"instruments"}))["instruments"].clone();
    assert_eq!(
        (list.as_array().unwrap().len(), &list[0]["profile"]),
        (1, &json!("violin"))
    );
}
/// MS-273: Dämpfer und Spielweise an einer Marke, ihr Druck ist verborgen.
#[test]
fn ms273_a_hidden_mark_keeps_its_sound() {
    let mut e = new(2, "4/4", &["violin"]);
    put(&mut e, 0, 0, 4, 0);
    put(&mut e, 0, 4 * Q, 4, 0);
    write(&mut e, "text", 4 * Q, "con sord., pizz.");
    let mark = found(&mut e, "text")[0].clone();
    assert_eq!(mark["technique"], "gezupft, mit Dämpfer");
    let last = |e: &Editor| heard(e).last().unwrap().color;
    let both = last(&e);
    assert!(both.muted && both.program == Some(45));
    ok(
        &mut e,
        json!({"op":"voicing","id":mark["id"],"hidden":true}),
    );
    let mut again = reopened(&mut e);
    for e in [&mut e, &mut again] {
        assert_eq!(found(e, "text")[0]["hidden"], true);
        assert_eq!(last(e), both);
    }
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut back = Editor::new().unwrap();
    ok(&mut back, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(found(&mut back, "text")[0]["hidden"], true);
    assert_eq!(last(&back), both);
    ok(
        &mut e,
        json!({"op":"voicing","id":mark["id"],"silent":true}),
    );
    assert_eq!(last(&e), velin_playback::Color::default());
    // Gedämpft klingt leiser, und zwar vor allem in der Höhe.
    let power = |e: &Editor| {
        let mut player = e.player(4 * Q, 1., None, true, Guests::default()).unwrap();
        let mut sound = vec![0.; 48_000];
        player.render(&mut sound);
        sound.iter().map(|x| f64::from(x * x)).sum::<f64>()
    };
    let open = power(&e);
    ok(
        &mut e,
        json!({"op":"voicing","id":mark["id"],"silent":false}),
    );
    assert!(power(&e) < 0.8 * open);
}
/// MS-279: Kammerton 442 Hz und eine ungleichstufige Stimmung.
#[test]
fn ms279_the_tuning_is_measurable() {
    let mut e = new(1, "4/4", &["violin"]);
    // Frequenz aus den Nulldurchgängen einer Sekunde reinen Tons.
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
    let cents = |a: f64, b: f64| 1200. * (a / b).log2();
    assert!((hertz(&mut e, 5) - 440.).abs() < 0.1);
    ok(&mut e, json!({"op":"tuning","reference":4420}));
    assert!((hertz(&mut e, 5) - 442.).abs() < 0.1);
    ok(&mut e, json!({"op":"tuning","temperament":"werckmeister"}));
    let (a, c) = (hertz(&mut e, 5), hertz(&mut e, 7));
    assert!((a - 442.).abs() < 0.1);
    // Kleine Terz A–C nach Werckmeister III: 1200 − 888,27 = 311,73 Cent.
    assert!((cents(c, a) - 311.73).abs() < 0.5, "{}", cents(c, a));
    let again = reopened(&mut e);
    let own = again.mixer().unwrap()["tuning"].clone();
    assert_eq!(
        (&own["reference"], &own["temperament"]),
        (&json!(4420), &json!("werckmeister"))
    );
    let bad = e.request(br#"{"op":"tuning","reference":300}"#);
    assert!(bad["error"].is_string());
}
/// Zahlen einer Tabulaturzeile je Takt als Text und Saite ab 1.
fn frets(e: &mut Editor, line: usize, bar: usize) -> Vec<(String, usize)> {
    let view = e.snapshot().unwrap();
    let bars = view["bars"].as_array().unwrap().len();
    let rule = view["bars"][bar]["rules"][line].clone();
    let own = view["plans"][bars * line + bar]["numbers"].clone();
    let own = own.as_array().cloned().unwrap_or_default().into_iter();
    own.map(|n| {
        let near = |l: &Value| (l.as_f64().unwrap() - n[2].as_f64().unwrap()).abs() < 0.1;
        let string = rule[2].as_array().unwrap().iter().position(near).unwrap();
        (n[0].as_str().unwrap().to_owned(), string + 1)
    })
    .collect()
}
fn guitar(count: usize) -> Editor {
    let mut e = new(count, "4/4", &["guitar-nylon"]);
    ok(
        &mut e,
        json!({"op":"ensemble","action":"couple","index":0,"tab":true}),
    );
    e
}
fn fret(e: &mut Editor, slot: usize, string: usize, fret: u8) {
    ok(
        e,
        json!({"op":"fret","staff":1,"slot":slot,"string":string,"fret":fret,"length":-2}),
    );
}
fn keys(e: &Editor) -> Vec<u8> {
    heard(e).iter().map(|n| n.midi).collect()
}
fn at(text: &str, string: usize) -> (String, usize) {
    (text.to_owned(), string)
}
/// MS-071: Schlagwerk ab Takt 4 einlinig, ab Takt 8 wieder fünflinig.
#[test]
fn ms071_the_lines_change_and_return() {
    let mut e = new(9, "4/4", &["drumset", "piano"]);
    for bar in 0..9 {
        put(&mut e, 0, bar * 4 * Q, 5, -2);
        put(&mut e, 1, bar * 4 * Q, 0, -2);
    }
    let sound = keys(&e);
    let columns = |e: &mut Editor| -> Vec<_> {
        let bars = state(e)["bars"].as_array().unwrap().clone();
        bars.iter().map(|b| b["columns"].clone()).collect()
    };
    let before = columns(&mut e);
    ok(
        &mut e,
        json!({"op":"rule","staff":0,"slot":12 * Q,"last":28 * Q - 1,"lines":1}),
    );
    let lines = |e: &mut Editor| -> Vec<_> {
        let bars = state(e)["bars"].as_array().unwrap().clone();
        let count = |b: &Value| b["rules"][0][2].as_array().unwrap().len();
        bars.iter().map(count).collect()
    };
    assert_eq!(lines(&mut e), [5, 5, 5, 1, 1, 1, 1, 5, 5]);
    assert_eq!(columns(&mut e), before);
    assert_eq!(keys(&e), sound);
    // Das Klavier darunter behält seine fünf Linien.
    assert_eq!(
        state(&mut e)["bars"][4]["rules"][1][2]
            .as_array()
            .unwrap()
            .len(),
        5
    );
    let mut again = reopened(&mut e);
    assert_eq!(lines(&mut again), [5, 5, 5, 1, 1, 1, 1, 5, 5]);
    // Beim Löschen rückt der Wechsel auf den nächsten Takt.
    ok(&mut e, json!({"op":"removebar","bar":3,"full":true}));
    assert_eq!(lines(&mut e), [5, 5, 5, 1, 1, 1, 5, 5]);
    ok(&mut e, json!({"op":"undo"}));
    // Eingefügte Takte gehören zum Bereich davor.
    ok(&mut e, json!({"op":"extend","after":4,"count":1}));
    assert_eq!(lines(&mut e), [5, 5, 5, 1, 1, 1, 1, 1, 5, 5]);
    // MusicXML nennt die Linienzahl an denselben Stellen.
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut back = Editor::new().unwrap();
    ok(&mut back, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(lines(&mut back), [5, 5, 5, 1, 1, 1, 1, 1, 5, 5]);
}
/// MS-182: Drei Linien mit eigenem Abstand, zweimal verwendet.
#[test]
fn ms182_a_staff_of_three_wide_lines() {
    let mut e = new(2, "4/4", &["violin", "viola"]);
    put(&mut e, 0, 0, 8, -2);
    let wish = |staff: usize| json!({"op":"rule","staff":staff,"slot":0,"lines":3,"spacing":150});
    ok(&mut e, wish(0));
    ok(&mut e, wish(1));
    let mut again = reopened(&mut e);
    let view = again.snapshot().unwrap();
    for line in 0..2 {
        assert_eq!(
            view["bars"][0]["rules"][line],
            json!([-1.5, 1.5, [-1.5, 0., 1.5], 0])
        );
    }
    // Ein Kopf auf der oberen Linie wandert mit ihr nach außen.
    let glyphs = view["plans"][0]["glyphs"].as_array().unwrap();
    let head = glyphs.iter().find(|g| g[0] == "\u{e0a4}").unwrap();
    assert_eq!(head[2], -1.5);
    assert!(e.request(br#"{"op":"rule","staff":0,"slot":0,"lines":0}"#)["error"].is_string());
}
/// MS-067: Eine gekoppelte Zeile zeigt dieselben Noten und klingt nicht mit.
#[test]
fn ms067_a_coupled_staff_is_the_same_music() {
    let mut e = new(2, "4/4", &["violin"]);
    put(&mut e, 0, 0, 4, 0);
    ok(&mut e, json!({"op":"ensemble","action":"couple","index":0}));
    let pitches = |e: &mut Editor| -> Vec<_> {
        let events = state(e)["events"].as_array().unwrap().clone();
        events
            .iter()
            .map(|v| (v["staff"].clone(), v["pitches"][0].clone()))
            .collect()
    };
    assert_eq!(
        pitches(&mut e),
        [(json!(0), json!(4)), (json!(1), json!(4))]
    );
    ok(
        &mut e,
        json!({"op":"move","staff":1,"slot":0,"pitch":4,"delta":2}),
    );
    assert_eq!(
        pitches(&mut e),
        [(json!(0), json!(6)), (json!(1), json!(6))]
    );
    assert_eq!(keys(&e), [71]);
    put(&mut e, 1, 4 * Q, 0, 0);
    assert_eq!(keys(&e), [71, 60]);
    // Ein eigener Schlüssel ändert nur die Ansicht der zweiten Zeile.
    ok(
        &mut e,
        json!({"op":"clef","staff":1,"slot":0,"text":"bass"}),
    );
    assert_eq!(keys(&reopened(&mut e)), [71, 60]);
    ok(
        &mut e,
        json!({"op":"ensemble","action":"unstaff","index":0}),
    );
    assert_eq!(keys(&e), [71, 60]);
}
/// MS-183 bis MS-186: Tabulatur, Bundzahlen, Saitenwechsel und Stil.
#[test]
fn ms183_ms184_ms185_ms186_numbers_on_strings() {
    let mut e = guitar(2);
    // Leere hohe E-Saite, klingend E4, geschrieben eine Oktave höher.
    ok(
        &mut e,
        json!({"op":"insert","staff":0,"slot":0,"pitch":9,"length":-2}),
    );
    assert_eq!(frets(&mut e, 1, 0), [at("0", 1)]);
    assert_eq!(keys(&e), [64]);
    fret(&mut e, Q, 1, 12);
    assert_eq!(frets(&mut e, 1, 0), [at("0", 1), at("12", 1)]);
    assert_eq!(keys(&e), [64, 76]);
    // E4 von der leeren ersten auf den fünften Bund der zweiten Saite.
    let move_to = |by: i32| json!({"op":"string","staff":1,"slot":0,"pitch":9,"by":by});
    ok(&mut e, move_to(1));
    assert_eq!(frets(&mut e, 1, 0), [at("5", 2), at("12", 1)]);
    assert_eq!(keys(&e), [64, 76]);
    assert!(
        e.request(move_to(-2).to_string().as_bytes())
            .get("error")
            .is_none()
    );
    ok(&mut e, move_to(1));
    // Ein Akkord nimmt freie Saiten, dieselbe Saite wird ersetzt.
    fret(&mut e, 2 * Q, 2, 1);
    fret(&mut e, 2 * Q, 3, 0);
    fret(&mut e, 2 * Q, 2, 3);
    assert_eq!(frets(&mut e, 1, 0)[2..].len(), 2);
    assert_eq!(keys(&e)[2..], [55, 62]);
    let plan = |e: &mut Editor| e.snapshot().unwrap()["plans"][2].clone();
    let before = frets(&mut e, 1, 0);
    // Reine Zahlen kennen weder Hals noch Pause.
    let stems = |plan: &Value| {
        let lines = plan["lines"].as_array().unwrap().iter();
        lines.filter(|l| l[0] == l[2]).count()
    };
    let plain = plan(&mut e);
    assert_eq!(
        (stems(&plain), plain["glyphs"].as_array().unwrap().len()),
        (0, 0)
    );
    ok(
        &mut e,
        json!({"op":"rule","staff":1,"slot":0,"rhythm":true}),
    );
    let full = plan(&mut e);
    assert_eq!(
        (stems(&full), full["glyphs"].as_array().unwrap().len()),
        (3, 1)
    );
    assert_eq!(frets(&mut e, 1, 0), before);
    assert_eq!(frets(&mut reopened(&mut e), 1, 0), before);
    // Über die Datei für andere Programme bleiben Saite und Bund erhalten.
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(text.contains("<string>2</string>") && text.contains("<fret>5</fret>"));
}
/// Eine Tabulatur ohne Notenzeile zeigt den Rhythmus unter den Saiten.
#[test]
fn a_lone_tablature_shows_its_rhythm() {
    let mut e = new(2, "4/4", &["electric-guitar-tablature"]);
    let own = state(&mut e)["frame"]["staves"][0]["tab"].clone();
    assert_eq!(own["rhythm"], true);
    let eighth = Q / 2;
    let write = |e: &mut Editor, slot: usize, length: i32, value: u8| {
        ok(
            e,
            json!({"op":"fret","staff":0,"slot":slot,"length":length,"string":4,"fret":value}),
        );
    };
    for i in 0..4 {
        write(&mut e, i * eighth, -3, 9);
    }
    write(&mut e, 2 * Q, -1, 7);
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"text":"staccato"}),
    );
    ok(
        &mut e,
        json!({"op":"tie","staff":0,"slot":2 * eighth,"length":-3}),
    );
    let plan = |e: &mut Editor| e.snapshot().unwrap()["plans"][0].clone();
    let full = plan(&mut e);
    let bars = state(&mut e)["bars"].clone();
    let bottom = bars[0]["rules"][0][1].as_f64().unwrap();
    let number = |v: &Value| v.as_f64().unwrap();
    let lines: Vec<_> = full["lines"].as_array().unwrap().iter().collect();
    // Fünf Hälse beginnen unter der tiefsten Saite, der letzte ist kurz.
    let mut stems: Vec<_> = lines.iter().filter(|l| l[0] == l[2]).collect();
    stems.sort_by(|a, b| number(&a[0]).total_cmp(&number(&b[0])));
    assert_eq!(stems.len(), 5);
    assert!(stems.iter().all(|l| number(&l[1]) > bottom));
    let long = |l: &Value| number(&l[3]) - number(&l[1]);
    assert!(stems[..4].iter().all(|l| long(l) > 2.5));
    assert!((1. ..2.).contains(&long(stems[4])));
    // Ein waagerechter Balken je Zählzeitpaar.
    let beams: Vec<_> = lines.iter().filter(|l| number(&l[4]) > 0.4).collect();
    assert!(!beams.is_empty() && beams.iter().all(|l| l[1] == l[3]));
    // Der Punkt steht über den Saiten, der Haltebogen zwischen den Zahlen.
    let glyphs = full["glyphs"].as_array().unwrap();
    assert!(glyphs.iter().any(|g| number(&g[2]) < -bottom));
    assert_eq!(full["curves"].as_array().unwrap().len(), 1);
    let texts = full["numbers"].as_array().unwrap().iter();
    let texts: Vec<_> = texts.map(|n| n[0].clone()).collect();
    assert_eq!(texts, ["9", "9", "9", "9", "7"]);
    // Ohne Rhythmus steht der gehaltene Ton in Klammern.
    let end = state(&mut e)["end"].as_u64().unwrap();
    ok(
        &mut e,
        json!({"op":"rule","staff":0,"slot":0,"last":end - 1,"rhythm":false}),
    );
    let plain = plan(&mut e);
    assert!(plain["numbers"].to_string().contains("(9)"));
    assert_eq!(plain["curves"], json!([]));
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(plan(&mut e), full);
    assert_eq!(plan(&mut reopened(&mut e)), full);
}
/// MS-187 und MS-188: Kapodaster mit und ohne verschobene Bundzahlen.
#[test]
fn ms187_ms188_a_capo_keeps_the_sound() {
    let mut e = guitar(1);
    fret(&mut e, 0, 1, 2);
    fret(&mut e, Q, 2, 5);
    let sound = keys(&e);
    assert_eq!(sound, [66, 64]);
    let height = |e: &mut Editor| state(e)["events"][0]["pitches"][0].clone();
    let sounding = height(&mut e);
    ok(&mut e, json!({"op":"strings","staff":1,"capo":2}));
    assert_eq!(keys(&e), sound);
    assert_eq!(frets(&mut e, 1, 0), [at("0", 1), at("3", 2)]);
    // Klingende Ansicht wie zuvor, gegriffene einen Ganzton tiefer.
    assert_eq!(height(&mut e), sounding);
    ok(&mut e, json!({"op":"lens","written":true}));
    assert_eq!(
        height(&mut e).as_i64().unwrap(),
        sounding.as_i64().unwrap() - 1
    );
    ok(&mut e, json!({"op":"lens","written":false}));
    // Ohne Verschiebung stehen wieder die ursprünglichen Zahlen da.
    ok(&mut e, json!({"op":"strings","staff":1,"fixed":true}));
    assert_eq!(frets(&mut e, 1, 0), [at("2", 1), at("5", 2)]);
    let mut again = reopened(&mut e);
    assert_eq!(frets(&mut again, 1, 0), [at("2", 1), at("5", 2)]);
    assert_eq!(keys(&again), sound);
}
/// MS-189: Die tiefe E-Saite auf D, alle anderen bleiben.
#[test]
fn ms189_drop_d_moves_one_string() {
    let mut e = guitar(2);
    for (i, string) in (1..=6).enumerate() {
        fret(&mut e, i * Q, string, 0);
    }
    assert_eq!(keys(&e), [64, 59, 55, 50, 45, 40]);
    let open = [64, 59, 55, 50, 45, 38];
    ok(
        &mut e,
        json!({"op":"strings","staff":1,"open":open,"keep_frets":true}),
    );
    assert_eq!(keys(&e), open);
    assert_eq!(frets(&mut e, 1, 1)[1], at("0", 6));
    ok(&mut e, json!({"op":"undo"}));
    // Ohne diesen Wunsch bleibt der Klang und der Bund folgt.
    ok(&mut e, json!({"op":"strings","staff":1,"open":open}));
    assert_eq!(keys(&e), [64, 59, 55, 50, 45, 40]);
    assert_eq!(frets(&mut e, 1, 1)[1], at("2", 6));
    fret(&mut e, 6 * Q, 6, 0);
    assert_eq!(keys(&reopened(&mut e)).last(), Some(&38));
}
/// Eine fremde Datei mit Noten und Tabulatur klingt nicht doppelt.
#[test]
fn a_foreign_tablature_is_coupled_again() {
    let note = |staff: u8, more: &str| {
        format!(
            "<note><pitch><step>E</step><octave>4</octave></pitch><duration>4</duration><voice>{staff}</voice><type>whole</type><staff>{staff}</staff>{more}</note>"
        )
    };
    let place = "<notations><technical><string>2</string><fret>5</fret></technical></notations>";
    let text = format!(
        "<score-partwise version=\"4.0\"><part-list><score-part id=\"P1\"><part-name>Gitarre</part-name></score-part></part-list><part id=\"P1\"><measure number=\"1\"><attributes><divisions>1</divisions><time><beats>4</beats><beat-type>4</beat-type></time><staves>2</staves><clef number=\"1\"><sign>G</sign><line>2</line></clef><clef number=\"2\"><sign>TAB</sign></clef></attributes>{}<backup><duration>4</duration></backup>{}</measure></part></score-partwise>",
        note(1, place),
        note(2, place)
    );
    let path = sheet_file(&text);
    let mut e = Editor::new().unwrap();
    let reply = ok(&mut e, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert!(reply.to_string().contains("Tabulatur neu"), "{reply}");
    assert_eq!(keys(&e), [64]);
    assert_eq!(frets(&mut e, 1, 0), [at("5", 2)]);
}
fn over(e: &mut Editor, slot: usize, end: usize, text: &str) {
    ok(
        e,
        json!({"op":"expression","staff":0,"slot":slot,"end":end,"text":text}),
    );
}
/// Kurve des ersten Tons an sieben Stellen.
fn pulled(e: &Editor) -> Vec<f64> {
    let bend = heard(e)[0].bend.unwrap();
    (0..=6).map(|k| bend.at(f64::from(k) / 6.)).collect()
}
/// Zeichen einer Art in der Zeile der Noten und der Tabulatur.
fn both(e: &mut Editor, kind: &str) -> (Vec<Value>, Vec<Value>) {
    let all = found(e, kind).into_iter();
    all.partition(|m| m["staff"] == 0)
}
/// MS-192: 5–7–5 auf einer Saite, erst Aufschlag, dann Abzug.
#[test]
fn ms192_hammer_and_pull_show_their_direction() {
    let mut e = guitar(1);
    for (i, own) in [5, 7, 5].into_iter().enumerate() {
        fret(&mut e, i * Q, 2, own);
    }
    over(&mut e, 0, 2 * Q, "hammer");
    let mut again = reopened(&mut e);
    let (notes, tab) = both(&mut again, "hammer");
    for own in [notes, tab] {
        let text: Vec<_> = own.iter().map(|m| m["runs"][0][3].clone()).collect();
        assert_eq!(text, ["H", "P"]);
        assert!(own.iter().all(|m| m["arcs"].as_array().unwrap().len() == 1));
    }
    // Der gebundene Ton ist leiser und schließt ohne Lücke an.
    let sound = heard(&e);
    assert!(sound[1].velocity < sound[0].velocity);
    assert!(sound[0].end >= sound[1].start && sound[1].end >= sound[2].start);
    // Auf verschiedenen Saiten geht es nicht.
    fret(&mut e, 3 * Q, 5, 3);
    let wrong = json!({"op":"expression","staff":0,"slot":2 * Q,"end":3 * Q,"text":"hammer"});
    let reply = e.request(wrong.to_string().as_bytes());
    assert!(reply["error"].as_str().unwrap().contains("derselben Saite"));
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches("<hammer-on").count(), 2, "{text}");
    assert_eq!(text.matches("<pull-off").count(), 2);
    let mut other = Editor::new().unwrap();
    ok(&mut other, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(both(&mut other, "hammer").0.len(), 2);
}
/// MS-193: Die Linie eines Slides endet immer an ihrer Zielnote.
#[test]
fn ms193_slides_follow_their_target() {
    let mut e = guitar(1);
    for (i, own) in [5, 9, 3].into_iter().enumerate() {
        fret(&mut e, i * Q, 3, own);
    }
    over(&mut e, 0, 2 * Q, "slide");
    let lines = |e: &mut Editor| {
        let (notes, tab) = both(e, "glissando");
        assert_eq!((notes.len(), tab.len()), (2, 2));
        let of = |m: &Value| m["strokes"][0].clone();
        let slope = |l: &Value| l[4].as_f64().unwrap() - l[2].as_f64().unwrap();
        assert!(tab.iter().map(of).all(|l| l[3].as_f64() > l[1].as_f64()));
        let notes: Vec<_> = notes.iter().map(of).collect();
        let tab: Vec<_> = tab.iter().map(of).collect();
        // Nach oben fällt die Höhe auf der Seite, nach unten steigt sie.
        assert!(slope(&notes[0]) < 0. && slope(&notes[1]) > 0.);
        assert!(slope(&tab[0]) < 0. && slope(&tab[1]) > 0.);
        notes[0][4].as_f64().unwrap()
    };
    let before = lines(&mut e);
    let steps: Vec<_> = heard(&e).iter().map(|n| n.glide).collect();
    assert_eq!(steps, [4, -6, 0]);
    ok(
        &mut e,
        json!({"op":"move","staff":0,"slot":Q,"pitch":11,"delta":1}),
    );
    let mut again = reopened(&mut e);
    assert!(lines(&mut again) < before);
    assert!(heard(&again)[0].glide > 4);
}
/// MS-194: Beide Flageoletts bleiben in beiden Zeilen unterscheidbar.
#[test]
fn ms194_two_kinds_of_harmonics() {
    let mut e = guitar(1);
    fret(&mut e, 0, 1, 12);
    fret(&mut e, Q, 1, 7);
    fret(&mut e, 2 * Q, 1, 5);
    say(&mut e, 0, "flageolett natürlich");
    say(&mut e, Q, "flageolett natürlich");
    say(&mut e, 2 * Q, "flageolett künstlich");
    let mut e = reopened(&mut e);
    let (notes, tab) = both(&mut e, "harmonic");
    for own in [notes, tab] {
        let text: Vec<_> = own.iter().map(|m| m["runs"][0][3].clone()).collect();
        assert_eq!(text, ["N.H.", "N.H.", "A.H."]);
    }
    let own = frets(&mut e, 1, 0);
    assert_eq!(own, [at("‹12›", 1), at("‹7›", 1), at("‹5›", 1)]);
    // Leere E-Saite 64: Oktave, Duodezime, Griff plus Oktave.
    assert_eq!(keys(&e), [76, 83, 81]);
    fret(&mut e, 3 * Q, 1, 6);
    let wrong = json!({"op":"expression","staff":0,"slot":3 * Q,"text":"flageolett natürlich"});
    assert!(e.request(wrong.to_string().as_bytes())["error"].is_string());
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut other = Editor::new().unwrap();
    ok(&mut other, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(keys(&other)[..3], [76, 83, 81]);
}
/// MS-195: Die Linie überspannt zwei Griffe, das Hebelzeichen nur einen.
#[test]
fn ms195_a_barre_spans_two_grips() {
    let mut e = guitar(1);
    for slot in [0, Q] {
        for string in 1..=3 {
            fret(&mut e, slot, string, 5);
        }
    }
    over(&mut e, 0, Q, "barré 5");
    say(&mut e, 0, "symbol hebel");
    let mut e = reopened(&mut e);
    // Gleichmäßige Spalten stehen nur mit Anfang und Ende da.
    let columns = state(&mut e)["bars"][0]["columns"].clone();
    let x = |i: usize| columns[i][1].as_f64().unwrap();
    let second = x(0) + (x(1) - x(0)) / 4.;
    let line = found(&mut e, "line");
    assert_eq!(line.len(), 1);
    assert!(line[0].to_string().contains("B V"), "{}", line[0]);
    let own = line[0]["strokes"][0].clone();
    let ends: Vec<_> = own
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_f64)
        .collect();
    assert!(ends.iter().any(|&end| end > second), "{own} {columns}");
    let sign = found(&mut e, "symbol");
    assert_eq!(sign.len(), 1);
    let at = sign[0]["runs"][0][0].as_f64().unwrap();
    assert!(at < second - 5., "{at} {columns}");
}
/// MS-196: Halb- und Ganzton hinauf und zurück auf null.
#[test]
fn ms196_bends_reach_their_height_and_return() {
    for (text, cents, label) in [("bend 1/2 zurück", 100., "½"), ("bend 1 zurück", 200., "1")] {
        let mut e = guitar(1);
        fret(&mut e, 0, 2, 7);
        say(&mut e, 0, text);
        let mut again = reopened(&mut e);
        let curve = pulled(&again);
        assert_eq!(curve.iter().copied().fold(0., f64::max), cents);
        assert_eq!((curve[0], curve[6]), (0., 0.));
        let (notes, tab) = both(&mut again, "bend");
        assert_eq!((notes.len(), tab.len()), (1, 1));
        assert_eq!(tab[0]["runs"][0][3], label);
        assert_eq!(state(&mut again)["events"][0]["signs"], json!([text]));
        let path = sheet_file("");
        ok(&mut e, json!({"op":"musicxml","path":path}));
        let mut other = Editor::new().unwrap();
        ok(&mut other, json!({"op":"import","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!(pulled(&other), curve);
        // Dieselbe Angabe noch einmal nimmt sie weg.
        say(&mut e, 0, text);
        assert!(heard(&e)[0].bend.is_none());
    }
}
/// MS-197: Der vorgezogene Ton beginnt 200 Cent über seiner Grundhöhe.
#[test]
fn ms197_a_prebend_starts_above() {
    let mut e = guitar(1);
    fret(&mut e, 0, 2, 7);
    say(&mut e, 0, "prebend 1 zurück");
    let curve = pulled(&reopened(&mut e));
    assert_eq!((curve[0], curve[6]), (200., 0.));
    // Die MIDI-Datei trägt dieselbe Kurve als Tonhöhenbeugung.
    let path = std::env::temp_dir().join(format!("{}.mid", id().unwrap()));
    ok(&mut e, json!({"op":"midi","path":path}));
    let file = velin_midi::File::read(&std::fs::read(&path).unwrap()).unwrap();
    std::fs::remove_file(path).unwrap();
    let all = file.tracks.iter().flatten();
    let bends: Vec<_> = all
        .filter_map(|(_, m)| match m {
            velin_midi::Message::Bend(_, value) => Some(*value),
            _ => None,
        })
        .collect();
    assert_eq!((bends[0], bends.last()), (1365, Some(&0)));
}
/// MS-294: Silben einer KAR-Datei stehen unter der Melodie, nicht unter der Begleitung.
#[test]
fn ms294_karaoke_syllables_find_their_notes() {
    use velin_midi::{File, Message, Track};
    let q = 480;
    let text = |time: u64, text: &str| (time, Message::Text(false, text.into()));
    let head: Track = vec![text(0, "@KMIDI KARAOKE FILE")];
    let words: Track = vec![
        text(0, "@LDE"),
        text(0, "@TAm See"),
        text(0, "@TA. Bach"),
        text(0, "\\Mor"),
        text(q + 7, "gen"),
        text(2 * q, " licht"),
        text(4 * q, "/am"),
        text(5 * q - 9, " See"),
        text(30 * q, " fern"),
    ];
    let tones = |channel: u8, list: &[(u64, u64, u8)]| -> Track {
        let all = list.iter().flat_map(|(from, to, pitch)| {
            [
                (*from, Message::Note(channel, *pitch, 80)),
                (*to, Message::Note(channel, *pitch, 0)),
            ]
        });
        let mut all: Vec<_> = all.collect();
        all.sort_by_key(|e| e.0);
        all
    };
    // „licht“ wird über zwei Töne gehalten, die Begleitung spielt Achtel.
    let melody = tones(
        3,
        &[
            (0, q, 72),
            (q, 2 * q, 74),
            (2 * q, 3 * q, 76),
            (3 * q, 4 * q, 74),
            (4 * q, 5 * q, 72),
            (5 * q, 8 * q, 71),
        ],
    );
    let eighths: Vec<_> = (0..16)
        .map(|i| (i * q / 2, (i + 1) * q / 2, 48 + (i % 3) as u8))
        .collect();
    let file = File {
        division: 480,
        tracks: vec![head, words, tones(0, &eighths), melody],
    };
    let path = std::env::temp_dir().join(format!("{}.kar", id().unwrap()));
    std::fs::write(&path, file.write()).unwrap();
    let (mut e, report) = foreign(&path, musicxml::Take::default()).unwrap();
    let view = ok(&mut e, json!({"op":"state"}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(
        (&view["title"], &view["author"]),
        (&json!("Am See"), &json!("A. Bach"))
    );
    assert_eq!(report, ["Silben ohne passenden Ton: 1"]);
    let score = &e.session.document().scores[0];
    let grid = TickGrid::new(score).unwrap();
    let mut found = Vec::new();
    // Das Klavier der Begleitung belegt die Zeilen 0 und 1.
    for staff in 0..3 {
        for (bar, measure) in score.staff_at(staff).unwrap().measures.iter().enumerate() {
            for event in measure.voices.voices.iter().flatten() {
                for mark in &score.marks {
                    let own = mark.anchor
                        == MarkAnchor::Event {
                            event_id: event.id(),
                        };
                    if let (true, MarkParameters::Lyric(s)) = (own, &mark.parameters) {
                        let at = grid.bounds()[bar] + TickGrid::ticks(event.offset).unwrap();
                        found.push((staff, at / Q, s.text.clone(), s.hyphen, s.extend));
                    }
                }
            }
        }
    }
    found.sort();
    let expected = [
        (2, 0, "Mor", true, false),
        (2, 1, "gen", false, false),
        (2, 2, "licht", false, true),
        (2, 4, "am", false, false),
        (2, 5, "See", false, false),
    ];
    assert_eq!(
        found,
        expected.map(|f| (f.0, f.1, f.2.to_owned(), f.3, f.4))
    );
}
/// MS-198: Der Hebel senkt den Ton und gibt ihn wieder frei.
#[test]
fn ms198_a_dive_returns() {
    let mut e = guitar(1);
    fret(&mut e, 0, 2, 7);
    say(&mut e, 0, "dive 2");
    let mut again = reopened(&mut e);
    let curve = pulled(&again);
    assert_eq!(curve.iter().copied().fold(0., f64::min), -400.);
    assert_eq!((curve[0], curve[6]), (0., 0.));
    let (notes, tab) = both(&mut again, "dive");
    assert_eq!((notes.len(), tab.len()), (1, 1));
    assert_eq!(notes[0]["runs"][0][3], tab[0]["runs"][0][3]);
    say(&mut e, 0, "dive 2 hinab");
    assert_eq!(pulled(&e)[6], -400.);
}
fn grip(e: &mut Editor, slot: usize, text: &str) {
    ok(e, json!({"op":"grip","staff":0,"slot":slot,"text":text}));
}
fn grip_texts(e: &mut Editor) -> Vec<String> {
    let all = found(e, "grip").into_iter();
    all.map(|m| m["value"].as_str().unwrap().to_owned())
        .collect()
}
/// MS-190: Leere und gedämpfte Saiten, Barré, Finger und Startbund.
#[test]
fn ms190_a_diagram_keeps_every_detail() {
    let mut e = guitar(2);
    let all = [
        "x32010 finger 032010",
        "x-10-12-12-12-10 ab 9 barré 10 finger 012341",
    ];
    for (i, text) in all.iter().enumerate() {
        grip(&mut e, i * 4 * Q, text);
    }
    let mut again = reopened(&mut e);
    assert_eq!(grip_texts(&mut again), all);
    let own = found(&mut again, "grip");
    let parts = &own[1]["grip"];
    assert_eq!(parts["strings"], json!([null, 10, 12, 12, 12, 10]));
    assert_eq!(
        (&parts["start"], &parts["barres"]),
        (&json!(9), &json!([10]))
    );
    let glyphs = |m: &Value, text: &str| {
        let runs = m["runs"].as_array().unwrap().iter();
        runs.filter(|r| r[3] == text).count()
    };
    assert_eq!(glyphs(&own[0], "\u{E859}"), 1);
    assert_eq!(glyphs(&own[0], "\u{E85A}"), 2);
    assert_eq!((glyphs(&own[1], "IX"), glyphs(&own[1], "4")), (1, 1));
    // Fremde Programme erhalten dieselben Angaben, auch ohne Akkordsymbol.
    write(&mut e, "chord", 0, "C");
    let path = sheet_file("");
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut other = Editor::new().unwrap();
    ok(&mut other, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(grip_texts(&mut other), all);
    let chords = found(&mut other, "chord");
    assert_eq!((chords.len(), &chords[0]["value"]), (1, &json!("C")));
    // Zu viele Bünde oder falsche Saiten werden abgelehnt.
    for text in ["x3201", "1-2-3-9-0-0"] {
        let wrong = json!({"op":"grip","staff":0,"slot":0,"text":text});
        assert!(e.request(wrong.to_string().as_bytes())["error"].is_string());
    }
    grip(&mut e, 0, "");
    assert_eq!(found(&mut e, "grip").len(), 1);
}
/// MS-191: Dreimal derselbe Griff ergibt ein Bild in der Übersicht.
#[test]
fn ms191_the_overview_shows_each_grip_once() {
    let mut e = guitar(4);
    for (bar, chord) in ["C", "G", "C", "C"].into_iter().enumerate() {
        write(&mut e, "chord", bar * 4 * Q, chord);
    }
    say(&mut e, 0, "griffe");
    let own = grip_texts(&mut e);
    assert_eq!(own.len(), 4);
    assert!(own[0].starts_with("x32010") && own[1].starts_with("320003"));
    say(&mut e, 0, "griffübersicht");
    let mut e = reopened(&mut e);
    let names = |e: &mut Editor| -> Vec<String> {
        let own = found(e, "frame").remove(0);
        let runs = own["runs"].as_array().unwrap().clone();
        let names = runs.iter().filter(|r| r[2] == 15.);
        names.map(|r| r[3].as_str().unwrap().to_owned()).collect()
    };
    assert_eq!(names(&mut e), ["C", "G"]);
    // Ein anderer Griff desselben Akkords kommt hinzu.
    grip(&mut e, 12 * Q, "x35553");
    assert_eq!(names(&mut e), ["C", "G", "C"]);
    let twice = json!({"op":"expression","staff":0,"slot":0,"text":"griffübersicht"});
    assert!(e.request(twice.to_string().as_bytes())["error"].is_string());
    say(&mut e, 0, "ohne griffübersicht");
    assert!(found(&mut e, "frame").is_empty());
}
/// MS-123: Noten, Symbol und Griff wandern zusammen einen Ganzton höher.
#[test]
fn ms123_symbol_and_grip_follow_the_transposition() {
    let mut e = guitar(2);
    for (string, own) in [(5, 3), (4, 2), (3, 0), (2, 1), (1, 0)] {
        fret(&mut e, 0, string, own);
    }
    write(&mut e, "chord", 0, "C");
    write(&mut e, "chord", 4 * Q, "C");
    // Ein eigener Griff wandert mit, ein vorgeschlagener wird der übliche.
    grip(&mut e, 0, "x35553 barré 3");
    ok(&mut e, json!({"op":"grip","staff":0,"slot":4 * Q}));
    put(&mut e, 0, 4 * Q, 0, -2);
    let wish = |preview: bool, token: &str| {
        json!({"op":"transpose","staff":0,"slot":0,"last":4 * Q,"number":2,
            "quality":"major","preview":preview,"token":token})
    };
    let plan = ok(&mut e, wish(true, ""));
    assert_eq!(plan["symbols"], 4);
    let undo = e.session.undo_len();
    ok(&mut e, wish(false, plan["token"].as_str().unwrap()));
    assert_eq!(e.session.undo_len(), undo + 1);
    let mut again = reopened(&mut e);
    let chords = found(&mut again, "chord");
    assert!(chords.iter().all(|c| c["value"] == "D"));
    let texts = grip_texts(&mut again);
    assert!(texts[0].starts_with("x57775"), "{texts:?}");
    assert!(texts[1].starts_with("xx0232"), "{texts:?}");
    for text in &texts {
        let own = velin_notation::Grip::parse(text).unwrap();
        let mut keys = own.keys(&[40, 45, 50, 55, 59, 64]);
        for key in &mut keys {
            *key %= 12;
        }
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys, [2, 6, 9]);
    }
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(found(&mut e, "chord")[0]["value"], "C");
    // Auf Wunsch bleiben die Symbole stehen.
    let plan = ok(&mut e, wish(true, ""));
    let mut own = wish(false, plan["token"].as_str().unwrap());
    own["symbols"] = false.into();
    ok(&mut e, own);
    assert_eq!(found(&mut e, "chord")[0]["value"], "C");
}
/// Klavierstück mit Vorzeichen, Bögen, Dynamik, Triole und Bass.
fn braille_piece() -> Editor {
    let mut e = new(4, "3/4", &["piano"]);
    ok(
        &mut e,
        json!({"op":"key","first":0,"last":3,"text":"F-Dur","notes":"keep"}),
    );
    // F G A | B A G, dann ein Akkord und eine Triole.
    for (beat, step) in [3, 4, 5, 6, 5, 4].into_iter().enumerate() {
        put(&mut e, 0, beat * Q, step, -2);
    }
    for step in [0, 2, 4] {
        put(&mut e, 0, 6 * Q, step, -1);
    }
    for i in 0..3 {
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":8*Q+i*Q/3,"pitch":7-i,"length":-3,"tuplet":[3,2]}),
        );
    }
    put(&mut e, 1, 0, -11, -1);
    put(&mut e, 1, 3 * Q, -7, -1);
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":2*Q,"text":"bogen"}),
    );
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"text":"p"}),
    );
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":3*Q,"text":"staccato"}),
    );
    e
}
#[test]
fn ms024_braille_shows_the_chosen_bars() {
    let mut e = braille_piece();
    let look = |e: &mut Editor, staff: usize, slot: usize, end: usize| {
        ok(
            e,
            json!({"op":"braille","staff":staff,"slot":slot,"end":end}),
        )
    };
    let own = look(&mut e, 0, 0, 6 * Q);
    assert_eq!(own["ascii"], "<#C4 >P\"]C\\C[ 8W[\\");
    // Dieselben Zellen als Unicode, wie sie auch eine Braillezeile bekommt.
    let cells: Vec<char> = own["cells"].as_str().unwrap().chars().collect();
    assert_eq!(cells.len(), 18);
    assert_eq!(cells[0], '⠣');
    assert!(cells.iter().all(|c| ('\u{2800}'..='\u{283f}').contains(c)));
    // Jede Zelle kennt ihre Note: das dritte Viertel des ersten Takts.
    assert_eq!(own["slots"][12], 2 * Q);
    assert_eq!(own["slots"][4], Value::Null);
    let own = look(&mut e, 0, 6 * Q, 9 * Q);
    assert_eq!(own["ascii"], "\"R+92.DJI");
    // Bässe lesen sich von unten, freie Zeit ist eine Pause.
    let own = look(&mut e, 1, 0, 9 * Q);
    assert_eq!(own["ascii"], "<#C4 ^QV _NV M");
    // Nach einer Änderung stimmen die Zellen sofort.
    ok(&mut e, json!({"op":"erase","staff":0,"slot":3*Q,"pitch":6}));
    let own = look(&mut e, 0, 3 * Q, 6 * Q);
    assert_eq!(own["ascii"], "V\"[\\");
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(look(&mut e, 0, 3 * Q, 6 * Q)["ascii"], "8\"W[\\");
}
#[test]
fn ms306_braille_file_aligns_both_hands() {
    let mut e = braille_piece();
    let path = std::env::temp_dir().join(format!("{}.brf", id().unwrap()));
    let reply = ok(&mut e, json!({"op":"brf","path":path}));
    assert_eq!(reply["pages"], 1);
    assert_eq!(reply["missing"], json!([]));
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert!(text.is_ascii() && text.contains("\r\n"));
    let rows: Vec<&str> = text.lines().collect();
    assert_eq!(rows[1].trim(), "PR\\FUNG");
    let top = rows.iter().position(|r| r.starts_with("#A .>")).unwrap();
    assert_eq!(rows[top], "#A .>'>P\"]C\\C[ 8W[\\ R+92.DJI M<K");
    assert_eq!(rows[top + 1], "   _> ^QV      _NV  M '''''' M<K");
    ok(
        &mut e,
        json!({"op":"lyrics","staff":0,"slot":0,"text":"la"}),
    );
    let reply = ok(&mut e, json!({"op":"brf","path":path}));
    assert_eq!(reply["missing"], json!(["Liedtext"]));
    std::fs::remove_file(&path).unwrap();
}
/// X wie in MuseScore: Hälse, Gabeln, Legato- und Haltebögen umkehren.
#[test]
fn flips_stems_wedges_and_bows() {
    let mut e = new(2, "4/4", &["piano"]);
    for i in 0..4 {
        put(&mut e, 0, i * Q / 2, 0, -3);
    }
    put(&mut e, 0, 2 * Q, 0, -1);
    put(&mut e, 0, 4 * Q, 0, -1);
    let ups = |e: &mut Editor| -> Vec<bool> {
        state(e);
        let lane = Lane { staff: 0, voice: 0 };
        let mut own: Vec<_> = e.stems(lane, 0, 5 * Q).unwrap().into_iter().collect();
        own.sort_unstable();
        own.into_iter()
            .filter(|u| u.0 < 3 * Q)
            .map(|u| u.1)
            .collect()
    };
    let turn = |from: usize, last: usize| json!({"op":"look","action":"turn","staff":0,"voice":0,"slot":from,"last":last});
    assert_eq!(ups(&mut e), [true; 5]);
    // Ein Ton genügt, sein ganzer Balken dreht sich.
    ok(&mut e, turn(0, 0));
    assert_eq!(ups(&mut e), [false, false, true, true, true]);
    ok(&mut e, turn(Q / 2, Q / 2));
    assert_eq!(ups(&mut e), [true; 5]);
    // Mehrere Töne eines Balkens drehen ihn nur einmal.
    ok(
        &mut e,
        json!({"op":"each","list":[turn(0, 0), turn(Q / 2, Q / 2), turn(2 * Q, 2 * Q)]}),
    );
    assert_eq!(ups(&mut e), [false, false, true, true, false]);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(ups(&mut e), [true; 5]);
    ok(&mut e, turn(0, 2 * Q));
    assert_eq!(ups(&mut e), [false; 5]);
    ok(&mut e, json!({"op":"undo"}));

    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":2 * Q,"text":"bogen"}),
    );
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":0,"end":2 * Q,"text":"<"}),
    );
    ok(
        &mut e,
        json!({"op":"tie","staff":0,"slot":2 * Q,"length":-1}),
    );
    let bow = found(&mut e, "slur")[0].clone();
    assert_eq!(bow["above"], false);
    let flip = json!({"op":"turn","id":bow["id"],"above":bow["above"]});
    ok(&mut e, flip);
    let now = found(&mut e, "slur")[0].clone();
    assert_eq!(now["above"], true);
    assert!(now["arcs"][0][5].as_f64() < Some(0.));
    let wedge = found(&mut e, "hairpin")[0].clone();
    ok(&mut e, json!({"op":"turn","id":wedge["id"]}));
    let now = found(&mut e, "hairpin")[0].clone();
    assert_eq!((&wedge["value"], &now["value"]), (&json!("<"), &json!(">")));
    let paths = ["mxl", "musicxml"]
        .map(|kind| std::env::temp_dir().join(format!("{}.{kind}", id().unwrap())));
    let tie = |e: &mut Editor| {
        let all = state(e);
        let own = all["events"].as_array().unwrap().iter();
        let own = own.filter(|x| x["staff"] == 0 && x["slot"] == 2 * Q);
        let own = own.map(|x| x["bows"][0].clone()).next().unwrap();
        let curve = all["plans"][0]["curves"][0][3].as_f64().unwrap();
        (own, curve < 0.)
    };
    let (own, above) = tie(&mut e);
    let (name, id) = (own[0].clone(), own[1].clone());
    assert!(!above);
    let key: i64 = name.as_str().unwrap()[3..].parse().unwrap();
    let flip = json!({"op":"turn","id":id,"staff":0,"voice":0,"slot":2 * Q,"key":key});
    ok(&mut e, flip.clone());
    assert!(tie(&mut e).1);
    ok(&mut e, flip.clone());
    assert!(!tie(&mut e).1);
    ok(&mut e, flip);
    // Beide Seiten kommen über MusicXML zurück.
    for path in paths {
        ok(&mut e, json!({"op":"musicxml","path":path}));
        ok(&mut e, json!({"op":"import","path":path}));
        std::fs::remove_file(&path).unwrap();
        assert!(tie(&mut e).1);
        assert_eq!(found(&mut e, "slur")[0]["above"], true);
    }
    say(&mut e, 0, "mf");
    let own = found(&mut e, "dynamic")[0]["id"].clone();
    let reply = e.request(json!({"op":"turn","id":own}).to_string().as_bytes());
    assert_eq!(reply["error"], "Dieses Zeichen lässt sich nicht umkehren.");
}
/// Dynamik für das Instrument, eine Zeile oder eine Stimme.
#[test]
fn a_level_reaches_one_staff() {
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 0, -2);
    put(&mut e, 1, 0, 0, -2);
    let loud = |e: &Editor| {
        let score = &e.session.document().scores[0];
        let line = Timeline::play(score, 0, 1., Default::default()).unwrap();
        let mut own: Vec<_> = line.notes.iter().map(|n| (n.midi, n.velocity)).collect();
        own.sort_unstable();
        own.into_iter().map(|n| n.1).collect::<Vec<_>>()
    };
    let plain = loud(&e);
    say(&mut e, 0, "zeile ff");
    let own = found(&mut e, "dynamic")[0].clone();
    assert_eq!(own["reach"], "staff");
    let alone = loud(&e);
    assert_eq!(alone[0], plain[0]);
    assert!(alone[1] > plain[1]);
    ok(
        &mut e,
        json!({"op":"reach","id":own["id"],"staff":0,"voice":0,"to":"part"}),
    );
    let whole = loud(&e);
    assert!(whole[0] > plain[0] && whole[1] == alone[1]);
}
/// Abstandhalter wirken an einer Zeile: mindestens darunter oder darüber,
/// oder genau, auch wenn die Seite sonst gefüllt wird.
#[test]
fn spacers_hold_the_room_of_one_staff() {
    let mut e = new(12, "4/4", &["flute", "clarinet", "violin"]);
    paging(&mut e, json!({"most":3}));
    let lines = |e: &mut Editor, row: usize| -> Vec<f64> {
        let state = state(e);
        let own = state["systems"][row][1].as_array().unwrap().iter();
        own.map(|y| y.as_f64().unwrap()).collect()
    };
    let gap = |lines: &[f64], staff: usize| (lines[staff + 1] - lines[staff]) / velin_layout::SPACE;
    let old = lines(&mut e, 0);
    let slot = 0;
    let room = |e: &mut Editor, kind: &str, staff: usize, to: i32| {
        ok(
            e,
            json!({"op":"room","kind":kind,"staff":staff,"voice":0,"slot":slot,"to":to}),
        );
        lines(e, 0)
    };
    // Der Raum zählt von Linie zu Linie, eine Zeile ist vier Abstände hoch.
    let own = room(&mut e, "under", 0, 1500);
    assert!((gap(&own, 0) - 19.).abs() < 1e-6);
    assert!((gap(&own, 1) - gap(&old, 1)).abs() < 1e-6);
    let own = room(&mut e, "over", 2, 1800);
    assert!((gap(&own, 1) - 22.).abs() < 1e-6);
    // Ein kleiner Mindestraum ändert nichts, ein genauer schon.
    let own = room(&mut e, "under", 0, 100);
    assert!((gap(&own, 0) - gap(&old, 0)).abs() < 1e-6);
    let own = room(&mut e, "exact", 0, 400);
    assert!((gap(&own, 0) - 8.).abs() < 1e-6);
    let places = state(&mut e)["placements"].as_object().unwrap().clone();
    assert!(places.keys().all(|name| !name.starts_with("under/")));
    // Auch eine gefüllte Seite lässt den genauen Raum stehen.
    paging(&mut e, json!({"spread":2}));
    let own = lines(&mut e, 0);
    assert!((gap(&own, 0) - 8.).abs() < 1e-6);
    // Unter der letzten Zeile zählt der Raum bis zum nächsten System.
    let foot = |e: &mut Editor| (lines(e, 1)[0] - lines(e, 0)[2]) / velin_layout::SPACE;
    room(&mut e, "exact", 2, 900);
    assert!((foot(&mut e) - 13.).abs() < 1e-6);
    ok(&mut e, json!({"op":"undo"}));
    room(&mut e, "under", 2, 3000);
    assert!(foot(&mut e) >= 34. - 1e-6);
    // Bereinigen nimmt alle zurück.
    paging(&mut e, json!({"spread":0}));
    ok(&mut e, json!({"op":"clean","class":"spaces"}));
    assert_eq!(lines(&mut e, 0), old);
}
/// Ein Takt vor der Auswahl, auch vor dem allerersten.
#[test]
fn a_bar_goes_in_front() {
    let mut e = new(4, "3/4", &["violoncello"]);
    ok(
        &mut e,
        json!({"op":"key","first":0,"last":3,"text":"d-dur","notes":"keep"}),
    );
    ok(
        &mut e,
        json!({"op":"insert","staff":0,"slot":0,"pitch":-7,"length":-2}),
    );
    let old = state(&mut e);
    for (after, slot) in [(0, 3 * 5040), (2, 3 * 5040)] {
        ok(
            &mut e,
            json!({"op":"extend","after":after,"count":1,"before":true}),
        );
        let now = state(&mut e);
        assert_eq!(
            now["bars"].as_array().unwrap().len(),
            old["bars"].as_array().unwrap().len() + 1
        );
        if after == 0 {
            assert_eq!(now["events"][0]["slot"], slot);
        }
        assert_eq!(now["bars"][0]["key_name"], old["bars"][0]["key_name"]);
        assert_eq!(
            now["frame"]["staves"][0]["clef"],
            old["frame"]["staves"][0]["clef"]
        );
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(state(&mut e)["bars"], old["bars"]);
    }
}
/// Dynamik, Gabeln und Fermaten einer Zeile bleiben frei von der nächsten,
/// auch wenn eine große Besetzung die Seite sprengt. Zuerst schwindet leerer
/// Raum, dann werden die Noten kleiner.
#[test]
fn signs_never_reach_into_the_next_staff() {
    let dense = |count: usize, look: Value| {
        let mut e = new(8, "4/4", &vec!["flute"; count]);
        for staff in 0..count {
            for (slot, pitch) in [(0, 9), (5040, -9), (10080, 8), (15120, -10)] {
                let wish = json!({"op":"insert","staff":staff,"slot":slot,"pitch":pitch,
                    "length":-2});
                ok(&mut e, wish);
            }
            for (slot, end, text) in [
                (0, None, "ff"),
                (0, Some(10080), "<"),
                (15120, None, "fermate"),
            ] {
                let wish = json!({"op":"expression","staff":staff,"slot":slot,"end":end,
                    "text":text});
                ok(&mut e, wish);
            }
        }
        if !look.is_null() {
            ok(&mut e, look);
        }
        let state = state(&mut e);
        let lines = state["systems"][0][1].as_array().unwrap().iter();
        let lines: Vec<f64> = lines.map(|y| y.as_f64().unwrap()).collect();
        let gaps = lines.windows(2).map(|w| w[1] - w[0]);
        (
            gaps.fold(f64::MAX, f64::min),
            lines[count - 1],
            state["frame"]["page"].clone(),
        )
    };
    let (wanted, ..) = dense(2, Value::Null);
    for count in [4, 12, 20, 32] {
        let (gap, last, page) = dense(count, Value::Null);
        println!(
            "{count}: {gap} {last} {} von {}",
            page["size"], page["height"]
        );
        assert!(gap >= wanted - 1e-6, "{count}: {gap} statt {wanted}");
        assert!(last < page["height"].as_f64().unwrap() - 84.);
        assert_eq!(page["wish"], if count > 16 { 1600 / count } else { 100 });
    }
    // Ohne Seiten bleibt die gewünschte Größe.
    let (gap, _, page) = dense(20, json!({"op":"lens","flow":1000}));
    assert!(gap >= wanted - 1e-6);
    assert_eq!(page["size"], page["wish"]);
    // Leere Zeilen rücken zusammen, ehe die Noten kleiner werden.
    let mut e = new(4, "4/4", &["flute"; 13]);
    let own = state(&mut e);
    assert_eq!(own["frame"]["page"]["size"], 100);
    // Ein eigener Wunsch bleibt, wenn alles passt.
    paging(&mut e, json!({"size":60}));
    assert_eq!(state(&mut e)["frame"]["page"]["size"], 60);
    // Eigenes Papier gilt genau.
    let page = paging(&mut e, json!({"mm":[279.4, 431.8]}))["frame"]["page"].clone();
    assert_eq!(page["mm"], json!([279.4, 431.8]));
}
/// Ein E-Bass auf zwei Zeilen bleibt nach dem Austausch ein E-Bass.
#[test]
fn a_bass_on_two_staves_stays_a_bass() {
    for kind in ["musicxml", "mscx"] {
        let mut e = new(2, "4/4", &["bass-guitar", "piano"]);
        ok(&mut e, json!({"op":"ensemble","action":"staff","index":0}));
        put(&mut e, 0, 0, 0, 0);
        let path = std::env::temp_dir().join(format!("{}.{kind}", id().unwrap()));
        ok(&mut e, json!({"op":"musicxml","path":path}));
        let mut back = new(1, "4/4", &["flute"]);
        ok(&mut back, json!({"op":"import","path":path}));
        std::fs::remove_file(&path).unwrap();
        let list = ok(&mut back, json!({"op":"instruments"}));
        let own = |i: usize| {
            (
                list["instruments"][i]["profile"].clone(),
                list["instruments"][i]["staves"].clone(),
            )
        };
        assert_eq!(own(0), (json!("bass-guitar"), json!(2)), "{kind}");
        assert_eq!(own(1), (json!("piano"), json!(2)), "{kind}");
    }
}
