//! Schlagwerk in MusicXML: Schläge ohne Tonhöhe, ihre Namen und Klänge.
use super::musicxml::Out;
use super::*;
use std::collections::HashMap;
use velin_format::xml::Node;
use velin_instruments::{Beat, PROFILES, beats, drum_name};
use velin_model::FanLook;

const HEADS: [(&str, StrokeHead); 6] = [
    ("x", StrokeHead::Cross),
    ("circle-x", StrokeHead::Circled),
    ("diamond", StrokeHead::Diamond),
    ("triangle", StrokeHead::Triangle),
    ("slash", StrokeHead::Slash),
    ("none", StrokeHead::Empty),
];

/// Woran die Datei einen Schlag erkennt: Kennung, Platz und Kopfform.
type Look = (String, i8, StrokeHead);

/// Set einer Stimme und der Schlag zu jedem Aussehen.
pub(super) struct Strokes {
    /// Siehe `shift`.
    shift: i8,

    pub kit: Kit,
    known: HashMap<Look, ObjectId>,
}

/// Eine Datei zählt Plätze von der untersten Linie, Vélin von der Mitte. Bei
/// weniger oder mehr als fünf Linien liegt dazwischen dieser Abstand.
pub(super) const fn shift(lines: u8) -> i8 {
    lines as i8 - 5
}
fn look(note: &Node, shift: i8) -> Option<Look> {
    let own = note.child("unpitched")?;
    let step = own.value("display-step").unwrap_or("B");
    let step = "CDEFGAB".find(step).filter(|_| step.len() == 1)?;
    let octave = own.number::<i8>("display-octave").unwrap_or(4);
    let height = octave
        .checked_sub(4)?
        .checked_mul(7)?
        .checked_add(i8::try_from(step).ok()?)?;
    let position = 10_i8
        .checked_sub(height)?
        .saturating_add(shift)
        .clamp(-8, 16);
    let head = note.value("notehead").unwrap_or("normal");
    let head = HEADS.iter().find(|h| h.0 == head);
    let id = note.child("instrument").and_then(|i| i.attribute("id"));
    Some((
        id.unwrap_or("").to_owned(),
        position,
        head.map_or(StrokeHead::Oval, |h| h.1),
    ))
}

/// Stimme ab null nach ihrer Nummer in der Datei.
pub(super) fn voice(name: &str) -> usize {
    let number = name.parse::<usize>().unwrap_or(1);
    number.saturating_sub(1) % Lane::VOICES
}

/// Instrument ohne feste Tonhöhen mit genau diesem Namen.
pub(super) fn named(name: &str) -> Option<&'static str> {
    let mut kits = PROFILES.iter().filter(|p| !beats(p.id).is_empty());
    kits.find(|p| p.goes_by(name.trim())).map(|p| p.id)
}

