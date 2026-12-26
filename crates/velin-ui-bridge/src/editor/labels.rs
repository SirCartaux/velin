//! Lage der Beschriftungen. Jede weicht den Noten und den vorher gesetzten
//! Zeichen aus, Dynamik einer Zeile teilt sich je System eine Grundlinie.
use super::*;
use std::collections::BTreeMap;
use velin_layout::{MARGIN, SPACE, Sheet};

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
/// Grundlinie von Dynamik und Gabeln, gut zwei Linienabstände unter der Zeile.
const LOUD: f64 = 40.;
const TEXT: f64 = 17.;
/// Systemtext gilt allen und steht größer und fett.
const SYSTEM: f64 = 21.;
const CHORD: f64 = 22.;

/// Teile eines Akkordsymbols: Grundton, Zusatz, Bass.
fn chord(mark: &Value, x: f64, y: f64) -> (fonts::Runs, f64) {
    let part = |i: usize| mark["parts"][i].as_str().unwrap_or("");
    chords::draw([part(0), part(1), part(2)], (x, y), CHORD)
}
pub(super) fn chord_width(mark: &Value) -> f64 {
    chord(mark, 0., 0.).1
}
fn text_of(mark: &Value) -> &str {
    mark["value"].as_str().unwrap_or("")
}
/// Breite, die ein Zeichen unter oder über seiner Note mindestens braucht.
pub(super) fn needed(mark: &Value) -> Option<f64> {
    Some(match mark["kind"].as_str()? {
        "chord" => chord_width(mark),
        // Das Bild steht mittig über der Note, die Hälfte ragt nach links.
        "grip" => grip_of(mark).map_or(0., |g| grip::size(&g).1 + 4.),
        "analysis" => figures::analysis_width(text_of(mark)),
        "figures" => figures::column_width(text_of(mark)),
        _ => return None,
    })
}
fn expression_width(mark: &Value) -> f64 {
    rich::width(text_of(mark), TEXT, fonts::Style::Italic)
}
/// Halbe Breite der Dynamik je Zeile und Stelle. Lange Stücke haben Hunderte
/// Gabeln, jede fragt danach.
struct Levels(BTreeMap<(usize, usize), f64>);
impl Levels {
    fn read(marks: &[Value]) -> Self {
        let mut all = BTreeMap::new();
        for mark in marks.iter().filter(|m| m["kind"] == "dynamic") {
            let half = dynamic_width(mark["value"].as_str().unwrap_or("")) / 2.;
            // Es zählt die erste an einer Stelle.
            let at = (number(mark, "staff"), number(mark, "slot"));
            all.entry(at).or_insert(half);
        }
        Self(all)
    }
    fn half(&self, staff: usize, slot: usize) -> Option<f64> {
        self.0.get(&(staff, slot)).copied()
    }
    fn between(&self, staff: usize, from: usize, to: usize) -> impl Iterator<Item = (usize, f64)> {
        let own = self.0.range((staff, from)..=(staff, to));
        own.map(|(&(_, slot), &half)| (slot, half))
    }
}

