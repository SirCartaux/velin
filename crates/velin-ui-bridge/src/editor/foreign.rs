//! Prüfungen für Guitar Pro und die anderen Formate, die Vélin nur liest.
use super::*;
#[path = "foreign_files.rs"]
mod files;

/// Liest eine Datei mit diesem Inhalt wie der Befehl „Öffnen“.
fn open(name: &str, data: &[u8]) -> Result<(Editor, Vec<String>)> {
    let folder = std::env::temp_dir().join(format!("velin-foreign-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder)?;
    let path = folder.join(name);
    std::fs::write(&path, data)?;
    let own = super::foreign(&path, musicxml::Take::default());
    std::fs::remove_dir_all(&folder)?;
    own
}
/// Was eine Datei ergab: Baum der MusicXML-Ausgabe und Verluste.
fn tree(name: &str, data: &[u8]) -> velin_format::xml::Node {
    let (editor, lost) = open(name, data).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(lost, Vec::<String>::new(), "{name}");
    let text = musicxml::export(editor.session.document()).unwrap();
    velin_format::xml::parse(&text).unwrap()
}
fn deep<'a>(node: &'a velin_format::xml::Node, name: &str) -> Vec<&'a velin_format::xml::Node> {
    let mut all = Vec::new();
    for own in &node.children {
        if own.name == name {
            all.push(own);
        }
        all.extend(deep(own, name));
    }
    all
}
fn texts(node: &velin_format::xml::Node, name: &str) -> Vec<String> {
    let all = deep(node, name).into_iter();
    all.map(|n| n.text().trim().to_owned()).collect()
}
/// Noten wie `F#5 quarter`, Vorschläge mit `~`, Pausen mit `-`.
fn notes(node: &velin_format::xml::Node) -> Vec<String> {
    let name = |note: &&velin_format::xml::Node| {
        let kind = note.value("type").unwrap_or("bar");
        let dots = ".".repeat(note.all("dot").count());
        let Some(pitch) = note.child("pitch") else {
            return format!("- {kind}{dots}");
        };
        let sign = match pitch.value("alter") {
            Some("1") => "#",
            Some("-1") => "b",
            Some(own) => own,
            None => "",
        };
        let small = if note.child("grace").is_some() {
            "~"
        } else {
            ""
        };
        let (step, octave) = (pitch.value("step").unwrap(), pitch.value("octave").unwrap());
        format!("{small}{step}{sign}{octave} {kind}{dots}")
    };
    deep(node, "note").iter().map(name).collect()
}

