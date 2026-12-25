//! Musikbraille nach dem „Music Braille Code“ in der internationalen Fassung.
//!
//! Eine Zelle ist ein Byte, Punkt 1 ist das niedrigste Bit. Im Quelltext stehen
//! Zeichen als Braille-ASCII, so wie sie auch in einer BRF-Datei landen.

/// Zellen als Bitmuster der sechs Punkte.
pub type Cell = u8;
/// Braille-ASCII in der Reihenfolge der Bitmuster.
const ASCII: &[u8; 64] = b" A1B'K2L@CIF/MSP\"E3H9O6R^DJG>NTQ,*5<-U8V.%[$+X!&;:4\\0Z7(_?W]#Y)=";

/// Zeichen einer Zelle in Braille-ASCII.
#[must_use]
pub fn ascii(cell: Cell) -> char {
    char::from(ASCII[usize::from(cell & 63)])
}
/// Dieselbe Zelle als Unicode-Zeichen, das Hilfstechnik unverändert ausgibt.
#[must_use]
pub fn unicode(cell: Cell) -> char {
    char::from_u32(0x2800 + u32::from(cell & 63)).unwrap_or(' ')
}
/// Zellen zu Braille-ASCII. Unbekannte Zeichen werden leer.
#[must_use]
pub fn cells(text: &str) -> Vec<Cell> {
    let own = |c: char| {
        let c = c.to_ascii_uppercase();
        let at = ASCII.iter().position(|a| char::from(*a) == c);
        at.map_or(0, |at| u8::try_from(at).unwrap_or(0))
    };
    text.chars().map(own).collect()
}
/// Schwarzschrift in Basisschrift ohne Kürzungen, Großschreibung entfällt.
#[must_use]
pub fn literary(text: &str) -> Vec<Cell> {
    let mut out = String::new();
    let mut number = false;
    for c in text.chars().flat_map(char::to_lowercase) {
        let digit = c.to_digit(10);
        if digit.is_some() && !number {
            out.push('#');
        }
        number = digit.is_some();
        let own = match c {
            '1'..='9' => {
                out.push(char::from(
                    b'A' + u8::try_from(digit.unwrap_or(1)).unwrap_or(1) - 1,
                ));
                continue;
            }
            '0' => "J",
            'a'..='z' => {
                out.push(c);
                continue;
            }
            'ä' | 'æ' => ">",
            'ö' | 'ø' => "[",
            'ü' => "\\",
            'ß' => "!",
            'à' | 'á' | 'â' | 'ã' | 'å' => "A",
            'è' | 'é' | 'ê' | 'ë' => "E",
            'ì' | 'í' | 'î' | 'ï' => "I",
            'ò' | 'ó' | 'ô' | 'õ' => "O",
            'ù' | 'ú' | 'û' => "U",
            'ç' | 'č' => "C",
            'ñ' => "N",
            ',' => "1",
            '.' => "'",
            ':' => "3",
            ';' => "2",
            '?' => "5",
            '!' => "6",
            '-' | '–' | '—' => "-",
            '\'' | '’' => ",",
            '(' | ')' => "7",
            '„' | '“' | '”' | '"' => "8",
            _ => " ",
        };
        out.push_str(own);
    }
    cells(&out)
}
fn upper(number: u32) -> String {
    let digit = |c: char| char::from(b"JABCDEFGHI"[c.to_digit(10).unwrap_or(0) as usize]);
    number.to_string().chars().map(digit).collect()
}
fn lower(number: u32) -> String {
    let digit = |c: char| char::from(b"0123456789"[c.to_digit(10).unwrap_or(0) as usize]);
    number.to_string().chars().map(digit).collect()
}

