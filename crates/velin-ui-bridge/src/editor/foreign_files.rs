//! Kleine Dateien fremder Programme, Byte für Byte nach ihrem Aufbau
//! zusammengesetzt. Sie gehören zum Projekt, fremde Stücke nicht.
use std::io::Write as _;

/// Wächst Feld für Feld, das niedrigste Byte zuerst.
#[derive(Default)]
pub struct Own(pub Vec<u8>);
impl Own {
    pub fn bytes(&mut self, own: &[u8]) -> &mut Self {
        self.0.extend_from_slice(own);
        self
    }
    pub fn zeros(&mut self, count: usize) -> &mut Self {
        self.0.resize(self.0.len() + count, 0);
        self
    }
    pub fn ints(&mut self, own: &[i32]) -> &mut Self {
        for own in own {
            self.bytes(&own.to_le_bytes());
        }
        self
    }
    /// Länge in einem Byte, dann der Text.
    pub fn short(&mut self, text: &str) -> &mut Self {
        self.bytes(&[text.len() as u8]).bytes(text.as_bytes())
    }
    /// Ein Feld fester Breite mit seiner Länge davor.
    fn field(&mut self, text: &str, width: usize) -> &mut Self {
        self.short(text).zeros(width - text.len())
    }
    /// Texte in Guitar Pro 3 bis 5.
    fn text(&mut self, text: &str) -> &mut Self {
        self.ints(&[text.len() as i32 + 1]).short(text)
    }
    /// Texte in Guitar Pro 1 und 2.
    fn sized(&mut self, text: &str) -> &mut Self {
        self.bytes(&[text.len() as u8 + 1]).short(text)
    }
}
/// Saiten von der höchsten zur tiefsten.
pub const STRINGS: [i32; 6] = [64, 59, 55, 50, 45, 40];
/// Saite und Bund der vier Viertel. Von der ersten zur zweiten bindet der
/// Aufschlag, die dritte wird gezogen, die vierte zittert.
pub const TONES: [(u8, u8); 4] = [(6, 3), (6, 5), (3, 2), (1, 5)];

