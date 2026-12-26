//! Mehrtaktpausen im Auszug nach L05. Zusammengefasst wird nur die Ansicht,
//! Takte und Taktzahlen der Partitur bleiben unverändert.
use super::*;
use velin_command::SetMarksCommand;
use velin_layout::{Bar, Entry, Wrap};
use velin_model::Barline;

/// Was der Auszug vorübergehend einzeln zeigt.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) enum Unfold {
    #[default]
    Nothing,
    /// Den Block um diesen Takt.
    Around(usize),
    /// Alles, etwa beim Schreiben.
    All,
}

/// Teilt vor einem Takt oder hebt die Teilung wieder auf.
pub(super) fn toggle(session: &mut DocumentSession, staff: usize, slot: usize) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let bar = grid.locate(slot)?.0;
    let instrument = score.instrument_at(staff);
    let instrument_id = instrument.ok_or("Diese Notenzeile gibt es nicht.")?.id();
    let scope = MarkScope::Instrument { instrument_id };
    let anchor = MarkAnchor::Position {
        time: TimeAnchor::measure_start(score.measures[bar].id()),
    };
    let mut list = score.marks.clone();
    let before = list.len();
    list.retain(|m| (m.kind, m.scope, m.anchor) != (MarkKind::RestBreak, scope, anchor));
    if list.len() == before {
        let order = session.revision().get().checked_add(1);
        let order = order.ok_or("Revision zu groß")?;
        let mut mark = Mark::new(id()?, MarkKind::RestBreak, anchor, order)?;
        mark.scope = scope;
        list.push(mark);
    }
    session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    Ok(())
}

