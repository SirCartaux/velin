//! MEI nach dem Umfang „Basic“ über den Baum von MusicXML.
//!
//! Beide Richtungen laufen über MusicXML: Was dort ankommt, kommt auch hier an,
//! und der Bericht nennt, was MEI Basic oder Vélin nicht kennt.
use super::*;
use musicxml::Out;
use std::collections::{BTreeMap, HashMap, HashSet};
use velin_format::xml::{Node, escape};
use velin_notation::ChordSymbol;

mod read;
mod write;
pub(super) use read::import;

/// Schreibt MEI und nennt, was in dieser Fassung fehlt. Dazu wird die Datei
/// gleich wieder gelesen, so bleibt die Auskunft ohne eigene Liste richtig.
pub(super) fn export(document: &Document) -> Result<(String, Vec<String>)> {
    let text = write::export(document)?;
    let (back, _) = import(&velin_format::xml::parse(&text)?, musicxml::Take::default())?;
    let count = |document: &Document| {
        let mut all: BTreeMap<&'static str, usize> = BTreeMap::new();
        for mark in document.scores.iter().flat_map(|s| &s.marks) {
            *all.entry(named(mark.kind)).or_default() += 1;
        }
        all
    };
    let after = count(back.session.document());
    let lost = count(document).into_iter().filter_map(|(name, n)| {
        let gone = n.saturating_sub(after.get(name).copied().unwrap_or(0));
        (gone > 0).then(|| format!("{name}: {gone}"))
    });
    Ok((text, lost.collect()))
}
fn named(kind: MarkKind) -> &'static str {
    match kind {
        MarkKind::Tie | MarkKind::TieIn => "Haltebögen",
        MarkKind::Slur => "Bögen",
        MarkKind::Glissando => "Glissandi",
        MarkKind::HammerOn => "Hammer-ons",
        MarkKind::TwoNoteTremolo | MarkKind::Tremolo => "Tremoli",
        MarkKind::Arpeggio => "Arpeggien",
        MarkKind::Articulation | MarkKind::Ornament | MarkKind::Breath => "Zeichen an Noten",
        MarkKind::Lyric => "Silben",
        MarkKind::Fingering => "Fingersätze",
        MarkKind::Fretboard => "Griffbilder",
        MarkKind::HarpPedal => "Harfenpedale",
        MarkKind::Figures => "Generalbass",
        MarkKind::TechniqueLine => "Techniklinien",
        MarkKind::Symbol => "Freie Symbole",
        MarkKind::BarRepeat => "Faulenzer",
        _ => "Angaben neben den Zeilen",
    }
}

/// Oktavierung: Zeile, Beginn und Ende als Takt und Zeit, Versatz in Oktaven.
type Lift<T> = (usize, (usize, T), (usize, T), i32);
const WHOLE: f64 = TickGrid::WHOLE as f64;
/// Notenwerte in MusicXML und MEI.
const DURATIONS: [(&str, &str); 11] = [
    ("long", "long"),
    ("breve", "breve"),
    ("whole", "1"),
    ("half", "2"),
    ("quarter", "4"),
    ("eighth", "8"),
    ("16th", "16"),
    ("32nd", "32"),
    ("64th", "64"),
    ("128th", "128"),
    ("256th", "256"),
];
/// Noten in Tempoangaben nach SMuFL.
const GLYPHS: [(char, &str); 10] = [
    ('\u{eca2}', "1"),
    ('\u{eca3}', "2"),
    ('\u{eca5}', "4"),
    ('\u{eca7}', "8"),
    ('\u{eca9}', "16"),
    ('\u{e1d2}', "1"),
    ('\u{e1d3}', "2"),
    ('\u{e1d5}', "4"),
    ('\u{e1d7}', "8"),
    ('\u{e1d9}', "16"),
];
/// Vorzeichen in MusicXML und MEI.
const SIGNS: [(&str, &str); 6] = [
    ("flat-flat", "ff"),
    ("flat", "f"),
    ("natural", "n"),
    ("sharp", "s"),
    ("double-sharp", "x"),
    ("double-sharp", "ss"),
];
/// Artikulationen, ab der zehnten Zeile technische Zeichen.
const ARTICULATIONS: [(&str, &str); 15] = [
    ("staccato", "stacc"),
    ("tenuto", "ten"),
    ("staccatissimo", "stacciss"),
    ("accent", "acc"),
    ("strong-accent", "marc"),
    ("soft-accent", "acc-soft"),
    ("spiccato", "spicc"),
    ("scoop", "scoop"),
    ("stress", "stress"),
    ("down-bow", "dnbow"),
    ("up-bow", "upbow"),
    ("open", "open"),
    ("stopped", "stop"),
    ("harmonic", "harm"),
    ("snap-pizzicato", "snap"),
];
/// Dynamikzeichen. Alle außer „sff“ kennt MusicXML als Element.
const DYNAMICS: [&str; 23] = [
    "sff", "p", "pp", "ppp", "pppp", "f", "ff", "fff", "ffff", "mp", "mf", "sf", "sfp", "sfpp",
    "fp", "rf", "rfz", "sfz", "sffz", "fz", "n", "pf", "sfzp",
];

