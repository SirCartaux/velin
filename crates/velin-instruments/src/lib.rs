//! # velin-instruments
//!
//! **Instrumentenkatalog und Besetzungsdaten**
//!
//! Verantwortung: stabile Instrumentprofile, Familien, Suchnamen, Schlüssel,
//! Transposition, Tonumfang und Besetzungsvorlagen. Die Kennungen stammen aus
//! `Inventar.tsv`, die Angaben stehen in `catalog.tsv`. Gleiche Varianten
//! teilen sich dort eine Zeile.
//!
//! Grenzen: keine Darstellung und keine Audiosteuerung.

#![forbid(unsafe_code)]

use std::sync::LazyLock;

/// Familien in der Reihenfolge einer Orchesterpartitur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Family {
    /// Holzbläser.
    Woodwind,
    /// Blechbläser.
    Brass,
    /// Stabspiele.
    Percussion,
    /// Zupfinstrumente.
    Plucked,
    /// Tasteninstrumente.
    Keyboard,
    /// Gesang.
    Voice,
    /// Streicher.
    Strings,
}

impl Family {
    /// Name der Gruppe auf Deutsch und Englisch.
    #[must_use]
    pub const fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::Woodwind => ("Holzbläser", "Woodwinds"),
            Self::Brass => ("Blechbläser", "Brass"),
            Self::Percussion => ("Schlagwerk", "Percussion"),
            Self::Plucked => ("Zupfinstrumente", "Plucked strings"),
            Self::Keyboard => ("Tasteninstrumente", "Keyboards"),
            Self::Voice => ("Gesang", "Voices"),
            Self::Strings => ("Streicher", "Strings"),
        }
    }
}

/// Schlüssel einer Notenzeile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaffClef {
    /// Violinschlüssel.
    Treble,
    /// Violinschlüssel, eine Oktave tiefer klingend.
    TrebleDown,
    /// Altschlüssel.
    Alto,
    /// Tenorschlüssel.
    Tenor,
    /// Sopranschlüssel.
    Soprano,
    /// Mezzosopranschlüssel.
    Mezzo,
    /// Baritonschlüssel mit c auf der obersten Linie.
    Baritone,
    /// Bassschlüssel.
    Bass,
    /// Schlagzeugschlüssel auf fünf Linien.
    Drums,
    /// Schlagzeugschlüssel auf einer Linie.
    Line,
    /// Tabulatur mit einer Linie je Saite.
    Tab,
}

/// Unveränderliche Angaben eines Instruments.
#[derive(Debug)]
pub struct Profile {
    /// Stabile Kennung aus dem Inventar.
    pub id: &'static str,
    /// Weitere Kennungen für dieselben Angaben.
    pub also: Vec<&'static str>,
    /// Familie für Reihenfolge und Klammer.
    pub family: Family,
    /// Langer Name.
    pub name: &'static str,
    /// Kurzer Name.
    pub short: &'static str,
    /// Weitere Suchnamen, durch `|` getrennt.
    pub aliases: &'static str,
    /// Zeilen von oben nach unten.
    pub staves: Vec<StaffClef>,
    /// Tonstufen und Halbtöne von geschrieben nach klingend.
    pub transposition: (i16, i16),
    /// Bequemer klingender Umfang als MIDI-Tonhöhen.
    pub comfortable: (u8, u8),
    /// Erweiterter klingender Umfang als MIDI-Tonhöhen.
    pub extended: (u8, u8),
    /// Englischer langer und kurzer Name.
    english: (&'static str, &'static str),
    /// Klangprogramm nach General MIDI ab null.
    program: u8,
    /// Leere Saiten ab Saite 1.
    strings: Vec<u8>,
    /// Klangkennung in MusicXML, sonst leer.
    pub sound: &'static str,
    /// Schläge eines Instruments ohne feste Tonhöhen.
    beats: Vec<Beat>,
    /// Steht bei der Suche vor selteneren Instrumenten.
    common: bool,
}

