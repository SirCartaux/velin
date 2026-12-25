//! Griffbilder über der Zeile, ihr Vorschlag aus dem Akkord und die Übersicht.
use super::*;
use std::fmt::Write as _;
use velin_command::SetMarksCommand;
use velin_notation::{ChordSymbol, Grip, grips};
use velin_tuning::Board;

#[derive(Debug, Deserialize)]
pub(super) struct Wish {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    /// Griff als Text, leer entfernt ihn. Ohne Text gilt ein Vorschlag.
    text: Option<String>,
    /// Welcher Vorschlag gemeint ist.
    #[serde(default)]
    turn: usize,
    /// Ob das Bild über der Zeile steht. Ohne Bild spielt der Griff trotzdem.
    shown: Option<bool>,
    /// Gilt für jedes gleiche Akkordsymbol dieses Instruments.
    #[serde(default)]
    same: bool,
}
/// Zeile, Stelle, Griff und Sichtbarkeit. Ohne Angabe bleibt sie.
type Change = (usize, usize, Option<Grip>, Option<bool>);

/// Leere Saiten von der tiefsten zur höchsten und ihre Bünde. Ohne eigenes
/// Griffbrett gilt die Gitarre, etwa für ein Leadsheet.
fn neck(score: &Score, staff: usize, bar: usize) -> (Vec<u8>, u8) {
    let own = Board::at(score, staff, bar);
    let own = own.or_else(|| velin_tuning::usual("guitar-nylon").map(|s| Board::new(&s)));
    own.map_or((Vec::new(), 0), |b| {
        (b.open.iter().rev().copied().collect(), b.frets)
    })
}
fn scope(score: &Score, staff: usize) -> Result<MarkScope> {
    let part = score.instrument_at(staff);
    let part = part.ok_or("Diese Notenzeile gibt es nicht.")?;
    Ok(MarkScope::Instrument {
        instrument_id: part.id(),
    })
}
fn text_of(mark: &Mark) -> &str {
    match &mark.parameters {
        MarkParameters::Text(text) => text,
        _ => "",
    }
}
/// Zeichen einer Art an einer Stelle.
fn there(marks: &[Mark], kind: MarkKind, scope: MarkScope, anchor: MarkAnchor) -> Option<&Mark> {
    let own = |m: &&Mark| m.kind == kind && m.scope == scope && m.anchor == anchor;
    marks.iter().find(own)
}
/// Ob `mark` der Griff dieses Akkordsymbols ist, sichtbar oder nicht.
pub(super) fn belongs(mark: &Mark, symbol: &Mark) -> bool {
    symbol.kind == MarkKind::ChordSymbol
        && mark.kind == MarkKind::Fretboard
        && mark.scope == symbol.scope
        && mark.anchor == symbol.anchor
}
/// Gewählte Zeichen und dahinter die Griffe ihrer Akkordsymbole. Ein Griff ist
/// ein eigenes Zeichen, gehört aber zu seinem Symbol.
pub(super) fn with_symbols(score: &Score, ids: &[String]) -> Vec<String> {
    let find = |id: &String| score.marks.iter().find(|m| m.id().to_string() == *id);
    let is_grip = |id: &&String| find(id).is_some_and(|m| m.kind == MarkKind::Fretboard);
    let mut all: Vec<String> = ids.iter().filter(|id| !is_grip(id)).cloned().collect();
    let own = all.iter().filter_map(find);
    let held = own.filter_map(|s| score.marks.iter().find(|m| belongs(m, s)));
    let held: Vec<String> = held.map(|m| m.id().to_string()).collect();
    for id in ids.iter().filter(is_grip).cloned().chain(held) {
        if !all.contains(&id) {
            all.push(id);
        }
    }
    all
}
/// Ob ein Griff auf die Saiten dieser Zeile passt.
pub(super) fn suits(score: &Score, staff: usize, bar: usize, mark: &Mark) -> bool {
    mark.kind != MarkKind::Fretboard
        || Grip::parse(text_of(mark))
            .is_ok_and(|g| g.strings.len() == neck(score, staff, bar).0.len())
}
/// Übliche Griffe eines Akkordsymbols.
fn of_symbol(symbol: &ChordSymbol, (open, frets): &(Vec<u8>, u8)) -> Vec<Grip> {
    let Some((tones, bass)) = symbol.classes() else {
        return Vec::new();
    };
    grips(open, *frets, &tones, bass)
}
/// Vorschläge an einer Stelle: aus dem Symbol, sonst aus den Noten.
fn proposals(score: &Score, grid: &TickGrid<'_>, lane: Lane, slot: usize) -> Result<Vec<Grip>> {
    let bar = grid.locate(slot)?.0;
    let neck = neck(score, lane.staff, bar);
    let anchor = MarkAnchor::Position {
        time: grid.anchor(slot)?,
    };
    let scope = scope(score, lane.staff)?;
    if let Some(mark) = there(&score.marks, MarkKind::ChordSymbol, scope, anchor) {
        let key = key::fifths(score, lane.staff, bar)?;
        return Ok(of_symbol(&ChordSymbol::in_key(text_of(mark), key), &neck));
    }
    let own = links::chords(score, grid, lane)?;
    let Some(own) = own.into_iter().find(|c| c.0 == slot && c.3.len() > 1) else {
        return Ok(Vec::new());
    };
    let mut all = Vec::new();
    if let Some(board) = Board::at(score, lane.staff, bar) {
        // Zuerst der Griff, der wirklich dort steht.
        let mut strings = vec![None; neck.0.len()];
        let places = board.places(own.3);
        for (string, fret) in places.iter().flatten() {
            let count = strings.len();
            strings[count - 1 - string] = Some(*fret);
        }
        if places.iter().all(Option::is_some) {
            let mut grip = Grip {
                strings,
                ..Grip::default()
            };
            grip.settle();
            all.extend(Grip::parse(&grip.text()));
        }
    }
    let mut keys: Vec<_> = own.3.iter().filter_map(velin_tuning::midi).collect();
    keys.sort_unstable();
    let bass = keys.first().map_or(0, |k| k % 12);
    let mut tones: Vec<_> = keys.iter().map(|k| (k % 12, true)).collect();
    tones.sort_unstable();
    tones.dedup();
    let more = grips(&neck.0, neck.1, &tones, bass);
    all.extend(more);
    let mut known = Vec::new();
    all.retain(|g| {
        let fresh = !known.contains(&g.strings);
        known.push(g.strings.clone());
        fresh
    });
    Ok(all)
}
/// Angaben für das Fenster an einer Stelle.
pub(super) fn describe(score: &Score, lane: Lane, slot: usize) -> Result<Value> {
    let grid = TickGrid::new(score)?;
    let bar = grid.locate(slot)?.0;
    let all = proposals(score, &grid, lane, slot)?;
    let shapes: Vec<_> = all.iter().map(shape).collect();
    let all: Vec<_> = all.iter().map(Grip::text).collect();
    Ok(json!({"open":neck(score, lane.staff, bar).0,"grips":all,"shapes":shapes}))
}
pub(super) fn apply(session: &mut DocumentSession, wish: &Wish) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    if wish.slot >= grid.end() {
        return Err("Hier endet das Stück.".into());
    }
    let scope = scope(score, wish.lane.staff)?;
    let anchor = MarkAnchor::Position {
        time: grid.anchor(wish.slot)?,
    };
    let old = there(&score.marks, MarkKind::Fretboard, scope, anchor);
    let grip =
        match wish.text.as_deref().map(str::trim) {
            Some("") => None,
            Some(text) => {
                let count = neck(score, wish.lane.staff, grid.locate(wish.slot)?.0).0;
                let own = Grip::parse(text)?;
                if own.strings.len() != count.len() {
                    return Err(format!("Dieser Griff braucht {} Saiten.", count.len()).into());
                }
                Some(own)
            }
            // Nur die Sichtbarkeit ändert sich.
            None if wish.shown.is_some() && old.is_some() => {
                old.map(|m| Grip::parse(text_of(m))).transpose()?
            }
            None => {
                let all = proposals(score, &grid, wish.lane, wish.slot)?;
                let own = all.get(wish.turn % all.len().max(1)).cloned();
                Some(own.ok_or(
                    "Hier steht weder ein lesbares Akkordsymbol noch ein greifbarer Akkord.",
                )?)
            }
        };
    let mut all = vec![(wish.lane.staff, wish.slot, grip, wish.shown)];
    if wish.same {
        let own = there(&score.marks, MarkKind::ChordSymbol, scope, anchor);
        let own = own.ok_or("Hier steht kein Akkordsymbol.")?;
        for mark in &score.marks {
            let same = mark.kind == MarkKind::ChordSymbol && mark.scope == scope;
            if let MarkAnchor::Position { time } = mark.anchor
                && same
                && mark.anchor != anchor
                && mark.parameters == own.parameters
            {
                let (grip, shown) = (all[0].2.clone(), all[0].3);
                all.push((wish.lane.staff, grid.position(time)?, grip, shown));
            }
        }
    }
    let list = placed(session, score, &grid, &all)?;
    store(session, list)
}
/// Setzt, ersetzt oder entfernt Griffbilder in einer neuen Liste.
fn placed(
    session: &DocumentSession,
    score: &Score,
    grid: &TickGrid<'_>,
    all: &[Change],
) -> Result<Vec<Mark>> {
    let order = session.revision().get().checked_add(1);
    let order = order.ok_or("Revision zu groß")?;
    let mut list = score.marks.clone();
    for (staff, slot, grip, shown) in all {
        let anchor = MarkAnchor::Position {
            time: grid.anchor(*slot)?,
        };
        let scope = scope(score, *staff)?;
        let own =
            |m: &Mark| m.kind == MarkKind::Fretboard && m.scope == scope && m.anchor == anchor;
        let old = list.iter().position(own);
        let text = grip.as_ref().map(|g| MarkParameters::Text(g.text()));
        match (old, text) {
            (Some(old), Some(text)) => {
                list[old].parameters = text;
                list[old].visible = shown.unwrap_or(list[old].visible);
            }
            (Some(old), None) => {
                list.remove(old);
            }
            (None, Some(text)) => {
                let mut mark = Mark::new(id()?, MarkKind::Fretboard, anchor, order)?;
                (mark.scope, mark.parameters) = (scope, text);
                mark.visible = shown.unwrap_or(true);
                list.push(mark);
            }
            (None, None) => {}
        }
    }
    Ok(list)
}
fn store(session: &mut DocumentSession, list: Vec<Mark>) -> Result<()> {
    let score = &session.document().scores[0];
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(())
}
pub(super) fn command(
    session: &mut DocumentSession,
    lane: Lane,
    slot: usize,
    end: Option<usize>,
    text: &str,
) -> Result<bool> {
    let lower = text.trim().to_lowercase();
    if ["griffübersicht", "ohne griffübersicht"].contains(&lower.as_str()) {
        frames::overview(session, !lower.starts_with("ohne"))?;
        return Ok(true);
    }
    if let Some(rest) = lower.strip_prefix("griff ") {
        let text = Some(rest.trim().to_owned()).filter(|r| r != "auto");
        let turn = 0;
        apply(
            session,
            &Wish {
                lane,
                slot,
                text,
                turn,
                shown: Some(true),
                same: false,
            },
        )?;
        return Ok(true);
    }
    let off = lower == "ohne griffe" || lower == "ohne griff";
    if !off && lower != "griffe" {
        return Ok(false);
    }
    // Ohne Bereich gelten alle Akkordsymbole des Instruments.
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let range = match end {
        Some(end) => slot..=end,
        None if lower == "ohne griff" => slot..=slot,
        None => 0..=grid.end(),
    };
    let scope = scope(score, lane.staff)?;
    let kind = if off {
        MarkKind::Fretboard
    } else {
        MarkKind::ChordSymbol
    };
    let mut all = Vec::new();
    for mark in score
        .marks
        .iter()
        .filter(|m| m.kind == kind && m.scope == scope)
    {
        let MarkAnchor::Position { time } = mark.anchor else {
            continue;
        };
        let at = grid.position(time)?;
        if !range.contains(&at) {
            continue;
        }
        let grip = match off {
            true => None,
            false => {
                // Eigene Griffe bleiben stehen, verborgene erscheinen.
                let old = there(&score.marks, MarkKind::Fretboard, scope, mark.anchor);
                let own = match old {
                    Some(old) if old.visible => continue,
                    Some(old) => Grip::parse(text_of(old)).ok(),
                    None => proposals(score, &grid, lane, at)?.into_iter().next(),
                };
                let Some(own) = own else { continue };
                Some(own)
            }
        };
        all.push((lane.staff, at, grip, Some(true)));
    }
    if all.is_empty() {
        return Err(if off {
            "Hier stehen keine Griffbilder."
        } else {
            "Hier steht kein Akkordsymbol ohne Griffbild."
        }
        .into());
    }
    let list = placed(session, score, &grid, &all)?;
    store(session, list)?;
    Ok(true)
}

