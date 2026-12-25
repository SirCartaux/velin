//! Zeichen, die am Rand einer Wiederholung oder an einem Sprung weitergehen.
use super::*;

const BAR: usize = 4 * Q;
fn form(e: &mut Editor, kind: &str, first: usize, last: usize, more: &Value) {
    let mut own = json!({"op":"form","kind":kind,"first":first,"last":last});
    for (key, value) in more.as_object().unwrap() {
        own[key] = value.clone();
    }
    ok(e, own);
}
/// Vier Takte Viertel, Stamm 1–2, erste Klammer Takt 3, zweite Takt 4.
fn voltas(parts: &[&str]) -> Editor {
    let mut e = new(5, "4/4", parts);
    for i in 0..5 * 4 {
        put(&mut e, 0, i * Q, 4 + (i % 3) as i64, -2);
    }
    form(&mut e, "repeat", 0, 2, &json!({}));
    form(&mut e, "volta", 2, 2, &json!({"numbers":[1]}));
    form(&mut e, "volta", 3, 3, &json!({"numbers":[2]}));
    e
}
fn bow(e: &mut Editor, from: usize, to: usize) {
    ok(
        e,
        json!({"op":"span","staff":0,"voice":0,"slot":from,"to":0,"to_voice":0,"last":to}),
    );
}
/// Bögen als System, linkes und rechtes Ende.
fn arcs(e: &mut Editor) -> Vec<Vec<(u64, f64, f64)>> {
    let all = found(e, "slur").into_iter();
    all.map(|m| {
        let own = m["arcs"].as_array().unwrap().iter();
        own.map(|a| {
            (
                a[0].as_u64().unwrap(),
                a[1].as_f64().unwrap(),
                a[3].as_f64().unwrap(),
            )
        })
        .collect()
    })
    .collect()
}
fn edge(e: &mut Editor, bar: usize, key: &str) -> f64 {
    state(e)["bars"][bar][key].as_f64().unwrap()
}