/// Alle Profile in Partiturreihenfolge.
pub static PROFILES: LazyLock<Vec<Profile>> = LazyLock::new(|| {
    let rows = include_str!("../catalog.tsv").lines().skip(1);
    rows.map(|row| read(row).expect("Zeile im Katalog"))
        .collect()
});
fn read(row: &'static str) -> Option<Profile> {
    let mut row = row.split('\t');
    let mut next = || row.next();
    let mut ids = next()?.split(' ');
    let family = match next()? {
        "W" => Family::Woodwind,
        "B" => Family::Brass,
        "P" => Family::Percussion,
        "L" => Family::Plucked,
        "K" => Family::Keyboard,
        "V" => Family::Voice,
        "S" => Family::Strings,
        _ => return None,
    };
    let id = ids.next()?;
    let (name, short) = (next()?, next()?);
    let english = (next()?, next()?);
    let aliases = next()?;
    let staves = next()?.split(' ').map(|s| {
        Some(match s {
            "T" => StaffClef::Treble,
            "D" => StaffClef::TrebleDown,
            "A" => StaffClef::Alto,
            "N" => StaffClef::Tenor,
            "S" => StaffClef::Soprano,
            "M" => StaffClef::Mezzo,
            "R" => StaffClef::Baritone,
            "B" => StaffClef::Bass,
            "P5" => StaffClef::Drums,
            "P1" => StaffClef::Line,
            "X" => StaffClef::Tab,
            _ => return None,
        })
    });
    let staves = staves.collect::<Option<_>>()?;
    let (steps, semitones) = next()?.split_once(',')?;
    let transposition = (steps.parse().ok()?, semitones.parse().ok()?);
    let range = |text: &str| {
        let (low, high) = text.split_once('-')?;
        Some((low.parse().ok()?, high.parse().ok()?))
    };
    let (comfortable, extended) = (range(next()?)?, range(next()?)?);
    let program = next()?.parse().ok()?;
    let strings = next()?.split('/').filter(|s| !s.is_empty());
    let strings = strings.map(|s| s.parse().ok()).collect::<Option<_>>()?;
    let sound = next()?;
    let mut beats = match (id, next()?) {
        ("drumset", _) => KIT.to_vec(),
        ("percussion", _) => HANDS.to_vec(),
        (_, own) => strokes(own)?,
    };
    if staves == [StaffClef::Line] {
        // Der Katalog zählt ab der einen Linie. Sie ist die mittlere von fünf.
        beats.iter_mut().for_each(|own| own.position += 4);
    }
    Some(Profile {
        id,
        also: ids.collect(),
        family,
        name,
        short,
        aliases,
        staves,
        transposition,
        comfortable,
        extended,
        english,
        program,
        strings,
        sound,
        beats,
        common: next() == Some("1"),
    })
}
/// Schläge wie `38,37:0:x:Rimclick`: Taste, Platz, Kopf und Name. `@` nennt
/// Tasten der Grundausstattung, `*` steht für alle Klänge.
fn strokes(text: &'static str) -> Option<Vec<Beat>> {
    let plain = |key: u8| beat("Schlag", key, 0, 'o', 1, ' ', 0);
    let mut all: Vec<Beat> = if text == "*" {
        let own = |key: u8| {
            let known = KIT.iter().chain(HANDS).find(|b| b.key == key).copied();
            let kin = || KIT.iter().find(|b| b.key == kin(key)).copied();
            let own = known.or_else(kin).unwrap_or_else(|| plain(key));
            Beat {
                name: drum_name(key),
                key,
                letter: ' ',
                ..own
            }
        };
        (35..=81).map(own).collect()
    } else if let Some(keys) = text.strip_prefix('@') {
        let keys = keys.split(',').map(|k| k.parse::<u8>().ok());
        let own = keys.map(|key| KIT.iter().find(|b| Some(b.key) == key).copied());
        return own.collect();
    } else {
        let own = text.split(',').filter(|s| !s.is_empty()).map(|own| {
            let mut own = own.splitn(4, ':');
            let mut all = plain(own.next()?.parse().ok()?);
            if let Some(position) = own.next() {
                all.position = position.parse().ok()?;
                all.head = own.next()?.chars().next()?;
                all.name = own.next()?;
            }
            Some(all)
        });
        own.collect::<Option<_>>()?
    };
    // Jeder Schlag bekommt einen freien Buchstaben, möglichst aus dem Namen.
    // N gehört dem Notenmodus.
    let mut used = String::new();
    for own in &mut all {
        let letters = own.name.to_uppercase();
        let mut letters = letters.chars().chain('A'..='Z');
        let free = letters.find(|c| c.is_ascii_uppercase() && *c != 'N' && !used.contains(*c));
        own.letter = free.unwrap_or(' ');
        used.extend(free);
    }
    Some(all)
}