/// Ein Ton mit seiner Höhe in Stufen, das eingestrichene C ist 0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tone {
    /// Stufe ohne Vorzeichen.
    pub step: i32,
    /// Gedrucktes Vorzeichen in Halbtönen.
    pub sign: Option<i8>,
    /// Bindet an den nächsten gleichen Ton.
    pub tied: bool,
}
/// Lage eines Tons in einem Bogen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slur {
    /// Ein kurzer Bogen führt zum nächsten Ton.
    pub onward: bool,
    /// Hier beginnt ein langer Bogen.
    pub opens: bool,
    /// Hier endet ein langer Bogen.
    pub closes: bool,
}
/// Eine Note, ein Akkord oder eine Pause.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Event {
    /// Kennung für die Anzeige, der Einsatz im Stück.
    pub slot: usize,
    /// Dauer einschließlich Punkten und Teilung.
    pub ticks: u32,
    /// Wert ohne Punkte: 0 Ganze, −1 Halbe, −2 Viertel.
    pub exponent: i32,
    /// Zahl der Punkte.
    pub dots: u8,
    /// Töne von unten nach oben, leer bei Pausen.
    pub tones: Vec<Tone>,
    /// Zahl einer Teilung, die hier beginnt.
    pub tuplet: Option<u32>,
    /// Bögen an diesem Ton.
    pub slur: Slur,
    /// Artikulation und Verzierung mit ihren MusicXML-Namen.
    pub signs: Vec<String>,
    /// Dynamik als Wort, etwa `mf`, oder `<`, `>` und `!` für Gabeln.
    pub words: Vec<String>,
}
/// Ende eines Takts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Close {
    /// Gewöhnlicher Taktstrich, in Braille ein Leerraum.
    #[default]
    Plain,
    /// Doppelstrich.
    Double,
    /// Schlussstrich.
    Final,
    /// Ende einer Wiederholung.
    Repeat,
}
/// Ein Takt einer Zeile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bar {
    /// Gedruckte Taktzahl.
    pub number: u32,
    /// Länge.
    pub ticks: u32,
    /// Lückenlose Stimmen, von der ersten bis zur letzten.
    pub voices: Vec<Vec<Event>>,
    /// Neue Tonart: Zahl der Kreuze, negativ für Be, und aufgelöste Zeichen.
    pub key: Option<(i8, i8)>,
    /// Neue Taktart mit Zähler und Nenner, `true` für C und ₵.
    pub meter: Option<(u32, u32, bool)>,
    /// Beginnt hier eine Wiederholung?
    pub open: bool,
    /// Nummer einer Klammer, die hier beginnt.
    pub volta: Option<u32>,
    /// Ende des Takts.
    pub close: Close,
    /// Steht nur für den Takt davor.
    pub again: bool,
}
/// Eine Notenzeile.
#[derive(Clone, Debug, Default)]
pub struct Line {
    /// Name für die Legende.
    pub name: String,
    /// Vorsatz jeder Brailleziele in Braille-ASCII, etwa `.>` für die rechte Hand.
    pub lead: String,
    /// Akkorde und Stimmen zählen von unten, wie in Bassschlüsseln üblich.
    pub upward: bool,
    /// Takte.
    pub bars: Vec<Bar>,
}
/// Zusammengehörige Zellen, die kein Zeilenwechsel trennt.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Unit {
    /// Zellen vor dem Oktavzeichen.
    lead: String,
    /// Das Oktavzeichen, nur bei Tönen.
    octave: &'static str,
    /// Braucht es das Zeichen auch mitten in der Zeile?
    marked: bool,
    tail: String,
    slot: Option<usize>,
}
/// Zellen eines Takts mit dem Einsatz, zu dem sie gehören.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Text {
    /// Zellen von links nach rechts.
    pub cells: Vec<Cell>,
    /// Einsatz je Zelle, bei Leerraum und Taktzeichen keiner.
    pub slots: Vec<Option<usize>>,
}
impl Text {
    fn push(&mut self, text: &str, slot: Option<usize>) {
        let own = cells(text);
        self.slots.extend(own.iter().map(|_| slot));
        self.cells.extend(own);
    }
    fn append(&mut self, other: Self) {
        self.cells.extend(other.cells);
        self.slots.extend(other.slots);
    }
}

