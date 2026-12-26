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
/// Eine Atempause mit eigener Länge kommt in Sekunden an und bricht nichts ab.
#[test]
fn breaths_keep_their_length() {
    let folder = Folder::new();
    let part = "<Part><Staff id=\"1\"><StaffType group=\"pitched\"/></Staff>\
        <trackName>Flute</trackName><Instrument><longName>Flöte</longName></Instrument></Part>";
    let body = "<Measure><voice><TimeSig><sigN>4</sigN><sigD>4</sigD></TimeSig>\
        <Chord><durationType>half</durationType><Note><pitch>67</pitch><tpc>15</tpc></Note></Chord>\
        <Breath><symbol>breathMarkComma</symbol><pause>0.5</pause></Breath>\
        <Chord><durationType>half</durationType><Note><pitch>69</pitch><tpc>17</tpc></Note></Chord>\
        <Breath><symbol>caesura</symbol><pause>60</pause></Breath></voice></Measure>";
    let path = folder.file("atem.mscx", &small("4.60", part, body));
    let (editor, _) = foreign(&path, musicxml::Take::default()).unwrap();
    let marks = &editor.session.document().scores[0].marks;
    let own: Vec<_> = marks
        .iter()
        .filter(|m| m.kind == MarkKind::Breath)
        .map(|m| m.parameters.clone())
        .collect();
    let text = |t: &str| MarkParameters::Text(t.into());
    assert_eq!(own, [text("breath 500"), text("caesura 10000")]);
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
/// Alles aus der Layoutpalette von MuseScore kommt an und geht zurück.
/// `muse-layout.mscx` hat MuseScore 4.7.8 selbst gesichert.
#[test]
fn layout_palette_elements_survive_both_ways() {
    let folder = Folder::new();
    let source = include_str!("../../../../../tests/fixtures/muse-layout.mscx");
    let path = folder.file("layout.mscx", source);
    let check = |editor: &mut Editor| {
        let state: Value = editor.request(b"{\"op\":\"state\"}");
        let wraps: Vec<_> = (0..12)
            .map(|b| state["bars"][b]["wrap"].as_str().unwrap_or("").to_owned())
            .collect();
        assert_eq!(wraps[2], "line", "{wraps:?}");
        assert_eq!(wraps[4], "line");
        assert_eq!(wraps[6], "keep");
        assert_eq!(wraps[9], "page");
        assert_eq!((&*wraps[10], &*wraps[11]), ("keep", "keep"));
        let doc = editor.session.document();
        let score = &doc.scores[0];
        let staves: Vec<_> = score.staves().map(Staff::id).collect();
        let own = &score.sections[0];
        assert_eq!(own.start_measure, score.measures[4].id());
        assert!(own.untitled && own.restart_measure_numbering && own.restart_staff_names);
        assert_eq!(
            own.pause_before_seconds,
            Some(Rational64::new(5, 1).unwrap())
        );
        assert_eq!(score.measures[3].right_barline(), Barline::Single);
        let room = |kind: &str, bar: usize, staff: usize| {
            let name = format!("{kind}/{}/{}", score.measures[bar].id(), staves[staff]);
            let all = place::placements(doc, &lens::Lens::default());
            all.iter().find(|p| p.part == name).map(|p| p.y)
        };
        assert_eq!(room("under", 2, 1), Some(1200));
        assert_eq!(room("over", 4, 2), Some(900));
        assert_eq!(room("exact", 6, 0), Some(700));
        let stretch = format!("stretch/{}", score.measures[7].id());
        let all = place::placements(doc, &lens::Lens::default());
        assert_eq!(all.iter().find(|p| p.part == stretch).unwrap().x, 50);
        let line = score.staff_at(1).unwrap();
        let lines = |bar: usize| (line.type_at(bar).line_count(), line.type_at(bar).spacing());
        assert_eq!((lines(5), lines(6)), ((5, 100), (1, 150)));
        let frames: Vec<_> = score
            .frames
            .iter()
            .map(|f| {
                let bar = f.measure.and_then(|m| score.measure_index(m)).unwrap();
                (f.kind, bar, f.text.as_str())
            })
            .collect();
        assert_eq!(
            frames,
            [
                (FrameKind::Above, 2, "Zwischen **fett**"),
                (FrameKind::Beside, 5, "Da"),
                (FrameKind::Text, 9, "Ein Textblock"),
            ]
        );
        assert_eq!(score.frames[1].size, 600);
        assert_eq!(doc.metadata.title, "Probe");
    };
    let (mut editor, report) = open(&path);
    // Die Übersicht der Griffbilder braucht Griffbilder.
    assert_eq!(report, ["Griffübersicht ohne Griffbilder"]);
    check(&mut editor);
    let (text, pictures) = export(editor.session.document()).unwrap();
    let copy = folder.0.join("zurück.mscz");
    write_muse(&copy, &text, &pictures).unwrap();
    let (mut again, report) = open(&copy);
    assert_eq!(report, [""; 0]);
    check(&mut again);
}
/// Ein Satztitel, ein Bild im Rahmen und Texte neben dem Titel bleiben.
/// Systemtext bleibt über MusicXML und MuseScore hinweg Systemtext.
#[test]
fn system_text_stays_for_everyone() {
    let mut e = Editor::create(4, "4/4", "Texte", &["flute".into(), "oboe".into()]).unwrap();
    for (kind, staff, text) in [("score", 0, "Ruhig"), ("text", 1, "Solo")] {
        let wish = json!({"op":"text","kind":kind,"staff":staff,"slot":0,"text":text});
        let reply = e.request(wish.to_string().as_bytes());
        assert!(reply["error"].is_null(), "{reply}");
    }
    let texts = |state: &Value| {
        let marks = state["marks"].as_array().unwrap().iter();
        let own = marks.filter(|m| m["kind"] == "text" || m["kind"] == "score");
        let mut all: Vec<_> = own
            .map(|m| {
                (
                    m["kind"].to_string(),
                    m["staff"].to_string(),
                    m["value"].to_string(),
                )
            })
            .collect();
        all.sort();
        all
    };
    let own = texts(&e.request(br#"{"op":"state"}"#));
    assert_eq!(own.len(), 2);
    let folder = Folder::new();
    for name in ["a.musicxml", "a.mscx"] {
        let path = folder.0.join(name);
        if name.ends_with("mscx") {
            write_muse(&path, &export(e.session.document()).unwrap().0, &[]).unwrap();
        } else {
            std::fs::write(&path, plain(&e)).unwrap();
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let muse = name.ends_with("mscx");
        let sign = if muse {
            "<SystemText>"
        } else {
            "system=\"only-top\""
        };
        assert_eq!(text.matches(sign).count(), 1, "{name}");
        let mut back = open(&path).0;
        assert_eq!(texts(&back.request(br#"{"op":"state"}"#)), own, "{name}");
    }
}
#[test]
fn frames_keep_titles_and_pictures() {
    let folder = Folder::new();
    let part = "<Part><Staff id=\"1\"><StaffType group=\"pitched\"/></Staff>\
        <trackName>Flute</trackName><Instrument><longName>Flöte</longName></Instrument></Part>";
    let bar = |inside: &str| {
        format!(
            "<Measure>{inside}<voice><Rest><durationType>measure</durationType>\
            <duration>4/4</duration></Rest></voice></Measure>"
        )
    };
    let body = format!(
        "<VBox><Text><style>title</style><text>Suite</text></Text><Text><style>frame</style>\
        <text>Widmung</text></Text></VBox>{}<VBox><height>12</height><Text><style>title</style>\
        <text>II. Adagio</text></Text></VBox>{}<VBox><height>9</height><Image><path>punkt.png</path>\
        <linkPath></linkPath><size w=\"8\" h=\"8\"/></Image></VBox>{}<TBox><Text><align>right,top\
        </align><size>15</size><text>Ende</text></Text></TBox>",
        bar(
            "<LayoutBreak><subtype>section</subtype><startWithLongNames>0</startWithLongNames>\
            </LayoutBreak>"
        ),
        bar(""),
        bar("")
    );
    let path = folder.0.join("rahmen.mscz");
    let own = vec![("punkt.png".to_owned(), DOT.to_vec())];
    write_muse(&path, &small("4.70", part, &body), &own).unwrap();
    let check = |editor: &Editor| {
        let score = &editor.session.document().scores[0];
        let own = &score.sections[0];
        assert_eq!((&*own.name, own.untitled), ("II. Adagio", false));
        assert!(!own.restart_staff_names);
        let texts: Vec<_> = score.frames.iter().map(|f| &*f.text).collect();
        assert_eq!(texts, ["Widmung", "", "Ende"]);
        assert_eq!(score.frames[1].picture.unwrap().width, 800);
        let last = &score.frames[2];
        assert_eq!(
            (last.align, last.scale, last.measure),
            (FrameAlign::Right, 150, None)
        );
        assert_eq!(editor.session.document().metadata.title, "Suite");
    };
    let (editor, report) = open(&path);
    assert_eq!(report, [""; 0]);
    check(&editor);
    let (text, pictures) = export(editor.session.document()).unwrap();
    let copy = folder.0.join("rahmen-2.mscz");
    write_muse(&copy, &text, &pictures).unwrap();
    check(&open(&copy).0);
}
/// Alles aus den Paletten von `MuseScore` kommt durch beide Formate zurück.
#[test]
fn every_palette_sign_survives_both_ways() {
    const Q: usize = QUARTER;
    let instruments = ["electric-guitar".into(), "violin".into()];
    let mut e = Editor::create(16, "4/4", "Paletten", &instruments).unwrap();
    let mut ask = |wish: Value| {
        let reply = e.request(wish.to_string().as_bytes());
        assert!(reply["error"].is_null(), "{wish}: {reply}");
        reply
    };
    for i in 0..64 {
        for pitch in [0, 4] {
            ask(json!({"op":"insert","staff":0,"slot":i*Q,"pitch":pitch,"length":-2}));
        }
    }
    let lines = [
        // Dynamik
        "sf",
        "fz",
        "rf",
        "rfz",
        "sff",
        "sffz",
        "sfp",
        "pf",
        // Artikulation
        "staccatissimo",
        "staccatissimo tropfen",
        "staccatissimo strich",
        "betonung",
        "portato",
        "akzent staccato",
        "marcato staccato",
        "marcato tenuto",
        "akzent tenuto",
        // Klammern vor dem Akkord
        "akkordklammer",
        "akkordklammer oben",
        "akkordklammer unten",
        // Pedal
        "pedal",
        "pedal stern",
        "pedal eckig",
        "pedal ende schräg",
        "pedal schräg",
        "pedal anfang schräg",
        // Texte
        "text distort",
        "text jazz tone",
        "text normal",
        "text tremolo",
        "linie alle Vorn",
    ];
    for (i, text) in lines.iter().enumerate() {
        let slot = 2 * i * Q;
        ask(match text.strip_prefix("text ") {
            Some(text) => json!({"op":"text","kind":"text","staff":0,"slot":slot,"text":text}),
            None => json!({"op":"expression","staff":0,"slot":slot,"text":text}),
        });
    }
    for (bar, kind) in [(1, "reverse"), (2, "heavy"), (3, "heavies")] {
        ask(json!({"op":"barline","bar":bar,"kind":kind}));
    }
    ask(json!({"op":"form","kind":"open","first":5,"last":5}));
    ask(json!({"op":"form","kind":"close","first":8,"last":8}));
    ask(json!({"op":"form","kind":"both","first":6,"last":6}));
    ask(json!({"op":"form","kind":"open","first":10,"last":10}));
    ask(json!({"op":"form","kind":"volta","first":11,"last":11,"numbers":[1],"closed":true}));
    ask(json!({"op":"form","kind":"volta","first":12,"last":12,"numbers":[2],"closed":true}));
    ask(json!({"op":"form","kind":"tocoda","first":13,"last":13,"name":"coda"}));
    ask(json!({"op":"form","kind":"coda","first":15,"last":15}));
    let own = plain(&e);
    for sign in [
        "<sf/>",
        "<other-dynamics>sff<",
        "<sfp/>",
        "<pf/>",
        "<spiccato/>",
        "<stress/>",
        "articStaccatissimoAbove",
        "heavy-light",
        ">heavy<",
        "heavy-heavy",
        "velin-slope-end-",
        "line=\"no\"",
        "system=\"only-top\"",
        "<symbol>coda</symbol>",
    ] {
        assert!(own.contains(sign), "{sign} fehlt");
    }
    let folder = Folder::new();
    for name in ["a.musicxml", "a.mscx"] {
        let path = folder.0.join(name);
        if name.ends_with("mscx") {
            write_muse(&path, &export(e.session.document()).unwrap().0, &[]).unwrap();
        } else {
            std::fs::write(&path, plain(&e)).unwrap();
        }
        if let Ok(folder) = std::env::var("VELIN_DUMP") {
            std::fs::copy(&path, Path::new(&folder).join(name)).unwrap();
        }
        let (back, _) = open(&path);
        let back = plain(&back);
        let apart = own.lines().zip(back.lines()).enumerate();
        let apart: Vec<_> = apart.filter(|(_, (a, b))| a != b).take(12).collect();
        assert!(apart.is_empty(), "{name}: {apart:#?}");
        assert_eq!(own.lines().count(), back.lines().count(), "{name}");
    }
}
/// `muse-palette.mscx` hat MuseScore 4.7.8 selbst gesichert.
#[test]
fn musescore_keeps_every_palette_sign() {
    let source = include_str!("../../../../../tests/fixtures/muse-palette.mscx");
    let folder = Folder::new();
    let (own, lost) = open(&folder.file("a.mscx", source));
    assert_eq!(lost, Vec::<String>::new());
    let text = plain(&own);
    for sign in [
        "other-dynamics>sff<",
        "<stress/>",
        "<spiccato/>",
        "articStaccatissimoAbove",
        "velin-top-",
        "velin-bottom-",
        "velin-slope-end-",
        "velin-slopes-",
        "velin-slope-start-",
        "line=\"no\" sign=\"yes\"",
        "heavy-light",
        "heavy-heavy",
        "<symbol>coda</symbol>",
        "system=\"only-top\"",
        ">jazz tone<",
    ] {
        assert!(text.contains(sign), "{sign} fehlt");
    }
}
#[test]
fn single_repeat_signs_find_their_other_end() {
    let mut e = Editor::create(12, "4/4", "Wiederholungen", &["flute".into()]).unwrap();
    let mut blocks = |kind: &str, bar: usize| {
        let wish = json!({"op":"form","kind":kind,"first":bar,"last":bar});
        let reply = e.request(wish.to_string().as_bytes());
        assert!(reply["error"].is_null(), "{wish}: {reply}");
        let score = &e.session.document().scores[0];
        let grid = TickGrid::new(score).unwrap();
        let form = velin_playback::form::Form::read(score, &grid).map_err(|p| p.text);
        let mut all: Vec<_> = form
            .unwrap()
            .blocks
            .iter()
            .map(|b| (b.from, b.to))
            .collect();
        all.sort_unstable();
        all
    };
    // Ein Ende allein beginnt am Anfang, ein Anfang verkürzt von vorn.
    assert_eq!(blocks("close", 5), [(0, 6)]);
    assert_eq!(blocks("open", 2), [(2, 6)]);
    // Ein Anfang allein reicht bis zum Schluss, ein Ende kürzt ihn.
    assert_eq!(blocks("open", 8), [(2, 6), (8, 12)]);
    assert_eq!(blocks("close", 9), [(2, 6), (8, 10)]);
    // Beides in einem teilt den Bereich, ein zweites Mal nimmt weg.
    assert_eq!(blocks("both", 3), [(2, 4), (4, 6), (8, 10)]);
    assert_eq!(blocks("open", 4), [(2, 4), (8, 10)]);
    assert_eq!(blocks("close", 9), [(2, 4)]);
    assert_eq!(blocks("close", 7), [(2, 4), (4, 8)]);
    // Auf einen Anfang allein dürfen gleich Klammern folgen.
    assert_eq!(blocks("open", 8), [(2, 4), (4, 8), (8, 12)]);
    for (bar, number) in [(9, 1), (10, 2)] {
        let wish = json!({"op":"form","kind":"volta","first":bar,"last":bar,"numbers":[number]});
        let reply = e.request(wish.to_string().as_bytes());
        assert!(reply["error"].is_null(), "{wish}: {reply}");
    }
    let score = &e.session.document().scores[0];
    let grid = TickGrid::new(score).unwrap();
    let form = velin_playback::form::Form::read(score, &grid);
    let form = form.map_err(|p| p.text).unwrap();
    let last = form.blocks.iter().find(|b| b.from == 8).unwrap();
    assert_eq!((last.to, last.region(), last.endings.len()), (10, 11, 2));
}
/// Ein Stück mit Tempoverlauf, Wechseln, Stichnoten und Vorzeichen.
fn varied() -> String {
    let part = "<Part id=\"1\"><Staff id=\"1\"><StaffType group=\"pitched\"/></Staff>\
        <Instrument id=\"violins\"><longName>Violinen</longName>\
        <trackName>Violins (section)</trackName></Instrument></Part>";
    let note = |more: &str, own: &str| {
        format!(
            "<Chord>{more}<durationType>half</durationType><Note>{own}<pitch>74</pitch>\
            <tpc>16</tpc></Note></Chord>"
        )
    };
    let change = |id: &str, by: &str, text: &str| {
        format!(
            "<InstrumentChange><Instrument id=\"{id}\"><longName>x</longName>{by}</Instrument>\
            <init>1</init><text>{text}</text></InstrumentChange>"
        )
    };
    let tempo = |kind: &str, pace: f64, text: &str| {
        format!("<Tempo>{kind}<tempo>{pace}</tempo><text>{text}</text></Tempo>")
    };
    let line = |body: &str| format!("<Spanner type=\"GradualTempoChange\">{body}</Spanner>");
    let begin = line(
        "<GradualTempoChange><tempoChangeType>ritardando</tempoChangeType>\
        <beginText>rit.</beginText></GradualTempoChange>\
        <next><location><measures>1</measures></location></next>",
    );
    let end = line("<prev><location><measures>-1</measures></location></prev>");
    let clarinet = "<transposeDiatonic>-1</transposeDiatonic>\
        <transposeChromatic>-2</transposeChromatic>";
    let sharp = "<Accidental><role>1</role><subtype>accidentalNatural</subtype></Accidental>";
    let bars = [
        tempo("", 190. / 60., "Schnell") + &note("", "") + &note("", ""),
        begin + &change("violin", "", "Solo") + &note("", sharp) + &note("", ""),
        end + &tempo("<type>aTempo</type>", 2., "a tempo")
            + &note("<small>1</small>", "")
            + "<Rest><small>1</small><durationType>half</durationType></Rest>",
        // Vor diesem Wechsel klingt schon etwas.
        note("<acciaccatura/>", sharp).replace("half", "eighth")
            + &note("", "")
            + &change("bb-clarinet", clarinet, "Klarinette")
            + &note("", ""),
        note("<small>1</small>", "<play>0</play>")
            + "<Chord><durationType>half</durationType><Note><small>1</small><pitch>74</pitch>\
               <tpc>16</tpc></Note><Note><pitch>77</pitch><tpc>13</tpc></Note></Chord>",
    ];
    let bars = bars.map(|b| format!("<Measure><voice>{b}</voice></Measure>"));
    small("4.70", part, &bars.concat())
}
#[test]
fn small_notes_changes_and_a_tempo_come_and_go() {
    let folder = Folder::new();
    let (editor, report) = open(&folder.file("a.mscx", &varied()));
    assert_eq!(
        report,
        ["Instrumentenwechsel mitten im Takt, sie gelten ab dem nächsten"]
    );
    let check = |editor: &Editor, muse: bool| {
        let score = &editor.session.document().scores[0];
        let grid = TickGrid::new(score).unwrap();
        // „a tempo“ führt vor das Ritardando, nicht auf die 120 der Datei.
        let paces = velin_playback::paces(score, &grid).unwrap();
        assert!((paces.values().next().unwrap().0 - 190.).abs() < 0.01);
        let back = score.marks.iter().any(|m| {
            m.kind == MarkKind::Tempo && m.parameters == MarkParameters::Text("a tempo".into())
        });
        assert!(back);
        let changes: Vec<_> = score.instruments[0]
            .change_lane
            .iter()
            .map(|c| {
                let bar = grid.locate(grid.position(c.start).unwrap()).unwrap().0;
                (bar, &*c.profile_id, c.label.as_deref())
            })
            .collect();
        let name = velin_instruments::profile("bb-clarinet").unwrap().id;
        assert_eq!(
            changes,
            [(1, "violin", Some("Solo")), (4, name, Some("Klarinette"))]
        );
        // Der Klang bleibt, geschrieben wird für das neue Instrument.
        assert_eq!(notes(editor, 0, 0).matches(":74").count(), 9);
        let own = |bar: usize| &score.staff_at(0).unwrap().measures[bar].voices.voices[0];
        assert_eq!(own(4)[0].look.silent, muse);
        assert_eq!(own(4)[0].playback == PlaybackMode::Off, muse);
        assert!(own(2)[0].look.small && own(4)[0].look.small && !own(4)[1].look.small);
        assert!(!own(0)[0].look.small);
        let rest = own(2).iter().find(|e| matches!(e.kind, EventKind::Rest(_)));
        assert!(rest.is_none_or(|r| r.look.small));
        let EventKind::Chord { heads } = &own(4)[1].kind else {
            panic!()
        };
        assert_eq!(heads.iter().filter(|h| h.look.small).count(), 1);
        let EventKind::Chord { heads } = &own(1)[0].kind else {
            panic!()
        };
        assert_eq!(heads[0].look.sign, velin_model::SignLook::Show);
        // Auch die Vorschlagsnote zeigt ihr Vorzeichen.
        let small = &own(3)[0].grace[0].notes[0].heads[0];
        assert_eq!(small.look.sign, velin_model::SignLook::Show);
        let mut fresh = Editor::new().unwrap();
        fresh.session = DocumentSession::new(editor.session.document().clone()).unwrap();
        let all = fresh.request(br#"{"op":"state","since":0}"#);
        let drawn = all["plans"][3]["small"].as_array().unwrap();
        assert!(drawn.iter().any(|g| g[0] == "\u{e261}"), "{drawn:?}");
    };
    check(&editor, true);
    // Über MusicXML und zurück nach MuseScore bleibt alles stehen.
    let xml = plain(&editor);
    assert!(xml.contains("<type size=\"cue\">") && xml.contains("<cue/>"));
    let (own, _) = foreign(&folder.file("a.musicxml", &xml), musicxml::Take::default()).unwrap();
    check(&own, true);
    let (text, _) = export(editor.session.document()).unwrap();
    let (own, _) = open(&folder.file("b.mscx", &text));
    check(&own, true);
}