/// Eine Besetzung zum schnellen Beginn.
#[derive(Debug)]
pub struct Template {
    /// Stabile Kennung, bei Vorlagen der Referenz deren Pfad.
    pub id: &'static str,
    names: (&'static str, &'static str),
    group: (&'static str, &'static str),
    /// Taktart, leer steht für 4/4. Ohne gedruckte Taktart fehlen auch die
    /// Taktstriche.
    pub meter: &'static str,
    /// Platz unter den häufigen Vorlagen.
    pub common: Option<u8>,
    /// Kennungen der Instrumente in Partiturreihenfolge, siehe [`Seat`].
    pub instruments: Vec<&'static str>,
    /// Besetzung der Referenz als Kennung und Zeilenzahl.
    pub reference: &'static str,
    /// Bewusster Unterschied zur Referenz.
    pub difference: &'static str,
}
impl Template {
    /// Name in der gewählten Sprache.
    #[must_use]
    pub fn name(&self) -> &'static str {
        spoken(self.names)
    }
    /// Gruppe in der gewählten Sprache.
    #[must_use]
    pub fn group(&self) -> &'static str {
        spoken(self.group)
    }
}
fn spoken(names: (&'static str, &'static str)) -> &'static str {
    if SPEAK.get() { names.1 } else { names.0 }
}
/// Ein Platz in einer Vorlage: `id`, `id:T` und `id:B` mit nur einer Zeile in
/// diesem Schlüssel, `id:2` mit den ersten zwei Zeilen, `id+tab` mit
/// gekoppelter Tabulatur.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Seat<'a> {
    /// Kennung des Instruments.
    pub id: &'a str,
    /// Erste Zeile und Zahl der Zeilen, sonst alle.
    pub keep: Option<(usize, usize)>,
    /// Mit gekoppelter Tabulatur.
    pub tab: bool,
}
impl<'a> Seat<'a> {
    /// Liest einen Platz.
    #[must_use]
    pub fn read(text: &'a str) -> Self {
        let (text, tab) = text
            .strip_suffix("+tab")
            .map_or((text, false), |t| (t, true));
        let (id, keep) = text.split_once(':').unwrap_or((text, ""));
        let keep = match keep {
            "T" => Some((0, 1)),
            "B" => Some((1, 1)),
            "2" => Some((0, 2)),
            _ => None,
        };
        Self { id, keep, tab }
    }
}
/// Alle Vorlagen in der Reihenfolge ihrer Gruppen.
pub static TEMPLATES: LazyLock<Vec<Template>> = LazyLock::new(|| {
    let rows = include_str!("../templates.tsv").lines().skip(1);
    let read = |row: &'static str| {
        let own: [&str; 10] = row.split('\t').collect::<Vec<_>>().try_into().ok()?;
        let [
            id,
            group,
            group_en,
            name,
            name_en,
            meter,
            common,
            all,
            reference,
            difference,
        ] = own;
        Some(Template {
            id,
            names: (name, name_en),
            group: (group, group_en),
            meter,
            common: common.parse().ok(),
            instruments: all.split(' ').collect(),
            reference,
            difference,
        })
    };
    rows.map(|row| read(row).expect("Zeile der Vorlagen"))
        .collect()
});

/// Programm der Schlagklänge, hinter den 128 melodischen.
pub const DRUM_PROGRAM: u8 = 128;