/// Liest das Set einer Stimme, wenn sie nur Schläge ohne Tonhöhe enthält.
pub(super) fn read(part: &Node, listed: Option<&Node>) -> Result<Option<Strokes>> {
    let notes = || {
        let bars = part.children.iter().filter(|c| c.name == "measure");
        bars.flat_map(|m| m.all("note"))
    };
    // Eine noch leere Stimme verrät sich durch ihren Schlüssel.
    let mut signs = part.children.iter().flat_map(|m| m.all("attributes"));
    let sign = signs.find_map(|a| a.child("clef")?.value("sign"));
    if notes().any(|n| n.child("pitch").is_some() || n.number::<u8>("staff").unwrap_or(1) > 1)
        || !(sign == Some("percussion") || notes().any(|n| n.child("unpitched").is_some()))
    {
        return Ok(None);
    }
    let names: HashMap<&str, &str> = listed
        .iter()
        .flat_map(|p| p.all("score-instrument"))
        .filter_map(|i| Some((i.attribute("id")?, i.value("instrument-name")?)))
        .collect();
    let keys: HashMap<&str, u8> = listed
        .iter()
        .flat_map(|p| p.all("midi-instrument"))
        .filter_map(|i| {
            let key = i.number::<u8>("midi-unpitched")?;
            Some((i.attribute("id")?, key.checked_sub(1)?))
        })
        .collect();
    // Congas und Shaker bringen ihre eigene Grundausstattung mit.
    let hands = keys.values().filter(|k| **k >= 60).count() * 2 > keys.len();
    let own = listed.and_then(|p| p.value("part-name")).and_then(named);
    let base = beats(own.unwrap_or(if hands { "percussion" } else { "drumset" }));
    let bars = part.children.iter().filter(|c| c.name == "measure");
    let mut details = bars
        .flat_map(|m| m.all("attributes"))
        .flat_map(|a| a.all("staff-details"));
    let lines = details.find_map(|d| d.number::<u8>("staff-lines"));
    let shift = shift(lines.filter(|n| (1..=10).contains(n)).unwrap_or(5));
    let mut kit = Kit {
        strokes: Vec::new(),
        columns: 8,
    };
    let mut known: HashMap<Look, ObjectId> = HashMap::new();
    for note in notes() {
        let Some(look) = look(note, shift).filter(|l| !known.contains_key(l)) else {
            continue;
        };
        let near = |b: &&Beat| b.position == look.1;
        let alike = |b: &&Beat| near(b) && kit::shape(b.head) == Some(look.2);
        let key = keys.get(&*look.0).copied();
        let key = key.unwrap_or_else(|| {
            let beat = base.iter().find(alike).or(base.iter().find(near));
            beat.map_or(38, |b| b.key)
        });
        let same = |s: &&Stroke| s.key == key && s.position == look.1 && s.head == look.2;
        if let Some(stroke) = kit.strokes.iter().find(same) {
            known.insert(look, stroke.id());
            continue;
        }
        if kit.strokes.len() == Kit::MOST {
            continue;
        }
        let name = names.get(&*look.0).map(|n| n.trim()).unwrap_or_default();
        let name = name.replace(char::is_control, " ");
        let name: String = name.chars().take(40).collect();
        let name = if name.is_empty() {
            drum_name(key).into()
        } else {
            name
        };
        let mut stroke = Stroke::new(id()?, name, key, look.1);
        let taken = kit.strokes.iter().any(|s| s.trigger == Some(key));
        let beat = base.iter().find(|b| b.key == key && !taken);
        stroke.trigger = (!taken).then_some(key);
        stroke.letter = beat.map(|b| b.letter).filter(|l| *l != ' ');
        stroke.damping = beat.map_or(0, |b| b.damping);
        stroke.head = look.2;
        let voice = voice(note.value("voice").unwrap_or("1")) as u8;
        stroke.voice = VoiceNumber::new(voice + 1)?;
        stroke.stem = match note.value("stem") {
            Some("up") => StrokeStem::Up,
            Some("down") => StrokeStem::Down,
            _ if voice.is_multiple_of(2) => StrokeStem::Up,
            _ => StrokeStem::Down,
        };
        known.insert(look, stroke.id());
        kit.strokes.push(stroke);
    }
    // Der Rest der Grundausstattung steht für neue Eingaben bereit.
    for beat in base {
        if kit.strokes.len() < Kit::MOST && kit.strokes.iter().all(|s| s.key != beat.key) {
            kit.strokes.push(kit::made(beat, id()?)?);
        }
    }
    let order = |s: &Stroke| base.iter().position(|b| b.key == s.key);
    kit.strokes.sort_by_key(|s| order(s).unwrap_or(usize::MAX));
    kit.check()?;
    Ok(Some(Strokes { kit, known, shift }))
}
impl Strokes {
    /// Schlag eines Notenelements.
    pub(super) fn of(&self, note: &Node) -> Option<&Stroke> {
        self.kit.stroke(*self.known.get(&look(note, self.shift)?)?)
    }
}

