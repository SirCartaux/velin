//! Zeichen an Noten: Artikulationen, Spieltechniken, Verzierungen, Tremolo,
//! Atemzeichen, Fingersätze und Legatobögen. Ein Befehl schaltet ein Zeichen
//! für die ganze Auswahl ein oder, wenn es überall steht, wieder aus.
use super::lens::Lens;
use super::*;
use std::collections::HashMap;
use velin_command::SetMarksCommand;
use velin_layout::{End, Sheet, Sign};

/// Kennung, Gruppe und Suchwörter. In einer Gruppe steht höchstens eines,
/// nur Punkt und Strich ergeben zusammen Portato.
const NAMES: [(&str, u8, &[&str]); 21] = [
    ("staccato", 0, &["staccato", "punkt"]),
    ("tenuto", 0, &["tenuto", "strich"]),
    ("staccatissimo", 0, &["staccatissimo", "keil"]),
    (
        "staccatissimo-drop",
        0,
        &["staccatissimo tropfen", "staccatissimo drop"],
    ),
    (
        "staccatissimo-stroke",
        0,
        &["staccatissimo strich", "spiccato", "staccatissimo stroke"],
    ),
    ("accent", 1, &["akzent", "accent"]),
    ("stress", 1, &["betonung", "stress"]),
    ("marcato", 1, &["marcato", "dach"]),
    ("soft-accent", 1, &["weicher akzent", "soft accent"]),
    ("down-bow", 2, &["abstrich", "down bow"]),
    ("up-bow", 2, &["aufstrich", "up bow"]),
    ("open", 3, &["offen", "open"]),
    ("stopped", 3, &["gestopft", "stopped"]),
    ("harmonic", 4, &["flageolett", "harmonic"]),
    ("snap", 5, &["bartók-pizzicato", "bartok-pizzicato", "snap"]),
    ("trill", 6, &["triller", "trill"]),
    ("short-trill", 6, &["praller", "pralltriller"]),
    ("mordent", 6, &["mordent"]),
    ("turn", 6, &["doppelschlag", "turn"]),
    (
        "turn-inverted",
        6,
        &["umgekehrter doppelschlag", "inverted turn"],
    ),
    (
        "laissez-vibrer",
        7,
        &["laissez vibrer", "l.v.", "lv", "klingen lassen"],
    ),
];
/// Art und Angaben eines einzelnen Zeichens nach seinem Namen.
pub(super) fn sign(name: &str) -> Result<Option<(MarkKind, MarkParameters)>> {
    Ok(match parse(name)? {
        Some(Wanted::Sign(kind, parameters)) => Some((kind, parameters)),
        _ => None,
    })
}
/// Alle Zeichen am Einsatz außer Liedtext, etwa für „ohne Zeichen“.
const KINDS: [MarkKind; 4] = [
    MarkKind::Articulation,
    MarkKind::Ornament,
    MarkKind::Tremolo,
    MarkKind::Breath,
];

