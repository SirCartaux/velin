//! Guitar Pro 6 bis 8: GPX und GP. Beide enthalten dieselbe Art von XML, die
//! ältere Fassung in einem eigenen gepackten Behälter.
use super::gp::{bend, sing};
use super::song::{Bar, Beat, Bend, Jump, Lane, Line, Note, Part, Song, Value};
use crate::xml::{Node, parse};
use std::collections::HashMap;
use std::io::Read as _;

type Read<T> = Result<T, String>;
const BROKEN: &str = "Die Guitar-Pro-Datei ist beschädigt.";
/// Größe, ab der ein Behälter nicht mehr glaubhaft ist.
const MOST: usize = 1 << 28;

pub(super) fn is(data: &[u8]) -> bool {
    data.starts_with(b"BCFZ") || data.starts_with(b"BCFS")
}
/// Liest den Behälter von Guitar Pro 6.
pub(super) fn read_packed(data: &[u8]) -> Read<Song> {
    let plain;
    let body = if data.starts_with(b"BCFZ") {
        plain = unpack(data.get(4..).ok_or(BROKEN)?)?;
        plain.strip_prefix(b"BCFS").ok_or(BROKEN)?
    } else {
        &data[4..]
    };
    let text = file(body, "score.gpif").ok_or(BROKEN)?;
    read(&String::from_utf8_lossy(&text))
}
/// Liest `score.gpif` aus dem ZIP von Guitar Pro 7 und 8, falls vorhanden.
pub(super) fn read_zip(data: &[u8]) -> Option<Read<Song>> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(data)).ok()?;
    let own = zip.by_name("Content/score.gpif").ok()?;
    let mut text = Vec::new();
    let all = own.take(MOST as u64).read_to_end(&mut text);
    Some(match all {
        Ok(_) => read(&String::from_utf8_lossy(&text)),
        Err(error) => Err(error.to_string()),
    })
}
struct Bits<'a> {
    data: &'a [u8],
    at: usize,
}
impl Bits<'_> {
    fn one(&mut self) -> Option<usize> {
        let byte = self.data.get(self.at / 8)?;
        let own = byte >> (7 - self.at % 8) & 1;
        self.at += 1;
        Some(usize::from(own))
    }
    fn up(&mut self, count: usize) -> Option<usize> {
        (0..count).try_fold(0, |all, _| Some(all << 1 | self.one()?))
    }
    fn down(&mut self, count: usize) -> Option<usize> {
        (0..count).try_fold(0, |all, i| Some(all | self.one()? << i))
    }
}
fn unpack(data: &[u8]) -> Read<Vec<u8>> {
    let head = data.get(..4).ok_or(BROKEN)?;
    let long = u32::from_le_bytes([head[0], head[1], head[2], head[3]]) as usize;
    if long > MOST {
        return Err(BROKEN.into());
    }
    let mut bits = Bits {
        data: &data[4..],
        at: 0,
    };
    let mut out: Vec<u8> = Vec::new();
    while out.len() < long {
        let Some(copies) = bits.one() else { break };
        if copies == 1 {
            let width = bits.up(4);
            let Some(width) = width else { break };
            let (Some(back), Some(size)) = (bits.down(width), bits.down(width)) else {
                break;
            };
            let from = out.len().checked_sub(back).ok_or(BROKEN)?;
            for i in 0..size.min(back) {
                out.push(out[from + i]);
            }
        } else {
            let Some(size) = bits.down(2) else { break };
            for _ in 0..size {
                let Some(byte) = bits.up(8) else { break };
                out.push(byte as u8);
            }
        }
    }
    Ok(out)
}
/// Eine Datei aus dem Behälter mit Blöcken zu 4096 Bytes.
fn file(data: &[u8], wanted: &str) -> Option<Vec<u8>> {
    const BLOCK: usize = 0x1000;
    let number = |at: usize| {
        let own = data.get(at..at + 4)?;
        Some(u32::from_le_bytes([own[0], own[1], own[2], own[3]]) as usize)
    };
    for at in (BLOCK..data.len()).step_by(BLOCK) {
        if number(at) != Some(2) {
            continue;
        }
        let name = data.get(at + 4..at + 4 + 127)?;
        let name = name.split(|b| *b == 0).next()?;
        if name != wanted.as_bytes() {
            continue;
        }
        let size = number(at + 0x8c)?;
        let mut out = Vec::new();
        for i in 0..(BLOCK - 0x94) / 4 {
            let block = number(at + 0x94 + 4 * i)?;
            if block == 0 {
                break;
            }
            let from = block.checked_mul(BLOCK)?;
            out.extend_from_slice(data.get(from..(from + BLOCK).min(data.len()))?);
        }
        out.truncate(size);
        return Some(out);
    }
    None
}

