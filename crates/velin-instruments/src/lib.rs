//! # velin-instruments
//!
//! **Instrumentenkatalog und Besetzungsdaten**
//!
//! Verantwortung: stabile Instrumentprofile, Familien, Suchnamen, Schlüssel,
//! Transposition, Tonumfang und Besetzungsvorlagen. Die Kennungen stammen aus
//! `Inventar.tsv`. Der Katalog enthält bisher eine Auswahl davon.
//!
//! Grenzen: keine Darstellung und keine Audiosteuerung.

#![forbid(unsafe_code)]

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

/// Schlüssel einer Notenzeile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaffClef {
    /// Violinschlüssel.
    Treble,
    /// Violinschlüssel, eine Oktave tiefer klingend.
    TrebleDown,
    /// Altschlüssel.
    Alto,
    /// Bassschlüssel.
    Bass,
    /// Schlagzeugschlüssel.
    Drums,
}

/// Unveränderliche Angaben eines Instruments.
#[derive(Debug)]
pub struct Profile {
    /// Stabile Kennung aus dem Inventar.
    pub id: &'static str,
    /// Familie für Reihenfolge und Klammer.
    pub family: Family,
    /// Langer Name.
    pub name: &'static str,
    /// Kurzer Name.
    pub short: &'static str,
    /// Weitere Suchnamen, durch `|` getrennt.
    pub aliases: &'static str,
    /// Zeilen von oben nach unten.
    pub staves: &'static [StaffClef],
    /// Tonstufen und Halbtöne von geschrieben nach klingend.
    pub transposition: (i16, i16),
    /// Bequemer klingender Umfang als MIDI-Tonhöhen.
    pub comfortable: (u8, u8),
    /// Erweiterter klingender Umfang als MIDI-Tonhöhen.
    pub extended: (u8, u8),
}

use Family::{Brass, Keyboard, Percussion, Plucked, Strings, Voice, Woodwind};
use StaffClef::{Alto, Bass, Drums, Treble, TrebleDown};

const TREBLE: &[StaffClef] = &[Treble];
const DOWN: &[StaffClef] = &[TrebleDown];
const ALTO: &[StaffClef] = &[Alto];
const BASS: &[StaffClef] = &[Bass];
const DRUMS: &[StaffClef] = &[Drums];
const GRAND: &[StaffClef] = &[Treble, Bass];

macro_rules! profiles {
    ($($id:literal $family:ident $name:literal $short:literal $aliases:literal
       $staves:expr, $transposition:expr, $comfortable:expr, $extended:expr;)*) => {
        &[$(Profile {
            id: $id, family: $family, name: $name, short: $short, aliases: $aliases,
            staves: $staves, transposition: $transposition,
            comfortable: $comfortable, extended: $extended,
        }),*]
    };
}