/// Ein Schlag der Grundausstattung.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    /// Name in der Oberfläche.
    pub name: &'static str,
    /// Klang und Taste nach General MIDI.
    pub key: u8,
    /// Oberste Linie 0, jeder halbe Abstand abwärts +1.
    pub position: i8,
    /// Kopfform: `o` oval, `x` Kreuz, `c` Kreuz im Kreis, `d` Raute,
    /// `t` Dreieck.
    pub head: char,
    /// Stimme ab eins. Die erste hat Hälse aufwärts, die zweite abwärts.
    pub voice: u8,
    /// Buchstabe der Rechnertastatur.
    pub letter: char,
    /// Schläge derselben Gruppe dämpfen einander, 0 klingt frei aus.
    pub damping: u8,
}
const fn beat(
    name: &'static str,
    key: u8,
    position: i8,
    head: char,
    voice: u8,
    letter: char,
    damping: u8,
) -> Beat {
    Beat {
        name,
        key,
        position,
        head,
        voice,
        letter,
        damping,
    }
}
/// Grundset nach N07, die ersten acht bilden die erste Reihe.
const KIT: &[Beat] = &[
    beat("Bassdrum", 36, 7, 'o', 2, 'B', 0),
    beat("Snare", 38, 3, 'o', 1, 'S', 0),
    beat("Hi-Hat geschlossen", 42, -1, 'x', 1, 'H', 1),
    beat("Hi-Hat offen", 46, -1, 'c', 1, 'O', 1),
    beat("Crash", 49, -2, 'x', 1, 'C', 0),
    beat("Ride", 51, 0, 'x', 1, 'R', 0),
    beat("Tom hoch", 48, 1, 'o', 1, 'T', 0),
    beat("Standtom", 43, 5, 'o', 1, 'F', 0),
    beat("Tom mittel", 47, 2, 'o', 1, 'M', 0),
    beat("Rimclick", 37, 3, 'x', 1, 'K', 0),
    beat("Hi-Hat Fuß", 44, 9, 'x', 2, 'P', 1),
    beat("Ride-Glocke", 53, 0, 'd', 1, 'G', 0),
    beat("Kuhglocke", 56, -3, 't', 1, 'L', 0),
];
/// Handtrommeln und kleines Schlagwerk.
const HANDS: &[Beat] = &[
    beat("Conga hoch", 63, 3, 'o', 1, 'C', 0),
    beat("Conga gedämpft", 62, 3, 'x', 1, 'D', 0),
    beat("Conga tief", 64, 5, 'o', 1, 'V', 0),
    beat("Bongo hoch", 60, 0, 'o', 1, 'B', 0),
    beat("Bongo tief", 61, 1, 'o', 1, 'G', 0),
    beat("Shaker", 70, -1, 'x', 1, 'S', 0),
    beat("Tamburin", 54, -2, 'x', 1, 'T', 0),
    beat("Klatschen", 39, 2, 'x', 1, 'K', 0),
    beat("Kuhglocke", 56, -3, 't', 1, 'L', 0),
    beat("Claves", 75, 4, 'x', 1, 'E', 0),
    beat("Holzblock hoch", 76, 6, 't', 2, 'H', 0),
    beat("Holzblock tief", 77, 7, 't', 2, 'U', 0),
    beat("Triangel offen", 81, -4, 'd', 1, 'O', 1),
    beat("Triangel gedämpft", 80, -4, 'x', 1, 'P', 1),
];
/// Leere Saiten eines Instruments mit Bünden ab Saite 1, sonst nichts.
#[must_use]
pub fn strings(id: &str) -> &'static [u8] {
    profile(id).map_or(&[], |p| &p.strings)
}
/// Schläge eines Profils, bei Instrumenten mit Tonhöhe keine.
#[must_use]
pub fn beats(id: &str) -> &'static [Beat] {
    profile(id).map_or(&[], |p| &p.beats)
}

