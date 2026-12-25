//! Dudelsackstücke aus Bagpipe Music Writer und Bagpipe Player.
//!
//! Die Datei ist Text: ein Kopf mit Angaben in Anführungszeichen, danach
//! Wörter für Noten, Verzierungen und Taktstriche.
use super::bytes::latin;
use super::song::{Bar, Beat, Lane, Line, Note, Part, Song, Value};

/// Verzierungen und ihre Töne: G und A tief, g und a hoch.
const GRACES: &str = "abr:AGAG ag:A bg:B brl:GAG bubly:GDGCG cg:C crunl:GDGEAFA crunlb:GBGEAFA dare:FEgE db:DB \
    dbb:gBD dbc:gCD dbd:gDE dbe:gEF dbf:gFg dbha:ag dbhg:gF dbla:gAD dblg:gGD dc:DC dg:D \
    dla:DA dlg:DG eb:EB ec:EC ed:ED eg:E ela:EA elg:EG embari:EGFG endari:EAFA fb:FB fc:FC \
    fd:FD fe:FE fg:F fla:FA flg:FG gb:gB gbr:gAGAG gc:gC gd:gD ge:gE gf:gF gg:g ggrpb:gBGDG \
    ggrpc:gCGDG ggrpd:gDGDG ggrpdb:gDGBG ggrpe:gEGDG ggrpf:gFGFG ggrpla:gAGDG gla:gA glg:gG \
    grp:GDG grpb:GBG gst2b:gBGBG gst2c:gCGCG gst2d:gDGDG gst2e:gEAEA gst2f:gFEFE \
    gst2la:gAGAG gst3b:gBGBGBG gst3c:gCGCGCG gst3d:gDGDGDG gst3e:gEAEAEA gst3f:gFEFEFE \
    gst3la:gAGAGAG gstb:gBG gstc:gCG gstd:gDG gste:gEA gstf:gFE gstla:gAG hbubly:DGCG \
    hdbb:BD hdbc:CD hdbd:DE hdbe:EF hdbf:Fg hdbla:AD hdblg:GD hgrp:DG hgrpb:BGDG hgrpc:CGDG \
    hgrpd:DGDG hgrpdb:DGBG hgrpe:EGDG hgrpf:FGFG hgrpha:aGDG hgrphg:gGDG hgrpla:AGDG \
    hhvthrd:DGC hpelb:BEBG hpelc:CECG hpeld:DEDG hpele:EFEA hpelf:FgFE hpelhg:gagF \
    hpella:AEAG hst2b:BGBG hst2c:CGCG hst2d:DGDG hst2e:EAEA hst2f:FEFE hst2ha:agag \
    hst2hg:gFgF hst2la:AGAG hst3b:BGBGBG hst3c:CGCGCG hst3d:DGDGDG hst3e:EAEAEA hst3f:FEFEFE \
    hst3ha:agagag hst3hg:gFgFgF hst3la:AGAGAG hstb:BG hstc:CG hstd:DG hste:EA hstf:FE \
    hsthg:gF hstla:AG htar:DGE hthrd:DC hvthrd:GDGC lgst2d:gDCDC lgst3d:gDCDCDC lgstd:gDC \
    lhpeld:DEDC lhst2d:DCDC lhst3d:DCDCDC lhstd:DC lpeld:gDEDC lst2d:CDC lst3d:CDCDC \
    ltpeld:aDEDC ltst2d:aDCDC ltst3d:aDCDCDC ltstd:aDC pelb:gBEBG pelc:gCECG peld:gDEDG \
    pele:gEFEA pelf:gFgFE pella:gAEAG st2b:GBG st2c:GCG st2d:GDG st2e:AEA st2f:EFE st2ha:gag \
    st2hg:FgF st2la:GAG st3b:GBGBG st3c:GCGCG st3d:GDGDG st3e:AEAEA st3f:EFEFE st3ha:gagag \
    st3hg:FgFgF st3la:GAGAG strb:B strc:C strd:D stre:E strf:F strhg:g strla:A strlg:G \
    tar:GDGE tarb:GBGE tb:aB tbr:aAGAG tc:aC td:aD tdbb:aBD tdbc:aCD tdbd:aDE tdbe:aEF \
    tdbf:aFg tdbla:aAD tdblg:aGD te:aE tf:aF tg:a tgrpb:aBGDG tgrpc:aCGDG tgrpd:aDGDG \
    tgrpdb:aDGBG tgrpe:aEGDG tgrpf:aFGFG tgrphg:agGFG tgrpla:aAGDG thg:ag thrd:GDC tla:aA \
    tlg:aG tpelb:aBEBG tpelc:aCECG tpeld:aDEDG tpele:aEFEA tpelf:aFgFE tpelhg:agagF \
    tpella:aAEAG tst2b:aBGBG tst2c:aCGCG tst2d:aDGDG tst2e:aEAEA tst2f:aFEFE tst2hg:agFgF \
    tst2la:aAGAG tst3b:aBGBGBG tst3c:aCGCGCG tst3d:aDGDGDG tst3e:aEAEAEA tst3f:aFEFEFE \
    tst3hg:agFgFgF tst3la:aAGAGAG tstb:aBG tstc:aCG tstd:aDG tste:aEA tstf:aFE tsthg:agF \
    tstla:aAG";