/// Ergänzt je Zeichen `y`, bei Gabeln je System in `rows`. `below` nennt die
/// Zeilen, unter denen Fermaten kopfüber stehen.
pub(super) fn arrange(marks: &mut [Value], sheet: &mut Sheet<'_>, below: &[bool]) {
    octaves(marks, sheet);
    let mut lines: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut wide = Vec::new();
    let mut starts = Vec::new();
    let room = |ascent: f64| (ascent * SPACE, 0.6 * SPACE);
    // Über gesungenem Text steht die Dynamik oben.
    let sung: std::collections::BTreeSet<_> = marks
        .iter()
        .filter(|m| m["kind"] == "lyric")
        .map(|m| number(m, "staff"))
        .collect();
    let levels = Levels::read(marks);
    for mark in marks.iter() {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        match mark["kind"].as_str() {
            Some("dynamic") => {
                let half = dynamic_width(mark["value"].as_str().unwrap_or("")) / 2.;
                wide.push((staff, row, (x + 5. - half, x + 5. + half), room(1.6)));
            }
            Some("expression") => {
                // Steht hinter einem gleichzeitigen Dynamikzeichen.
                let shift = levels.half(staff, slot).map_or(0., |half| 11. + half);
                let width = expression_width(mark);
                let from = (x + shift).min(sheet.edges(row).1 - width).max(60.);
                starts.push(from);
                let more = rich::drop(text_of(mark), TEXT);
                let (up, down) = room(1.4);
                wide.push((staff, row, (from, from + width), (up, down + more)));
            }
            Some("hairpin") => {
                let half = number(mark, "open") as f64 / 20. * SPACE;
                let more = (half - 0.6 * SPACE).max(0.);
                let tilt = mark["tilt"].as_f64().unwrap_or(0.) / 10. * SPACE;
                let (up, down) = (more + (-tilt).max(0.), more + tilt.max(0.));
                for (r, range, _) in course(mark, &levels, sheet) {
                    wide.push((staff, r, range, (SPACE + up, 0.6 * SPACE + down)));
                }
            }
            _ => {}
        }
    }
    for &(staff, row, range, (ascent, descent)) in &wide {
        let above = sung.contains(&staff);
        let least = if above { 40. } else { LOUD };
        let y = sheet.free(staff, row, range, above, (least, ascent, descent));
        let line = lines.entry((staff, row)).or_insert(y);
        *line = if above { line.min(y) } else { line.max(y) };
    }
    for (staff, row, range, (ascent, descent)) in wide {
        let y = lines[&(staff, row)];
        let above = sung.contains(&staff);
        let edge = if above { y - ascent } else { y + descent };
        sheet.take(staff, row, range, above, edge);
    }
    let mut starts = starts.into_iter();
    let courses: Vec<_> = marks
        .iter()
        .filter(|m| m["kind"] == "hairpin")
        .map(|m| course(m, &levels, sheet))
        .collect();
    let mut courses = courses.into_iter();
    for mark in marks.iter_mut() {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        match mark["kind"].as_str() {
            Some("dynamic") => mark["y"] = lines[&(staff, row)].into(),
            Some("expression") => {
                let y = lines[&(staff, row)];
                let from = starts.next().unwrap_or(x);
                let runs = rich::block(text_of(mark), (from, y), TEXT, fonts::Style::Italic);
                mark["x"] = from.into();
                mark["y"] = y.into();
                mark["runs"] = runs.0.into();
            }
            Some("hairpin") => {
                let course = courses.next().unwrap_or_default();
                let y = |row| lines[&(staff, row)];
                hairpin(mark, &course, |row| y(row) - 5.);
                edges(mark, &course, sheet, y);
            }
            Some("fermata") => {
                let slot = number(mark, "slot");
                let x = sheet.silence(staff, slot).map_or(x, |own| own - 5.5);
                mark["x"] = x.into();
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
    for mark in marks.iter_mut().filter(|m| m["kind"] == "line") {
        lines::draw(mark, sheet);
    }
    basses(marks, sheet);
    stages(marks, sheet);
    pedals(marks, sheet);
    let centers = grips(marks, sheet, false);
    symbols(marks, sheet, &centers);
    grips(marks, sheet, true);
    for mark in marks.iter_mut() {
        if mark["kind"] == "text" || mark["kind"] == "score" || mark["kind"] == "switch" {
            let style = match mark["kind"].as_str() {
                Some("text") => fonts::Style::Italic,
                Some("switch") => fonts::Style::Roman,
                _ => fonts::Style::Bold,
            };
            let text = mark["value"].as_str().unwrap_or("").to_owned();
            let size = if mark["kind"] == "score" {
                SYSTEM
            } else {
                TEXT
            };
            let width = rich::width(&text, size, style);
            // Die letzte Zeile steht auf der Grundlinie, frühere darüber.
            let more = rich::drop(&text, size);
            let (staff, row, x, y) = over(mark, sheet, width, (38., 13. + more, 4.));
            // Verborgenes braucht auf dem Blatt keinen Platz.
            if mark["hidden"] != true {
                sheet.take(staff, row, (x, x + width), true, y - 13. - more);
            }
            let runs = rich::block(&text, (x, y - more), size, style);
            mark["runs"] = runs.0.into();
        }
    }
    form(marks, sheet);
    for mark in marks.iter_mut().filter(|m| m["kind"] == "tempo") {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        let marking = mark["value"]
            .as_str()
            .and_then(velin_playback::tempo::parse);
        if let Some(marking) = marking {
            let (mut runs, end) = tempo(&marking, x);
            let y = sheet.free(staff, row, (x, end), true, (48., 0., 4.));
            sheet.take(staff, row, (x, end), true, y - 20.);
            for run in &mut runs.0 {
                run[1] = (y + run[1].as_f64().unwrap_or(0.)).into();
            }
            mark["runs"] = runs.0.into();
            mark["y"] = y.into();
            continue;
        }
        if mark["value"] == "a tempo" {
            // Dieselbe Schrift wie der Verlauf, den es beendet.
            let style = fonts::Style::Italic;
            let end = x + fonts::width("a tempo", 18., style);
            let y = sheet.free(staff, row, (x, end), true, (48., 0., 4.));
            sheet.take(staff, row, (x, end), true, y - 18.);
            mark["runs"] = json!([[x, y, 18., "a tempo", style as u8]]);
            mark["y"] = y.into();
            continue;
        }
        let text = mark["text"].as_str().or(mark["value"].as_str());
        let width = 30. + 9. * text.map_or(0, |v| v.chars().count()) as f64;
        let y = sheet.free(staff, row, (x, x + width), true, (48., 0., 4.));
        sheet.take(staff, row, (x, x + width), true, y - 18.);
        mark["y"] = y.into();
    }
    graduals(marks, sheet);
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
/// Teil einer Gabel in einem System: Reihe, linker und rechter Rand und der
/// Anteil des Weges an beiden Rändern.
type Stretch = (usize, (f64, f64), (f64, f64));
fn course(mark: &Value, levels: &Levels, sheet: &Sheet<'_>) -> Vec<Stretch> {
    let (staff, slot, end) = (
        number(mark, "staff"),
        number(mark, "slot"),
        number(mark, "end"),
    );
    let (row, x) = sheet.at(slot);
    let last = sheet.at(end - 1).0;
    // Breite Stufen brauchen mehr Abstand zur Gabel.
    let level = |slot: usize| levels.half(staff, slot);
    let mut start = x + level(slot).map_or(0., |half| (half + 9.).max(17.));
    // In einer Mehrtaktpause beginnt sie an deren Anfang, hinter der Stufe.
    if let Some((from, begin)) = sheet.gathered(slot) {
        let clear = levels.between(staff, begin, slot);
        let clear = clear.map(|(at, half)| sheet.at(at).1 + (half + 9.).max(17.));
        start = clear.fold(from, f64::max);
    }
    let short = level(end).map_or(7., |half| half.max(7.));
    let part = |at: usize| (at - slot) as f64 / (end - slot) as f64;
    let stretch = |r: usize| {
        let (left, right) = sheet.edges(r);
        let (begin, stop) = sheet.slots(r);
        let from = if r == row { start } else { left - 8. };
        let to = match (r == last, sheet.closes(end)) {
            // Vor einer Eins bleibt sie auf ihrer Seite des Taktstrichs.
            (true, false) => (sheet.at(end).1 - short).min(sheet.walls(end - 1).2 - 4.),
            // Am Ende des Stücks steht die Zieldynamik noch im letzten Takt.
            (true, true) if sheet.at(end).0 == last => right - 26.,
            _ => right - 8.,
        };
        let way = (part(begin.max(slot)), part(stop.min(end)));
        (r, (from, to.max(from + 7.)), way)
    };
    (row..=last).map(stretch).collect()
}
/// Lage der beiden Enden und der vorgeschlagenen Stufen daneben.
fn edges(mark: &mut Value, course: &[Stretch], sheet: &Sheet<'_>, y: impl Fn(usize) -> f64) {
    let (Some(first), Some(last)) = (course.first(), course.last()) else {
        return;
    };
    let tilt = mark["tilt"].as_f64().unwrap_or(0.) / 10. * SPACE;
    let (from, to) = (first.1.0, last.1.1);
    mark["edges"] = json!([
        [first.0, from, y(first.0) - 5.],
        [last.0, to, y(last.0) - 5. + tilt]
    ]);
    let half = |m: &Value| dynamic_width(m["value"].as_str().unwrap_or("")) / 2.;
    let end = sheet.at(number(mark, "end"));
    if let Some(own) = mark["offer"].get_mut("from") {
        own["at"] = json!([first.0, from - 6. - half(own), y(first.0)]);
    }
    if let Some(own) = mark["offer"].get_mut("to") {
        let near = to + 8. + half(own);
        let x = if end.0 == last.0 {
            near.max(end.1 + 5.)
        } else {
            near
        };
        own["at"] = json!([last.0, x, y(last.0)]);
    }
}
/// Linien, Kreis oder Worte einer Gabel. `y` nennt die Mitte je System.
fn hairpin(mark: &mut Value, course: &[Stretch], y: impl Fn(usize) -> f64) {
    const RING: f64 = 0.8 * SPACE;
    let up = mark["value"] == "<";
    let niente = mark["niente"] == true;
    let half = number(mark, "open") as f64 / 20. * SPACE;
    let tilt = mark["tilt"].as_f64().unwrap_or(0.) / 10. * SPACE;
    let (mut strokes, mut dashed) = (Vec::new(), Vec::new());
    let mut runs = fonts::Runs::default();
    for (i, &(row, (from, to), (a, b))) in course.iter().enumerate() {
        let (mut from, mut to) = (from, to);
        let middle = |part: f64| y(row) + tilt * part;
        if mark["words"] == true {
            let line = y(row) + 4.;
            if i == 0 {
                let text = match (up, niente) {
                    (true, false) => "cresc.",
                    (true, true) => "cresc. dal niente",
                    (false, false) => "dim.",
                    (false, true) => "dim. al niente",
                };
                let width = fonts::width(text, TEXT, fonts::Style::Italic);
                let style = fonts::Style::Italic as u8;
                runs.0.push(json!([from, line, TEXT, text, style, row]));
                from += width + 7.;
            }
            if to > from {
                dashed.push(json!([row, from, line - 4., to]));
            }
            continue;
        }
        // Der Kreis sitzt auf der Spitze und verkürzt die Schenkel.
        let music = fonts::Style::Music as u8;
        let ring = |x: f64, y: f64| json!([x, y + RING / 2., 37.3, "\u{E541}", music, row]);
        if niente && up && i == 0 {
            runs.0.push(ring(from, middle(a)));
            from += RING;
        }
        if niente && !up && i + 1 == course.len() {
            to -= RING;
            runs.0.push(ring(to, middle(b)));
        }
        let wide = |part: f64| half * if up { part } else { 1. - part };
        for side in [-1., 1.] {
            let left = middle(a) + side * wide(a);
            let right = middle(b) + side * wide(b);
            strokes.push(json!([row, from, left, to.max(from + 4.), right]));
        }
    }
    mark["strokes"] = strokes.into();
    mark["runs"] = runs.0.into();
    mark["dashed"] = dashed.into();
}
/// Worte, Notenwerte und Zahl einer Tempoangabe auf der Grundlinie null.
fn tempo(marking: &velin_playback::tempo::Marking, x: f64) -> (fonts::Runs, f64) {
    use velin_playback::tempo::{Goal, Unit};
    let mut runs = fonts::Runs::default();
    let mut x = x;
    if !marking.words.is_empty() {
        let text = match marking.change() {
            Some(velin_playback::tempo::Change::Primo) => marking.text(),
            _ => marking.words.clone(),
        };
        x = rich::line(&mut runs, &text, (x, 0.), 18., fonts::Style::Bold) + 7.;
    }
    let Some((unit, goal)) = marking.equation else {
        return (runs, x - 7.);
    };
    let value = |runs: &mut fonts::Runs, x: f64, unit: Unit| {
        let (glyph, width) = match unit.part {
            1 => ('\u{E1D2}', 11.),
            2 => ('\u{E1D3}', 9.),
            4 => ('\u{E1D5}', 9.),
            8 => ('\u{E1D7}', 14.),
            _ => ('\u{E1D9}', 14.),
        };
        let music = fonts::Style::Music as u8;
        runs.0.push(json!([x, 0., 24., glyph.to_string(), music]));
        if unit.dotted {
            runs.0
                .push(json!([x + width + 1., 0., 24., "\u{E1E7}", music]));
        }
        x + width + if unit.dotted { 7. } else { 1. }
    };
    let bracket = !marking.words.is_empty();
    if bracket {
        x = runs.add("(", (x, 0.), 16., fonts::Style::Roman) + 1.;
    }
    x = value(&mut runs, x, unit) + 3.;
    x = runs.add("= ", (x, 0.), 16., fonts::Style::Roman);
    x = match goal {
        Goal::Rate(rate) => runs.add(&rate.to_string(), (x, 0.), 16., fonts::Style::Roman),
        Goal::Unit(unit) => value(&mut runs, x, unit),
    };
    if bracket {
        x = runs.add(")", (x, 0.), 16., fonts::Style::Roman);
    }
    (runs, x)
}
/// Abschnitte einer Linie je System als Zeile, Anfang und Ende. Ein Ende vor
/// dem Zeilenende rückt um `gap` vom nächsten Einsatz ab.
pub(super) fn stretches(
    sheet: &Sheet<'_>,
    slot: usize,
    end: usize,
    gap: f64,
) -> Vec<(usize, f64, f64)> {
    let (first, x) = sheet.at(slot);
    let last = sheet.at(end - 1).0;
    (first..=last)
        .map(|row| {
            let (left, right) = sheet.edges(row);
            let from = if row == first { x - 3. } else { left };
            let wall = sheet.walls(end - 1).2;
            let to = if row == last && !sheet.closes(end) {
                let next = sheet.at(end).1 - gap;
                // Eine offene Lücke schließt vor dem Taktstrich.
                if gap > 5. { next.min(wall - 3.) } else { next }
            } else {
                right - 2.
            };
            (row, from, to.max(from + 12.))
        })
        .collect()
}
/// Worte eines Tempoverlaufs mit gestrichelter Linie bis zu seinem Ende. In
/// jeder weiteren Zeile stehen sie noch einmal in Klammern.
fn graduals(marks: &mut [Value], sheet: &mut Sheet<'_>) {
    const SIZE: f64 = 18.;
    const RISE: f64 = 4.5;
    let style = fonts::Style::Italic;
    // Feste Angaben stehen schon: Zeile, Stelle, rechter Rand und Höhe.
    let known: Vec<(usize, usize, f64, f64)> = marks
        .iter()
        .filter(|m| m["kind"] == "tempo")
        .map(|m| {
            let slot = number(m, "slot");
            let x = sheet.at(slot).1;
            let text = m["text"].as_str().or(m["value"].as_str()).unwrap_or("");
            let runs = m["runs"].as_array().and_then(|r| r.last());
            let end =
                match runs.and_then(|r| Some((r[0].as_f64()?, r[2].as_f64()?, r[3].as_str()?))) {
                    Some((from, size, text)) => from + fonts::width(text, size, fonts::Style::Bold),
                    None => x + 6. + fonts::width(text, SIZE, style),
                };
            (number(m, "staff"), slot, end, m["y"].as_f64().unwrap_or(0.))
        })
        .collect();
    // Neue Höhe fester Angaben, damit alles auf einer Linie steht.
    let mut level: Vec<(usize, usize, f64)> = Vec::new();
    for mark in marks.iter_mut().filter(|m| m["kind"] == "gradual") {
        let (staff, slot, end) = (
            number(mark, "staff"),
            number(mark, "slot"),
            number(mark, "end"),
        );
        let words = text_of(mark).to_owned();
        let beside = |slot: usize| known.iter().find(|k| (k.0, k.1) == (staff, slot));
        let parts = stretches(sheet, slot, end, 12.);
        let mut runs = fonts::Runs::default();
        let mut dashed = Vec::new();
        let mut edges = Vec::new();
        for (i, &(row, from, to)) in parts.iter().enumerate() {
            let (label, from) = match i {
                // Neben „Allegro“ rückt „accel.“ nach rechts.
                0 => (words.clone(), beside(slot).map_or(from + 3., |k| k.2 + 12.)),
                _ => (format!("({words})"), from),
            };
            let after = from + fonts::width(&label, SIZE, style);
            let to = to.max(after + 4.);
            let mut y = sheet.free(staff, row, (from, to), true, (48., 0., 4.));
            let next = beside(end).filter(|_| i + 1 == parts.len() && sheet.at(end).0 == row);
            for near in beside(slot).filter(|_| i == 0).into_iter().chain(next) {
                // Worte derselben Stelle stehen auf einer Höhe.
                y = y.min(near.3);
            }
            sheet.take(staff, row, (from, to), true, y - 18.);
            for near in beside(slot).filter(|_| i == 0).into_iter().chain(next) {
                sheet.take(staff, row, (sheet.at(near.1).1, near.2), true, y - 18.);
                level.push((near.0, near.1, y));
            }
            runs.0.push(json!([from, y, SIZE, label, style as u8, row]));
            if to - after > 14. {
                dashed.push(json!([row, after + 6., y - RISE, to]));
            }
            if i == 0 {
                mark["y"] = y.into();
                edges.push(json!([row, from - 8., y - RISE]));
            }
            if i + 1 == parts.len() {
                edges.push(json!([row, to, y - RISE]));
                if let Some(offer) = mark["offer"].get_mut("to") {
                    let (line, x) = sheet.at(end);
                    let free = sheet.free(staff, line, (x, x + 60.), true, (48., 0., 4.));
                    let y = if line == row { y } else { free };
                    let x = if line == row { x.max(to + 11.) } else { x };
                    offer["at"] = json!([line, x, y]);
                }
            }
        }
        mark["runs"] = runs.0.into();
        mark["dashed"] = dashed.into();
        mark["edges"] = edges.into();
    }
    for (staff, slot, y) in level {
        let own = |m: &&mut Value| {
            m["kind"] == "tempo" && number(m, "staff") == staff && number(m, "slot") == slot
        };
        for mark in marks.iter_mut().filter(own) {
            let lift = y - mark["y"].as_f64().unwrap_or(y);
            if lift >= 0. {
                continue;
            }
            mark["y"] = y.into();
            for run in mark["runs"].as_array_mut().into_iter().flatten() {
                run[1] = (run[1].as_f64().unwrap_or(0.) + lift).into();
            }
        }
    }
}
/// Gestrichelte Linie über den hoch, unter den tief klingenden Noten.
fn octaves(marks: &mut [Value], sheet: &mut Sheet<'_>) {
    for mark in marks.iter_mut().filter(|m| m["kind"] == "octave") {
        let (staff, slot, end) = (
            number(mark, "staff"),
            number(mark, "slot"),
            number(mark, "end"),
        );
        let (glyph, width, above) = match mark["value"].as_str().unwrap_or("") {
            "8va" => ('\u{E511}', 24., true),
            "15ma" => ('\u{E515}', 34., true),
            "8vb" => ('\u{E51C}', 24., false),
            _ => ('\u{E51D}', 34., false),
        };
        let mut runs = fonts::Runs::default();
        let (mut dashed, mut strokes) = (Vec::new(), Vec::new());
        let parts = stretches(sheet, slot, end, 8.);
        let mut tips = Vec::new();
        for (i, &(row, from, to)) in parts.iter().enumerate() {
            let to = to.max(from + width + 6.);
            let y = sheet.free(staff, row, (from, to), above, (34., 13., 2.));
            sheet.take(
                staff,
                row,
                (from, to),
                above,
                if above { y - 14. } else { y + 3. },
            );
            let glyph = glyph.to_string();
            let line = if above { y - 12. } else { y };
            // In jeder Zeile steht die Angabe wieder am Anfang.
            let music = fonts::Style::Music as u8;
            runs.0.push(json!([from, y, 26., glyph, music, row]));
            if i == 0 {
                mark["y"] = y.into();
            }
            dashed.push(json!([row, from + width, line, to]));
            if i == 0 {
                tips.push(json!([row, from, line]));
            }
            if i + 1 == parts.len() {
                tips.push(json!([row, to, line]));
                let hook = if above { 9. } else { -9. };
                strokes.push(json!([row, to, line, to, line + hook]));
            }
        }
        mark["runs"] = runs.0.into();
        mark["dashed"] = dashed.into();
        mark["strokes"] = strokes.into();
        mark["edges"] = tips.into();
    }
}
/// Generalbass: jede Spalte mittig unter ihrem Basston, eine Haltelinie bis
/// zur nächsten Spalte derselben Zeile oder zum Taktende.
fn basses(marks: &mut [Value], sheet: &mut Sheet<'_>) {
    let mut lines: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut starts = Vec::new();
    for mark in marks.iter().filter(|m| m["kind"] == "figures") {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        let width = figures::column_width(text_of(mark)).max(8.);
        let range = (x + 5.5 - width / 2., x + 5.5 + width / 2.);
        let y = sheet.free(staff, row, range, false, (36., 11., 0.));
        let line = lines.entry((staff, row)).or_insert(y);
        *line = line.max(y);
        starts.push((staff, slot, row));
    }
    for mark in marks.iter_mut().filter(|m| m["kind"] == "figures") {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        let y = lines[&(staff, row)];
        let mut runs = fonts::Runs::default();
        let mut strokes = Vec::new();
        let later = starts
            .iter()
            .filter(|s| s.0 == staff && s.2 == row && s.1 > slot);
        let next = later.map(|s| s.1).min();
        let stop = next.map_or_else(|| sheet.walls(slot).2 - 6., |n| sheet.at(n).1 - 5.);
        let all = figures::column(text_of(mark)).unwrap_or_default();
        let (mut left, mut right) = (x, x + 11.);
        for (i, figure) in all.iter().enumerate() {
            let y = y + i as f64 * figures::STEP;
            let wide = fonts::serif(&figure.text, figures::DIGIT);
            let from = x + 5.5 - wide / 2.;
            let to = runs.add(&figure.text, (from, y), figures::DIGIT, fonts::Style::Roman);
            (left, right) = (left.min(from), right.max(to));
            if figure.held {
                let from = if figure.text.is_empty() { x } else { to + 3. };
                strokes.push(json!([row, from, y - 4.5, stop.max(from + 8.), y - 4.5]));
                right = right.max(stop);
            }
        }
        let depth = (all.len().max(1) - 1) as f64 * figures::STEP;
        sheet.take(staff, row, (left, right), false, y + depth + 1.);
        mark["y"] = y.into();
        mark["runs"] = runs.0.into();
        mark["strokes"] = strokes.into();
    }
}
/// Stufen und Funktionen eines Instruments teilen sich je System eine Linie
/// unter seiner letzten Zeile. Harfenpedale stehen ebenso.
fn stages(marks: &mut [Value], sheet: &mut Sheet<'_>) {
    let under = |m: &Value| m["kind"] == "analysis";
    let mut lines: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for mark in marks.iter_mut().filter(|m| under(m)) {
        // Ab hier gilt die Zeile, unter der das Zeichen steht.
        mark["top"] = mark["staff"].clone();
        mark["staff"] = mark["foot"].clone();
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        let range = (x, x + figures::analysis_width(text_of(mark)));
        let y = sheet.free(staff, row, range, false, (BASE - 8., 15., 0.));
        let line = lines.entry((staff, row)).or_insert(y);
        *line = line.max(y);
    }
    for mark in marks.iter_mut().filter(|m| under(m)) {
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, x) = sheet.at(slot);
        let y = lines[&(staff, row)];
        let mut runs = fonts::Runs::default();
        let end = figures::analysis(&mut runs, text_of(mark), (x, y));
        sheet.take(staff, row, (x, end), false, y + 4.);
        mark["y"] = y.into();
        mark["runs"] = runs.0.into();
    }
    for mark in marks.iter_mut().filter(|m| m["kind"] == "harp") {
        let text = text_of(mark).to_owned();
        let width = harp::width(&text);
        let words = text.ends_with("text");
        let (staff, row, x, y) = over(mark, sheet, width, (38., 24., 3.));
        let height = if words { 32. } else { 26. };
        sheet.take(staff, row, (x, x + width), true, y - height);
        mark["runs"] = harp::draw(&text, (x, y)).0.into();
    }
}
/// Pedallinien stehen unter allem anderen, je System auf einer Höhe. Ein
/// Wechsel ist eine Kerbe.
fn pedals(marks: &mut [Value], sheet: &mut Sheet<'_>) {
    const SIGN: f64 = 27.;
    let list: Vec<_> = marks
        .iter()
        .filter(|m| m["kind"] == "pedal")
        .map(|m| {
            let look = text_of(m).to_owned();
            (
                number(m, "staff"),
                number(m, "slot"),
                number(m, "end"),
                look,
            )
        })
        .collect();
    let mut lines: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for &(staff, slot, end, _) in &list {
        for (row, from, to) in stretches(sheet, slot, end, 0.) {
            let y = sheet.free(staff, row, (from, to), false, (BASE, 15., 3.));
            let line = lines.entry((staff, row)).or_insert(y);
            *line = line.max(y);
        }
    }
    for mark in marks.iter_mut().filter(|m| m["kind"] == "pedal") {
        let (staff, slot, end) = (
            number(mark, "staff"),
            number(mark, "slot"),
            number(mark, "end"),
        );
        let look = text_of(mark).to_owned();
        let mut near = list.iter().filter(|p| p.0 == staff);
        let again = near
            .clone()
            .any(|p| p.2 == slot && spans::joins(&p.3, &look));
        let changes = near.any(|p| p.1 == end && spans::joins(&look, &p.3));
        // Der Stern löst das Pedal ohne Linie.
        let star = look == "star";
        let slopes = changes || look == "slopes" || look == "slope-end";
        let mut runs = fonts::Runs::default();
        let mut strokes = Vec::new();
        let parts = stretches(sheet, slot, end, if changes { 3. } else { 8. });
        for (i, &(row, from, to)) in parts.iter().enumerate() {
            let y = lines[&(staff, row)];
            sheet.take(staff, row, (from, to), false, y + 3.);
            let mut from = from;
            if i == 0 {
                mark["y"] = y.into();
                if again || look == "slopes" || look == "slope-start" {
                    strokes.push(json!([row, from, y - 9., from + 5., y]));
                    from += 5.;
                } else if look == "hooks" || look == "slope-end" {
                    strokes.push(json!([row, from, y - 9., from, y]));
                } else {
                    let sign = "\u{E650}";
                    runs.0
                        .push(json!([from, y, 25., sign, fonts::Style::Music as u8]));
                    from += SIGN;
                }
            }
            let closing = i + 1 == parts.len();
            let slope = if closing && slopes { 5. } else { 0. };
            let to = to.max(from + slope + 3.);
            if closing {
                let (first, left, _) = parts[0];
                mark["edges"] = json!([[first, left, lines[&(staff, first)]], [row, to, y]]);
            }
            if star {
                if closing {
                    let sign = "\u{E655}";
                    let at = to.max(from + 4.) - 14.;
                    let style = fonts::Style::Music as u8;
                    runs.0.push(json!([at, y, 25., sign, style, row]));
                }
                continue;
            }
            strokes.push(json!([row, from, y, to - slope, y]));
            if closing {
                strokes.push(json!([row, to - slope, y, to, y - 9.]));
            }
        }
        mark["runs"] = runs.0.into();
        mark["strokes"] = strokes.into();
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
            let from = if row == first { left } else { start - MARGIN };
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
        mark["edges"] = json!([
            [first, left + 2., lines[&first] - 16.],
            [last, right - 2., lines[&last] - 16.]
        ]);
        for row in first..=last {
            let (start, stop) = sheet.edges(row);
            let from = if row == first {
                left + 2.
            } else {
                start - MARGIN
            };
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
        let named = mark["kind"] == "place";
        if !target && !ends && !named {
            continue;
        }
        let style = if target {
            fonts::Style::Music
        } else {
            fonts::Style::Bold
        };
        let (size, height) = if target { (27., 24.) } else { (16., 13.) };
        // „Zur“ mit dem Zeichen statt des Wortes.
        let sign = mark["sign"].as_str().map(str::to_owned);
        let text = match sign {
            Some(_) => "Zur".to_owned(),
            None => text,
        };
        let lead = fonts::width(&text, size, style) + 5.;
        let width = if target {
            22.
        } else if sign.is_some() {
            lead + 17.
        } else {
            fonts::width(&text, size, style)
        };
        let (row, x) = if target || named {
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
        if let (Some(sign), Some(runs)) = (sign, mark["runs"].as_array_mut()) {
            runs.push(json!([
                x + lead,
                y - 5.,
                20.,
                sign,
                fonts::Style::Music as u8
            ]));
        }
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
fn grip_of(mark: &Value) -> Option<velin_notation::Grip> {
    velin_notation::Grip::parse(text_of(mark)).ok()
}
/// Griffbilder einer Zeile stehen je System auf einer Höhe, über den Symbolen.
/// Liefert die Mitte jedes Gitters, mit `set` bekommen sie auch ihren Platz.
fn grips(marks: &mut [Value], sheet: &mut Sheet<'_>, set: bool) -> BTreeMap<(usize, usize), f64> {
    let mut centers = BTreeMap::new();
    let mut lines: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut placed = Vec::new();
    for mark in marks.iter_mut().filter(|m| m["kind"] == "grip") {
        let Some(own) = grip_of(mark) else { continue };
        let (staff, slot) = (number(mark, "staff"), number(mark, "slot"));
        let (row, at) = sheet.at(slot);
        let (grid, wide, high) = grip::size(&own);
        let x = at + grip::MIDDLE - grid / 2.;
        let x = x.min(sheet.edges(row).1 - wide).max(60.);
        centers.insert((staff, slot), x + grid / 2.);
        if !set {
            continue;
        }
        let y = sheet.free(staff, row, (x - 3., x + wide + 3.), true, (32., high, 3.));
        let line = lines.entry((staff, row)).or_insert(y);
        *line = line.min(y);
        placed.push((mark, own, (staff, row), x, (wide, high)));
    }
    for (mark, own, at, x, (wide, high)) in placed {
        let y = lines[&at];
        let (mut runs, mut fills) = (Vec::new(), Vec::new());
        grip::draw(&own, (x, y - high), at.1, &mut runs, &mut fills);
        sheet.take(at.0, at.1, (x - 3., x + wide + 3.), true, y - high);
        mark["x"] = x.into();
        mark["y"] = y.into();
        mark["runs"] = runs.into();
        mark["fills"] = fills.into();
    }
    centers
}
/// Akkordsymbole einer Zeile teilen sich je System eine Grundlinie.
///
/// Unter einem Griffbild steht das Symbol auf dessen Mitte.
fn symbols(marks: &mut [Value], sheet: &mut Sheet<'_>, centers: &BTreeMap<(usize, usize), f64>) {
    let mut lines: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    let mut placed = Vec::new();
    for mark in marks.iter_mut().filter(|m| m["kind"] == "chord") {
        let width = chord_width(mark);
        let (staff, row, mut x, mut y) = over(mark, sheet, width, (36., 18., 4.));
        if let Some(middle) = centers.get(&(staff, number(mark, "slot"))) {
            x = (middle - width / 2.).max(60.);
            y = sheet.free(staff, row, (x, x + width), true, (36., 18., 4.));
            mark["x"] = x.into();
        }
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
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;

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
        assert_eq!(plain.len(), 7);
        assert_eq!(plain[0], (0, vec![205., 309.]));
        // Sechs Akkoladen füllen die Seite bis unten.
        assert_eq!(plain[5], (0, vec![1316., 1420.]));
        assert_eq!(plain[6], (1, vec![205., 309.]));
        // Weit nach unten und oben greifende Noten im zweiten System.
        for (staff, pitch) in [(0, -9), (1, 9)] {
            ok(
                &mut e,
                json!({"op":"insert","staff":staff,"slot":8*192 * U,"pitch":pitch,"length":-2}),
            );
        }
        let state = ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":8*192 * U,"text":"ff"}),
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