const DRUM_NAMES: [&str; 47] = [
    "Bassdrum akustisch",
    "Bassdrum",
    "Rimclick",
    "Snare",
    "Klatschen",
    "Snare elektrisch",
    "Standtom tief",
    "Hi-Hat geschlossen",
    "Standtom",
    "Hi-Hat Fuß",
    "Tom tief",
    "Hi-Hat offen",
    "Tom mittel",
    "Tom hoch",
    "Crash",
    "Tom sehr hoch",
    "Ride",
    "China",
    "Ride-Glocke",
    "Tamburin",
    "Splash",
    "Kuhglocke",
    "Crash 2",
    "Vibraslap",
    "Ride 2",
    "Bongo hoch",
    "Bongo tief",
    "Conga gedämpft",
    "Conga hoch",
    "Conga tief",
    "Timbale hoch",
    "Timbale tief",
    "Agogo hoch",
    "Agogo tief",
    "Cabasa",
    "Shaker",
    "Pfeife kurz",
    "Pfeife lang",
    "Guiro kurz",
    "Guiro lang",
    "Claves",
    "Holzblock hoch",
    "Holzblock tief",
    "Cuica gedämpft",
    "Cuica offen",
    "Triangel gedämpft",
    "Triangel offen",
];
thread_local! {
    static SPEAK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Neue Zeilen dieses Fadens tragen englische statt deutscher Namen.
pub fn speak_english(on: bool) {
    SPEAK.set(on);
}
impl Profile {
    /// Name und Kurzname in der gewählten Sprache.
    #[must_use]
    pub fn names(&self) -> (&'static str, &'static str) {
        if SPEAK.get() {
            self.english
        } else {
            (self.name, self.short)
        }
    }
    /// Ob ein Name noch der übliche dieses Instruments ist, in beiden Sprachen.
    #[must_use]
    pub fn goes_by(&self, name: &str) -> bool {
        self.name == name || self.english.0 == name
    }
}
/// Deutscher Name eines Schlagklangs nach General MIDI.
#[must_use]
pub fn drum_name(key: u8) -> &'static str {
    let at = key.checked_sub(35).map(usize::from);
    at.and_then(|at| DRUM_NAMES.get(at))
        .copied()
        .unwrap_or("Schlag")
}
/// Grundschlag, dessen Platz ein verwandter Klang mitbenutzt.
#[must_use]
pub const fn kin(key: u8) -> u8 {
    match key {
        35 => 36,
        40 => 38,
        41 => 43,
        45 => 47,
        50 => 48,
        52 | 55 | 57 => 49,
        59 => 51,
        other => other,
    }
}