/// Guitar Pro 2.21.
pub fn gtp() -> Vec<u8> {
    let mut own = Own::default();
    own.field("FICHIER GUITAR PRO v2.21", 30);
    own.sized("Six Strings").sized("Nobody").sized("");
    own.ints(&[96, 0, 1]);
    for _ in 0..8 {
        own.ints(&[6]).ints(&STRINGS);
    }
    own.ints(&[1]);
    for track in 0..8 {
        own.ints(&[25, 24]);
        own.sized(if track == 0 { "Guitar" } else { "" });
        own.zeros(17).ints(&[0]);
    }
    own.zeros(10);
    own.bytes(&[4, 4]).zeros(6);
    for track in 0..8 {
        own.zeros(2).bytes(&[if track == 0 { 4 } else { 0 }]);
        own.zeros(9);
    }
    own.zeros(2).bytes(&[0]);
    for (i, (string, fret)) in TONES.into_iter().enumerate() {
        own.ints(&[0]);
        own.bytes(&[0, if i == 3 { 4 } else { 0 }, 0]);
        if i == 3 {
            own.bytes(&[1]);
        }
        let bit = 1 << (6 - string);
        own.bytes(&[bit, if i == 0 || i == 2 { bit } else { 0 }, 0]);
        own.bytes(&[fret, 5]);
        match i {
            0 => own.bytes(&[1]),
            2 => own.bytes(&[5]).zeros(6).bytes(&[28 * 8, 0]),
            _ => &mut own,
        };
    }
    own.0
}
/// Guitar Pro 3.00, 4.06 oder 5.10.
pub fn gp(version: u16) -> Vec<u8> {
    let (four, five) = (version >= 400, version >= 500);
    let mut own = Own::default();
    let name = format!("FICHIER GUITAR PRO v{}.{:02}", version / 100, version % 100);
    own.field(&name, 30);
    for text in ["Six Strings", "", "Nobody", "", ""] {
        own.text(text);
    }
    if five {
        own.text("");
    }
    own.text("").text("").text("").ints(&[0]);
    if !five {
        own.zeros(1);
    }
    if four {
        own.ints(&[0; 11]);
    }
    if five {
        own.zeros(19 + 30);
        for _ in 0..11 {
            own.text("");
        }
    }
    own.ints(&[96]);
    if five {
        own.bytes(&[0, 1]).zeros(4);
    } else {
        own.ints(&[1]).zeros(usize::from(four));
    }
    for _ in 0..64 {
        own.ints(&[25]).zeros(8);
    }
    if five {
        own.bytes(&[0xff; 38]).zeros(4);
    }
    own.ints(&[1, 1]);
    own.bytes(&[3, 4, 4]);
    if five {
        own.zeros(4 + 2 + 1);
    }
    own.bytes(&[0])
        .field("Guitar", 40)
        .ints(&[6])
        .ints(&STRINGS);
    own.ints(&[0, 1, 1, 2, 24, 0, 0]);
    if five {
        own.zeros(49).text("").text("").zeros(1);
    }
    own.ints(&[4]);
    for (i, (string, fret)) in TONES.into_iter().enumerate() {
        let old_shake = i == 3 && !four;
        own.bytes(&[if old_shake { 8 } else { 0 }, 0]);
        if old_shake {
            own.bytes(&[1]);
        }
        own.bytes(&[1 << (7 - string)]);
        let effect = matches!(i, 0 | 2) || i == 3 && four;
        own.bytes(&[0x20 | if effect { 8 } else { 0 }, 1, fret]);
        own.zeros(usize::from(five));
        if effect {
            own.bytes(&[[2, 0, 1, 0][i]]);
            if four {
                own.bytes(&[if i == 3 { 0x40 } else { 0 }]);
            }
        }
        if i == 2 {
            own.zeros(5).ints(&[2, 0, 0]).zeros(1);
            own.ints(&[60, 100]).zeros(1);
        }
        own.zeros(if five { 2 } else { 0 });
    }
    if five {
        own.ints(&[0]).zeros(1);
    }
    own.0
}
/// Der Inhalt von Guitar Pro 6 bis 8. Dort zählen die Saiten von unten ab 0.
fn gpif() -> String {
    let mut notes = String::new();
    for (i, (string, fret)) in TONES.into_iter().enumerate() {
        let more = [
            "<Property name=\"HopoOrigin\"><Enable/></Property>",
            "",
            "<Property name=\"Bended\"><Enable/></Property>\
             <Property name=\"BendOriginValue\"><Float>0</Float></Property>\
             <Property name=\"BendMiddleValue\"><Float>50</Float></Property>\
             <Property name=\"BendDestinationValue\"><Float>100</Float></Property>",
            "",
        ][i];
        let shake = if i == 3 {
            "<Vibrato>Slight</Vibrato>"
        } else {
            ""
        };
        notes += &format!(
            "<Note id=\"{i}\">{shake}<Properties>\
             <Property name=\"String\"><String>{}</String></Property>\
             <Property name=\"Fret\"><Fret>{fret}</Fret></Property>{more}</Properties></Note>",
            6 - string
        );
    }
    let beats: String = (0..4)
        .map(|i| format!("<Beat id=\"{i}\"><Rhythm ref=\"0\"/><Notes>{i}</Notes></Beat>"))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><GPIF>\
         <Score><Title>Six Strings</Title><Artist>Nobody</Artist></Score>\
         <MasterTrack><Automations><Automation><Type>Tempo</Type><Bar>0</Bar>\
         <Position>0</Position><Value>96 2</Value></Automation></Automations></MasterTrack>\
         <Tracks><Track id=\"0\"><Name>Guitar</Name>\
         <GeneralMidi><Program>25</Program><PrimaryChannel>0</PrimaryChannel></GeneralMidi>\
         <Properties><Property name=\"Tuning\"><Pitches>40 45 50 55 59 64</Pitches></Property>\
         </Properties></Track></Tracks>\
         <MasterBars><MasterBar><Key><AccidentalCount>1</AccidentalCount><Mode>Major</Mode></Key>\
         <Time>4/4</Time><Bars>0</Bars></MasterBar></MasterBars>\
         <Bars><Bar id=\"0\"><Clef>G2</Clef><Voices>0 -1 -1 -1</Voices></Bar></Bars>\
         <Voices><Voice id=\"0\"><Beats>0 1 2 3</Beats></Voice></Voices>\
         <Beats>{beats}</Beats><Notes>{notes}</Notes>\
         <Rhythms><Rhythm id=\"0\"><NoteValue>Quarter</NoteValue></Rhythm></Rhythms></GPIF>"
    )
}
/// Ein Archiv mit einer Datei darin.
pub fn zipped(name: &str, text: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let how: zip::write::FileOptions<'_, ()> = zip::write::FileOptions::default();
    zip.start_file(name, how).unwrap();
    zip.write_all(text.as_bytes()).unwrap();
    zip.finish().unwrap().into_inner()
}
/// Guitar Pro 7 und 8.
pub fn gp_zip() -> Vec<u8> {
    zipped("Content/score.gpif", &gpif())
}
/// Guitar Pro 6: Blöcke zu 4096 Bytes, gepackt mit Verweisen nach hinten.
pub fn gpx() -> Vec<u8> {
    const BLOCK: usize = 0x1000;
    let text = gpif();
    let mut plain = vec![0xff; BLOCK];
    let mut entry = Own::default();
    entry.ints(&[2]).bytes(b"score.gpif").zeros(0x8c - 14);
    entry.ints(&[text.len() as i32, 0]);
    let blocks = text.len().div_ceil(BLOCK);
    for block in 0..blocks {
        entry.ints(&[2 + block as i32]);
    }
    entry.zeros(BLOCK - entry.0.len());
    plain.extend(entry.0);
    plain.extend(text.bytes());
    plain.resize((2 + blocks) * BLOCK, 0);
    // Die Blöcke zählen hinter der Kennung.
    let plain = [b"BCFS".to_vec(), plain].concat();
    let mut bits: Vec<bool> = Vec::new();
    let mut at = 0;
    while at < plain.len() {
        // Lange Strecken gleicher Bytes und Wiederholungen aus der Nähe.
        let best = (1..=at.min(255))
            .map(|back| {
                let same = (0..back.min(plain.len() - at))
                    .take_while(|i| plain[at + i] == plain[at - back + i]);
                (same.count(), back)
            })
            .max()
            .filter(|b| b.0 > 3);
        if let Some((size, back)) = best {
            bits.push(true);
            bits.extend((0..4).rev().map(|i| 8 >> i & 1 == 1));
            bits.extend((0..8).map(|i| back >> i & 1 == 1));
            bits.extend((0..8).map(|i| size >> i & 1 == 1));
            at += size;
        } else {
            bits.extend([false, true, false]);
            bits.extend((0..8).rev().map(|i| plain[at] >> i & 1 == 1));
            at += 1;
        }
    }
    let mut own = Own::default();
    own.bytes(b"BCFZ").ints(&[plain.len() as i32]);
    for byte in bits.chunks(8) {
        let own_byte = byte.iter().enumerate();
        let own_byte = own_byte.fold(0, |all, (i, b)| all | u8::from(*b) << (7 - i));
        own.0.push(own_byte);
    }
    own.0
}
/// Power Tab 1.7, auf Wunsch mit einer zweiten Gitarre.
pub fn ptb(two: bool) -> Vec<u8> {
    let count = 1 + u16::from(two);
    let mut own = Own::default();
    own.bytes(b"ptab").bytes(&[4, 0]).bytes(&[0, 0]);
    own.short("Six Strings").short("Nobody").bytes(&[3, 0]);
    own.short("Somebody").short("");
    for _ in 0..7 {
        own.short("");
    }
    // Eine Liste beginnt mit Anzahl, Kennung, Fassung und Namen.
    let list = |own: &mut Own, count: u16, name: &str| {
        own.bytes(&count.to_le_bytes());
        own.bytes(&[0xff, 0xff, 1, 0, name.len() as u8, 0]);
        own.bytes(name.as_bytes());
    };
    list(&mut own, count, "CGuitar");
    for name in ["Guitar", "Second"].into_iter().take(count.into()) {
        if name == "Second" {
            own.bytes(&[1, 0x80]);
        }
        own.bytes(&[0]).short(name).bytes(&[25]).zeros(7);
        own.short("Standard").bytes(&[0, 6]);
        own.bytes(&STRINGS.map(|s| s as u8));
    }
    own.zeros(2 + 2 + 2);
    list(&mut own, 1, "CTempoMarker");
    own.bytes(&[0, 0, 0])
        .bytes(&(0x0900_0000_u32 | 96).to_le_bytes());
    own.short("");
    own.zeros(2 + 2);
    list(&mut own, 1, "CSection");
    own.zeros(16).bytes(&[4 << 5 | 3]).zeros(4);
    // Erster Strich: Wiederholung auf, G-Dur, 4/4.
    own.bytes(&[0, 3 << 5, 1]).bytes(&[0, 0, 0, 0x1a, 4]);
    own.bytes(b"A").short("");
    own.zeros(2 + 2 + 2);
    list(&mut own, count, "CStaff");
    own.bytes(&[6]).zeros(4);
    list(&mut own, 4, "CPosition");
    for (i, (string, fret)) in TONES.into_iter().enumerate() {
        if i > 0 {
            own.bytes(&[1, 0x80]);
        }
        own.bytes(&[i as u8, 0, 0]);
        let flags = 4_u32 << 24 | if i == 3 { 8 } else { 0 };
        own.bytes(&flags.to_le_bytes()).bytes(&[0]);
        list(&mut own, 1, "CLineData");
        own.bytes(&[(string - 1) << 5 | fret]);
        own.bytes(&[if i == 0 { 8 } else { 0 }, 0]);
        if i == 2 {
            // Ein Ganzton sind vier Vierteltöne.
            own.bytes(&[1]).bytes(&[0x40, 1, 0, 0x65]);
        } else {
            own.bytes(&[0]);
        }
    }
    if two {
        // Die zweite Zeile hält einen Zweiklang.
        own.zeros(2).bytes(&[1, 0x80]).bytes(&[6]).zeros(4);
        list(&mut own, 1, "CPosition");
        own.bytes(&[0, 0, 0]).bytes(&[0, 0, 0, 1, 0]);
        list(&mut own, 2, "CLineData");
        own.bytes(&[1 << 5 | 8, 0, 0, 0]);
        own.bytes(&[1, 0x80]).bytes(&[2 << 5 | 9, 0, 0, 0]);
    }
    own.zeros(2 + 2);
    // Die Partitur für den Bass bleibt leer.
    own.zeros(8 * 2);
    own.0
}