/// Kennung eines Schlags in der Stimmenliste.
fn name_of(part: usize, stroke: &Stroke, kit: &Kit) -> String {
    let at = kit.strokes.iter().position(|s| s.id() == stroke.id());
    format!("P{}-I{}", part + 1, at.unwrap_or(0) + 1)
}
/// Namen und Klänge der Stimmenliste.
pub(super) fn write_list(out: &mut Out, part: usize, kit: &Kit) -> Result<()> {
    for stroke in &kit.strokes {
        let id = name_of(part, stroke, kit);
        out.within(&format!("score-instrument id=\"{id}\""), |out| {
            out.leaf("instrument-name", &stroke.name);
            Ok(())
        })?;
    }
    for stroke in &kit.strokes {
        let id = name_of(part, stroke, kit);
        out.within(&format!("midi-instrument id=\"{id}\""), |out| {
            out.leaf("midi-channel", 10);
            out.leaf("midi-unpitched", stroke.key + 1);
            Ok(())
        })?;
    }
    Ok(())
}
/// Platz eines Schlags anstelle der Tonhöhe.
pub(super) fn write_place(out: &mut Out, position: i8) -> Result<()> {
    let height = 10 - position;
    out.within("unpitched", |out| {
        let step = ["C", "D", "E", "F", "G", "A", "B"][usize::from(height.rem_euclid(7) as u8)];
        out.leaf("display-step", step);
        out.leaf("display-octave", 4 + height.div_euclid(7));
        Ok(())
    })
}
/// Verweis auf den Klang, hinter Dauer und Haltebögen.
pub(super) fn write_link(out: &mut Out, part: usize, stroke: &Stroke, kit: &Kit) {
    let id = name_of(part, stroke, kit);
    out.line(&format!("<instrument id=\"{id}\"/>"));
}
/// Hals und Kopfform, hinter Wert und Teilung.
pub(super) fn write_look(
    out: &mut Out,
    stroke: Option<&Stroke>,
    look: EventLook,
    head: HeadLook,
    round: bool,
) {
    let own = stroke.map_or(StrokeStem::Auto, |s| s.stem);
    let bare = look.slash == SlashLook::Beat;
    match (look.stem, own) {
        (StemLook::None, _) => out.leaf("stem", "none"),
        (StemLook::Auto, _) if bare => out.leaf("stem", "none"),
        (StemLook::Up, _) | (StemLook::Auto, StrokeStem::Up) => out.leaf("stem", "up"),
        (StemLook::Down, _) | (StemLook::Auto, StrokeStem::Down) => out.leaf("stem", "down"),
        (StemLook::Auto, StrokeStem::Auto) => {}
    }
    let shape = if look.slash == SlashLook::None {
        head.shape.or(stroke.map(|s| s.head))
    } else {
        Some(head.shape.filter(|s| *s == StrokeHead::Cross)).map(|s| s.unwrap_or(StrokeHead::Slash))
    };
    // Der Name des Zeichens trennt Schrägstriche von so geformten Noten.
    let glyph = match look.slash {
        SlashLook::None => "",
        SlashLook::Rhythm => " smufl=\"noteheadSlashHorizontalEnds\"",
        SlashLook::Beat => " smufl=\"noteheadSlashVerticalEnds\"",
    };
    let name = HEADS.iter().find(|h| Some(h.1) == shape).map(|h| h.0);
    let color = head
        .color
        .map(|c| format!(" color=\"{}\"", look::hex(c)))
        .unwrap_or_default();
    if name.is_some() || !color.is_empty() || round {
        let name = name.unwrap_or("normal");
        let round = if round { " parentheses=\"yes\"" } else { "" };
        out.line(&format!("<notehead{color}{round}{glyph}>{name}</notehead>"));
    }
}
/// Ausdrücklich gezeigtes Vorzeichen, hinter den Punkten.
pub(super) fn write_sign(out: &mut Out, head: &NoteHead) {
    let how = match head.look.sign {
        SignLook::Show => " cautionary=\"yes\"",
        SignLook::Bracket => " cautionary=\"yes\" parentheses=\"yes\"",
        SignLook::Auto | SignLook::Hide => return,
    };
    let name = match head.written.alteration().numerator() {
        -2 => "flat-flat",
        -1 => "flat",
        1 => "sharp",
        2 => "double-sharp",
        _ => "natural",
    };
    out.line(&format!("<accidental{how}>{name}</accidental>"));
}
/// Ob eine Note ein Schrägstrich ohne eigene Tonhöhe ist.
fn slash(note: &Node) -> SlashLook {
    let glyph = note.child("notehead").and_then(|h| h.attribute("smufl"));
    match glyph {
        Some("noteheadSlashHorizontalEnds") => SlashLook::Rhythm,
        Some("noteheadSlashVerticalEnds") => SlashLook::Beat,
        _ => SlashLook::None,
    }
}
/// Ob eine Note klein geschrieben ist. Vorschläge sind es immer.
fn cue(note: &Node) -> bool {
    let size = note.child("type").and_then(|t| t.attribute("size"));
    note.child("grace").is_none() && (size == Some("cue") || note.child("cue").is_some())
}
/// Aussehen eines Kopfs aus der Datei.
pub(super) fn read_look(note: &Node) -> HeadLook {
    let head = note.child("notehead");
    let name = head.map(Node::text).unwrap_or_default();
    let sign = note.child("accidental");
    let set = |name: &str| sign.is_some_and(|s| s.attribute(name) == Some("yes"));
    let color = head.and_then(|h| h.attribute("color"));
    let color = color.or(note.attribute("color")).and_then(look::color);
    HeadLook {
        shape: HEADS
            .iter()
            .find(|h| h.0 == name && (h.1 != StrokeHead::Slash || slash(note) == SlashLook::None))
            .map(|h| h.1),
        sign: if set("parentheses") {
            SignLook::Bracket
        } else if set("cautionary") {
            SignLook::Show
        } else {
            SignLook::Auto
        },
        // Schwarz ist die Vorgabe.
        color: color.filter(|c| *c != [0; 3]),
        flipped: false,
        small: note.child("rest").is_none() && cue(note),
    }
}
/// Aussehen des ganzen Einsatzes. Halsrichtungen stehen in vielen Dateien an
/// jeder Note und gelten deshalb nicht als Wunsch.
pub(super) fn read_own(note: &Node) -> EventLook {
    EventLook {
        stem: match note.value("stem") {
            // Schläge ohne Rhythmus haben nie einen Hals.
            Some("none") if slash(note) != SlashLook::Beat => StemLook::None,
            _ => StemLook::Auto,
        },
        slash: slash(note),
        small: note.child("rest").is_some() && cue(note),
        // Das Element `cue` heißt in MusicXML: sichtbar, aber stumm.
        silent: note.child("cue").is_some(),
        fan: match note.child("beam").and_then(|b| b.attribute("fan")) {
            Some("accel") => FanLook::Spread,
            Some("rit") => FanLook::Close,
            _ => FanLook::None,
        },
        hidden: note.attribute("print-object") == Some("no") && note.child("rest").is_none(),
        // Zehn Zehntel sind ein Linienabstand.
        raise: match note.child("rest").and(note.attribute("relative-y")) {
            Some(by) => by
                .trim()
                .parse::<f64>()
                .map_or(0, |by| (by / 10.).round() as i8),
            None => 0,
        },
        ..EventLook::default()
    }
}