type Table<'a> = HashMap<&'a str, &'a Node>;
fn table<'a>(root: &'a Node, name: &str) -> Table<'a> {
    let own = root.child(name).into_iter().flat_map(|n| &n.children);
    own.filter_map(|n| Some((n.attribute("id")?, n))).collect()
}
fn list(text: &str) -> impl Iterator<Item = &str> {
    text.split_whitespace()
}
fn property<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let mut all = node.all("Properties").flat_map(|p| &p.children);
    all.find(|p| p.attribute("name") == Some(name))
}
fn number(node: &Node, name: &str) -> Option<f64> {
    property(node, name)?
        .children
        .first()?
        .text()
        .trim()
        .parse()
        .ok()
}
fn enabled(node: &Node, name: &str) -> bool {
    property(node, name).is_some_and(|p| p.child("Enable").is_some())
}
/// Stufe, Alteration und Oktave einer ausgeschriebenen Tonhöhe.
fn pitch(node: &Node, name: &str) -> Option<(u8, i8, i8)> {
    let own = property(node, name)?.child("Pitch")?;
    let step = "CDEFGAB".find(own.value("Step")?.trim())? as u8;
    let alter = match own.child("Accidental").map_or("", |a| a.text().trim()) {
        "bb" => -2,
        "b" => -1,
        "#" => 1,
        "x" | "##" => 2,
        _ => 0,
    };
    Some((step, alter, own.number("Octave")?))
}
fn key_of((step, alter, octave): (u8, i8, i8)) -> i32 {
    let step = [0, 2, 4, 5, 7, 9, 11][usize::from(step) % 7];
    12 * (i32::from(octave) + 1) + step + i32::from(alter)
}

