//! Harfenpedale als Diagramm oder als Tonnamen. Ohne Angabe folgen die
//! sieben Pedale der Tonart am Cursor.
use super::*;
use velin_command::SetMarksCommand;
use velin_notation::{ChordSymbol, Tone};

/// Reihenfolge der Pedale, links drei und rechts vier.
const ORDER: [PitchStep; 7] = [
    PitchStep::D,
    PitchStep::C,
    PitchStep::B,
    PitchStep::E,
    PitchStep::F,
    PitchStep::G,
    PitchStep::A,
];
/// Stellung je Pedal als „-0+“, dahinter „ text“ für Tonnamen.
pub(super) fn parse(text: &str) -> Option<([i8; 7], bool)> {
    let (signs, words) = match text.strip_suffix(" text") {
        Some(signs) => (signs, true),
        None => (text, false),
    };
    let mut all = [0; 7];
    if signs.chars().count() != 7 {
        return None;
    }
    for (own, c) in all.iter_mut().zip(signs.chars()) {
        *own = match c {
            '-' => -1,
            '0' => 0,
            '+' => 1,
            _ => return None,
        };
    }
    Some((all, words))
}
fn show(all: [i8; 7], words: bool) -> String {
    let sign = |a: &i8| ['-', '0', '+'][(a + 1) as usize];
    let text: String = all.iter().map(sign).collect();
    if words { format!("{text} text") } else { text }
}
pub(super) fn command(
    session: &mut DocumentSession,
    lane: Lane,
    slot: usize,
    text: &str,
) -> Result<bool> {
    let lower = text.trim().to_lowercase();
    let own = ["harfenpedale", "pedale"];
    let off = lower == "ohne pedale" || lower == "ohne harfenpedale";
    let rest = own.iter().find_map(|n| lower.strip_prefix(n));
    if !off && rest.is_none_or(|r| !r.is_empty() && !r.starts_with(' ')) {
        return Ok(false);
    }
    let rest = rest.unwrap_or("").trim();
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    if slot >= grid.end() {
        return Err("Hier endet das Stück.".into());
    }
    let part = score.instrument_at(lane.staff);
    let part = part.ok_or("Diese Notenzeile gibt es nicht.")?;
    let scope = MarkScope::Instrument {
        instrument_id: part.id(),
    };
    let anchor = MarkAnchor::Position {
        time: grid.anchor(slot)?,
    };
    let mut list = score.marks.clone();
    let old = list
        .iter()
        .position(|m| m.kind == MarkKind::HarpPedal && m.scope == scope && m.anchor == anchor);
    if off {
        list.remove(old.ok_or("Hier stehen keine Harfenpedale.")?);
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
        return Ok(true);
    }
    let known = old.and_then(|i| match &list[i].parameters {
        MarkParameters::Text(text) => parse(text),
        _ => None,
    });
    let (all, words) = match (rest, known) {
        ("text", Some((all, _))) => (all, true),
        ("diagramm", Some((all, _))) => (all, false),
        ("text" | "diagramm", None) => {
            return Err("Setze zuerst Pedale, etwa pedale fis cis.".into());
        }
        _ => {
            let key = key::fifths(score, lane.staff, grid.locate(slot)?.0)?;
            // Quinten der sieben Stufen, F beginnt.
            let mut all = ORDER.map(|step| {
                let place = [1, 3, 5, 0, 2, 4, 6][step as usize];
                (key + 6 - place).div_euclid(7)
            });
            for name in rest.split([' ', ',', '|', '/']).filter(|n| !n.is_empty()) {
                let read = ChordSymbol::parse(name);
                let tone = read.root.filter(|_| read.suffix.is_empty());
                let Some(Tone(step, alter)) = tone else {
                    return Err(
                        format!("„{name}“ ist kein Ton. Beispiele sind fis, b und es.").into(),
                    );
                };
                let place = ORDER.iter().position(|o| *o == step);
                all[place.ok_or("Pedal fehlt")?] = alter;
            }
            (all, known.is_some_and(|k| k.1))
        }
    };
    let parameters = MarkParameters::Text(show(all, words));
    if let Some(old) = old {
        list[old].parameters = parameters;
    } else {
        let order = session.revision().get().checked_add(1);
        let order = order.ok_or("Revision zu groß")?;
        let mut mark = Mark::new(id()?, MarkKind::HarpPedal, anchor, order)?;
        (mark.scope, mark.parameters) = (scope, parameters);
        list.push(mark);
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(true)
}
/// Pedale für MusicXML und zurück.
pub(super) fn export(text: &str) -> Option<String> {
    let (all, _) = parse(text)?;
    let letters = ["D", "C", "B", "E", "F", "G", "A"];
    let one = |(step, alter): (&&str, &i8)| {
        format!(
            "<pedal-tuning><pedal-step>{step}</pedal-step><pedal-alter>{alter}</pedal-alter></pedal-tuning>"
        )
    };
    let all: String = letters.iter().zip(&all).map(one).collect();
    Some(format!("<harp-pedals>{all}</harp-pedals>"))
}
pub(super) fn import(node: &velin_format::xml::Node) -> String {
    let letters = ["D", "C", "B", "E", "F", "G", "A"];
    let all = letters.map(|step| {
        let mut own = node.all("pedal-tuning");
        let own = own.find(|t| t.value("pedal-step") == Some(step));
        let alter = own.and_then(|t| t.number::<f64>("pedal-alter"));
        alter.map_or(0, |a| (a.round() as i8).clamp(-1, 1))
    });
    show(all, false)
}
/// Beide Zeilen der Tonnamen.
fn names(all: [i8; 7]) -> [String; 2] {
    let name = |i: usize| Tone(ORDER[i], all[i]).name();
    let join = |r: std::ops::Range<usize>| r.map(name).collect::<Vec<_>>().join(" ");
    [join(0..3), join(3..7)]
}
const SIZE: f64 = 15.;
const EM: f64 = 34.;
pub(super) fn width(text: &str) -> f64 {
    match parse(text) {
        Some((all, true)) => {
            let wide = |t: &String| fonts::serif(t, SIZE);
            names(all).iter().map(wide).fold(0., f64::max)
        }
        _ => 2. * EM,
    }
}
/// Bild ab `x` über der Grundlinie `y`.
pub(super) fn draw(text: &str, (x, y): (f64, f64)) -> fonts::Runs {
    let mut runs = fonts::Runs::default();
    let Some((all, words)) = parse(text) else {
        return runs;
    };
    if words {
        for (line, own) in names(all).iter().enumerate() {
            let y = y + (line as f64 - 1.) * 1.2 * SIZE;
            runs.add(own, (x, y), SIZE, fonts::Style::Roman);
        }
        return runs;
    }
    let mut x = x;
    for (i, own) in all.iter().enumerate() {
        if i == 3 {
            runs.0
                .push(json!([x, y, EM, "\u{E683}", fonts::Style::Music as u8]));
            x += EM / 4.;
        }
        let glyph = ["\u{E680}", "\u{E681}", "\u{E682}"][(own + 1) as usize];
        runs.0
            .push(json!([x, y, EM, glyph, fonts::Style::Music as u8]));
        x += EM / 4.;
    }
    runs
}
