//! Musikbraille aus dem, was das Fenster zeigt: ganze Partitur oder Auszug,
//! klingend oder geschrieben. Die Zeichen selbst kennt `velin-accessibility`.
use super::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use velin_accessibility::braille as cells;

#[derive(Deserialize)]
pub(super) struct Export {
    path: String,
    #[serde(default = "width")]
    width: usize,
    #[serde(default = "height")]
    height: usize,
}
const fn width() -> usize {
    40
}
const fn height() -> usize {
    25
}
/// Die Takte von `slot` bis vor `end` für die Brailleansicht.
#[derive(Deserialize)]
pub(super) struct Look {
    staff: usize,
    slot: usize,
    #[serde(default)]
    end: Option<usize>,
}
/// Teilung und ihre Zahl je Zeile des Fensters, Stimme und Einsatz.
type Tuplets = HashMap<(usize, usize, usize), (ObjectId, u32)>;
/// Übertragene Partitur und was sie auslässt.
pub(super) struct Book {
    pub(super) revision: u64,
    lines: Vec<cells::Line>,
    /// Beginn jedes Takts und das Ende.
    bounds: Vec<usize>,
    head: Vec<Vec<cells::Cell>>,
    missing: BTreeSet<&'static str>,
}
fn number(value: &Value) -> usize {
    value.as_u64().unwrap_or(0) as usize
}
/// Vorzeichen der Stufen C bis H in einer gewöhnlichen Tonart.
fn signature(fifths: i8) -> Vec<i64> {
    const SHARPS: [i8; 7] = [2, 4, 6, 1, 3, 5, 7];
    let own = |place: &i8| match fifths {
        0.. => i64::from(*place <= fifths),
        _ => -i64::from(8 - place <= -fifths),
    };
    SHARPS.iter().map(own).collect()
}
/// Freie Zeit einer Stimme als Pausen, an den Zählzeiten ausgerichtet.
fn rests(bar: usize, mut from: usize, to: usize, out: &mut Vec<cells::Event>) -> bool {
    while from < to {
        let unit = (0..=8).map(|k| (k, TickGrid::WHOLE >> k));
        let fit = unit
            .filter(|u| TickGrid::WHOLE.is_multiple_of(u.1) && u.1 <= to - from)
            .find(|u| (from - bar).is_multiple_of(u.1));
        let Some((k, ticks)) = fit else { return false };
        out.push(cells::Event {
            slot: from,
            ticks: ticks as u32,
            exponent: -k,
            ..Default::default()
        });
        from += ticks;
    }
    true
}
/// Tempo als Braille: Wörter und Notenwert mit Zahl.
fn tempo(text: &str) -> Vec<cells::Cell> {
    let text = text.replace(['(', ')'], "");
    let (words, beat) = match text.split_once('=') {
        Some((left, count)) => {
            let (words, unit) = left.rsplit_once(' ').unwrap_or(("", left));
            (words, Some((unit, count.trim())))
        }
        None if text.parse::<u32>().is_ok() => ("", Some(("4", text.as_str()))),
        None => (text.as_str(), None),
    };
    let mut out = cells::literary(words);
    let Some((unit, count)) = beat else {
        return out;
    };
    let dots = unit.chars().filter(|c| *c == '.').count();
    let sign = match unit.trim_end_matches('.') {
        "1" => "Y",
        "2" => "N",
        "8" => "D",
        "16" => "Y",
        _ => "?",
    };
    if !out.is_empty() {
        out.push(0);
    }
    out.extend(cells::cells(&format!("{sign}{}7", "'".repeat(dots))));
    out.extend(cells::literary(count));
    out
}
impl Editor {
    fn book(&mut self) -> Result<&Book> {
        let revision = self.session.revision().get();
        if self.book.as_ref().is_none_or(|b| b.revision != revision) {
            self.book = Some(self.transcribe()?);
        }
        self.book.as_ref().ok_or_else(|| "Keine Noten.".into())
    }
    fn tuplets(&self, shown: &[usize]) -> Result<Tuplets> {
        let score = &self.session.document().scores[0];
        let grid = TickGrid::new(score)?;
        let mut all = HashMap::new();
        for (row, &line) in shown.iter().enumerate() {
            let own = score.staff_at(ensemble::source(score, line));
            let own = own.ok_or("Diese Notenzeile gibt es nicht.")?;
            for (bar, measure) in own.measures.iter().enumerate() {
                for event in measure.voices.voices.iter().flatten() {
                    let Some(id) = event.tuplet_ids.last() else {
                        continue;
                    };
                    let slot = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                    let ratio = score.tuplets.iter().find(|t| t.id() == *id);
                    let count = ratio.map_or(3, |t| u32::from(t.ratio.actual()));
                    let voice = usize::from(event.voice.get() - 1);
                    all.insert((row, voice, slot), (*id, count));
                }
            }
        }
        Ok(all)
    }
    fn transcribe(&mut self) -> Result<Book> {
        // Zusammengefasste Pausen stehen in Braille einzeln.
        let single = std::mem::replace(&mut self.lens.single, true);
        let state = self.snapshot();
        self.lens.single = single;
        let state = state?;
        let shown = self.lens.staves(&self.session.document().scores[0]);
        let tuplets = self.tuplets(&shown)?;
        let list = |key: &str| state[key].as_array().cloned().unwrap_or_default();
        let (bars, marks, staves) = (
            list("bars"),
            list("marks"),
            state["frame"]["staves"].clone(),
        );
        let staves = staves.as_array().cloned().unwrap_or_default();
        let mut bounds: Vec<usize> = bars.iter().map(|b| number(&b["start"])).collect();
        bounds.push(number(&state["end"]));
        let place = |slot: usize| bounds.partition_point(|b| *b <= slot).saturating_sub(1);
        let mut missing = BTreeSet::new();
        // Einsätze je Zeile, Takt und Stimme.
        let mut voices: BTreeMap<(usize, usize, usize), Vec<cells::Event>> = BTreeMap::new();
        let events = list("events");
        for event in &events {
            let (row, slot) = (number(&event["staff"]), number(&event["slot"]));
            let voice = number(&event["voice"]);
            let texts = |key: &str| -> Vec<String> {
                let own = event[key].as_array().into_iter().flatten();
                own.filter_map(|s| s.as_str().map(str::to_owned)).collect()
            };
            let numbers = |key: &str| -> Vec<i64> {
                let own = event[key].as_array().into_iter().flatten();
                own.filter_map(Value::as_i64).collect()
            };
            let (steps, signs) = (numbers("pitches"), numbers("alterations"));
            let mut tones: Vec<cells::Tone> = steps
                .iter()
                .zip(signs)
                .map(|(step, sign)| cells::Tone {
                    step: *step as i32,
                    // Welche Vorzeichen stehen, klärt sich im Takt.
                    sign: Some(sign as i8),
                    tied: event["tied"] == true,
                })
                .collect();
            tones.sort_by_key(|t| t.step);
            let names = texts("signs");
            if names.iter().any(|n| !cells::known(n)) {
                missing.insert("Vorschläge und seltene Zeichen");
            }
            if !event["fingers"].is_null() {
                missing.insert("Fingersätze");
            }
            voices
                .entry((row, place(slot), voice))
                .or_default()
                .push(cells::Event {
                    slot,
                    ticks: number(&event["ticks"]) as u32,
                    exponent: event["length"].as_i64().unwrap_or(-2) as i32,
                    dots: number(&event["dotted"]) as u8,
                    tones,
                    signs: names,
                    ..Default::default()
                });
        }
        let held: BTreeSet<_> = events
            .iter()
            .filter(|e| e["held"] == true)
            .map(|e| {
                let key = |k: &str| number(&e[k]);
                (key("staff"), key("voice"), key("slot"))
            })
            .collect();
        let mut again = BTreeMap::new();
        for mark in &marks {
            let (row, slot) = (number(&mark["staff"]), number(&mark["slot"]));
            let end = number(&mark["end"]);
            let value = mark["value"].as_str().unwrap_or_default();
            match mark["kind"].as_str().unwrap_or_default() {
                "slur" => {
                    let voice = number(&mark["voice"]);
                    let own = voices.iter_mut().filter(|v| v.0.0 == row && v.0.2 == voice);
                    let own = own.flat_map(|v| v.1.iter_mut());
                    let mut own: Vec<_> = own.filter(|e| (slot..=end).contains(&e.slot)).collect();
                    let count = own.len();
                    if count < 2 || own[count - 1].slot != end {
                        missing.insert("Bögen zwischen Stimmen oder Zeilen");
                    } else if count > 4 {
                        own[0].slur.opens = true;
                        own[count - 1].slur.closes = true;
                    } else {
                        own[..count - 1]
                            .iter_mut()
                            .for_each(|e| e.slur.onward = true);
                    }
                }
                "again" => {
                    let size: usize = value.parse().unwrap_or(1);
                    for bar in place(slot)..(place(slot) + size).min(bars.len()) {
                        again.insert((row, bar), size);
                    }
                }
                "dynamic" | "hairpin" | "fermata" => {}
                "tempo" if slot == 0 => {}
                "volta" => {}
                "lyric" => {
                    missing.insert("Liedtext");
                }
                "chord" => {
                    missing.insert("Akkordsymbole");
                }
                "text" | "score" | "expression" | "tempo" | "gradual" | "mark" | "jump" => {
                    missing.insert("Texte und Sprünge");
                }
                _ => {
                    missing.insert("Linien und weitere Zeichen");
                }
            }
        }
        // Dynamik in fester Folge: Gabel endet, Stärke, neue Gabel.
        let mut words = Vec::new();
        for mark in &marks {
            let (row, slot) = (number(&mark["staff"]), number(&mark["slot"]));
            let value = mark["value"].as_str().unwrap_or_default();
            match mark["kind"].as_str() {
                Some("dynamic") => {
                    let own = value.split_whitespace().next().unwrap_or_default();
                    words.push((row, slot, 1, own.to_owned()));
                }
                Some("hairpin") if value == "<" || value == ">" => {
                    words.push((row, slot, 2, value.to_owned()));
                    words.push((row, number(&mark["end"]), 0, format!("!{value}")));
                }
                Some("fermata") => words.push((row, slot, 3, "fermata".to_owned())),
                _ => {}
            }
        }
        words.sort();
        let loud: BTreeSet<_> = words
            .iter()
            .filter(|w| w.2 == 1)
            .map(|w| (w.0, w.1))
            .collect();
        for (row, slot, kind, word) in words {
            // Eine neue Stärke beendet die Gabel von selbst.
            if kind == 0 && loud.contains(&(row, slot)) {
                continue;
            }
            let bar = place(slot);
            let own = voices.range_mut((row, bar, 0)..(row, bar + 1, 0));
            let own = own.flat_map(|v| v.1.iter_mut()).filter(|e| e.slot >= slot);
            match own.min_by_key(|e| e.slot) {
                Some(event) if kind == 3 => event.signs.push(word),
                Some(event) => event.words.push(word),
                None => {
                    missing.insert("Zeichen über leeren Takten");
                }
            }
        }
        let voltas: BTreeMap<_, _> = marks
            .iter()
            .filter(|m| m["kind"] == "volta")
            .filter_map(|m| {
                let value = m["value"].as_str()?;
                let digits = value.split(|c: char| !c.is_ascii_digit());
                let first = digits.filter_map(|d| d.parse().ok()).next()?;
                Some((place(number(&m["slot"])), first))
            })
            .collect();
        let mut lines = Vec::new();
        for (row, staff) in staves.iter().enumerate() {
            let hands = staff["hands"] == true;
            let second = number(&staff["part"]) > 0;
            let name = staff["name"].as_str().unwrap_or_default();
            let lead = match (staves.len(), hands, second) {
                (1, ..) => String::new(),
                (_, true, false) => ".>".to_owned(),
                (_, true, true) => "_>".to_owned(),
                _ => {
                    let own = name.chars().filter(|c| c.is_alphanumeric());
                    let own: String = own.take(3).collect();
                    let own = cells::literary(&own).into_iter().map(cells::ascii);
                    format!("{} ", own.collect::<String>())
                }
            };
            let upward = staff["middle"].as_i64().is_some_and(|m| m < 0);
            let mut last = None;
            let mut own: Vec<cells::Bar> = Vec::with_capacity(bars.len());
            for (at, bar) in bars.iter().enumerate() {
                let (start, stop) = (bounds[at], bounds[at + 1]);
                let own_key = &bar["staves"][row]["now"]["fifths"];
                let fifths = own_key.as_i64().or_else(|| bar["fifths"].as_i64());
                let fifths = fifths.unwrap_or(0) as i8;
                let usual = match (own_key.is_null(), bar["key"].as_array()) {
                    (true, Some(key)) => key.iter().filter_map(Value::as_i64).collect(),
                    _ => signature(fifths),
                };
                let mut list = Vec::new();
                for voice in 0..4 {
                    let Some(mut events) = voices.remove(&(row, at, voice)) else {
                        continue;
                    };
                    events.sort_by_key(|e| e.slot);
                    let mut full = Vec::new();
                    let mut now = start;
                    // Vorzeichen gelten je Stimme und Stufe bis zum Taktende.
                    let mut valid: HashMap<i32, i8> = HashMap::new();
                    for mut event in events {
                        if !rests(start, now, event.slot, &mut full) {
                            missing.insert("Einzelne Pausen neben Teilungen");
                        }
                        now = event.slot + event.ticks as usize;
                        let bound = held.contains(&(row, voice, event.slot));
                        for tone in &mut event.tones {
                            let home = usual.get(tone.step.rem_euclid(7) as usize);
                            let home = home.copied().unwrap_or(0) as i8;
                            let sign = tone.sign.take().unwrap_or(0);
                            let old = valid.get(&tone.step).copied().unwrap_or(home);
                            if sign != old && !bound {
                                tone.sign = Some(sign);
                                valid.insert(tone.step, sign);
                            }
                        }
                        let group = tuplets.get(&(row, voice, event.slot)).copied();
                        event.tuplet = group.filter(|g| Some(g.0) != last).map(|g| g.1);
                        last = group.map(|g| g.0);
                        full.push(event);
                    }
                    if !rests(start, now, stop, &mut full) {
                        missing.insert("Einzelne Pausen neben Teilungen");
                    }
                    list.push(full);
                }
                let size = again.get(&(row, at)).copied();
                let copied = size.filter(|s| *s > 1 && list.is_empty());
                if let Some(from) = copied.and_then(|s| at.checked_sub(s)) {
                    // Mehrtaktige Wiederholungen stehen ausgeschrieben.
                    list = own[from].voices.clone();
                } else if list.is_empty() {
                    list.push(vec![cells::Event {
                        slot: start,
                        ticks: (stop - start) as u32,
                        ..Default::default()
                    }]);
                }
                let line = bar["line"].as_str().unwrap_or_default();
                let meter = || {
                    let part = |k: &str| number(&bar[k]) as u32;
                    let classic = bar["classic"] == true;
                    (part("numerator"), part("denominator"), classic)
                };
                own.push(cells::Bar {
                    number: number(&bar["number"]) as u32,
                    ticks: (stop - start) as u32,
                    voices: list,
                    key: (bar["signature"] == true && (at > 0 || fifths != 0))
                        .then(|| (fifths, bar["cancel"].as_i64().unwrap_or(0) as i8)),
                    meter: (bar["changed"] == true).then(meter),
                    open: bar["open"] == true,
                    volta: voltas.get(&at).copied(),
                    close: match line {
                        _ if bar["close"] == true => cells::Close::Repeat,
                        "double" => cells::Close::Double,
                        "end" => cells::Close::Final,
                        "" if at + 1 == bars.len() => cells::Close::Final,
                        _ => cells::Close::Plain,
                    },
                    again: size == Some(1),
                });
            }
            let name = match (hands, second) {
                (true, false) => format!("{name}, rechte Hand"),
                (true, true) => "linke Hand".to_owned(),
                _ => name.to_owned(),
            };
            lines.push(cells::Line {
                name,
                lead,
                upward,
                bars: own,
            });
        }
        let data = &self.session.document().metadata;
        let mut head = vec![cells::literary(&data.title)];
        head.push(cells::literary(&data.author));
        let first = marks
            .iter()
            .find(|m| m["kind"] == "tempo" && number(&m["slot"]) == 0);
        if let Some(own) = first {
            let text = own["text"].as_str().or_else(|| own["value"].as_str());
            head.push(tempo(text.unwrap_or_default()));
        }
        head.retain(|l| !l.is_empty());
        Ok(Book {
            revision: self.session.revision().get(),
            lines,
            bounds,
            head,
            missing,
        })
    }
    /// Schreibt die Datei und nennt, was in Braille fehlt.
    pub(super) fn brf(&mut self, wish: &Export) -> Result<Value> {
        if !(20..=80).contains(&wish.width) || !(6..=60).contains(&wish.height) {
            return Err("Eine Brailleseite hat 20 bis 80 Zellen und 6 bis 60 Zeilen.".into());
        }
        let paper = cells::Paper {
            width: wish.width,
            height: wish.height,
        };
        let book = self.book()?;
        let text = cells::brf(&book.head, &book.lines, paper);
        velin_format::replace_file(std::path::Path::new(&wish.path), text.as_bytes())?;
        Ok(json!({"missing":book.missing,"pages":text.matches('\u{c}').count()}))
    }
    /// Zellen der gewählten Takte, jede mit dem Einsatz, zu dem sie gehört.
    pub(super) fn dots(&mut self, wish: &Look) -> Result<Value> {
        let book = self.book()?;
        let line = book.lines.get(wish.staff);
        let line = line.ok_or("Diese Notenzeile gibt es nicht.")?;
        let count = line.bars.len();
        let place = |slot: usize| {
            let at = book.bounds.partition_point(|b| *b <= slot);
            at.saturating_sub(1).min(count - 1)
        };
        let first = place(wish.slot);
        let last = place(wish.end.unwrap_or(0).max(wish.slot + 1) - 1);
        // Eine Zeile zeigt höchstens so viele Takte, wie jemand überblickt.
        let last = last.min(first + 31);
        let text = cells::stretch(line, first..last + 1);
        let own: String = text.cells.iter().map(|c| cells::unicode(*c)).collect();
        let ascii: String = text.cells.iter().map(|c| cells::ascii(*c)).collect();
        Ok(json!({"cells":own,"ascii":ascii,"slots":text.slots,
            "from":book.bounds[first],"end":book.bounds[last + 1],"missing":book.missing,
            "upward":line.upward}))
    }
}
