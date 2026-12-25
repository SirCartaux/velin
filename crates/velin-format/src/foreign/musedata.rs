//! MuseData, das Textformat des Center for Computer Assisted Research in the
//! Humanities. Jede Zeile ist eine Lochkarte mit festen Spalten.
use super::bytes::latin;
use super::song::{Bar, Beat, Clef, Jump, Lane, Line, Note, Part, Song, Value, place};
use std::collections::BTreeMap;

/// Zeichen in der Spalte ab 1.
fn at(line: &[char], column: usize) -> char {
    line.get(column - 1).copied().unwrap_or(' ')
}
/// Text der Spalten von bis, beide ab 1.
fn cut(line: &[char], from: usize, to: usize) -> String {
    let end = to.min(line.len());
    let own = line.get(from - 1..end).unwrap_or(&[]);
    own.iter().collect::<String>().trim().to_owned()
}
/// Musikzeilen haben ein Kennzeichen `$` mit Angaben wie `K:` und `Q:`, auch
/// wenn die Datei wie ein Textdokument `.md` heißt.
pub(super) fn is(data: &[u8]) -> bool {
    let head = latin(&data[..data.len().min(20_000)]);
    let mut lines = head.lines();
    lines.any(|l| {
        l.starts_with('$')
            && [" K:", " Q:", " T:"]
                .iter()
                .filter(|k| l.contains(*k))
                .count()
                > 1
    })
}
/// Tonname wie `C#4` ab einer Spalte: Stufe ab c, Alteration, Oktave.
fn pitch(line: &[char], from: usize) -> Option<(u8, i8, i8)> {
    let step = "CDEFGAB".find(at(line, from))? as u8;
    let mut alter = 0;
    for column in from + 1..from + 5 {
        match at(line, column) {
            '#' => alter += 1,
            'x' => alter += 2,
            'f' => alter -= 1,
            own => {
                let octave = own.to_digit(10)? as i8;
                return Some((step, alter, octave));
            }
        }
    }
    None
}
fn clef(code: u8) -> Option<Clef> {
    let octave = match code / 10 {
        0..=2 => 0,
        3..=5 => -1,
        _ => 1,
    };
    let sign = ['G', 'C', 'F'][usize::from(code / 10 % 3)];
    // Gezählt wird von der obersten Linie.
    let line = 6_u8
        .checked_sub(code % 10)
        .filter(|l| (1..=5).contains(l))?;
    Some((sign, line, octave))
}
/// Notenwert nach dem Buchstaben oder, bei kleinen Noten, der Ziffer.
fn base(kind: char) -> Option<i8> {
    Some(match kind {
        'L' | 'B' => -2,
        'b' | 'A' => -1,
        'w' | '9' => 0,
        'h' | '8' => 1,
        'q' | '7' => 2,
        'e' | '6' | '0' => 3,
        's' | '5' => 4,
        't' | '4' => 5,
        'x' | '3' => 6,
        'y' | '2' => 7,
        'z' | '1' => 8,
        _ => return None,
    })
}
fn dynamic(text: &str) -> Option<&'static str> {
    [
        "ppp", "pp", "p", "mp", "mf", "f", "ff", "fff", "fp", "sf", "sfz", "sfp", "fz", "rfz",
    ]
    .into_iter()
    .find(|d| *d == text)
}
/// Umlaute und Akzente stehen als Zeichenfolgen hinter einem Schrägstrich.
fn plain(text: &str) -> String {
    let mut own = text.to_owned();
    for (from, to) in [
        ("\\s2", "ß"),
        ("\\2s", "ß"),
        ("\\a3", "ä"),
        ("\\3a", "ä"),
        ("\\o3", "ö"),
        ("\\3o", "ö"),
        ("\\u3", "ü"),
        ("\\3u", "ü"),
        ("\\A3", "Ä"),
        ("\\O3", "Ö"),
        ("\\U3", "Ü"),
        ("\\e1", "é"),
        ("\\e2", "è"),
        ("\\a2", "à"),
        ("\\\\", "\\"),
    ] {
        own = own.replace(from, to);
    }
    own
}

