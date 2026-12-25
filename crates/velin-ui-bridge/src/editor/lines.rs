//! Freie Linien mit Text: durchgezogen, gestrichelt oder gepunktet, mit
//! eigenem Anfangs-, Fortsetzungs- und Endtext und wählbaren Enden.
use super::*;
use velin_command::SetMarksCommand;
use velin_layout::{SPACE, Sheet};

/// Textgröße und Höhe der Linie über der Grundlinie des Texts.
const SIZE: f64 = 17.;
const RISE: f64 = 5.;

const ROMAN: [&str; 12] = [
    "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Stroke {
    Solid,
    #[default]
    Dashed,
    Dotted,
    /// Nur der Text, ohne Linie.
    None,
}
/// Was in den Parametern des Zeichens steht. Die Enden trägt `Mark::line`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(default)]
pub(super) struct Spec {
    pub(super) style: Stroke,
    pub(super) start: String,
    pub(super) next: String,
    pub(super) finish: String,
    pub(super) below: bool,
}
impl Spec {
    pub(super) fn read(mark: &Mark) -> Option<Self> {
        match &mark.parameters {
            MarkParameters::Text(text) => serde_json::from_str(text).ok(),
            _ => None,
        }
    }
    pub(super) fn parameters(&self) -> Result<MarkParameters> {
        Ok(MarkParameters::Text(serde_json::to_string(self)?))
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Tip {
    #[default]
    Open,
    Hook,
    Arrow,
    Circle,
}
const fn tip(own: LineEnd) -> &'static str {
    match own {
        LineEnd::Open => "open",
        LineEnd::Hook => "hook",
        LineEnd::Arrow => "arrow",
        LineEnd::Circle => "circle",
    }
}
impl From<Tip> for LineEnd {
    fn from(own: Tip) -> Self {
        match own {
            Tip::Open => Self::Open,
            Tip::Hook => Self::Hook,
            Tip::Arrow => Self::Arrow,
            Tip::Circle => Self::Circle,
        }
    }
}

/// Ändert eine vorhandene Linie. Ohne Angabe bleibt alles, wie es ist.
#[derive(Deserialize)]
pub(super) struct Change {
    id: String,
    style: Option<Stroke>,
    start: Option<String>,
    next: Option<String>,
    finish: Option<String>,
    below: Option<bool>,
    left: Option<Tip>,
    right: Option<Tip>,
    #[serde(flatten)]
    reach: wedges::Reach,
}
fn checked(text: &str) -> Result<String> {
    let text = text.trim();
    if text.chars().count() > 80 || text.chars().any(char::is_control) {
        return Err("Ein Linientext hat höchstens 80 Zeichen in einer Zeile.".into());
    }
    Ok(text.to_owned())
}
/// Liest „linie gestrichelt unten rit. … a tempo“ oder „pfeil zum Steg“.
fn parse(text: &str) -> Result<Option<(Spec, LineData, bool)>> {
    let text = text.trim();
    let (name, rest) = text.split_once(' ').unwrap_or((text, ""));
    let mut ends = LineData::default();
    let mut spec = Spec::default();
    match name.to_lowercase().as_str() {
        "linie" | "textlinie" => {}
        "pfeil" => {
            ends.right_end = LineEnd::Arrow;
            spec.style = Stroke::Solid;
        }
        "barré" | "barre" => {
            let fret = rest.trim().parse::<usize>().ok();
            let name = fret.and_then(|n| ROMAN.get(n.checked_sub(1)?));
            let name = name.ok_or("Ein Barré liegt am Bund 1 bis 12, etwa barré 5.")?;
            spec.style = Stroke::Solid;
            spec.start = format!("B {name}");
            spec.next = format!("({})", spec.start);
            ends.right_end = LineEnd::Hook;
            return Ok(Some((spec, ends, false)));
        }
        _ => return Ok(None),
    }
    let mut rest = rest.trim();
    let mut everyone = false;
    loop {
        let (word, after) = rest.split_once(' ').unwrap_or((rest, ""));
        match word.to_lowercase().as_str() {
            "gestrichelt" => spec.style = Stroke::Dashed,
            "gepunktet" => spec.style = Stroke::Dotted,
            "durchgezogen" => spec.style = Stroke::Solid,
            "alle" if !everyone => everyone = true,
            "unten" => spec.below = true,
            "oben" => spec.below = false,
            "haken" => ends.right_end = LineEnd::Hook,
            _ => break,
        }
        rest = after.trim();
    }
    let split = ["…", "...", "->", "→"]
        .iter()
        .find_map(|s| rest.split_once(s));
    let (start, finish) = split.unwrap_or((rest, ""));
    spec.start = checked(start)?;
    spec.finish = checked(finish)?;
    if !spec.start.is_empty() {
        spec.next = format!("({})", spec.start);
    }
    Ok(Some((spec, ends, everyone)))
}
pub(super) fn command(
    session: &mut DocumentSession,
    lane: Lane,
    slot: usize,
    last: Option<usize>,
    text: &str,
) -> Result<bool> {
    let off = text.trim().eq_ignore_ascii_case("ohne linie");
    let wanted = parse(text)?;
    if wanted.is_none() && !off {
        return Ok(false);
    }
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let missing = "Diese Notenzeile gibt es nicht.";
    let line = score.staff_at(lane.staff).ok_or(missing)?;
    if slot >= grid.end() {
        return Err("Hier endet das Stück.".into());
    }
    let scope = MarkScope::Staff {
        staff_id: line.id(),
    };
    let at = last.unwrap_or(slot).max(slot).min(grid.end() - 1);
    let (bar, offset) = grid.locate(at)?;
    let own = lane.at(line, bar)?.iter().find(|e| e.offset == offset);
    let end = match own {
        Some(event) => at + grid.duration(event)?,
        None => grid.bounds()[bar + 1],
    };
    let mut list = score.marks.clone();
    if let Some((mut spec, ends, everyone)) = wanted {
        spec.below &= !everyone;
        let order = session.revision().get().checked_add(1);
        let anchor = MarkAnchor::TimeSpan {
            start: grid.anchor(slot)?,
            end: grid.anchor(end)?,
        };
        let order = order.ok_or("Revision zu groß")?;
        let mut mark = Mark::new(id()?, MarkKind::TechniqueLine, anchor, order)?;
        mark.scope = if everyone { MarkScope::Default } else { scope };
        mark.parameters = spec.parameters()?;
        mark.line = Some(ends);
        list.push(mark);
    } else {
        let mut touched = Vec::new();
        for mark in &list {
            if let MarkAnchor::TimeSpan { start, end: stop } = mark.anchor
                && mark.kind == MarkKind::TechniqueLine
                && (mark.scope == scope || mark.scope == MarkScope::Default)
                && grid.position(start)? < end
                && grid.position(stop)? > slot
            {
                touched.push(mark.id());
            }
        }
        if touched.is_empty() {
            return Err("Hier gibt es keine Linie.".into());
        }
        list.retain(|m| !touched.contains(&m.id()));
    }
    session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    Ok(true)
}
pub(super) fn change(session: &mut DocumentSession, change: &Change) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let mut list = score.marks.clone();
    let own = list
        .iter_mut()
        .find(|m| m.kind == MarkKind::TechniqueLine && m.id().to_string() == change.id);
    let own = own.ok_or("Diese Linie gibt es nicht mehr.")?;
    let mut spec = Spec::read(own).ok_or("Diese Linie ist nicht lesbar.")?;
    spec.style = change.style.unwrap_or(spec.style);
    spec.below = change.below.unwrap_or(spec.below);
    for (wish, place) in [
        (&change.start, &mut spec.start),
        (&change.next, &mut spec.next),
        (&change.finish, &mut spec.finish),
    ] {
        if let Some(text) = wish {
            *place = checked(text)?;
        }
    }
    own.parameters = spec.parameters()?;
    let mut ends = own.line.clone().unwrap_or_default();
    ends.left_end = change.left.map_or(ends.left_end, LineEnd::from);
    ends.right_end = change.right.map_or(ends.right_end, LineEnd::from);
    own.line = Some(ends);
    let MarkAnchor::TimeSpan { start, end } = own.anchor else {
        return Err("Diese Linie ist nicht lesbar.".into());
    };
    let to = wedges::target(score, &grid, &change.reach, own.scope, grid.position(end)?)?;
    if to <= grid.position(start)? || to > grid.end() {
        return Err("Das Ziel muss nach dem Start liegen.".into());
    }
    let end = grid.anchor(to)?;
    own.anchor = MarkAnchor::TimeSpan { start, end };
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(())
}
/// Angaben ohne Lage für Satz und Fenster.
pub(super) fn describe(mark: &Mark) -> Option<Value> {
    let spec = Spec::read(mark)?;
    let ends = mark.line.clone().unwrap_or_default();
    Some(json!({
        "kind":"line","value":spec.start,"next":spec.next,"finish":spec.finish,
        "style":spec.style,"below":spec.below,"left":tip(ends.left_end),"right":tip(ends.right_end)
    }))
}

