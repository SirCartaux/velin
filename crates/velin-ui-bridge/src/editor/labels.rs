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
const TEXT: f64 = 17.;
const CHORD: f64 = 19.;

/// Teile eines Akkordsymbols: Grundton, hochgestellte Struktur, Bass.
fn chord(mark: &Value, x: f64, y: f64) -> (fonts::Runs, f64) {
    let mut runs = fonts::Runs::default();
    let part = |i: usize| mark["parts"][i].as_str().unwrap_or("");
    let style = fonts::Style::Roman;
    let mut end = runs.add(part(0), (x, y), CHORD, style);
    let (lift, size) = if part(0).is_empty() {
        (0., CHORD)
    } else {
        (5., 0.76 * CHORD)
    };
    end = runs.add(part(1), (end + 0.5, y - lift), size, style);
    if !part(2).is_empty() {
        end = runs.add(&format!("/{}", part(2)), (end, y), 0.9 * CHORD, style);
    }
    (runs, end - x)
}
pub(super) fn chord_width(mark: &Value) -> f64 {
    chord(mark, 0., 0.).1
}
fn expression_width(mark: &Value) -> f64 {
    fonts::serif(mark["value"].as_str().unwrap_or(""), TEXT)
}

/// Ergänzt je Zeichen `y`, bei Gabeln je System in `rows`. `below` nennt die
/// Zeilen, unter denen Fermaten kopfüber stehen.
pub(super) fn arrange(marks: &mut [Value], sheet: &mut Sheet<'_>, below: &[bool]) {
    let mut lines: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut wide = Vec::new();
    let mut starts = Vec::new();
    // Über gesungenem Text steht die Dynamik oben.
    let sung: std::collections::BTreeSet<_> = marks
        .iter()
        .filter(|m| m["kind"] == "lyric")
        .map(|m| number(m, "staff"))
        .collect();
    for mark in marks.iter() {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        match mark["kind"].as_str() {
            Some("dynamic") => {
                let half = dynamic_width(mark["value"].as_str().unwrap_or("")) / 2.;
                wide.push((staff, row, (x + 5. - half, x + 5. + half), 1.6 * SPACE));
            }
            Some("expression") => {
                // Steht hinter einem gleichzeitigen Dynamikzeichen.
                let before = marks.iter().find(|m| {
                    m["kind"] == "dynamic"
                        && number(m, "staff") == staff
                        && number(m, "slot") == slot
                });
                let shift = before.map_or(0., |m| {
                    11. + dynamic_width(m["value"].as_str().unwrap_or("")) / 2.
                });
                let width = expression_width(mark);
                let from = (x + shift).min(sheet.edges(row).1 - width).max(60.);
                starts.push(from);
                wide.push((staff, row, (from, from + width), 1.4 * SPACE));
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
        let above = sung.contains(&staff);
        let least = if above { 40. } else { BASE };
        let y = sheet.free(staff, row, range, above, (least, ascent, 0.6 * SPACE));
        let line = lines.entry((staff, row)).or_insert(y);
        *line = if above { line.min(y) } else { line.max(y) };
    }
    for (staff, row, range, ascent) in wide {
        let y = lines[&(staff, row)];
        let above = sung.contains(&staff);
        let edge = if above { y - ascent } else { y + 0.6 * SPACE };
        sheet.take(staff, row, range, above, edge);
    }
    let mut starts = starts.into_iter();
    for mark in marks.iter_mut() {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        match mark["kind"].as_str() {
            Some("dynamic") => mark["y"] = lines[&(staff, row)].into(),
            Some("expression") => {
                let y = lines[&(staff, row)];
                let from = starts.next().unwrap_or(x);
                let mut runs = fonts::Runs::default();
                let text = mark["value"].as_str().unwrap_or("");
                runs.add(text, (from, y), TEXT, fonts::Style::Italic);
                mark["x"] = from.into();
                mark["y"] = y.into();
                mark["runs"] = runs.0.into();
            }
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
    chords(marks, sheet);
    for mark in marks.iter_mut() {
        if mark["kind"] == "text" || mark["kind"] == "score" {
            let style = if mark["kind"] == "text" {
                fonts::Style::Italic
            } else {
                fonts::Style::Bold
            };
            let text = mark["value"].as_str().unwrap_or("").to_owned();
            let width = fonts::width(&text, TEXT, style);
            let (staff, row, x, y) = over(mark, sheet, width, (38., 13., 4.));
            sheet.take(staff, row, (x, x + width), true, y - 13.);
            let mut runs = fonts::Runs::default();
            runs.add(&text, (x, y), TEXT, style);
            mark["runs"] = runs.0.into();
        }
    }
    form(marks, sheet);
    for mark in marks.iter_mut().filter(|m| m["kind"] == "tempo") {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        let text = mark["text"].as_str().or(mark["value"].as_str());
        let width = 30. + 9. * text.map_or(0, |v| v.chars().count()) as f64;
        let y = sheet.free(staff, row, (x, x + width), true, (48., 0., 4.));
        sheet.take(staff, row, (x, x + width), true, y - 18.);
        mark["y"] = y.into();
    }
    for mark in marks.iter_mut().filter(|m| m["kind"] == "mark") {
        let text = mark["value"].as_str().unwrap_or("").to_owned();
        let inner = fonts::width(&text, CHORD, fonts::Style::Bold);
        let frame = (inner + 12.).max(24.);
        let (staff, row, x, y) = over(mark, sheet, frame, (46., 20., 6.));
        sheet.take(staff, row, (x, x + frame), true, y - 20.);
        let mut runs = fonts::Runs::default();
        let start = x + (frame - inner) / 2.;
        runs.add(&text, (start, y), CHORD, fonts::Style::Bold);
        mark["runs"] = runs.0.into();
        mark["box"] = json!([x, y - 18.5, frame, 24.]);
    }
}
/// Klammern, Sprünge und ihre Ziele über der obersten Zeile.
fn form(marks: &mut [Value], sheet: &mut Sheet<'_>) {
    // Alle Klammern eines Systems teilen sich eine Höhe.
    let mut lines: BTreeMap<usize, f64> = BTreeMap::new();
    for mark in marks.iter().filter(|m| m["kind"] == "volta") {
        let (first, left, _) = sheet.walls(number(mark, "slot"));
        let (last, _, right) = sheet.walls(number(mark, "end") - 1);
        for row in first..=last {
            let (start, stop) = sheet.edges(row);
            let from = if row == first { left } else { start - 14. };
            let to = if row == last { right } else { stop };
            let y = sheet.free(0, row, (from, to), true, (40., 16., 2.));
            let line = lines.entry(row).or_insert(y);
            *line = line.min(y);
        }
    }
    for mark in marks.iter_mut().filter(|m| m["kind"] == "volta") {
        let (slot, end) = (number(mark, "slot"), number(mark, "end"));
        let (first, left, _) = sheet.walls(slot);
        let (last, _, right) = sheet.walls(end - 1);
        let text = mark["value"].as_str().unwrap_or("").to_owned();
        let mut strokes = Vec::new();
        for row in first..=last {
            let (start, stop) = sheet.edges(row);
            let from = if row == first { left + 2. } else { start - 14. };
            let to = if row == last { right - 2. } else { stop };
            let y = lines[&row];
            sheet.take(0, row, (from, to), true, y - 17.);
            strokes.push(json!([row, from, y - 16., to, y - 16.]));
            if row == first {
                strokes.push(json!([row, from, y - 16., from, y - 1.]));
                let mut runs = fonts::Runs::default();
                runs.add(&text, (from + 6., y - 1.), 15., fonts::Style::Roman);
                mark["runs"] = runs.0.into();
                mark["y"] = y.into();
            }
            if row == last && mark["closed"] == true {
                strokes.push(json!([row, to, y - 16., to, y - 1.]));
            }
        }
        mark["strokes"] = strokes.into();
    }
    for mark in marks.iter_mut() {
        let text = mark["value"].as_str().unwrap_or("").to_owned();
        let target = mark["kind"] == "segno" || mark["kind"] == "coda";
        let ends = mark["kind"] == "jump" || mark["kind"] == "times";
        if !target && !ends {
            continue;
        }
        let style = if target {
            fonts::Style::Music
        } else {
            fonts::Style::Bold
        };
        let (size, height) = if target { (27., 24.) } else { (16., 13.) };
        let width = if target {
            22.
        } else {
            fonts::width(&text, size, style)
        };
        let (row, x) = if target {
            let (row, left, _) = sheet.walls(number(mark, "slot"));
            (row, left - 4.)
        } else {
            let (row, _, right) = sheet.walls(number(mark, "end") - 1);
            (row, right - width)
        };
        let y = sheet.free(0, row, (x, x + width), true, (36., height, 4.));
        sheet.take(0, row, (x, x + width), true, y - height);
        mark["x"] = x.into();
        mark["y"] = y.into();
        // Ein Zeichen am Taktende darf in ein anderes System gehören.
        mark["row"] = row.into();
        mark["runs"] = json!([[x, y, size, text, style as u8]]);
    }
}
/// Freier Platz über der Zeile. Lange Texte rücken vom Rand nach innen.
fn over(
    mark: &mut Value,
    sheet: &Sheet<'_>,
    width: f64,
    room: (f64, f64, f64),
) -> (usize, usize, f64, f64) {
    let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
    let (row, x) = sheet.at(slot);
    let x = x.min(sheet.edges(row).1 - width).max(60.);
    let y = sheet.free(staff, row, (x, x + width), true, room);
    mark["x"] = x.into();
    mark["y"] = y.into();
    (staff, row, x, y)
}
/// Akkordsymbole einer Zeile teilen sich je System eine Grundlinie.
fn chords(marks: &mut [Value], sheet: &mut Sheet<'_>) {
    let mut lines: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut placed = Vec::new();
    for mark in marks.iter_mut().filter(|m| m["kind"] == "chord") {
        let width = chord_width(mark);
        let (staff, row, x, y) = over(mark, sheet, width, (36., 18., 4.));
        let line = lines.entry((staff, row)).or_insert(y);
        *line = line.min(y);
        placed.push((staff, row, (x, x + width)));
    }
    for &(staff, row, range) in &placed {
        sheet.take(staff, row, range, true, lines[&(staff, row)] - 18.);
    }
    let own = marks.iter_mut().filter(|m| m["kind"] == "chord");
    for (mark, (staff, row, (x, _))) in own.zip(placed) {
        let y = lines[&(staff, row)];
        mark["y"] = y.into();
        mark["runs"] = chord(mark, x, y).0.0.into();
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
