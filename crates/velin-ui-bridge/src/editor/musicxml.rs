//! MusicXML nach X02. Der Import füllt eine neue Partitur und nennt alles,
//! was sie noch nicht darstellen kann. Der Export schreibt Fassung 4.0.
use super::*;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use strokes::Strokes;
use velin_format::xml::{Node, escape};
use velin_instruments::PROFILES;
use velin_model::FanLook;
use velin_model::{
    Document, Dots, EventSpec, FormLinkKind, JumpEnd, NoteValue, PitchStep, Rest, Syllable, Tuplet,
    TupletBracket, TupletNumberFormat, TupletRatio, VoiceNumber,
};
use velin_notation::ChordSymbol;
use velin_playback::wedge::Wedge;

const QUARTER: usize = TickGrid::WHOLE / 4;
const MAJOR: [&str; 15] = [
    "ces", "ges", "des", "as", "es", "b", "f", "c", "g", "d", "a", "e", "h", "fis", "cis",
];
const MINOR: [&str; 15] = [
    "as", "es", "b", "f", "c", "g", "d", "a", "e", "h", "fis", "cis", "gis", "dis", "ais",
];
/// Name eines Dynamikzeichens, auch eines frei geschriebenen.
pub(super) fn dynamic(node: &Node) -> &str {
    match node.name.as_str() {
        "other-dynamics" => node.text().trim(),
        name => name,
    }
}
/// Keil in Tropfenform, den MusicXML nur über seinen Glyphennamen kennt.
pub(super) const DROP: &str = "other-articulation smufl=\"articStaccatissimoAbove\"";
/// Ein Element, wie `SIGNS` es nennt, samt seinem Glyphennamen.
fn sign_in<'a>(group: &'a Node, element: &str) -> Option<&'a Node> {
    if element == DROP {
        let drop = |n: &&Node| n.attribute("smufl") == Some("articStaccatissimoAbove");
        return group.all("other-articulation").find(drop);
    }
    group.child(element)
}
/// Gruppe, Element und eigener Name eines Zeichens.
const SIGNS: [(&str, &str, &str); 22] = [
    ("articulations", "breath-mark", "breath"),
    ("articulations", "caesura", "caesura"),
    ("articulations", "staccato", "staccato"),
    ("articulations", "tenuto", "tenuto"),
    ("articulations", "staccatissimo", "staccatissimo"),
    ("articulations", DROP, "staccatissimo-drop"),
    ("articulations", "spiccato", "staccatissimo-stroke"),
    ("articulations", "stress", "stress"),
    ("articulations", "accent", "accent"),
    ("articulations", "strong-accent", "marcato"),
    ("articulations", "soft-accent", "soft-accent"),
    ("technical", "down-bow", "down-bow"),
    ("technical", "up-bow", "up-bow"),
    ("technical", "open", "open"),
    ("technical", "stopped", "stopped"),
    ("technical", "harmonic", "harmonic"),
    ("technical", "snap-pizzicato", "snap"),
    ("ornaments", "trill-mark", "trill"),
    ("ornaments", "inverted-mordent", "short-trill"),
    ("ornaments", "mordent", "mordent"),
    ("ornaments", "turn", "turn"),
    ("ornaments", "inverted-turn", "turn-inverted"),
];
pub(super) const KINDS: [(&str, &str); 22] = [
    ("major", ""),
    ("minor", "m"),
    ("dominant", "7"),
    ("major-seventh", "maj7"),
    ("minor-seventh", "m7"),
    ("diminished", "dim"),
    ("diminished-seventh", "dim7"),
    ("augmented", "+"),
    ("augmented-seventh", "+7"),
    ("half-diminished", "m7b5"),
    ("major-minor", "m(maj7)"),
    ("major-sixth", "6"),
    ("minor-sixth", "m6"),
    ("dominant-ninth", "9"),
    ("major-ninth", "maj9"),
    ("minor-ninth", "m9"),
    ("dominant-11th", "11"),
    ("minor-11th", "m11"),
    ("dominant-13th", "13"),
    ("suspended-second", "sus2"),
    ("suspended-fourth", "sus4"),
    ("power", "5"),
];

/// Zählt, was nicht übernommen wurde.
#[derive(Default)]
struct Report(BTreeMap<&'static str, usize>);
impl Report {
    fn add(&mut self, what: &'static str) {
        *self.0.entry(what).or_default() += 1;
    }
    fn lines(&self) -> Vec<String> {
        self.0
            .iter()
            .map(|(what, n)| format!("{what}: {n}"))
            .collect()
    }
}
struct Head {
    tone: Tone,
    tied: bool,
    /// Ein Bogen endet hier.
    stops: bool,
    /// Gewählte Seite des Haltebogens, der hier beginnt.
    bend: Option<bool>,
    /// Name und Nummer eines Übergangs und ob er hier beginnt.
    glides: Vec<(&'static str, String, bool)>,
    /// Fingersatz, Zupfhand und Saite.
    near: near::Found,
}
/// Geschriebene Höhe und im Schlagwerk der Schlag dazu.
#[derive(Clone, Debug)]
struct Tone {
    pitch: WrittenPitch,
    stroke: Option<Stroke>,
    look: HeadLook,
    fret: Option<velin_model::StringFret>,
}
impl Tone {
    fn head(&self, event: ObjectId, by: Transposition, order: u64) -> Result<NoteHead> {
        let mut head = NoteHead::from_written(id()?, event, self.pitch, by, 0, order)?;
        if let Some(stroke) = &self.stroke {
            stroke.apply(&mut head);
        }
        head.look = self.look;
        head.string_fret = self.fret;
        Ok(head)
    }
}
/// Balkengruppen über zwei Zeilen gehören der Zeile, auf der ihre Stimme zu
/// Hause ist. Genannt werden nur Noten, die auf der anderen stehen.
fn homes(measure: &Node) -> HashMap<usize, usize> {
    let mut homes = HashMap::new();
    let mut usual: HashMap<&str, BTreeMap<usize, usize>> = HashMap::new();
    let mut open: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
    let mut groups = Vec::new();
    for (place, node) in measure.children.iter().enumerate() {
        if node.name != "note" || node.child("grace").is_some() {
            continue;
        }
        let voice = node.value("voice").unwrap_or("1");
        let staff = node.number::<usize>("staff").unwrap_or(1);
        let first = |b: &&Node| b.attribute("number").unwrap_or("1") == "1";
        let state = node.all("beam").find(first).map(|b| b.text().trim());
        if state == Some("begin") {
            open.insert(voice, Vec::new());
        }
        match open.get_mut(voice) {
            Some(own) => own.push((place, staff)),
            None => *usual.entry(voice).or_default().entry(staff).or_default() += 1,
        }
        // Weitere Töne eines Akkords nennen den Balken nicht noch einmal.
        let more = measure.children.get(place + 1);
        let more = more.is_some_and(|n| n.name == "note" && n.child("chord").is_some());
        let ends = |b: &str| b == "end";
        let ending = state.is_some_and(ends)
            || node.child("chord").is_some()
                && measure.children[..place]
                    .iter()
                    .rev()
                    .find(|n| n.child("chord").is_none())
                    .and_then(|n| n.all("beam").find(first))
                    .is_some_and(|b| ends(b.text().trim()));
        if ending
            && !more
            && let Some(own) = open.remove(voice)
        {
            groups.push((voice, own));
        }
    }
    groups.extend(open);
    for (voice, own) in groups {
        if own.iter().all(|n| n.1 == own[0].1) {
            *usual.entry(voice).or_default().entry(own[0].1).or_default() += own.len();
            continue;
        }
        // Vélin zählt vier Stimmen je Zeile, sonst entscheidet die Mehrheit.
        let known = usual.get(voice).and_then(|u| u.iter().max_by_key(|s| s.1));
        let known = known.map(|s| *s.0).or_else(|| {
            let number = voice.parse::<usize>().ok()?;
            Some(number.checked_sub(1)? / 4 + 1)
        });
        let known = known.filter(|k| own.iter().any(|n| n.1 == *k));
        let home = known.unwrap_or(own[0].1);
        let away = own.iter().filter(|n| n.1 != home);
        homes.extend(away.map(|n| (n.0, home)));
    }
    homes
}
/// Eine Note, ein Akkord oder eine Pause mit Zeichen.
#[derive(Default)]
struct Item {
    start: usize,
    ticks: usize,
    /// Anteil einer eigenen Taktart an der gemeinsamen Zeit.
    share: (usize, usize),
    /// Verhältnis der Teilung, ihr ausdrücklicher Anfang und ihr Ende.
    ratio: Option<(u8, u8)>,
    /// Verhältnis einer inneren Teilung und ob sie hier beginnt.
    nest: Option<((u8, u8), bool)>,
    opens: bool,
    closes: bool,
    number: Option<TupletNumberFormat>,
    bare: bool,
    /// Feste Seite der Zahl, oben wenn wahr.
    side: Option<bool>,
    /// Anfang oder Ende innerer Teilungen mit ihrem Verhältnis.
    levels: Vec<(bool, Option<(u8, u8)>)>,
    /// Vorzeichen der Nebennote einer Verzierung.
    near: Option<i64>,
    look: EventLook,
    /// Zustände des ersten und zweiten Balkens.
    beams: [Option<String>; 2],
    heads: Vec<Head>,
    lyrics: Vec<Syllable>,
    signs: Vec<String>,
    /// Symbole, Klammern und Handsatz.
    extras: near::Found,
    /// Bogennummer und ob er hier beginnt.
    slurs: Vec<(String, bool, Option<bool>)>,
    fermata: bool,
    /// Richtung eines Arpeggios.
    roll: Option<&'static str>,
    /// Balken eines Wechseltremolos und ob es hier beginnt.
    pair: Option<(i64, bool)>,
    /// Kleine Noten davor und dahinter.
    before: Vec<Small>,
    after: Vec<Small>,
}
type Voices = BTreeMap<(usize, usize), Vec<Vec<Item>>>;

/// Wert mit genau dieser Länge, sofern es ihn gibt.
fn value(ticks: usize) -> Option<(i8, u8)> {
    let all = (TickGrid::SHORTEST..=TickGrid::LONGEST).flat_map(|n| [(n, 0), (n, 1), (n, 2)]);
    all.rev()
        .find(|&(n, dotted)| TickGrid::value(n, dotted) == Ok(ticks))
}
/// Zerlegt eine Länge in möglichst große Werte.
pub(super) fn split(mut ticks: usize) -> Option<Vec<(i8, u8, usize)>> {
    let mut parts = Vec::new();
    while ticks > 0 {
        let all = (TickGrid::SHORTEST..=TickGrid::LONGEST).flat_map(|n| [(n, 0), (n, 1)]);
        let sizes = all.filter_map(|v| Some((TickGrid::value(v.0, v.1).ok()?, v)));
        let (size, (base, dotted)) = sizes.filter(|s| s.0 <= ticks).max()?;
        parts.push((base, dotted, size));
        ticks -= size;
    }
    Some(parts)
}
fn step(name: &str) -> Option<PitchStep> {
    "CDEFGAB"
        .find(name)
        .filter(|_| name.len() == 1)
        .map(|i| STEPS[i])
}
fn pitch(note: &Node) -> Option<WrittenPitch> {
    let own = note.child("pitch")?;
    let alter: f64 = own.number("alter").unwrap_or(0.);
    let alter = Rational64::new(alter.round() as i64, 1).ok()?;
    let octave = own.number::<i8>("octave")?;
    Some(WrittenPitch::new(step(own.value("step")?)?, octave, alter))
}
fn tone(node: &Node, what: &str) -> Option<String> {
    let name = node.value(&format!("{what}-step"))?;
    let alter: f64 = node.number(&format!("{what}-alter")).unwrap_or(0.);
    // Deutsche Namen: B liegt einen Halbton unter H.
    Some(match (name, alter.round() as i64) {
        ("B", 0) => "H".into(),
        ("B", -1) => "B".into(),
        (name, 1) => format!("{name}#"),
        (name, -1) => format!("{name}b"),
        (name, _) => name.into(),
    })
}
fn chord(node: &Node) -> Option<String> {
    let root = node.child("root").and_then(|r| tone(r, "root"))?;
    let kind = node.child("kind")?;
    if kind.text() == "none" {
        return Some("N.C.".into());
    }
    let known = KINDS.iter().find(|k| k.0 == kind.text()).map(|k| k.1);
    let suffix = kind.attribute("text").or(known)?;
    let mut text = format!("{root}{suffix}");
    for degree in node.all("degree") {
        let sign = match degree.value("degree-alter") {
            Some("1") => "#",
            Some("-1") => "b",
            _ => "",
        };
        if kind.attribute("text").is_none() {
            write!(text, "{sign}{}", degree.value("degree-value")?).ok()?;
        }
    }
    if let Some(bass) = node.child("bass").and_then(|b| tone(b, "bass")) {
        write!(text, "/{bass}").ok()?;
    }
    Some(text)
}
/// Transposition einer Stimme in einem Takt.
fn transposition(part: &Node, bar: usize) -> Transposition {
    let bars = part.all("measure").take(bar + 1);
    let own = bars.flat_map(|m| m.all("attributes"));
    let found = own.filter_map(|a| a.child("transpose")).last();
    let Some(own) = found else {
        return Transposition::IDENTITY;
    };
    let octave: i16 = own.number("octave-change").unwrap_or(0);
    let chromatic: i16 = own.number("chromatic").unwrap_or(0);
    // Ohne Angabe der Stufen gilt die übliche Schreibweise.
    let usual = [0, 1, 1, 2, 2, 3, 3, 4, 5, 5, 6, 6];
    let steps =
        chromatic.signum() * usual[usize::from(chromatic.unsigned_abs() % 12)] + chromatic / 12 * 7;
    let diatonic: i16 = own.number("diatonic").unwrap_or(steps);
    Transposition::new(diatonic + 7 * octave, chromatic + 12 * octave)
}
fn clef(node: &Node) -> Option<Clef> {
    let octave_shift = node.number("clef-octave-change").unwrap_or(0);
    let line = |usual| node.number("line").unwrap_or(usual);
    let clef = match node.value("sign")? {
        "G" => Clef::G {
            line: line(2),
            octave_shift,
        },
        "F" => Clef::F {
            line: line(4),
            octave_shift,
        },
        "C" => Clef::C {
            line: line(3),
            octave_shift,
        },
        "percussion" => Clef::Percussion,
        _ => return None,
    };
    clefs::look(clef, Transposition::IDENTITY).map(|_| clef)
}
/// Instrument, das eine Datei beim vollen Namen nennt. Heißen mehrere so,
/// entscheidet die Klangkennung.
fn named(name: &str, sound: &str, staves: usize, tab: bool) -> Option<&'static str> {
    let fits = PROFILES.iter().filter(|p| {
        p.staves.len().min(2) == staves
            && p.goes_by(name)
            && p.staves.contains(&velin_instruments::StaffClef::Tab) == tab
            && velin_instruments::beats(p.id).is_empty()
    });
    let own = fits.max_by_key(|p| p.sound == sound);
    own.map(|p| p.id)
}
/// Instrument aus dem Katalog, dessen Name in einem der Namen steckt.
fn known(names: [&str; 2], staves: usize) -> Option<&'static velin_instruments::Profile> {
    let words = |text: &str| text.to_lowercase().replace(['-', '.'], " ");
    names.into_iter().find_map(|name| {
        let name = words(name);
        // Kurze Namen wie „Prim“ müssen für sich stehen, lange dürfen in
        // einem Wort stecken wie in „Soloflöte“.
        let within = |own: &str| match own.trim() {
            own if own.len() > 5 => name.contains(own),
            own => name.split(' ').any(|word| word == own),
        };
        let score = |p: &&velin_instruments::Profile| {
            let own = p.aliases.split('|').chain([p.name, p.id]).map(words);
            let own = own.filter(|a| a.len() > 2 && within(a));
            own.map(|a| a.len()).max().unwrap_or(0)
        };
        let fits = PROFILES.iter().filter(|p| p.staves.len() == staves);
        let fits = fits.filter(|p| !p.staves.contains(&velin_instruments::StaffClef::Tab));
        let fits = fits.filter(|p| velin_instruments::beats(p.id).is_empty());
        // Bei Gleichstand gilt das erste Profil.
        let best = fits.rev().max_by_key(score);
        best.filter(|p| score(p) > 0)
    })
}
/// Passendes Instrument aus dem Katalog nach Name, Zeilen und Schlüssel.
fn profile(names: [&str; 2], staves: usize, clef: Option<Clef>) -> &'static str {
    // Auch ein einzeiliges Instrument kann auf zwei Zeilen stehen.
    let single = || known(names, 1).filter(|_| staves > 1);
    match (known(names, staves).or_else(single), staves, clef) {
        (Some(best), _, _) => best.id,
        (None, 2, _) => "piano",
        (None, _, Some(Clef::F { .. })) => "violoncello",
        (None, _, Some(Clef::C { .. })) => "viola",
        _ => "violin",
    }
}

/// Instrumentenwechsel einer Stimme: ein anderes Instrument an der ersten
/// Note eines Takts oder eine neue Transposition.
fn switches(
    part: &Node,
    listed: Option<&Node>,
    base: &Instrument,
    starts: &[ObjectId],
) -> Result<Vec<InstrumentChange>> {
    let name_of = |id: &str| {
        let mut own = listed?.all("score-instrument");
        own.find(|i| i.attribute("id") == Some(id))?
            .value("instrument-name")
    };
    let mut lane = Vec::new();
    let mut known: Option<&str> = None;
    let mut playing = (base.profile_id.clone(), base.transposition);
    for (bar, measure) in part.all("measure").enumerate().take(starts.len()) {
        let mut ids = measure.all("note").filter_map(|n| n.child("instrument"));
        let id = ids.next().and_then(|i| i.attribute("id"));
        let by = transposition(part, bar);
        let mut now = (playing.0.clone(), by);
        if let Some(id) = id.filter(|id| known.is_some_and(|k| k != *id)) {
            let name = name_of(id).unwrap_or("");
            let staves = base.staves.len().min(2);
            now.0 = named(name, "", staves, false)
                .unwrap_or_else(|| profile([name, ""], staves, None))
                .to_owned();
        }
        known = id.or(known);
        if bar > 0 && now != playing {
            let start = TimeAnchor::measure_start(starts[bar]);
            let mut change = InstrumentChange::new(id_of()?, start, now.0.clone());
            change.transposition = by;
            let new = velin_instruments::profile(&now.0);
            change.playing_range = new.map(ensemble::ranges).transpose()?;
            let changes = |d: &&Node| {
                (d.child("sound")).is_some_and(|s| s.child("instrument-change").is_some())
            };
            let words = measure.all("direction").find(changes);
            change.label = words
                .map(|d| rich::gather(d, fonts::Style::Roman).trim().to_owned())
                .filter(|t| !t.is_empty() && !new.is_some_and(|p| p.goes_by(t)));
            lane.push(change);
            playing = now;
        }
    }
    Ok(lane)
}
fn id_of() -> Result<ObjectId> {
    id()
}

/// Alles aus einer Stimme der Datei, was nicht sofort im Dokument steht.
struct Part<'a> {
    node: &'a Node,
    staves: usize,
    first: usize,
    voices: Voices,
    names: HashMap<(usize, String), usize>,
    /// Eine einzelne Tabulatur ohne Notenzeile.
    lone: bool,
    strokes: Option<Strokes>,
    /// Eigene Taktarten nach Zeile und Takt.
    local: HashMap<(usize, usize), String>,
}
impl Part<'_> {
    fn tone(&self, note: &Node) -> Option<Tone> {
        if let Some(strokes) = &self.strokes {
            let stroke = strokes.of(note)?.clone();
            let pitch = spell(stroke.height(), 0).ok()?;
            return Some(Tone {
                pitch,
                stroke: Some(stroke),
                look: HeadLook::default(),
                fret: None,
            });
        }
        let pitch = pitch(note)?;
        Some(Tone {
            pitch,
            stroke: None,
            look: strokes::read_look(note),
            fret: fret::read(note),
        })
    }
}
/// Was außer der Musik mitkommt. Andere Programme schreiben Hälse und Lagen
/// an jede Note, darum gelten sie nur auf Wunsch.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Take {
    Music,
    #[default]
    Breaks,
    /// Umbrüche, Halsrichtungen und verschobene Texte.
    Look,
}
struct Import {
    take: Take,
    /// Verschobene Zeichen in Hundertsteln eines Linienabstands.
    moved: Vec<Placement>,
    editor: Editor,
    report: Report,
    marks: Vec<Mark>,
    order: u64,
}
impl Import {
    /// Richtung des Halses, wenn die Vorlage auch im Satzbild gilt.
    fn stem(&self, note: &Node, usual: StemLook) -> StemLook {
        match note.value("stem") {
            Some("up") if self.take == Take::Look => StemLook::Up,
            Some("down") if self.take == Take::Look => StemLook::Down,
            _ => usual,
        }
    }
    fn ask(&mut self, command: Value) -> Result<()> {
        self.editor.edit(serde_json::from_value(command)?)
    }
    fn mark(
        &mut self,
        kind: MarkKind,
        anchor: MarkAnchor,
        scope: MarkScope,
        parameters: MarkParameters,
    ) -> Result<()> {
        // Verschiedene Texte dürfen an derselben Stelle stehen.
        let texts = matches!(kind, MarkKind::Text | MarkKind::Expression);
        let same = |m: &Mark| {
            (m.kind, m.anchor, m.scope) == (kind, anchor, scope)
                && (!texts || m.parameters == parameters)
        };
        let single = !matches!(
            anchor,
            MarkAnchor::Event { .. } | MarkAnchor::TwoHeads { .. }
        );
        if single && self.marks.iter().any(same) {
            return Ok(());
        }
        let mut mark = Mark::new(id()?, kind, anchor, self.order)?;
        mark.scope = scope;
        mark.parameters = parameters;
        self.marks.push(mark);
        Ok(())
    }
}