/// Dieselbe kleine Gitarrenstimme in jedem Format: sechs Saiten, Stimmung,
/// Bundfolge, Aufschlag, gezogene Saite und Vibrato.
#[test]
fn reads_strings_frets_and_effects_from_every_guitar_format() {
    for (name, data) in [
        ("two.gtp", files::gtp()),
        ("three.gp3", files::gp(300)),
        ("four.gp4", files::gp(406)),
        ("five.gp5", files::gp(510)),
        ("six.gpx", files::gpx()),
        ("seven.gp", files::gp_zip()),
        ("tab.ptb", files::ptb(false)),
    ] {
        let (editor, _) = open(name, &data).unwrap();
        let part = &editor.session.document().scores[0].instruments[0];
        let open = velin_tuning::strings(part).map(|s| s.open);
        assert_eq!(banks::program(part), 25, "{name}");
        assert_eq!(
            open,
            Some(files::STRINGS.map(|s| s as u8).to_vec()),
            "{name}"
        );

        let own = tree(name, &data);
        let one = |tag: &str| texts(&own, tag);
        assert_eq!(one("work-title"), ["Six Strings"], "{name}");
        assert_eq!(one("part-name"), ["Guitar"], "{name}");
        assert_eq!(one("fifths"), ["1"], "{name}");
        assert_eq!(one("per-minute"), ["96"], "{name}");
        // Geschrieben steht die Gitarre eine Oktave höher.
        let written = ["G3 quarter", "A3 quarter", "A4 quarter", "A5 quarter"];
        assert_eq!(notes(&own), written, "{name}");
        let string = one("string").into_iter().zip(one("fret"));
        let string: Vec<_> = string.collect();
        let wanted = files::TONES.map(|(s, f)| (s.to_string(), f.to_string()));
        assert_eq!(string, wanted, "{name}");
        // Der Aufschlag reicht von der ersten zur zweiten Note, zwei
        // Halbtöne steigt die dritte.
        let all = deep(&own, "note");
        let ends = |i: usize| {
            let own = deep(all[i], "hammer-on").into_iter();
            let own = own.filter_map(|h| h.attribute("type").map(str::to_owned));
            own.collect::<Vec<_>>()
        };
        assert_eq!([ends(0), ends(1)], [["start"], ["stop"]], "{name}");
        let bends: Vec<_> = all.iter().map(|n| texts(n, "bend-alter")).collect();
        assert_eq!(
            bends,
            [vec![], vec![], vec!["2".to_owned()], vec![]],
            "{name}"
        );
        assert!(one("words").iter().any(|w| w == "vib."), "{name}");
    }
}
#[test]
fn reads_repeats_and_marks_from_power_tab() {
    let own = tree("tab.ptb", &files::ptb(false));
    assert_eq!(texts(&own, "creator"), ["Somebody"]);
    assert_eq!(texts(&own, "rehearsal"), ["A"]);
    let own = deep(&own, "repeat");
    let own: Vec<_> = own
        .iter()
        .map(|r| (r.attribute("direction"), r.attribute("times")))
        .collect();
    assert_eq!(
        own,
        [(Some("forward"), None), (Some("backward"), Some("3"))]
    );
}
#[test]
fn reads_two_guitars_from_power_tab() {
    let own = tree("two.ptb", &files::ptb(true));
    assert_eq!(texts(&own, "part-name"), ["Guitar", "Second"]);
    let parts: Vec<_> = own.all("part").collect();
    let frets = |part: &velin_format::xml::Node| {
        let all = texts(part, "string").into_iter().zip(texts(part, "fret"));
        all.map(|(s, f)| s + "/" + &f).collect::<Vec<_>>()
    };
    assert_eq!(frets(parts[0]), ["6/3", "6/5", "3/2", "1/5"]);
    let mut second = frets(parts[1]);
    second.sort();
    assert_eq!(second, ["2/8", "3/9"]);
}
#[test]
fn reads_overture() {
    let own = tree("clarinet.ove", &files::ove());
    assert_eq!(texts(&own, "work-title"), ["Overture"]);
    assert_eq!(texts(&own, "part-name"), ["Clarinet"]);
    assert_eq!(texts(&own, "chromatic"), ["-2"]);
    assert_eq!(texts(&own, "fifths"), ["2"]);
    assert_eq!(notes(&own), ["E5 quarter", "G5 quarter", "- half"]);
}
#[test]
fn reads_both_capella_formats_alike() {
    for (name, data) in [("old.cap", files::cap()), ("new.capx", files::capx())] {
        let own = tree(name, &data);
        assert_eq!(texts(&own, "work-title"), ["Capella"], "{name}");
        assert_eq!(texts(&own, "creator"), ["Nobody"], "{name}");
        assert_eq!(texts(&own, "part-name"), ["Flute"], "{name}");
        let (editor, _) = open(name, &data).unwrap();
        let part = &editor.session.document().scores[0].instruments[0];
        assert_eq!(banks::program(part), 73, "{name}");
        assert_eq!(texts(&own, "fifths"), ["2"], "{name}");
        assert_eq!(texts(&own, "per-minute"), ["90"], "{name}");
        let bars = deep(&own, "measure");
        let bars: Vec<_> = bars.into_iter().map(notes).collect();
        let first = ["D5 half", "F#5 half", "- half", "A4 whole"];
        assert_eq!(
            bars,
            [first.as_slice(), &["D5 whole", "G4 whole"]],
            "{name}"
        );
        assert_eq!(deep(&own, "chord").len(), 1, "{name}");
    }
}
#[test]
fn reads_bagpipe_tunes_with_their_graces() {
    let own = tree("march.bww", files::BWW.as_bytes());
    assert_eq!(texts(&own, "work-title"), ["Bagpipe"]);
    assert_eq!(texts(&own, "beats"), ["2"]);
    let wanted = [
        "~G5 32nd",
        "A4 quarter.",
        "D5 eighth.",
        "E5 16th",
        "~F#5 32nd",
        "~G5 32nd",
        "F#5 quarter",
        "A5 quarter",
    ];
    assert_eq!(notes(&own), wanted);
    assert_eq!(deep(&own, "repeat").len(), 2);
}
#[test]
fn reads_chords_form_and_melody_from_band_in_a_box() {
    // Dieselbe Datei heißt für Melodien `.MGU`.
    for name in ["box.SGU", "box.mgu"] {
        let own = tree(name, &files::sgu());
        let chords: Vec<_> = deep(&own, "harmony")
            .iter()
            .map(|h| {
                let kind = h.child("kind").and_then(|k| k.attribute("text"));
                let bass = texts(h, "bass-step").concat();
                (
                    texts(h, "root-step").concat(),
                    kind.unwrap_or("").to_owned(),
                    bass,
                )
            })
            .collect();
        let wanted = [("G", "m7", ""), ("C", "7", "E"), ("F", "", "")];
        let wanted = wanted.map(|w| (w.0.to_owned(), w.1.to_owned(), w.2.to_owned()));
        assert_eq!(chords, wanted, "{name}");
        assert_eq!(
            notes(&own),
            ["G4 quarter", "C5 quarter", "Bb4 half", "- bar"]
        );
        assert_eq!(texts(&own, "per-minute"), ["120"]);
        let times = deep(&own, "repeat").into_iter();
        let times: Vec<_> = times.filter_map(|r| r.attribute("times")).collect();
        assert_eq!(times, ["3"]);
    }
}
#[test]
fn tells_muse_data_from_markdown() {
    let own = tree("tune.md", files::MUSEDATA.as_bytes());
    assert_eq!(texts(&own, "work-title"), ["Muse Tune"]);
    assert_eq!(texts(&own, "part-name"), ["Violin"]);
    let wanted = [
        "G4 quarter",
        "B4 quarter",
        "D5 quarter",
        "A4 eighth",
        "B4 eighth",
        "G4 half.",
    ];
    assert_eq!(notes(&own), wanted);
    assert_eq!(deep(&own, "slur").len(), 2);
    assert_eq!(deep(&own, "staccato").len(), 1);

    let text = b"# Notes\n\n$ K: price\n\nG4 is a tone, Q: which one?\n";
    assert!(open("readme.md", text).is_err());
}
/// Abgeschnittene Dateien melden einen Fehler oder lesen, was da ist.
#[test]
fn survives_damaged_files() {
    for (name, data) in [
        ("a.gtp", files::gtp()),
        ("a.gp3", files::gp(300)),
        ("a.gp4", files::gp(406)),
        ("a.gp5", files::gp(510)),
        ("a.gpx", files::gpx()),
        ("a.gp", files::gp_zip()),
        ("a.ptb", files::ptb(false)),
        ("a.ove", files::ove()),
        ("a.cap", files::cap()),
        ("a.capx", files::capx()),
        ("a.sgu", files::sgu()),
        ("a.bww", files::BWW.into()),
        ("a.md", files::MUSEDATA.into()),
    ] {
        for part in 1..16 {
            open(name, &data[..data.len() * part / 16]).ok();
            let mut own = data.clone();
            let at = own.len() * part / 16;
            own[at] ^= 0xff;
            open(name, &own).ok();
        }
    }
}
/// Eine Klammer über dem fünften Durchgang braucht fünf Durchgänge.
#[test]
fn repeats_as_often_as_the_highest_ending() {
    let text = "<score-partwise version=\"4.0\"><part-list><score-part id=\"P\">\
        <part-name>A</part-name></score-part></part-list><part id=\"P\">\
        <measure number=\"1\"><attributes><divisions>1</divisions><time><beats>4</beats>\
        <beat-type>4</beat-type></time></attributes>\
        <barline location=\"left\"><repeat direction=\"forward\"/></barline>\
        <harmony><root><root-step>C</root-step></root><kind>major</kind></harmony>\
        <harmony><root><root-step>G</root-step></root><kind>dominant</kind><offset>2</offset></harmony>\
        <note><pitch><step>C</step><octave>5</octave></pitch><duration>4</duration><type>whole</type></note>\
        </measure><measure number=\"2\">\
        <barline location=\"left\"><ending number=\"1,2\" type=\"start\"/></barline>\
        <note><rest measure=\"yes\"/><duration>4</duration></note>\
        <barline location=\"right\"><ending number=\"1,2\" type=\"stop\"/>\
        <repeat direction=\"backward\"/></barline></measure>\
        <measure number=\"3\">\
        <barline location=\"left\"><ending number=\"3,4,5\" type=\"start\"/></barline>\
        <note><rest measure=\"yes\"/><duration>4</duration></note>\
        <barline location=\"right\"><ending number=\"3,4,5\" type=\"stop\"/>\
        <repeat direction=\"backward\"/></barline></measure>\
        </part></score-partwise>";
    let own = tree("ending.musicxml", text.as_bytes());
    let times = deep(&own, "repeat").into_iter();
    let times: Vec<_> = times.filter_map(|r| r.attribute("times")).collect();
    assert_eq!(times, ["5"]);
    // Zwei Akkorde über einer Note behalten ihre Stellen.
    let own = texts(&own, "root-step");
    assert_eq!(own, ["C", "G"]);
}