#[cfg(test)]
mod tests {
    use super::*;
    const Q: usize = TickGrid::WHOLE / 4;
    const E: usize = Q / 2;

    fn ok(e: &mut Editor, command: Value) {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
    }
    /// Flöte in C, Klarinette in B und Klavier mit fast allen Zeichen.
    fn piece() -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":8,"meter":"4/4","title":"Stück & <Probe>",
                "key":"b-dur","ensemble":["flute","bb-clarinet","piano"]}),
        );
        ok(
            &mut e,
            json!({"op":"credits","title":"Stück & <Probe>","author":"Anna Beispiel"}),
        );
        for (staff, slot, pitch, length) in [
            (0, 0, 7, -2),
            (0, Q, 8, -3),
            (0, Q + E, 9, -3),
            (0, 2 * Q, 10, -4),
            (0, 2 * Q + E / 2, 9, -4),
            (0, 2 * Q + E, 8, -3),
            (0, 3 * Q, 7, -2),
            (0, 4 * Q, 7, -1),
            (0, 6 * Q, 8, -1),
            (0, 8 * Q, 8, 0),
            (1, 0, 4, -1),
            (1, 2 * Q, 5, -1),
            (1, 4 * Q, 6, 0),
            (2, 0, 2, -2),
            (2, 0, 4, -2),
            (2, 0, 7, -2),
            (2, Q, 3, -2),
            (2, 2 * Q, 4, -1),
            (3, 0, -7, -1),
            (3, 2 * Q, -5, -2),
            (3, 3 * Q, -4, -2),
            (3, 4 * Q, -7, 0),
            (0, 16 * Q, 9, -2),
            (0, 17 * Q, 10, -2),
            (0, 18 * Q, 11, -2),
        ] {
            ok(
                &mut e,
                json!({"op":"insert","staff":staff,"slot":slot,"pitch":pitch,"length":length}),
            );
        }
        ok(
            &mut e,
            json!({"op":"insert","staff":2,"slot":4*Q,"pitch":0,"length":-1,"voice":1}),
        );
        for (staff, slot, end, text) in [
            (0, 0, None, "tempo 96"),
            (0, 0, None, "staccato"),
            (0, 0, None, "mf"),
            (0, Q, None, "accent"),
            (0, Q, None, "tenuto"),
            (0, 3 * Q, None, "triller"),
            (0, 4 * Q, None, "mordent"),
            (0, 6 * Q, None, "doppelschlag"),
            (0, 0, Some(Q + E), "bogen"),
            (0, 4 * Q, Some(6 * Q), "<"),
            (1, 0, Some(2 * Q), ">"),
            (1, 4 * Q, None, "tremolo 3"),
            (1, 4 * Q, None, "fermate"),
            (2, Q, None, "vorschlag cis"),
            (2, 2 * Q, None, "vorschlag lang e"),
            (3, 0, Some(4 * Q), "pedal"),
            (0, 16 * Q, Some(17 * Q), "8va"),
            (2, 0, None, "p"),
        ] {
            let mut command = json!({"op":"expression","staff":staff,"slot":slot,"text":text});
            if let Some(end) = end {
                command["end"] = json!(end);
            }
            ok(&mut e, command);
        }
        for command in [
            json!({"op":"insert","staff":0,"slot":0,"pitch":7,"length":-2,"alter":0}),
            json!({"op":"tie","staff":0,"slot":6*Q,"length":-1}),
            json!({"op":"lyrics","staff":0,"slot":0,"verse":1,"text":"Mor-gen kommt_"}),
            json!({"op":"lyrics","staff":0,"slot":0,"verse":2,"text":"A-bend"}),
            json!({"op":"text","kind":"chord","staff":2,"slot":0,"text":"Cm7/Eb"}),
            json!({"op":"text","kind":"chord","staff":2,"slot":4*Q,"text":"F7"}),
            json!({"op":"text","kind":"mark","staff":0,"slot":4*Q,"text":"A"}),
            json!({"op":"form","kind":"repeat","first":1,"last":3,"count":2}),
            json!({"op":"form","kind":"volta","first":3,"last":3,"numbers":[1]}),
            json!({"op":"form","kind":"volta","first":4,"last":4,"numbers":[2]}),
            json!({"op":"clef","staff":3,"slot":4*Q,"text":"violin"}),
            json!({"op":"meter","first":5,"last":7,"text":"6/8"}),
            json!({"op":"key","first":5,"last":7,"text":"d-dur","notes":"keep"}),
            json!({"op":"barline","bar":0,"kind":"double"}),
            json!({"op":"insert","staff":2,"slot":20*Q,"pitch":7,"length":-3,"tuplet":[3,2]}),
            json!({"op":"insert","staff":2,"slot":20*Q+E*2/3,"pitch":8,"length":-3,"tuplet":[3,2]}),
            json!({"op":"insert","staff":2,"slot":20*Q+E*4/3,"pitch":9,"length":-3,"tuplet":[3,2]}),
        ] {
            ok(&mut e, command);
        }
        e
    }
    /// Zeilen, in denen sich zwei Dateien unterscheiden.
    fn differences(a: &str, b: &str) -> Vec<String> {
        let (a, b): (Vec<_>, Vec<_>) = (a.lines().collect(), b.lines().collect());
        let at = a.iter().zip(&b).position(|(a, b)| a != b);
        let at = at.or((a.len() != b.len()).then(|| a.len().min(b.len())));
        at.map_or(Vec::new(), |at| {
            let from = at.saturating_sub(12);
            let show = |own: &[&str]| own[from.min(own.len())..(at + 6).min(own.len())].join("\n");
            vec![show(&a), show(&b)]
        })
    }
    /// Schreibt, liest und vergleicht.
    fn survives(e: &Editor, name: &str) {
        let before = musicxml::export(e.session.document()).unwrap();
        let (mei, lost) = export(e.session.document()).unwrap();
        if let Ok(folder) = std::env::var("VELIN_DUMP") {
            std::fs::write(format!("{folder}/{name}.musicxml"), &before).unwrap();
            std::fs::write(format!("{folder}/{name}.mei"), &mei).unwrap();
        }
        let (back, report) = read(&mei);
        let after = musicxml::export(back.session.document()).unwrap();
        for text in differences(&before, &after) {
            println!("-----\n{text}");
        }
        assert_eq!((report, lost), (Vec::<String>::new(), Vec::<String>::new()));
        assert!(before == after, "{name}");
    }
    fn read(text: &str) -> (Editor, Vec<String>) {
        import(&velin_format::xml::parse(text).unwrap(), Default::default()).unwrap()
    }
    /// MS-291: Alles kommt über MEI unverändert zurück.
    #[test]
    fn round_trip_keeps_the_piece() {
        survives(&piece(), "velin");
    }
    /// Seltenere Zeichen, Teilungen und Sprünge.
    #[test]
    fn round_trip_keeps_rare_signs() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":12,"meter":"4/4","title":"Selten",
                "ensemble":["violin","piano"]}),
        );
        ok(
            &mut e,
            json!({"op":"details","title":"Selten","subtitle":"Zweiter Titel","author":"A. B.",
                "lyricist":"C. D.","rights":"© 2026 A. B."}),
        );
        for k in 0..8 {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":k*Q,"pitch":2+k,"length":-2}),
            );
            ok(
                &mut e,
                json!({"op":"insert","staff":1,"slot":k*Q,"pitch":k,"length":-2}),
            );
            ok(
                &mut e,
                json!({"op":"insert","staff":1,"slot":k*Q,"pitch":k+2,"length":-2}),
            );
        }
        for k in 0..2 {
            ok(
                &mut e,
                json!({"op":"insert","staff":1,"slot":8*Q+k*E,"pitch":k,"length":-3}),
            );
        }
        // Sechzehntel mit geteiltem zweiten Balken und eine Quintole im Balken.
        for k in 0..8 {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":8*Q+k*Q/4,"pitch":5,"length":-4}),
            );
        }
        for k in 0..5 {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":12*Q+k*Q/5,"pitch":k,"length":-4,"tuplet":[5,4]}),
            );
        }
        for (staff, slot, end, text) in [
            (0, 0, None, "portamento"),
            (0, 2 * Q, None, "glissando"),
            (1, 0, None, "arpeggio auf"),
            (1, Q, None, "arpeggio"),
            (1, 2 * Q, None, "wechseltremolo 3"),
            (0, 4 * Q, None, "nachschlag c d"),
            (0, 5 * Q, None, "atem"),
            (0, 6 * Q, None, "zäsur"),
            (0, 5 * Q, None, "abstrich"),
            (0, 6 * Q, None, "aufstrich"),
            (0, 7 * Q, None, "flageolett"),
            (0, 3 * Q, None, "wirbel"),
            (0, 8 * Q, Some(12 * Q), "15ma"),
            (1, 4 * Q, Some(6 * Q), "8vb"),
            (0, 4 * Q, Some(8 * Q), "cresc."),
            (0, 16 * Q, Some(20 * Q), "rit."),
            (0, 0, None, "tempo Allegro"),
            (0, 20 * Q, None, "a tempo"),
            (0, 7 * Q, None, "laissez vibrer"),
        ] {
            let mut command = json!({"op":"expression","staff":staff,"slot":slot,"text":text});
            if let Some(end) = end {
                command["end"] = json!(end);
            }
            ok(&mut e, command);
        }
        for command in [
            json!({"op":"form","kind":"segno","first":1,"last":1}),
            json!({"op":"form","kind":"tocoda","first":3,"last":3}),
            json!({"op":"form","kind":"dalsegno","first":7,"last":7,"until":"coda"}),
            json!({"op":"form","kind":"coda","first":9,"last":9}),
            json!({"op":"barline","bar":4,"kind":"dashed"}),
            json!({"op":"barline","bar":5,"kind":"dotted"}),
            json!({"op":"barline","bar":10,"kind":"end"}),
            json!({"op":"text","kind":"text","staff":0,"slot":8*Q,"text":"dolce & <leise>"}),
            json!({"op":"text","kind":"chord","staff":0,"slot":0,"text":"B"}),
            json!({"op":"text","kind":"chord","staff":0,"slot":4*Q,"text":"H7"}),
            json!({"op":"text","kind":"chord","staff":0,"slot":8*Q,"text":"F#m7b5/A"}),
            json!({"op":"text","kind":"chord","staff":0,"slot":12*Q,"text":"N.C."}),
            json!({"op":"again","staff":0,"slot":5*4*Q,"bars":1}),
            json!({"op":"look","staff":0,"slot":0,"action":"sign","sign":"bracket"}),
            json!({"op":"look","staff":1,"slot":7*Q,"action":"color","color":"#c03020"}),
            json!({"op":"look","staff":1,"slot":7*Q,"action":"small"}),
            json!({"op":"look","staff":1,"slot":8*Q+E,"last":8*Q+E,"action":"staff","to":1}),
            json!({"op":"pickup","text":"1/4"}),
        ] {
            ok(&mut e, command);
        }
        survives(&e, "selten");
    }
    /// Schlagzeug behält seine Plätze, und Verlorenes wird genannt.
    #[test]
    fn drums_and_losses() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":2,"meter":"6/8","title":"Schlag",
                "ensemble":["drumset","guitar-nylon"]}),
        );
        for (slot, pitch) in [(0, -1), (0, 7), (E, 3), (3 * E, 7)] {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":slot,"pitch":pitch,"length":-3}),
            );
        }
        ok(
            &mut e,
            json!({"op":"insert","staff":1,"slot":0,"pitch":2,"length":-1}),
        );
        ok(
            &mut e,
            json!({"op":"grip","staff":1,"slot":0,"text":"022100"}),
        );
        let (_, lost) = export(e.session.document()).unwrap();
        assert_eq!(lost, ["Griffbilder: 1"]);
        // Mehrtaktige Faulenzer stehen ausgeschrieben da.
        ok(&mut e, json!({"op":"extend","after":1,"count":2}));
        ok(&mut e, json!({"op":"again","staff":0,"slot":6*Q,"bars":2}));
        let (text, lost) = export(e.session.document()).unwrap();
        assert_eq!(lost, ["Faulenzer: 1", "Griffbilder: 1"]);
        assert!(!text.contains("Rpt"));
        let (back, report) = read(&text);
        assert_eq!(report, Vec::<String>::new());
        let places = |e: &Editor| {
            let xml = musicxml::export(e.session.document()).unwrap();
            let own = xml
                .lines()
                .filter(|l| l.contains("<display-") || l.contains("<step>"));
            own.map(str::to_owned).collect::<Vec<_>>()
        };
        assert!(places(&e).len() > 6);
        let sounding = repeats::resolve(e.session.document()).unwrap().into_owned();
        let sounding = Editor::around(DocumentSession::new(sounding).unwrap(), None);
        assert_eq!(places(&back), places(&sounding));
    }
    /// Eine Datei aus anderer Hand mit Kurzformen des vollen Umfangs.
    #[test]
    fn foreign_files_are_understood() {
        let text = r##"<?xml version="1.0"?><mei xmlns="http://www.music-encoding.org/ns/mei">
          <meiHead><fileDesc><titleStmt><title>Fremd</title><composer>E. F.</composer></titleStmt></fileDesc></meiHead>
          <music><body><mdiv><score>
           <scoreDef key.sig="1s" meter.count="3" meter.unit="4">
            <staffGrp><staffDef n="7" lines="5" label="Sopran" clef.shape="G" clef.line="2"/>
             <staffDef n="9" lines="5" label="Bass" clef.shape="F" clef.line="4"/></staffGrp></scoreDef>
           <section>
            <measure n="0" metcon="false">
             <staff n="7"><layer><note pname="d" oct="5" dur="4" slur="i1"/></layer></staff>
             <staff n="9"><layer><rest dur="4"/></layer></staff></measure>
            <section><measure n="1">
             <staff n="7"><layer>
              <note xml:id="a" pname="g" oct="4" dur="4" dots="1" artic="stacc acc" slur="t1"/>
              <note pname="f" accid.ges="s" oct="4" dur="8" tie="i"/>
              <app><lem><note pname="f" accid.ges="s" oct="4" dur="4" tie="t"/></lem>
               <rdg><rest dur="4"/></rdg></app></layer></staff>
             <staff n="9"><layer><chord dur="2" dots="1"><note pname="g" oct="2"/><note pname="d" oct="3"/></chord></layer></staff>
             <fermata startid="#a"/><tempo tstamp="1" mm="60" mm.unit="4" mm.dots="1"/>
             <annot>egal</annot><neume/></measure></section>
            <measure n="2"><staff n="7"><layer><multiRest num="3"/></layer></staff>
             <staff n="9"><layer><multiRest num="3"/></layer></staff></measure>
           </section></score></mdiv><mdiv><score/></mdiv></body></music></mei>"##;
        let (mut e, report) = read(text);
        assert_eq!(
            report,
            ["MEI-Element neume: 1", "Weitere Sätze der MEI-Datei: 1"]
        );
        let state = e.snapshot().unwrap();
        assert_eq!(
            (&state["title"], &state["author"]),
            (&json!("Fremd"), &json!("E. F."))
        );
        let score = &e.session.document().scores[0];
        assert_eq!(score.measures.len(), 5);
        let names: Vec<_> = score
            .instruments
            .iter()
            .map(|i| i.long_name.as_str())
            .collect();
        assert_eq!(names, ["Sopran", "Bass"]);
        assert!(score.measures[0].is_pickup());
        let kinds: Vec<_> = score.marks.iter().map(|m| m.kind).collect();
        for (kind, count) in [
            (MarkKind::Slur, 1),
            (MarkKind::Tie, 1),
            (MarkKind::Articulation, 2),
            (MarkKind::Fermata, 1),
            (MarkKind::Tempo, 1),
        ] {
            assert_eq!(
                kinds.iter().filter(|k| **k == kind).count(),
                count,
                "{kind:?}"
            );
        }
        for broken in [
            "<mei/>",
            "<mei><music><body><mdiv><score/></mdiv></body></music></mei>",
        ] {
            let root = velin_format::xml::parse(broken).unwrap();
            assert!(import(&root, Default::default()).is_err(), "{broken}");
        }
    }
}
