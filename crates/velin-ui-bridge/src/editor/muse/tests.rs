use super::*;
use std::path::{Path, PathBuf};
use velin_format::muse::write_muse;

const ONE: &str = include_str!("../../../../../tests/fixtures/muse-eins.mscx");
const TWO: &str = include_str!("../../../../../tests/fixtures/muse-zwei.mscx");
/// Ein Bildpunkt als gültige PNG-Datei.
const DOT: &[u8] =
    b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\x06\0\0\0\x1f\x15\xc4\x89\
\0\0\0\rIDATx\x9cc`\x00\x01\0\0\x05\0\x01\r\n-\xb4\0\0\0\0IEND\xaeB`\x82";

struct Folder(PathBuf);
impl Folder {
    fn new() -> Self {
        let own = std::env::temp_dir().join(format!("velin-muse-{}", id().unwrap()));
        std::fs::create_dir_all(&own).unwrap();
        Self(own)
    }
    fn file(&self, name: &str, text: &str) -> PathBuf {
        let own = self.0.join(name);
        std::fs::write(&own, text).unwrap();
        own
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn open(path: &Path) -> (Editor, Vec<String>) {
    foreign(path, musicxml::Take::default()).unwrap()
}
fn plain(editor: &Editor) -> String {
    musicxml::export(editor.session.document()).unwrap()
}
/// Klingende Töne einer Stimme als Beginn und Tasten, in Vierteln.
fn notes(editor: &Editor, staff: usize, voice: usize) -> String {
    let score = &editor.session.document().scores[0];
    let grid = TickGrid::new(score).unwrap();
    let own = score.staff_at(staff).unwrap();
    let mut out = Vec::new();
    for (bar, start) in grid.bounds().iter().enumerate().take(score.measures.len()) {
        for event in &own.measures[bar].voices.voices[voice] {
            let EventKind::Chord { heads } = &event.kind else {
                continue;
            };
            let at = start + TickGrid::ticks(event.offset).unwrap();
            let mut keys: Vec<i64> = heads
                .iter()
                .map(|h| h.sounding.semitones().numerator())
                .collect();
            keys.sort_unstable();
            let keys: Vec<_> = keys.iter().map(ToString::to_string).collect();
            out.push(format!("{}:{}", at as f64 / QUARTER as f64, keys.join("+")));
        }
    }
    out.join(" ")
}
fn count(editor: &Editor, kind: MarkKind) -> usize {
    let marks = &editor.session.document().scores[0].marks;
    marks.iter().filter(|m| m.kind == kind).count()
}
/// Ein Stück mit einem Instrument und dem Inhalt seiner Takte.
fn small(version: &str, part: &str, body: &str) -> String {
    format!(
        "<?xml version=\"1.0\"?><museScore version=\"{version}\"><Score>{part}\
        <Staff id=\"1\">{body}</Staff></Score></museScore>"
    )
}

/// MS-282: Ein Archiv mit zwei Stimmen, Bogen, Text und Bild kommt ganz an.
#[test]
fn ms282_an_archive_keeps_music_and_links() {
    let folder = Folder::new();
    // Das Bild steht vor der ersten Note der obersten Zeile.
    let at = ONE
        .find("<Staff id=\"1\">\n    ")
        .or(ONE.rfind("<Staff id=\"1\">"));
    let at = at.unwrap();
    let chord = at + ONE[at..].find("<Chord>").unwrap();
    let image = "<Image><path>punkt.png</path><size w=\"4\" h=\"4\"/></Image>";
    let text = format!("{}{image}{}", &ONE[..chord], &ONE[chord..]);
    let path = folder.0.join("stück.mscz");
    write_muse(&path, &text, &[("punkt.png".into(), DOT.to_vec())]).unwrap();
    let before = std::fs::read(&path).unwrap();
    let (editor, report) = open(&path);
    assert_eq!(report, Vec::<String>::new());
    let document = editor.session.document();
    assert_eq!(document.metadata.title, "Probe");
    assert_eq!(document.metadata.author, "Ada Beispiel");
    assert_eq!(document.scores[0].instruments.len(), 3);
    assert_eq!(count(&editor, MarkKind::Picture), 1);
    assert_eq!(document.resources.len(), 1);
    let xml = plain(&editor);
    for wanted in [
        "dolce",
        "<slur number",
        "<text>lu</text>",
        "<voice>2</voice>",
    ] {
        assert!(xml.contains(wanted), "{wanted}");
    }
    // Nichts ist gelesen worden, das sich rückgängig machen ließe.
    assert!(!editor.session.can_undo());
    assert_eq!(std::fs::read(&path).unwrap(), before);
}
/// Die Bezugstücke stammen aus MuseScore 4.7.8, die erwarteten Töne aus
/// dessen eigenem MusicXML.
#[test]
fn ms282_notes_match_musescores_own_export() {
    let folder = Folder::new();
    let (one, _) = open(&folder.file("a.mscx", ONE));
    let (two, report) = open(&folder.file("b.mscx", TWO));
    assert_eq!(
        report,
        [
            "Tabulatur neu aus den Noten gebildet",
            "Trillerlinien als Trillerzeichen"
        ]
    );
    assert_eq!(
        notes(&one, 0, 0),
        "0:74 1:76 2:78 3:79 4:79 5:81 5.333333333333333:83 5.666666666666667:81 6:81 7.5:80 \
        8:74+78 12:50 15:50"
    );
    assert_eq!(notes(&one, 1, 0), "4:62 6:64");
    assert_eq!(
        notes(&two, 0, 0),
        "0:62 1:62 2:69 3:71 4:64 5:62 6:66 9:62 10:62 11:62 12:62 13:62 17:62 18:62 19:62 20:62"
    );
    // Zwei Stimmen des Schlagzeugs: Hi-Hat in Achteln, Bass und Snare im
    // Wechsel. Den vierten Takt füllt ein Wiederholungszeichen.
    assert!(notes(&two, 1, 0).starts_with("1:42 1.5:42 2:42"));
    assert!(notes(&two, 1, 0).contains(" 8.5:42 13:42"));
    assert!(notes(&two, 1, 1).starts_with("1:36 2:38 3:36 4:38"));
}
/// MS-283: Hauptdatei, Stil und Bilder eines Ordners gehören zusammen.
#[test]
fn ms283_a_folder_brings_style_and_pictures() {
    let folder = Folder::new();
    let body = "<Measure><voice><TimeSig><sigN>4</sigN><sigD>4</sigD></TimeSig>\
        <Image><path>Pictures/punkt.png</path></Image><Chord><durationType>whole</durationType>\
        <Note><pitch>60</pitch><tpc>14</tpc></Note></Chord></voice></Measure>";
    let part = "<Part id=\"1\"><Staff id=\"1\"/><trackName>Flute</trackName></Part>";
    folder.file("werk.mscx", &small("4.70", part, body));
    folder.file(
        "score_style.mss",
        "<museScore version=\"4.70\"><Style><pageWidth>5.82677</pageWidth>\
        <pageHeight>8.26772</pageHeight><spatium>1.4</spatium></Style></museScore>",
    );
    std::fs::create_dir(folder.0.join("Pictures")).unwrap();
    std::fs::write(folder.0.join("Pictures/punkt.png"), DOT).unwrap();
    for path in [folder.0.clone(), folder.0.join("werk.mscx")] {
        let (editor, report) = open(&path);
        assert_eq!(report, Vec::<String>::new());
        assert_eq!(notes(&editor, 0, 0), "0:60");
        assert_eq!(count(&editor, MarkKind::Picture), 1);
        let form = place::format(editor.session.document(), &lens::Lens::default()).state;
        assert_eq!((&form["paper"], &form["size"]), (&json!("A5"), &json!(80)));
    }
    // Ein fehlendes Bild steht im Bericht.
    std::fs::remove_dir_all(folder.0.join("Pictures")).unwrap();
    assert_eq!(open(&folder.0).1, ["Bilder ohne Datei oder Note: 1"]);
}
/// MS-284: Beide Fassungen lesen sich wieder als dasselbe Stück. Dass
/// MuseScore 4.7.8 sie öffnet, prüft `scripts/check-musescore.sh`.
#[test]
fn ms284_written_files_read_back_the_same() {
    let folder = Folder::new();
    for (name, text) in [("eins", ONE), ("zwei", TWO)] {
        let (mut editor, _) = open(&folder.file("quelle.mscx", text));
        let wanted = plain(&editor);
        for kind in ["mscz", "mscx"] {
            let path = folder.0.join(format!("{name}.{kind}"));
            let wish = json!({"op":"musicxml","path":path});
            let reply = editor.request(wish.to_string().as_bytes());
            assert!(reply.get("error").is_none(), "{reply}");
            let (again, report) = open(&path);
            assert_eq!(report, Vec::<String>::new());
            assert_eq!(plain(&again), wanted, "{name}.{kind}");
        }
    }
}
/// MS-285: Ein Stück aus 3.x nennt vor dem Speichern, was sich ändert.
#[test]
fn ms285_older_files_list_what_changes() {
    let folder = Folder::new();
    let part = "<Part><Staff id=\"1\"><StaffType group=\"pitched\"/></Staff>\
        <trackName>Flute</trackName><Instrument><longName>Flöte</longName></Instrument></Part>";
    let body = "<VBox><Text><style>Title</style><text>Alt</text></Text></VBox>\
        <Measure><voice><KeySig><accidental>2</accidental></KeySig>\
        <TimeSig><sigN>4</sigN><sigD>4</sigD></TimeSig><Harmony><root>16</root><name>m7</name>\
        <base>17</base></Harmony><Chord><durationType>half</durationType><Note><pitch>66</pitch>\
        <tpc>20</tpc></Note><Tremolo><subtype>r16</subtype></Tremolo></Chord>\
        <Chord><durationType>half</durationType><Note><offset x=\"1\" y=\"0\"/>\
        <pitch>69</pitch><tpc>17</tpc></Note></Chord></voice></Measure>";
    let path = folder.file("alt.mscx", &small("3.02", part, body));
    let before = std::fs::read(&path).unwrap();
    let (mut editor, report) = open(&path);
    assert!(
        report[0].starts_with("Stück aus MuseScore 3.02:"),
        "{report:?}"
    );
    assert_eq!(report.len(), 1, "{report:?}");
    assert_eq!(notes(&editor, 0, 0), "0:66 2:69");
    assert_eq!(editor.session.document().metadata.title, "Alt");
    let xml = plain(&editor);
    for wanted in [
        "<fifths>2</fifths>",
        "<tremolo type=\"single\">2</tremolo>",
        "bass-step",
    ] {
        assert!(xml.contains(wanted), "{wanted}");
    }
    // Gesichert wird immer an einem neuen Ort.
    assert_eq!(editor.request(b"{\"op\":\"state\"}")["path"], Value::Null);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    let old = folder.file("uralt.mscx", &small("2.06", part, body));
    let Err(error) = foreign(&old, musicxml::Take::default()) else {
        panic!("Fassung 2 wird nicht gelesen");
    };
    assert!(error.to_string().contains("2.06"), "{error}");
}
/// MS-286: Trommellinien zählen ihre Tasten anders. Jeder Schlag klingt
/// nach seiner Bedeutung oder steht einzeln im Bericht.
#[test]
fn ms286_drum_lines_find_a_local_sound() {
    let folder = Folder::new();
    let drum = |pitch: u8, line: i8, name: &str| {
        format!(
            "<Drum pitch=\"{pitch}\"><head>normal</head><line>{line}</line><voice>0</voice>\
            <name>{name}</name><stem>1</stem></Drum>"
        )
    };
    let drums = drum(50, 0, "Battery Snare")
        + &drum(52, 0, "Rim Shot")
        + &drum(48, 1, "Buzz")
        + &drum(100, 2, "Donnerblech");
    let part = format!(
        "<Part id=\"1\"><Staff id=\"1\"><StaffType group=\"percussion\"><lines>1</lines>\
        </StaffType></Staff><trackName>Snareline</trackName>\
        <Instrument id=\"marching-snare\"><useDrumset>1</useDrumset>{drums}</Instrument></Part>"
    );
    let chord = |pitch: u8| {
        format!(
            "<Chord><durationType>quarter</durationType><Note><pitch>{pitch}</pitch></Note>\
            </Chord>"
        )
    };
    let body = format!(
        "<Measure><voice><TimeSig><sigN>4</sigN><sigD>4</sigD></TimeSig>{}{}{}{}</voice>\
        </Measure>",
        chord(50),
        chord(52),
        chord(48),
        chord(100)
    );
    let path = folder.file("linie.mscx", &small("4.20", &part, &body));
    let (editor, report) = open(&path);
    assert_eq!(notes(&editor, 0, 0), "0:38 1:40 2:38 3:100");
    assert_eq!(
        report,
        [
            "Schlag „Buzz“ klingt ersatzweise wie „Snare“",
            "Schlag „Donnerblech“ (Taste 100) fehlt, er bleibt stumm"
        ]
    );
    let kit = editor.session.document().scores[0].instruments[0]
        .kit
        .as_ref();
    let kit = kit.unwrap();
    let names: Vec<_> = kit.strokes.iter().map(|s| (&*s.name, s.position)).collect();
    // Die oberste Linie der Datei ist hier die einzige und liegt in der Mitte.
    assert_eq!(names[0], ("Battery Snare", 4));
    assert_eq!(names.len(), 4, "{names:?}");
    // Dieselben Plätze stehen in einer Datei für andere Programme.
    assert!(plain(&editor).contains("<display-step>E</display-step>"));
    let copy = folder.0.join("zurück.mscz");
    let (text, pictures) = export(editor.session.document()).unwrap();
    write_muse(&copy, &text, &pictures).unwrap();
    let (again, _) = open(&copy);
    assert_eq!(plain(&again), plain(&editor));
}
/// Orchester mit mehr als 16 Zeilen passen verkleinert auf die Seite,
/// Auszüge daraus behalten die gewöhnliche Größe.
#[test]
fn large_ensembles_shrink_and_parts_do_not() {
    let size = |e: &Editor, own: &lens::Lens| {
        place::format(e.session.document(), own).state["size"].clone()
    };
    let all = lens::Lens::default();
    let names = vec!["flute".to_owned(); 20];
    let mut e = Editor::create(2, "4/4", "", &names).unwrap();
    assert_eq!(size(&e, &all), 80);
    assert_eq!(
        size(&Editor::create(2, "4/4", "", &names[..16]).unwrap(), &all),
        100
    );
    e.request(b"{\"op\":\"paging\",\"size\":60}");
    assert_eq!(size(&e, &all), 60);
    e.request(b"{\"op\":\"lens\",\"part\":3,\"written\":false}");
    assert_eq!(size(&e, &e.lens), 100);
}
/// Nur zum Nachsehen: liest Dateien aus `VELIN_MUSE` und schreibt sie nach
/// `VELIN_OUT`, siehe `scripts/check-musescore.sh`.
#[test]
fn files_from_outside_go_there_and_back() {
    let Ok(out) = std::env::var("VELIN_OUT") else {
        return;
    };
    for path in std::env::var("VELIN_MUSE").unwrap().split('|') {
        println!("== {path}");
        let path = Path::new(path);
        let (editor, report) = match foreign(path, musicxml::Take::default()) {
            Ok(own) => own,
            Err(e) => {
                println!("FEHLER {e}");
                continue;
            }
        };
        println!("{report:#?}");
        let (text, pictures) = export(editor.session.document()).unwrap();
        let name = path.file_stem().unwrap().to_string_lossy();
        for kind in ["mscz", "mscx"] {
            let own = Path::new(&out).join(format!("{name}.{kind}"));
            write_muse(&own, &text, &pictures).unwrap();
        }
        std::fs::write(
            Path::new(&out).join(format!("{name}.velin.xml")),
            plain(&editor),
        )
        .unwrap();
    }
}
