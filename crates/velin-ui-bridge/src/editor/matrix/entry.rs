//! Eingabe an jeder Zählzeit, Pausen über vorhandene Noten und Änderungen,
//! die noch gezogen werden.
use super::*;

const BAR: usize = 4 * Q;
fn rest(e: &mut Editor, slot: usize, length: i32) {
    put(e, 0, slot, Value::Null, length);
}
/// Beginn und Dauer klingender Einsätze.
fn tones(e: &mut Editor) -> Vec<(usize, usize)> {
    let all = events(e, 0).into_iter().filter(|e| !e.2.is_empty());
    all.map(|e| (e.0, e.1)).collect()
}
fn rests(e: &mut Editor) -> Vec<(usize, usize)> {
    let all = events(e, 0).into_iter().filter(|e| e.2.is_empty());
    all.map(|e| (e.0, e.1)).collect()
}
/// Kein Einsatz einer Stimme überdeckt den nächsten.
fn tidy(e: &mut Editor) {
    let all = events(e, 0);
    assert!(all.windows(2).all(|w| w[0].0 + w[0].1 <= w[1].0), "{all:?}");
}

/// Eine halbe Pause auf der zweiten von vier Vierteln ersetzt zwei davon.
#[test]
fn a_rest_replaces_what_it_covers() {
    let mut e = new(2, "4/4", &["piano"]);
    for i in 0..4 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    rest(&mut e, Q, -1);
    assert_eq!(tones(&mut e), [(0, Q), (3 * Q, Q)]);
    assert_eq!(rests(&mut e), [(Q, 2 * Q)]);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(tones(&mut e).len(), 4);
    // Mitten in einem längeren Ton endet dieser an der Pause.
    let mut e = new(2, "4/4", &["piano"]);
    put(&mut e, 0, 0, 5, 0);
    rest(&mut e, 2 * Q, -2);
    assert_eq!(tones(&mut e), [(0, 2 * Q)]);
    assert!(rests(&mut e).contains(&(2 * Q, Q)));
    tidy(&mut e);
    // Über den Taktstrich gilt dasselbe auf beiden Seiten.
    let mut e = new(2, "4/4", &["piano"]);
    for i in 0..8 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    rest(&mut e, 3 * Q, -1);
    assert_eq!(tones(&mut e), [0, 1, 2, 5, 6, 7].map(|i| (i * Q, Q)));
    assert_eq!(rests(&mut e), [(3 * Q, Q), (BAR, Q)]);
}
/// Eine Teilung weicht nur als Ganzes.
#[test]
fn a_rest_leaves_no_broken_tuplet() {
    let mut e = new(1, "4/4", &["piano"]);
    let triplet = |slot: usize, pitch: i32| json!({"op":"insert","staff":0,"slot":slot,"pitch":pitch,"length":-3,"tuplet":[3, 2]});
    put(&mut e, 0, 0, 5, -2);
    for i in 0..3 {
        ok(&mut e, triplet(Q + i * Q / 3, 5));
    }
    let before = events(&mut e, 0);
    let half = json!({"op":"insert","staff":0,"slot":0,"pitch":null,"length":-2,"dotted":1});
    let reply = e.request(half.to_string().as_bytes());
    assert!(reply["error"].as_str().unwrap().contains("Teilung"));
    assert_eq!(events(&mut e, 0), before);
    rest(&mut e, 0, -1);
    assert!(tones(&mut e).is_empty());
    assert_eq!(rests(&mut e), [(0, 2 * Q)]);
}
/// Jeder Wert passt auf jeden Schlag und teilt sich am Taktstrich.
#[test]
fn every_value_starts_on_every_beat() {
    for (meter, beats, beat) in [("4/4", 4, Q), ("3/4", 3, Q), ("6/8", 6, E), ("5/4", 5, Q)] {
        for length in [0, -1, -2, -3, -4] {
            for dotted in 0..2 {
                for start in 0..beats {
                    let mut e = new(4, meter, &["piano"]);
                    ok(
                        &mut e,
                        json!({"op":"insert","staff":0,"slot":start * beat,"pitch":5,"length":length,"dotted":dotted}),
                    );
                    let ticks = TickGrid::value(length as i8, dotted).unwrap();
                    let own = tones(&mut e);
                    assert_eq!(own[0].0, start * beat);
                    assert_eq!(own.iter().map(|t| t.1).sum::<usize>(), ticks);
                    assert_eq!(heard(&e).len(), 1, "{meter} {length} {start}");
                    tidy(&mut e);
                }
            }
        }
    }
}
/// Beim Ziehen ersetzt jede Stufe die vorige, am Ende bleibt ein Schritt.
#[test]
fn a_dragged_note_is_one_step() {
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 5, -2);
    ok(&mut e, json!({"op":"undo"}));
    let live = |by: i32| json!({"op":"live","change":{"op":"nudge","staff":0,"slot":0,"last":0,"pitch":5,"steps":by,"down":by < 0}});
    ok(&mut e, json!({"op":"redo"}));
    for by in [1, 2, 3, -2] {
        ok(&mut e, live(by));
        assert_eq!(events(&mut e, 0)[0].2, [5 + i64::from(by)]);
    }
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(events(&mut e, 0)[0].2, [5]);
    // Zurück am Anfang ist nichts geschehen, auch Wiederholen geht noch.
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, json!({"op":"redo"}));
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, json!({"op":"redo"}));
    ok(&mut e, live(4));
    ok(&mut e, json!({"op":"live"}));
    assert_eq!(events(&mut e, 0)[0].2, [5]);
    ok(&mut e, json!({"op":"redo"}));
    assert_eq!(events(&mut e, 0)[0].2, [3]);
    // Fremde Befehle gehören nicht dazu.
    let other = json!({"op":"live","change":{"op":"undo"}});
    assert!(!e.request(other.to_string().as_bytes())["error"].is_null());
}
/// Ein Ton behält auf seinem Weg durch einen gleichen seinen Platz im Akkord.
#[test]
fn a_note_passes_an_equal_one() {
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 0, -2);
    put(&mut e, 0, 0, 2, -2);
    let heights = |e: &mut Editor| events(e, 0)[0].2.clone();
    let start = heights(&mut e);
    let own = start.iter().position(|p| *p == 2).unwrap();
    let mut pitch = 2;
    for (steps, wanted) in [(-1, 1), (-1, 0), (-1, -1), (1, 0), (1, 1)] {
        ok(
            &mut e,
            json!({"op":"nudge","staff":0,"slot":0,"last":0,"pitch":pitch,"head":own,"steps":steps,"down":steps < 0}),
        );
        pitch = wanted;
        let now = heights(&mut e);
        assert_eq!((now[own], now[1 - own]), (wanted, 0));
    }
    // Auch in Halbtönen, und entfernen lässt sich genau dieser Kopf.
    for _ in 0..2 {
        let before = heights(&mut e)[own];
        ok(
            &mut e,
            json!({"op":"nudge","staff":0,"slot":0,"last":0,"pitch":before,"head":own,"down":true}),
        );
    }
    assert_eq!(heights(&mut e), [0, 0]);
    let ids = |e: &Editor| {
        let bar = &e.session.document().scores[0]
            .staves()
            .next()
            .unwrap()
            .measures[0];
        let velin_model::EventKind::Chord { heads } = &bar.voices.voices[0][0].kind else {
            panic!()
        };
        heads.iter().map(|h| h.id()).collect::<Vec<_>>()
    };
    let before = ids(&e);
    ok(
        &mut e,
        json!({"op":"erase","staff":0,"slot":0,"pitch":0,"head":1}),
    );
    assert_eq!(ids(&e), before[..1]);
}
/// Gleiche Töne stehen nebeneinander, jeder klingt und lässt sich einzeln
/// bewegen oder entfernen.
#[test]
fn equal_notes_stand_side_by_side() {
    let mut e = new(2, "4/4", &["piano"]);
    put(&mut e, 0, 3 * Q, 1, -1);
    let double = json!({"op":"unison","staff":0,"slot":3 * Q,"pitch":1});
    ok(&mut e, double.clone());
    let own = events(&mut e, 0);
    assert_eq!((&own[0].2, &own[1].2), (&vec![1, 1], &vec![1, 1]));
    assert_eq!(heard(&e).len(), 2);
    let mut again = reopened(&mut e);
    assert_eq!(events(&mut again, 0), own);
    ok(&mut e, double.clone());
    ok(&mut e, double.clone());
    assert!(!e.request(double.to_string().as_bytes())["error"].is_null());
    // Nur einer der vier wandert, einer verschwindet.
    ok(
        &mut e,
        json!({"op":"nudge","staff":0,"slot":3 * Q,"last":3 * Q,"pitch":1,"steps":2}),
    );
    assert_eq!(
        events(&mut e, 0)[0].2.iter().filter(|p| **p == 1).count(),
        3
    );
    ok(
        &mut e,
        json!({"op":"erase","staff":0,"slot":3 * Q,"pitch":1}),
    );
    assert_eq!(events(&mut e, 0)[0].2.len(), 3);
    // Auf einen vorhandenen Ton gezogen, entsteht ebenfalls ein Einklang.
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 0, -2);
    put(&mut e, 0, 0, 2, -2);
    ok(
        &mut e,
        json!({"op":"nudge","staff":0,"slot":0,"last":0,"pitch":2,"steps":-2,"down":true}),
    );
    assert_eq!(events(&mut e, 0)[0].2, [0, 0]);
    let path = std::env::temp_dir().join(format!("{}.musicxml", id().unwrap()));
    ok(&mut e, json!({"op":"musicxml","path":path}));
    let mut again = Editor::new().unwrap();
    ok(&mut again, json!({"op":"import","path":path}));
    std::fs::remove_file(path).unwrap();
    assert_eq!(events(&mut again, 0)[0].2, [0, 0]);
}
/// Mensurzeichen, mensurale Köpfe und Striche nur zwischen den Singstimmen.
#[test]
fn ms178_ms179_mensural_signs_heads_and_barlines() {
    let heads = |e: &mut Editor, wanted: char| {
        let now = state(e);
        let plans = now["plans"].as_array().unwrap().iter();
        let all = plans.flat_map(|p| p["glyphs"].as_array().unwrap());
        all.filter(|g| g[0] == wanted.to_string()).count()
    };
    let mut e = new(3, "3/2", &["soprano", "alto", "piano"]);
    let text = |t: &str| json!({"op":"meter","text":t,"first":0,"last":2});
    for sign in ["o", "o.", "O|", "C.", "ɔ|"] {
        ok(&mut e, text(&format!("3/2 als {sign}")));
        assert_eq!(state(&mut e)["bars"][0]["face"], sign.to_lowercase());
    }
    assert!(!e.request(text("3/2 als q").to_string().as_bytes())["error"].is_null());
    // Eine Halbe auf dem letzten Schlag, gehalten in den nächsten Takt.
    put(&mut e, 0, 4 * Q, 1, 0);
    put(&mut e, 1, 0, -2, 1);
    let plain = heads(&mut e, '\u{e0a3}');
    assert_eq!(plain, 3);
    let before = (events(&mut e, 0), heard(&e).len());
    ok(&mut e, json!({"op":"paging","walls":1,"heads":3}));
    let now = state(&mut e);
    assert_eq!(now["frame"]["between"], json!([0]));
    assert_eq!(now["frame"]["lines"], json!([[0, 1], [2, 3]]));
    // Ein einziger Wert steht da, gespeichert und klingend bleibt alles gleich.
    assert_eq!(
        (heads(&mut e, '\u{e93c}'), heads(&mut e, '\u{e935}')),
        (1, 1)
    );
    assert_eq!((events(&mut e, 0), heard(&e).len()), before);
    let mut again = reopened(&mut e);
    assert_eq!(heads(&mut again, '\u{e93c}'), 1);
    assert_eq!(state(&mut again)["bars"][0]["face"], "ɔ|");
    // Ohne Mensurstriche steht wieder jeder Teil mit Haltebogen da.
    ok(&mut e, json!({"op":"paging","walls":0}));
    assert_eq!(heads(&mut e, '\u{e93c}'), 4);
    assert_eq!(state(&mut e)["frame"]["between"], json!([]));
}
/// Zwei Züge nacheinander sind zwei Schritte, der zweite nimmt nichts zurück.
#[test]
fn a_second_grip_keeps_the_first() {
    let mut e = new(1, "4/4", &["piano"]);
    put(&mut e, 0, 0, 5, -2);
    let live = |pitch: i64, by: i64, fresh: bool| json!({"op":"live","fresh":fresh,"change":{"op":"nudge","staff":0,"slot":0,"last":0,"pitch":pitch,"steps":by,"down":by < 0}});
    ok(&mut e, live(5, 1, true));
    ok(&mut e, live(5, 2, false));
    ok(&mut e, live(7, 1, true));
    assert_eq!(events(&mut e, 0)[0].2, [8]);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(events(&mut e, 0)[0].2, [7]);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(events(&mut e, 0)[0].2, [5]);
}
/// Eine Gabel steht für sich, schlägt Stufen nur vor und streckt sich mit
/// den Dynamiken an ihren Enden.
#[test]
fn a_hairpin_only_suggests_its_levels() {
    let mut e = new(4, "4/4", &["flute"]);
    for i in 0..8 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    let all = |e: &mut Editor| -> Vec<(String, u64)> {
        let state = state(e);
        let own = state["marks"].as_array().unwrap().iter();
        let own = own.filter(|m| m["kind"] == "dynamic");
        own.map(|m| {
            let slot = m["slot"].as_u64().unwrap() / Q as u64;
            (m["value"].as_str().unwrap().to_owned(), slot)
        })
        .collect()
    };
    let text = |slot: usize, end: usize, text: &str| json!({"op":"expression","staff":0,"slot":slot,"end":end,"text":text});
    ok(&mut e, text(0, 4 * Q, "<"));
    assert!(all(&mut e).is_empty());
    let own = wedge(&mut e);
    assert_eq!(own["offer"]["from"]["value"], "p");
    assert_eq!(own["offer"]["to"]["value"], "mf");
    let at = |m: &Value, side: &str| m["offer"][side]["at"][1].as_f64().unwrap();
    assert!(at(&own, "from") < own["edges"][0][1].as_f64().unwrap());
    assert!(at(&own, "to") > own["edges"][1][1].as_f64().unwrap());
    // Angenommen entsteht die Stufe fest am Ende, der Vorschlag weicht.
    ok(&mut e, json!({"op":"wedge","id":own["id"],"to":"f"}));
    assert_eq!(all(&mut e), [("f".to_owned(), 4)]);
    let now = wedge(&mut e);
    assert!(now["offer"].get("to").is_none() && now["offer"].get("from").is_some());
    // Beide Enden wandern, die Stufe am Ende geht mit.
    ok(
        &mut e,
        json!({"op":"wedge","id":own["id"],"start":Q,"end":6 * Q}),
    );
    assert_eq!(
        (wedge(&mut e)["slot"].clone(), wedge(&mut e)["end"].clone()),
        (json!(Q), json!(6 * Q))
    );
    assert_eq!(all(&mut e), [("f".to_owned(), 6)]);
    // Wandert die Dynamik, streckt sich die Gabel vom Beginn aus.
    let state_now = state(&mut e);
    let mut marks = state_now["marks"].as_array().unwrap().iter();
    let level = marks.find(|m| m["kind"] == "dynamic").unwrap()["id"].clone();
    ok(
        &mut e,
        json!({"op":"dynamic","id":level,"end":7 * Q,"value":"ff"}),
    );
    assert_eq!(
        (wedge(&mut e)["slot"].clone(), wedge(&mut e)["end"].clone()),
        (json!(Q), json!(7 * Q))
    );
    assert_eq!(all(&mut e), [("ff".to_owned(), 7)]);
    let turned = json!({"op":"dynamic","id":level,"end":0});
    assert!(!e.request(turned.to_string().as_bytes())["error"].is_null());
    // Während des Drehens bleibt es ein einziger Schritt.
    for (i, value) in ["f", "mf", "mp"].iter().enumerate() {
        ok(
            &mut e,
            json!({"op":"live","fresh":i == 0,"change":{"op":"dynamic","id":level,"value":value}}),
        );
    }
    assert_eq!(all(&mut e)[0].0, "mp");
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(all(&mut e)[0].0, "ff");
    // Leise Enden und Nachbarn: nach pp wächst es von dort.
    ok(&mut e, json!({"op":"wedge","id":own["id"],"to":""}));
    ok(&mut e, text(0, Q, "pp"));
    let now = wedge(&mut e);
    assert_eq!(
        (
            now["offer"]["from"]["value"].clone(),
            now["offer"]["to"]["value"].clone()
        ),
        (json!("pp"), json!("mp"))
    );
    ok(&mut e, json!({"op":"wedge","id":own["id"],"niente":true}));
    assert!(wedge(&mut e)["offer"].get("from").is_none());
}
/// Tempoverläufe tragen Worte, Linie und Ende. Ziel und Prozent bestimmen,
/// wie weit das Tempo geht.
#[test]
fn a_ritardando_has_a_line_an_end_and_a_strength() {
    let mut e = new(8, "4/4", &["flute", "violin"]);
    for i in 0..32 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    let own = |e: &mut Editor| found(e, "gradual");
    let say = |slot: usize, end: Option<usize>, text: &str| json!({"op":"expression","staff":0,"slot":slot,"end":end,"text":text});
    let seconds = |e: &Editor| -> Vec<f64> {
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        let rate = f64::from(velin_playback::RATE);
        line.notes.iter().map(|n| n.start as f64 / rate).collect()
    };
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-3, "{a} {b}");
    let log = |from: f64, to: f64, quarters: f64| 60. * quarters * (to / from).ln() / (to - from);
    // Ohne Auswahl bis zum Taktstrich, mit Auswahl bis zu deren Ende.
    ok(&mut e, say(2 * Q, None, "rit"));
    let first = own(&mut e).remove(0);
    assert_eq!(
        (&first["value"], &first["end"]),
        (&json!("rit."), &json!(4 * Q))
    );
    assert_eq!(first["pace"], json!([120., 90.]));
    near(seconds(&e)[4], 1. + log(120., 90., 2.));
    ok(&mut e, json!({"op":"undo"}));
    ok(&mut e, say(2 * Q, Some(8 * Q), "poco a poco rallentando"));
    let first = own(&mut e).remove(0);
    assert_eq!(first["end"], json!(8 * Q));
    assert_eq!(first["runs"][0][3], "poco a poco rallentando");
    assert_eq!(first["dashed"].as_array().unwrap().len(), 1);
    assert_eq!(first["offer"]["to"]["value"], "a tempo");
    near(seconds(&e)[8], 1. + log(120., 90., 6.));
    // Der Vorschlag setzt sich fest und wandert mit dem Ende.
    let id = first["id"].clone();
    ok(&mut e, json!({"op":"gradual","id":id,"restore":true}));
    let back = |e: &mut Editor| {
        found(e, "tempo")
            .iter()
            .map(|m| m["slot"].as_u64().unwrap() / Q as u64)
            .collect::<Vec<_>>()
    };
    assert_eq!(back(&mut e), [8]);
    assert_eq!(own(&mut e)[0]["offer"], json!({}));
    ok(
        &mut e,
        json!({"op":"live","fresh":true,"change":{"op":"gradual","id":id,"end":10 * Q}}),
    );
    ok(
        &mut e,
        json!({"op":"live","change":{"op":"gradual","id":id,"end":12 * Q}}),
    );
    assert_eq!(back(&mut e), [12]);
    let all = seconds(&e);
    near(all[13] - all[12], 0.5);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(
        (back(&mut e), own(&mut e)[0]["end"].clone()),
        (vec![8], json!(8 * Q))
    );
    // „a tempo“ steht auf der Höhe der Linie, auch über einer hohen Note.
    put(&mut e, 0, 5 * Q, 17, -2);
    assert_eq!(own(&mut e)[0]["y"], found(&mut e, "tempo")[0]["y"]);
    ok(&mut e, json!({"op":"undo"}));
    // Wirkung als Zieltempo und in Prozent.
    ok(&mut e, json!({"op":"gradual","id":id,"goal":60}));
    assert_eq!(own(&mut e)[0]["pace"], json!([120., 60.]));
    ok(&mut e, json!({"op":"gradual","id":id,"share":100}));
    near(seconds(&e)[8], 4.);
    ok(&mut e, json!({"op":"gradual","id":id,"share":80}));
    assert_eq!(own(&mut e)[0]["pace"], json!([120., 96.]));
    let mut again = reopened(&mut e);
    assert_eq!(own(&mut again)[0]["share"], 80);
    ok(&mut e, json!({"op":"gradual","id":id,"share":0}));
    assert_eq!(own(&mut e)[0]["pace"], json!([120., 90.]));
    for wrong in [
        json!({"op":"gradual","id":id,"end":2 * Q}),
        json!({"op":"gradual","id":id,"share":5}),
        json!({"op":"gradual","id":id,"text":"Allegro"}),
        say(4 * Q, Some(6 * Q), "accel."),
    ] {
        assert!(
            !e.request(wrong.to_string().as_bytes())["error"].is_null(),
            "{wrong}"
        );
    }
    // Neue Worte behalten Länge, der Beginn lässt sich versetzen.
    ok(&mut e, say(2 * Q, None, "molto rit."));
    ok(&mut e, json!({"op":"gradual","id":id,"start":Q}));
    let now = own(&mut e).remove(0);
    assert_eq!(
        (&now["id"], &now["value"], &now["slot"], &now["end"]),
        (&id, &json!("molto rit."), &json!(Q), &json!(8 * Q))
    );
    // Über mehrere Systeme steht das Wort in jedem noch einmal.
    ok(&mut e, json!({"op":"gradual","id":id,"end":32 * Q}));
    let now = own(&mut e).remove(0);
    let runs = now["runs"].as_array().unwrap();
    assert!(runs.len() > 1 && runs[1][3] == "(molto rit.)", "{runs:?}");
    assert!(back(&mut e).is_empty());
    ok(&mut e, say(Q, None, "ohne tempo"));
    assert!(own(&mut e).is_empty());
}
/// Ältere Angaben ohne Ende klingen gleich und bekommen die Linie dazu.
#[test]
fn an_old_ritardando_keeps_its_sound() {
    let mut e = new(4, "4/4", &["flute"]);
    for i in 0..16 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    ok(
        &mut e,
        json!({"op":"expression","staff":0,"slot":4 * Q,"text":"rit 60"}),
    );
    let starts = |e: &Editor| {
        heard(e)
            .iter()
            .map(|n| (n.start, n.end))
            .collect::<Vec<_>>()
    };
    let sound = starts(&e);
    let score = &e.session.document().scores[0];
    let grid = TickGrid::new(score).unwrap();
    let mut marks = score.marks.clone();
    let anchor = MarkAnchor::Position {
        time: grid.anchor(4 * Q).unwrap(),
    };
    let key = marks[0].id();
    marks[0] = Mark::new(key, MarkKind::Tempo, anchor, 1).unwrap();
    marks[0].parameters = MarkParameters::Text("rit 60".into());
    let own = velin_command::SetMarksCommand::new(score.id(), marks);
    e.session.execute(Box::new(own)).unwrap();
    assert_eq!(starts(&e), sound);
    let old = found(&mut e, "gradual").remove(0);
    assert_eq!(
        (&old["value"], &old["end"]),
        (&json!("rit."), &json!(8 * Q))
    );
    ok(&mut e, json!({"op":"gradual","id":old["id"],"end":12 * Q}));
    let marks = &e.session.document().scores[0].marks;
    assert_eq!((marks[0].kind, marks[0].id()), (MarkKind::TempoLine, key));
}
/// MusicXML kennt den Verlauf als Worte mit gestrichelter Linie.
#[test]
fn a_ritardando_survives_the_exchange() {
    let mut e = new(4, "4/4", &["flute", "violin"]);
    for i in 0..16 {
        put(&mut e, 0, i * Q, 5, -2);
    }
    let say = |slot: usize, end: usize, text: &str| json!({"op":"expression","staff":0,"slot":slot,"end":end,"text":text});
    ok(&mut e, say(2 * Q, 6 * Q, "poco rit. 80"));
    ok(&mut e, say(8 * Q, 16 * Q, "accel."));
    let text = musicxml::export(e.session.document()).unwrap();
    assert_eq!(text.matches("<dashes type=\"start\"").count(), 2);
    let node = velin_format::xml::parse(&text).unwrap();
    let (mut again, _) = musicxml::import(&node).unwrap();
    let all = found(&mut again, "gradual");
    let all: Vec<_> = all
        .iter()
        .map(|m| {
            (
                m["value"].clone(),
                m["slot"].clone(),
                m["end"].clone(),
                m["goal"].clone(),
            )
        })
        .collect();
    assert_eq!(
        all,
        [
            (json!("poco rit."), json!(2 * Q), json!(6 * Q), json!(80)),
            (json!("accel."), json!(8 * Q), json!(16 * Q), Value::Null),
        ]
    );
    assert!(found(&mut again, "tempo").is_empty());
}