/// Übliches Instrument eines Klangprogramms nach General MIDI, ab null
/// gezählt. Der erste Eintrag gilt.
const PROGRAMS: &[(&str, u8)] = &[
    ("piano", 0),
    ("electric-piano", 4),
    ("harpsichord", 6),
    ("celesta", 8),
    ("glockenspiel", 9),
    ("vibraphone", 11),
    ("marimba", 12),
    ("xylophone", 13),
    ("pipe-organ", 19),
    ("accordion", 21),
    ("guitar-nylon", 24),
    ("ukulele", 24),
    ("guitar-steel", 25),
    ("electric-guitar", 27),
    ("bass-guitar", 33),
    ("violin", 40),
    ("viola", 41),
    ("violoncello", 42),
    ("contrabass", 43),
    ("harp", 46),
    ("voice", 52),
    ("soprano", 52),
    ("alto", 52),
    ("tenor", 52),
    ("baritone", 52),
    ("bass", 52),
    ("bb-trumpet", 56),
    ("c-trumpet", 56),
    ("flugelhorn", 56),
    ("trombone", 57),
    ("bass-trombone", 57),
    ("tuba", 58),
    ("euphonium", 58),
    ("horn", 60),
    ("soprano-saxophone", 64),
    ("alto-saxophone", 65),
    ("tenor-saxophone", 66),
    ("baritone-saxophone", 67),
    ("oboe", 68),
    ("english-horn", 69),
    ("bassoon", 70),
    ("contrabassoon", 70),
    ("bb-clarinet", 71),
    ("eb-clarinet", 71),
    ("a-clarinet", 71),
    ("bb-bass-clarinet", 71),
    ("piccolo", 72),
    ("flute", 73),
    ("alto-flute", 73),
    ("soprano-recorder", 74),
    ("alto-recorder", 74),
];
/// Klangprogramm eines Profils, ohne eigenes gilt das Klavier.
#[must_use]
pub fn program(id: &str) -> u8 {
    profile(id).map_or(0, |p| p.program)
}
/// Profil für ein Klangprogramm. `wide` steht für Töne in beiden Händen.
#[must_use]
pub fn general_midi(program: u8, wide: bool) -> &'static Profile {
    if program == DRUM_PROGRAM {
        return profile("drumset").unwrap_or(&PROFILES[0]);
    }
    let own = match program {
        1..=3 | 7 | 16..=20 => 0,
        5 => 4,
        10 | 14 | 15 => 9,
        22 | 23 => 21,
        26 | 28..=31 => 27,
        32..=39 => 33,
        53 | 54 => 52,
        59 | 61..=63 => 56,
        75..=79 => 73,
        // Flächen und Effekte: ein Klavierauszug fasst jeden Umfang.
        44 | 45 | 47..=51 | 55 | 80.. => {
            if wide {
                0
            } else {
                40
            }
        }
        own => own,
    };
    let id = PROGRAMS
        .iter()
        .find(|p| p.1 == own)
        .map_or("piano", |p| p.0);
    profile(id).unwrap_or(&PROFILES[0])
}

/// Profil zu einer Kennung.
#[must_use]
pub fn profile(id: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|p| p.id == id || p.also.contains(&id))
}

