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