/// MS-170: Ein Bogen aus dem Stammteil in die zweite Klammer steht in zwei
/// Teilen da und bindet nichts in der ersten.
#[test]
fn ms170_a_slur_reaches_into_the_second_ending() {
    let mut e = voltas(&["flute", "piano"]);
    let last = 2 * BAR - Q;
    let plain = sounds(&e);
    bow(&mut e, last, 3 * BAR + Q);
    let own = arcs(&mut e);
    assert_eq!((own.len(), own[0].len()), (1, 2));
    let (out, back) = (own[0][0], own[0][1]);
    assert!(out.2 < edge(&mut e, 1, "right"));
    assert!(back.1 > edge(&mut e, 3, "left") && back.1 < back.2);
    // Nur der Einsatz davor und der erste in der Klammer klingen gebunden.
    let changed = plain.iter().zip(sounds(&e)).enumerate();
    let changed: Vec<_> = changed
        .filter(|(_, (a, b))| **a != *b)
        .map(|c| c.0)
        .collect();
    // Hörfolge: Takte 1 2 3 1 2 4 5, der Bogen gilt in jedem Durchgang.
    assert_eq!(changed, [7, 19, 20]);
    // Steht der Bogen in die erste Klammer schon da, fehlt nur der zweite Teil.
    bow(&mut e, last, 2 * BAR + Q);
    let mut own = arcs(&mut e);
    own.sort_by_key(Vec::len);
    assert_eq!(own.iter().map(Vec::len).collect::<Vec<_>>(), [1, 1]);
    // Der Auszug und die gespeicherte Datei zeigen dieselben Bögen.
    let ids = |e: &mut Editor| {
        let own = found(e, "slur").into_iter();
        let mut own: Vec<_> = own.map(|m| m["id"].to_string()).collect();
        own.sort();
        own
    };
    let before = ids(&mut e);
    ok(&mut e, json!({"op":"lens","part":0,"written":true}));
    assert_eq!(ids(&mut e), before);
    assert_eq!(arcs(&mut e).iter().map(Vec::len).sum::<usize>(), 2);
    let mut again = reopened(&mut e);
    assert_eq!(ids(&mut again), before);
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(arcs(&mut e)[0].len(), 2);
}
/// MS-170: Eine Silbe hält in beiden Klammern bis zu ihrem Ende.
#[test]
fn ms170_a_melisma_splits_at_the_endings() {
    let mut e = voltas(&["soprano"]);
    let last = 2 * BAR - Q;
    let sing = |e: &mut Editor, slot: usize, text: &str| {
        ok(
            e,
            json!({"op":"lyrics","staff":0,"voice":0,"slot":slot,"verse":1,"text":text}),
        );
    };
    sing(&mut e, last, "a_");
    sing(&mut e, 2 * BAR + 2 * Q, "erste");
    sing(&mut e, 3 * BAR + 3 * Q, "zweite");
    let lines = |e: &mut Editor| -> Vec<(f64, f64)> {
        let own = found(e, "lyric");
        let own = own.iter().find(|m| m["value"] == "a").unwrap();
        let own = own["lines"].as_array().unwrap().iter();
        let mut own: Vec<_> = own
            .map(|l| (l[1].as_f64().unwrap(), l[2].as_f64().unwrap()))
            .collect();
        own.sort_by(|a, b| a.0.total_cmp(&b.0));
        own
    };
    let own = lines(&mut e);
    assert_eq!(own.len(), 2, "{own:?}");
    let first = (edge(&mut e, 2, "left"), edge(&mut e, 2, "right"));
    assert!(own[0].1 > first.0 && own[0].1 < first.1);
    let second = (edge(&mut e, 3, "left"), edge(&mut e, 3, "right"));
    assert!(own[1].0 > second.0 && own[1].1 < second.1);
    // Aus der ersten Klammer führt keine Linie in die zweite.
    sing(&mut e, 2 * BAR + 2 * Q, "erste_");
    let own = found(&mut e, "lyric");
    let own = own.iter().find(|m| m["value"] == "erste").unwrap();
    assert_eq!(own["lines"].as_array().unwrap().len(), 1);
    assert!(own["lines"][0][2].as_f64().unwrap() < first.1);
    // Ein getrenntes Wort zeigt vor beiden Fortsetzungen einen Strich.
    sing(&mut e, last, "Hal-");
    sing(&mut e, 2 * BAR, "le");
    sing(&mut e, 3 * BAR, "lo");
    let own = found(&mut e, "lyric");
    let own = own.iter().find(|m| m["value"] == "Hal").unwrap();
    assert_eq!(own["dashes"].as_array().unwrap().len(), 2);
    assert_eq!(lines(&mut reopened_with(&mut e, last, "a_")).len(), 0);
}
/// Dieselbe Datei mit einer anderen Silbe, vor den Klammern gehalten.
fn reopened_with(e: &mut Editor, slot: usize, text: &str) -> Editor {
    let mut again = reopened(e);
    ok(
        &mut again,
        json!({"op":"lyrics","staff":0,"voice":0,"slot":slot,"verse":1,"text":text}),
    );
    again
}