/// Zeichnet eine Linie je System neu. Ihre Texte stehen am Anfang, am Beginn
/// jeder weiteren Zeile und am Ende.
pub(super) fn draw(mark: &mut Value, sheet: &mut Sheet<'_>) {
    let number = |key: &str| mark[key].as_u64().unwrap_or(0) as usize;
    let text = |key: &str| mark[key].as_str().unwrap_or("").to_owned();
    let (first, next, finish) = (text("value"), text("next"), text("finish"));
    let (staff, slot, end) = (number("staff"), number("slot"), number("end"));
    let above = mark["below"] != true;
    let (style, left, right) = (text("style"), text("left"), text("right"));
    let (mut strokes, mut dashed) = (Vec::new(), Vec::new());
    let mut runs = fonts::Runs::default();
    let italic = fonts::Style::Italic;
    let parts = labels::stretches(sheet, slot, end, 8.);
    let count = parts.len();
    let mut tips = Vec::new();
    for (i, (row, from, to)) in parts.into_iter().enumerate() {
        let (opens, closes) = (i == 0, i + 1 == count);
        let words = if opens { &first } else { &next };
        let last = if closes { finish.as_str() } else { "" };
        let wide = |t: &str| rich::width(t, SIZE, italic);
        let from = if opens { from + 3. } else { from };
        let least = from + wide(words) + wide(last) + if last.is_empty() { 12. } else { 30. };
        let to = to.max(least);
        let y = sheet.free(staff, row, (from, to), above, (34., 13., 4.));
        let edge = if above { y - 13. } else { y + 4. };
        sheet.take(staff, row, (from, to), above, edge);
        if opens {
            mark["y"] = y.into();
        }
        let height = y - RISE;
        if opens {
            tips.push(json!([row, from, height]));
        }
        if closes {
            tips.push(json!([row, to, height]));
        }
        let mut begin = from;
        let mut stop = to;
        for run in [(words.as_str(), from), (last, to - wide(last))] {
            if run.0.is_empty() {
                continue;
            }
            let first = runs.0.len();
            rich::line(&mut runs, run.0, (run.1, y), SIZE, italic);
            for piece in &mut runs.0[first..] {
                if let Some(piece) = piece.as_array_mut() {
                    piece.push(row.into());
                }
            }
        }
        if !words.is_empty() {
            begin += wide(words) + 6.;
        }
        if !last.is_empty() {
            stop -= wide(last) + 6.;
        }
        if style == "none" || stop - begin < 3. {
            continue;
        }
        // Das Ende zeigt zur Zeile hin.
        let hook = if above { SPACE } else { -SPACE };
        let mut cap = |kind: &str, x: f64, way: f64| match kind {
            "hook" => strokes.push(json!([row, x, height, x, height + hook])),
            "arrow" => {
                for side in [-1., 1.] {
                    let tail = (x + way * 8., height + side * 3.6);
                    strokes.push(json!([row, x, height, tail.0, tail.1]));
                }
            }
            "circle" => {
                const R: f64 = 3.6;
                let point = |k: usize| {
                    let turn = k as f64 / 12. * std::f64::consts::TAU;
                    (x + way * R + R * turn.cos(), height + R * turn.sin())
                };
                for k in 0..12 {
                    let (a, b) = (point(k), point(k + 1));
                    strokes.push(json!([row, a.0, a.1, b.0, b.1]));
                }
            }
            _ => {}
        };
        if opens {
            cap(&left, begin, 1.);
        }
        if closes {
            cap(&right, stop, -1.);
        }
        if opens && left == "circle" {
            begin += 7.2;
        }
        if closes && right == "circle" {
            stop -= 7.2;
        }
        match style.as_str() {
            "solid" => strokes.push(json!([row, begin, height, stop, height])),
            "dotted" => {
                let mut x = begin;
                while x < stop - 1.4 {
                    strokes.push(json!([row, x, height, x + 1.4, height]));
                    x += 5.2;
                }
            }
            _ => dashed.push(json!([row, begin, height, stop])),
        }
    }
    mark["runs"] = runs.0.into();
    mark["strokes"] = strokes.into();
    mark["dashed"] = dashed.into();
    mark["edges"] = tips.into();
}