/// Overture 4: Klavier mit zwei Tönen und einer halben Pause.
pub fn ove() -> Vec<u8> {
    fn chunk(name: &[u8], body: &[u8]) -> Vec<u8> {
        [name, &(body.len() as u32).to_be_bytes(), body].concat()
    }
    fn wide(own: u16) -> [u8; 2] {
        own.to_be_bytes()
    }
    let mut track = Own::default();
    track.bytes(b"Clarinet").zeros(24).bytes(b"Cl.").zeros(29);
    track.zeros(9).bytes(&[71]).zeros(13);
    // Geschrieben wird zwei Halbtöne höher als klingt.
    track.bytes(&[2]).zeros(2).bytes(&[0]).zeros(20);
    let mut staff = vec![0; 60];
    (staff[7], staff[8]) = (0, 9);
    let mut bar = Own::default();
    bar.zeros(8)
        .bytes(&[0, 4])
        .bytes(&wide(9600))
        .bytes(&wide(1920));
    let mut lead = Own::default();
    lead.zeros(2).bytes(&[4, 4]).zeros(34);
    let mut music = Own::default();
    music.bytes(&wide(3));
    for (i, (key, line)) in [(76_u8, 3_i8), (79, 5)].into_iter().enumerate() {
        let at = i as u16;
        let mut note = Own::default();
        note.zeros(3).bytes(&wide(480 * at)).bytes(&wide(10 * at));
        note.zeros(2).bytes(&[0, 0, 0, 3]).zeros(3).bytes(&[1]);
        note.bytes(&[0, 0, 0, 0, 0, line.cast_unsigned(), 0, key])
            .zeros(8);
        music.bytes(&wide(note.0.len() as u16 + 7)).bytes(&[0x70]);
        music.bytes(&note.0);
    }
    let mut rest = Own::default();
    rest.zeros(3).bytes(&wide(960)).bytes(&wide(20)).zeros(2);
    rest.bytes(&[0, 0, 0, 2]).zeros(2);
    music.bytes(&wide(rest.0.len() as u16 + 7)).bytes(&[0x80]);
    music.bytes(&rest.0);
    let mut title = Own::default();
    title.bytes(&[0, 0, 0, 1]).zeros(4);
    title.bytes(&wide(8)).bytes(b"Overture");
    for _ in 0..3 {
        title.zeros(6 + 2);
    }
    [
        chunk(b"OVSC", &[4]),
        [b"TRKL".as_slice(), &wide(1), &chunk(b"TRAK", &track.0)].concat(),
        [
            b"LINL".as_slice(),
            &wide(1),
            &chunk(b"LINE", &[]),
            &chunk(b"STAF", &staff),
        ]
        .concat(),
        [
            b"BARL".as_slice(),
            &wide(1),
            &chunk(b"MEAS", &bar.0),
            &chunk(b"COND", &lead.0),
            &chunk(b"BDAT", &music.0),
        ]
        .concat(),
        chunk(b"TITL", &title.0),
        vec![0xff; 4],
    ]
    .concat()
}
/// Capella bis Fassung 7: eine Zeile mit zwei Stimmen über zwei Takte.
pub fn cap() -> Vec<u8> {
    let mut own = Own::default();
    own.bytes(b"cap3-v:\0").short("Nobody").short("").short("");
    own.zeros(3 + 4 + 4 + 1);
    // Die erste Schrift steht aus, spätere verweisen auf sie.
    own.bytes(&[0]).ints(&[12_000]).zeros(24 + 1).short("Times");
    own.bytes(&[1]);
    own.bytes(&[0, 2, 0]).zeros(3 + 3).bytes(&[0]);
    own.bytes(&[73, 0, 0]);
    own.short("f")
        .short("Flute")
        .short("Fl.")
        .short("")
        .short("");
    own.bytes(&[0]).zeros(4 + 1);
    own.bytes(&[0, 0]);
    // Der Seite gehört ein mittiger Titel.
    own.bytes(&[0, 0x42, 1]);
    own.bytes(&[3]).zeros(4 + 1 + 2).zeros(2).bytes(&[1, 1]);
    own.short("Capella").bytes(&[0, 0]);
    own.zeros(4).bytes(&[1]).zeros(5);
    own.bytes(&[1])
        .bytes(b"S")
        .zeros(1 + 3)
        .bytes(&[90, 0, 0, 0]);
    own.bytes(&[1]).bytes(b"V").bytes(&[4, 3, 0]).zeros(4);
    own.bytes(&[2]).bytes(b"C").zeros(2).bytes(&[1, 0, 0]);
    own.bytes(&[5]);
    // Violinschlüssel, D-Dur, halber Zweiklang, halbe Pause.
    own.bytes(&[2, 0, 0, 1 << 6 | 3 << 3]);
    own.bytes(&[3, 0, 0, 9]);
    own.bytes(&[1, 0, 0, 1, 0, 2, 0, 2 << 3, 2, 2 << 3]);
    own.bytes(&[0, 0, 0, 1, 0]);
    own.bytes(&[1, 0, 0, 0, 0, 1, 0, 2 << 3]);
    // Die zweite Stimme hält zwei ganze Noten, a und g.
    own.bytes(b"C").zeros(2).bytes(&[1, 0, 0]).bytes(&[2]);
    own.bytes(&[1, 0, 0, 0, 0, 1, -3_i8 as u8, 2 << 3]);
    own.bytes(&[1, 0, 0, 0, 0, 1, -4_i8 as u8, 2 << 3]);
    own.0
}
/// Capella ab Fassung 8.
pub fn capx() -> Vec<u8> {
    zipped(
        "score.xml",
        "<?xml version=\"1.0\"?><score xmlns=\"http://www.whc.de/CapXML/2.0\">\
         <!-- capella --><info><author>Nobody</author></info>\
         <layout><staves><staffLayout description=\"f\"><sound instr=\"73\"/>\
         <instrument name=\"Flute\" abbrev=\"Fl.\"/></staffLayout></staves></layout>\
         <pageObjects><drawObj><basic/><text align=\"center\" y=\"1\"><font face=\"Times\" height=\"20\"/>\
         <content>Capella</content></text></drawObj></pageObjects>\
         <systems><system tempo=\"90\"><staves><staff layout=\"f\" defaultTime=\"4/4\"><voices><voice>\
         <noteObjects><clefSign clef=\"treble\"/><keySign fifths=\"2\"/>\
         <chord><duration base=\"1/2\"/><heads><head pitch=\"D6\"/><head pitch=\"F6\">\
         <alter step=\"1\"/></head></heads></chord>\
         <rest><duration base=\"1/2\"/></rest>\
         <chord><duration base=\"1/1\"/><heads><head pitch=\"D6\"/></heads></chord>\
         </noteObjects></voice><voice><noteObjects>\
         <chord><duration base=\"1/1\"/><heads><head pitch=\"A5\"/></heads></chord>\
         <chord><duration base=\"1/1\"/><heads><head pitch=\"G5\"/></heads></chord>\
         </noteObjects></voice></voices></staff></staves>\
         </system></systems></score>",
    )
}
/// Band-in-a-Box: zwei Takte, gespielt von eins bis zwei dreimal.
pub fn sgu() -> Vec<u8> {
    let mut own = Own::default();
    own.bytes(&[0x46]).short("Box").zeros(2).bytes(&[1, 8]);
    own.bytes(&[120, 0, 1]);
    // Teil A in Takt 1, der Rest leer.
    own.bytes(&[1, 0, 253]);
    // Je Takt vier Plätze: Gm7 und C7/E, dann F.
    own.bytes(&[19, 0, 1, 64, 0, 1, 1, 0, 255, 0, 255, 0, 255, 0, 250]);
    own.bytes(&[8, 0, 1, 1 + 4 * 18, 0, 1, 6, 0, 255, 0, 255, 0, 255, 0, 250]);
    own.bytes(&[1, 2, 3]);
    let start = own.0.len() as u16;
    let notes = [(480, 67, 120), (600, 72, 120), (720, 70, 240)];
    for (at, key, long) in notes {
        own.ints(&[at]).bytes(&[0x90, key, 90, 3]).ints(&[long]);
    }
    own.bytes(&start.to_le_bytes()).bytes(&[3, 0]);
    own.0
}
/// Bagpipe Music Writer.
pub const BWW: &str = "Bagpipe Music Writer Gold:1.0
MIDINoteMappings,(54,56,58,59,61,63,64,66,68,56,58,60,61,63,65,66,68,70)
\"Bagpipe\",(T,L,0,0,Times New Roman,16,700,0,0,18,0,0,0)
\"March\",(Y,C,0,0,Times New Roman,14,400,0,0,18,0,0,0)
\"Nobody\",(M,R,0,0,Times New Roman,14,400,0,0,18,0,0,0)
TuneTempo,90
& sharpf sharpc 2_4 I!''
gg LA_4 'la Dr_8 'd El_16 !
hdbf F_4 HA_4 ''!I
";
/// MuseData mit festen Spalten. Der Dateiname endet wie bei Markdown.
pub const MUSEDATA: &str = "[date]
01/01/2026 [md5]
[source]
Nobody
Nobody
[work]
Muse Tune
Second Line
Violin
[group]
score
[score] 1 of 1
$ K:1   Q:4   T:3/4   C:4   D:Allegro
G4     4        q     u        (.
B4     4        q     d        )
 D5    4        q     d
A4     2        e     u  [
B4     2        e     u  ]
measure 2
G4    12-       h.    u
mheavy4
/END
/eof
";