const NOTES: [&str; 4] = ["YZ&=(!)", "NOPQRST", "?:$]\\[W", "DEFGHIJ"];
const RESTS: [&str; 4] = ["M", "U", "V", "X"];
/// Zeichen eines Werts. Kurze Werte teilen sich die Zeichen der langen.
fn form(exponent: i32) -> usize {
    usize::try_from(-exponent).unwrap_or(0) % 4
}
const fn small(exponent: i32) -> bool {
    exponent <= -4
}
fn octave(step: i32) -> &'static str {
    match 4 + step.div_euclid(7) {
        ..=0 => "@@",
        1 => "@",
        2 => "^",
        3 => "_",
        4 => "\"",
        5 => ".",
        6 => ";",
        7 => ",",
        _ => ",,",
    }
}
/// Bis zur Terz nie, ab der Sexte immer, dazwischen nur bei neuer Oktave.
fn leaps(from: Option<i32>, to: i32) -> bool {
    let Some(from) = from else { return true };
    match (from - to).abs() {
        0..=2 => false,
        3 | 4 => from.div_euclid(7) != to.div_euclid(7),
        _ => true,
    }
}
fn accidental(sign: i8) -> &'static str {
    match sign {
        -2 => "<<",
        -1 => "<",
        1 => "%",
        2 => "%%",
        _ => "*",
    }
}
/// Zeichen vor und hinter der Note.
fn sign(name: &str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "staccato" => ("8", ""),
        "staccatissimo" | "staccatissimo-drop" | "staccatissimo-stroke" => (",8", ""),
        "accent" => (".8", ""),
        "strong-accent" => (";8", ""),
        "tenuto" => ("_8", ""),
        "down-bow" => ("<B", ""),
        "up-bow" => ("<'", ""),
        "trill" => ("6", ""),
        "short-trill" => ("\"6", ""),
        "mordent" => ("\"6L", ""),
        "turn" => (",4", ""),
        "inverted-turn" => (",4L", ""),
        "arpeggio" => (">K", ""),
        "fermata" => ("", "<L"),
        "breath" => ("", ",/"),
        "caesura" => ("", ",//"),
        _ => return None,
    })
}
/// Kennt die Übertragung dieses Zeichen?
#[must_use]
pub fn known(name: &str) -> bool {
    sign(name).is_some()
}
/// Lassen sich die Werte einer Stimme auch anders zum Takt ergänzen?
fn doubtful(voice: &[Event], ticks: u32) -> bool {
    // Anzahl der Deutungen je Summe, mehr als zwei zählen wie zwei.
    let mut sums = std::collections::BTreeMap::from([(0_u32, 1_u8)]);
    for event in voice {
        let other = if small(event.exponent) {
            event.ticks.checked_mul(16)
        } else {
            (event.ticks % 16 == 0).then_some(event.ticks / 16)
        };
        let mut next = std::collections::BTreeMap::new();
        for (sum, ways) in sums {
            for own in [Some(event.ticks), other].into_iter().flatten() {
                let to = sum.saturating_add(own);
                if to <= ticks {
                    let count: &mut u8 = next.entry(to).or_default();
                    *count = (*count + ways).min(2);
                }
            }
        }
        sums = next;
    }
    sums.get(&ticks).copied().unwrap_or(0) != 1
}
impl Event {
    fn units(&self, upward: bool, before: &mut Option<i32>, size: Option<bool>) -> Unit {
        let mut unit = Unit {
            slot: Some(self.slot),
            ..Unit::default()
        };
        if self.slur.opens {
            unit.lead.push_str(";B");
        }
        for word in &self.words {
            match word.as_str() {
                "<" => unit.lead.push_str(">C"),
                ">" => unit.lead.push_str(">D"),
                "!<" => unit.lead.push_str(">3"),
                "!>" => unit.lead.push_str(">4"),
                word => {
                    let own = word.chars().filter(char::is_ascii_alphabetic);
                    unit.lead.push('>');
                    unit.lead.extend(own.map(|c| c.to_ascii_uppercase()));
                }
            }
            // Hinter einem Wort beginnt die Oktave neu.
            *before = None;
        }
        let worded = !self.words.is_empty();
        let mut rest = String::new();
        if let Some(number) = self.tuplet {
            if number == 3 {
                rest.push('2');
            } else {
                rest.push('_');
                rest.push_str(&lower(number));
                rest.push('\'');
            }
        }
        match size {
            Some(true) => rest.push_str(",<1"),
            Some(false) => rest.push_str("^<1"),
            None => {}
        }
        let has = |name: &str| self.signs.iter().any(|n| n == name);
        // Punkt und Strich zusammen haben ein gemeinsames Zeichen.
        let mezzo = has("staccato") && has("tenuto");
        let mut signs: Vec<_> = self
            .signs
            .iter()
            .filter(|n| !mezzo || !["staccato", "tenuto"].contains(&n.as_str()))
            .filter_map(|n| sign(n))
            .collect();
        if mezzo {
            signs.insert(0, ("\"8", ""));
        }
        signs.iter().for_each(|s| rest.push_str(s.0));
        let shape = form(self.exponent);
        let dots = "'".repeat(usize::from(self.dots));
        let main = if upward {
            self.tones.first()
        } else {
            self.tones.last()
        };
        if let Some(main) = main {
            if let Some(own) = main.sign {
                rest.push_str(accidental(own));
            }
            unit.octave = octave(main.step);
            unit.marked = leaps(*before, main.step);
            *before = Some(main.step);
            let at = usize::try_from(main.step.rem_euclid(7)).unwrap_or(0);
            unit.tail.push_str(&NOTES[shape][at..=at]);
            unit.tail.push_str(&dots);
            let whole = self.tones.iter().all(|t| t.tied);
            let chord = self.tones.len() > 1;
            if main.tied && !(whole && chord) {
                unit.tail.push_str("@C");
            }
            let mut last = main.step;
            let mut others: Vec<_> = self.tones.iter().filter(|t| *t != main).collect();
            if !upward {
                others.reverse();
            }
            for tone in others {
                if let Some(own) = tone.sign {
                    unit.tail.push_str(accidental(own));
                }
                let wide = (tone.step - main.step).abs();
                if wide > 7 || wide == 0 || (tone.step - last).abs() > 7 {
                    unit.tail.push_str(octave(tone.step));
                }
                last = tone.step;
                let at = usize::try_from((wide - 1).rem_euclid(7)).unwrap_or(6);
                unit.tail.push_str(&"/+#903-"[at..=at]);
                if tone.tied && !whole {
                    unit.tail.push_str("@C");
                }
            }
            if whole && chord {
                unit.tail.push_str(".C");
            }
        } else {
            unit.tail.push_str(RESTS[shape]);
            unit.tail.push_str(&dots);
        }
        signs.iter().for_each(|s| unit.tail.push_str(s.1));
        if self.slur.onward {
            unit.tail.push('C');
        }
        if self.slur.closes {
            unit.tail.push_str("^2");
        }
        // Nach Wörtern verhindert Punkt 3, dass sie weitergelesen werden.
        let next = rest.chars().next();
        let next = next.or_else(|| unit.octave.chars().next().filter(|_| main.is_some()));
        let next = next.or_else(|| unit.tail.chars().next());
        if worded && next.is_some_and(|c| cells(&c.to_string())[0] & 7 != 0) {
            unit.lead.push('\'');
        }
        unit.lead.push_str(&rest);
        unit
    }
}
impl Bar {
    fn units(&self, upward: bool, before: &mut Option<i32>) -> Vec<Unit> {
        let plain = |tail: &str| Unit {
            tail: tail.to_owned(),
            ..Unit::default()
        };
        let mut all = Vec::new();
        if self.open {
            all.push(plain("<7"));
            *before = None;
        }
        if let Some(number) = self.volta {
            all.push(plain(&format!("#{}", lower(number))));
            *before = None;
        }
        let voices: Vec<_> = self.voices.iter().filter(|v| !v.is_empty()).collect();
        let first = all.len();
        if self.again {
            all.push(plain("7"));
        } else if voices.iter().all(|v| {
            v.iter()
                .all(|e| e.tones.is_empty() && e.words.is_empty() && e.signs.is_empty())
        }) {
            let slot = voices.first().and_then(|v| v.first()).map(|e| e.slot);
            all.push(Unit { slot, ..plain("M") });
            *before = None;
        } else {
            let sorted: Vec<_> = if upward {
                voices.into_iter().rev().collect()
            } else {
                voices
            };
            for (i, voice) in sorted.iter().enumerate() {
                if i > 0 {
                    all.push(plain("<>"));
                    *before = None;
                }
                let doubt = doubtful(voice, self.ticks);
                let mut size = None;
                for event in *voice {
                    let own = small(event.exponent);
                    let shown = (doubt && size != Some(own)).then_some(own);
                    size = Some(own);
                    all.push(event.units(upward, before, shown));
                }
            }
            if sorted.len() > 1 {
                *before = None;
            }
        }
        // Eine Klammernummer liest sich sonst mit der ersten Note zusammen.
        if first > 0 && self.volta.is_some() {
            let next = &all[first];
            let next = [&next.lead, next.octave, &next.tail].concat();
            if cells(&next).first().is_some_and(|c| c & 7 != 0) {
                all[first - 1].tail.push('\'');
            }
        }
        match self.close {
            Close::Plain => {}
            Close::Double => all.push(plain("<K'")),
            Close::Final => all.push(plain("<K")),
            Close::Repeat => all.push(plain("<2")),
        }
        if self.close != Close::Plain {
            *before = None;
        }
        all
    }
    /// Neue Tonart und Taktart als eigenes Zeichen vor dem Takt.
    fn heading(&self) -> String {
        let mut own = String::new();
        if let Some((fifths, cancel)) = self.key {
            let many = |count: i8, sign: &str| {
                let count = u32::from(count.unsigned_abs());
                if count > 3 {
                    format!("#{}{sign}", upper(count))
                } else {
                    sign.repeat(count as usize)
                }
            };
            own.push_str(&many(cancel, "*"));
            own.push_str(&many(fifths, if fifths > 0 { "%" } else { "<" }));
        }
        match self.meter {
            Some((_, 2, true)) => own.push_str("_C"),
            Some((_, _, true)) => own.push_str(".C"),
            Some((over, under, _)) => {
                own.push('#');
                own.push_str(&upper(over));
                own.push_str(&lower(under));
            }
            None => {}
        }
        own
    }
}
/// Schreibt Einheiten. Am Zeilenbeginn trägt der erste Ton sein Oktavzeichen.
fn write(units: &[Unit], fresh: &mut bool) -> Text {
    let mut text = Text::default();
    for unit in units {
        text.push(&unit.lead, unit.slot);
        if unit.marked || (*fresh && !unit.octave.is_empty()) {
            text.push(unit.octave, unit.slot);
        }
        if !unit.octave.is_empty() {
            *fresh = false;
        }
        text.push(&unit.tail, unit.slot);
    }
    text
}
/// Takte einer Zeile hintereinander, wie sie auf einer Braillezeile stehen.
#[must_use]
pub fn stretch(line: &Line, bars: std::ops::Range<usize>) -> Text {
    let mut text = Text::default();
    let mut before = None;
    let mut fresh = true;
    for bar in &line.bars[bars] {
        if !text.cells.is_empty() {
            text.push(" ", None);
        }
        let head = bar.heading();
        if !head.is_empty() {
            text.push(&head, None);
            text.push(" ", None);
            before = None;
        }
        text.append(write(&bar.units(line.upward, &mut before), &mut fresh));
    }
    text
}