/// Warnzeichen eines Takts nach Zeile und Art.
fn warned(e: &mut Editor, bar: usize) -> Vec<(u64, String)> {
    let own = state(e)["bars"][bar]["ahead"].clone();
    let own = own.as_array().cloned().unwrap_or_default().into_iter();
    let mut own: Vec<_> = own
        .map(|a| (a[0].as_u64().unwrap(), a[4].as_str().unwrap().to_owned()))
        .collect();
    own.dedup();
    own
}
/// MS-171: Tonart, Taktart und Schlüssel am Sprungziel kündigen sich an.
#[test]
fn ms171_changes_at_a_jump_target_are_announced() {
    let mut e = new(6, "4/4", &["piano"]);
    for bar in 0..6 {
        put(&mut e, 0, bar * BAR, 4, -2);
    }
    // Ab Takt 4 gelten G-Dur und Dreivierteltakt, unten der Altschlüssel.
    ok(
        &mut e,
        json!({"op":"key","text":"G-Dur","first":3,"last":5,"notes":"keep"}),
    );
    ok(
        &mut e,
        json!({"op":"clef","staff":1,"slot":3 * BAR,"text":"alt"}),
    );
    ok(
        &mut e,
        json!({"op":"meter","text":"3/4","first":3,"last":5}),
    );
    let own = sounds(&e);
    for bar in 0..6 {
        assert!(warned(&mut e, bar).is_empty(), "{bar}");
    }
    form(&mut e, "repeat", 1, 4, &json!({}));
    let kinds = |list: &[(u64, &str)]| -> Vec<_> {
        list.iter().map(|(s, k)| (*s, (*k).to_owned())).collect()
    };
    let all = kinds(&[
        (1, "clef"),
        (0, "key"),
        (1, "key"),
        (0, "meter"),
        (1, "meter"),
    ]);
    assert_eq!(warned(&mut e, 4), all);
    // Die Zeichen stehen im Takt, im Raum hinter seiner letzten Note.
    let bar = state(&mut e)["bars"][4].clone();
    let wall = bar["right"].as_f64().unwrap();
    let end = bar["columns"].as_array().unwrap().last().unwrap()[1].clone();
    for sign in bar["ahead"].as_array().unwrap() {
        let x = sign[2].as_f64().unwrap();
        assert!(x > end.as_f64().unwrap() - 16. && x < wall, "{sign} {bar}");
    }
    let keys = |e: &mut Editor| {
        let all = state(e)["bars"].as_array().unwrap().clone();
        let own = all
            .iter()
            .map(|b| (b["fifths"].clone(), b["numerator"].clone()));
        own.collect::<Vec<_>>()
    };
    let before = (keys(&mut e), sounds(&e));
    assert!(before.1.len() > own.len());
    // Ausgeblendet bleibt die Vorzeichnung am Ziel unverändert.
    ok(&mut e, json!({"op":"paging","ahead":0}));
    assert!(warned(&mut e, 4).is_empty());
    assert_eq!((keys(&mut e), sounds(&e)), before);
    let mut again = reopened(&mut e);
    assert!(warned(&mut again, 4).is_empty());
    ok(&mut e, json!({"op":"undo"}));
    assert_eq!(warned(&mut e, 4), all);
    // Auch D.S. kündigt sein Ziel an.
    form(&mut e, "clear", 0, 5, &json!({}));
    assert!(warned(&mut e, 4).is_empty());
    form(&mut e, "segno", 1, 1, &json!({}));
    form(&mut e, "dalsegno", 5, 5, &json!({}));
    assert_eq!(warned(&mut e, 5), all);
}
/// Am Zeilenende kündigt sich die nächste Zeile an, außer im endlosen Bild.
#[test]
fn a_system_announces_what_the_next_one_changes() {
    let mut e = new(3, "4/4", &["flute"]);
    for bar in 0..3 {
        put(&mut e, 0, bar * BAR, 4, 0);
    }
    ok(
        &mut e,
        json!({"op":"key","text":"Es-Dur","first":1,"last":2,"notes":"keep"}),
    );
    assert!(warned(&mut e, 0).is_empty());
    ok(
        &mut e,
        json!({"op":"breaks","list":[{"bar":1,"kind":"line"}]}),
    );
    assert_eq!(warned(&mut e, 0), [(0, "key".to_owned())]);
    let bars = state(&mut e)["bars"].clone();
    assert_eq!(bars[0]["ahead"].as_array().unwrap().len(), 3);
    assert!((bars[0]["right"].as_f64().unwrap() - 1040.).abs() < 1e-6);
}