struct Row {
    part: usize,
    staff: usize,
    /// Saiten ab der tiefsten.
    open: Vec<u8>,
    capo: u8,
}
struct Reader<'a> {
    voices: Table<'a>,
    beats: Table<'a>,
    notes: Table<'a>,
    rhythms: Table<'a>,
    song: Song,
    /// Tasten der Schläge je Instrument nach ihrer Nummer.
    kits: Vec<Vec<u8>>,
    /// Griffe je Instrument nach ihrer Kennung.
    grips: Vec<HashMap<String, (String, Vec<i8>)>>,
}
fn read(text: &str) -> Read<Song> {
    let root = parse(text.trim_start_matches('\u{feff}').trim_end_matches('\0'))?;
    if root.name != "GPIF" {
        return Err(BROKEN.into());
    }
    let mut own = Reader {
        voices: table(&root, "Voices"),
        beats: table(&root, "Beats"),
        notes: table(&root, "Notes"),
        rhythms: table(&root, "Rhythms"),
        song: Song::default(),
        kits: Vec::new(),
        grips: Vec::new(),
    };
    own.head(&root);
    let rows = own.tracks(&root)?;
    own.bars(&root, &rows)?;
    own.automations(&root);
    own.lyrics(&root);
    Ok(own.song)
}
impl Reader<'_> {
    fn head(&mut self, root: &Node) {
        let text = |name: &str| {
            let own = root.child("Score").and_then(|s| s.child(name));
            own.map_or(String::new(), |n| n.text().trim().to_owned())
        };
        let first = |names: &[&str]| {
            let mut all = names.iter().map(|n| text(n));
            all.find(|t| !t.is_empty()).unwrap_or_default()
        };
        self.song.title = text("Title");
        self.song.subtitle = first(&["SubTitle", "Album"]);
        self.song.composer = first(&["Music", "WordsAndMusic", "Artist"]);
        self.song.lyricist = text("Words");
        self.song.rights = text("Copyright");
        let master = root.child("MasterTrack");
        self.song.pickup = master.is_some_and(|m| m.child("Anacrusis").is_some());
    }
    fn tracks(&mut self, root: &Node) -> Read<Vec<Row>> {
        let mut rows = Vec::new();
        let all = root.child("Tracks").ok_or(BROKEN)?;
        for track in all.all("Track") {
            let text = |name: &str| track.child(name).map_or("", |n| n.text().trim()).to_owned();
            let midi = track.child("GeneralMidi");
            let sound = track
                .child("Sounds")
                .and_then(|s| s.child("Sound"))
                .and_then(|s| s.child("MIDI"));
            let program = midi.or(sound).and_then(|m| m.number::<u8>("Program"));
            let channel = midi.or_else(|| track.child("MidiConnection"));
            let channel = channel.and_then(|m| m.number::<u8>("PrimaryChannel"));
            let set = track.child("InstrumentSet");
            let kind = set.and_then(|s| s.value("Type")).unwrap_or("");
            let table = midi.and_then(|m| m.attribute("table"));
            let named = ["drumKit", "percussion"].contains(&kind);
            let drums = named || table == Some("Percussion") || channel == Some(9);
            let transpose = track.child("Transpose");
            let octave = transpose.and_then(|t| t.number::<i8>("Octave"));
            let chromatic = transpose.and_then(|t| t.number::<i8>("Chromatic"));
            let old = track.child("PartSounding");
            let old = old.and_then(|p| p.number::<i8>("TranspositionPitch"));
            let sounds = match (octave, chromatic) {
                (None, None) => old.unwrap_or_else(|| {
                    let plucked = program.is_some_and(|p| (24..40).contains(&p));
                    if plucked { -12 } else { 0 }
                }),
                (octave, chromatic) => octave.unwrap_or(0) * 12 + chromatic.unwrap_or(0),
            };
            let staves: Vec<&Node> = match track.child("Staves") {
                Some(own) => own.all("Staff").collect(),
                None => {
                    let own = track.child("Instrument");
                    let own = own.and_then(|i| i.attribute("ref")).unwrap_or("");
                    let double = own.ends_with("-gs") || own.starts_with('2');
                    vec![track; if double { 2 } else { 1 }]
                }
            };
            let part = self.song.parts.len();
            let mut grips = HashMap::new();
            for (staff, own) in staves.iter().enumerate() {
                let tuning = property(own, "Tuning").and_then(|t| t.child("Pitches"));
                let open = tuning.map_or("", |t| t.text());
                let open: Vec<u8> = list(open).filter_map(|t| t.parse().ok()).collect();
                let capo = number(own, "CapoFret").unwrap_or(0.) as u8;
                collect(own, &mut grips);
                rows.push(Row {
                    part,
                    staff,
                    open,
                    capo: capo.min(12),
                });
            }
            let first = &rows[rows.len() - staves.len()];
            let mut strings = first.open.clone();
            strings.reverse();
            let kit = set.map_or_else(Vec::new, |s| {
                let elements = s
                    .child("Elements")
                    .into_iter()
                    .flat_map(|e| e.all("Element"));
                let own = elements.filter_map(|e| e.child("Articulations"));
                own.flat_map(|a| a.all("Articulation"))
                    .map(|a| a.number("OutputMidiNumber").unwrap_or(38))
                    .collect()
            });
            self.kits.push(kit);
            self.grips.push(grips);
            self.song.parts.push(Part {
                name: text("Name"),
                short: text("ShortName"),
                program,
                drums,
                strings: if drums || staves.len() > 1 {
                    Vec::new()
                } else {
                    strings
                },
                capo: if drums { 0 } else { first.capo },
                sounds: if drums { 0 } else { sounds },
                clefs: vec![('G', 2, 0); staves.len()],
                ..Part::default()
            });
        }
        if self.song.parts.is_empty() {
            return Err("Die Datei enthält keine Spuren.".into());
        }
        Ok(rows)
    }
    fn bars(&mut self, root: &Node, rows: &[Row]) -> Read<()> {
        let bars = table(root, "Bars");
        let master = root.child("MasterBars").ok_or(BROKEN)?;
        let mut clefs = vec![None; rows.len()];
        for (index, own) in master.all("MasterBar").enumerate() {
            self.master(own);
            for part in &mut self.song.parts {
                part.bars.push(Vec::new());
            }
            let ids = own.child("Bars").map_or("", |b| b.text());
            for (row, id) in rows.iter().zip(list(ids)) {
                let Some(bar) = bars.get(id) else { continue };
                let clef = match bar.child("Clef").map_or("", |c| c.text().trim()) {
                    "F4" => ('F', 4, 0),
                    "C3" => ('C', 3, 0),
                    "C4" => ('C', 4, 0),
                    _ => ('G', 2, 0),
                };
                let place = &mut clefs[self.song.parts[..row.part]
                    .iter()
                    .map(|p| p.clefs.len())
                    .sum::<usize>()
                    + row.staff];
                let changed = place.replace(clef) != Some(clef);
                if index == 0 {
                    self.song.parts[row.part].clefs[row.staff] = clef;
                }
                let mut lanes = self.lanes(bar, row);
                let same = bar.child("SimileMark").map_or("", |s| s.text().trim());
                let silent = lanes
                    .iter()
                    .flat_map(|l| &l.beats)
                    .all(|b| b.notes.is_empty());
                let count = match same {
                    "Simple" => 1,
                    "FirstOfDouble" => 2,
                    _ => 0,
                };
                if count > 0 && silent && index >= usize::from(count) {
                    self.song.parts[row.part].again.insert(index, count);
                }
                if index > 0
                    && changed
                    && let Some(first) = lanes.first_mut()
                {
                    first.clef = Some(clef);
                }
                let lifted = octaves(bar);
                for beat in lanes.iter_mut().flat_map(|l| &mut l.beats) {
                    if beat.ottava == 0 {
                        beat.ottava = lifted;
                    }
                }
                self.song.parts[row.part].bars[index].append(&mut lanes);
            }
            self.fermatas(own, index);
        }
        Ok(())
    }
    fn master(&mut self, own: &Node) {
        let old = self.song.bars.last().cloned().unwrap_or_default();
        let mut bar = Bar {
            meter: old.meter,
            key: old.key,
            minor: old.minor,
            ..Bar::default()
        };
        if let Some(key) = own.child("Key") {
            let count = key.number::<i8>("AccidentalCount");
            bar.key = count.unwrap_or(0).clamp(-7, 7);
            bar.minor = key.value("Mode").is_some_and(|m| m.trim() == "Minor");
        }
        if let Some((over, under)) = own.value("Time").and_then(|t| t.split_once('/'))
            && let (Ok(over), Ok(under)) = (over.trim().parse(), under.trim().parse())
        {
            bar.meter = (over, under);
        }
        if let Some(repeat) = own.child("Repeat") {
            bar.open = repeat.attribute("start") == Some("true");
            if repeat.attribute("end") == Some("true") {
                let count = repeat.attribute("count").and_then(|c| c.parse().ok());
                bar.close = count.unwrap_or(2).max(2);
            }
        }
        for own in list(own.child("AlternateEndings").map_or("", |a| a.text())) {
            if let Ok(own @ 1..=16) = own.parse::<u32>() {
                bar.ending |= 1 << (own - 1);
            }
        }
        if own.child("DoubleBar").is_some() {
            bar.line = Some(Line::Double);
        }
        if let Some(section) = own.child("Section") {
            let text = |name| section.child(name).map_or("", |n| n.text().trim());
            bar.section = [text("Letter"), text("Text")].join(" ").trim().to_owned();
        }
        let feel = own.child("TripletFeel").map_or("", |t| t.text().trim());
        if !feel.is_empty() && feel != "NoTripletFeel" && self.song.bars.is_empty() {
            bar.words.push(
                if feel.contains("16") {
                    "Swing 16"
                } else {
                    "Swing"
                }
                .into(),
            );
        }
        for sign in own
            .child("Directions")
            .into_iter()
            .flat_map(|d| &d.children)
        {
            let own = match sign.text().trim() {
                "Coda" | "DoubleCoda" => Jump::Coda,
                "Segno" | "SegnoSegno" => Jump::Segno,
                "Fine" => Jump::Fine,
                "DaCoda" | "DaDoubleCoda" => Jump::ToCoda,
                own if own.starts_with("DaCapo") => Jump::DaCapo,
                own if own.starts_with("DaSegno") => Jump::DalSegno,
                _ => continue,
            };
            if !bar.jumps.contains(&own) {
                bar.jumps.push(own);
            }
        }
        self.song.bars.push(bar);
    }
    fn fermatas(&mut self, own: &Node, index: usize) {
        let quarters = self.song.bars[index].quarters();
        for fermata in own
            .child("Fermatas")
            .into_iter()
            .flat_map(|f| f.all("Fermata"))
        {
            let offset = fermata.value("Offset").and_then(|o| o.split_once('/'));
            let offset = offset.and_then(|(a, b)| {
                let (a, b): (f64, f64) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
                (b > 0.).then_some(a / b * quarters)
            });
            let wanted = offset.unwrap_or(0.);
            for part in &mut self.song.parts {
                for lane in part.bars[index].iter_mut().take(1) {
                    let mut at = 0.;
                    for beat in &mut lane.beats {
                        let next = at + beat.value.quarters();
                        if wanted >= at - 1e-6 && wanted < next - 1e-6 {
                            beat.fermata = true;
                        }
                        at = next;
                    }
                }
            }
        }
    }
    fn lanes(&mut self, bar: &Node, row: &Row) -> Vec<Lane> {
        let mut lanes = Vec::new();
        for id in list(bar.child("Voices").map_or("", |v| v.text())) {
            let Some(voice) = self.voices.get(id).copied() else {
                continue;
            };
            let mut lane = Lane {
                staff: row.staff,
                ..Lane::default()
            };
            let mut grace: Vec<Beat> = Vec::new();
            let mut slash = true;
            for id in list(voice.child("Beats").map_or("", |b| b.text())) {
                let Some(node) = self.beats.get(id).copied() else {
                    continue;
                };
                let mut beat = self.beat(node, row);
                if let Some(kind) = node.child("GraceNotes") {
                    slash = kind.text().trim() != "OnBeat";
                    grace.push(beat);
                } else {
                    beat.grace = std::mem::take(&mut grace);
                    beat.slash = slash;
                    lane.beats.push(beat);
                }
            }
            lanes.push(lane);
        }
        lanes
    }
    fn beat(&mut self, node: &Node, row: &Row) -> Beat {
        let text = |name: &str| node.child(name).map_or("", |n| n.text().trim());
        let rhythm = node.child("Rhythm").and_then(|r| r.attribute("ref"));
        let rhythm = rhythm.and_then(|r| self.rhythms.get(r)).copied();
        let mut beat = Beat {
            value: rhythm.map_or_else(Value::default, value),
            text: text("FreeText").to_owned(),
            ..Beat::default()
        };
        let known = ["PPP", "PP", "P", "MP", "MF", "F", "FF", "FFF"];
        let names = ["ppp", "pp", "p", "mp", "mf", "f", "ff", "fff"];
        if let Some(i) = known.iter().position(|k| *k == text("Dynamic")) {
            beat.dynamic = names[i];
        }
        if let Some((name, grip)) = self.grips[row.part].get(text("Chord")) {
            beat.chord.clone_from(name);
            beat.grip.clone_from(grip);
        }
        beat.ottava = octaves(node);
        beat.wedge = match text("Hairpin") {
            "Crescendo" => Some(true),
            "Decrescendo" => Some(false),
            _ => None,
        };
        beat.tremolo = match text("Tremolo") {
            "1/2" => 1,
            "1/4" => 2,
            "1/8" => 3,
            _ => 0,
        };
        let brush = property(node, "Brush").and_then(|b| b.children.first());
        beat.rolled = match (text("Arpeggio"), brush.map(|b| b.text().trim())) {
            ("Up", _) | (_, Some("Down")) => Some(true),
            ("Down", _) | (_, Some("Up")) => Some(false),
            _ => None,
        };
        let pick = property(node, "PickStroke").and_then(|b| b.children.first());
        beat.stroke = match pick.map(|p| p.text().trim()) {
            Some("Down") => Some(true),
            Some("Up") => Some(false),
            _ => None,
        };
        let more = [
            (enabled(node, "Slapped"), "S"),
            (enabled(node, "Popped"), "P"),
            (text("Fadding") == "FadeIn", "Fade in"),
            (text("Fadding") == "FadeOut", "Fade out"),
            (text("Fadding") == "VolumeSwell", "Volume swell"),
            (text("Wah") == "Open", "Wah o"),
            (text("Wah") == "Closed", "Wah +"),
            (property(node, "Rasgueado").is_some(), "Rasg."),
        ];
        for (_, word) in more.iter().filter(|m| m.0) {
            beat.text = [beat.text.trim(), word].join(" ").trim().to_owned();
        }
        let lines = node.child("Lyrics").into_iter().flat_map(|l| l.all("Line"));
        beat.lyric = lines
            .map(|l| {
                let own = l.text().trim();
                let word = own.trim_end_matches('-');
                (word.replace('+', " "), own.len() > word.len())
            })
            .collect();
        let dive = whammy(node);
        let shake = property(node, "VibratoWTremBar").is_some();
        for id in list(text("Notes")) {
            let Some(own) = self.notes.get(id).copied() else {
                continue;
            };
            let mut note = self.note(own, row);
            if enabled(own, "Tapped") {
                beat.text = "T".into();
            }
            note.bend = note.bend.or(dive);
            note.shake |= shake;
            beat.notes.push(note);
        }
        beat
    }
    fn note(&mut self, node: &Node, row: &Row) -> Note {
        let part = &self.song.parts[row.part];
        let text = |name: &str| node.child(name).map_or("", |n| n.text().trim());
        let string = number(node, "String").map(|s| s as usize);
        let fret = number(node, "Fret").map(|f| f as u8);
        let mut note = Note::default();
        if part.drums {
            let sort = node.number::<i32>("InstrumentArticulation");
            let sort = sort.and_then(|s| usize::try_from(s).ok());
            let element = number(node, "Element").map(|e| e as u8);
            let variation = number(node, "Variation").map_or(0, |v| v as u8);
            let midi = number(node, "Midi").map(|m| m as u8).filter(|m| *m > 0);
            note.key = sort
                .and_then(|s| self.kits[row.part].get(s).copied())
                .or_else(|| element.map(|e| kit(e, variation)))
                .or(midi)
                .or(fret.filter(|f| *f > 0))
                .unwrap_or(38)
                .min(127);
        } else {
            let open = string.and_then(|s| row.open.get(s));
            let place = open.zip(fret);
            let spelled = pitch(node, "ConcertPitch");
            let tone = number(node, "Tone").zip(number(node, "Octave"));
            let key = place
                .map(|(open, fret)| i32::from(*open) + i32::from(fret) + i32::from(row.capo))
                .or_else(|| number(node, "Midi").map(|m| m as i32))
                .or_else(|| spelled.map(key_of))
                .or_else(|| {
                    let (tone, octave) = tone?;
                    Some(12 * octave as i32 + tone as i32)
                });
            note.key = key.unwrap_or(60).clamp(0, 127) as u8;
            if let (Some(string), Some((_, fret))) = (string, place) {
                let string = row.open.len() - string;
                note.place = Some((string as u8, fret));
            }
            // Die Schreibweise der Datei gilt, wenn sie zum Klang passt.
            let written = i32::from(note.key) - i32::from(part.sounds);
            note.spelled = pitch(node, "TransposedPitch").filter(|p| key_of(*p) == written);
        }
        let tie = node.child("Tie").and_then(|t| t.attribute("destination"));
        note.tied = tie == Some("true");
        note.ghost = text("AntiAccent") == "Normal";
        note.dead = enabled(node, "Muted");
        note.mute = enabled(node, "PalmMuted");
        note.ring = node.child("LetRing").is_some();
        note.shake = ["Wide", "Slight"].contains(&text("Vibrato"));
        note.hammer = enabled(node, "HopoOrigin");
        let accent = text("Accent").parse::<u8>().unwrap_or(0);
        for (bit, name) in [
            (1, "staccato"),
            (4, "strong-accent"),
            (8, "accent"),
            (16, "tenuto"),
        ] {
            if accent & bit != 0 {
                note.signs.push(name);
            }
        }
        if property(node, "HarmonicType").is_some() || enabled(node, "Harmonic") {
            note.signs.push("harmonic");
        }
        if node.child("Trill").is_some() {
            note.signs.push("trill-mark");
        }
        match text("Ornament") {
            "UpperMordent" => note.signs.push("inverted-mordent"),
            "LowerMordent" => note.signs.push("mordent"),
            "Turn" => note.signs.push("turn"),
            "InvertedTurn" => note.signs.push("inverted-turn"),
            _ => {}
        }
        note.finger = match text("LeftFingering") {
            "Open" => Some(0),
            "I" => Some(1),
            "M" => Some(2),
            "A" => Some(3),
            "C" => Some(4),
            _ => None,
        };
        let pluck = text("RightFingering").to_lowercase();
        note.pluck = pluck.chars().next().filter(|c| "pimac".contains(*c));
        let slide = number(node, "Slide").unwrap_or(0.) as u8;
        note.slide = slide & 3 != 0;
        if slide & !3 != 0 {
            self.song.lost.add("Rutscher ohne Zielton");
        }
        if enabled(node, "Bended") {
            let own = |name| number(node, name).unwrap_or(0.) / 50.;
            let points = [
                (0., own("BendOriginValue")),
                (0.5, own("BendMiddleValue")),
                (1., own("BendDestinationValue")),
            ];
            note.bend = bend(&points, false);
        }
        note
    }
    fn automations(&mut self, root: &Node) {
        let own = root
            .child("MasterTrack")
            .and_then(|m| m.child("Automations"));
        for own in own.into_iter().flat_map(|a| a.all("Automation")) {
            if own.value("Type").map(str::trim) != Some("Tempo") {
                continue;
            }
            let mut value = list(own.child("Value").map_or("", |v| v.text()));
            let Some(tempo) = value.next().and_then(|v| v.parse::<f64>().ok()) else {
                continue;
            };
            let unit = match value.next() {
                Some("1") => 0.5,
                Some("3") => 1.5,
                Some("4") => 2.,
                Some("5") => 3.,
                _ => 1.,
            };
            let bar: usize = own.number("Bar").unwrap_or(0);
            let at: f64 = own.number("Position").unwrap_or(0.);
            let text = own.child("Text").map_or("", |t| t.text().trim());
            if let Some(bar) = self.song.bars.get_mut(bar) {
                let at = at.clamp(0., 0.999) * bar.quarters();
                bar.tempo.push((at, tempo * unit, text.to_owned()));
            }
        }
        // Ohne Angabe spielt Guitar Pro mit 120 Vierteln.
        if let Some(first) = self.song.bars.first_mut()
            && first.tempo.is_empty()
        {
            first.tempo.push((0., 120., String::new()));
        }
    }
    /// Liedtext der Spur, falls er nicht schon an den Einsätzen steht.
    fn lyrics(&mut self, root: &Node) {
        let tracks = root
            .child("Tracks")
            .into_iter()
            .flat_map(|t| t.all("Track"));
        for (track, part) in tracks.zip(&mut self.song.parts) {
            let mut beats = part.bars.iter().flatten().flat_map(|l| &l.beats);
            if beats.any(|b| b.lyric.iter().any(|l| !l.0.is_empty())) {
                continue;
            }
            let lines = track
                .child("Lyrics")
                .into_iter()
                .flat_map(|l| l.all("Line"));
            for (verse, line) in lines.enumerate() {
                let text = line.child("Text").map_or("", |t| t.text());
                if !text.trim().is_empty() {
                    sing(part, verse, line.number("Offset").unwrap_or(0), text);
                }
            }
        }
    }
}
/// Oktavierung eines Takts oder Einsatzes.
fn octaves(node: &Node) -> i8 {
    match node.child("Ottavia").map_or("", |o| o.text().trim()) {
        "8va" => 1,
        "15ma" => 2,
        "8vb" => -1,
        "15mb" => -2,
        _ => 0,
    }
}
fn value(node: &Node) -> Value {
    let base = match node.child("NoteValue").map_or("", |n| n.text().trim()) {
        "Whole" => 0,
        "Half" => 1,
        "Eighth" => 3,
        "16th" => 4,
        "32nd" => 5,
        "64th" => 6,
        "128th" => 7,
        "256th" => 8,
        _ => 2,
    };
    let dots = node
        .child("AugmentationDot")
        .and_then(|d| d.attribute("count"));
    let ratio = node.child("PrimaryTuplet").and_then(|t| {
        let own = |name| {
            t.attribute(name)?
                .trim()
                .parse::<u8>()
                .ok()
                .filter(|n| *n > 0)
        };
        Some((own("num")?, own("den")?))
    });
    Value {
        base,
        dots: dots.and_then(|d| d.parse().ok()).unwrap_or(0),
        ratio: ratio.unwrap_or((1, 1)),
    }
}
/// Hebel eines Einsatzes. Fassung 6 schreibt Eigenschaften, ab 7 ein Element.
fn whammy(node: &Node) -> Option<(Bend, f64)> {
    let points = if let Some(own) = node.child("Whammy") {
        let value = |name| {
            let own = own.attribute(name).and_then(|v| v.parse::<f64>().ok());
            own.unwrap_or(0.) / 50.
        };
        ["originValue", "middleValue", "destinationValue"].map(value)
    } else if enabled(node, "WhammyBar") {
        let value = |name| number(node, name).unwrap_or(0.) / 50.;
        [
            "WhammyBarOriginValue",
            "WhammyBarMiddleValue",
            "WhammyBarDestinationValue",
        ]
        .map(value)
    } else {
        return None;
    };
    bend(&[(0., points[0]), (0.5, points[1]), (1., points[2])], true)
}
/// Griffe der Sammlung eines Instruments.
fn collect(node: &Node, all: &mut HashMap<String, (String, Vec<i8>)>) {
    for name in ["DiagramCollection", "DiagramWorkingSet", "ChordCollection"] {
        let items = property(node, name).and_then(|p| p.child("Items"));
        for item in items.into_iter().flat_map(|i| i.all("Item")) {
            let (Some(id), Some(title)) = (item.attribute("id"), item.attribute("name")) else {
                continue;
            };
            let mut grip = Vec::new();
            if let Some(own) = item.child("Diagram") {
                let read = |name| own.attribute(name).and_then(|v| v.parse::<i8>().ok());
                let base = read("baseFret").unwrap_or(0);
                let count = read("stringCount").unwrap_or(6).clamp(0, 12);
                grip = vec![-1; count as usize];
                for fret in own.all("Fret") {
                    let read = |name| fret.attribute(name).and_then(|v| v.parse::<i8>().ok());
                    if let (Some(string), Some(fret)) = (read("string"), read("fret"))
                        && let Some(at) = (count - 1).checked_sub(string)
                        && let Some(own) = usize::try_from(at).ok().and_then(|a| grip.get_mut(a))
                    {
                        *own = if fret > 0 { fret + base } else { fret };
                    }
                }
            }
            all.entry(id.to_owned())
                .or_insert_with(|| (title.to_owned(), grip));
        }
    }
}
/// Schläge von Guitar Pro 6 als Taste nach General MIDI.
const fn kit(element: u8, variation: u8) -> u8 {
    match (element, variation) {
        (0, _) => 36,
        (1, 1 | 2) => 37,
        (1, _) => 38,
        (2..=4, _) => 56,
        (5, _) => 41,
        (6, _) => 43,
        (7, _) => 45,
        (8, _) => 47,
        (9, _) => 48,
        (10, 0) => 42,
        (10, _) => 46,
        (11, _) => 44,
        (12, _) => 49,
        (13, _) => 57,
        (14, _) => 55,
        (15, 1) => 59,
        (15, 2) => 53,
        (15, _) => 51,
        (16, _) => 52,
        _ => 38,
    }
}