/// Versetzt Akkordsymbole und Griffbilder der Instrumente in einem Bereich.
/// Ein vorgeschlagener Griff wird zum üblichen Griff des neuen Akkords.
pub(super) fn carried(
    score: &Score,
    grid: &TickGrid<'_>,
    parts: &[ObjectId],
    range: std::ops::Range<usize>,
    by: Transposition,
) -> Result<Option<(Vec<Mark>, usize)>> {
    let mut list = score.marks.clone();
    let mut count = 0;
    for mark in &mut list {
        let MarkAnchor::Position { time } = mark.anchor else {
            continue;
        };
        if !matches!(mark.kind, MarkKind::ChordSymbol | MarkKind::Fretboard)
            || matches!(mark.scope, MarkScope::Instrument { instrument_id } if !parts.contains(&instrument_id))
        {
            continue;
        }
        let at = grid.position(time)?;
        if !range.contains(&at) {
            continue;
        }
        let MarkParameters::Text(text) = &mark.parameters else {
            continue;
        };
        if mark.kind == MarkKind::ChordSymbol {
            // Eine Zahl folgt der Tonart von selbst.
            if ChordSymbol::is_number(text) {
                continue;
            }
            let chord = ChordSymbol::parse(text).moved(by)?;
            mark.parameters = MarkParameters::Text(chord.text());
            count += 1;
            continue;
        }
        let bar = grid.locate(at)?.0;
        let line = score.staves().position(|s| {
            matches!(mark.scope, MarkScope::Instrument { instrument_id } if s.owner_instrument == instrument_id)
        });
        let neck = neck(score, line.unwrap_or(0), bar);
        let grip = Grip::parse(text)?;
        let symbol = there(&score.marks, MarkKind::ChordSymbol, mark.scope, mark.anchor);
        let symbol = symbol.map(|m| ChordSymbol::parse(text_of(m)));
        let usual = |s: &ChordSymbol| of_symbol(s, &neck).into_iter().next();
        let fresh = match symbol {
            Some(old) if usual(&old).is_some_and(|g| g.strings == grip.strings) => {
                usual(&old.moved(by)?)
            }
            _ => None,
        };
        let semitones = i8::try_from(by.chromatic_semitones() % 12)?;
        let moved = fresh.or_else(|| grip.moved(semitones, neck.1));
        let moved = moved.ok_or("Ein Griffbild lässt sich nicht so weit versetzen.")?;
        mark.parameters = MarkParameters::Text(moved.text());
        count += 1;
    }
    Ok((list != score.marks).then_some((list, count)))
}