/// Taste eines Tons. Auf dem Dudelsack klingen c und f immer als cis und fis.
fn key(name: char) -> u8 {
    match name {
        'G' => 67,
        'A' => 69,
        'B' => 71,
        'C' => 73,
        'D' => 74,
        'E' => 76,
        'F' => 78,
        'g' => 79,
        _ => 81,
    }
}
/// Note wie `LAr_16`: Ton, Balken und Wert.
fn note(word: &str) -> Option<(char, char, i8)> {
    let (name, value) = word.split_once('_')?;
    let base = ["1", "2", "4", "8", "16", "32", "64"];
    let base = base.iter().position(|b| *b == value)? as i8;
    let (name, beam) = match name.strip_suffix(['l', 'r']) {
        Some(own) => (own, if name.ends_with('l') { 'l' } else { 'r' }),
        None => (name, ' '),
    };
    let own = match name {
        "LG" => 'G',
        "LA" => 'A',
        "HG" => 'g',
        "HA" => 'a',
        "REST" => '-',
        own if own.len() == 1 && ('B'..='F').contains(&own.chars().next()?) => {
            own.chars().next()?
        }
        _ => return None,
    };
    Some((own, beam, base))
}
/// Teilung hinter `^`, etwa `3` oder `43`.
fn ratio(digits: &str) -> Option<(u8, u8)> {
    Some(match digits {
        "2" => (2, 3),
        "3" => (3, 2),
        "43" => (4, 3),
        "46" => (4, 6),
        "53" => (5, 3),
        "54" => (5, 4),
        "64" => (6, 4),
        "74" => (7, 4),
        "76" => (7, 6),
        _ => return None,
    })
}
fn meter(word: &str) -> Option<(u8, u8)> {
    match word {
        "C" => return Some((4, 4)),
        "C_" => return Some((2, 2)),
        _ => {}
    }
    let (beats, unit) = word.split_once('_')?;
    let own = (beats.parse().ok()?, unit.parse::<u8>().ok()?);
    (own.0 > 0 && own.1.is_power_of_two() && own.1 <= 32).then_some(own)
}
pub(super) fn is(data: &[u8]) -> bool {
    let head = latin(&data[..data.len().min(4000)]);
    let named = head.lines().next().is_some_and(|l| {
        ["Bagpipe Reader", "Bagpipe Music Writer", "Bagpipe Player"]
            .iter()
            .any(|n| l.trim_start().starts_with(n))
    });
    let mut words = head.split_whitespace();
    named || !data.starts_with(b"<") && words.any(|w| w == "&") && words.any(|w| note(w).is_some())
}

