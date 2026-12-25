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