#[derive(Clone, Debug, PartialEq)]
enum Wanted {
    Sign(MarkKind, MarkParameters),
    /// Mehrere Artikulationen in einem Griff.
    Pair(Vec<MarkParameters>),
    Fingers(Vec<i64>),
    Slur,
    Clear,
}
fn parse(text: &str) -> Result<Option<Wanted>> {
    let text = text.trim().to_lowercase();
    for (id, group, words) in NAMES {
        if id == text || words.contains(&text.as_str()) {
            let kind = if group == 6 {
                MarkKind::Ornament
            } else {
                MarkKind::Articulation
            };
            return Ok(Some(Wanted::Sign(kind, MarkParameters::Text(id.into()))));
        }
    }
    let pair = if text == "portato" {
        "staccato tenuto"
    } else {
        text.as_str()
    };
    let named = |word: &str| {
        let mut all = NAMES.iter().filter(|n| n.1 < 2);
        all.find(|n| n.0 == word || n.2.contains(&word))
    };
    let own: Option<Vec<_>> = pair.split_whitespace().map(named).collect();
    if let Some(own) = own.filter(|o| o.len() > 1) {
        let text = |n: &&(&str, u8, &[&str])| MarkParameters::Text(n.0.into());
        return Ok(Some(Wanted::Pair(own.iter().map(text).collect())));
    }
    if let Some((name, by)) = text.rsplit_once(' ')
        && let Some((id, _)) = beside(name)
    {
        let by = match by {
            "halbton" => 1,
            "ganzton" => 2,
            n => n.parse().unwrap_or(0),
        };
        if !(1..=3).contains(&by) {
            return Err("Die Nebennote liegt einen bis drei Halbtöne entfernt.".into());
        }
        let text = MarkParameters::Text(format!("{id} {by}"));
        return Ok(Some(Wanted::Sign(MarkKind::Ornament, text)));
    }
    let words: Vec<_> = text.split_whitespace().collect();
    let (name, rest) = words.split_first().ok_or("Gib einen Befehl ein.")?;
    Ok(Some(match (*name, rest) {
        ("bogen" | "legato" | "legatobogen" | "slur", []) => Wanted::Slur,
        ("ohne", ["zeichen"]) => Wanted::Clear,
        // Ein ungemessener Wirbel und ein Doppelschlag je Schlag.
        ("wirbel", []) => Wanted::Sign(MarkKind::Tremolo, MarkParameters::Numeric(5)),
        ("diddle" | "doppelschläge", []) => {
            Wanted::Sign(MarkKind::Tremolo, MarkParameters::Numeric(1))
        }
        ("tremolo", rest) => {
            let strokes = match rest {
                [] => 3,
                [n] => n.parse().unwrap_or(0),
                _ => 0,
            };
            if !(1..=4).contains(&strokes) {
                return Err("Ein Tremolo hat 1 bis 4 Striche, etwa tremolo 2.".into());
            }
            Wanted::Sign(MarkKind::Tremolo, MarkParameters::Numeric(strokes))
        }
        ("atem" | "atemzeichen" | "zäsur" | "zaesur" | "breath" | "caesura", rest) => {
            let id = if name.starts_with(['z', 'c']) {
                "caesura"
            } else {
                "breath"
            };
            let text = match rest {
                [] => id.to_owned(),
                [seconds] | [seconds, "s"] => {
                    let seconds = seconds.trim_end_matches('s').replace(',', ".");
                    let seconds = seconds.parse::<f64>().unwrap_or(-1.);
                    if !(0. ..=10.).contains(&seconds) {
                        return Err("Die Pause dauert 0 bis 10 Sekunden, etwa zäsur 1,5.".into());
                    }
                    format!("{id} {}", (seconds * 1000.).round())
                }
                _ => return Ok(None),
            };
            Wanted::Sign(MarkKind::Breath, MarkParameters::Text(text))
        }
        ("finger" | "fingersatz", rest) => {
            let fingers = rest.iter().map(|n| n.parse::<i64>());
            let fingers: std::result::Result<Vec<_>, _> = fingers.collect();
            match fingers {
                Ok(f) if f.iter().all(|n| (0..=5).contains(n)) => Wanted::Fingers(f),
                _ => {
                    return Err(
                        "Finger von unten nach oben als 0 bis 5 angeben, etwa finger 1 3 5.".into(),
                    );
                }
            }
        }
        _ => return Ok(None),
    }))
}
/// Verzierungen mit genau einer Nebennote und ihre Seite.
fn beside(name: &str) -> Option<(&'static str, i64)> {
    let (id, _, _) = NAMES
        .iter()
        .find(|n| n.1 == 6 && (n.0 == name || n.2.contains(&name)))?;
    match *id {
        "trill" | "short-trill" => Some((id, 1)),
        "mordent" => Some((id, -1)),
        _ => None,
    }
}
/// Halbtöne einer Stufe ohne Vorzeichen über C4.
fn tone(height: i64) -> i64 {
    const NATURAL: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];
    12 * height.div_euclid(7) + NATURAL[height.rem_euclid(7) as usize]
}
/// Vorzeichen der Nebennote zu Höhe und Vorzeichen der Hauptnote.
pub(super) fn neighbour(text: &str, height: i64, alter: i64) -> Option<i8> {
    let (name, by) = text.split_once(' ')?;
    let (_, way) = beside(name)?;
    let own = alter + way * by.parse::<i64>().ok()? - (tone(height + way) - tone(height));
    i8::try_from(own).ok().filter(|a| (-2..=2).contains(a))
}
/// Abstand der Nebennote mit diesem Vorzeichen in Halbtönen.
pub(super) fn distance(name: &str, height: i64, alter: i64, sign: i64) -> Option<i64> {
    let (_, way) = beside(name)?;
    let by = way * (tone(height + way) + sign - tone(height) - alter);
    (1..=3).contains(&by).then_some(by)
}
/// „triller b“ nennt ein Vorzeichen der gezeigten Nebennote. Gespeichert wird
/// der Abstand, damit er in jeder Transposition gilt.
pub(super) fn relative(
    score: &Score,
    lens: &Lens,
    (lane, slot, last): (Lane, usize, Option<usize>),
    text: &str,
) -> Result<Option<String>> {
    let lower = text.trim().to_lowercase();
    let Some((name, sign)) = lower.rsplit_once(' ') else {
        return Ok(None);
    };
    let sign = match sign {
        "bb" | "𝄫" => -2,
        "b" | "be" | "♭" => -1,
        "n" | "♮" | "auflösung" => 0,
        "#" | "♯" | "kreuz" => 1,
        "x" | "##" | "𝄪" => 2,
        _ => return Ok(None),
    };
    let Some((id, _)) = beside(name) else {
        return Ok(None);
    };
    let grid = TickGrid::new(score)?;
    let (bar, offset) = grid.locate(slot)?;
    let line = score.staff_at(lane.staff);
    let line = line.ok_or("Diese Notenzeile gibt es nicht.")?;
    let event = lane.at(line, bar)?.iter().find(|e| e.offset == offset);
    let Some(EventKind::Chord { heads }) = event.map(|e| &e.kind) else {
        return Err("Wähle zuerst eine Note.".into());
    };
    if last.is_some_and(|l| l > slot) {
        return Err("Wähle für ein Vorzeichen der Verzierung eine einzelne Note.".into());
    }
    let top = heads.iter().max_by_key(|h| h.sounding.semitones());
    let written = top.ok_or("Wähle zuerst eine Note.")?.written;
    let shown = if lens.written {
        let step = key::written(score, lane.staff, bar)?.1;
        lens::written(written, step)?
    } else {
        ensemble::concert(score, lane.staff, bar).show(written)?
    };
    let alter = shown.alteration().numerator();
    let by = distance(id, written_height(shown).into(), alter, sign);
    let by = by.ok_or("Diese Nebennote läge zu weit von der Hauptnote entfernt.")?;
    Ok(Some(format!("{id} {by}")))
}
fn group(mark: &Mark) -> (MarkKind, u8) {
    let MarkParameters::Text(text) = &mark.parameters else {
        return (mark.kind, 0);
    };
    let name = text.split(' ').next().unwrap_or("");
    let own = |n: &&(&str, u8, &[&str])| n.0 == name;
    let known = NAMES.iter().find(own);
    (mark.kind, known.map_or(0, |n| n.1))
}
/// Ob beide Zeichen nebeneinander bestehen dürfen.
pub(super) fn combine(a: &Mark, b: &Mark) -> bool {
    let short = |m: &Mark| matches!(&m.parameters, MarkParameters::Text(t) if t.starts_with("staccatissimo"));
    group(a) != group(b)
        || (group(a) == (MarkKind::Articulation, 0)
            && a.parameters != b.parameters
            && !short(a)
            && !short(b))
}