fn plain(text: &str) -> String {
    let text = text.trim().to_lowercase().replace('♭', "b");
    text.replace('-', " ")
}
/// Suche nach exaktem Namen, Wortanfang, Teilwort und Kennung (N02).
/// Ohne Text kommen alle Profile in Partiturreihenfolge.
#[must_use]
pub fn search(text: &str) -> Vec<&'static Profile> {
    let wanted = plain(text);
    let rank = |profile: &Profile| -> Option<u8> {
        let names = std::iter::once(profile.name).chain(profile.aliases.split('|'));
        let names: Vec<_> = names.map(plain).filter(|n| !n.is_empty()).collect();
        let any = |test: &dyn Fn(&str) -> bool| names.iter().any(|n| test(n));
        if any(&|n| n == wanted) {
            Some(0)
        } else if any(&|n| {
            n.split(' ').any(|word| word.starts_with(&wanted)) || n.starts_with(&wanted)
        }) {
            Some(1)
        } else if any(&|n| n.contains(&wanted)) {
            Some(2)
        } else {
            let mut ids = profile.also.iter().chain([&profile.id]);
            let own = ids.any(|id| plain(id).contains(&wanted)).then_some(3);
            // „Holz“ zeigt die ganze Gruppe hinter den eigentlichen Treffern.
            let group = profile.family.names();
            let group = [group.0, group.1].map(plain);
            let group = wanted.len() > 3 && group.iter().any(|g| g.starts_with(&wanted));
            own.or(group.then_some(4))
        }
    };
    let mut found: Vec<_> = PROFILES
        .iter()
        .filter_map(|p| rank(p).map(|r| (r, p)))
        .collect();
    // Bei gleichem Treffer kommt zuerst, was oft gebraucht wird.
    found.sort_by_key(|f| (f.0, !f.1.common));
    found.into_iter().map(|f| f.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// NT13: `proof.tsv` nennt je Kennung die Angaben der Referenz. Jeder
    /// Unterschied zum eigenen Katalog steht dort ausdrücklich.
    #[test]
    fn every_reference_entry_is_compared() {
        let code = |clef: &StaffClef| match clef {
            StaffClef::Treble => "T",
            StaffClef::TrebleDown => "D",
            StaffClef::Alto => "A",
            StaffClef::Tenor => "N",
            StaffClef::Soprano => "S",
            StaffClef::Mezzo => "M",
            StaffClef::Baritone => "R",
            StaffClef::Bass => "B",
            StaffClef::Drums => "P5",
            StaffClef::Line => "P1",
            StaffClef::Tab => "X",
        };
        let rows: Vec<Vec<_>> = include_str!("../proof.tsv")
            .lines()
            .skip(1)
            .map(|l| l.split('\t').collect())
            .collect();
        assert_eq!(rows.len(), 646);
        for row in rows {
            let own = profile(row[0]).unwrap();
            assert_eq!((own.id, own.name), (row[1], row[2]));
            let range = |r: (u8, u8)| format!("{}-{}", r.0, r.1);
            let staves: Vec<_> = own.staves.iter().map(code).collect();
            let strings: Vec<_> = own.strings.iter().map(u8::to_string).collect();
            let facts = [
                ("Zeilen", staves.join(" ")),
                (
                    "Transposition",
                    format!("{},{}", own.transposition.0, own.transposition.1),
                ),
                ("Umfang", range(own.comfortable)),
                ("erweitert", range(own.extended)),
                ("Klangprogramm", own.program.to_string()),
                ("Saiten", strings.join("/")),
            ];
            let differs = facts.iter().zip(&row[3..9]);
            let differs = differs.filter(|((_, own), known)| !known.is_empty() && own != *known);
            let differs: Vec<_> = differs.map(|(own, _)| own.0).collect();
            let named = if differs.is_empty() {
                "keiner".to_owned()
            } else {
                differs.join(", ")
            };
            assert_eq!(named, row[9], "{}", row[0]);
        }
    }

    /// Bläsergruppen, die Vélin über das Inventar hinaus anbietet.
    const SECTIONS: [&str; 5] = ["flutes", "clarinets", "horns", "trumpets", "trombones"];

    #[test]
    fn every_profile_is_consistent_and_listed() {
        let inventory = include_str!("../../../Inventar.tsv");
        let listed: std::collections::HashSet<_> = inventory
            .lines()
            .filter_map(|line| line.strip_prefix("Instrument\t"))
            .collect();
        let mut seen = std::collections::HashSet::new();
        for p in PROFILES.iter() {
            let known = listed.contains(p.id) != SECTIONS.contains(&p.id);
            assert!(known, "{} fehlt im Inventar", p.id);
            assert!(seen.insert(p.id), "{} doppelt", p.id);
            for own in &p.also {
                assert!(listed.contains(own), "{own} fehlt im Inventar");
                assert!(seen.insert(own), "{own} doppelt");
                assert_eq!(profile(own).unwrap().id, p.id);
            }
            assert!(!p.name.is_empty() && !p.english.0.is_empty() && !p.english.1.is_empty());
            assert!(!p.sound.contains(' ') && p.program <= DRUM_PROGRAM);
            assert_eq!(p.program == DRUM_PROGRAM, !p.beats.is_empty(), "{}", p.id);
            // Jede leere Saite liegt im klingenden Umfang.
            for own in &p.strings {
                assert!(p.extended.0 <= *own && *own < p.extended.1, "{}", p.id);
            }
            // Schläge auf einer Linie liegen auf oder direkt an ihr.
            if p.staves == [StaffClef::Line] {
                assert!(p.beats.iter().all(|b| (3..=6).contains(&b.position)));
            }
            if p.staves.contains(&StaffClef::Tab) {
                assert!(!p.strings.is_empty(), "{}", p.id);
            }
            assert!(!p.staves.is_empty() && !p.short.is_empty());
            assert!(p.extended.0 <= p.comfortable.0 && p.comfortable.0 < p.comfortable.1);
            assert!(
                p.comfortable.1 <= p.extended.1 && p.extended.1 <= 127,
                "{}",
                p.id
            );
            let (steps, semitones) = p.transposition;
            assert!((semitones * 7 - steps * 12).abs() <= 12, "{}", p.id);
        }
        // NT13: Jede Kennung des Bestands führt zu einem Profil.
        assert_eq!(listed.len(), 646);
        assert!(SECTIONS.iter().all(|own| seen.remove(own)));
        assert_eq!(seen, listed);
        let names: std::collections::HashSet<_> = PROFILES.iter().map(|p| p.name).collect();
        assert_eq!(names.len(), PROFILES.len());
        assert!(PROFILES.windows(2).all(|p| p[0].family <= p[1].family));
    }
    /// Jede Vorlage der Referenz steht mit denselben Instrumenten bereit.
    #[test]
    fn every_reference_template_is_offered() {
        let inventory = include_str!("../../../Inventar.tsv").lines();
        let listed = inventory.filter_map(|line| line.strip_prefix("Vorlage\t"));
        let listed: Vec<_> = listed.collect();
        assert_eq!(listed.len(), 41);
        for id in listed {
            let own = TEMPLATES.iter().find(|t| t.id == id).unwrap();
            let mut seats = Vec::new();
            for seat in own.instruments.iter().map(|s| Seat::read(s)) {
                let known = profile(seat.id).unwrap();
                let lines = seat.keep.map_or(known.staves.len(), |k| k.1);
                let name = known.id.trim_end_matches("-single");
                let lines = lines + usize::from(seat.tab);
                seats.push(format!("{}/{lines}", name.trim_end_matches("-tablature")));
            }
            let wanted: Vec<_> = own.reference.split(' ').collect();
            let wanted = wanted.iter().map(|w| {
                let (id, lines) = w.split_once('/').unwrap();
                let id = profile(id).unwrap().id.trim_end_matches("-single");
                format!("{id}/{lines}")
            });
            let wanted: Vec<_> = wanted.collect();
            assert_eq!(
                seats == wanted,
                own.difference.is_empty() || own.id.contains("Clef") || own.id.contains("Lead"),
                "{seats:?} {wanted:?}"
            );
        }
    }
    /// Referenzfälle aus REQ-N02-01.
    #[test]
    fn reference_profiles_match_the_plan() {
        for (id, transposition, comfortable, extended) in [
            ("piano", (0, 0), (21, 108), (21, 108)),
            ("violin", (0, 0), (55, 88), (55, 103)),
            ("piccolo", (7, 12), (74, 105), (74, 108)),
            ("bb-clarinet", (-1, -2), (50, 89), (50, 94)),
            ("alto-saxophone", (-5, -9), (49, 80), (49, 92)),
            ("guitar-nylon", (-7, -12), (40, 83), (40, 83)),
            ("tenor", (-7, -12), (48, 69), (48, 72)),
        ] {
            let p = profile(id).unwrap();
            assert_eq!(
                (p.transposition, p.comfortable, p.extended),
                (transposition, comfortable, extended)
            );
        }
        for text in ["Bb Clarinet", "B-Klarinette", "Klarinette in B"] {
            assert_eq!(search(text)[0].id, "bb-clarinet");
        }
        assert_eq!(search("brat")[0].id, "viola");
        assert_eq!(search("bass")[0].id, "bass");
        assert_eq!(search("").len(), PROFILES.len());
        assert!(search("zzz").is_empty());
        // Übliche Instrumente stehen vor seltenen Varianten.
        for (text, first) in [
            ("Klarinette", "bb-clarinet"),
            ("Trompete", "bb-trumpet"),
            ("Horn", "horn"),
            ("Cello", "violoncello"),
            ("Pauken", "timpani"),
            ("Tuba", "tuba"),
            ("Krummhorn", "soprano-crumhorn"),
            ("Flöte", "flute"),
            ("Gitarre", "guitar-nylon"),
        ] {
            assert_eq!(search(text)[0].id, first, "{text}");
        }
        // Eine Gruppe zeigt alles, was dazugehört.
        let brass = PROFILES.iter().filter(|p| p.family == Family::Brass);
        let found = search("Blech").into_iter();
        let found = found.filter(|p| p.family == Family::Brass);
        assert_eq!(found.count(), brass.count());
    }
}