/// Abstand der Saiten und Bünde eines Bilds.
const STRING: f64 = 7.4;
const FRET: f64 = 9.;
/// Raum für o und x darüber und die Finger darunter.
const HEAD: f64 = 10.;
const FOOT: f64 = 12.;
fn numbered(grip: &Grip) -> bool {
    grip.fingers.iter().any(|f| *f > 0)
}
/// Breite des Gitters und des ganzen Bilds mit dem Startbund, dann die Höhe.
pub(super) fn size(grip: &Grip) -> (f64, f64, f64) {
    let grid = (grip.strings.len() - 1) as f64 * STRING;
    let label = match grip.start() {
        1 => 0.,
        from => 4. + fonts::width(&roman(from), 10., fonts::Style::Roman),
    };
    let foot = if numbered(grip) { FOOT } else { 2. };
    (
        grid,
        grid + label,
        HEAD + f64::from(grip.rows()) * FRET + foot,
    )
}
fn roman(number: u8) -> String {
    let mut rest = number;
    let mut text = String::new();
    for (value, sign) in [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while rest >= value {
            text += sign;
            rest -= value;
        }
    }
    text
}
/// Zeichnet ein Bild, `x` nennt die tiefste Saite und `top` die Oberkante.
/// Flächen sind Rechtecke mit runden Ecken.
pub(super) fn draw(
    grip: &Grip,
    (x, top): (f64, f64),
    row: usize,
    runs: &mut Vec<Value>,
    fills: &mut Vec<Value>,
) {
    let mut fill = |x: f64, y: f64, w: f64, h: f64, r: f64| fills.push(json!([row, x, y, w, h, r]));
    let (wide, _, _) = size(grip);
    let (from, rows) = (grip.start(), f64::from(grip.rows()));
    let y = top + HEAD;
    let string = |i: usize| x + i as f64 * STRING;
    let line = |fret: u8| y + (f64::from(fret - from) + 0.5) * FRET;
    for i in 0..grip.strings.len() {
        fill(string(i) - 0.35, y, 0.7, rows * FRET, 0.);
    }
    for i in 0..=grip.rows() {
        fill(
            x - 0.35,
            y + f64::from(i) * FRET - 0.35,
            wide + 0.7,
            0.7,
            0.,
        );
    }
    if from == 1 {
        fill(x - 0.35, y - 1.6, wide + 0.7, 2.2, 0.);
    }
    for &barre in &grip.barres {
        if let Some((a, b)) = grip.reach(barre) {
            fill(
                string(a) - 2.8,
                line(barre) - 2.2,
                string(b) - string(a) + 5.6,
                4.4,
                2.2,
            );
        }
    }
    let music = fonts::Style::Music as u8;
    for (i, fret) in grip.strings.iter().enumerate() {
        match fret {
            Some(0) => runs.push(json!([
                string(i) - 2.7,
                y - 3.,
                37.,
                "\u{E85A}",
                music,
                row
            ])),
            None => runs.push(json!([
                string(i) - 2.7,
                y - 3.,
                37.,
                "\u{E859}",
                music,
                row
            ])),
            Some(fret) => fill(string(i) - 2.9, line(*fret) - 2.9, 5.8, 5.8, 2.9),
        }
        let finger = match grip.fingers.get(i) {
            Some(5) => "T".to_owned(),
            Some(n) if *n > 0 => n.to_string(),
            _ => continue,
        };
        let half = fonts::width(&finger, 11., fonts::Style::Roman) / 2.;
        let foot = y + rows * FRET + 10.5;
        runs.push(json!([
            string(i) - half,
            foot,
            11.,
            finger,
            fonts::Style::Roman as u8,
            row
        ]));
    }
    if from > 1 {
        let at = (x + wide + 4., line(from) + 3.4);
        runs.push(json!([
            at.0,
            at.1,
            10.,
            roman(from),
            fonts::Style::Roman as u8,
            row
        ]));
    }
}
/// Mitte des Gitters gegen den Beginn der Note.
pub(super) const MIDDLE: f64 = 5.5;
fn shape(g: &Grip) -> Value {
    let reach: Vec<_> = g.barres.iter().map(|b| g.reach(*b)).collect();
    json!({"strings":g.strings,"start":g.start(),"from":g.from,"rows":g.rows(),
        "barres":g.barres,"reach":reach,"fingers":g.fingers})
}
/// Griff eines Akkordsymbols und ob sein Bild zu sehen ist.
pub(super) fn of_mark(score: &Score, symbol: &Mark) -> Value {
    let own = there(
        &score.marks,
        MarkKind::Fretboard,
        symbol.scope,
        symbol.anchor,
    );
    let own = own.and_then(|m| Some((m, Grip::parse(text_of(m)).ok()?)));
    own.map_or(
        Value::Null,
        |(m, g)| json!({"value":text_of(m),"shown":m.visible,"grip":shape(&g)}),
    )
}
/// Angaben zum Bild für das Fenster.
pub(super) fn parts(text: &str) -> Value {
    match Grip::parse(text) {
        Ok(g) => json!({"kind":"grip","value":text,"grip":shape(&g)}),
        Err(_) => json!({"kind":"grip","value":text}),
    }
}
/// Verschiedene Griffe mit ihrem Symbol, in der Reihenfolge des Stücks.
pub(super) fn distinct(marks: &[Value]) -> Vec<(String, Grip)> {
    let mut own: Vec<_> = marks.iter().filter(|m| m["kind"] == "grip").collect();
    own.sort_by_key(|m| (m["slot"].as_u64(), m["staff"].as_u64()));
    let mut all: Vec<(String, Grip)> = Vec::new();
    for mark in own {
        let same = |m: &&Value| {
            m["kind"] == "chord" && m["slot"] == mark["slot"] && m["staff"] == mark["staff"]
        };
        let name = marks.iter().find(same);
        let name = name.and_then(|m| m["value"].as_str()).unwrap_or("");
        let grip = Grip::parse(mark["value"].as_str().unwrap_or(""));
        if let Ok(grip) = grip
            && !all.iter().any(|a| a.0 == name && a.1 == grip)
        {
            all.push((name.to_owned(), grip));
        }
    }
    all
}