/// Alle Profile in Partiturreihenfolge.
pub static PROFILES: &[Profile] = profiles![
    "piccolo" Woodwind "Piccoloflöte" "Picc." "Piccolo" TREBLE, (7, 12), (74, 105), (74, 108);
    "flute" Woodwind "Flöte" "Fl." "Flute|Querflöte" TREBLE, (0, 0), (60, 93), (59, 98);
    "alto-flute" Woodwind "Altflöte" "Afl." "Alto Flute" TREBLE, (-3, -5), (55, 86), (55, 91);
    "soprano-recorder" Woodwind "Sopranblockflöte" "Sbfl." "Soprano Recorder|Blockflöte" TREBLE, (7, 12), (72, 98), (72, 103);
    "alto-recorder" Woodwind "Altblockflöte" "Abfl." "Alto Recorder|Blockflöte" TREBLE, (0, 0), (65, 91), (65, 96);
    "oboe" Woodwind "Oboe" "Ob." "" TREBLE, (0, 0), (58, 87), (58, 93);
    "english-horn" Woodwind "Englischhorn" "Eh." "English Horn|Cor Anglais" TREBLE, (-4, -7), (52, 81), (52, 86);
    "eb-clarinet" Woodwind "Es-Klarinette" "Es-Klar." "Eb Clarinet|Klarinette in Es" TREBLE, (2, 3), (55, 91), (55, 96);
    "bb-clarinet" Woodwind "B-Klarinette" "Klar." "Bb Clarinet|B♭ Clarinet|Klarinette in B|Clarinet" TREBLE, (-1, -2), (50, 89), (50, 94);
    "a-clarinet" Woodwind "A-Klarinette" "A-Klar." "A Clarinet|Klarinette in A" TREBLE, (-2, -3), (49, 88), (49, 93);
    "bb-bass-clarinet" Woodwind "Bassklarinette" "Bkl." "Bass Clarinet|Bb Bass Clarinet" TREBLE, (-8, -14), (38, 77), (34, 82);
    "soprano-saxophone" Woodwind "Sopransaxofon" "Ssax." "Soprano Saxophone|Sopransaxophon" TREBLE, (-1, -2), (56, 87), (56, 91);
    "alto-saxophone" Woodwind "Altsaxofon" "Asax." "Alto Saxophone|Altsaxophon" TREBLE, (-5, -9), (49, 80), (49, 92);
    "tenor-saxophone" Woodwind "Tenorsaxofon" "Tsax." "Tenor Saxophone|Tenorsaxophon" TREBLE, (-8, -14), (44, 75), (44, 87);
    "baritone-saxophone" Woodwind "Baritonsaxofon" "Bsax." "Baritone Saxophone|Baritonsaxophon" TREBLE, (-12, -21), (37, 68), (36, 80);
    "bassoon" Woodwind "Fagott" "Fg." "Bassoon" BASS, (0, 0), (34, 72), (34, 76);
    "contrabassoon" Woodwind "Kontrafagott" "Kfg." "Contrabassoon" BASS, (-7, -12), (22, 53), (22, 58);
    "horn" Brass "Horn in F" "Hr." "Horn|F Horn|Waldhorn|French Horn" TREBLE, (-4, -7), (41, 77), (35, 77);
    "bb-trumpet" Brass "B-Trompete" "Trp." "Bb Trumpet|B♭ Trumpet|Trompete in B|Trumpet" TREBLE, (-1, -2), (52, 82), (52, 87);
    "c-trumpet" Brass "C-Trompete" "C-Trp." "C Trumpet|Trompete in C" TREBLE, (0, 0), (54, 84), (54, 89);
    "flugelhorn" Brass "Flügelhorn" "Flhr." "Flugelhorn" TREBLE, (-1, -2), (52, 80), (52, 84);
    "trombone" Brass "Posaune" "Pos." "Trombone|Tenorposaune" BASS, (0, 0), (40, 70), (34, 77);
    "bass-trombone" Brass "Bassposaune" "Bpos." "Bass Trombone" BASS, (0, 0), (34, 67), (31, 72);
    "euphonium" Brass "Euphonium" "Euph." "" BASS, (0, 0), (40, 70), (34, 77);
    "tuba" Brass "Tuba" "Tb." "" BASS, (0, 0), (29, 58), (26, 65);
    "glockenspiel" Percussion "Glockenspiel" "Glsp." "" TREBLE, (14, 24), (79, 108), (77, 112);
    "xylophone" Percussion "Xylofon" "Xyl." "Xylophone|Xylophon" TREBLE, (7, 12), (65, 108), (65, 108);
    "vibraphone" Percussion "Vibrafon" "Vib." "Vibraphone|Vibraphon" TREBLE, (0, 0), (53, 89), (48, 96);
    "marimba" Percussion "Marimba" "Mar." "Marimbafon" GRAND, (0, 0), (45, 96), (36, 96);
    "drumset" Percussion "Schlagzeug" "Schlz." "Drums|Drum Set|Drum Kit|Drumset|Schlagwerk" DRUMS, (0, 0), (35, 81), (27, 87);
    "percussion" Percussion "Percussion" "Perc." "Perkussion|Congas|Bongos|Shaker|Latin Percussion" DRUMS, (0, 0), (35, 81), (27, 87);
    "harp" Plucked "Harfe" "Hrf." "Harp" GRAND, (0, 0), (24, 103), (23, 104);
    "guitar-nylon" Plucked "Klassische Gitarre" "Git." "Classical Guitar|Konzertgitarre|Nylon" DOWN, (-7, -12), (40, 83), (40, 83);
    "guitar-steel" Plucked "Westerngitarre" "Git." "Acoustic Guitar|Akustische Gitarre|Steel" DOWN, (-7, -12), (40, 83), (40, 86);
    "electric-guitar" Plucked "E-Gitarre" "E-Git." "Electric Guitar|Elektrische Gitarre" DOWN, (-7, -12), (40, 84), (40, 88);
    "bass-guitar" Plucked "E-Bass" "Bass" "Bass Guitar|Electric Bass|Bassgitarre" BASS, (-7, -12), (28, 65), (28, 67);
    "ukulele" Plucked "Ukulele" "Uke" "" TREBLE, (0, 0), (60, 81), (60, 84);
    "piano" Keyboard "Klavier" "Klav." "Piano|Flügel|Pianoforte" GRAND, (0, 0), (21, 108), (21, 108);
    "celesta" Keyboard "Celesta" "Cel." "" GRAND, (7, 12), (60, 108), (60, 108);
    "harpsichord" Keyboard "Cembalo" "Cemb." "Harpsichord" GRAND, (0, 0), (29, 89), (29, 89);
    "accordion" Keyboard "Akkordeon" "Akk." "Accordion" GRAND, (0, 0), (41, 93), (28, 96);
    "electric-piano" Keyboard "E-Piano" "E-P." "Electric Piano|Rhodes" GRAND, (0, 0), (28, 103), (28, 103);
    "pipe-organ" Keyboard "Orgel" "Org." "Organ|Pipe Organ|Pfeifenorgel" &[Treble, Bass, Bass], (0, 0), (36, 96), (24, 108);
    "voice" Voice "Gesang" "Ges." "Voice|Stimme|Lead" TREBLE, (0, 0), (57, 76), (53, 84);
    "soprano" Voice "Sopran" "S." "Soprano" TREBLE, (0, 0), (60, 79), (57, 84);
    "alto" Voice "Alt" "A." "" TREBLE, (0, 0), (55, 74), (52, 79);
    "tenor" Voice "Tenor" "T." "" DOWN, (-7, -12), (48, 69), (48, 72);
    "baritone" Voice "Bariton" "Bar." "Baritone" BASS, (0, 0), (43, 64), (41, 69);
    "bass" Voice "Bass" "B." "Bassstimme" BASS, (0, 0), (40, 60), (36, 65);
    "violin" Strings "Violine" "Vl." "Violin|Geige" TREBLE, (0, 0), (55, 88), (55, 103);
    "viola" Strings "Viola" "Vla." "Bratsche" ALTO, (0, 0), (48, 79), (48, 93);
    "violoncello" Strings "Violoncello" "Vc." "Cello" BASS, (0, 0), (36, 67), (36, 84);
    "contrabass" Strings "Kontrabass" "Kb." "Contrabass|Double Bass" BASS, (-7, -12), (28, 55), (28, 67);
];