/// Maße einer Brailleseite.
#[derive(Clone, Copy, Debug)]
pub struct Paper {
    /// Zellen je Zeile.
    pub width: usize,
    /// Zeilen je Seite.
    pub height: usize,
}
impl Default for Paper {
    fn default() -> Self {
        Self {
            width: 40,
            height: 25,
        }
    }
}
/// Zerlegt einen Takt in Stücke, die in eine Zeile passen. Punkt 5 am Ende
/// sagt, dass der Takt weitergeht.
fn pieces(units: &[Unit], width: usize) -> Vec<Vec<Cell>> {
    let mut all = Vec::new();
    let mut from = 0;
    while from < units.len() {
        let mut to = from + 1;
        while to < units.len() {
            let room = width - usize::from(to + 1 < units.len());
            if write(&units[from..=to], &mut true).cells.len() > room {
                break;
            }
            to += 1;
        }
        let mut own = write(&units[from..to], &mut true).cells;
        if to < units.len() {
            own.extend(cells("\""));
        }
        all.push(own);
        from = to;
    }
    all
}
/// Eine ganze Partitur als BRF-Text, Takt unter Takt.
///
/// `head` steht mittig über den Noten, etwa Titel und Tempo.
#[must_use]
pub fn brf(head: &[Vec<Cell>], lines: &[Line], paper: Paper) -> String {
    let width = paper.width.max(20);
    let mut blocks: Vec<Vec<Vec<Cell>>> = Vec::new();
    let mut top: Vec<Vec<Cell>> = Vec::new();
    for text in head {
        top.extend(wrapped(text, width).into_iter().map(|l| centred(l, width)));
    }
    let bars = lines.first().map_or(0, |l| l.bars.len());
    if let Some(first) = lines.first().and_then(|l| l.bars.first()) {
        top.push(centred(cells(&first.heading()), width));
    }
    if lines.len() > 1 {
        for line in lines {
            let mut own = cells(&line.lead);
            own.push(0);
            own.push(0);
            own.extend(literary(&line.name));
            own.truncate(width);
            top.push(own);
        }
    }
    top.push(Vec::new());
    let side = lines.iter().map(|l| l.lead.chars().count()).max();
    let side = side.unwrap_or(0);
    let hands = lines.iter().any(|l| l.lead.ends_with('>'));
    let mut from = 0;
    while from < bars {
        let number = cells(&format!("#{}", upper(lines[0].bars[from].number)));
        let margin = number.len() + 1;
        let room = width - margin - side - usize::from(hands);
        // So viele Takte, wie in allen Zeilen nebeneinander passen.
        let mut before = vec![None; lines.len()];
        let mut fresh = vec![true; lines.len()];
        let mut columns: Vec<Vec<Vec<Cell>>> = Vec::new();
        let mut used = 0;
        let mut to = from;
        while to < bars {
            let head = if to > 0 && to > from {
                lines[0].bars[to].heading()
            } else {
                String::new()
            };
            // Eine neue Vorzeichnung beginnt eine neue Zeile.
            if !head.is_empty() {
                break;
            }
            let (mut then, mut young) = (before.clone(), fresh.clone());
            let column: Vec<_> = lines
                .iter()
                .enumerate()
                .map(|(i, line)| {
                    let units = line.bars[to].units(line.upward, &mut then[i]);
                    write(&units, &mut young[i]).cells
                })
                .collect();
            let wide = column.iter().map(Vec::len).max().unwrap_or(0);
            let gap = usize::from(to > from);
            if used + gap + wide > room {
                break;
            }
            used += gap + wide;
            columns.push(column);
            (before, fresh) = (then, young);
            to += 1;
        }
        let mut block = Vec::new();
        let heading = lines[0].bars[from].heading();
        if from > 0 && !heading.is_empty() {
            block.push(centred(cells(&heading), width));
        }
        let lead = |i: usize, first: bool| {
            let mut own = if i == 0 && first {
                number.clone()
            } else {
                vec![0; number.len()]
            };
            own.push(0);
            own.extend(cells(&lines[i].lead));
            own.resize(margin + side, 0);
            own
        };
        // Zeilen, die untereinander stehen. Punkt 3 trennt das Handzeichen von
        // allem, was mit den Punkten 1, 2 oder 3 beginnt.
        let joined = |rows: Vec<(usize, Vec<Cell>)>, first: bool| {
            let needs = |(i, own): &(usize, Vec<Cell>)| {
                lines[*i].lead.ends_with('>') && own.first().is_some_and(|c| c & 7 != 0)
            };
            let wide = rows.iter().any(needs);
            let rows = rows.into_iter().map(|own| {
                let mut row = lead(own.0, first);
                if wide {
                    row.push(if needs(&own) { 4 } else { 0 });
                }
                row.extend(own.1);
                row
            });
            rows.collect::<Vec<_>>()
        };
        if to == from {
            // Selbst ein Takt ist zu lang: Er bricht an einer Note um.
            let parts: Vec<_> = lines
                .iter()
                .map(|l| pieces(&l.bars[from].units(l.upward, &mut None), room))
                .collect();
            let most = parts.iter().map(Vec::len).max().unwrap_or(0);
            for k in 0..most {
                let own = parts.iter().enumerate();
                let own = own.filter_map(|(i, p)| Some((i, p.get(k)?.clone())));
                block.extend(joined(own.collect(), k == 0));
            }
            to += 1;
        } else {
            let rows = (0..lines.len()).map(|i| {
                let mut row = Vec::new();
                for (k, column) in columns.iter().enumerate() {
                    let wide = column.iter().map(Vec::len).max().unwrap_or(0);
                    let gap = wide - column[i].len();
                    row.extend(&column[i]);
                    if k + 1 == columns.len() {
                        break;
                    }
                    // Führungspunkte überbrücken eine weite Lücke.
                    if gap > 5 {
                        row.push(0);
                        row.resize(row.len() + gap - 1, 4);
                    } else {
                        row.resize(row.len() + gap, 0);
                    }
                    row.push(0);
                }
                (i, row)
            });
            block.extend(joined(rows.collect(), true));
        }
        if lines.len() > 1 {
            block.push(Vec::new());
        }
        blocks.push(block);
        from = to;
    }
    paged(top, blocks, width, paper.height.max(6))
}
fn centred(line: Vec<Cell>, width: usize) -> Vec<Cell> {
    let mut own = vec![0; width.saturating_sub(line.len()) / 2];
    own.extend(line);
    own
}
fn wrapped(text: &[Cell], width: usize) -> Vec<Vec<Cell>> {
    let mut all: Vec<Vec<Cell>> = Vec::new();
    for word in text.split(|c| *c == 0).filter(|w| !w.is_empty()) {
        for part in word.chunks(width - 6) {
            match all.last_mut() {
                Some(last) if last.len() + 1 + part.len() <= width - 6 => {
                    last.push(0);
                    last.extend(part);
                }
                _ => all.push(part.to_vec()),
            }
        }
    }
    all
}
fn paged(top: Vec<Vec<Cell>>, blocks: Vec<Vec<Vec<Cell>>>, width: usize, height: usize) -> String {
    let mut pages: Vec<Vec<Vec<Cell>>> = vec![Vec::new()];
    let mut add = |rows: Vec<Vec<Cell>>| {
        // Die erste Zeile jeder Seite trägt ihre Nummer.
        let last = pages.last().map_or(0, Vec::len);
        if last > 0 && last + rows.len() > height - 1 {
            pages.push(Vec::new());
        }
        for row in rows {
            if pages.last().is_some_and(|p| p.len() + 1 >= height) {
                pages.push(Vec::new());
            }
            if let Some(page) = pages.last_mut() {
                page.push(row);
            }
        }
    };
    add(top);
    blocks.into_iter().for_each(&mut add);
    let mut out = String::new();
    for (i, page) in pages.iter().enumerate() {
        let number = format!("#{}", upper(u32::try_from(i + 1).unwrap_or(1)));
        out.push_str(&" ".repeat(width.saturating_sub(number.len())));
        out.push_str(&number);
        out.push_str("\r\n");
        for row in page {
            let own: String = row.iter().map(|c| ascii(*c)).collect();
            out.push_str(own.trim_end());
            out.push_str("\r\n");
        }
        out.push('\u{c}');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const Q: u32 = 5040;

    fn note(step: i32, exponent: i32) -> Event {
        Event {
            ticks: (4 * Q) >> -exponent,
            exponent,
            tones: vec![Tone {
                step,
                ..Tone::default()
            }],
            ..Event::default()
        }
    }
    fn line(bars: &[Vec<Event>]) -> Line {
        let bars = bars.iter().enumerate().map(|(i, voice)| Bar {
            number: i as u32 + 1,
            ticks: 4 * Q,
            voices: vec![voice.clone()],
            ..Bar::default()
        });
        Line {
            bars: bars.collect(),
            ..Line::default()
        }
    }
    fn shown(line: &Line) -> String {
        let own = stretch(line, 0..line.bars.len());
        own.cells.iter().map(|c| ascii(*c)).collect()
    }
    #[test]
    fn cells_match_their_dots() {
        let dots = |list: &[u8]| list.iter().map(|d| 1 << (d - 1)).sum::<u8>();
        // Viertel C bis H, Kreuz, Be, Auflösung und vierte Oktave.
        for (text, own) in [
            ("?", &[1, 4, 5, 6][..]),
            (":", &[1, 5, 6]),
            ("$", &[1, 2, 4, 6]),
            ("]", &[1, 2, 4, 5, 6]),
            ("\\", &[1, 2, 5, 6]),
            ("[", &[2, 4, 6]),
            ("W", &[2, 4, 5, 6]),
            ("%", &[1, 4, 6]),
            ("<", &[1, 2, 6]),
            ("*", &[1, 6]),
            ("\"", &[5]),
            ("#", &[3, 4, 5, 6]),
            (">", &[3, 4, 5]),
            ("_", &[4, 5, 6]),
        ] {
            assert_eq!(cells(text), [dots(own)], "{text}");
        }
        for cell in 0..64 {
            assert_eq!(cells(&ascii(cell).to_string()), [cell]);
        }
        assert_eq!(unicode(dots(&[1, 4, 5, 6])), '⠹');
    }
    #[test]
    fn octave_marks_follow_the_interval() {
        // C E G C: Terz und Terz ohne, Quarte in die neue Oktave mit Zeichen.
        let own = line(&[[0, 2, 4, 7].map(|s| note(s, -2)).to_vec()]);
        assert_eq!(shown(&own), "\"?$\\.?");
        // C G bleibt in der Oktave, G D steigt eine Quinte in die nächste.
        let own = line(&[[0, 4, 8, 3].map(|s| note(s, -2)).to_vec()]);
        assert_eq!(shown(&own), "\"?\\.:\"]");
        let own = line(&[[-15, -7, -1, 0].map(|s| note(s, -2)).to_vec()]);
        assert_eq!(shown(&own), "@W_?_W?");
    }
    #[test]
    fn values_chords_and_signs_are_complete() {
        let mut first = note(4, -1);
        first.dots = 1;
        first.ticks = 3 * Q;
        first.tones[0].sign = Some(1);
        first.signs = vec!["accent".into(), "fermata".into()];
        let mut second = note(7, -2);
        for step in [5, 3] {
            second.tones.insert(
                0,
                Tone {
                    step,
                    ..Tone::default()
                },
            );
        }
        second.tones.sort_by_key(|t| t.step);
        let own = line(&[vec![first, second]]);
        // Akkord von oben: C mit Terz und Quinte darunter.
        assert_eq!(shown(&own), ".8%\"R'<L.?+9");
        let mut both = note(4, 0);
        both.signs = vec!["staccato".into(), "tenuto".into(), "turn".into()];
        assert_eq!(shown(&line(&[vec![both]])), "\"8,4\"(");
        let mut up = own.clone();
        up.upward = true;
        up.bars[0].voices[0].remove(0);
        up.bars[0].ticks = Q;
        // Von unten: F mit Terz und Quinte darüber.
        assert_eq!(shown(&up), "\"]+9");
    }
    #[test]
    fn short_values_are_marked_only_in_doubt() {
        let run = vec![note(0, -4); 16];
        assert_eq!(shown(&line(&[run]))[..2], *"\"Y");
        // Eine Ganze und ein Sechzehntel sehen gleich aus. Hier passt nur eins.
        assert_eq!(shown(&line(&[vec![note(0, 0)]])), "\"Y");
        let mut odd = line(&[vec![note(0, -4)]]);
        odd.bars[0].ticks = 2 * Q;
        assert_eq!(shown(&odd), ",<1\"Y");
    }
    #[test]
    fn slurs_ties_words_and_tuplets() {
        let mut all = [0, 1, 2, 3].map(|s| note(s, -2)).to_vec();
        all[0].slur.onward = true;
        all[1].tones[0].tied = true;
        all[2].words = vec!["mf".into(), "<".into()];
        all[3].words = vec!["!<".into()];
        assert_eq!(shown(&line(&[all])), "\"?C:@C>MF>C\"$>3\"]");
        let mut three = vec![note(0, -2); 3];
        three[0].tuplet = Some(3);
        three.iter_mut().for_each(|e| e.ticks = 2 * Q / 3);
        three.push(note(0, -1));
        three[3].tones.clear();
        assert_eq!(shown(&line(&[three])), "2\"???U");
        let mut long = [0, 1, 2, 3].map(|s| note(s, -2)).to_vec();
        long[0].slur.opens = true;
        long[0].words = vec!["p".into()];
        long[3].slur.closes = true;
        assert_eq!(shown(&line(&[long])), ";B>P\"?:$]^2");
    }
    #[test]
    fn bars_carry_their_form() {
        let mut own = line(&[vec![note(0, 0)], vec![note(0, 0)], vec![], vec![]]);
        own.bars[0].key = Some((-4, 0));
        own.bars[0].meter = Some((4, 4, false));
        own.bars[0].open = true;
        own.bars[1].volta = Some(1);
        own.bars[1].close = Close::Repeat;
        own.bars[2].key = Some((2, -4));
        own.bars[2].again = true;
        own.bars[3].close = Close::Final;
        assert_eq!(shown(&own), "#D<#D4 <7\"Y #1\"Y<2 #D*%% 7 M<K");
        own.bars[0].voices.push(vec![note(-7, 0)]);
        assert!(shown(&own).starts_with("#D<#D4 <7\"Y<>_Y #1\"Y<2"));
        own.upward = true;
        assert!(shown(&own).starts_with("#D<#D4 <7_Y<>\"Y"));
    }
    #[test]
    fn staves_align_bar_by_bar() {
        let tune: Vec<_> = (0..12)
            .map(|i| [0, 2, 4, 7].map(|s| note(s + i % 3, -2)).to_vec())
            .collect();
        let mut upper = line(&tune);
        upper.lead = ".>".into();
        upper.name = "Rechte Hand".into();
        upper.bars[0].meter = Some((4, 4, false));
        let mut lower = line(&vec![vec![note(-7, 0)]; 12]);
        lower.lead = "_>".into();
        lower.name = "Linke Hand".into();
        let head = [literary("Übung für Zwei"), literary("Nr. 12")];
        let text = brf(&head, &[upper, lower], Paper::default());
        let rows: Vec<&str> = text.lines().collect();
        assert!(rows.iter().all(|r| r.len() <= 41));
        assert!(rows[1].trim() == "\\BUNG F\\R ZWEI", "{text}");
        assert_eq!(rows[2].trim(), "NR' #AB");
        assert_eq!(rows[3].trim(), "#D4");
        let mut seen = 0;
        for (i, row) in rows.iter().enumerate().filter(|r| r.1.contains(".>\"")) {
            let below = rows[i + 1];
            let at = below.find("_>").unwrap();
            assert_eq!(row.find(".>"), Some(at));
            let starts = |r: &str| -> Vec<usize> {
                let own = r.as_bytes();
                (at + 2..own.len())
                    .filter(|k| own[*k] != b' ' && (*k == at + 2 || own[k - 1] == b' '))
                    .filter(|k| own[*k] != b'\'')
                    .collect()
            };
            assert_eq!(starts(row), starts(below), "{row}\n{below}");
            seen += starts(row).len();
        }
        assert_eq!(seen, 12);
        // Ein überlanger Takt bricht an einer Note und sagt es mit Punkt 5.
        let long = line(&[(0..32).map(|i| note(i % 2 * 7, -5)).collect()]);
        let text = brf(
            &[],
            &[long],
            Paper {
                width: 30,
                height: 10,
            },
        );
        let rows: Vec<&str> = text.lines().filter(|r| r.contains('N')).collect();
        assert!(rows.len() > 2 && rows[0].ends_with('"') && !rows.last().unwrap().ends_with('"'));
        assert!(rows.iter().all(|r| r.len() <= 30));
        assert!(text.ends_with('\u{c}'));
    }
}