/// Ob ein Akkordsymbol seinen Griff nur mitbringt, ohne ihn zu zeigen.
pub(super) fn veiled(harmony: &velin_format::xml::Node) -> bool {
    harmony.attribute("print-frame") == Some("no")
}
/// Griff als Teil eines Akkordsymbols in MusicXML und zurück.
pub(super) fn export(text: &str) -> Option<String> {
    let grip = Grip::parse(text).ok()?;
    let count = grip.strings.len();
    let mut out = format!(
        "<frame><frame-strings>{count}</frame-strings><frame-frets>{}</frame-frets>",
        grip.rows()
    );
    if grip.start() > 1 {
        write!(out, "<first-fret>{}</first-fret>", grip.start()).ok()?;
    }
    for (i, fret) in grip.strings.iter().enumerate() {
        let Some(fret) = fret else { continue };
        let string = count - i;
        write!(
            out,
            "<frame-note><string>{string}</string><fret>{fret}</fret>"
        )
        .ok()?;
        match grip.fingers.get(i) {
            Some(5) => out += "<fingering>T</fingering>",
            Some(n) if *n > 0 => write!(out, "<fingering>{n}</fingering>").ok()?,
            _ => {}
        }
        for barre in &grip.barres {
            let reach = grip.reach(*barre)?;
            if reach.0 == i {
                out += "<barre type=\"start\"/>";
            } else if reach.1 == i {
                out += "<barre type=\"stop\"/>";
            }
        }
        out += "</frame-note>";
    }
    Some(out + "</frame>")
}
pub(super) fn import(harmony: &velin_format::xml::Node) -> Option<String> {
    let frame = harmony.child("frame")?;
    let count: usize = frame.number("frame-strings").unwrap_or(6);
    let mut grip = Grip {
        strings: vec![None; count.min(12)],
        fingers: vec![0; count.min(12)],
        from: frame.number("first-fret").filter(|f: &u8| *f > 1),
        barres: Vec::new(),
    };
    for note in frame.all("frame-note") {
        let string: usize = note.number("string")?;
        let fret: u8 = note.number("fret")?;
        let at = grip.strings.len().checked_sub(string)?;
        *grip.strings.get_mut(at)? = Some(fret);
        grip.fingers[at] = match note.value("fingering").map(str::trim) {
            Some("T" | "t") => 5,
            Some(own) => own.parse().ok().filter(|f| *f < 5).unwrap_or(0),
            None => 0,
        };
        let mut starts = note.all("barre");
        if fret > 0 && starts.any(|b| b.attribute("type") == Some("start")) {
            grip.barres.push(fret);
        }
    }
    grip.barres.sort_unstable();
    grip.barres.dedup();
    // Ein Startbund, der ohnehin folgt, bleibt nicht als Angabe stehen.
    let from = grip.from.take();
    if grip.start() != from.unwrap_or(1) {
        grip.from = from.or(Some(1));
    }
    let own = Grip::parse(&grip.text());
    own.ok().map(|g| g.text())
}