#[derive(Default)]
struct Reader {
    song: Song,
    beats: Vec<Vec<Beat>>,
    /// Die nächste Note beginnt einen neuen Takt.
    closed: bool,
    next: Bar,
    meter: Option<(u8, u8)>,
    grace: Vec<Beat>,
    ending: u16,
    tuplet: Option<(u8, u8)>,
    tie: bool,
    /// Töne mit Auflösungszeichen bis zum Taktstrich.
    plain: Vec<char>,
    /// Der Balken läuft und hat seine linke Hälfte hinter sich.
    beam: Option<bool>,
}
impl Reader {
    fn bar(&mut self) -> &mut Bar {
        if self.closed || self.song.bars.is_empty() {
            self.closed = false;
            self.plain.clear();
            let mut own = std::mem::take(&mut self.next);
            own.meter = self.meter.unwrap_or(own.meter);
            own.ending = self.ending;
            own.key = 2;
            self.song.bars.push(own);
            self.beats.push(Vec::new());
        }
        let last = self.song.bars.len() - 1;
        &mut self.song.bars[last]
    }
    fn last(&mut self) -> Option<&mut Beat> {
        self.beats.last_mut()?.last_mut()
    }
    fn sound(&self, name: char) -> u8 {
        key(name) - u8::from(self.plain.contains(&name))
    }
    fn graces(&mut self, names: &str) {
        for name in names.chars() {
            let own = Note {
                key: self.sound(name),
                ..Note::default()
            };
            self.grace.push(Beat {
                notes: vec![own],
                ..Beat::rest(Value::new(5))
            });
        }
    }
    fn word(&mut self, word: &str) {
        if let Some((name, beam, base)) = note(word) {
            self.bar();
            let mut own = Beat::rest(Value::new(base));
            own.value.ratio = self.tuplet.unwrap_or((1, 1));
            if name != '-' {
                own.notes.push(Note {
                    key: self.sound(name),
                    ..Note::default()
                });
                own.grace = std::mem::take(&mut self.grace);
            }
            let bar = self.beats.len() - 1;
            if beam == ' ' || self.beats[bar].is_empty() {
                self.beam = None;
            }
            // Rechts offen, dann links offen: So bilden Noten einen Balken.
            own.beam = match (beam, self.beam) {
                ('r', None) => "begin",
                ('r' | 'l', Some(_)) => "continue",
                _ => "",
            };
            if beam == 'r' && self.beam == Some(true) {
                // Hinter einer linken Hälfte beginnt der nächste Balken.
                own.beam = "begin";
            }
            self.beam = match beam {
                ' ' => None,
                'l' if self.beam.is_none() => None,
                own => Some(own == 'l'),
            };
            self.beats[bar].push(own);
            return;
        }
        let names = GRACES.split_whitespace().filter_map(|g| g.split_once(':'));
        if let Some((_, own)) = names.into_iter().find(|g| g.0 == word) {
            self.graces(own);
            return;
        }
        if let Some(own) = word.strip_prefix('^') {
            self.span(own);
            return;
        }
        match word {
            "&" => self.closed = true,
            "sharpf" | "sharpc" | "space" | "I!" | "'intro" => {}
            "naturalc" => self.plain.push('C'),
            "naturalf" => self.plain.push('F'),
            "!" | "!t" => self.closed = true,
            "!!t" | "!!" => {
                self.end(Some(Line::Double));
            }
            "!I" => self.end(Some(Line::Final)),
            "I!''" => {
                self.closed = true;
                self.next.open = true;
            }
            "''!I" => {
                self.end(None);
                if let Some(bar) = self.song.bars.last_mut() {
                    bar.close = 2;
                }
            }
            "_'" => {
                self.ending = 0;
                self.closed = true;
            }
            _ if word.starts_with("fermat") => {
                if let Some(own) = self.last() {
                    own.fermata = true;
                }
            }
            _ if word.starts_with('\'') => self.quote(word),
            _ => match meter(word) {
                Some(own) => self.meter = Some(own),
                None if word.chars().all(|c| c.is_ascii_digit()) => {}
                None => self.song.lost.add("Unbekannte Zeichen"),
            },
        }
    }
    /// Punkte hinter einer Note oder eine Klammer über Takten.
    fn quote(&mut self, word: &str) {
        let own = word.trim_start_matches('\'');
        let count = word.len() - own.len();
        if own.starts_with(|c: char| c.is_ascii_digit()) {
            self.closed = true;
            self.ending = match own.as_bytes()[0] {
                b'1' => 1,
                b'2' => 2,
                own => 1 << (own - b'1').min(7),
            };
        } else if let Some(beat) = self.last() {
            beat.value.dots = count.min(2) as u8;
        }
    }
    fn end(&mut self, line: Option<Line>) {
        self.closed = true;
        if let Some(bar) = self.song.bars.last_mut().filter(|_| line.is_some()) {
            bar.line = line;
        }
    }
    /// Haltebögen und Teilungen.
    fn span(&mut self, own: &str) {
        match own {
            "ts" => self.tie = true,
            "te" => self.tie = false,
            _ => {
                let digits = own.trim_end_matches(|c: char| !c.is_ascii_digit());
                match (ratio(digits), &own[digits.len()..]) {
                    (Some(own), "s") => self.tuplet = Some(own),
                    (Some(_), "e") => self.tuplet = None,
                    _ => self.song.lost.add("Unbekannte Zeichen"),
                }
            }
        }
    }
    fn head(&mut self, line: &str) {
        let Some((text, rest)) = line[1..].rsplit_once("\",(") else {
            return;
        };
        let text = text.trim().to_owned();
        match rest.chars().next() {
            Some('T') => self.song.title = text,
            Some('Y') => self.song.subtitle = text,
            Some('M') => self.song.composer = text,
            Some('F') => self.song.rights = text,
            _ => {}
        }
    }
}
pub(super) fn read(data: &[u8]) -> Result<Song, String> {
    let text = latin(data);
    let mut own = Reader::default();
    let mut tempo = 0.;
    // Wo ein Haltebogen beginnt und endet, steht zwischen den Noten.
    let mut held: Vec<(usize, usize)> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.starts_with('"') {
            own.head(line);
            continue;
        }
        if let Some((name, rest)) = line.split_once(',') {
            if name == "TuneTempo" {
                tempo = rest.trim().parse().unwrap_or(0.);
            }
            if name.chars().all(char::is_alphanumeric) {
                continue;
            }
        }
        if own.song.bars.is_empty() && line.starts_with("Bagpipe") {
            continue;
        }
        for word in line.split_whitespace() {
            let tied = own.tie;
            let before = own.beats.iter().map(Vec::len).sum::<usize>();
            own.word(word);
            let after = own.beats.iter().map(Vec::len).sum::<usize>();
            if after > before && tied && own.tie {
                held.push((
                    own.beats.len() - 1,
                    own.beats[own.beats.len() - 1].len() - 1,
                ));
            }
        }
    }
    let mut song = own.song;
    // Der erste Ton eines Haltebogens hält, erst die weiteren sind gebunden.
    let mut sorted = held.into_iter().peekable();
    let mut last: Option<u8> = None;
    for (bar, beats) in own.beats.iter_mut().enumerate() {
        for (i, beat) in beats.iter_mut().enumerate() {
            let within = sorted.next_if_eq(&(bar, i)).is_some();
            let Some(note) = beat.notes.first_mut() else {
                last = None;
                continue;
            };
            note.tied = within && last == Some(note.key);
            last = within.then_some(note.key);
        }
    }
    // Ein offener Balken endet mit der letzten Note vor dem nächsten.
    for beats in &mut own.beats {
        for i in 0..beats.len() {
            let goes = beats.get(i + 1).is_some_and(|n| n.beam == "continue");
            beats[i].beam = match (beats[i].beam, goes) {
                ("continue", false) => "end",
                ("begin", false) => "",
                (own, _) => own,
            };
        }
    }
    lengths(&mut song, &own.beats, own.meter.is_some());
    if let Some(first) = song.bars.first_mut().filter(|_| tempo > 0.) {
        first.tempo.push((0., tempo, String::new()));
    }
    let lanes = own.beats.into_iter().map(|beats| {
        vec![Lane {
            beats,
            ..Lane::default()
        }]
    });
    song.parts.push(Part {
        name: "Bagpipe".into(),
        short: "Bgp.".into(),
        program: Some(109),
        bars: lanes.collect(),
        ..Part::default()
    });
    Ok(song)
}
/// Auftakte und geteilte Takte behalten ihre Länge. Ohne Taktart in der
/// Datei gilt die häufigste Länge.
fn lengths(song: &mut Song, beats: &[Vec<Beat>], known: bool) {
    let long: Vec<f64> = beats
        .iter()
        .map(|b| b.iter().map(Beat::quarters).sum())
        .collect();
    if !known {
        let count = |own: f64| long.iter().filter(|l| (**l - own).abs() < 1e-6).count();
        let usual = long.iter().copied().max_by_key(|l| count(*l));
        let usual = usual.unwrap_or(4.);
        let unit = [1_u8, 2, 4, 8].into_iter().find(|n| {
            let own = usual * f64::from(*n);
            (own - own.round()).abs() < 1e-6 && own >= 1.
        });
        let meter = match unit {
            Some(own) => (
                (usual * f64::from(own)).round().clamp(1., 64.) as u8,
                4 * own,
            ),
            None => (4, 4),
        };
        for bar in &mut song.bars {
            bar.meter = meter;
        }
    }
    let mut before: Option<f64> = None;
    for (i, bar) in song.bars.iter_mut().enumerate() {
        let (own, whole) = (long[i], bar.quarters());
        if (own - whole).abs() < 1e-6 || own <= 0. {
            before = None;
            continue;
        }
        if i == 0 && own < whole {
            song.pickup = true;
            continue;
        }
        bar.length = Some(own);
        bar.uncounted = before.is_some_and(|b| (b + own - whole).abs() < 1e-6);
        before = if bar.uncounted { None } else { Some(own) };
    }
}