/// Führt den Befehl aus, sofern er ein Zeichen an Noten meint.
pub(super) fn command(
    session: &mut DocumentSession,
    lane: Lane,
    slot: usize,
    last: Option<usize>,
    text: &str,
) -> Result<bool> {
    let Some(wanted) = parse(text)? else {
        return Ok(false);
    };
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let line = score.staff_at(lane.staff);
    let line = line.ok_or("Diese Notenzeile gibt es nicht.")?;
    let end = last.unwrap_or(slot).max(slot);
    let mut chords = Vec::new();
    for bar in 0..score.measures.len() {
        for event in lane.at(line, bar)? {
            if let EventKind::Chord { heads } = &event.kind {
                let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                chords.push((at, event.id(), heads));
            }
        }
    }
    chords.sort_by_key(|c| c.0);
    let chosen: Vec<_> = chords
        .iter()
        .filter(|c| (slot..=end).contains(&c.0))
        .collect();
    let Some(&&(first, first_id, heads)) = chosen.first() else {
        return Err("Wähle zuerst eine Note.".into());
    };
    let order = session.revision().get().checked_add(1);
    let order = order.ok_or("Revision zu groß")?;
    let scope = MarkScope::Staff {
        staff_id: line.id(),
    };
    let make = |kind, anchor, parameters| -> Result<Mark> {
        let mut mark = Mark::new(id()?, kind, anchor, order)?;
        mark.scope = scope;
        mark.parameters = parameters;
        Ok(mark)
    };
    let mut list = score.marks.clone();
    match wanted {
        Wanted::Slur => {
            let target = match last.filter(|l| *l > slot) {
                Some(_) => chosen.last().map(|c| c.1),
                None => chords.iter().find(|c| c.0 > first).map(|c| c.1),
            };
            let target = target.filter(|t| *t != first_id);
            let single = last.is_none_or(|l| l <= slot);
            let before = list.len();
            list.retain(|m| match m.anchor {
                MarkAnchor::EventRange { first: a, last: b } if m.kind == MarkKind::Slur => {
                    a != first_id || !(single || Some(b) == target)
                }
                _ => true,
            });
            if list.len() == before {
                let last = target.ok_or("Der Bogen braucht eine zweite Note.")?;
                let anchor = MarkAnchor::EventRange {
                    first: first_id,
                    last,
                };
                list.push(make(MarkKind::Slur, anchor, MarkParameters::None)?);
            }
        }
        Wanted::Clear => {
            let own = |event| chosen.iter().any(|c| c.1 == event);
            list.retain(|m| match m.anchor {
                MarkAnchor::Event { event_id } => !KINDS.contains(&m.kind) || !own(event_id),
                MarkAnchor::EventRange { first, last } => !own(first) && !own(last),
                _ => true,
            });
            if list.len() == score.marks.len() {
                return Err("Hier stehen keine Zeichen an den Noten.".into());
            }
        }
        Wanted::Fingers(fingers) => {
            let mut heads: Vec<_> = heads.iter().collect();
            heads.sort_by_key(|h| h.sounding.semitones());
            if fingers.len() > heads.len() {
                return Err("Der Akkord hat weniger Töne als Finger angegeben sind.".into());
            }
            for (i, head) in heads.iter().enumerate() {
                let anchor = MarkAnchor::Head { head_id: head.id() };
                let old = list
                    .iter()
                    .position(|m| m.kind == MarkKind::Fingering && m.anchor == anchor);
                match (old, fingers.get(i)) {
                    (Some(old), Some(&n)) => list[old].parameters = MarkParameters::Numeric(n),
                    (Some(old), None) => {
                        list.remove(old);
                    }
                    (None, Some(&n)) => {
                        let number = MarkParameters::Numeric(n);
                        list.push(make(MarkKind::Fingering, anchor, number)?);
                    }
                    (None, None) => {}
                }
            }
        }
        Wanted::Pair(all) => {
            let kind = MarkKind::Articulation;
            let at = |event_id| MarkAnchor::Event { event_id };
            let has = |event, own: &MarkParameters, list: &[Mark]| {
                let same = |m: &Mark| m.kind == kind && m.anchor == at(event);
                list.iter().any(|m| same(m) && m.parameters == *own)
            };
            let whole = |c: &&_| {
                let &&(_, event, _) = c;
                all.iter().all(|p| has(event, p, &list))
            };
            if chosen.iter().all(whole) {
                let own = |m: &Mark| m.kind == kind && all.contains(&m.parameters);
                list.retain(|m| !own(m) || !chosen.iter().any(|c| m.anchor == at(c.1)));
            } else {
                for (chord, own) in chosen.iter().flat_map(|c| all.iter().map(move |p| (c, p))) {
                    if has(chord.1, own, &list) {
                        continue;
                    }
                    let mark = make(kind, at(chord.1), own.clone())?;
                    list.retain(|m| m.anchor != mark.anchor || combine(m, &mark));
                    list.push(mark);
                }
            }
        }
        Wanted::Sign(kind, parameters) => {
            let at = |event_id| MarkAnchor::Event { event_id };
            // Ohne Angabe meint eine Verzierung auch die mit fester Nebennote.
            let plain = match &parameters {
                MarkParameters::Text(name) if kind == MarkKind::Ornament => Some(name.as_str()),
                _ => None,
            };
            let same = |m: &Mark| {
                let near = match (&m.parameters, plain) {
                    (MarkParameters::Text(own), Some(name)) => {
                        own.split_once(' ').is_some_and(|n| n.0 == name)
                    }
                    _ => false,
                };
                m.kind == kind && (m.parameters == parameters || near)
            };
            let has = |event, list: &[Mark]| list.iter().any(|m| m.anchor == at(event) && same(m));
            if chosen.iter().all(|c| has(c.1, &list)) {
                list.retain(|m| !same(m) || !chosen.iter().any(|c| m.anchor == at(c.1)));
            } else {
                for chord in &chosen {
                    if has(chord.1, &list) {
                        continue;
                    }
                    let mark = make(kind, at(chord.1), parameters.clone())?;
                    list.retain(|m| m.anchor != mark.anchor || combine(m, &mark));
                    list.push(mark);
                }
            }
        }
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(true)
}

/// Zeichen eines Einsatzes für Satz und Fenster.
#[derive(Default, Clone)]
pub(super) struct Own {
    pub(super) signs: Vec<Sign>,
    pub(super) strokes: u8,
    /// Namen, wie sie der Befehl annimmt.
    pub(super) names: Vec<String>,
    /// Name im Notensatz und Kennung.
    pub(super) ids: Vec<(String, String)>,
}
/// Bogen zwischen zwei Einsätzen beliebiger Zeilen und Stimmen eines
/// Instruments. Ein zweiter Aufruf entfernt ihn.
#[derive(Deserialize)]
pub(super) struct Span {
    staff: usize,
    voice: usize,
    slot: usize,
    to: usize,
    to_voice: usize,
    last: usize,
}
pub(super) fn span(session: &mut DocumentSession, wish: &Span) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let part = |s: usize| score.instrument_at(s).map(Instrument::id);
    if part(wish.staff).is_none() || part(wish.staff) != part(wish.to) {
        return Err("Ein Bogen verbindet Noten eines Instruments.".into());
    }
    let find = |staff: usize, voice: usize, slot: usize| -> Result<ObjectId> {
        let (bar, tick) = grid.locate(slot)?;
        let line = score
            .staff_at(staff)
            .ok_or("Diese Notenzeile gibt es nicht.")?;
        let events = line.measures[bar].voices.voices.get(voice);
        for event in events.into_iter().flatten() {
            let chord = matches!(event.kind, EventKind::Chord { .. });
            if chord && event.offset == tick {
                return Ok(event.id());
            }
        }
        Err("Ein Bogen beginnt und endet an einer Note.".into())
    };
    let mut ends = [
        (wish.slot, find(wish.staff, wish.voice, wish.slot)?),
        (wish.last, find(wish.to, wish.to_voice, wish.last)?),
    ];
    ends.sort_by_key(|e| e.0);
    if ends[0].0 == ends[1].0 {
        return Err("Beide Noten beginnen zugleich.".into());
    }
    let anchor = MarkAnchor::EventRange {
        first: ends[0].1,
        last: ends[1].1,
    };
    let mut list = score.marks.clone();
    let before = list.len();
    list.retain(|m| m.kind != MarkKind::Slur || m.anchor != anchor);
    if list.len() == before {
        let order = session.revision().get().checked_add(1);
        let order = order.ok_or("Das Stück hat zu viele Änderungen.")?;
        list.push(Mark::new(id()?, MarkKind::Slur, anchor, order)?);
    }
    session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    Ok(())
}
/// Neues Ende eines Bogens, um Einsätze oder Takte versetzt.
#[derive(Deserialize)]
pub(super) struct Bow {
    id: String,
    #[serde(default)]
    by: i32,
    #[serde(default)]
    bars: i32,
}
pub(super) fn bow(session: &mut DocumentSession, wish: &Bow) -> Result<()> {
    let score = &session.document().scores[0];
    let mut list = score.marks.clone();
    let mut own = list.iter_mut();
    let own = own.find(|m| m.kind == MarkKind::Slur && m.id().to_string() == wish.id);
    let own = own.ok_or("Diesen Bogen gibt es nicht mehr.")?;
    let MarkAnchor::EventRange { first, last } = own.anchor else {
        return Err("Dieser Bogen verbindet keine Einsätze.".into());
    };
    // Das Ende wandert in der Zeile und Stimme, in der es steht.
    let mut found = None;
    let mut from = None;
    for staff in score.staves() {
        for voice in 0..4 {
            let bars = staff.measures.iter().enumerate();
            let notes = bars.flat_map(|(bar, m)| {
                let events = m.voices.voices.get(voice).into_iter().flatten();
                let chords = events.filter(|e| matches!(e.kind, EventKind::Chord { .. }));
                chords.map(move |e| (bar, e.id(), e.offset))
            });
            let notes: Vec<_> = notes.collect();
            let start = notes.iter().find(|n| n.1 == first);
            from = from.or(start.map(|n| (n.0, n.2)));
            if let Some(at) = notes.iter().position(|n| n.1 == last) {
                found = Some((notes, at));
            }
        }
    }
    let (notes, at) = found.ok_or("Der Einsatz am Ende des Bogens fehlt.")?;
    let from = from.ok_or("Der Einsatz am Anfang des Bogens fehlt.")?;
    let least = notes.partition_point(|n| (n.0, n.2) <= from).min(at);
    let mut next = at.saturating_add_signed(isize::try_from(wish.by)?);
    if wish.bars != 0 {
        let bar = notes[at]
            .0
            .saturating_add_signed(isize::try_from(wish.bars)?);
        let within = notes.partition_point(|n| n.0 <= bar);
        next = within.saturating_sub(1);
    }
    let next = next.clamp(least, notes.len() - 1);
    if next == at {
        return Ok(());
    }
    own.anchor = MarkAnchor::EventRange {
        first,
        last: notes[next].1,
    };
    session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    Ok(())
}
/// Bogenende mit gezeigter Zeile, falls es im Bild liegt.
type Place = Option<(usize, End)>;
struct Slur {
    id: ObjectId,
    first: ObjectId,
    last: ObjectId,
    from: Place,
    to: Place,
    /// Von Hand gewählte Seite, oben ist wahr.
    side: Option<bool>,
}
/// Gespeicherte Seite eines Halte- oder Legatobogens.
pub(super) fn side_of(mark: &Mark) -> Option<bool> {
    match &mark.parameters {
        MarkParameters::Text(side) => Some(side == "above"),
        _ => None,
    }
}
pub(super) fn sided(above: bool) -> MarkParameters {
    MarkParameters::Text(if above { "above" } else { "below" }.into())
}
/// Seite aus `placement` oder `orientation` einer MusicXML-Datei.
pub(super) fn side_in(node: &velin_format::xml::Node) -> Option<bool> {
    let own = node.attribute("placement");
    match own.or_else(|| node.attribute("orientation"))? {
        "above" | "over" => Some(true),
        "below" | "under" => Some(false),
        _ => None,
    }
}
/// Attribute zu einer gewählten Seite.
pub(super) fn side_out(side: Option<bool>) -> &'static str {
    match side {
        Some(true) => " placement=\"above\" orientation=\"over\"",
        Some(false) => " placement=\"below\" orientation=\"under\"",
        None => "",
    }
}
/// Dreht eine Gabel oder einen Bogen um.
#[derive(Deserialize)]
pub(super) struct Turn {
    id: String,
    /// Seite, auf der ein Legatobogen gerade liegt.
    #[serde(default)]
    above: bool,
    /// Bei einem Haltebogen die Note und der Kopf, an dem er beginnt.
    #[serde(flatten)]
    lane: Option<Lane>,
    #[serde(default)]
    pub(super) slot: usize,
    pub(super) key: Option<i8>,
}
impl Turn {
    pub(super) fn lane(&self) -> Option<Lane> {
        self.key.and(self.lane)
    }
}
/// `above` ist die gezeigte Seite eines Haltebogens.
pub(super) fn turn(session: &mut DocumentSession, wish: &Turn, above: Option<bool>) -> Result<()> {
    let score = &session.document().scores[0];
    let mut list = score.marks.clone();
    let own = list.iter_mut().find(|m| m.id().to_string() == wish.id);
    let own = own.ok_or("Dieses Zeichen gibt es nicht mehr.")?;
    match (own.kind, &own.parameters) {
        (MarkKind::Hairpin, MarkParameters::Text(text)) => {
            let mut wedge =
                velin_playback::wedge::Wedge::parse(text).ok_or("Diese Gabel ist nicht lesbar.")?;
            wedge.up = !wedge.up;
            own.parameters = MarkParameters::Text(wedge.text());
        }
        (MarkKind::Slur | MarkKind::Tie, _) => {
            own.parameters = sided(!above.unwrap_or(wish.above));
        }
        _ => return Err("Dieses Zeichen lässt sich nicht umkehren.".into()),
    }
    session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    Ok(())
}
/// Alle Zeichen an Noten, nach Einsatz und Kopf geordnet.
pub(super) struct Signs {
    events: HashMap<ObjectId, Own>,
    fingers: HashMap<ObjectId, (u8, ObjectId)>,
    slurs: Vec<Slur>,
    ends: HashMap<ObjectId, Vec<(usize, bool)>>,
}
impl Own {
    /// Zeichen des Satzes, Verzierungen mit dem Vorzeichen ihrer Nebennote.
    pub(super) fn drawn(&self, top: Option<(i64, i64)>) -> Vec<Sign> {
        let alter = |name| {
            let (height, alter) = top?;
            let mut names = self.names.iter();
            let own = names.find(|n| n.split_once(' ').is_some_and(|n| n.0 == name))?;
            neighbour(own, height, alter)
        };
        let signs = self.signs.iter();
        signs.map(|s| s.with(alter(s.name()))).collect()
    }
}
impl Signs {
    pub(super) fn read(score: &Score) -> Result<Self> {
        let error = "Das Stück enthält ein noch nicht unterstütztes Zeichen.";
        let mut all = Self {
            events: HashMap::new(),
            fingers: HashMap::new(),
            slurs: Vec::new(),
            ends: HashMap::new(),
        };
        for mark in &score.marks {
            match (mark.anchor, &mark.parameters) {
                (MarkAnchor::Event { event_id }, parameters) if KINDS.contains(&mark.kind) => {
                    let own = all.events.entry(event_id).or_default();
                    match parameters {
                        MarkParameters::Numeric(n @ 1..=5) if mark.kind == MarkKind::Tremolo => {
                            own.strokes = *n as u8;
                            own.ids.push(("tremolo".into(), mark.id().to_string()));
                            own.names.push(match n {
                                5 => "wirbel".into(),
                                n => format!("tremolo {n}"),
                            });
                        }
                        MarkParameters::Text(text) if mark.kind != MarkKind::Tremolo => {
                            let name = text.split(' ').next().unwrap_or("");
                            own.signs.push(Sign::named(name).ok_or(error)?);
                            own.names.push(text.clone());
                            own.ids.push((name.into(), mark.id().to_string()));
                        }
                        _ => return Err(error.into()),
                    }
                }
                (MarkAnchor::Head { head_id }, MarkParameters::Numeric(n @ 0..=5))
                    if mark.kind == MarkKind::Fingering =>
                {
                    all.fingers.insert(head_id, (*n as u8, mark.id()));
                }
                (MarkAnchor::EventRange { first, last }, _) if mark.kind == MarkKind::Slur => {
                    let index = all.slurs.len();
                    all.ends.entry(first).or_default().push((index, true));
                    all.ends.entry(last).or_default().push((index, false));
                    all.slurs.push(Slur {
                        id: mark.id(),
                        first,
                        last,
                        from: None,
                        to: None,
                        side: side_of(mark),
                    });
                }
                _ => {}
            }
        }
        Ok(all)
    }
    pub(super) fn of(&self, event: ObjectId) -> Own {
        self.events.get(&event).cloned().unwrap_or_default()
    }
    /// Finger eines Akkords in der Reihenfolge seiner Höhe.
    /// Dazu Name im Notensatz und Kennung.
    pub(super) fn fingers(&self, heads: &[NoteHead]) -> (Vec<u8>, Vec<(String, String)>) {
        if self.fingers.is_empty() {
            return Default::default();
        }
        let mut heads: Vec<_> = heads.iter().collect();
        heads.sort_by_key(|h| h.sounding.semitones());
        let own = heads.iter().filter_map(|h| self.fingers.get(&h.id()));
        let named =
            |(i, f): (usize, &(u8, ObjectId))| (f.0, (format!("finger{i}"), f.1.to_string()));
        own.enumerate().map(named).unzip()
    }
    /// Merkt sich, wo ein Bogenende im Bild steht.
    pub(super) fn visit(&mut self, event: ObjectId, row: usize, slot: usize, voice: u8) {
        for &(index, first) in self.ends.get(&event).into_iter().flatten() {
            let place = Some((row, End { slot, voice }));
            if first {
                self.slurs[index].from = place;
            } else {
                self.slurs[index].to = place;
            }
        }
    }
    /// Setzt alle Bögen, kurze zuerst, damit längere darüber laufen.
    /// Bögen in eine andere Zeile: Ende, eigene und andere Zeile.
    pub(super) fn crossings(&self) -> Vec<(usize, usize, usize)> {
        let ends = self.slurs.iter().filter_map(|s| Some((s.from?, s.to?)));
        ends.filter(|(a, b)| a.0 != b.0)
            .map(|(a, b)| (b.1.slot, a.0, b.0))
            .collect()
    }
    pub(super) fn slurs(
        &mut self,
        sheet: &mut Sheet<'_>,
        ways: &super::form::Ways,
        down: impl Fn(usize, usize, usize) -> f64,
    ) -> Vec<Value> {
        let length = |s: &Slur| match (s.from, s.to) {
            (Some(a), Some(b)) => b.1.slot.saturating_sub(a.1.slot),
            _ => 0,
        };
        let place = |s: &Slur| s.from.map(|f| (f.0, f.1.slot, f.1.voice));
        self.slurs
            .sort_by_key(|s| (length(s), place(s), s.first, s.last));
        let mut result = Vec::new();
        for slur in &self.slurs {
            let (Some((row, from)), Some((other, to))) = (slur.from, slur.to) else {
                continue;
            };
            let over = (other != row).then(|| (other, down(to.slot, row, other)));
            // In eine spätere Klammer führt der Bogen in zwei Teilen.
            let leap = ways.leap(from.slot, to.slot).filter(|_| other == row);
            let arcs = if let Some((fork, entry)) = leap {
                // Den ersten Teil zeigt oft schon der Bogen in die erste Klammer.
                let known = self.slurs.iter().any(|s| {
                    let to = s.to.map(|t| t.1.slot);
                    s.id != slur.id
                        && s.first == slur.first
                        && to.is_some_and(|t| t >= fork)
                        && (to < Some(entry))
                });
                let mut arcs = if known {
                    Vec::new()
                } else {
                    sheet.slur_out(row, from, fork, slur.side)
                };
                arcs.extend(sheet.slur_in(row, entry, to, slur.side));
                arcs
            } else {
                sheet.slur(row, from, to, over, slur.side)
            };
            let above = arcs.first().is_some_and(|a| a.height < 0.);
            let arcs: Vec<_> = arcs
                .iter()
                .map(|a| json!([a.row, a.from.0, a.from.1, a.to.0, a.to.1, a.height]))
                .collect();
            result.push(json!({
                "id":slur.id.to_string(),"kind":"slur","staff":row,"voice":from.voice,"slot":from.slot,"end":to.slot,
                "arcs":arcs,"above":above
            }));
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const Q: usize = TickGrid::WHOLE / 4;

    fn ask(e: &mut Editor, command: &Value) -> Value {
        e.request(command.to_string().as_bytes())
    }
    fn ok(e: &mut Editor, command: &Value) -> Value {
        let reply = ask(e, command);
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    /// Noten aus Beginn, Höhe und Wert in der ersten Zeile.
    fn piece(notes: &[(usize, i32, i32)]) -> Editor {
        let mut e = Editor::new().unwrap();
        for (slot, pitch, length) in notes {
            ok(
                &mut e,
                &json!({"op":"insert","staff":0,"slot":slot,"pitch":pitch,"length":length}),
            );
        }
        e
    }
    fn say(e: &mut Editor, slot: usize, end: Option<usize>, text: &str) -> Value {
        ok(
            e,
            &json!({"op":"expression","staff":0,"slot":slot,"end":end,"text":text}),
        )
    }
    /// Beginn, Ende, Höhe und Anschlag aller Töne.
    fn heard(e: &Editor) -> Vec<(u64, u64, u8, u8)> {
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        let note = |n: &velin_playback::Note| (n.start, n.end, n.midi, n.velocity);
        line.notes.iter().map(note).collect()
    }
    fn starts(e: &Editor) -> Vec<u64> {
        heard(e).iter().map(|n| n.0).collect()
    }
    fn quarters() -> Vec<(usize, i32, i32)> {
        (0..4).map(|i| (i * Q, i as i32, -2)).collect()
    }

    /// MS-131 und MS-132: einzeln schaltbar, Punkt und Strich zusammen.
    #[test]
    fn articulations_toggle_one_by_one() {
        let mut e = piece(&quarters());
        ok(
            &mut e,
            &json!({"op":"insert","staff":0,"slot":4*Q,"pitch":4,"length":-2}),
        );
        let names = ["accent", "marcato", "tenuto", "staccato", "staccatissimo"];
        for (i, name) in names.iter().enumerate() {
            say(&mut e, i * Q, None, name);
        }
        let state = ok(&mut e, &json!({"op":"state"}));
        for (i, name) in names.iter().enumerate() {
            assert_eq!(state["events"][i]["signs"], json!([name]));
        }
        say(&mut e, 2 * Q, None, "punkt");
        let state = say(&mut e, 2 * Q, None, "tenuto");
        assert_eq!(state["events"][2]["signs"], json!(["staccato"]));
        // Im Bereich erhalten alle das Zeichen, erneut verschwindet es überall.
        let state = say(&mut e, 0, Some(4 * Q), "staccato");
        assert_eq!(state["events"][0]["signs"], json!(["accent", "staccato"]));
        assert_eq!(state["events"][4]["signs"], json!(["staccato"]));
        let state = say(&mut e, 0, Some(4 * Q), "staccato");
        assert_eq!(state["events"][0]["signs"], json!(["accent"]));
        assert!(state["events"][2]["signs"].is_null());
        let error = json!({"op":"expression","staff":1,"slot":0,"text":"staccato"});
        assert!(ask(&mut e, &error)["error"].is_string());
    }
    /// W10.09, W10.10 und die Längen aus W05.
    #[test]
    fn written_lengths_and_accents_are_exact() {
        let mut e = piece(&[(0, 0, -2), (Q, 0, -2)]);
        ok(
            &mut e,
            &json!({"op":"tie","staff":0,"slot":0,"length":-2,"dotted":false}),
        );
        assert_eq!(heard(&e), [(0, 46080, 60, 80)]);
        let mut e = piece(&quarters());
        say(&mut e, 0, None, "staccato");
        say(&mut e, Q, None, "akzent");
        let sound = heard(&e);
        assert_eq!((sound[0].1, sound[1].0, sound[1].3), (12000, 24000, 92));
        for (name, end, velocity) in [
            ("tenuto", 24000, 80),
            ("staccatissimo", 6000, 80),
            ("marcato", 15600, 98),
            ("weicher akzent", 22080, 86),
            ("atem", 18240, 80),
        ] {
            say(&mut e, 0, None, "ohne zeichen");
            say(&mut e, 0, None, name);
            assert_eq!((heard(&e)[0].1, heard(&e)[0].3), (end, velocity), "{name}");
        }
        say(&mut e, 0, None, "ohne zeichen");
        say(&mut e, 0, None, "punkt");
        say(&mut e, 0, None, "tenuto");
        assert_eq!(heard(&e)[0].1, 18000, "Portato");
    }
    /// W10.04, MS-147 und MS-148.
    #[test]
    fn interruptions_happen_once() {
        let mut e = piece(&quarters());
        for i in 0..4 {
            let bass = json!({"op":"insert","staff":1,"slot":i*Q,"pitch":-7,"length":-2});
            ok(&mut e, &bass);
        }
        say(&mut e, Q, None, "zäsur");
        assert_eq!(starts(&e)[4..6], [64800, 64800]);
        say(&mut e, Q, None, "zäsur 1");
        assert_eq!(starts(&e)[4], 96000);
        let second = json!({"op":"expression","staff":1,"slot":Q,"text":"zäsur 1"});
        ok(&mut e, &second);
        assert_eq!(starts(&e)[4], 96000);
        assert_eq!(starts(&e)[6], 120_000);
        say(&mut e, Q, None, "ohne zeichen");
        ok(
            &mut e,
            &json!({"op":"expression","staff":1,"slot":Q,"text":"atem 0"}),
        );
        assert_eq!(starts(&e)[4], 48000);
        ok(
            &mut e,
            &json!({"op":"expression","staff":1,"slot":Q,"text":"atem 0,5"}),
        );
        assert_eq!(starts(&e)[4], 72000);
    }
    /// MS-149 und MS-156.
    #[test]
    fn ornaments_and_tremolo_fill_their_note() {
        let mut e = piece(&[(0, 4, -1), (2 * Q, 4, -1), (4 * Q, 4, -1), (6 * Q, 4, -1)]);
        for (i, name) in ["triller", "mordent", "doppelschlag", "tremolo 2"]
            .iter()
            .enumerate()
        {
            say(&mut e, 2 * i * Q, None, name);
        }
        let sound = heard(&e);
        let part = |i: u64| -> Vec<_> {
            let inside = |n: &&(u64, u64, u8, u8)| (48000 * i..48000 * (i + 1)).contains(&n.0);
            sound.iter().filter(inside).copied().collect()
        };
        let pitches = |i| part(i).iter().map(|n| n.2).collect::<Vec<_>>();
        // Zwölf Anschläge je Sekunde auf 0,92 s ergeben gerundet zwölf.
        assert_eq!(pitches(0), [67, 69].repeat(6));
        assert_eq!(pitches(1), [67, 65, 67]);
        assert_eq!(pitches(2), [69, 67, 65, 67]);
        assert_eq!(pitches(3), [67; 8]);
        for i in 0..4 {
            assert!(part(i).iter().all(|n| n.1 <= 48000 * (i + 1)));
        }
        let gaps: Vec<_> = part(3).windows(2).map(|w| w[1].0 - w[0].0).collect();
        assert!(gaps.iter().all(|g| *g == gaps[0]), "{gaps:?}");
    }
    /// Ab Zweiunddreißigsteln wiederholt jede Hand so schnell und so
    /// ungleichmäßig, wie sie es am Instrument täte.
    #[test]
    fn free_tremolos_shake_like_a_hand() {
        let mut e = piece(&[
            (0, 0, -1),
            (0, 2, -1),
            (0, 4, -1),
            (2 * Q, 4, -3),
            (4 * Q, 0, -2),
        ]);
        say(&mut e, 0, None, "tremolo 3");
        say(&mut e, 2 * Q, None, "tremolo 2");
        say(&mut e, 4 * Q, None, "tremolo 2");
        let sound = heard(&e);
        let of = |midi: u8, from: u64, to: u64| -> Vec<u64> {
            let own = sound
                .iter()
                .filter(|n| n.2 == midi && (from..to).contains(&n.0));
            own.map(|n| n.0).collect()
        };
        let (low, mid, high) = (of(60, 0, 47_000), of(64, 0, 47_000), of(67, 0, 47_000));
        // E und G gegen C, sieben bis acht Mal in der Sekunde.
        assert!((6..=8).contains(&low.len()), "{low:?}");
        for (i, at) in low.iter().enumerate() {
            assert!(mid[i].abs_diff(high[i]) < 400 && high[i] + 1_000 < *at);
        }
        // Achtel mit zwei Strichen ebenso, Viertel mit zwei bleiben gemessen.
        assert!(of(67, 48_000, 60_000).len() >= 2);
        let even = of(60, 96_000, 120_000);
        assert_eq!(even.len(), 4);
        assert!(
            even.windows(2)
                .all(|w| (w[1] - w[0]).abs_diff(even[1] - even[0]) < 2)
        );
    }
    /// MS-142: ein Bogen über den Umbruch, alle Einsätze bleiben.
    #[test]
    fn slur_crosses_the_system_and_connects() {
        let mut e = piece(&[(15 * Q, 0, -2), (16 * Q, 1, -2), (17 * Q, 2, -2)]);
        ok(&mut e, &json!({"op":"paging","bars":4}));
        let state = say(&mut e, 15 * Q, Some(17 * Q), "bogen");
        let marks = state["marks"].as_array().unwrap();
        assert_eq!(marks.len(), 1);
        let arcs = marks[0]["arcs"].as_array().unwrap();
        assert_eq!(
            arcs.iter().map(|a| a[0].as_u64()).collect::<Vec<_>>(),
            [Some(0), Some(1)]
        );
        let sound = heard(&e);
        let edges: Vec<_> = sound.iter().map(|n| (n.0, n.1)).collect();
        let first = 15 * 24000;
        // Gebundene Töne überlappen um 20 ms, der letzte klingt normal aus.
        assert_eq!(
            edges,
            [
                (first, first + 24960),
                (first + 24000, first + 48960),
                (first + 48000, first + 70080)
            ]
        );
        // Ohne Bereich entfernt derselbe Befehl den Bogen wieder.
        assert_eq!(say(&mut e, 15 * Q, None, "bogen")["marks"], json!([]));
    }
    /// Löschen nimmt gebundene Zeichen mit, Kopieren erhält sie.
    #[test]
    fn signs_follow_their_notes() {
        let mut e = piece(&quarters());
        say(&mut e, 0, Some(Q), "bogen");
        say(&mut e, 0, None, "akzent");
        say(&mut e, 0, None, "finger 3");
        let copy = json!({"op":"copy","staff":0,"slot":0,"last":3*Q});
        ok(&mut e, &copy);
        let state = ok(&mut e, &json!({"op":"paste","staff":1,"slot":4*Q}));
        assert_eq!(state["marks"].as_array().unwrap().len(), 2);
        assert_eq!(state["marks"][1]["staff"], 1);
        assert_eq!(state["events"][4]["signs"], json!(["accent"]));
        let state = ok(&mut e, &json!({"op":"erase","staff":0,"slot":0,"pitch":0}));
        assert_eq!(state["marks"].as_array().unwrap().len(), 1);
        assert_eq!(e.session.document().scores[0].marks.len(), 3);
        let state = ok(&mut e, &json!({"op":"undo"}));
        assert_eq!(state["marks"].as_array().unwrap().len(), 2);
        assert_eq!(state["events"][0]["signs"], json!(["accent"]));
        let shift = json!({"op":"shift","staff":0,"slot":0,"last":3*Q,"target":8*Q});
        let state = ok(&mut e, &shift);
        assert_eq!(state["marks"].as_array().unwrap().len(), 2);
        let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
        ok(&mut e, &json!({"op":"save","path":path}));
        let again = ok(&mut e, &json!({"op":"open","path":path}));
        assert_eq!(again["marks"], state["marks"]);
        assert_eq!(again["events"], state["events"]);
        std::fs::remove_file(path).unwrap();
    }
    /// MS-220: Eine geänderte Ziffer betrifft nur ihren Ton.
    #[test]
    fn fingers_belong_to_single_heads() {
        let mut e = piece(&[(0, 0, -2), (0, 2, -2), (0, 4, -2)]);
        say(&mut e, 0, None, "finger 1 3 5");
        let before = e.session.document().scores[0].marks.clone();
        say(&mut e, 0, None, "finger 1 2 5");
        let after = &e.session.document().scores[0].marks;
        let changed = before.iter().zip(after).filter(|(a, b)| a != b);
        assert_eq!((before.len(), changed.count()), (3, 1));
    }
    /// MS-135 und W10.05: eigene Dynamik einer Stimme. MS-134: fp.
    #[test]
    fn a_voice_can_have_its_own_dynamics() {
        let mut e = piece(&quarters());
        let low = json!({"op":"insert","staff":0,"voice":1,"slot":0,"pitch":-5,"length":0});
        ok(&mut e, &low);
        say(&mut e, 0, None, "stimme 2 mf");
        say(&mut e, 0, Some(3 * Q), "p < f");
        let mut sound = heard(&e);
        sound.sort_by_key(|n| (n.2 >= 60, n.0));
        let loud: Vec<_> = sound.iter().map(|n| n.3).collect();
        assert_eq!(loud, [80, 48, 64, 80, 96]);
        let mut e = piece(&quarters());
        say(&mut e, 0, None, "fp");
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        assert_eq!((line.notes[0].velocity, line.notes[0].settle), (96, 48));
        assert_eq!(line.notes[1].velocity, 48);
    }
}