/// Ende einer Klammer der Datei.
pub(super) fn tip_of(node: &velin_format::xml::Node) -> LineEnd {
    match node.attribute("line-end") {
        Some("up" | "down" | "both") => LineEnd::Hook,
        Some("arrow") => LineEnd::Arrow,
        _ => LineEnd::Open,
    }
}
impl Spec {
    pub(super) fn import(node: &velin_format::xml::Node, start: String, below: bool) -> Self {
        Self {
            style: match node.attribute("line-type") {
                Some("dashed") => Stroke::Dashed,
                Some("dotted") => Stroke::Dotted,
                _ => Stroke::Solid,
            },
            next: if start.is_empty() {
                String::new()
            } else {
                format!("({start})")
            },
            start,
            finish: String::new(),
            below,
        }
    }
}
/// Anfang und Ende für MusicXML.
pub(super) fn export(mark: &Mark, number: usize) -> Option<(String, String)> {
    let spec = Spec::read(mark)?;
    let ends = mark.line.clone().unwrap_or_default();
    let shape = |own: LineEnd| match own {
        LineEnd::Hook if spec.below => "up",
        LineEnd::Hook => "down",
        LineEnd::Arrow => "arrow",
        LineEnd::Open | LineEnd::Circle => "none",
    };
    let line = match spec.style {
        Stroke::Solid | Stroke::None => "solid",
        Stroke::Dashed => "dashed",
        Stroke::Dotted => "dotted",
    };
    let words = |text: &str| match text {
        "" => String::new(),
        text => format!(
            "{}</direction-type><direction-type>",
            rich::export(text, fonts::Style::Italic)
        ),
    };
    let bracket = |kind: &str, own| {
        let end = shape(own);
        format!(
            "<bracket type=\"{kind}\" line-end=\"{end}\" line-type=\"{line}\" number=\"{number}\"/>"
        )
    };
    let start = format!("{}{}", words(&spec.start), bracket("start", ends.left_end));
    let stop = format!("{}{}", words(&spec.finish), bracket("stop", ends.right_end));
    Some((start, stop))
}
