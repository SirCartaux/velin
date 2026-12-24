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