/// Eine Besetzung zum schnellen Beginn.
#[derive(Debug)]
pub struct Template {
    /// Name in der Oberfläche.
    pub name: &'static str,
    /// Kennungen der Instrumente in Partiturreihenfolge.
    pub instruments: &'static [&'static str],
}
/// Alle Vorlagen, die häufigste zuerst.
pub static TEMPLATES: &[Template] = &[
    Template {
        name: "Klavier",
        instruments: &["piano"],
    },
    Template {
        name: "Gesang und Klavier",
        instruments: &["voice", "piano"],
    },
    Template {
        name: "Streichquartett",
        instruments: &["violin", "violin", "viola", "violoncello"],
    },
    Template {
        name: "Chor SATB",
        instruments: &["soprano", "alto", "tenor", "bass"],
    },
    Template {
        name: "Chor und Klavier",
        instruments: &["soprano", "alto", "tenor", "bass", "piano"],
    },
    Template {
        name: "Bläserquintett",
        instruments: &["flute", "oboe", "bb-clarinet", "horn", "bassoon"],
    },
    Template {
        name: "Blechquintett",
        instruments: &["bb-trumpet", "bb-trumpet", "horn", "trombone", "tuba"],
    },
    Template {
        name: "Saxofonquartett",
        instruments: &[
            "soprano-saxophone",
            "alto-saxophone",
            "tenor-saxophone",
            "baritone-saxophone",
        ],
    },
    Template {
        name: "Band",
        instruments: &[
            "voice",
            "electric-guitar",
            "piano",
            "bass-guitar",
            "drumset",
        ],
    },
    Template {
        name: "Streichorchester",
        instruments: &["violin", "violin", "viola", "violoncello", "contrabass"],
    },
];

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
    match id {
        "guitar-nylon" | "guitar-steel" | "electric-guitar" => &[64, 59, 55, 50, 45, 40],
        "bass-guitar" => &[43, 38, 33, 28],
        "ukulele" => &[69, 64, 60, 67],
        _ => &[],
    }
}
/// Schläge eines Profils, bei Instrumenten mit Tonhöhe keine.
#[must_use]
pub fn beats(id: &str) -> &'static [Beat] {
    match id {
        "drumset" => KIT,
        "percussion" => HANDS,
        _ => &[],
    }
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
/// Englische Namen, wo sie vom deutschen abweichen.
#[rustfmt::skip]
const ENGLISH: &[(&str, &str, &str)] = &[
    ("piccolo", "Piccolo", "Picc."),
    ("flute", "Flute", "Fl."),
    ("alto-flute", "Alto Flute", "A. Fl."),
    ("soprano-recorder", "Soprano Recorder", "S. Rec."),
    ("alto-recorder", "Alto Recorder", "A. Rec."),
    ("english-horn", "English Horn", "E. Hn."),
    ("eb-clarinet", "E♭ Clarinet", "E♭ Cl."),
    ("bb-clarinet", "B♭ Clarinet", "B♭ Cl."),
    ("a-clarinet", "A Clarinet", "A Cl."),
    ("bb-bass-clarinet", "Bass Clarinet", "B. Cl."),
    ("soprano-saxophone", "Soprano Saxophone", "S. Sax."),
    ("alto-saxophone", "Alto Saxophone", "A. Sax."),
    ("tenor-saxophone", "Tenor Saxophone", "T. Sax."),
    ("baritone-saxophone", "Baritone Saxophone", "Bar. Sax."),
    ("bassoon", "Bassoon", "Bsn."),
    ("contrabassoon", "Contrabassoon", "Cbsn."),
    ("horn", "Horn in F", "Hn."),
    ("bb-trumpet", "B♭ Trumpet", "B♭ Tpt."),
    ("c-trumpet", "C Trumpet", "C Tpt."),
    ("flugelhorn", "Flugelhorn", "Flghn."),
    ("trombone", "Trombone", "Tbn."),
    ("bass-trombone", "Bass Trombone", "B. Tbn."),
    ("tuba", "Tuba", "Tba."),
    ("xylophone", "Xylophone", "Xyl."),
    ("vibraphone", "Vibraphone", "Vib."),
    ("drumset", "Drum Set", "Dr."),
    ("harp", "Harp", "Hp."),
    ("guitar-nylon", "Classical Guitar", "Gtr."),
    ("guitar-steel", "Acoustic Guitar", "Gtr."),
    ("electric-guitar", "Electric Guitar", "E. Gtr."),
    ("bass-guitar", "Bass Guitar", "Bass"),
    ("piano", "Piano", "Pno."),
    ("harpsichord", "Harpsichord", "Hpsd."),
    ("accordion", "Accordion", "Acc."),
    ("electric-piano", "Electric Piano", "E. Pno."),
    ("pipe-organ", "Organ", "Org."),
    ("voice", "Voice", "V."),
    ("soprano", "Soprano", "S."),
    ("alto", "Alto", "A."),
    ("baritone", "Baritone", "Bar."),
    ("violin", "Violin", "Vln."),
    ("violoncello", "Violoncello", "Vc."),
    ("contrabass", "Contrabass", "Cb."),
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
        let own = SPEAK.get().then(|| ENGLISH.iter().find(|e| e.0 == self.id));
        own.flatten()
            .map_or((self.name, self.short), |e| (e.1, e.2))
    }
    /// Ob ein Name noch der übliche dieses Instruments ist, in beiden Sprachen.
    #[must_use]
    pub fn goes_by(&self, name: &str) -> bool {
        self.name == name || ENGLISH.iter().any(|e| e.0 == self.id && e.1 == name)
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

/// Klangprogramme nach General MIDI, ab null gezählt. Das erste Profil eines
/// Programms gilt auch umgekehrt.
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
    if !beats(id).is_empty() {
        return DRUM_PROGRAM;
    }
    PROGRAMS.iter().find(|p| p.0 == id).map_or(0, |p| p.1)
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
    PROFILES.iter().find(|p| p.id == id)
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
            plain(profile.id).contains(&wanted).then_some(3)
        }
    };
    let mut found: Vec<_> = PROFILES
        .iter()
        .filter_map(|p| rank(p).map(|r| (r, p)))
        .collect();
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|f| f.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_profile_is_consistent_and_listed() {
        let inventory = include_str!("../../../Inventar.tsv");
        let listed: std::collections::HashSet<_> = inventory
            .lines()
            .filter_map(|line| line.strip_prefix("Instrument\t"))
            .collect();
        let mut seen = std::collections::HashSet::new();
        for p in PROFILES {
            assert!(listed.contains(p.id), "{} fehlt im Inventar", p.id);
            assert!(seen.insert(p.id), "{} doppelt", p.id);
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
        assert!(PROFILES.windows(2).all(|p| p[0].family <= p[1].family));
        for template in TEMPLATES {
            assert!(template.instruments.iter().all(|id| profile(id).is_some()));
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
    }
}