/// Eine Stimme der Datei, Takt für Takt.
struct Reader<'a> {
    song: &'a mut Song,
    /// Nummer der Stimme. Takte und Tonart nennt die erste.
    index: usize,
    part: Part,
    division: f64,
    /// Zeit im Takt in Vierteln.
    now: f64,
    /// Beginn des letzten Einsatzes und wo er steht.
    last: Option<(usize, usize)>,
    wish: Option<usize>,
    bar: usize,
    closed: bool,
    next: Bar,
    meter: (u8, u8),
    key: i8,
    ending: u16,
    /// Gehaltene Tasten und bis wann sie klingen, über den Taktstrich hinaus.
    held: BTreeMap<u8, bool>,
    grace: Vec<Beat>,
    words: Vec<String>,
    louder: &'static str,
    wedge: Option<bool>,
    ottava: i8,
    clefs: BTreeMap<usize, Clef>,
}
impl Reader<'_> {
    /// Beginnt bei Bedarf den nächsten Takt.
    fn open(&mut self) {
        if !self.closed {
            return;
        }
        self.closed = false;
        self.now = 0.;
        self.last = None;
        self.wish = None;
        self.bar = self.part.bars.len();
        self.part.bars.push(Vec::new());
        let mut own = std::mem::take(&mut self.next);
        own.meter = self.meter;
        own.key = self.key;
        own.ending = self.ending;
        if self.song.bars.len() <= self.bar {
            self.song.bars.push(own);
        } else if self.index > 0 {
            // Alle Stimmen teilen sich die Takte der ersten.
            let kept = &mut self.song.bars[self.bar];
            kept.open |= own.open;
        }
    }
    fn attributes(&mut self, line: &str) {
        let (line, text) = match line.split_once("D:") {
            Some((own, text)) => (own, plain(text.trim())),
            None => (line, String::new()),
        };
        if !text.is_empty() && self.index == 0 {
            self.next.words.push(text);
        }
        for item in line[1..].split_whitespace() {
            let Some((name, value)) = item.split_once(':') else {
                continue;
            };
            match name {
                "K" => self.key = value.parse::<i8>().unwrap_or(0).clamp(-7, 7),
                "Q" => {
                    let own = value.parse::<f64>().ok().filter(|q| *q > 0.);
                    self.division = own.unwrap_or(self.division);
                }
                "T" => {
                    let own = value.split_once('/');
                    let own = own.and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
                    self.meter = match own {
                        // C und durchgestrichenes C.
                        Some((1, 1)) => (4, 4),
                        Some((0, 0)) => (2, 2),
                        Some((beats, unit @ (1 | 2 | 4 | 8 | 16 | 32))) if beats > 0 => {
                            (beats, unit)
                        }
                        _ => {
                            self.song.lost.add("Unbekannte Taktarten");
                            self.meter
                        }
                    };
                }
                _ if name.starts_with('C') => {
                    let staff = name[1..].parse::<usize>().unwrap_or(1).clamp(1, 4) - 1;
                    if let Some(own) = value.parse().ok().and_then(clef) {
                        if self.part.clefs.len() <= staff {
                            self.part.clefs.resize(staff + 1, ('G', 2, 0));
                        }
                        if self.part.bars.is_empty() {
                            self.part.clefs[staff] = own;
                        } else {
                            self.clefs.insert(staff, own);
                        }
                    }
                }
                _ => {}
            }
        }
        // Mitten im Takt gilt die Angabe erst ab dem nächsten.
        if self.index == 0 && !self.closed {
            self.next.key = self.key;
        }
    }
    fn barline(&mut self, line: &[char]) {
        let kind = cut(line, 1, 7);
        let flags = cut(line, 17, 80);
        let had = !self.closed;
        self.closed = true;
        if self.index > 0 {
            return;
        }
        if had {
            let bar = &mut self.song.bars[self.bar];
            if flags.contains(":|") {
                bar.close = 2;
            }
            bar.line = match kind.as_str() {
                "mdouble" => Some(Line::Double),
                "mheavy2" | "mheavy4" => Some(Line::Final),
                "mdotted" => Some(Line::Dashed),
                _ => None,
            };
        }
        self.next.open |= flags.contains("|:");
        for word in flags.split_whitespace() {
            let digit = word.chars().last().and_then(|c| c.to_digit(10));
            if word.starts_with("start-end") {
                self.ending = digit.map_or(0, |d| 1 << (d.max(1) - 1));
            } else if word.starts_with("stop-end") || word.starts_with("disc-end") {
                self.ending = 0;
            } else if word == "A" {
                self.next.jumps.push(Jump::Segno);
            }
        }
    }
    fn long(&self, line: &[char]) -> f64 {
        cut(line, 6, 8).parse::<f64>().unwrap_or(0.) / self.division
    }
    fn value(&self, line: &[char], long: f64) -> Vec<Value> {
        let Some(base) = base(at(line, 17)) else {
            return Value::of(long);
        };
        let mut own = Value::new(base);
        own.dots = match at(line, 18) {
            '.' => 1,
            ':' => 2,
            _ => 0,
        };
        let digit = |column| at(line, column).to_digit(36).map(|d| d as u8);
        if let Some(actual) = digit(20).filter(|d| *d > 1) {
            own.ratio = (actual, digit(22).filter(|d| *d > 0).unwrap_or(2));
        }
        // Weicht die Länge vom Bild ab, gilt die Länge.
        if (own.quarters() - long).abs() < 0.02 {
            vec![own]
        } else {
            Value::of(long)
        }
    }
    fn note(&mut self, line: &[char], from: usize) -> Option<Note> {
        let spelled = pitch(line, from)?;
        let steps = [0, 2, 4, 5, 7, 9, 11];
        let (step, alter, octave) = spelled;
        let key = 12 * (i32::from(octave) + 1) + steps[usize::from(step)] + i32::from(alter);
        let key = u8::try_from(key).ok().filter(|k| *k < 128)?;
        Some(Note {
            key,
            spelled: Some(spelled),
            ..Note::default()
        })
    }
    fn event(&mut self, line: &[char]) {
        self.open();
        let rest = at(line, 1) == 'r';
        let long = self.long(line);
        let staff = at(line, 24)
            .to_digit(10)
            .map_or(0, |d| d.clamp(1, 4) as usize - 1);
        if self.part.clefs.len() <= staff {
            self.part.clefs.resize(staff + 1, ('F', 4, 0));
        }
        let values = self.value(line, long);
        let mut note = None;
        if !rest {
            note = self.note(line, 1);
            if note.is_none() {
                self.song.lost.add("Unlesbare Noten");
            }
        }
        for (i, value) in values.iter().enumerate() {
            let mut own = Beat::rest(*value);
            if let Some(note) = &note {
                let mut note = note.clone();
                note.tied = i > 0 || self.held.remove(&note.key).is_some();
                own.notes.push(note);
            }
            if i == 0 {
                own.grace = std::mem::take(&mut self.grace);
                self.signs(line, &mut own);
            }
            let last = i + 1 == values.len();
            let key = own.notes.first().map(|n| n.key);
            let lane = place(
                &mut self.part.bars[self.bar],
                staff,
                self.now,
                own,
                self.wish,
            );
            if i == 0
                && let Some(own) = self.clefs.remove(&staff)
            {
                self.part.bars[self.bar][lane].clef.get_or_insert(own);
            }
            self.wish = Some(lane);
            self.last = Some((lane, self.part.bars[self.bar][lane].beats.len() - 1));
            self.now += value.quarters();
            if let Some(key) = key.filter(|_| last && at(line, 9) == '-') {
                self.held.insert(key, true);
            }
        }
    }
    /// Zeichen in den Spalten 32 bis 43, danach der gesungene Text.
    fn signs(&mut self, line: &[char], beat: &mut Beat) {
        beat.beam = match at(line, 26) {
            '[' => "begin",
            '=' => "continue",
            ']' => "end",
            _ => "",
        };
        let mut loud = String::new();
        let mut own = (32..=43).map(|c| at(line, c));
        while let Some(sign) = own.next() {
            let name = match sign {
                '(' | '[' | '{' | 'z' => {
                    beat.slurs.0 += 1;
                    continue;
                }
                ')' | ']' | '}' | 'x' => {
                    beat.slurs.1 += 1;
                    continue;
                }
                'p' | 'm' | 'f' => {
                    loud.push(sign);
                    continue;
                }
                'Z' => {
                    loud.push_str("sfz");
                    continue;
                }
                'F' | 'E' => {
                    beat.fermata = true;
                    continue;
                }
                'S' => {
                    beat.rolled = Some(true);
                    continue;
                }
                '&' => {
                    // Dahinter steht die Ebene des Herausgebers.
                    own.next();
                    continue;
                }
                '.' => "staccato",
                '_' => "tenuto",
                '=' => "detached-legato",
                'i' => "spiccato",
                '>' => "accent",
                'A' | 'V' => "strong-accent",
                'v' => "up-bow",
                'n' => "down-bow",
                'o' => "harmonic",
                'O' => "open",
                't' => "trill-mark",
                'r' => "turn",
                'M' => "mordent",
                ',' => "breath-mark",
                _ => continue,
            };
            if let Some(note) = beat.notes.first_mut() {
                note.signs.push(name);
            }
        }
        let loud = if loud.is_empty() {
            self.louder
        } else {
            dynamic(&loud).unwrap_or("")
        };
        self.louder = "";
        beat.dynamic = loud;
        beat.wedge = self.wedge;
        beat.ottava = self.ottava;
        beat.text = std::mem::take(&mut self.words).join(" ");
        let text: String = line
            .get(43..80.min(line.len()))
            .unwrap_or(&[])
            .iter()
            .collect();
        if !text.trim().is_empty() && !beat.notes.is_empty() {
            let verses = text.split('|').map(|own| {
                let own = own.trim();
                let goes = own.ends_with('-');
                (plain(own.trim_end_matches(['-', '_']).trim()), goes)
            });
            beat.lyric = verses.collect();
        }
    }
    fn chord(&mut self, line: &[char]) {
        let (Some((lane, beat)), Some(mut note)) = (self.last, self.note(line, 2)) else {
            return;
        };
        note.tied = self.held.remove(&note.key).is_some();
        if at(line, 9) == '-' {
            self.held.insert(note.key, true);
        }
        let own = &mut self.part.bars[self.bar][lane].beats[beat].notes;
        if own.iter().all(|n| n.key != note.key) {
            own.push(note);
        }
    }
    fn grace(&mut self, line: &[char]) {
        let more = at(line, 2) == ' ';
        let Some(note) = self.note(line, if more { 3 } else { 2 }) else {
            return;
        };
        match self.grace.last_mut().filter(|_| more) {
            Some(own) => own.notes.push(note),
            None => self.grace.push(Beat {
                notes: vec![note],
                ..Beat::rest(Value::new(base(at(line, 8)).unwrap_or(3)))
            }),
        }
    }
    fn direction(&mut self, line: &[char]) {
        let text = plain(&cut(line, 25, 80));
        for kind in [at(line, 17), at(line, 18)] {
            match kind {
                'A' if self.index == 0 => {
                    self.open();
                    self.song.bars[self.bar].jumps.push(Jump::Segno);
                }
                'B' | 'C' | 'D' if !text.is_empty() => self.words.push(text.clone()),
                'R' if self.index == 0 && !text.is_empty() => {
                    self.open();
                    self.song.bars[self.bar].section.clone_from(&text);
                }
                'G' => match dynamic(&text) {
                    Some(own) => self.louder = own,
                    None if !text.is_empty() => self.words.push(text.clone()),
                    None => {}
                },
                // Eine Gabel öffnet sich, wenn ihr Anfang spitz ist.
                'E' => self.wedge = Some(matches!(cut(line, 19, 21).as_str(), "" | "0")),
                'F' => self.wedge = None,
                'U' => self.ottava = 1,
                'V' => self.ottava = -1,
                'W' => self.ottava = 0,
                'H' | 'J' | 'P' | 'Q' => self.song.lost.add("Pedal und gestrichelte Linien"),
                _ => {}
            }
        }
    }
    fn line(&mut self, text: &str) {
        let line: Vec<char> = text.chars().collect();
        match at(&line, 1) {
            'A'..='G' | 'r' => self.event(&line),
            ' ' if ('A'..='G').contains(&at(&line, 2)) => self.chord(&line),
            'g' => self.grace(&line),
            'c' => {
                self.now += self.long(&line);
                self.song.lost.add("Stichnoten");
            }
            'f' => self.song.lost.add("Generalbass"),
            'b' => {
                self.now = (self.now - self.long(&line)).max(0.);
                self.wish = self.wish.map(|w| w + 1);
            }
            'i' => {
                self.open();
                self.now += self.long(&line);
            }
            'm' => self.barline(&line),
            '*' => self.direction(&line),
            '$' => self.attributes(text),
            _ => {}
        }
    }
}
pub(super) fn read(data: &[u8]) -> Result<Song, String> {
    let text = latin(data);
    let mut song = Song::default();
    let mut files: Vec<Vec<String>> = vec![Vec::new()];
    let mut comment = false;
    for line in text.lines() {
        match line.chars().next() {
            Some('&') => comment = !comment,
            Some('@') => {}
            _ if comment => {}
            Some('/') => files.push(Vec::new()),
            // Eine lange Zeile geht hier weiter. Im Kopf ist es ein Wort.
            Some('a')
                if files
                    .last()
                    .is_some_and(|f| f.iter().any(|l| l.starts_with('$'))) =>
            {
                if let Some(own) = files.last_mut().and_then(|f| f.last_mut()) {
                    own.push_str(&line[1..]);
                }
            }
            _ => {
                let own = files.last_mut().ok_or("Die Datei ist beschädigt.")?;
                own.push(line.to_owned());
            }
        }
    }
    for lines in files {
        let Some(start) = lines.iter().position(|l| l.starts_with('$')) else {
            continue;
        };
        // Im Kopf hat jede Angabe ihre feste Zeile.
        let head = |number: usize| {
            let own = lines[..start].get(number - 1);
            own.map_or(String::new(), |l| plain(l.trim()))
        };
        if song.parts.is_empty() {
            song.title = head(7);
            song.subtitle = head(8);
        }
        let index = song.parts.len();
        let part = Part {
            name: head(9),
            ..Part::default()
        };
        let mut reader = Reader {
            song: &mut song,
            index,
            part,
            division: 1.,
            now: 0.,
            last: None,
            wish: None,
            bar: 0,
            closed: true,
            next: Bar::default(),
            meter: (4, 4),
            key: 0,
            ending: 0,
            held: BTreeMap::new(),
            grace: Vec::new(),
            words: Vec::new(),
            louder: "",
            wedge: None,
            ottava: 0,
            clefs: BTreeMap::new(),
        };
        for line in &lines[start..] {
            reader.line(line);
        }
        let part = reader.part;
        song.parts.push(part);
    }
    lengths(&mut song);
    Ok(song)
}
/// Auftakt und geteilte Takte: Es gilt der längste Inhalt aller Stimmen.
fn lengths(song: &mut Song) {
    let mut before: Option<f64> = None;
    for index in 0..song.bars.len() {
        let lanes = song
            .parts
            .iter()
            .filter_map(|p| p.bars.get(index))
            .flatten();
        let own = lanes.map(Lane::quarters).fold(0., f64::max);
        let whole = song.bars[index].quarters();
        if own <= 0. || (own - whole).abs() < 1e-3 {
            before = None;
        } else if index == 0 && own < whole {
            song.pickup = true;
        } else {
            let halves = before.is_some_and(|b| (b + own - whole).abs() < 1e-3);
            song.bars[index].length = Some(own);
            song.bars[index].uncounted = halves;
            before = if halves { None } else { Some(own) };
        }
    }
}