/// Fasst leere Takte zu Blöcken zusammen. `marks` sind die gezeigten Zeichen.
pub(super) fn gather(
    score: &Score,
    grid: &TickGrid<'_>,
    part: ObjectId,
    lines: &[(i8, Vec<Vec<Entry>>)],
    marks: &[Value],
    unfold: Unfold,
    bars: &mut [Bar],
) -> Result<()> {
    if unfold == Unfold::All {
        return Ok(());
    }
    let count = bars.len();
    let silent = |entry: &Entry| entry.heads.is_empty() && entry.signs.is_empty();
    let mut empty: Vec<_> = (0..count)
        .map(|bar| lines.iter().all(|l| l.1[bar].iter().all(silent)))
        .collect();
    // Ein Block endet vor jedem Takt mit einer Grenze.
    let mut edge = vec![false; count + 1];
    for (i, pair) in bars.windows(2).enumerate() {
        let (a, b) = (&pair[0], &pair[1]);
        let same = (a.numerator, a.denominator, a.fifths) == (b.numerator, b.denominator, b.fifths)
            && a.groups == b.groups
            && a.key == b.key
            && a.face == b.face
            && a.staves
                .iter()
                .map(|s| &s.now)
                .eq(b.staves.iter().map(|s| &s.now))
            && a.clefs == b.clefs;
        let (left, right) = (&score.measures[i], &score.measures[i + 1]);
        let plain = left.right_barline() == Barline::Single && left.section() == right.section();
        let wish = matches!(b.wrap, Wrap::Line | Wrap::Page);
        let wish = wish || b.opens || b.gap > 0.;
        edge[i + 1] = !same || !plain || a.close || b.open || wish;
    }
    for mark in marks {
        let number = |key: &str| mark[key].as_u64().and_then(|n| usize::try_from(n).ok());
        let Some(slot) = number("slot") else {
            continue;
        };
        let bar = grid.locate(slot.min(grid.end() - 1))?.0;
        let end = number("end")
            .unwrap_or(slot + 1)
            .clamp(slot + 1, grid.end());
        let last = grid.locate(end - 1)?.0;
        let starts = slot == grid.bounds()[bar];
        match mark["kind"].as_str().unwrap_or("") {
            // Worte, Dynamik und freie Linien ändern nichts an der Stille und
            // stehen am Block.
            "dynamic" | "hairpin" | "text" | "score" | "expression" | "switch" | "line" => {}
            "mark" | "tempo" | "segno" | "coda" | "place" if starts => edge[bar] = true,
            "volta" => (edge[bar], edge[last + 1]) = (true, true),
            "gradual" => {
                (edge[bar], edge[last + 1]) = (true, true);
                empty[bar] &= starts;
                empty[last] &= end == grid.bounds()[last + 1];
            }
            "jump" | "times" => edge[last + 1] = true,
            _ => empty[bar..=last].fill(false),
        }
    }
    for mark in score.marks.iter().filter(|m| m.kind == MarkKind::RestBreak) {
        let own = MarkScope::Instrument {
            instrument_id: part,
        };
        if let (true, MarkAnchor::Position { time }) = (mark.scope == own, mark.anchor) {
            edge[grid.locate(grid.position(time)?)?.0] = true;
        }
    }
    let mut from = 0;
    while from < count {
        let mut to = from + 1;
        while empty[from] && to < count && empty[to] && !edge[to] {
            to += 1;
        }
        let open = matches!(unfold, Unfold::Around(bar) if (from..to).contains(&bar));
        if to - from > 1 && !open {
            bars[from].block = u16::try_from(to - from)?;
            bars[from + 1..to].iter_mut().for_each(|b| b.block = 0);
        }
        from = to;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;
    const BAR: usize = TickGrid::WHOLE;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    /// Klavierauszug eines Duos. Das Klavier spielt nur im letzten Takt.
    fn part(count: usize) -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":count,"meter":"4/4","title":"Pausen","ensemble":["flute","piano"]}),
        );
        for (staff, bar) in [(0, 2), (1, count - 1)] {
            ok(
                &mut e,
                json!({"op":"insert","staff":staff,"slot":bar*BAR,"pitch":4,"length":0}),
            );
        }
        ok(&mut e, json!({"op":"lens","part":1,"written":true}));
        e
    }
    /// Längen der Blöcke, einzelne Takte zählen 1.
    fn blocks(state: &Value) -> Vec<u64> {
        let bars = state["bars"].as_array().unwrap().iter();
        let sizes = bars.map(|b| b["block"].as_u64().unwrap_or(1));
        sizes.filter(|n| *n > 0).collect()
    }
    fn state(e: &mut Editor) -> Value {
        ok(e, json!({"op":"state"}))
    }

    /// MS-112: Eine Probenmarke zu Beginn von Takt 4 teilt sechs Takte.
    #[test]
    fn a_rehearsal_mark_splits_the_block() {
        let mut e = part(7);
        let before = state(&mut e);
        assert_eq!(blocks(&before), [6, 1]);
        let shape = &before["bars"][0]["gathered"];
        let (from, to) = (shape[1].as_f64().unwrap(), shape[2].as_f64().unwrap());
        assert!((to - from - 6. * velin_layout::SPACE) > 0.);
        // Der Block teilt sich seine Breite, damit Klick und Marke stimmen.
        let bars = before["bars"].as_array().unwrap();
        for pair in bars.windows(2) {
            assert!(pair[0]["origin"].as_f64() < pair[1]["origin"].as_f64());
        }
        ok(
            &mut e,
            json!({"op":"text","kind":"mark","staff":0,"slot":3*BAR,"text":""}),
        );
        let split = state(&mut e);
        assert_eq!(blocks(&split), [3, 3, 1]);
        assert_eq!(split["bars"].as_array().unwrap().len(), 7);
        // Die Partitur zeigt weiterhin jeden Takt.
        ok(&mut e, json!({"op":"lens","part":null,"written":false}));
        assert_eq!(blocks(&state(&mut e)), [1; 7]);
    }
    /// MS-113: Der Aufbruch bleibt beim Speichern und ändert keine Taktzahl.
    #[test]
    fn a_block_breaks_before_a_chosen_bar() {
        let mut e = part(9);
        let split = ok(
            &mut e,
            json!({"op":"restbreak","staff":0,"slot":5*BAR+48*U}),
        );
        assert_eq!(blocks(&split), [5, 3, 1]);
        assert_eq!(split["bars"].as_array().unwrap().len(), 9);
        let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        ok(&mut e, json!({"op":"lens","part":1,"written":true}));
        assert_eq!(blocks(&state(&mut e)), [5, 3, 1]);
        ok(&mut e, json!({"op":"lens","part":0,"written":true}));
        assert_eq!(blocks(&state(&mut e)), [2, 1, 6]);
        ok(&mut e, json!({"op":"lens","part":1,"written":true}));
        ok(&mut e, json!({"op":"restbreak","staff":0,"slot":5*BAR}));
        assert_eq!(blocks(&state(&mut e)), [8, 1]);
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(blocks(&state(&mut e)), [5, 3, 1]);
    }
    #[test]
    fn a_new_note_dissolves_only_its_bar() {
        let mut e = part(9);
        let state = ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":4*BAR,"pitch":2,"length":-2}),
        );
        assert_eq!(blocks(&state), [4, 1, 3, 1]);
        let state = ok(&mut e, json!({"op":"unfold","bar":1}));
        assert_eq!(blocks(&state), [1, 1, 1, 1, 1, 3, 1]);
        assert_eq!(
            blocks(&ok(&mut e, json!({"op":"unfold","all":true}))),
            [1; 9]
        );
        assert_eq!(blocks(&ok(&mut e, json!({"op":"unfold"}))), [4, 1, 3, 1]);
        ok(
            &mut e,
            json!({"op":"lens","part":1,"written":true,"single":true}),
        );
        assert_eq!(blocks(&super::tests::state(&mut e)), [1; 9]);
    }
    #[test]
    fn changes_and_signs_keep_blocks_apart() {
        let mut e = part(13);
        ok(
            &mut e,
            json!({"op":"key","first":3,"last":12,"text":"g-dur","notes":"keep"}),
        );
        ok(
            &mut e,
            json!({"op":"form","kind":"repeat","first":5,"last":6}),
        );
        assert_eq!(blocks(&state(&mut e)), [3, 2, 2, 5, 1]);
        ok(
            &mut e,
            json!({"op":"text","kind":"text","staff":0,"slot":9*BAR+48*U,"text":"Dämpfer"}),
        );
        assert_eq!(blocks(&state(&mut e)), [3, 2, 2, 5, 1]);
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":9*BAR,"text":"mf"}),
        );
        assert_eq!(blocks(&state(&mut e)), [3, 2, 2, 5, 1]);
    }
    /// Worte stehen über dem Block, ohne ihn zu teilen oder sich zu verdecken.
    #[test]
    fn words_stay_above_the_block() {
        let mut e = part(9);
        for (kind, slot, text) in [
            ("text", 0, "Dämpfer nehmen"),
            ("text", 2 * BAR + 48 * U, "langsam vorbereiten"),
            ("score", 3 * BAR, "Zweite Strophe"),
            ("score", 4 * BAR + 48 * U, "Bühne dunkel"),
            ("expression", 5 * BAR, "dolce"),
        ] {
            ok(
                &mut e,
                json!({"op":"text","kind":kind,"staff":0,"slot":slot,"text":text}),
            );
        }
        // Abschnitte wie „INTRO“ kommen aus MuseScore als Linie mit Text.
        for bar in [0, 6] {
            ok(
                &mut e,
                json!({"op":"expression","staff":0,"slot":bar*BAR,"end":(bar+1)*BAR,"text":"linie INTRO"}),
            );
        }
        let state = state(&mut e);
        let lines = state["marks"].as_array().unwrap().iter();
        assert_eq!(lines.filter(|m| m["kind"] == "line").count(), 2);
        assert_eq!(blocks(&state), [8, 1]);
        let marks = state["marks"].as_array().unwrap().iter();
        let words = marks.filter(|m| ["text", "score"].contains(&m["kind"].as_str().unwrap()));
        let mut seen: Vec<(f64, f64)> = words
            .map(|m| {
                let run = &m["runs"][0];
                (run[0].as_f64().unwrap(), run[1].as_f64().unwrap())
            })
            .collect();
        assert_eq!(seen.len(), 4);
        // Was sich waagerecht träfe, steht auf verschiedenen Höhen.
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        for pair in seen.windows(2) {
            let apart = (pair[1].1 - pair[0].1).abs();
            assert!(apart > 10. || pair[1].0 - pair[0].0 > 140., "{seen:?}");
        }
    }
}