/// Liest alle Dateien eines Ordners und schreibt sie als MusicXML. Damit
/// lassen sich fremde Beispiele von Hand gegen andere Programme halten:
/// `VELIN_FOREIGN=von:nach cargo test -p velin-ui-bridge foreign -- --ignored`
#[test]
#[ignore = "braucht einen Ordner mit Beispieldateien"]
fn reads_a_folder() {
    let Ok(places) = std::env::var("VELIN_FOREIGN") else {
        return;
    };
    let (from, to) = places.split_once(':').unwrap();
    let mut all: Vec<_> = std::fs::read_dir(from)
        .unwrap()
        .collect::<std::io::Result<_>>()
        .unwrap();
    all.sort_by_key(std::fs::DirEntry::path);
    for file in all {
        let path = file.path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let read = std::panic::catch_unwind(|| {
            let (editor, lines) = super::foreign(&path, musicxml::Take::default())?;
            Ok::<_, Box<dyn std::error::Error>>((
                musicxml::export(editor.session.document())?,
                lines,
            ))
        });
        match read {
            Ok(Ok((text, lines))) => {
                std::fs::write(format!("{to}/{name}.musicxml"), text).unwrap();
                println!("ok {name}: {}", lines.join("; "));
            }
            Ok(Err(error)) => println!("FEHLER {name}: {error}"),
            Err(_) => println!("ABSTURZ {name}"),
        }
    }
}
