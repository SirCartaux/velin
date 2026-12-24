//! Lage der Beschriftungen. Jede weicht den Noten und den vorher gesetzten
//! Zeichen aus, Dynamik einer Zeile teilt sich je System eine Grundlinie.
use super::*;
use std::collections::BTreeMap;
use velin_layout::{SPACE, Sheet};

fn number(mark: &Value, key: &str) -> usize {
    mark[key].as_u64().unwrap_or(0) as usize
}
/// Breite eines Dynamikzeichens in Seiteneinheiten.
fn dynamic_width(text: &str) -> f64 {
    let sum: f64 = text
        .chars()
        .map(|c| match c {
            'm' => 1.7,
            'p' => 1.5,
            's' | 'z' => 0.95,
            _ => 1.2,
        })
        .sum();
    sum * SPACE
}
const BASE: f64 = 58.;

/// Ergänzt je Zeichen `y`, bei Gabeln je System in `rows`. `below` nennt die
/// Zeilen, unter denen Fermaten kopfüber stehen.
pub(super) fn arrange(marks: &mut [Value], sheet: &mut Sheet<'_>, below: &[bool]) {
    let mut lines: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut wide = Vec::new();
    for mark in marks.iter() {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        match mark["kind"].as_str() {
            Some("dynamic") => {
                let half = dynamic_width(mark["value"].as_str().unwrap_or("")) / 2.;
                wide.push((staff, row, (x + 5. - half, x + 5. + half), 1.6 * SPACE));
            }
            Some("hairpin") => {
                let end = number(mark, "end");
                let (last, stop) = sheet.at(end - 1);
                for r in row..=last {
                    let (left, right) = sheet.edges(r);
                    let from = if r == row { x + 17. } else { left };
                    let to = if r == last { stop } else { right };
                    wide.push((staff, r, (from, to.max(from + 7.)), SPACE));
                }
            }
            _ => {}
        }
    }
    for &(staff, row, range, ascent) in &wide {
        let y = sheet.free(staff, row, range, false, (BASE, ascent, 0.6 * SPACE));
        let line = lines.entry((staff, row)).or_insert(BASE);
        *line = line.max(y);
    }
    for (staff, row, range, _) in wide {
        let y = lines[&(staff, row)];
        sheet.take(staff, row, range, false, y + 0.6 * SPACE);
    }
    for mark in marks.iter_mut() {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        match mark["kind"].as_str() {
            Some("dynamic") => mark["y"] = lines[&(staff, row)].into(),
            Some("hairpin") => {
                let last = sheet.at(number(mark, "end") - 1).0;
                let rows = (row..=last).map(|r| lines[&(staff, r)] - 5.);
                mark["rows"] = rows.collect::<Vec<_>>().into();
            }
            Some("fermata") => {
                let range = (x - 6., x + 17.);
                let height = 1.33 * SPACE;
                let under = below.get(staff).copied().unwrap_or(false);
                let y = sheet.free(staff, row, range, !under, (38., 0., 0.));
                let edge = if under { y + height } else { y - height };
                sheet.take(staff, row, range, !under, edge);
                mark["y"] = y.into();
                mark["below"] = under.into();
            }
            _ => {}
        }
    }
    for mark in marks.iter_mut().filter(|m| m["kind"] == "tempo") {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        let width = 30. + 9. * mark["value"].as_str().map_or(0, |v| v.chars().count()) as f64;
        let y = sheet.free(staff, row, (x, x + width), true, (48., 0., 4.));
        sheet.take(staff, row, (x, x + width), true, y - 18.);
        mark["y"] = y.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    /// Seite und Mittellinien aller Systeme.
    fn systems(state: &Value) -> Vec<(u64, Vec<f64>)> {
        serde_json::from_value(state["systems"].clone()).unwrap()
    }
    /// Zeilen weichen nur dort auseinander, wo sie sich sonst berührten.
    #[test]
    fn only_crowded_systems_move_apart() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":40,"meter":"4/4","title":"Lage"}),
        );
        let plain = systems(&ok(&mut e, json!({"op":"state"})));
        assert_eq!(plain.len(), 10);
        assert_eq!(plain[0], (0, vec![205., 309.]));
        assert_eq!(plain[3], (0, vec![943., 1047.]));
        assert_eq!(plain[4], (1, vec![205., 309.]));
        // Weit nach unten und oben greifende Noten im zweiten System.
        for (staff, pitch) in [(0, -9), (1, 9)] {
            ok(
                &mut e,
                json!({"op":"insert","staff":staff,"slot":4*192,"pitch":pitch,"length":-2}),
            );
        }
        let state = ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":4*192,"text":"ff"}),
        );
        let wide = systems(&state);
        assert_eq!(wide[0], plain[0]);
        let gap = |s: &(u64, Vec<f64>)| s.1[1] - s.1[0];
        assert!(gap(&wide[1]) > 104. + SPACE, "{wide:?}");
        assert_eq!(gap(&wide[2]), 104.);
        assert!(wide[2].1[0] > plain[2].1[0]);
        assert!(wide.iter().all(|s| s.1[1] <= 1420.));
        // Das ff steht zwischen den Zeilen und berührt keine Note.
        let y = state["marks"][0]["y"].as_f64().unwrap();
        assert!(y > 58. && y + 5. < gap(&wide[1]) - 5. * SPACE, "{y}");
    }
}