/// Ordnet eine nach Takten sortierte Datei nach Stimmen.
fn partwise(root: &Node) -> Node {
    let mut parts: Vec<Node> = Vec::new();
    for (bar, measure) in root.all("measure").enumerate() {
        for own in measure.all("part") {
            let same = |p: &Node| p.attribute("id") == own.attribute("id");
            let at = parts.iter().position(same).unwrap_or_else(|| {
                let mut part = own.clone();
                part.children.clear();
                parts.push(part);
                parts.len() - 1
            });
            // Setzt eine Stimme aus, bleiben ihre Takte leer.
            let empty = || Node::new("measure", Vec::new());
            parts[at].children.resize_with(bar, empty);
            let full = Node::new("measure", own.children.clone());
            parts[at].children.push(full);
        }
    }
    let mut result = root.clone();
    result.name = "score-partwise".into();
    result.children.retain(|c| c.name != "measure");
    result.children.append(&mut parts);
    result
}
/// Baut aus dem Wurzelelement eine neue Partitur und den Bericht.
pub(super) fn import(root: &Node) -> Result<(Editor, Vec<String>)> {
    import_with(root, Take::default())
}
pub(super) fn import_with(root: &Node, take: Take) -> Result<(Editor, Vec<String>)> {
    if root.name == "score-timewise" {
        return import_with(&partwise(root), take);
    }
    if root.name != "score-partwise" {
        return Err("Die Datei enthält keine MusicXML-Partitur.".into());
    }
    let nodes: Vec<_> = root.all("part").map(fret::untabbed).collect();
    let count = nodes.iter().map(|p| p.0.all("measure").count()).max();
    let count = count.unwrap_or(0);
    if count == 0 || count > MAX_BARS {
        return Err(format!("Die Datei hat {count} Takte, möglich sind 1 bis {MAX_BARS}.").into());
    }
    let mut report = Report::default();
    let list = root.child("part-list").ok_or("Die Stimmenliste fehlt.")?;
    let listed = |part: &Node| {
        let own = |p: &&Node| p.attribute("id") == part.attribute("id");
        list.all("score-part").find(own)
    };
    let mut parts = Vec::new();
    let mut ensemble = Vec::new();
    let mut names = Vec::new();
    let mut tabs = Vec::new();
    let mut first = 0;
    for (node, tab) in &nodes {
        let (node, tab) = (node.as_ref(), usize::from(*tab));
        let attributes = || node.children.iter().flat_map(|m| m.all("attributes"));
        let staves = attributes().filter_map(|a| a.number::<usize>("staves"));
        let wanted = (staves.max().unwrap_or(1) - tab).max(1);
        if wanted > ensemble::MOST {
            report.add("Zeilen über die vierte hinaus");
        }
        let staves = wanted.min(ensemble::MOST);
        let text = |key| listed(node).and_then(|p| p.value(key)).unwrap_or("");
        let opening = attributes().find_map(|a| a.child("clef")).and_then(clef);
        let mut clefs = attributes().flat_map(|a| a.all("clef"));
        let lone = staves == 1 && tab == 0 && clefs.any(|c| c.value("sign") == Some("TAB"));
        tabs.push((tab > 0, lone));
        let sound = listed(node).and_then(|p| p.child("score-instrument"));
        let sort = sound
            .and_then(|s| s.value("instrument-sound"))
            .unwrap_or("");
        let sound = sound.and_then(|s| s.value("instrument-name")).unwrap_or("");
        let strokes = if staves == 1 {
            strokes::read(node, listed(node))?
        } else {
            None
        };
        // Ein Klavier auf nur einer Zeile bleibt ein Klavier.
        let called = [text("part-name"), sound];
        let grand = known(called, 2).filter(|_| staves == 1 && known(called, 1).is_none());
        ensemble.push(match &strokes {
            Some(own) => {
                let high = own.kit.strokes[0].key >= 60;
                let usual = if high { "percussion" } else { "drumset" };
                let exact = strokes::named(text("part-name"));
                exact.unwrap_or(usual).to_owned()
            }
            None => {
                let exact = named(sound, sort, staves.min(2), lone);
                let own = exact.unwrap_or_else(|| match fret::guess(node) {
                    "bass-guitar" if lone => "electric-bass-4-str-tab",
                    _ if lone => "guitar-nylon-tablature",
                    _ => grand.map_or_else(|| profile(called, staves.min(2), opening), |p| p.id),
                });
                // Eine Tabulatur braucht ein Griffbrett.
                let plain = tab > 0 && velin_instruments::strings(own).is_empty();
                if plain { fret::guess(node) } else { own }.to_owned()
            }
        });
        names.push((
            text("part-name").to_owned(),
            text("part-abbreviation").to_owned(),
        ));
        parts.push(Part {
            node,
            staves,
            first,
            voices: Voices::new(),
            names: HashMap::new(),
            strokes,
            lone,
            local: HashMap::new(),
        });
        first += staves;
    }
    let title = root.child("work").and_then(|w| w.value("work-title"));
    let title = title
        .or(root.value("movement-title"))
        .unwrap_or("")
        .to_owned();
    let title: String = title
        .replace(char::is_control, " ")
        .chars()
        .take(128)
        .collect();
    let meters = meters(&mut parts, count)?;
    // Ein kürzerer erster Takt ist ein Auftakt.
    let first = parts.iter().filter_map(|p| measures(p).next());
    let ticks = first.clone().map(extent).max().unwrap_or(0);
    let named = first
        .clone()
        .any(|m| m.attribute("implicit") == Some("yes") || m.attribute("number") == Some("0"));
    let whole = TickGrid::ticks(meter::parse(&meters[0])?.duration())?;
    let pickup = named && count > 1 && meters[0] == meters[1] && (1..whole).contains(&ticks);
    let editor = Editor::create(count - usize::from(pickup), &meters[0], &title, &ensemble)?;
    let mut work = Import {
        take,
        moved: Vec::new(),
        editor,
        report,
        marks: Vec::new(),
        order: 1,
    };
    // Mehr Zeilen, als das Instrument von sich aus hat.
    for (index, part) in parts.iter().enumerate() {
        let own = work.editor.session.document().scores[0].instruments[index]
            .staves
            .len();
        for _ in own..part.staves {
            work.ask(json!({"op":"ensemble","action":"staff","index":index}))?;
        }
        for _ in part.staves..own {
            work.ask(json!({"op":"ensemble","action":"unstaff","index":index}))?;
        }
    }
    if pickup {
        let text = format!("{ticks}/{}", TickGrid::WHOLE);
        work.ask(json!({"op":"pickup","text":text}))?;
    }
    for bar in 1..count {
        if meters[bar] != meters[bar - 1] {
            work.ask(json!({"op":"meter","first":bar,"last":count-1,"text":meters[bar]}))?;
        }
    }
    lengths(&mut work, &parts, &meters, usize::from(pickup))?;
    for part in &parts {
        let mut own: Vec<_> = part.local.iter().collect();
        own.sort();
        for (&(line, bar), text) in own {
            // Verschiedene Zählung ist nur bei vollen Takten eindeutig.
            let staff = part.first + line;
            let wish = json!({"op":"meter","first":bar,"last":bar,"text":text,"alone":staff});
            if work.ask(wish).is_err() {
                work.report.add("Eigene Taktarten einzelner Zeilen");
            }
        }
    }
    keys(&mut work, &parts, count)?;
    form(&mut work, &parts, count)?;
    let mut document = work.editor.session.document().clone();
    if let Some(author) = root.child("identification").and_then(|i| {
        let mut all = i.all("creator");
        all.find(|c| c.attribute("type").is_none_or(|t| t == "composer"))
    }) {
        document.metadata.author = author.text().chars().take(128).collect();
    }
    details(root, &mut document.metadata);
    let starts: Vec<_> = document.scores[0]
        .measures
        .iter()
        .map(Measure::id)
        .collect();
    for (i, (name, short)) in names.into_iter().enumerate() {
        let part = &mut document.scores[0].instruments[i];
        part.transposition = transposition(parts[i].node, 0);
        if let Some(own) = &parts[i].strokes {
            part.kit = Some(own.kit.clone());
            part.transposition = Transposition::IDENTITY;
        } else {
            part.change_lane = switches(parts[i].node, listed(parts[i].node), part, &starts)?;
        }
        let clean = |s: String| s.replace(char::is_control, " ").trim().to_owned();
        if !name.trim().is_empty() {
            part.long_name = clean(name);
            part.short_name = clean(short);
            if part.short_name.is_empty() {
                part.short_name = part.long_name.chars().take(4).collect();
            }
        }
    }
    for part in &mut parts {
        read(&mut work, &mut document, part)?;
    }
    for part in &parts {
        fill(&mut work, &mut document, part)?;
    }
    document.scores[0].marks.append(&mut work.marks);
    if take != Take::Music {
        arranged(&mut document, &parts, &mut work.moved)?;
    }
    let mut lines = work.report.lines();
    let mut editor = work.editor;
    editor.session = DocumentSession::new(document)?;
    let score = &editor.session.document().scores[0];
    let wanted = tabs.iter().zip(&score.instruments).enumerate();
    let wanted: Vec<_> = wanted
        .filter(|(_, (tab, _))| tab.0 || tab.1)
        .map(|(i, (_, part))| (i, fret::strings(part).is_some()))
        .collect();
    for (index, playable) in wanted {
        let staff = parts[index].first;
        let own = root.all("part").nth(index).and_then(fret::tuning);
        if let Some((open, capo)) = own.filter(|_| playable) {
            let reached = fret::reached(parts[index].node);
            let wish = fret::Wish::tuned(staff, open, capo, reached);
            if fret::tune(&mut editor.session, &wish).is_err() {
                lines.push("Stimmung der Saiten".to_owned());
            }
        }
    }
    let wanted: Vec<_> = {
        let score = &editor.session.document().scores[0];
        let all = tabs.iter().zip(&score.instruments).enumerate();
        all.filter(|(_, (tab, _))| tab.0)
            .map(|(i, (_, part))| (i, fret::strings(part).is_some()))
            .collect()
    };
    for (index, playable) in wanted {
        if playable {
            let couple = json!({"op":"ensemble","action":"couple","index":index,"tab":true});
            editor.handle(couple.to_string().as_bytes())?;
            lines.push("Tabulatur neu aus den Noten gebildet".to_owned());
        } else {
            lines.push("Tabulatur ohne passendes Griffbrett weggelassen".to_owned());
        }
    }
    editor.snapshot()?;
    Ok((editor, lines))
}
/// Umbrüche und Lagen der Datei in der Ansicht der Partitur.
fn arranged(document: &mut Document, parts: &[Part<'_>], moved: &mut Vec<Placement>) -> Result<()> {
    let mut wishes = BTreeMap::new();
    for (bar, measure) in parts.iter().flat_map(|p| measures(p).enumerate()) {
        let set = |name: &str| {
            measure
                .all("print")
                .any(|p| p.attribute(name) == Some("yes"))
        };
        if bar > 0 && set("new-page") {
            wishes.insert(bar, ViewBreakKind::Page);
        } else if bar > 0 && set("new-system") {
            wishes.entry(bar).or_insert(ViewBreakKind::Line);
        }
    }
    let ids: Vec<_> = document.scores[0]
        .measures
        .iter()
        .map(Measure::id)
        .collect();
    let master = document.master_view;
    let view = document.views.iter_mut().find(|v| Some(v.id()) == master);
    let view = view.ok_or("Die Ansicht fehlt.")?;
    for (bar, kind) in wishes {
        let anchor = TimeAnchor::measure_offset(ids[bar], Rational64::ZERO);
        view.local_breaks.push(ViewBreak::new(id()?, anchor, kind));
    }
    view.placements.append(moved);
    Ok(())
}
/// Versatz eines Zeichens in Hundertsteln eines Linienabstands.
fn shifted(direction: &Node) -> Option<(i32, i32)> {
    let mut parts = direction.all("direction-type").flat_map(|t| &t.children);
    parts.find_map(|own| {
        let read = |name| own.attribute(name).and_then(|v| v.parse::<f64>().ok());
        let (x, y) = (read("relative-x"), read("relative-y"));
        (x.is_some() || y.is_some()).then(|| {
            // MusicXML zählt Zehntel eines Linienabstands und nach oben.
            let unit = |v: Option<f64>| (v.unwrap_or(0.) * 10.).round().clamp(-9e4, 9e4) as i32;
            (unit(x), -unit(y))
        })
    })
}
fn measures<'a>(part: &Part<'a>) -> impl Iterator<Item = &'a Node> + use<'a> {
    part.node.children.iter().filter(|c| c.name == "measure")
}
/// Taktart eines Elements im Wortlaut des Dialogs.
fn meter_text(time: &Node, bar: usize) -> Result<String> {
    let beats = time.value("beats").unwrap_or("4");
    let symbol = time.attribute("symbol").unwrap_or("");
    let sum = beats
        .split('+')
        .map(|n| n.trim().parse::<u16>().unwrap_or(0));
    let unit = time.value("beat-type").unwrap_or("4");
    let mut now = format!("{}/{unit}", sum.sum::<u16>());
    if beats.contains('+') {
        write!(now, " {beats}")?;
    }
    match (symbol, now.as_str()) {
        ("common", "4/4") => now = "C".into(),
        ("cut", "2/2") => now = "C|".into(),
        _ => {}
    }
    if time.attribute("print-object") == Some("no") {
        now.push_str(" frei");
    }
    meter::parse(&now).map_err(|_| {
        let bar = bar + 1;
        format!("Takt {bar}: Die Taktart {now} wird noch nicht unterstützt.")
    })?;
    Ok(now)
}
/// Gemeinsame Taktart je Takt. Zählt eine Zeile für sich, trägt sie ihre
/// eigene, sofern sie dieselbe Zeit füllt.
fn meters(parts: &mut [Part<'_>], count: usize) -> Result<Vec<String>> {
    let mut now = "4/4".to_owned();
    let mut meters = vec![String::new(); count];
    let mut divisions = vec![1; parts.len()];
    let mut own: Vec<Vec<Option<String>>> = parts.iter().map(|p| vec![None; p.staves]).collect();
    let lasts =
        |text: &str| -> Result<usize> { Ok(TickGrid::ticks(meter::parse(text)?.duration())?) };
    for (bar, common) in meters.iter_mut().enumerate() {
        let mut here = Vec::new();
        let (mut extent, mut all) = (0, true);
        for (i, part) in parts.iter().enumerate() {
            let Some(measure) = measures(part).nth(bar) else {
                continue;
            };
            let attributes = || measure.all("attributes");
            let new = attributes().filter_map(|a| a.number::<usize>("divisions"));
            divisions[i] = new.filter(|n| *n > 0).last().unwrap_or(divisions[i]);
            let ticks = self::extent(measure) * divided(measure) / divisions[i];
            extent = extent.max(ticks);
            let mut known = false;
            for time in attributes().flat_map(|a| a.all("time")) {
                let line = time.attribute("number").and_then(|n| n.parse().ok());
                here.push((i, line, meter_text(time, bar)?));
                known |= line.is_none();
            }
            all &= known;
        }
        let mut fits = None;
        for (_, _, text) in &here {
            if fits.is_none() && lasts(text)? == extent {
                fits = Some(text.clone());
            }
        }
        let before = now.clone();
        if let Some(text) = fits {
            now = text;
        } else if let Some(first) = here.first()
            && (all || lasts(&now)? != extent)
        {
            now.clone_from(&first.2);
        }
        if now != before {
            // Wer nichts eigenes nennt, folgt der neuen gemeinsamen Taktart.
            own.iter_mut().flatten().for_each(|o| *o = None);
        }
        for (i, line, text) in here {
            let lines = own[i].iter_mut().enumerate();
            for (_, own) in lines.filter(|o| line.is_none_or(|n: usize| n == o.0 + 1)) {
                *own = Some(text.clone()).filter(|t| *t != now);
            }
        }
        for (part, own) in parts.iter_mut().zip(&own) {
            for (k, text) in own.iter().enumerate() {
                if let Some(text) = text {
                    part.local.insert((k, bar), text.clone());
                }
            }
        }
        common.clone_from(&now);
    }
    Ok(meters)
}
/// Tonarten je Zeile. Die erste Stimme gibt sie vor, andere Zeilen weichen
/// nur ab, wo sie anders klingen.
fn keys(work: &mut Import, parts: &[Part<'_>], count: usize) -> Result<()> {
    let mut all: Vec<Option<Vec<Option<Key>>>> = Vec::new();
    for part in parts {
        let mut own = vec![vec![None; count]; part.staves];
        for (bar, measure) in measures(part).enumerate() {
            for node in measure.all("attributes").flat_map(|a| a.all("key")) {
                let Some(key) = Key::read(node, part.node, bar)? else {
                    continue;
                };
                let line = node
                    .attribute("number")
                    .and_then(|n| n.parse::<usize>().ok());
                for (i, own) in own.iter_mut().enumerate() {
                    if line.is_none_or(|n| n == i + 1) {
                        own[bar] = Some(key.clone());
                    }
                }
            }
        }
        for own in own {
            let silent = part.strokes.is_some() || own.iter().all(Option::is_none);
            all.push((!silent).then_some(own));
        }
    }
    let Some(lead) = all.iter().flatten().next().cloned() else {
        return Ok(());
    };
    let mut set = |lines: Option<usize>, own: &[Option<Key>], from: Option<&[Option<Key>]>| {
        let usual = || Key::usual(0, false);
        let (mut last, mut other) = (usual(), usual());
        for (bar, key) in own.iter().enumerate() {
            let shift = from.is_some_and(|f| match &f[bar] {
                Some(new) if new.sound() != other.sound() => {
                    other = new.clone();
                    true
                }
                _ => false,
            });
            let new = key.as_ref().is_some_and(|k| match from {
                Some(_) => k.sound() != last.sound(),
                None => *k != last,
            });
            if let Some(key) = key.as_ref().filter(|_| new) {
                last = key.clone();
            }
            if new || shift {
                let mut wish = json!({"op":"key","first":bar,"last":count - 1,"text":last.name()?,"notes":"keep"});
                if let Some(line) = lines {
                    wish["staff"] = line.into();
                }
                work.ask(wish)?;
            }
        }
        Ok::<_, Box<dyn std::error::Error>>(())
    };
    set(None, &lead, None)?;
    let sounds = |own: &[Option<Key>]| {
        let mut last = Key::usual(0, false).sound();
        let all = own.iter().map(|k| {
            if let Some(k) = k {
                last = k.sound();
            }
            last.clone()
        });
        all.collect::<Vec<_>>()
    };
    let usual = sounds(&lead);
    for (line, own) in all.iter().enumerate() {
        if let Some(own) = own.as_ref().filter(|own| sounds(own) != usual) {
            set(Some(line), own, Some(&lead))?;
        }
    }
    Ok(())
}
/// Klingende Tonart einer Datei.
#[derive(Clone, PartialEq)]
enum Key {
    Usual(i16, bool),
    Open,
    Free(KeySignature),
}
impl Key {
    const fn usual(fifths: i16, minor: bool) -> Self {
        Self::Usual(fifths, minor)
    }
    fn read(node: &Node, part: &Node, bar: usize) -> Result<Option<Self>> {
        let by = Concert::new(transposition(part, bar)).transposition();
        let steps = node.all("key-step").map(|s| s.text().to_owned());
        let alters = node
            .all("key-alter")
            .map(|a| a.text().parse::<f64>().unwrap_or(0.));
        let signs = steps.zip(alters).filter_map(|(step, alter)| {
            let step = ["C", "D", "E", "F", "G", "A", "B"]
                .iter()
                .position(|s| *s == step)?;
            Some((step as i8, alter.round().clamp(-2., 2.) as i8))
        });
        let signs: Vec<_> = signs.collect();
        if !signs.is_empty() {
            let own = key::custom(&signs);
            let same = by.diatonic_steps() % 7 == 0 && by.chromatic_semitones() % 12 == 0;
            let own = if same {
                own
            } else {
                key::custom(&key::moved(&own, by)?)
            };
            return Ok(Some(Self::Free(own)));
        }
        let Some(fifths) = node.number::<i16>("fifths") else {
            return Ok(None);
        };
        if node.value("mode") == Some("none") && fifths == 0 {
            return Ok(Some(Self::Open));
        }
        let sound = fifths + 7 * by.chromatic_semitones() - 12 * by.diatonic_steps();
        let minor = node.value("mode") == Some("minor");
        Ok(Some(Self::Usual((sound + 7).rem_euclid(12) - 7, minor)))
    }
    /// Gleich klingende Vorzeichnungen, ob Dur, Moll oder enharmonisch.
    fn sound(&self) -> Self {
        match self {
            Self::Usual(fifths, _) => Self::Usual(fifths.rem_euclid(12), false),
            other => other.clone(),
        }
    }
    fn name(&self) -> Result<String> {
        Ok(match self {
            Self::Open => "atonal".to_owned(),
            Self::Free(own) => velin_notation::german_key_name(own),
            &Self::Usual(fifths, minor) => {
                let (names, mode) = if minor {
                    (MINOR, "moll")
                } else {
                    (MAJOR, "dur")
                };
                let name = usize::try_from(fifths + 7).ok().and_then(|i| names.get(i));
                format!("{}-{mode}", name.ok_or("Unbekannte Tonart")?)
            }
        })
    }
}
fn form(work: &mut Import, parts: &[Part<'_>], count: usize) -> Result<()> {
    let mut places = Vec::new();
    let Some(part) = parts.first() else {
        return Ok(());
    };
    let (mut repeats, mut endings, mut jumps) = (Vec::new(), Vec::new(), Vec::new());
    let (mut from, mut ending) = (0, None::<(usize, Vec<u8>)>);
    for (bar, measure) in measures(part).enumerate() {
        for line in measure.all("barline") {
            let left = line.attribute("location") == Some("left");
            let shape = match line.value("bar-style").unwrap_or("") {
                _ if left || line.child("repeat").is_some() => None,
                "light-light" => Some("double"),
                "dashed" => Some("dashed"),
                "dotted" => Some("dotted"),
                "light-heavy" if bar + 1 < count => Some("end"),
                "heavy-light" => Some("reverse"),
                "heavy" => Some("heavy"),
                "heavy-heavy" => Some("heavies"),
                "none" => Some("none"),
                _ => None,
            };
            if let Some(shape) = shape {
                work.ask(json!({"op":"barline","bar":bar,"kind":shape}))?;
            }
            if let Some(own) = line.child("ending") {
                let numbers = own.attribute("number").unwrap_or("1");
                let numbers = numbers
                    .split([',', ' '])
                    .filter_map(|n| n.trim().parse().ok());
                if own.attribute("type") == Some("start") {
                    ending = Some((bar, numbers.collect()));
                } else if let Some((first, numbers)) = ending.take() {
                    // Ohne klare Angabe schließen alle außer der letzten.
                    let closed = match own.attribute("type") {
                        Some("stop") => Some(true),
                        Some("discontinue") => Some(false),
                        _ => None,
                    };
                    endings.push((first, bar, numbers, closed));
                }
            }
            match line.child("repeat").and_then(|r| r.attribute("direction")) {
                Some("forward") => from = bar,
                Some("backward") => {
                    let times = line.child("repeat").and_then(|r| r.attribute("times"));
                    let times = times.and_then(|t| t.parse::<u8>().ok()).unwrap_or(2);
                    // Folgeklammern gehören noch zur selben Wiederholung.
                    let same = |r: &&mut (usize, usize, u8)| r.0 == from;
                    match repeats.iter_mut().find(same) {
                        Some(known) => (known.1, known.2) = (bar, known.2.max(times) + 1),
                        None => repeats.push((from, bar, times)),
                    }
                    if ending.is_none() && !endings.iter().any(|e| e.1 == bar) {
                        from = bar + 1;
                    }
                }
                _ => {}
            }
        }
        for (name, onward) in measure.children.iter().filter_map(place_of) {
            let kind = if onward { "goto" } else { "place" };
            places.push(json!({"op":"form","kind":kind,"first":bar,"last":bar,"name":name}));
        }
        // Das Zeichen darf anstelle des Wortes stehen.
        let drawn = measure.all("direction").any(|d| {
            let mut all = d.all("direction-type").flat_map(|t| &t.children);
            let own = d
                .child("sound")
                .is_some_and(|s| s.attribute("tocoda").is_some());
            own && all.any(|n| n.name == "symbol" || n.name == "coda")
        });
        for sound in measure
            .children
            .iter()
            .filter(|c| place_of(c).is_none())
            .flat_map(|c| {
                let own = (c.name == "sound").then_some(c);
                own.into_iter().chain(c.all("sound"))
            })
        {
            for (name, kind) in [
                ("segno", "segno"),
                ("coda", "coda"),
                ("fine", "fine"),
                ("tocoda", "tocoda"),
                ("dacapo", "dacapo"),
                ("dalsegno", "dalsegno"),
            ] {
                if sound.attribute(name).is_some() {
                    jumps.push((bar, kind, drawn && kind == "tocoda"));
                }
            }
        }
    }
    let has = |kind| jumps.iter().any(|j| j.1 == kind);
    let until = if has("tocoda") {
        Some("coda")
    } else {
        has("fine").then_some("fine")
    };
    let mut wanted = Vec::new();
    for (first, last, times) in repeats {
        // Jede Klammer braucht den Durchgang, den sie nennt.
        let inside = endings.iter().filter(|e| (first..=last + 1).contains(&e.0));
        let most = inside.flat_map(|e: &(usize, usize, Vec<u8>, Option<bool>)| e.2.iter().copied());
        let times = times.max(most.max().unwrap_or(0));
        wanted.push(json!({"op":"form","kind":"repeat","first":first,"last":last,"count":times}));
    }
    for (first, last, numbers, closed) in endings {
        wanted.push(json!({"op":"form","kind":"volta","first":first,"last":last,
            "numbers":numbers,"closed":closed}));
    }
    for (bar, kind, drawn) in jumps {
        let mut jump = json!({"op":"form","kind":kind,"first":bar,"last":bar});
        if drawn {
            jump["name"] = "coda".into();
        }
        if let (Some(until), "dacapo" | "dalsegno") = (until, kind) {
            jump["until"] = until.into();
        }
        wanted.push(jump);
    }
    wanted.append(&mut places);
    for command in wanted {
        if command["last"].as_u64().unwrap_or(0) as usize >= count || work.ask(command).is_err() {
            work.report.add("Wiederholungen oder Sprünge");
        }
    }
    Ok(())
}

/// Liest Noten und Zeichen einer Stimme der Datei.
fn read(work: &mut Import, document: &mut Document, part: &mut Part<'_>) -> Result<()> {
    let score = document.scores[0].clone();
    let grid = TickGrid::new(&score)?;
    let count = score.measures.len();
    let owner = score
        .instrument_at(part.first)
        .ok_or("Instrument fehlt")?
        .id();
    let instrument = MarkScope::Instrument {
        instrument_id: owner,
    };
    let mut divisions = 1_usize;
    let mut clefs: Vec<Vec<(usize, Clef)>> = vec![Vec::new(); part.staves];
    let mut rules: Vec<Vec<(usize, u8)>> = vec![Vec::new(); part.staves];
    let mut wedges: HashMap<String, (usize, Wedge)> = HashMap::new();
    let mut easing: HashMap<String, (usize, velin_playback::tempo::Gradual)> = HashMap::new();
    let mut ropes: HashMap<String, (usize, lines::Spec, LineEnd)> = HashMap::new();
    let mut pedal: Option<(usize, &str)> = None;
    // Beginn und Länge jeder Taktwiederholung, 0 beendet sie.
    let mut repeats: Vec<Vec<(usize, usize)>> = vec![Vec::new(); part.staves];
    let staves = score.staves().skip(part.first).take(part.staves);
    let staves: Vec<_> = staves.map(Staff::id).collect();
    let mut octaves: HashMap<(usize, String), (usize, i64)> = HashMap::new();
    for (bar, measure) in measures(part).enumerate() {
        let start = grid.bounds()[bar];
        let length = grid.bounds()[bar + 1] - start;
        // Ein Auftakt steht am Ende seines Takts, Pausen füllen den Anfang.
        let shift = if bar == 0 {
            length.saturating_sub(extent(measure))
        } else {
            0
        };
        let ticks = |n: usize, divisions: usize| {
            let scaled = n * QUARTER;
            scaled
                .is_multiple_of(divisions)
                .then_some(scaled / divisions)
        };
        // Genaue Lage in Teilen einer Viertel, Vielfache von `divisions`.
        let (mut now, mut before) = (0_usize, 0_usize);
        // Vorschläge warten auf die nächste Note ihrer Stimme.
        let mut small: HashMap<(usize, String), Vec<Small>> = HashMap::new();
        let homes = homes(measure);
        let mut open: Option<(usize, (i32, i32))> = None;
        for (place, node) in measure
            .children
            .iter()
            .chain([&Node::new("end", Vec::new())])
            .enumerate()
        {
            // Der Versatz gilt für alle Zeichen der vorigen Angabe.
            if let Some((from, (x, y))) = open.take() {
                let own = work.marks[from..]
                    .iter()
                    .map(|m| format!("mark/{}", m.id()));
                let own: Vec<_> = own.map(|part| Placement::new(part, x, y)).collect();
                work.moved.extend(own);
            }
            if node.name == "direction" && work.take == Take::Look {
                open = shifted(node).map(|by| (work.marks.len(), by));
            }
            let duration = node.number::<usize>("duration").unwrap_or(0);
            let shown = node.number::<usize>("staff").unwrap_or(1);
            let staff = homes.get(&place).copied().unwrap_or(shown);
            let here = ticks(now, divisions).map(|t| t + shift);
            match node.name.as_str() {
                "attributes" => {
                    if let Some(n) = node.number::<usize>("divisions").filter(|n| *n > 0) {
                        now = now * n / divisions;
                        divisions = n;
                    }
                    for own in node.all("clef") {
                        let line = own.attribute("number").and_then(|n| n.parse().ok());
                        let line = line.unwrap_or(1_usize);
                        let Some(track) = line.checked_sub(1).and_then(|i| clefs.get_mut(i)) else {
                            continue;
                        };
                        match clef(own) {
                            Some(clef) if now == 0 => track.push((bar, clef)),
                            Some(clef) => {
                                if here != Some(shift + length) {
                                    work.report
                                        .add("Schlüsselwechsel auf den nächsten Takt gelegt");
                                }
                                track.push((bar + 1, clef));
                            }
                            // Eine einzelne Tabulatur steht schon als solche da.
                            None if part.lone && own.value("sign") == Some("TAB") => {}
                            None => work.report.add("Nicht unterstützte Schlüssel"),
                        }
                    }
                    for own in node.all("staff-details") {
                        let line = own.attribute("number").and_then(|n| n.parse().ok());
                        let track = rules.get_mut(line.unwrap_or(1_usize).wrapping_sub(1));
                        let count = own.number::<u8>("staff-lines");
                        let count = count.filter(|n| (1..=10).contains(n));
                        if let (Some(track), Some(count)) = (track, count) {
                            track.push((bar, count));
                        }
                    }
                    for style in node.all("measure-style") {
                        let Some(sign) = style.child("measure-repeat") else {
                            // Mehrtaktpausen fasst der Auszug selbst zusammen.
                            if style.child("multiple-rest").is_none() {
                                work.report.add("Rhythmische Schrägstriche");
                            }
                            continue;
                        };
                        let own = style.attribute("number").and_then(|n| n.parse().ok());
                        let own = own.map_or(0..part.staves, |n: usize| n.max(1) - 1..n.max(1));
                        for track in repeats.iter_mut().skip(own.start).take(own.len()) {
                            let bars = style.number("measure-repeat").unwrap_or(1_usize);
                            let start = sign.attribute("type") != Some("stop");
                            track.push((bar, if start { bars } else { 0 }));
                        }
                    }
                }
                "backup" => now = now.saturating_sub(duration),
                "forward" => now += duration,
                "note" => {
                    if node.child("grace").is_some() {
                        let name = node.value("voice").unwrap_or("1").to_owned();
                        let own = part.tone(node).filter(|_| staff <= part.staves);
                        let Some(tone) = own else {
                            work.report.add("Vorschlagsnoten");
                            continue;
                        };
                        let list = small.entry((staff, name)).or_default();
                        match list.last_mut().filter(|_| node.child("chord").is_some()) {
                            Some(last) => last.tones.push(tone),
                            None => list.push(Small::new(node, tone)),
                        }
                        continue;
                    }
                    let joined = node.child("chord").is_some();
                    let at = if joined { before } else { now };
                    if !joined {
                        before = now;
                        now += duration;
                    }
                    if staff > part.staves {
                        work.report.add("Töne in weggelassenen Zeilen");
                        continue;
                    }
                    let place = ticks(at, divisions).zip(ticks(duration, divisions));
                    let Some((at, length_of)) = place.filter(|p| p.1 > 0) else {
                        work.report.add("Töne in nicht unterstützten Teilungen");
                        continue;
                    };
                    let at = at + shift;
                    if at + length_of > length {
                        work.report.add("Töne hinter dem Taktende");
                        continue;
                    }
                    let name = node.value("voice").unwrap_or("1").to_owned();
                    let waiting = if joined {
                        None
                    } else {
                        small.remove(&(staff, name.clone()))
                    };
                    let known = part.names.iter().filter(|n| n.0.0 == staff).count();
                    // Im Schlagwerk zählt die Nummer, die Bassdrum allein steht
                    // sonst in der ersten Stimme.
                    let known = match &part.strokes {
                        Some(_) => strokes::voice(&name),
                        None => known,
                    };
                    let voice = *part.names.entry((staff, name)).or_insert(known);
                    if voice >= Lane::VOICES {
                        work.report.add("Töne ab der fünften Stimme");
                        continue;
                    }
                    let empty = || (0..count).map(|_| Vec::new()).collect();
                    let own = part.tone(node);
                    let list = part.voices.entry((staff - 1, voice)).or_insert_with(empty);
                    if let Some(waiting) = waiting {
                        // Vor einer Pause oder ausdrücklich dahinter gehören sie
                        // zur Note davor.
                        let rest = node.child("rest").is_some();
                        let (after, first): (Vec<_>, Vec<_>) =
                            waiting.into_iter().partition(|s| rest || s.after);
                        behind(list, bar, after, &mut work.report);
                        {
                            let mut own = item(node, at, length_of);
                            own.look.stem = work.stem(node, own.look.stem);
                            list[bar].push(own);
                        }
                        if let Some(own) = list[bar].last_mut() {
                            own.before = first;
                        }
                    } else if !joined {
                        {
                            let mut own = item(node, at, length_of);
                            own.look.stem = work.stem(node, own.look.stem);
                            list[bar].push(own);
                        }
                    }
                    if node.child("rest").is_some() {
                        continue;
                    }
                    let Some(tone) = own else {
                        work.report.add("Schläge ohne Tonhöhe");
                        continue;
                    };
                    let ties = |kind| node.all("tie").any(|t| t.attribute("type") == Some(kind));
                    let (tied, stops) = (ties("start"), ties("stop"));
                    if let Some(own) = list[bar].last_mut().filter(|i| i.start == at) {
                        own.look.staff = i8::try_from(shown as i64 - staff as i64)?;
                        own.heads.push(Head {
                            tone,
                            tied,
                            stops,
                            bend: bend(node),
                            glides: glides(node),
                            near: near::read_note(node).1,
                        });
                    }
                }
                "direction" => {
                    let offset = node.number::<i64>("offset").unwrap_or(0);
                    let at = usize::try_from(now as i64 + offset).unwrap_or(0);
                    let at = ticks(at, divisions).map_or(0, |t| t + shift).min(length);
                    let slot = start + at;
                    if slot >= grid.end()
                        && node.child("direction-type").is_some_and(|t| {
                            !t.children.iter().any(|c| {
                                matches!(
                                    c.name.as_str(),
                                    "wedge" | "pedal" | "octave-shift" | "bracket" | "dashes"
                                )
                            })
                        })
                    {
                        continue;
                    }
                    let anchor = MarkAnchor::Position {
                        time: grid.anchor(slot)?,
                    };
                    let tempo = tempo(node);
                    // „rit.“ mit gestrichelter Linie ist ein Tempoverlauf.
                    if let Some((number, own)) = eased(node) {
                        easing.insert(number, (slot, own));
                        continue;
                    }
                    let ended = dashes(node, "stop").and_then(|n| easing.remove(&n));
                    if let Some((from, mut own)) = ended.filter(|e| e.0 < slot) {
                        own.goal = tempo.and_then(|t| u16::try_from(t).ok());
                        let anchor = MarkAnchor::TimeSpan {
                            start: grid.anchor(from)?,
                            end: grid.anchor(slot)?,
                        };
                        let text = MarkParameters::Text(own.text());
                        work.mark(MarkKind::TempoLine, anchor, MarkScope::Default, text)?;
                        continue;
                    }
                    // Worte wie „Allegro“ nennen ihr Tempo schon selbst.
                    let spoken = rich::gather(node, fonts::Style::Bold);
                    let change = velin_playback::tempo::parse(&spoken).and_then(|m| m.change());
                    let whole = match (change, tempo) {
                        (Some(velin_playback::tempo::Change::Rate(own)), Some(tempo)) => {
                            (own - tempo as f64).abs() < 1.
                        }
                        (Some(velin_playback::tempo::Change::Rate(_)), None) | (None, _) => false,
                        (Some(_), tempo) => {
                            tempo.is_none() && node.attribute("placement") != Some("below")
                        }
                    };
                    let plain = |t: &Node| matches!(t.name.as_str(), "words" | "symbol");
                    let mut kinds = node.all("direction-type").flat_map(|t| &t.children);
                    let back = tempo.is_none() && returns(node);
                    if (whole || back) && kinds.all(plain) {
                        let text = if back { "a tempo".into() } else { spoken };
                        let text = MarkParameters::Text(text);
                        work.mark(MarkKind::Tempo, anchor, MarkScope::Default, text)?;
                        continue;
                    }
                    if let Some(tempo) = tempo {
                        let value = MarkParameters::Numeric(tempo);
                        work.mark(MarkKind::Tempo, anchor, MarkScope::Default, value)?;
                    }
                    let types = node.all("direction-type").flat_map(|t| &t.children);
                    let mut worded = false;
                    let shown = node.number::<usize>("staff").unwrap_or(1);
                    let everyone = node.attribute("system") == Some("only-top");
                    let line_scope = match everyone {
                        true => MarkScope::Default,
                        false => MarkScope::Staff {
                            staff_id: staves[shown.clamp(1, part.staves) - 1],
                        },
                    };
                    let below = node.attribute("placement") == Some("below");
                    // Text am Anfang oder Ende einer Linie gehört zu ihr.
                    let lined = node.all("direction-type").any(|t| {
                        let bracket = t.child("bracket").is_some();
                        let dashes = t.child("dashes").and_then(|d| d.attribute("type"));
                        bracket || dashes == Some("stop") && node.child("sound").is_none()
                    });
                    for own in types {
                        match own.name.as_str() {
                            "bracket" => {
                                let number = own.attribute("number").unwrap_or("1").to_owned();
                                let text = rich::gather(node, fonts::Style::Italic);
                                let text: String = text.replace('\n', " ");
                                let tip = lines::tip_of(own);
                                match own.attribute("type") {
                                    Some("start") => {
                                        let line = lines::Spec::import(own, text, below);
                                        ropes.insert(number, (slot, line, tip));
                                    }
                                    Some("stop") => {
                                        let known = ropes.remove(&number).filter(|r| r.0 < slot);
                                        let Some((from, mut line, left)) = known else {
                                            continue;
                                        };
                                        line.finish = text;
                                        let anchor = MarkAnchor::TimeSpan {
                                            start: grid.anchor(from)?,
                                            end: grid.anchor(slot)?,
                                        };
                                        let kind = MarkKind::TechniqueLine;
                                        let mut mark = Mark::new(id()?, kind, anchor, work.order)?;
                                        mark.scope = line_scope;
                                        mark.parameters = line.parameters()?;
                                        mark.line = Some(LineData {
                                            left_end: left,
                                            right_end: tip,
                                            ..LineData::default()
                                        });
                                        work.marks.push(mark);
                                    }
                                    _ => {}
                                }
                            }
                            "harp-pedals" => {
                                let text = MarkParameters::Text(harp::import(own));
                                work.mark(MarkKind::HarpPedal, anchor, instrument, text)?;
                            }
                            "dynamics" => {
                                let name = own.children.first().map_or("", dynamic);
                                let name = match name {
                                    "sfpp" | "sfzp" => "sfp",
                                    n if n.len() > 3 && n.bytes().all(|b| b == b'p') => "ppp",
                                    n if n.len() > 3 && n.bytes().all(|b| b == b'f') => "fff",
                                    other => other,
                                };
                                if expression::DYNAMICS.contains(&name) {
                                    let text = MarkParameters::Text(name.into());
                                    work.mark(MarkKind::Dynamic, anchor, instrument, text)?;
                                } else {
                                    work.report.add("Dynamikzeichen");
                                }
                            }
                            "wedge" => {
                                let number = own.attribute("number").unwrap_or("1").to_owned();
                                match own.attribute("type") {
                                    Some(kind @ ("crescendo" | "diminuendo")) => {
                                        let mut wedge = Wedge::new(kind == "crescendo");
                                        spread(&mut wedge, own);
                                        wedges.insert(number, (slot, wedge));
                                    }
                                    Some("stop") => {
                                        let known = wedges.remove(&number);
                                        let Some((from, mut wedge)) = known.filter(|w| w.0 < slot)
                                        else {
                                            continue;
                                        };
                                        spread(&mut wedge, own);
                                        let anchor = MarkAnchor::TimeSpan {
                                            start: grid.anchor(from)?,
                                            end: grid.anchor(slot)?,
                                        };
                                        let text = MarkParameters::Text(wedge.text());
                                        work.mark(MarkKind::Hairpin, anchor, instrument, text)?;
                                    }
                                    _ => {}
                                }
                            }
                            "dashes" => {
                                // Der Beginn steht schon bei seinen Worten.
                                let number = own.attribute("number").unwrap_or("1");
                                let known = match own.attribute("type") {
                                    Some("stop") => wedges.remove(&format!("dashes {number}")),
                                    _ => None,
                                };
                                if let Some((from, wedge)) = known.filter(|w| w.0 < slot) {
                                    let anchor = MarkAnchor::TimeSpan {
                                        start: grid.anchor(from)?,
                                        end: grid.anchor(slot)?,
                                    };
                                    let text = MarkParameters::Text(wedge.text());
                                    work.mark(MarkKind::Hairpin, anchor, instrument, text)?;
                                }
                            }
                            "other-direction" if own.attribute("print-object") == Some("no") => {
                                let text = own.text().trim().to_owned();
                                // Verborgene Texte wirken nur auf den Klang.
                                if velin_playback::color::technique(&text).is_some() {
                                    let text = MarkParameters::Text(text);
                                    work.mark(MarkKind::Text, anchor, instrument, text)?;
                                    if let Some(mark) = work.marks.last_mut() {
                                        mark.visible = false;
                                    }
                                }
                            }
                            "words" | "symbol" => {
                                if std::mem::replace(&mut worded, true) || lined {
                                    continue;
                                }
                                let shared =
                                    tempo.is_some() || node.attribute("system") == Some("only-top");
                                let base = match shared {
                                    true => fonts::Style::Bold,
                                    _ => fonts::Style::Italic,
                                };
                                let text = rich::gather(node, base);
                                let jump = node.child("sound").is_some_and(|s| {
                                    let all = ["fine", "tocoda", "dacapo", "dalsegno"];
                                    all.iter().any(|name| s.attribute(name).is_some())
                                        || s.child("instrument-change").is_some()
                                });
                                if text.is_empty() || jump || place_of(node).is_some() {
                                    continue;
                                }
                                let mut lines = node.all("direction-type");
                                let line = lines.find_map(|t| t.child("dashes"));
                                let line = line.filter(|l| l.attribute("type") == Some("start"));
                                if let (Some(line), Some(wedge)) = (line, swell(&text)) {
                                    let number = line.attribute("number").unwrap_or("1");
                                    wedges.insert(format!("dashes {number}"), (slot, wedge));
                                    continue;
                                }
                                let (kind, scope) = match (shared, below) {
                                    (true, _) => (MarkKind::Text, MarkScope::Default),
                                    (false, true) => (MarkKind::Expression, instrument),
                                    (false, false) => (MarkKind::Text, instrument),
                                };
                                work.mark(kind, anchor, scope, MarkParameters::Text(text))?;
                            }
                            "rehearsal" => {
                                let text = MarkParameters::Text(own.text().to_owned());
                                let anchor = MarkAnchor::Position {
                                    time: grid.anchor(start)?,
                                };
                                let kind = MarkKind::RehearsalMark;
                                work.mark(kind, anchor, MarkScope::Default, text)?;
                            }
                            "metronome" | "segno" | "coda" => {}
                            "pedal" => {
                                let sort = own.attribute("type").unwrap_or("");
                                if matches!(sort, "stop" | "change" | "discontinue")
                                    && let Some((from, look)) = pedal.take().filter(|f| f.0 < slot)
                                {
                                    let anchor = MarkAnchor::TimeSpan {
                                        start: grid.anchor(from)?,
                                        end: grid.anchor(slot)?,
                                    };
                                    let look = spans::pedal(look);
                                    work.mark(MarkKind::Pedal, anchor, instrument, look)?;
                                }
                                match sort {
                                    "start" | "change" | "resume" => {
                                        pedal = Some((slot, spans::read_look(own)));
                                    }
                                    "sostenuto" => work.report.add("Sostenutopedal"),
                                    _ => {}
                                }
                            }
                            "octave-shift" => {
                                let staff = node.number::<usize>("staff").unwrap_or(1);
                                let staff = staff.clamp(1, part.staves) - 1;
                                let number = own.attribute("number").unwrap_or("1").to_owned();
                                let size = own.attribute("size").unwrap_or("8");
                                let by = if size == "15" { 2 } else { 1 };
                                match own.attribute("type") {
                                    Some("down") => {
                                        octaves.insert((staff, number), (slot, by));
                                    }
                                    Some("up") => {
                                        octaves.insert((staff, number), (slot, -by));
                                    }
                                    Some("stop") => {
                                        let known = octaves.remove(&(staff, number));
                                        let Some((from, by)) = known.filter(|o| o.0 < slot) else {
                                            continue;
                                        };
                                        let anchor = MarkAnchor::TimeSpan {
                                            start: grid.anchor(from)?,
                                            end: grid.anchor(slot)?,
                                        };
                                        let scope = MarkScope::Staff {
                                            staff_id: staves[staff],
                                        };
                                        let by = MarkParameters::Numeric(by);
                                        work.mark(MarkKind::OctaveLine, anchor, scope, by)?;
                                    }
                                    _ => {}
                                }
                            }
                            _ => work.report.add("Weitere Zeichen"),
                        }
                    }
                }
                "figured-bass" => {
                    // Folgende Spalten beginnen nach der Dauer der vorigen.
                    let ahead = measure.children[..place].iter().rev();
                    let ahead = ahead.take_while(|n| n.name == "figured-bass");
                    let ahead: usize = ahead.filter_map(|n| n.number::<usize>("duration")).sum();
                    let at = ticks(now + ahead, divisions).map(|t| t + shift);
                    let Some(at) = at.filter(|a| *a < length) else {
                        continue;
                    };
                    let mut later = measure.children[place..].iter();
                    let later = later.find(|n| n.name == "note");
                    let staff = later.and_then(|n| n.number::<usize>("staff")).unwrap_or(1);
                    if let Some(text) = figures::import_column(node) {
                        let staff_id = staves[staff.clamp(1, part.staves) - 1];
                        let anchor = MarkAnchor::Position {
                            time: grid.anchor(start + at)?,
                        };
                        let scope = MarkScope::Staff { staff_id };
                        let text = MarkParameters::Text(text);
                        work.mark(MarkKind::Figures, anchor, scope, text)?;
                    }
                }
                "harmony" if figures::import(node).is_some() => {
                    let offset = node.number::<i64>("offset").unwrap_or(0);
                    let at = usize::try_from(now as i64 + offset).unwrap_or(0);
                    let at = ticks(at, divisions).map_or(0, |t| t + shift);
                    let anchor = MarkAnchor::Position {
                        time: grid.anchor(start + at.min(length - 1))?,
                    };
                    if let Some((text, number)) = figures::import(node) {
                        let kind = match number {
                            true => MarkKind::ChordSymbol,
                            false => MarkKind::Analysis,
                        };
                        work.mark(kind, anchor, instrument, MarkParameters::Text(text))?;
                    }
                }
                "harmony" => {
                    let offset = node.number::<i64>("offset").unwrap_or(0);
                    let at = usize::try_from(now as i64 + offset).unwrap_or(0);
                    let here = ticks(at, divisions).map(|t| t + shift);
                    let slot = start + here.unwrap_or(0).min(length - 1);
                    let anchor = MarkAnchor::Position {
                        time: grid.anchor(slot)?,
                    };
                    let grip = grip::import(node).filter(|_| here.is_some());
                    if let Some(own) = &grip {
                        let own = MarkParameters::Text(own.clone());
                        work.mark(MarkKind::Fretboard, anchor, instrument, own)?;
                        if let Some(mark) = work.marks.last_mut().filter(|_| grip::veiled(node)) {
                            mark.visible = mark.kind != MarkKind::Fretboard;
                        }
                    }
                    // Ein Griffbild allein steht unter einem leeren Akkord.
                    let bare = node.child("kind");
                    let bare =
                        bare.is_some_and(|k| k.text() == "none" && k.attribute("text") == Some(""));
                    if grip.is_some() && bare {
                        continue;
                    }
                    let Some(text) = chord(node).filter(|_| here.is_some()) else {
                        work.report.add("Akkordsymbole");
                        continue;
                    };
                    let by = Concert::new(transposition(part.node, bar)).transposition();
                    let text = match by == Transposition::IDENTITY {
                        true => text,
                        false => ChordSymbol::parse(&text).moved(by)?.text(),
                    };
                    let text = MarkParameters::Text(text);
                    work.mark(MarkKind::ChordSymbol, anchor, instrument, text)?;
                }
                _ => {}
            }
        }
        for ((staff, name), left) in small {
            let voice = part.names.get(&(staff, name)).copied();
            let list = voice.and_then(|v| part.voices.get_mut(&(staff - 1, v)));
            match list {
                Some(list) => behind(list, bar, left, &mut work.report),
                None => work.report.add("Vorschlagsnoten"),
            }
        }
    }
    for ((line, _), bars) in &mut part.voices {
        let staff = score.staff_at(part.first + *line).ok_or("Zeile fehlt")?;
        for (bar, items) in bars.iter_mut().enumerate() {
            let share = grid.share(staff.id(), score.measures[bar].id());
            for item in items.iter_mut() {
                item.share = share;
                if let Some((up, down)) = item.ratio {
                    // Das Verhältnis der Datei enthält die eigene Taktart.
                    let up = usize::from(up) * share.0;
                    let down = usize::from(down) * share.1;
                    let common = (1..=up.min(down)).rev();
                    let mut common = common.filter(|n| up % n == 0 && down % n == 0);
                    let by = common.next().unwrap_or(1);
                    let own = u8::try_from(up / by).ok().zip(u8::try_from(down / by).ok());
                    item.ratio = own.filter(|r| r.0 > 1 && r.1 > 0 && r.0 != r.1);
                }
            }
            nest(items);
        }
    }
    for (own, track) in repeats.iter().enumerate() {
        for (i, &(from, bars)) in track.iter().enumerate() {
            let to = track.get(i + 1).map_or(count, |next| next.0);
            if bars == 0 {
                continue;
            }
            if !matches!(bars, 1 | 2 | 4) {
                work.report.add("Taktwiederholungen anderer Länge");
                continue;
            }
            for bar in (from..to).step_by(bars).filter(|b| b + bars <= count) {
                // Ausgeschriebene Noten sagen dasselbe und bleiben.
                let written = part.voices.iter().any(|((staff, _), list)| {
                    *staff == own
                        && list[bar..bar + bars]
                            .iter()
                            .flatten()
                            .any(|i| !i.heads.is_empty())
                });
                if written {
                    continue;
                }
                let anchor = MarkAnchor::Position {
                    time: grid.anchor(grid.bounds()[bar])?,
                };
                let scope = MarkScope::Staff {
                    staff_id: staves[own],
                };
                let bars = MarkParameters::Numeric(bars as i64);
                work.mark(MarkKind::BarRepeat, anchor, scope, bars)?;
            }
        }
    }
    let starts: Vec<_> = score
        .measures
        .iter()
        .map(velin_model::Measure::id)
        .collect();
    for (i, changes) in clefs.into_iter().enumerate() {
        let staves = document.scores[0]
            .instruments
            .iter_mut()
            .flat_map(|p| &mut p.staves);
        let staff = staves
            .into_iter()
            .nth(part.first + i)
            .ok_or("Zeile fehlt")?;
        let mut all: BTreeMap<usize, Clef> = BTreeMap::new();
        all.insert(0, staff.clef_track[0].clef);
        all.extend(changes.into_iter().filter(|c| c.0 < count));
        let mut track: Vec<ClefChange> = Vec::new();
        for (bar, clef) in all {
            if track.last().is_none_or(|last| last.clef != clef) {
                track.push(ClefChange::new(
                    id()?,
                    TimeAnchor::measure_start(starts[bar]),
                    clef,
                ));
            }
        }
        staff.clef_track = track;
        rules::adopt(staff, &rules[i])?;
    }
    Ok(())
}
/// Hängt kleine Noten an die letzte Note des Takts.
fn behind(list: &mut [Vec<Item>], bar: usize, small: Vec<Small>, report: &mut Report) {
    match list[bar].last_mut().filter(|i| !i.heads.is_empty()) {
        Some(own) => own.after.extend(small),
        None => small.iter().for_each(|_| report.add("Vorschlagsnoten")),
    }
}
/// Takte, die in allen Stimmen kürzer oder länger sind als ihre Taktart.
fn lengths(work: &mut Import, parts: &[Part<'_>], meters: &[String], from: usize) -> Result<()> {
    let mut longest = vec![0; meters.len()];
    let mut uncounted = vec![false; meters.len()];
    for part in parts {
        let mut divisions = 1;
        for (bar, measure) in measures(part).enumerate().take(meters.len()) {
            let own = measure.all("attributes");
            let own = own.filter_map(|a| a.number::<usize>("divisions"));
            divisions = own.filter(|n| *n > 0).last().unwrap_or(divisions);
            longest[bar] = longest[bar].max(extent(measure) * divided(measure) / divisions);
            uncounted[bar] |= measure.attribute("implicit") == Some("yes");
        }
    }
    for bar in from..meters.len() {
        let whole = TickGrid::ticks(meter::parse(&meters[bar])?.duration())?;
        let (own, step) = (longest[bar], TickGrid::value(TickGrid::SHORTEST, 0)?);
        if own > 0 && own != whole && own <= TickGrid::MAX_BAR && own.is_multiple_of(step) {
            let text = format!("{own}/{}", TickGrid::WHOLE);
            work.ask(json!({"op":"lasting","bar":bar,"text":text}))?;
        }
        if uncounted[bar] {
            work.ask(json!({"op":"count","bar":bar,"counted":false}))?;
        }
    }
    Ok(())
}
/// Eigene Teilung eines Takts, ohne Angabe 1.
fn divided(measure: &Node) -> usize {
    let own = measure
        .all("attributes")
        .find_map(|a| a.number::<usize>("divisions"));
    own.filter(|n| *n > 0).unwrap_or(1)
}
/// Belegte Länge eines Takts in Schritten.
fn extent(measure: &Node) -> usize {
    let divisions = divided(measure);
    let (mut now, mut most) = (0_usize, 0);
    for node in &measure.children {
        let duration = node.number::<usize>("duration").unwrap_or(0);
        match node.name.as_str() {
            "backup" => now = now.saturating_sub(duration),
            "forward" => now += duration,
            "note" if node.child("chord").is_none() && node.child("grace").is_none() => {
                now += duration;
            }
            _ => {}
        }
        most = most.max(now);
    }
    most * QUARTER / divisions
}
/// Ob eine Anweisung „a tempo“ heißt, gleich in welcher Schrift.
pub(super) fn returns(direction: &Node) -> bool {
    let words = direction.all("direction-type").flat_map(|t| t.all("words"));
    let text: String = words.map(Node::text).collect();
    let text = text.trim().trim_end_matches('.');
    text.eq_ignore_ascii_case("a tempo")
}
fn tempo(direction: &Node) -> Option<i64> {
    let sound = direction.child("sound").and_then(|s| s.attribute("tempo"));
    let quarters = match sound.and_then(|t| t.parse::<f64>().ok()) {
        Some(tempo) => tempo,
        None => {
            let own = direction
                .all("direction-type")
                .find_map(|t| t.child("metronome"))?;
            let unit = match own.value("beat-unit")? {
                "whole" => 4.,
                "half" => 2.,
                "quarter" => 1.,
                "eighth" => 0.5,
                _ => return None,
            };
            let dot = if own.child("beat-unit-dot").is_some() {
                1.5
            } else {
                1.
            };
            own.number::<f64>("per-minute")? * unit * dot
        }
    };
    let quarters = quarters.round() as i64;
    (1..=1000).contains(&quarters).then_some(quarters)
}
/// Bogenende ohne Gegenstück: Name, Zeit, Note, am Anfang Bereich und Seite.
type Loose<'a> = (
    &'a str,
    usize,
    ObjectId,
    Option<(MarkScope, MarkParameters)>,
);
/// Gewählte Seite eines Haltebogens, der an dieser Note beginnt.
fn bend(node: &Node) -> Option<bool> {
    let mut all = node.all("notations").flat_map(|n| n.all("tied"));
    let own = all.find(|t| t.attribute("type") == Some("start"))?;
    signs::side_in(own)
}
fn item(node: &Node, start: usize, ticks: usize) -> Item {
    let ratio = node.child("time-modification");
    let ratio = ratio.and_then(|r| {
        let actual = r.number::<u8>("actual-notes")?;
        Some((actual, r.number::<u8>("normal-notes")?))
    });
    let ratio = ratio.filter(|r| r.0 > 1 && r.1 > 0 && r.0 != r.1);
    let pair = node.all("notations").find_map(|n| {
        let sign = n.all("ornaments").find_map(|o| o.child("tremolo"))?;
        let starts = match sign.attribute("type")? {
            "start" => true,
            "stop" => false,
            _ => return None,
        };
        Some((sign.text().trim().parse().ok()?, starts))
    });
    let pair = pair.filter(|p| (1..=4).contains(&p.0));
    // Ein Wechseltremolo schreibt die doppelte Dauer, keine Teilung.
    let ratio = ratio.filter(|r| pair.is_none() || *r != (2, 1));
    let mut item = Item {
        pair,
        start,
        ticks,
        ratio,
        look: strokes::read_own(node),
        extras: near::read_note(node).0,
        beams: ["1", "2"].map(|level| {
            let number = |b: &&Node| b.attribute("number").unwrap_or("1") == level;
            let own = node.all("beam").find(number);
            own.map(|b| b.text().trim().to_owned())
        }),
        ..Item::default()
    };
    for notations in node.all("notations") {
        for slur in notations.all("slur") {
            let number = slur.attribute("number").unwrap_or("1").to_owned();
            match slur.attribute("type") {
                Some("start") => item.slurs.push((number, true, signs::side_in(slur))),
                Some("stop") => item.slurs.insert(0, (number, false, None)),
                _ => {}
            }
        }
        for group in notations.all("tuplet") {
            let level = group.attribute("number").unwrap_or("1");
            if level != "1" {
                let count = |name: &str| {
                    let own = group.child(name)?;
                    own.number::<u8>("tuplet-number")
                };
                let shape = count("tuplet-actual").zip(count("tuplet-normal"));
                item.levels
                    .push((group.attribute("type") == Some("start"), shape));
                continue;
            }
            if group.attribute("type") == Some("stop") {
                item.closes = true;
                continue;
            }
            item.opens = true;
            item.bare = group.attribute("bracket") == Some("no");
            item.side = group.attribute("placement").map(|p| p == "above");
            item.number = match group.attribute("show-number") {
                Some("both") => Some(TupletNumberFormat::Ratio),
                Some("none") => Some(TupletNumberFormat::None),
                _ => None,
            };
        }
        item.fermata |= notations.child("fermata").is_some();
        if let Some(roll) = notations.child("arpeggiate") {
            item.roll = Some(match roll.attribute("direction") {
                Some("up") => "up",
                Some("down") => "down",
                _ => "",
            });
        }
        for (group, element, name) in SIGNS {
            // Die Art eines Flageoletts steht am Kopf.
            let plain = |n: &Node| n.child("natural").or(n.child("artificial")).is_none();
            if notations
                .all(group)
                .any(|g| sign_in(g, element).is_some_and(plain))
            {
                // Nur MuseScore nennt die Länge einer Atempause.
                let mut all = notations.all(group).filter_map(|g| sign_in(g, element));
                let pause = all.find_map(|s| s.attribute("pause")?.parse::<f64>().ok());
                item.signs.push(match pause {
                    Some(own) => format!("{name} {}", own.clamp(0., 10.)),
                    None => name.into(),
                });
            }
        }
        let mut ties = notations.all("tied");
        if ties.any(|t| t.attribute("type") == Some("let-ring")) {
            item.signs.push("laissez-vibrer".into());
        }
        let near = notations
            .all("ornaments")
            .find_map(|o| o.child("accidental-mark"));
        if let Some(near) = near {
            let text = near.text();
            let known = ACCIDENTALS.iter().find(|a| a.0 == text.trim());
            item.near = known.map(|a| a.1);
        }
        let strokes = notations
            .all("ornaments")
            .find_map(|o| o.number::<u8>("tremolo"));
        if let Some(strokes @ 1..=4) = strokes.filter(|_| pair.is_none()) {
            item.signs.push(format!("tremolo {strokes}"));
        }
        let mut rolls = notations.all("ornaments").flat_map(|o| o.all("tremolo"));
        if rolls.any(|t| t.attribute("type") == Some("unmeasured")) {
            item.signs.push("wirbel".into());
        }
    }
    for lyric in node.all("lyric") {
        let verse = lyric
            .attribute("number")
            .and_then(|n| n.parse().ok())
            .unwrap_or(1);
        let text: Vec<_> = lyric.all("text").map(Node::text).collect();
        if !text.is_empty() {
            item.lyrics.push(Syllable {
                verse,
                text: text.join("\u{a0}"),
                hyphen: matches!(lyric.value("syllabic"), Some("begin" | "middle")),
                extend: lyric.child("extend").is_some(),
            });
        }
    }
    item
}

/// Weite und Kreis stehen je nach Richtung am Anfang oder am Ende.
fn spread(wedge: &mut Wedge, node: &Node) {
    let mut own = *wedge;
    let wide = node.attribute("spread").and_then(|s| s.parse::<f64>().ok());
    if let Some(wide) = wide.filter(|w| *w > 0.) {
        own.open = wide.round().clamp(4., 40.) as u8;
    }
    own.niente |= node.attribute("niente") == Some("yes");
    *wedge = own;
}
/// „cresc.“ oder „dim.“ als Anfang einer Linie.
/// Nummer einer gestrichelten Linie, die hier beginnt oder endet.
fn dashes(direction: &Node, kind: &str) -> Option<String> {
    let mut all = direction.all("direction-type");
    let own = all.find_map(|t| t.child("dashes"))?;
    let number = own.attribute("number").unwrap_or("1").to_owned();
    (own.attribute("type") == Some(kind)).then_some(number)
}
/// Worte eines Tempoverlaufs, der mit einer solchen Linie beginnt.
fn eased(direction: &Node) -> Option<(String, velin_playback::tempo::Gradual)> {
    let number = dashes(direction, "start")?;
    let all = direction.all("direction-type").flat_map(|t| &t.children);
    let mut words = String::new();
    for own in all {
        match own.name.as_str() {
            "words" => words += own.text(),
            "dashes" => {}
            _ => return None,
        }
    }
    let mut own = velin_playback::tempo::gradual(&words)?;
    (own.goal, own.share) = (None, None);
    Some((number, own))
}
fn swell(text: &str) -> Option<Wedge> {
    let text = text.trim().to_lowercase();
    let up = text.starts_with("cresc");
    if !up && !["dim", "decresc"].iter().any(|t| text.starts_with(t)) {
        return None;
    }
    let mut own = Wedge::new(up);
    (own.words, own.niente) = (true, text.contains("niente"));
    Some(own)
}
/// Vorzeichen im Wortlaut von MusicXML.
const ACCIDENTALS: [(&str, i64); 6] = [
    ("flat-flat", -2),
    ("flat", -1),
    ("natural", 0),
    ("sharp", 1),
    ("double-sharp", 2),
    ("sharp-sharp", 2),
];

/// Schreibt die gelesenen Noten ins Dokument und verbindet sie.
fn fill(work: &mut Import, document: &mut Document, part: &Part<'_>) -> Result<()> {
    let score = document.scores[0].clone();
    let later = super::form::later(&score, &TickGrid::new(&score)?);
    let grid = TickGrid::new(&score)?;
    // Dateien ohne jeden Balken überlassen ihn dem Programm.
    let beamed = part.voices.values().flatten().flatten();
    let beamed = beamed.into_iter().any(|i| i.beams[0].is_some());
    // Bogenenden ohne Gegenstück in ihrer Stimme: Name, Zeit, Note, Anfang.
    let mut loose: Vec<Loose<'_>> = Vec::new();
    for (&(line, voice), bars) in &part.voices {
        let mut wishes = Vec::new();
        let staff = score.staff_at(part.first + line).ok_or("Zeile fehlt")?.id();
        let number = VoiceNumber::new(u8::try_from(voice + 1)?)?;
        let scope = MarkScope::Staff { staff_id: staff };
        // Offene Haltebögen: Ende, Tonhöhe und Kopf.
        let mut open: Vec<(usize, WrittenPitch, ObjectId, MarkParameters)> = Vec::new();
        let mut slurs: HashMap<&str, (ObjectId, usize, MarkParameters)> = HashMap::new();
        let mut glides: HashMap<(&str, &str), ObjectId> = HashMap::new();
        let mut pair: Option<ObjectId> = None;
        for (bar, items) in bars.iter().enumerate() {
            let begin = grid.bounds()[bar];
            let by = score.transposition_at(part.first, bar);
            let measure = score.measures[bar].id();
            let mut events = Vec::new();
            let mut cursor = 0;
            let mut index = 0;
            while index < items.len() {
                let size = if items[index].ratio.is_some() {
                    group(&items[index..])
                } else {
                    Some(1)
                };
                let Some(size) = size else {
                    work.report.add("Unvollständige Teilungen");
                    index += 1;
                    continue;
                };
                let own = &items[index..index + size];
                index += size;
                if own[0].start < cursor {
                    work.report.add("Überlappende Töne einer Stimme");
                    continue;
                }
                cursor = own[size - 1].start + own[size - 1].ticks;
                let mut tuplet = None;
                let ratio = own[0].ratio.unwrap_or((1, 1));
                if own[0].ratio.is_some() {
                    let total = own[0].written(cursor - own[0].start);
                    let (unit, _) = value(total / usize::from(ratio.1)).ok_or("Teilung")?;
                    let mut new = Tuplet::new(
                        id()?,
                        staff,
                        number,
                        grid.anchor(begin + own[0].start)?,
                        grid.anchor(begin + cursor)?,
                        TupletRatio::new(ratio.1, ratio.0)?,
                        NoteValue::new(unit)?,
                    );
                    new.number_format = own[0].number.unwrap_or(new.number_format);
                    new.above = own[0].side;
                    if own[0].bare {
                        new.bracket = TupletBracket::Hide;
                    }
                    tuplet = Some(new.id());
                    document.scores[0].tuplets.push(new);
                }
                let mut inner: Option<(ObjectId, (u8, u8))> = None;
                for (i, item) in own.iter().enumerate() {
                    match item.nest {
                        Some((shape, true)) => {
                            let more = own[i + 1..].iter();
                            let more = more.take_while(|n| n.nest == Some((shape, false)));
                            let last = &own[i + more.count()];
                            let total = last.start + last.ticks - item.start;
                            let unit = whole(item.written(total), ratio) / usize::from(shape.1);
                            let (unit, _) = value(unit).ok_or("Teilung")?;
                            let mut new = Tuplet::new(
                                id()?,
                                staff,
                                number,
                                grid.anchor(begin + item.start)?,
                                grid.anchor(begin + item.start + total)?,
                                TupletRatio::new(shape.1, shape.0)?,
                                NoteValue::new(unit)?,
                            );
                            new.parent = tuplet;
                            inner = Some((new.id(), shape));
                            document.scores[0].tuplets.push(new);
                        }
                        Some(_) => {}
                        None => inner = None,
                    }
                    if item.heads.is_empty() && tuplet.is_none() {
                        if item.fermata && items.len() == 1 {
                            let anchor = MarkAnchor::Position {
                                time: grid.anchor(begin)?,
                            };
                            let hold = MarkParameters::Numeric(150);
                            work.mark(MarkKind::Fermata, anchor, scope, hold)?;
                        }
                        continue;
                    }
                    let values = match tuplet {
                        Some(_) => {
                            let own = whole(item.written(item.ticks), ratio);
                            let own = inner.map_or(own, |i| whole(own, i.1));
                            value(own).map(|v| vec![(v.0, v.1, item.ticks)])
                        }
                        None => match value(item.written(item.ticks)) {
                            Some(own) => Some(vec![(own.0, own.1, item.ticks)]),
                            None => split(item.written(item.ticks)).map(|list| {
                                let own = list.into_iter();
                                let own =
                                    own.map(|v| (v.0, v.1, v.2 * item.share.0 / item.share.1));
                                own.collect()
                            }),
                        },
                    };
                    let Some(values) = values else {
                        work.report.add("Töne in nicht unterstützten Teilungen");
                        continue;
                    };
                    let mut at = item.start;
                    let pieces = values.len();
                    for (k, (base, dotted, ticks)) in values.into_iter().enumerate() {
                        let event = id()?;
                        let mut heads: Vec<NoteHead> = Vec::new();
                        let slot = begin + at;
                        for head in &item.heads {
                            let pitch = head.tone.pitch;
                            let new = head.tone.head(event, by, work.order)?;
                            // Gleiche Töne bleiben, je Schlag steht nur einer.
                            let same = heads.iter().filter(|h| h.written == pitch);
                            if let Some(old) = same.clone().next()
                                && (new.percussion_id.is_some() || same.count() >= notes::EQUAL)
                            {
                                if old.percussion_id != new.percussion_id {
                                    work.report.add("Zwei Schläge auf demselben Platz");
                                }
                                continue;
                            }
                            let own = new.id();
                            heads.push(new);
                            if let Some(i) = open.iter().position(|o| (o.0, o.1) == (slot, pitch)) {
                                let (_, _, first, side) = open.remove(i);
                                let anchor = MarkAnchor::TwoHeads { first, second: own };
                                work.mark(MarkKind::Tie, anchor, MarkScope::Default, side)?;
                            } else if head.stops && k == 0 && later.contains(&bar) {
                                let anchor = MarkAnchor::Head { head_id: own };
                                let none = MarkParameters::None;
                                work.mark(MarkKind::TieIn, anchor, MarkScope::Default, none)?;
                            }
                            for (kind, value) in head.near.iter().filter(|_| k == 0) {
                                let anchor = MarkAnchor::Head { head_id: own };
                                work.mark(*kind, anchor, scope, value.clone())?;
                            }
                            for (name, number, starts) in &head.glides {
                                let key = (*name, number.as_str());
                                if *starts && k + 1 == pieces {
                                    glides.insert(key, own);
                                } else if !*starts
                                    && k == 0
                                    && let Some(first) = glides.remove(&key)
                                {
                                    let anchor = MarkAnchor::TwoHeads { first, second: own };
                                    let (kind, name) = match *name {
                                        "hammer" => (MarkKind::HammerOn, MarkParameters::None),
                                        name => {
                                            (MarkKind::Glissando, MarkParameters::Text(name.into()))
                                        }
                                    };
                                    work.mark(kind, anchor, scope, name)?;
                                }
                            }
                            if head.tied || k + 1 < pieces {
                                let side = head.bend.map_or(MarkParameters::None, signs::sided);
                                open.push((slot + ticks, pitch, own, side));
                            }
                        }
                        let groups = [
                            (GracePlacement::Before, &item.before, k == 0),
                            (GracePlacement::After, &item.after, k + 1 == pieces),
                        ];
                        let mut grace = Vec::new();
                        for (placement, list, _) in groups.iter().filter(|g| g.2) {
                            if !list.is_empty() && !heads.is_empty() {
                                grace.push(small_group(*placement, list, by, work.order)?);
                            }
                        }
                        let kind = if heads.is_empty() {
                            EventKind::Rest(Rest {
                                kind: RestKind::Normal,
                            })
                        } else {
                            EventKind::Chord { heads }
                        };
                        let mut new = Event::new(EventSpec {
                            id: event,
                            staff_id: staff,
                            measure_id: measure,
                            offset: Rational64::new(i64::try_from(at)?, TickGrid::WHOLE as i64)?,
                            voice: number,
                            base_value: NoteValue::new(base)?,
                            dots: Dots::new(dotted)?,
                            kind,
                            creation_order: work.order,
                        })?;
                        new.tuplet_ids.extend(tuplet);
                        new.tuplet_ids.extend(inner.map(|i| i.0));
                        new.grace = grace;
                        new.look = item.look;
                        look::settle(&mut new);
                        if new.look.slash != velin_model::SlashLook::None {
                            // Den Akkord spielt sein Symbol.
                            new.playback = PlaybackMode::Off;
                        }
                        if !new.look.hidden
                            && base < -2
                            && matches!(new.kind, EventKind::Chord { .. })
                        {
                            let goes = |level: usize| match item.beams[level].as_deref() {
                                Some("continue" | "end") => k == 0,
                                _ => false,
                            };
                            wishes.push(beams::Wish {
                                event,
                                joined: goes(0),
                                inner: !goes(1) && item.beams[1].is_some(),
                            });
                        }
                        events.push(new);
                        if k == 0 {
                            if let Some(way) = item.roll {
                                let anchor = MarkAnchor::EventRange {
                                    first: event,
                                    last: event,
                                };
                                let way = MarkParameters::Text(way.into());
                                work.mark(MarkKind::Arpeggio, anchor, scope, way)?;
                            }
                            match item.pair {
                                Some((_, true)) => pair = Some(event),
                                Some((strokes, false)) => {
                                    if let Some(first) = pair.take() {
                                        let anchor = MarkAnchor::EventRange { first, last: event };
                                        let strokes = MarkParameters::Numeric(strokes);
                                        work.mark(
                                            MarkKind::TwoNoteTremolo,
                                            anchor,
                                            scope,
                                            strokes,
                                        )?;
                                    }
                                }
                                None => pair = None,
                            }
                            signs(work, item, event, scope, grid.anchor(slot)?)?;
                            for (name, starts, side) in &item.slurs {
                                if *starts {
                                    let side = side.map_or(MarkParameters::None, signs::sided);
                                    let old = slurs.insert(name, (event, slot, side));
                                    let old =
                                        old.map(|(e, at, s)| (&**name, at, e, Some((scope, s))));
                                    loose.extend(old);
                                    continue;
                                }
                                let Some((first, _, side)) = slurs.remove(name.as_str()) else {
                                    loose.push((name, slot, event, None));
                                    continue;
                                };
                                if first != event {
                                    let anchor = MarkAnchor::EventRange { first, last: event };
                                    work.mark(MarkKind::Slur, anchor, scope, side)?;
                                }
                            }
                        }
                        at += ticks;
                    }
                }
            }
            let staves = document.scores[0]
                .instruments
                .iter_mut()
                .flat_map(|p| &mut p.staves);
            let own = staves
                .into_iter()
                .find(|s| s.id() == staff)
                .ok_or("Zeile fehlt")?;
            own.measures[bar].voices.voices[voice] = events;
        }
        if beamed {
            let lane = Lane {
                staff: part.first + line,
                voice,
            };
            beams::adopt(&mut document.scores[0], lane, &wishes)?;
        }
        let rest = slurs.into_iter();
        loose.extend(rest.map(|(name, (event, at, side))| (name, at, event, Some((scope, side)))));
    }
    // Was übrig bleibt, reicht in eine andere Zeile oder Stimme.
    loose.sort_by_key(|l| (l.1, l.3.is_some()));
    let (starts, mut stops): (Vec<_>, Vec<_>) = loose.into_iter().partition(|l| l.3.is_some());
    for (name, at, first, scope) in starts {
        let own = stops.iter().position(|s| s.0 == name && s.1 > at);
        if let (Some(own), Some((scope, side))) = (own, scope) {
            let last = stops.remove(own).2;
            let anchor = MarkAnchor::EventRange { first, last };
            work.mark(MarkKind::Slur, anchor, scope, side)?;
        } else {
            work.report.add("Bögen ohne Ende");
        }
    }
    if !stops.is_empty() {
        work.report.add("Bögen ohne Anfang");
    }
    Ok(())
}
/// Eine kleine Note der Datei.
#[derive(Clone, Debug, Default)]
struct Small {
    tones: Vec<Tone>,
    base: i8,
    dotted: u8,
    slash: bool,
    /// Ausdrücklich hinter der vorigen Note.
    after: bool,
}
impl Small {
    fn new(node: &Node, tone: Tone) -> Self {
        let own = node.child("grace");
        let kind = |k: &str| (0..=6).find(|b| kind_of(-b) == k);
        Self {
            tones: vec![tone],
            base: node.value("type").and_then(kind).map_or(-3, |b: i8| -b),
            dotted: node.all("dot").count().min(2) as u8,
            slash: own.is_some_and(|g| g.attribute("slash") == Some("yes")),
            after: own.is_some_and(|g| g.attribute("steal-time-previous").is_some()),
        }
    }
}
fn small_group(
    placement: GracePlacement,
    list: &[Small],
    by: Transposition,
    order: u64,
) -> Result<GraceGroup> {
    let mut group = GraceGroup::new(id()?, placement);
    group.slashed = list[0].slash;
    for small in list {
        let own = id()?;
        let heads = small.tones.iter().map(|tone| tone.head(own, by, order));
        let heads = heads.collect::<Result<Vec<_>>>()?;
        let dots = Dots::new(small.dotted)?;
        let value = NoteValue::new(small.base)?;
        group
            .notes
            .push(GraceNote::new(own, value, dots, heads, order)?);
    }
    Ok(group)
}
/// Schreibt eine Gruppe kleiner Noten ohne eigene Dauer.
fn write_small(
    out: &mut Out,
    index: &Index<'_>,
    event: &Event,
    placement: GracePlacement,
    place: Place,
) -> Result<()> {
    let group = event.grace.iter().find(|g| g.placement == placement);
    let sign = match (placement, group.is_some_and(|g| g.slashed)) {
        (GracePlacement::After, _) => "<grace steal-time-previous=\"25\"/>",
        (_, true) => "<grace slash=\"yes\"/>",
        _ => "<grace/>",
    };
    for note in group.into_iter().flat_map(|g| &g.notes) {
        for (k, head) in note.heads.iter().enumerate() {
            out.within("note", |out| {
                out.line(sign);
                if k > 0 {
                    out.line("<chord/>");
                }
                let stroke = index.stroke(head);
                match stroke {
                    Some((part, _, own)) => {
                        strokes::write_place(out, own.position - index.shifts[part])?;
                    }
                    None => write_pitch(out, head.written)?,
                }
                if let Some((part, kit, own)) = stroke {
                    strokes::write_link(out, part, own, kit);
                }
                let value = (note.base_value.exponent(), note.dots.count());
                close(out, place, Some(value));
                strokes::write_sign(out, head);
                let plain = EventLook::default();
                strokes::write_look(out, stroke.map(|s| s.2), plain, head.look, false);
                if place.2 {
                    out.leaf("staff", place.0 + 1);
                }
                Ok(())
            })?;
        }
    }
    Ok(())
}
fn write_pitch(out: &mut Out, pitch: WrittenPitch) -> Result<()> {
    out.within("pitch", |out| {
        let step = ["C", "D", "E", "F", "G", "A", "B"][pitch.step() as usize];
        out.leaf("step", step);
        if pitch.alteration() != Rational64::ZERO {
            out.leaf("alter", pitch.alteration().numerator());
        }
        out.leaf("octave", pitch.octave());
        Ok(())
    })
}
/// Geschriebene Länge eines Werts in einer Teilung.
fn whole(ticks: usize, (actual, normal): (u8, u8)) -> usize {
    let scaled = ticks * usize::from(actual);
    let normal = usize::from(normal);
    // Ein krummer Wert passt zu keinem Notenwert.
    if scaled.is_multiple_of(normal) {
        scaled / normal
    } else {
        0
    }
}
impl Item {
    /// Geschriebene Länge zu einer klingenden dieser Zeile.
    fn written(&self, ticks: usize) -> usize {
        let (over, under) = self.share;
        (ticks * under).checked_div(over).unwrap_or(ticks)
    }
}
/// Trennt das Verhältnis innerer Teilungen von dem der äußeren.
fn nest(items: &mut [Item]) {
    let mut open: Option<(u8, u8)> = None;
    for item in items {
        let start = item.levels.iter().find(|l| l.0).and_then(|l| l.1);
        let opens = start.is_some();
        open = start.or(open);
        if let (Some(inner), Some(all)) = (open, item.ratio) {
            let (up, down) = (all.0 / inner.0.max(1), all.1 / inner.1.max(1));
            if (up * inner.0, down * inner.1) == all && up > 1 {
                item.ratio = Some((up, down));
                item.nest = Some((inner, opens));
            }
        }
        if item.levels.iter().any(|l| !l.0) {
            open = None;
        }
    }
}
/// Länge einer vollständigen Teilung am Anfang der Liste.
fn group(items: &[Item]) -> Option<usize> {
    let ratio = items[0].ratio?;
    let mut end = items[0].start;
    let mut shortest = usize::MAX;
    let (mut found, mut loose) = (None, None);
    for (i, item) in items.iter().enumerate() {
        let next = item.opens && loose.is_some();
        if item.ratio != Some(ratio) || item.start != end || next {
            break;
        }
        end += item.ticks;
        // Innere Werte sagen nichts über die Einheit der äußeren Gruppe.
        if item.nest.is_none() {
            shortest = shortest.min(whole(item.written(item.ticks), ratio));
        }
        let total = items[0].written(end - items[0].start);
        let unit = total / usize::from(ratio.1);
        if total.is_multiple_of(ratio.1.into()) && value(unit).is_some_and(|v| v.1 == 0) {
            if item.closes {
                return Some(i + 1);
            }
            loose = loose.or(Some(i + 1));
            // Ohne Zeichen gilt die erste Gruppe aus ganzen Einheiten.
            if unit >= shortest {
                found = found.or(Some(i + 1));
            }
        }
    }
    found.or(loose)
}
fn signs(
    work: &mut Import,
    item: &Item,
    event_id: ObjectId,
    scope: MarkScope,
    time: TimeAnchor,
) -> Result<()> {
    let anchor = MarkAnchor::Event { event_id };
    if item.fermata {
        let anchor = MarkAnchor::Position { time };
        work.mark(
            MarkKind::Fermata,
            anchor,
            scope,
            MarkParameters::Numeric(150),
        )?;
    }
    let top = item.heads.iter().map(|h| h.tone.pitch);
    let top = top.max_by_key(|p| written_height(*p));
    for name in &item.signs {
        // Aus dem Vorzeichen der Nebennote wird ihr Abstand.
        let by = item.near.zip(top).and_then(|(sign, pitch)| {
            let alter = pitch.alteration().numerator();
            signs::distance(name, written_height(pitch).into(), alter, sign)
        });
        let name = &by.map_or_else(|| name.clone(), |by| format!("{name} {by}"));
        let Some((kind, parameters)) = signs::sign(name)? else {
            continue;
        };
        let mut mark = Mark::new(id()?, kind, anchor, work.order)?;
        mark.scope = scope;
        mark.parameters = parameters;
        let mut own = work.marks.iter().filter(|m| m.anchor == anchor);
        if own.all(|m| m.kind == MarkKind::Lyric || signs::combine(m, &mark)) {
            work.marks.push(mark);
        } else {
            work.report.add("Zeichen, die sich widersprechen");
        }
    }
    for (kind, value) in &item.extras {
        work.mark(*kind, anchor, scope, value.clone())?;
    }
    for syllable in &item.lyrics {
        let lyric = MarkParameters::Lyric(syllable.clone());
        work.mark(MarkKind::Lyric, anchor, scope, lyric)?;
    }
    Ok(())
}

/// Untertitel, Textdichter, Rechte und eigene Felder einer Datei.
fn details(root: &Node, metadata: &mut velin_model::Metadata) {
    let clean = |text: &str, most: usize| -> String {
        let line = text.replace(char::is_control, " ");
        line.trim().chars().take(most).collect()
    };
    if let Some(own) = root.child("identification") {
        let poet = own.all("creator").find(|c| {
            let kind = c.attribute("type");
            kind.is_some_and(|t| t == "lyricist" || t == "poet")
        });
        metadata.lyricist = poet.map(|p| clean(p.text(), 128)).unwrap_or_default();
        let rights: Vec<_> = own.all("rights").map(|r| r.text()).collect();
        metadata.rights = clean(&rights.join(" "), 256);
        let fields = own.child("miscellaneous");
        for field in fields.iter().flat_map(|m| m.all("miscellaneous-field")) {
            let name = clean(field.attribute("name").unwrap_or(""), 256);
            let known = metadata.fields.iter().any(|f| f.name == name);
            if !name.is_empty() && !known && metadata.fields.len() < 64 {
                let value = clean(field.text(), 256);
                metadata
                    .fields
                    .push(velin_model::MetadataField { name, value });
            }
        }
    }
    let credit = root
        .all("credit")
        .find(|c| c.value("credit-type") == Some("subtitle"));
    let subtitle = credit
        .and_then(|c| c.value("credit-words"))
        .map(|t| clean(t, 256));
    metadata.subtitle = subtitle.filter(|s| !s.is_empty());
}
/// Schreibt Elemente mit Einrückung.
pub(super) struct Out(String, usize);
impl Out {
    pub(super) fn new() -> Self {
        Self(String::new(), 0)
    }
    pub(super) fn text(self) -> String {
        self.0
    }
    pub(super) fn line(&mut self, text: &str) {
        for _ in 0..self.1 {
            self.0.push(' ');
        }
        self.0.push_str(text);
        self.0.push('\n');
    }
    /// Beginnt ein Element, das `shut` beendet.
    pub(super) fn open(&mut self, tag: &str) {
        self.line(&format!("<{tag}>"));
        self.1 += 1;
    }
    pub(super) fn shut(&mut self, name: &str) {
        self.1 -= 1;
        self.line(&format!("</{name}>"));
    }
    pub(super) fn leaf(&mut self, name: &str, value: impl std::fmt::Display) {
        let end = name.split(' ').next().unwrap_or(name);
        self.line(&format!("<{name}>{}</{end}>", escape(&value.to_string())));
    }
    pub(super) fn within(
        &mut self,
        tag: &str,
        body: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<()> {
        self.open(tag);
        body(self)?;
        self.shut(tag.split(' ').next().unwrap_or(tag));
        Ok(())
    }
}
/// Glissandi und Portamenti eines Kopfs, Enden zuerst.
fn glides(node: &Node) -> Vec<(&'static str, String, bool)> {
    let mut all = Vec::new();
    for notations in node.all("notations") {
        let technical = notations.all("technical").flat_map(|t| &t.children);
        let hammer = ["hammer-on", "pull-off"];
        let hammers = technical.filter(|n| hammer.contains(&n.name.as_str()));
        let hammers = hammers.map(|n| ("hammer", n));
        let glides = [("glissando", "glissando"), ("slide", "portamento")];
        let glides = glides
            .into_iter()
            .flat_map(|(tag, name)| notations.all(tag).map(move |n| (name, n)));
        for (name, own) in glides.chain(hammers) {
            {
                let number = own.attribute("number").unwrap_or("1").to_owned();
                match own.attribute("type") {
                    Some("start") => all.push((name, number, true)),
                    Some("stop") => all.insert(0, (name, number, false)),
                    _ => {}
                }
            }
        }
    }
    all
}
/// Bezeichnung eines Werts in MusicXML.
fn kind_of(base: i8) -> &'static str {
    [
        "long", "breve", "whole", "half", "quarter", "eighth", "16th", "32nd", "64th",
    ][usize::try_from(2 - base).unwrap_or(0).min(8)]
}
/// Alle Zeichen, nach Ereignis und Kopf geordnet.
struct Index<'a> {
    events: HashMap<ObjectId, Vec<&'a Mark>>,
    slurs: HashMap<ObjectId, Vec<(usize, bool, Option<bool>)>>,
    ties: notes::Ties,
    /// Arpeggien, Übergänge und Wechseltremoli je Einsatz oder Kopf.
    links: HashMap<ObjectId, Vec<(&'static str, String)>>,
    /// Instrument, Set und Schlag je Kennung.
    strokes: HashMap<ObjectId, (usize, &'a Kit, &'a Stroke)>,
    beams: beams::States,
    /// Abstand der Schlagplätze je Instrument, siehe `strokes::shift`.
    shifts: Vec<i8>,
    repeats: Vec<repeats::Sign>,
    /// Köpfe mit einem Bogen aus dem Stammteil.
    entering: std::collections::HashSet<ObjectId>,
    /// Umbrüche vor Takten.
    breaks: HashMap<usize, ViewBreakKind>,
}
impl<'a> Index<'a> {
    fn stroke(&self, head: &NoteHead) -> Option<(usize, &'a Kit, &'a Stroke)> {
        self.strokes.get(&head.percussion_id?).copied()
    }
}
/// Ganze Partitur als MusicXML 4.0.
pub(super) fn export(document: &Document) -> Result<String> {
    // Gekoppelte Zeilen zeigen nur, was in ihrer Quelle steht.
    let plain = fret::uncoupled(document);
    let document = plain.as_ref().unwrap_or(document);
    let score = document.scores.first().ok_or("Die Partitur fehlt.")?;
    let grid = TickGrid::new(score)?;
    let mut index = Index {
        events: HashMap::new(),
        slurs: HashMap::new(),
        ties: notes::Ties::new(score),
        links: links::written(score)?,
        strokes: HashMap::new(),
        beams: beams::States::new(),
        shifts: score
            .instruments
            .iter()
            .map(|p| strokes::shift(p.staves.first().map_or(5, |s| s.type_at(0).line_count())))
            .collect(),
        repeats: repeats::active(score)?,
        entering: velin_playback::entering(score),
        breaks: place::wishes(document),
    };
    near::written(score, &mut index.links);
    for (i, part) in score.instruments.iter().enumerate() {
        if let Some(kit) = &part.kit {
            let all = kit.strokes.iter().map(|s| (s.id(), (i, kit, s)));
            index.strokes.extend(all);
        }
    }
    for staff in 0..score.staves().count() {
        for voice in 0..Lane::VOICES {
            let own = beams::states(score, &grid, Lane { staff, voice })?;
            index.beams.extend(own);
        }
    }
    let mut slurs = 0;
    for mark in &score.marks {
        match mark.anchor {
            MarkAnchor::Event { event_id } => index.events.entry(event_id).or_default().push(mark),
            MarkAnchor::EventRange { first, last } if mark.kind == MarkKind::Slur => {
                // Bögen dürfen sich überschneiden, darum eine eigene Nummer.
                let number = 1 + slurs % 16;
                slurs += 1;
                let side = signs::side_of(mark);
                let own = index.slurs.entry(first).or_default();
                own.push((number, true, side));
                index
                    .slurs
                    .entry(last)
                    .or_default()
                    .insert(0, (number, false, None));
            }
            _ => {}
        }
    }
    let mut out = Out::new();
    out.line("<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
    out.line(
        "<!DOCTYPE score-partwise PUBLIC \"-//Recordare//DTD MusicXML 4.0 Partwise//EN\" \
         \"http://www.musicxml.org/dtds/partwise.dtd\">",
    );
    out.within("score-partwise version=\"4.0\"", |out| {
        out.within("work", |out| {
            out.leaf("work-title", &document.metadata.title);
            Ok(())
        })?;
        out.within("identification", |out| {
            if !document.metadata.author.is_empty() {
                let name = escape(&document.metadata.author);
                out.line(&format!("<creator type=\"composer\">{name}</creator>"));
            }
            let about = &document.metadata;
            if !about.lyricist.is_empty() {
                let name = escape(&about.lyricist);
                out.line(&format!("<creator type=\"lyricist\">{name}</creator>"));
            }
            if !about.rights.is_empty() {
                out.leaf("rights", &about.rights);
            }
            out.within("encoding", |out| {
                out.leaf("software", "Vélin");
                Ok(())
            })?;
            if about.fields.is_empty() {
                return Ok(());
            }
            out.within("miscellaneous", |out| {
                for field in &about.fields {
                    let (name, value) = (escape(&field.name), escape(&field.value));
                    out.line(&format!(
                        "<miscellaneous-field name=\"{name}\">{value}</miscellaneous-field>"
                    ));
                }
                Ok(())
            })
        })?;
        if let Some(subtitle) = &document.metadata.subtitle {
            out.within("credit page=\"1\"", |out| {
                out.leaf("credit-type", "subtitle");
                out.leaf("credit-words", subtitle);
                Ok(())
            })?;
        }
        out.within("part-list", |out| {
            for (i, part) in score.instruments.iter().enumerate() {
                out.within(&format!("score-part id=\"P{}\"", i + 1), |out| {
                    out.leaf("part-name", &part.long_name);
                    out.leaf("part-abbreviation", &part.short_name);
                    if let Some(kit) = &part.kit {
                        strokes::write_list(out, i, kit)?;
                    } else {
                        let own = part.change_lane.iter().map(|c| &c.profile_id);
                        let ids: Vec<_> = std::iter::once(&part.profile_id).chain(own).collect();
                        for (k, own) in ids.iter().enumerate() {
                            let own = velin_instruments::profile(own);
                            let open = format!("score-instrument id=\"P{}-I{}\"", i + 1, k + 1);
                            out.within(&open, |out| {
                                out.leaf("instrument-name", own.map_or("", |p| p.name));
                                if let Some(own) = own.filter(|p| !p.sound.is_empty()) {
                                    out.leaf("instrument-sound", own.sound);
                                }
                                Ok(())
                            })?;
                        }
                        for (k, own) in ids.iter().enumerate() {
                            let open = format!("midi-instrument id=\"P{}-I{}\"", i + 1, k + 1);
                            out.within(&open, |out| {
                                out.leaf("midi-program", velin_instruments::program(own) + 1);
                                Ok(())
                            })?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
        let mut first = 0;
        for (i, part) in score.instruments.iter().enumerate() {
            out.within(&format!("part id=\"P{}\"", i + 1), |out| {
                for bar in 0..score.measures.len() {
                    let lead = usize::from(score.measures[0].is_pickup());
                    let counted = score.measures[bar].numbering().counted;
                    let implicit = if bar < lead || !counted {
                        " implicit=\"yes\""
                    } else {
                        ""
                    };
                    let head = format!("measure number=\"{}\"{implicit}", bar + 1 - lead);
                    out.within(&head, |out| {
                        write_bar(out, score, &grid, &index, (i, first, bar))
                    })?;
                }
                Ok(())
            })?;
            first += part.staves.len();
        }
        Ok(())
    })?;
    Ok(out.0)
}
fn write_bar(
    out: &mut Out,
    score: &Score,
    grid: &TickGrid<'_>,
    index: &Index<'_>,
    (i, first, bar): (usize, usize, usize),
) -> Result<()> {
    let part = &score.instruments[i];
    let length = grid.bounds()[bar + 1] - grid.bounds()[bar];
    if let Some(kind) = index.breaks.get(&bar).filter(|_| i == 0) {
        out.line(match kind {
            ViewBreakKind::Page => "<print new-page=\"yes\"/>",
            _ => "<print new-system=\"yes\"/>",
        });
    }
    barlines(out, score, grid, bar, true)?;
    let mut inner = Out(String::new(), out.1 + 1);
    let drums = part.kit.is_some();
    let keys = |bar| -> Result<Vec<(velin_layout::Signature, bool)>> {
        let own = (first..first + part.staves.len()).map(|s| match drums {
            true => Ok(Default::default()),
            false => Ok((key::written(score, s, bar)?.0, key::open(score, s, bar))),
        });
        own.collect()
    };
    if bar == 0 {
        inner.leaf("divisions", QUARTER);
    }
    if bar == 0 || keys(bar)? != keys(bar - 1)? {
        let own = keys(bar)?;
        let same = own.iter().all(|k| *k == own[0]);
        for (i, (own, open)) in own
            .iter()
            .enumerate()
            .take(if same { 1 } else { own.len() })
        {
            let tag = match same {
                true => "key".to_owned(),
                false => format!("key number=\"{}\"", i + 1),
            };
            inner.within(&tag, |out| {
                for (step, alter) in &own.free {
                    out.leaf(
                        "key-step",
                        ["C", "D", "E", "F", "G", "A", "B"][*step as usize % 7],
                    );
                    out.leaf("key-alter", alter);
                }
                if own.free.is_empty() {
                    out.leaf("fifths", own.fifths);
                    if *open {
                        out.leaf("mode", "none");
                    }
                }
                Ok(())
            })?;
        }
    }
    // Zeilen mit eigener Taktart nennen sie mit ihrer Nummer.
    let counted = |bar: usize| -> Vec<&TimeSignature> {
        let common = score.measures[bar].nominal();
        let own = part.staves.iter().map(|s| &s.measures[bar].local);
        own.map(|own| own.as_ref().unwrap_or(common)).collect()
    };
    let own = counted(bar);
    let same = own.iter().all(|m| *m == own[0]);
    let turns = bar == 0
        || *score.measures[bar].nominal() != *score.measures[bar - 1].nominal()
        || own != counted(bar - 1);
    let shown = match (turns, same) {
        (false, _) => 0,
        (true, true) => 1,
        _ => own.len(),
    };
    for (i, meter) in own.into_iter().take(shown).enumerate() {
        let groups: Vec<_> = meter
            .groups()
            .iter()
            .map(|g| g.count().to_string())
            .collect();
        let open = match (meter.is_classic(), meter.groups()[0].denominator()) {
            _ if meter.face() == Some("") => "time print-object=\"no\"",
            (false, _) => "time",
            (true, 2) => "time symbol=\"cut\"",
            (true, _) => "time symbol=\"common\"",
        };
        let open = match same {
            true => open.to_owned(),
            false => open.replacen("time", &format!("time number=\"{}\"", i + 1), 1),
        };
        inner.within(&open, |out| {
            out.leaf("beats", groups.join("+"));
            out.leaf("beat-type", meter.groups()[0].denominator());
            Ok(())
        })?;
    }
    if bar == 0 && part.staves.len() > 1 {
        inner.leaf("staves", part.staves.len());
    }
    let start = TimeAnchor::measure_start(score.measures[bar].id());
    for (k, staff) in part.staves.iter().enumerate() {
        let Some(change) = staff.clef_track.iter().find(|c| c.anchor == start) else {
            continue;
        };
        let (sign, line, octave) = match change.clef {
            Clef::G { line, octave_shift } => ("G", Some(line), octave_shift),
            Clef::F { line, octave_shift } => ("F", Some(line), octave_shift),
            Clef::C { line, octave_shift } => ("C", Some(line), octave_shift),
            Clef::TabStandard | Clef::TabSerif => ("TAB", Some(5), 0),
            _ => ("percussion", None, 0),
        };
        inner.within(&format!("clef number=\"{}\"", k + 1), |out| {
            out.leaf("sign", sign);
            line.into_iter().for_each(|line| out.leaf("line", line));
            if octave != 0 {
                out.leaf("clef-octave-change", octave);
            }
            Ok(())
        })?;
    }
    for (k, staff) in part.staves.iter().enumerate() {
        let count = staff.type_at(bar).line_count();
        let before = bar
            .checked_sub(1)
            .map_or(5, |b| staff.type_at(b).line_count());
        let tab = bar == 0 && staff.staff_type.family() == StaffFamily::Tab;
        if count != before || tab {
            inner.within(&format!("staff-details number=\"{}\"", k + 1), |out| {
                out.leaf("staff-lines", count);
                if tab {
                    fret::write_tuning(out, part);
                }
                Ok(())
            })?;
        }
    }
    let by = score.transposition_at(first, bar);
    let before = bar.checked_sub(1).map(|b| score.transposition_at(first, b));
    if before.unwrap_or(Transposition::IDENTITY) != by {
        inner.within("transpose", |out| {
            out.leaf("diatonic", by.diatonic_steps() % 7);
            out.leaf(
                "chromatic",
                by.chromatic_semitones() - by.diatonic_steps() / 7 * 12,
            );
            if by.diatonic_steps() / 7 != 0 {
                out.leaf("octave-change", by.diatonic_steps() / 7);
            }
            Ok(())
        })?;
    }
    let repeats = &index.repeats;
    for (k, own) in (first..first + part.staves.len()).enumerate() {
        let begins = |bar: usize| repeats.iter().find(|r| (r.staff, r.bar) == (own, bar));
        let here = begins(bar);
        let before = repeats
            .iter()
            .find(|r| r.staff == own && r.bar + r.bars == bar);
        // Gleich lange Wiederholungen in Folge bilden eine Strecke.
        if here.map(|r| r.bars) == before.map(|r| r.bars) {
            continue;
        }
        inner.within(&format!("measure-style number=\"{}\"", k + 1), |out| {
            match here {
                Some(sign) if sign.bars == 1 => {
                    out.line("<measure-repeat type=\"start\">1</measure-repeat>");
                }
                Some(sign) => out.line(&format!(
                    "<measure-repeat type=\"start\" slashes=\"{0}\">{0}</measure-repeat>",
                    sign.bars
                )),
                None => out.line("<measure-repeat type=\"stop\"/>"),
            }
            Ok(())
        })?;
    }
    if !inner.0.is_empty() {
        out.within("attributes", |out| {
            out.0.push_str(&inner.0);
            Ok(())
        })?;
    }
    directions(out, score, grid, (i, bar))?;
    let mut moved = false;
    for (k, staff) in part.staves.iter().enumerate() {
        for (voice, events) in staff.measures[bar].voices.voices.iter().enumerate() {
            if events.is_empty() && voice > 0 {
                continue;
            }
            if moved {
                out.within("backup", |out| {
                    out.leaf("duration", length);
                    Ok(())
                })?;
            }
            moved = true;
            let lane = (k, voice, part.staves.len() > 1);
            let share = grid.share(staff.id(), score.measures[bar].id());
            let bass = |out: &mut Out, from: usize, to: usize| -> Result<()> {
                if voice > 0 {
                    return Ok(());
                }
                basses(out, score, grid, staff.id(), (bar, from, to))
            };
            if events.is_empty() {
                bass(out, 0, length)?;
                out.within("note", |out| {
                    out.line("<rest measure=\"yes\"/>");
                    out.leaf("duration", length);
                    close(out, lane, None);
                    let staff = MarkScope::Staff {
                        staff_id: staff.id(),
                    };
                    let time = TimeAnchor::measure_start(score.measures[bar].id());
                    let at = MarkAnchor::Position { time };
                    let holds = |m: &Mark| {
                        m.kind == MarkKind::Fermata && m.scope == staff && m.anchor == at
                    };
                    if voice == 0 && score.marks.iter().any(holds) {
                        out.within("notations", |out| {
                            out.line("<fermata/>");
                            Ok(())
                        })?;
                    }
                    Ok(())
                })?;
                continue;
            }
            let mut cursor = 0;
            for event in events {
                let at = TickGrid::ticks(event.offset)?;
                bass(out, cursor, at)?;
                gap(out, at - cursor, lane, share)?;
                bass(out, at, at + grid.duration(event)?)?;
                write_small(out, index, event, GracePlacement::Before, lane)?;
                note(out, score, grid, index, event, lane)?;
                write_small(out, index, event, GracePlacement::After, lane)?;
                cursor = at + grid.duration(event)?;
            }
            bass(out, cursor, length)?;
            gap(out, length - cursor, lane, share)?;
        }
    }
    barlines(out, score, grid, bar, false)
}
/// Generalbass einer Strecke, vor der Note, unter der er steht.
fn basses(
    out: &mut Out,
    score: &Score,
    grid: &TickGrid<'_>,
    staff_id: ObjectId,
    (bar, from, to): (usize, usize, usize),
) -> Result<()> {
    let scope = MarkScope::Staff { staff_id };
    let mut own = Vec::new();
    let marks = score.marks.iter().filter(|m| m.kind == MarkKind::Figures);
    for mark in marks.filter(|m| m.scope == scope) {
        let (MarkAnchor::Position { time }, MarkParameters::Text(text)) =
            (mark.anchor, &mark.parameters)
        else {
            continue;
        };
        let at = grid.position(time)?.checked_sub(grid.bounds()[bar]);
        if let Some(at) = at.filter(|a| (from..to).contains(a)) {
            own.push((at, text));
        }
    }
    own.sort_by_key(|o| o.0);
    if let Some(lead) = own.first().map(|o| o.0 - from).filter(|l| *l > 0) {
        // Eine leere Spalte überbrückt den Weg bis zur ersten Ziffer.
        out.line(&format!(
            "<figured-bass><figure/><duration>{lead}</duration></figured-bass>"
        ));
    }
    for (i, (at, text)) in own.iter().enumerate() {
        let next = own.get(i + 1).map_or(to, |n| n.0);
        out.line(&figures::export_column(text, next - at));
    }
    Ok(())
}
type Place = (usize, usize, bool);
fn close(out: &mut Out, place: Place, kind: Option<(i8, u8)>) {
    ending(out, place, kind, false);
}
/// Stimme und Wert, bei einer Stichnote mit ihrer Größe.
fn ending(out: &mut Out, (staff, voice, many): Place, kind: Option<(i8, u8)>, small: bool) {
    out.leaf("voice", 4 * staff + voice + 1);
    if let Some((base, dotted)) = kind {
        match small {
            true => out.line(&format!("<type size=\"cue\">{}</type>", kind_of(base))),
            false => out.leaf("type", kind_of(base)),
        }
        for _ in 0..dotted {
            out.line("<dot/>");
        }
    }
    if many && kind.is_none() {
        out.leaf("staff", staff + 1);
    }
}
fn gap(out: &mut Out, ticks: usize, place: Place, share: (usize, usize)) -> Result<()> {
    if ticks == 0 {
        return Ok(());
    }
    let (over, under) = share;
    let values = split(ticks * under / over).ok_or("Ungültige Pause")?;
    if place.1 > 0 {
        return out.within("forward", |out| {
            out.leaf("duration", ticks);
            Ok(())
        });
    }
    // Kurze Pausen zuerst, damit sie auf ihrem eigenen Raster liegen.
    for (base, dotted, ticks) in values.into_iter().rev() {
        out.within("note", |out| {
            out.line("<rest/>");
            out.leaf("duration", ticks * over / under);
            close(out, place, Some((base, dotted)));
            if over != under {
                out.within("time-modification", |out| {
                    out.leaf("actual-notes", under);
                    out.leaf("normal-notes", over);
                    Ok(())
                })?;
            }
            if place.2 {
                out.leaf("staff", place.0 + 1);
            }
            Ok(())
        })?;
    }
    Ok(())
}
/// Kennung des Instruments, das eine Note spielt, sofern die Stimme wechselt.
fn playing(score: &Score, event: &Event) -> Option<String> {
    let owns = |p: &Instrument| p.staves.iter().any(|s| s.id() == event.staff_id);
    let index = score.instruments.iter().position(owns)?;
    let part = &score.instruments[index];
    let bar = score.measure_index(event.measure_id)?;
    let now = score.change_at(part, bar).map(InstrumentChange::id);
    let own = part.change_lane.iter().position(|c| Some(c.id()) == now);
    let number = own.map_or(1, |k| k + 2);
    (!part.change_lane.is_empty()).then(|| format!("P{}-I{number}", index + 1))
}
fn note(
    out: &mut Out,
    score: &Score,
    grid: &TickGrid<'_>,
    index: &Index<'_>,
    event: &Event,
    place: Place,
) -> Result<()> {
    let none = Vec::new();
    let marks = index.events.get(&event.id()).unwrap_or(&none);
    let ticks = grid.duration(event)?;
    let empty = Vec::new();
    let heads = match &event.kind {
        EventKind::Chord { heads } => heads,
        EventKind::Rest(_) => &empty,
    };
    let own = event
        .tuplet_ids
        .first()
        .and_then(|id| score.tuplets.iter().find(|t| t.id() == *id));
    let inner = event.tuplet_ids.get(1);
    let inner = inner.and_then(|id| score.tuplets.iter().find(|t| t.id() == *id));
    let here = TimeAnchor::measure_offset(event.measure_id, event.offset);
    // Zeile, Stimme und Stelle, für Kennungen, die in jeder Datei gleich sind.
    let line = score.staves().position(|s| s.id() == event.staff_id);
    let spot = format!(
        "{}-{}-{}",
        line.unwrap_or(0),
        place.1,
        grid.position(here).unwrap_or(0)
    );
    let played = playing(score, event).filter(|_| !heads.is_empty());
    let home = score.staves().find(|s| s.id() == event.staff_id);
    let tab = home.is_some_and(|s| s.staff_type.family() == StaffFamily::Tab);
    let strings = match tab || heads.iter().any(|h| h.string_fret.is_some()) {
        true => fret::of_event(score, event, heads),
        false => Vec::new(),
    };
    for k in 0..heads.len().max(1) {
        let head = heads.get(k);
        let raised = format!("note relative-y=\"{}\"", i32::from(event.look.raise) * 10);
        let open = if event.look.hidden {
            "note print-object=\"no\""
        } else if event.look.raise != 0 && heads.is_empty() {
            &raised
        } else {
            "note"
        };
        out.within(open, |out| {
            if event.look.small && event.look.silent && !heads.is_empty() {
                out.line("<cue/>");
            }
            if k > 0 {
                out.line("<chord/>");
            }
            let stroke = head.and_then(|h| index.stroke(h));
            match (head, stroke) {
                (_, Some((part, _, own))) => {
                    strokes::write_place(out, own.position - index.shifts[part])?;
                }
                (Some(head), _) => write_pitch(out, head.written)?,
                (None, _) => out.line("<rest/>"),
            }
            out.leaf("duration", ticks);
            let (stop, start) = head.map_or((false, false), |h| {
                let stop = index.ties.reaches(h.id()) || index.entering.contains(&h.id());
                (stop, index.ties.leaves(h.id()))
            });
            for (wanted, kind) in [(stop, "stop"), (start, "start")] {
                if wanted {
                    out.line(&format!("<tie type=\"{kind}\"/>"));
                }
            }
            if let Some((part, kit, own)) = stroke {
                strokes::write_link(out, part, own, kit);
            }
            if let Some(id) = &played {
                out.line(&format!("<instrument id=\"{id}\"/>"));
            }
            let linked = |id: ObjectId| index.links.get(&id).into_iter().flatten();
            let pair = linked(event.id()).find(|l| l.0 == "tremolo");
            let base = event.base_value.exponent() + i8::from(pair.is_some());
            let small = event.look.small || head.is_some_and(|h| h.look.small);
            ending(out, place, Some((base, event.dots.count())), small);
            if let Some(head) = head {
                strokes::write_sign(out, head);
            }
            let product = |own: &Tuplet| {
                let inner = inner.map_or((1, 1), |i| (i.ratio.actual(), i.ratio.normal()));
                let of = |a: u8, b: u8| usize::from(a) * usize::from(b);
                (
                    of(own.ratio.actual(), inner.0),
                    of(own.ratio.normal(), inner.1),
                )
            };
            let ratio = own.map(product).or(pair.map(|_| (2, 1)));
            let (over, under) = grid.share(event.staff_id, event.measure_id);
            let ratio = match ratio {
                _ if over == under => ratio,
                own => {
                    let own = own.unwrap_or((1, 1));
                    Some((own.0 * under, own.1 * over))
                }
            };
            if let Some(ratio) = ratio {
                out.within("time-modification", |out| {
                    out.leaf("actual-notes", ratio.0);
                    out.leaf("normal-notes", ratio.1);
                    Ok(())
                })?;
            }
            if let Some(head) = head {
                let round = linked(event.id()).any(|l| l.0 == "round");
                let own = stroke.map(|s| s.2);
                strokes::write_look(out, own, event.look, head.look, round);
            }
            if place.2 {
                let shown = place.0.saturating_add_signed(event.look.staff.into());
                out.leaf("staff", shown + 1);
            }
            let own_beams = index.beams.get(&event.id()).filter(|_| k == 0);
            for (level, state) in own_beams.into_iter().flatten().enumerate() {
                let fan = match event.look.fan {
                    FanLook::Spread if level == 0 => " fan=\"accel\"",
                    FanLook::Close if level == 0 => " fan=\"rit\"",
                    _ => "",
                };
                out.line(&format!(
                    "<beam number=\"{}\"{fan}>{state}</beam>",
                    level + 1
                ));
            }
            let mut lines = Out(String::new(), out.1 + 1);
            for (wanted, kind) in [(stop, "stop"), (start, "start")] {
                if wanted {
                    let own = head.filter(|_| kind == "start");
                    let own = own.and_then(|h| index.ties.at(h.id(), true));
                    let side = signs::side_out(own.and_then(|o| o.1));
                    lines.line(&format!("<tied type=\"{kind}\"{side}/>"));
                }
            }
            let open = MarkParameters::Text("laissez-vibrer".into());
            if head.is_some() && !start && marks.iter().any(|m| m.parameters == open) {
                lines.line("<tied type=\"let-ring\"/>");
            }
            for link in linked(event.id()).filter(|l| l.0 == "chord") {
                lines.line(&link.1);
            }
            if let Some(head) = head {
                let own = linked(head.id()).filter(|l| l.0 != "technical");
                own.for_each(|l| lines.line(&l.1));
                let bracket = linked(event.id()).find(|l| l.0 == "bracket");
                let height = |h: &&NoteHead| h.sounding.semitones();
                for (end, kind) in [
                    (heads.iter().min_by_key(height), "bottom"),
                    (heads.iter().max_by_key(height), "top"),
                ] {
                    if let Some((_, look)) = bracket
                        && end.is_some_and(|h| h.id() == head.id())
                    {
                        let id = match look.as_str() {
                            "" => String::new(),
                            look => format!(" id=\"velin-{look}-{kind}-{spot}\""),
                        };
                        lines.line(&format!("<non-arpeggiate type=\"{kind}\"{id}/>"));
                    }
                }
            }
            let technical = head.into_iter().flat_map(|h| linked(h.id()));
            let technical = technical.chain(linked(event.id()).filter(|_| k == 0));
            let technical: String = technical
                .filter(|l| l.0 == "technical")
                .map(|l| l.1.as_str())
                .collect();
            let place = strings.get(k).copied().flatten();
            let place =
                place.map(|(string, fret)| format!("<string>{string}</string><fret>{fret}</fret>"));
            let technical = technical + &place.unwrap_or_default();
            if !technical.is_empty() {
                lines.line(&format!("<technical>{technical}</technical>"));
            }
            if k == 0 {
                if let Some(pair) = pair {
                    lines.line(&format!("<ornaments>{}</ornaments>", pair.1));
                }
                for (number, starts, side) in index.slurs.get(&event.id()).into_iter().flatten() {
                    let kind = if *starts { "start" } else { "stop" };
                    let side = signs::side_out(*side);
                    lines.line(&format!(
                        "<slur number=\"{number}\" type=\"{kind}\"{side}/>"
                    ));
                }
                if let Some(own) = own {
                    let end = grid.position(here)? + ticks == grid.position(own.end)?;
                    if own.start == here {
                        let number = match own.number_format {
                            TupletNumberFormat::Ratio => " show-number=\"both\"",
                            TupletNumberFormat::None => " show-number=\"none\"",
                            _ => "",
                        };
                        let bracket = match own.bracket {
                            TupletBracket::Hide => " bracket=\"no\"",
                            TupletBracket::Show => "",
                        };
                        let side = match own.above {
                            Some(true) => " placement=\"above\"",
                            Some(false) => " placement=\"below\"",
                            None => "",
                        };
                        lines.line(&format!("<tuplet type=\"start\"{bracket}{number}{side}/>"));
                    }
                    if end {
                        lines.line("<tuplet type=\"stop\"/>");
                    }
                }
                if let Some(own) = inner {
                    if own.start == here {
                        lines.within("tuplet number=\"2\" type=\"start\"", |out| {
                            for (name, count) in [
                                ("tuplet-actual", own.ratio.actual()),
                                ("tuplet-normal", own.ratio.normal()),
                            ] {
                                out.within(name, |out| {
                                    out.leaf("tuplet-number", count);
                                    Ok(())
                                })?;
                            }
                            Ok(())
                        })?;
                    }
                    if grid.position(here)? + ticks == grid.position(own.end)? {
                        lines.line("<tuplet number=\"2\" type=\"stop\"/>");
                    }
                }
                write_signs(&mut lines, marks, score, event, here)?;
            }
            if !lines.0.is_empty() {
                out.within("notations", |out| {
                    out.0.push_str(&lines.0);
                    Ok(())
                })?;
            }
            for mark in marks.iter().filter(|_| k == 0) {
                let MarkParameters::Lyric(own) = &mark.parameters else {
                    continue;
                };
                out.within(&format!("lyric number=\"{}\"", own.verse), |out| {
                    out.leaf("syllabic", if own.hyphen { "begin" } else { "single" });
                    out.leaf("text", &own.text);
                    if own.extend {
                        out.line("<extend/>");
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    Ok(())
}
fn write_signs(
    out: &mut Out,
    marks: &[&Mark],
    score: &Score,
    event: &Event,
    here: TimeAnchor,
) -> Result<()> {
    for group in ["ornaments", "technical", "articulations"] {
        let mut inner = Out(String::new(), out.1 + 1);
        for (own, element, name) in SIGNS {
            let wanted = signs::sign(name)?;
            // Der Abstand einer Nebennote steht hinter dem Namen.
            let text = |m: &Mark| match &m.parameters {
                MarkParameters::Text(text) => text.clone(),
                _ => String::new(),
            };
            let has = |m: &&&Mark| {
                let own = MarkParameters::Text(text(m).split(' ').next().unwrap_or("").into());
                Some((m.kind, own)) == wanted
            };
            let Some(mark) = marks.iter().find(has).filter(|_| own == group) else {
                continue;
            };
            inner.line(&format!("<{element}/>"));
            let EventKind::Chord { heads } = &event.kind else {
                continue;
            };
            let top = heads.iter().max_by_key(|h| h.sounding.semitones());
            let near = top.and_then(|h| {
                let alter = h.written.alteration().numerator();
                signs::neighbour(&text(mark), written_height(h.written).into(), alter)
            });
            let near = near.and_then(|n| ACCIDENTALS.iter().find(|a| a.1 == i64::from(n)));
            if let Some((near, _)) = near {
                inner.line(&format!("<accidental-mark>{near}</accidental-mark>"));
            }
        }
        let tremolo = marks.iter().find(|m| m.kind == MarkKind::Tremolo);
        if let (Some(MarkParameters::Numeric(n)), "ornaments") =
            (tremolo.map(|m| &m.parameters), group)
        {
            inner.line(&match n {
                5 => "<tremolo type=\"unmeasured\">0</tremolo>".to_owned(),
                n => format!("<tremolo type=\"single\">{n}</tremolo>"),
            });
        }
        if !inner.0.is_empty() {
            out.within(group, |out| {
                out.0.push_str(&inner.0);
                Ok(())
            })?;
        }
    }
    let staff = MarkScope::Staff {
        staff_id: event.staff_id,
    };
    let at = MarkAnchor::Position { time: here };
    let mut all = score.marks.iter().filter(|m| m.kind == MarkKind::Fermata);
    if all.any(|m| m.anchor == at && m.scope == staff) {
        out.line("<fermata/>");
    }
    Ok(())
}
/// Statt einer Zeile: gilt für alle.
const ALL: usize = usize::MAX;
/// Zeichen an Positionen stehen am Taktanfang mit ihrem Abstand.
fn directions(
    out: &mut Out,
    score: &Score,
    grid: &TickGrid<'_>,
    (i, bar): (usize, usize),
) -> Result<()> {
    let part = &score.instruments[i];
    let bounds = grid.bounds();
    let last = bar + 1 == score.measures.len();
    let inside = |slot: usize| slot >= bounds[bar] && (slot < bounds[bar + 1] || last);
    let own = MarkScope::Instrument {
        instrument_id: part.id(),
    };
    let write = |out: &mut Out, body: &str, place: &str, slot, sound: &str, staff: usize| {
        // Eine Linie für alle Stimmen steht einmal über dem System.
        let (place, staff) = match staff {
            ALL => ("placement=\"above\" system=\"only-top\"", 0),
            own => (place, own),
        };
        out.within(&format!("direction {place}"), |out| {
            out.within("direction-type", |out| {
                out.line(body);
                Ok(())
            })?;
            out.leaf("offset", slot - bounds[bar]);
            if staff > 0 {
                out.leaf("staff", staff);
            }
            if !sound.is_empty() {
                out.line(&format!("<sound {sound}/>"));
            }
            Ok(())
        })
    };
    let whole = |out: &mut Out, body: &str, below: bool, slot, sound: &str, staff: usize| {
        let place = if below { "below" } else { "above" };
        let place = format!("placement=\"{place}\"");
        write(out, body, &place, slot, sound, staff)
    };
    let emit = |out: &mut Out, body: &str, below: bool, slot: usize, sound: &str| {
        whole(out, body, below, slot, sound, 0)
    };
    // Dynamik einer einzelnen Zeile oder Stimme nennt ihre Zeile.
    let within = |scope: MarkScope| match scope {
        MarkScope::Staff { staff_id } | MarkScope::Voice { staff_id, .. } => {
            let place = part.staves.iter().position(|s| s.id() == staff_id);
            place.map(|p| p + 1)
        }
        scope => (scope == own).then_some(0),
    };
    // Linien in zeitlicher Folge, ein Ende vor dem nächsten Beginn.
    let mut ends = Vec::new();
    let mut number = 0;
    // Zieltempo eines Verlaufs an seinem Ende.
    let mut goals: Vec<(usize, String, u16)> = Vec::new();
    for mark in score.marks.iter().filter(|_| i == 0) {
        let Some((from, to, tempo)) = gradual::span(mark, grid)? else {
            continue;
        };
        number += 1;
        let line = |kind| format!("<dashes type=\"{kind}\" number=\"{}\"/>", 1 + number % 16);
        let body = format!(
            "<words font-style=\"italic\">{}</words>\n\
             </direction-type><direction-type>{}",
            escape(&tempo.words),
            line("start")
        );
        let share = match tempo.share {
            Some(_) => velin_playback::paces(score, grid)?.remove(&from),
            None => None,
        };
        let share = share.map(|p| p.1.round().clamp(1., 1000.) as u16);
        if let Some(goal) = tempo.goal.or(share) {
            goals.push((to, line("stop"), goal));
        }
        ends.push((to, 0, line("stop"), false, 0));
        ends.push((from, 1, body, false, 0));
    }
    let pedals: Vec<_> = score
        .marks
        .iter()
        .filter(|m| m.kind == MarkKind::Pedal && m.scope == own)
        .filter_map(|m| match m.anchor {
            MarkAnchor::TimeSpan { start, end } => Some((start, end, spans::look(m))),
            _ => None,
        })
        .collect();
    for mark in &score.marks {
        let MarkAnchor::TimeSpan { start, end } = mark.anchor else {
            continue;
        };
        let (from, to) = (grid.position(start)?, grid.position(end)?);
        match (mark.kind, &mark.parameters, mark.scope) {
            (MarkKind::Hairpin, MarkParameters::Text(sign), scope) if within(scope).is_some() => {
                let staff = within(scope).unwrap_or(0);
                let own = Wedge::parse(sign).ok_or("Gabel")?;
                if own.words {
                    let text = match (own.up, own.niente) {
                        (true, false) => "cresc.",
                        (true, true) => "cresc. dal niente",
                        (false, false) => "dim.",
                        (false, true) => "dim. al niente",
                    };
                    let body = format!(
                        "<words font-style=\"italic\">{text}</words>\n\
                         </direction-type><direction-type><dashes type=\"start\"/>"
                    );
                    ends.push((to, 0, "<dashes type=\"stop\"/>".to_owned(), true, staff));
                    ends.push((from, 1, body, true, staff));
                    continue;
                }
                let kind = if own.up { "crescendo" } else { "diminuendo" };
                // Zehntel eines Linienabstands sind auch dort das Maß.
                let wide = |here: bool| match here {
                    true if own.open != Wedge::OPEN => format!(" spread=\"{}\"", own.open),
                    _ => String::new(),
                };
                let ring = |here: bool| match here && own.niente {
                    true => " niente=\"yes\"",
                    false => "",
                };
                let stop = format!("<wedge type=\"stop\"{}{}/>", wide(own.up), ring(!own.up));
                let start = format!("<wedge type=\"{kind}\"{}{}/>", wide(!own.up), ring(own.up));
                ends.push((to, 0, stop, true, staff));
                ends.push((from, 1, start, true, staff));
            }
            (MarkKind::Pedal, _, scope) if scope == own => {
                let staff = part.staves.len();
                let look = spans::write_look(mark, (i, from));
                let line = |kind| format!("<pedal type=\"{kind}\" {look}/>");
                let look_here = spans::look(mark);
                if !pedals
                    .iter()
                    .any(|p| p.0 == end && spans::joins(look_here, p.2))
                {
                    let stop = line("stop").replace("id=\"velin-", "id=\"velin-end-");
                    ends.push((to, 0, stop, true, staff));
                }
                let change = pedals
                    .iter()
                    .any(|p| p.1 == start && spans::joins(p.2, look_here));
                let kind = if change { "change" } else { "start" };
                ends.push((from, 1, line(kind), true, staff));
            }
            (MarkKind::TechniqueLine, _, MarkScope::Default) if i == 0 => {
                number += 1;
                if let Some((start, stop)) = lines::export(mark, 1 + number % 16) {
                    ends.push((to, 0, stop, false, ALL));
                    ends.push((from, 1, start, false, ALL));
                }
            }
            (MarkKind::TechniqueLine, _, MarkScope::Staff { staff_id }) => {
                let Some(staff) = part.staves.iter().position(|s| s.id() == staff_id) else {
                    continue;
                };
                number += 1;
                let below = lines::Spec::read(mark).is_some_and(|s| s.below);
                if let Some((start, stop)) = lines::export(mark, 1 + number % 16) {
                    ends.push((to, 0, stop, below, staff + 1));
                    ends.push((from, 1, start, below, staff + 1));
                }
            }
            (MarkKind::OctaveLine, &MarkParameters::Numeric(by), MarkScope::Staff { staff_id }) => {
                let Some(staff) = part.staves.iter().position(|s| s.id() == staff_id) else {
                    continue;
                };
                let size = if by.abs() == 2 { 15 } else { 8 };
                // „down“ heißt: unter dem Klang notiert.
                let kind = if by > 0 { "down" } else { "up" };
                let line = |kind| format!("<octave-shift type=\"{kind}\" size=\"{size}\"/>");
                ends.push((to, 0, line("stop"), by < 0, staff + 1));
                ends.push((from, 1, line(kind), by < 0, staff + 1));
            }
            _ => {}
        }
    }
    ends.sort_by_key(|e| (e.0, e.1));
    for (slot, _, body, below, staff) in ends {
        if inside(slot) {
            let goal = goals.iter().find(|g| (g.0, &g.1) == (slot, &body));
            let sound = goal.map_or(String::new(), |g| format!("tempo=\"{}\"", g.2));
            whole(out, &body, below, slot, &sound, staff)?;
        }
    }
    let start = TimeAnchor::measure_start(score.measures[bar].id());
    if let Some(k) = part.change_lane.iter().position(|c| c.start == start) {
        let own = &part.change_lane[k];
        let name = velin_instruments::profile(&own.profile_id).map_or("", |p| p.name);
        let words = escape(own.label.as_deref().unwrap_or(name));
        out.within("direction placement=\"above\"", |out| {
            out.within("direction-type", |out| {
                out.line(&format!("<words>{words}</words>"));
                Ok(())
            })?;
            out.within("sound", |out| {
                out.line(&format!(
                    "<instrument-change id=\"P{}-I{}\"/>",
                    i + 1,
                    k + 2
                ));
                Ok(())
            })
        })?;
    }
    for (kind, body, sound) in form_marks(score, bar).into_iter().filter(|_| i == 0) {
        let slot = if kind { bounds[bar] } else { bounds[bar + 1] };
        emit(out, &body, false, slot, &sound)?;
    }
    for mark in &score.marks {
        let staff = within(mark.scope).unwrap_or(0);
        if mark.scope != own
            && !(i == 0 && mark.scope == MarkScope::Default)
            && !(mark.kind == MarkKind::Dynamic && staff > 0)
        {
            continue;
        }
        let text = match &mark.parameters {
            MarkParameters::Text(text) => escape(text),
            MarkParameters::Numeric(n) => n.to_string(),
            _ => String::new(),
        };
        let (kind, MarkAnchor::Position { time }) = (mark.kind, mark.anchor) else {
            continue;
        };
        let slot = grid.position(time)?;
        if !inside(slot) || gradual::span(mark, grid)?.is_some() {
            continue;
        }
        match kind {
            MarkKind::Dynamic => {
                // Dieses Zeichen kennt MusicXML nur als freien Text.
                let body = match text.as_str() {
                    "sff" => "<dynamics><other-dynamics>sff</other-dynamics></dynamics>".into(),
                    _ => format!("<dynamics><{text}/></dynamics>"),
                };
                whole(out, &body, true, slot, "", staff)?;
            }
            MarkKind::Tempo if matches!(mark.parameters, MarkParameters::Numeric(_)) => {
                let body = format!(
                    "<metronome><beat-unit>quarter</beat-unit><per-minute>{text}</per-minute></metronome>"
                );
                emit(out, &body, false, slot, &format!("tempo=\"{text}\""))?;
            }
            MarkKind::Tempo | MarkKind::Text => {
                let tempo = match velin_playback::tempo::parse(&text) {
                    Some(tempo) if kind == MarkKind::Tempo => tempo.change(),
                    _ => None,
                };
                let sound = match tempo {
                    Some(velin_playback::tempo::Change::Rate(rate)) => {
                        format!("tempo=\"{rate}\"")
                    }
                    _ => String::new(),
                };
                let sound = match velin_playback::color::technique(&text).and_then(|t| t.plucked) {
                    Some(on) if kind == MarkKind::Text => {
                        format!("pizzicato=\"{}\"", if on { "yes" } else { "no" })
                    }
                    _ => sound,
                };
                if !mark.visible {
                    let body =
                        format!("<other-direction print-object=\"no\">{text}</other-direction>");
                    emit(out, &body, false, slot, &sound)?;
                    continue;
                }
                let base = match (kind, mark.scope) {
                    (MarkKind::Text, MarkScope::Instrument { .. }) => fonts::Style::Italic,
                    _ => fonts::Style::Bold,
                };
                let MarkParameters::Text(raw) = &mark.parameters else {
                    continue;
                };
                let body = rich::export(raw, base);
                // Systemtext nennt sich selbst, damit er einer bleibt.
                let all = kind == MarkKind::Text && mark.scope == MarkScope::Default;
                let system = if all { " system=\"only-top\"" } else { "" };
                let place = format!("placement=\"above\"{system}");
                write(out, &body, &place, slot, &sound, 0)?;
            }
            MarkKind::Expression => {
                let MarkParameters::Text(raw) = &mark.parameters else {
                    continue;
                };
                let body = rich::export(raw, fonts::Style::Italic);
                emit(out, &body, true, slot, "")?;
            }
            MarkKind::RehearsalMark => {
                let text = if text.is_empty() {
                    letter(score, mark)
                } else {
                    text
                };
                let body = format!("<rehearsal>{text}</rehearsal>");
                emit(out, &body, false, slot, "")?;
            }
            MarkKind::HarpPedal => {
                if let Some(body) = harp::export(&text) {
                    emit(out, &body, false, slot, "")?;
                }
            }
            MarkKind::Analysis => {
                let MarkParameters::Text(text) = &mark.parameters else {
                    continue;
                };
                let body = figures::export(text);
                out.within("harmony placement=\"below\"", |out| {
                    out.line(&body);
                    out.leaf("offset", slot - bounds[bar]);
                    out.leaf("staff", part.staves.len());
                    Ok(())
                })?;
            }
            MarkKind::ChordSymbol => {
                let MarkParameters::Text(text) = &mark.parameters else {
                    continue;
                };
                if ChordSymbol::is_number(text) {
                    // Die Schreibweise der Eingabe bleibt auch in der Datei.
                    let text = text.trim();
                    let size = text.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
                    let (head, rest) = text.split_at(size + 1);
                    let (digit, rest) = (&head[size..], escape(rest));
                    out.within("harmony", |out| {
                        out.line(&format!(
                            "<numeral><numeral-root text=\"{head}\">{digit}</numeral-root></numeral>\
                             <kind text=\"{rest}\">other</kind>"
                        ));
                        out.leaf("offset", slot - bounds[bar]);
                        Ok(())
                    })?;
                    continue;
                }
                let by = score.change_at(part, bar);
                let by = by.map_or(part.transposition, |c| c.transposition);
                let grip = score.marks.iter().find(|m| {
                    m.kind == MarkKind::Fretboard
                        && m.scope == mark.scope
                        && m.anchor == mark.anchor
                });
                let veiled = grip.is_some_and(|m| !m.visible);
                let grip = (grip.and_then(frame_of).unwrap_or_default(), veiled);
                harmony(out, text, by, slot - bounds[bar], &grip)?;
            }
            MarkKind::Fretboard => {
                let named = |m: &Mark| {
                    let known = matches!(&m.parameters, MarkParameters::Text(t) if !ChordSymbol::is_number(t));
                    m.kind == MarkKind::ChordSymbol
                        && known
                        && m.scope == mark.scope
                        && m.anchor == mark.anchor
                };
                if let Some(grip) = frame_of(mark).filter(|_| !score.marks.iter().any(named)) {
                    out.within("harmony", |out| {
                        out.within("root", |out| {
                            out.line("<root-step text=\"\">C</root-step>");
                            Ok(())
                        })?;
                        out.line("<kind text=\"\">none</kind>");
                        out.line(&grip);
                        out.leaf("offset", slot - bounds[bar]);
                        Ok(())
                    })?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}
/// Buchstabe einer selbst gezählten Probenmarke.
fn letter(score: &Score, mark: &Mark) -> String {
    let texts = expression::read(score, false).unwrap_or_default();
    let grid = TickGrid::new(score).ok();
    let slot = match (mark.anchor, grid) {
        (MarkAnchor::Position { time }, Some(grid)) => grid.position(time).ok(),
        _ => None,
    };
    let own = texts
        .iter()
        .find(|t| t["kind"] == "mark" && t["slot"].as_u64() == slot.map(|s| s as u64));
    own.and_then(|t| t["value"].as_str())
        .unwrap_or("")
        .to_owned()
}
fn frame_of(mark: &Mark) -> Option<String> {
    match &mark.parameters {
        MarkParameters::Text(text) => grip::export(text),
        _ => None,
    }
}
fn harmony(
    out: &mut Out,
    text: &str,
    by: Transposition,
    offset: usize,
    (grip, veiled): &(String, bool),
) -> Result<()> {
    let tag = if *veiled {
        "harmony print-frame=\"no\""
    } else {
        "harmony"
    };
    let by = Concert::new(by).transposition();
    let mut symbol = ChordSymbol::parse(text);
    if by != Transposition::IDENTITY {
        // In der Datei steht jede Stimme geschrieben.
        symbol = symbol.moved(Transposition::new(
            -by.diatonic_steps(),
            -by.chromatic_semitones(),
        ))?;
    }
    let text = if by == Transposition::IDENTITY {
        text.to_owned()
    } else {
        symbol.text()
    };
    let read = |text: &str| -> Option<(String, i8, usize)> {
        let mut letters = text.chars();
        let name = letters.next()?.to_ascii_uppercase();
        let (step, base) = match name {
            'H' => ('B', 0),
            'B' => ('B', -1),
            'A'..='G' => (name, 0),
            _ => return None,
        };
        let sign = match letters.next() {
            Some('#' | '♯') => 1,
            Some('b' | '♭') if name != 'B' => -1,
            _ => 0,
        };
        let size = name.len_utf8()
            + if sign == 0 {
                0
            } else {
                text.chars().nth(1)?.len_utf8()
            };
        Some((step.to_string(), base + sign, size))
    };
    let slash = text
        .rsplit_once('/')
        .and_then(|(a, b)| read(b.trim()).map(|b| (a, b)));
    let (body, bass) = match slash {
        Some((body, bass)) => (body, Some(bass)),
        None => (text.as_str(), None),
    };
    let Some((step, alter, size)) = read(body).filter(|_| !symbol.is_silence()) else {
        return out.within(tag, |out| {
            out.within("root", |out| {
                out.line("<root-step text=\"\">C</root-step>");
                Ok(())
            })?;
            out.line(&format!("<kind text=\"{}\">none</kind>", escape(&text)));
            if !grip.is_empty() {
                out.line(grip);
            }
            out.leaf("offset", offset);
            Ok(())
        });
    };
    let suffix = &body[size..];
    let kind = KINDS
        .iter()
        .find(|k| k.1 == suffix)
        .map_or("other", |k| k.0);
    out.within(tag, |out| {
        out.within("root", |out| {
            out.leaf("root-step", step);
            if alter != 0 {
                out.leaf("root-alter", alter);
            }
            Ok(())
        })?;
        out.line(&format!("<kind text=\"{}\">{kind}</kind>", escape(suffix)));
        if let Some((step, alter, _)) = bass {
            out.within("bass", |out| {
                out.leaf("bass-step", step);
                if alter != 0 {
                    out.leaf("bass-alter", alter);
                }
                Ok(())
            })?;
        }
        if !grip.is_empty() {
            out.line(grip);
        }
        out.leaf("offset", offset);
        Ok(())
    })
}
/// Beginn eines Sprungs zu einem benannten Ziel.
const ONWARD: &str = "Weiter bei ";
/// Name eines freien Ziels und ob die Angabe dorthin springt. Segno und Dal
/// Segno anderer Programme tragen ihren Namen nie im Text.
fn place_of(direction: &Node) -> Option<(String, bool)> {
    let sound = direction.child("sound")?;
    let mut words = direction.all("direction-type").flat_map(|t| t.all("words"));
    let words = words.next()?.text().trim().to_owned();
    if sound.attribute("segno") == Some(words.as_str()) {
        return Some((words, false));
    }
    let name = words.strip_prefix(ONWARD)?;
    (sound.attribute("dalsegno") == Some(name)).then(|| (name.to_owned(), true))
}
/// Sprünge eines Takts: ob sie am Anfang stehen, Zeichen und Wirkung.
fn form_marks(score: &Score, bar: usize) -> Vec<(bool, String, String)> {
    let start = TimeAnchor::measure_start(score.measures[bar].id());
    let own = score.form_links.iter().filter(|l| l.start == start);
    let words = |text: &str| format!("<words>{text}</words>");
    own.filter_map(|link| {
        let until = match link.until {
            Some(JumpEnd::Fine) => " al Fine",
            Some(JumpEnd::Coda) => " al Coda",
            None => "",
        };
        Some(match link.kind {
            FormLinkKind::Segno | FormLinkKind::DoubleSegno => {
                (true, "<segno/>".into(), "segno=\"1\"".into())
            }
            FormLinkKind::Coda | FormLinkKind::DoubleCoda => {
                (true, "<coda/>".into(), "coda=\"1\"".into())
            }
            FormLinkKind::Fine => (false, words("Fine"), "fine=\"yes\"".into()),
            FormLinkKind::ToCoda => {
                let text = match link.name {
                    Some(_) => "<words>Zur </words><symbol>coda</symbol>".into(),
                    None => words("Zur Coda"),
                };
                (false, text, "tocoda=\"1\"".into())
            }
            FormLinkKind::DaCapo => (
                false,
                words(&format!("D.C.{until}")),
                "dacapo=\"yes\"".into(),
            ),
            FormLinkKind::DalSegno => (
                false,
                words(&format!("D.S.{until}")),
                "dalsegno=\"1\"".into(),
            ),
            FormLinkKind::Place | FormLinkKind::GoTo => {
                let name = velin_format::xml::escape(link.name.as_deref()?);
                match link.kind {
                    FormLinkKind::Place => (true, words(&name), format!("segno=\"{name}\"")),
                    _ => (
                        false,
                        words(&format!("{ONWARD}{name}")),
                        format!("dalsegno=\"{name}\""),
                    ),
                }
            }
            FormLinkKind::Repeat | FormLinkKind::Volta => return None,
        })
    })
    .collect()
}
fn barlines(
    out: &mut Out,
    score: &Score,
    grid: &TickGrid<'_>,
    bar: usize,
    left: bool,
) -> Result<()> {
    let edge = grid.bounds()[if left { bar } else { bar + 1 }];
    let place = |link: &velin_model::FormLink| -> Result<usize> {
        let time = if left { Some(link.start) } else { link.end };
        Ok(time.map_or(Ok(usize::MAX), |t| grid.position(t))?)
    };
    let (mut repeat, mut ending) = (None, None);
    for link in &score.form_links {
        match link.kind {
            FormLinkKind::Repeat if place(link)? == edge => {
                repeat = Some(link.repeat_count.unwrap_or(2));
            }
            FormLinkKind::Volta if place(link)? == edge => {
                let numbers = link.volta_numbers.iter().map(u8::to_string);
                let numbers = numbers.collect::<Vec<_>>().join(",");
                ending = Some((numbers, form::closed(&score.form_links, link)));
            }
            _ => {}
        }
    }
    let style = match score.measures[bar].right_barline() {
        _ if left => None,
        Barline::Double => Some("light-light"),
        Barline::Dashed => Some("dashed"),
        Barline::Dotted => Some("dotted"),
        Barline::End => Some("light-heavy"),
        Barline::Reverse => Some("heavy-light"),
        Barline::Heavy => Some("heavy"),
        Barline::DoubleHeavy => Some("heavy-heavy"),
        Barline::None => Some("none"),
        _ => None,
    };
    if repeat.is_none() && ending.is_none() && style.is_none() {
        return Ok(());
    }
    let side = if left { "left" } else { "right" };
    out.within(&format!("barline location=\"{side}\""), |out| {
        if let Some(style) = style {
            out.leaf("bar-style", style);
        }
        if let Some((numbers, closed)) = ending {
            let kind = match (left, closed) {
                (true, _) => "start",
                (_, true) => "stop",
                (_, false) => "discontinue",
            };
            out.line(&format!("<ending number=\"{numbers}\" type=\"{kind}\"/>"));
        }
        if let Some(count) = repeat {
            out.line(&if left {
                "<repeat direction=\"forward\"/>".to_owned()
            } else {
                format!("<repeat direction=\"backward\" times=\"{count}\"/>")
            });
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;

    fn ask(e: &mut Editor, command: Value) {
        e.edit(serde_json::from_value(command.clone()).unwrap())
            .unwrap_or_else(|error| panic!("{command}: {error}"));
    }
    fn load(source: &str) -> (Editor, Vec<String>) {
        import(&velin_format::xml::parse(source).unwrap()).unwrap()
    }
    /// Takte einer Stimme als vollständige Datei.
    fn file(measures: &str) -> String {
        format!(
            "<score-partwise><part-list><score-part id='P1'><part-name>Violine</part-name>\
             </score-part></part-list><part id='P1'>{measures}</part></score-partwise>"
        )
    }
    fn tone(step: &str, octave: i8, duration: usize, more: &str) -> String {
        format!(
            "<note><pitch><step>{step}</step><octave>{octave}</octave></pitch>\
             <duration>{duration}</duration>{more}</note>"
        )
    }
    /// Zeile, Lage, Höhen und Länge aller Einsätze.
    fn events(e: &mut Editor) -> Vec<Value> {
        let state = e.snapshot().unwrap();
        let mut all = state["events"].as_array().unwrap().clone();
        for event in &mut all {
            let own = event.as_object_mut().unwrap();
            // Jede Datei vergibt eigene Kennungen.
            own.retain(|key, v| !v.is_null() && key != "tokens");
        }
        all
    }

    #[test]
    fn round_trip_keeps_the_piece() {
        let ensemble = ["bb-clarinet".to_owned(), "piano".to_owned()];
        let mut e = Editor::create(6, "3/4", "Stück & <Probe>", &ensemble).unwrap();
        let insert = |staff: usize, slot: usize, pitch: i32, length: i8, voice: usize| {
            json!({"op":"insert","staff":staff,"slot":slot,"pitch":pitch,"length":length,
                "dotted":false,"alter":0,"voice":voice})
        };
        for command in [
            json!({"op":"key","first":0,"last":5,"text":"es-dur","notes":"keep"}),
            insert(0, 0, 3, -2, 0),
            insert(0, 48 * U, 4, -2, 0),
            insert(0, 96 * U, 5, -2, 0),
            insert(1, 0, 7, -1, 0),
            insert(1, 0, 9, -1, 0),
            insert(1, 24 * U, 2, -2, 1),
            insert(2, 144 * U, -7, -2, 0),
            json!({"op":"expression","staff":0,"slot":0,"text":"staccato"}),
            json!({"op":"expression","staff":0,"slot":0,"end":96 * U,"text":"bogen"}),
            json!({"op":"expression","staff":0,"slot":48 * U,"text":"mf"}),
            json!({"op":"text","kind":"chord","staff":0,"slot":0,"text":"Bbm7/F"}),
            json!({"op":"text","kind":"mark","staff":0,"slot":288 * U,"text":""}),
            json!({"op":"form","kind":"repeat","first":0,"last":2,"count":2}),
            json!({"op":"form","kind":"volta","first":2,"last":2,"numbers":[1]}),
            json!({"op":"form","kind":"volta","first":3,"last":3,"numbers":[2]}),
            json!({"op":"clef","staff":2,"slot":288 * U,"text":"violin"}),
        ] {
            ask(&mut e, command);
        }
        let text = export(e.session.document()).unwrap();
        let (mut back, report) = load(&text);
        assert_eq!(report, Vec::<String>::new());
        assert_eq!(events(&mut back), events(&mut e));
        let (a, b) = (e.session.document(), back.session.document());
        assert_eq!(b.metadata.title, "Stück & <Probe>");
        assert_eq!(a.scores[0].marks.len(), b.scores[0].marks.len());
        assert_eq!(a.scores[0].form_links.len(), b.scores[0].form_links.len());
        // Ein zweiter Durchgang ergibt dieselbe Datei.
        assert_eq!(export(b).unwrap(), text);
    }
    #[test]
    fn pickup_triplets_and_long_ties() {
        let triplet = "<time-modification><actual-notes>3</actual-notes>\
            <normal-notes>2</normal-notes></time-modification>";
        let triplets: String = ["C", "D", "E"].map(|s| tone(s, 5, 2, triplet)).concat();
        let source = file(&format!(
            "<measure number='0'><attributes><divisions>6</divisions><time><beats>4</beats>\
             <beat-type>4</beat-type></time></attributes>{}</measure>\
             <measure number='1'>{triplets}{}{}</measure>",
            tone("G", 4, 6, ""),
            tone("F", 5, 15, ""),
            tone("A", 4, 3, ""),
        ));
        let (e, report) = load(&source);
        assert_eq!(report, Vec::<String>::new());
        let score = &e.session.document().scores[0];
        let bars = &score.staff_at(0).unwrap().measures;
        // Takt 0 ist ein echter Auftakt von einer Viertel.
        let pickup = &bars[0].voices.voices[0];
        assert!(score.measures[0].is_pickup());
        assert_eq!(TickGrid::ticks(pickup[0].offset).unwrap(), 0);
        assert_eq!(TickGrid::new(score).unwrap().bounds()[1], 48 * U);
        // Fünf Achtel brauchen zwei Werte und einen Haltebogen.
        assert_eq!(bars[1].voices.voices[0].len(), 6);
        assert_eq!(score.tuplets.len(), 1);
        let ties = score.marks.iter().filter(|m| m.kind == MarkKind::Tie);
        assert_eq!(ties.count(), 1);
        e.session.document().validate().unwrap();
    }
    #[test]
    fn transposing_parts_keep_written_and_sounding_pitch() {
        let source = file(&format!(
            "<measure number='1'><attributes><divisions>1</divisions><key><fifths>2</fifths></key>\
             <transpose><diatonic>-1</diatonic><chromatic>-2</chromatic></transpose></attributes>\
             {}</measure>",
            tone("D", 5, 4, "")
        ));
        let (e, _) = load(&source);
        let score = &e.session.document().scores[0];
        assert_eq!(key::fifths(score, 0, 0).unwrap(), 0);
        let event = &score.staff_at(0).unwrap().measures[0].voices.voices[0][0];
        let EventKind::Chord { heads } = &event.kind else {
            panic!("Kein Ton")
        };
        assert_eq!(heads[0].written.step(), PitchStep::D);
        assert_eq!(heads[0].sounding.semitones().numerator(), 72);
    }
    #[test]
    fn timewise_files_and_archives_read_the_same() {
        let bar = |step| tone(step, 5, 4, "");
        let attributes = "<attributes><divisions>1</divisions></attributes>";
        let timewise = format!(
            "<score-timewise><part-list><score-part id='P1'><part-name>Violine</part-name>\
             </score-part></part-list><measure number='1'><part id='P1'>{attributes}{}</part>\
             </measure><measure number='2'><part id='P1'>{}</part></measure></score-timewise>",
            bar("C"),
            bar("D")
        );
        let plain = file(&format!(
            "<measure number='1'>{attributes}{}</measure><measure number='2'>{}</measure>",
            bar("C"),
            bar("D")
        ));
        let (mut a, mut b) = (load(&timewise).0, load(&plain).0);
        assert_eq!(events(&mut a), events(&mut b));
        let text = export(a.session.document()).unwrap();
        let base = std::env::temp_dir().join(format!("velin-{}", id().unwrap()));
        for kind in ["mxl", "musicxml"] {
            let path = base.with_extension(kind);
            velin_format::xml::write_music_xml(&path, &text).unwrap();
            let zipped = std::fs::read(&path).unwrap().starts_with(b"PK");
            assert_eq!(zipped, kind == "mxl");
            let mut back = import(&velin_format::xml::read_music_xml(&path).unwrap())
                .unwrap()
                .0;
            assert_eq!(events(&mut back), events(&mut b));
            std::fs::remove_file(path).unwrap();
        }
    }
    /// Ein Klavier mit nur einer Zeile wurde früher zur Violine.
    #[test]
    fn one_staff_of_a_piano_stays_a_piano() {
        let read = |name: &str| {
            let text = format!(
                "<score-partwise><part-list><score-part id='P1'><part-name>{name}</part-name>\
                </score-part></part-list><part id='P1'><measure number='1'><attributes>\
                <divisions>1</divisions></attributes><note><pitch><step>C</step>\
                <octave>4</octave></pitch><duration>4</duration></note></measure></part>\
                </score-partwise>"
            );
            let source = velin_format::xml::parse(&text).unwrap();
            let (e, _) = import(&source).unwrap();
            let part = &e.session.document().scores[0].instruments[0];
            (part.profile_id.clone(), part.staves.len())
        };
        assert_eq!(read("Klavier"), ("piano".into(), 1));
        assert_eq!(read("Harfe"), ("harp".into(), 1));
        assert_eq!(read("Violine"), ("violin".into(), 1));
        assert_eq!(read("Unbekannt"), ("violin".into(), 1));
    }
    #[test]
    fn gaps_are_reported_and_bad_files_refused() {
        let source = file(&format!(
            "<measure number='1'><attributes><divisions>10</divisions></attributes>\
             <note><grace/><unpitched/></note>{}{}</measure>",
            tone("C", 5, 8, ""),
            tone("D", 5, 32, "")
        ));
        let (_, report) = load(&source);
        assert!(report.contains(&"Vorschlagsnoten: 1".to_owned()));
        assert!(
            report.iter().any(|r| r.starts_with("Töne in nicht")),
            "{report:?}"
        );
        for bad in ["<opus/>", "<score-partwise/>", "<score-timewise/>"] {
            assert!(import(&velin_format::xml::parse(bad).unwrap()).is_err());
        }
    }
}
