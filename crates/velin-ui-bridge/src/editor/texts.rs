//! Akkordsymbole, Spielanweisungen, Ausdruckstexte und Probenmarken. Sie
//! hängen an einer musikalischen Zeit und bestehen auch ohne Note dort.
use super::*;
use std::collections::HashMap;
use velin_command::SetMarksCommand;
use velin_notation::ChordSymbol;

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Kind {
    Chord,
    /// Spielanweisung für ein Instrument.
    Text,
    /// Spielanweisung für alle, in jedem Auszug.
    Score,
    Expression,
    Mark,
    /// Stufe oder Funktion unter dem Instrument.
    Analysis,
    /// Generalbassziffern unter der gewählten Zeile.
    Figures,
}
#[derive(Deserialize)]
pub(super) struct Text {
    kind: Kind,
    staff: usize,
    slot: usize,
    /// Leer entfernt den Text. Eine Probenmarke ohne Text zählt selbst.
    text: String,
    #[serde(default)]
    remove: bool,
}

/// Versetzung vom Klingenden ins Geschriebene.
fn written(score: &Score, staff: usize, bar: usize) -> Transposition {
    let by = ensemble::concert(score, staff, bar).transposition();
    Transposition::new(-by.diatonic_steps(), -by.chromatic_semitones())
}

pub(super) fn set(session: &mut DocumentSession, wanted: &Text, shows_written: bool) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let missing = "Diese Notenzeile gibt es nicht.";
    let part = score.instrument_at(wanted.staff).ok_or(missing)?;
    if wanted.slot >= grid.end() {
        return Err("Hier endet das Stück.".into());
    }
    let mut text = wanted.text.trim().to_owned();
    // Freie Texte dürfen mehrere Zeilen haben.
    let free = matches!(wanted.kind, Kind::Text | Kind::Score | Kind::Expression);
    text = text.replace("\r\n", "\n").replace('\r', "\n");
    let odd = |c: char| c.is_control() && !(free && c == '\n');
    if text.chars().any(odd) || text.split('\n').any(|l| l.chars().count() > 120) {
        return Err("Ein Text hat höchstens 120 Zeichen in einer Zeile.".into());
    }
    if text.matches('\n').count() > 11 {
        return Err("Ein Text hat höchstens zwölf Zeilen.".into());
    }
    let own = MarkScope::Instrument {
        instrument_id: part.id(),
    };
    let (kind, scope) = match wanted.kind {
        Kind::Chord => (MarkKind::ChordSymbol, own),
        Kind::Text => (MarkKind::Text, own),
        Kind::Score => (MarkKind::Text, MarkScope::Default),
        Kind::Expression => (MarkKind::Expression, own),
        Kind::Mark => (MarkKind::RehearsalMark, MarkScope::Default),
        Kind::Analysis => (MarkKind::Analysis, own),
        Kind::Figures => {
            let line = score.staff_at(wanted.staff).ok_or(missing)?;
            let staff_id = line.id();
            (MarkKind::Figures, MarkScope::Staff { staff_id })
        }
    };
    if wanted.kind == Kind::Figures && !text.is_empty() {
        text = figures::tidy(&text)
            .ok_or("Ziffern von oben nach unten angeben, etwa 6 4, #6 oder 7_ für eine Linie.")?;
    }
    let slot = if wanted.kind == Kind::Mark {
        grid.bounds()[grid.locate(wanted.slot)?.0]
    } else {
        wanted.slot
    };
    if wanted.kind == Kind::Chord && !text.is_empty() {
        // Die Eingabe bleibt erhalten, außer sie muss klingend werden.
        let bar = grid.locate(wanted.slot)?.0;
        let by = ensemble::concert(score, wanted.staff, bar).transposition();
        let numbered = ChordSymbol::is_number(&text);
        if shows_written && by != Transposition::IDENTITY && !numbered {
            text = ChordSymbol::parse(&text).moved(by)?.text();
        }
    }
    let anchor = MarkAnchor::Position {
        time: grid.anchor(slot)?,
    };
    let mut list = score.marks.clone();
    let old = list
        .iter()
        .position(|m| m.kind == kind && m.scope == scope && m.anchor == anchor);
    let remove = wanted.remove || (text.is_empty() && wanted.kind != Kind::Mark);
    let typed = text.clone();
    let parameters = if text.is_empty() {
        MarkParameters::None
    } else {
        MarkParameters::Text(text)
    };
    // Ein anderer Akkord spielt nicht mit dem verborgenen Griff des alten.
    if let Some(symbol) = old.map(|o| list[o].clone())
        && (remove || !same_tones(&symbol.parameters, &parameters))
    {
        list.retain(|m| !grip::belongs(m, &symbol) || (m.visible && !remove));
    }
    let old = list
        .iter()
        .position(|m| m.kind == kind && m.scope == scope && m.anchor == anchor);
    match (old, remove) {
        (Some(old), true) => {
            list.remove(old);
        }
        (Some(old), false) => list[old].parameters = parameters,
        (None, true) => {}
        (None, false) => {
            let order = session.revision().get().checked_add(1);
            let mut mark = Mark::new(id()?, kind, anchor, order.ok_or("Revision zu groß")?)?;
            mark.scope = scope;
            mark.parameters = parameters;
            if kind == MarkKind::ChordSymbol && heard(score) {
                mark.playback = PlaybackMode::On;
            }
            list.push(mark);
        }
    }
    let changed = list != score.marks;
    let key = score.id();
    if changed {
        session.execute(Box::new(SetMarksCommand::new(key, list.clone())))?;
    }
    // Ein eigener Schritt: Einmal rückgängig stellt die geraden wieder her.
    let fine = rich::quotes(&typed);
    if changed && free && !remove && fine != typed {
        let own = |m: &&mut Mark| m.kind == kind && m.scope == scope && m.anchor == anchor;
        if let Some(mark) = list.iter_mut().find(own) {
            mark.parameters = MarkParameters::Text(fine);
            session.execute(Box::new(SetMarksCommand::new(key, list)))?;
        }
    }
    Ok(())
}

/// Ob zwei Akkordsymbole dieselben Töne meinen, etwa „Cm“ und „C-“.
fn same_tones(a: &MarkParameters, b: &MarkParameters) -> bool {
    let tones = |p: &MarkParameters| match p {
        MarkParameters::Text(text) => ChordSymbol::parse(text).classes(),
        _ => None,
    };
    a == b || tones(a).is_some_and(|own| Some(own) == tones(b))
}
/// Ob Akkordsymbole als Begleitung klingen.
pub(super) fn heard(score: &Score) -> bool {
    let on = |m: &Mark| m.kind == MarkKind::ChordSymbol && m.playback == PlaybackMode::On;
    score.marks.iter().any(on)
}
/// Schaltet die Begleitung aus allen Akkordsymbolen.
pub(super) fn listen(session: &mut DocumentSession, on: bool) -> Result<()> {
    let score = &session.document().scores[0];
    let mut list = score.marks.clone();
    let chords = list.iter_mut().filter(|m| m.kind == MarkKind::ChordSymbol);
    let mut any = false;
    for mark in chords {
        any = true;
        mark.playback = if on {
            PlaybackMode::On
        } else {
            PlaybackMode::Auto
        };
    }
    if !any {
        return Err("Das Stück enthält noch keine Akkordsymbole.".into());
    }
    if list != score.marks {
        session.execute(Box::new(SetMarksCommand::new(score.id(), list)))?;
    }
    Ok(())
}
/// Versetzt die Akkordsymbole eines Taktbereichs, etwa beim Tonartwechsel.
pub(super) fn moved(
    score: &Score,
    bars: std::ops::RangeInclusive<usize>,
    lines: &std::ops::RangeInclusive<usize>,
    by: Transposition,
) -> Result<Option<SetMarksCommand>> {
    let grid = TickGrid::new(score)?;
    let parts: Vec<_> = lines
        .clone()
        .filter_map(|s| Some(score.instrument_at(s)?.id()))
        .collect();
    let range = grid.bounds()[*bars.start()]..grid.bounds()[*bars.end() + 1];
    let moved = grip::carried(score, &grid, &parts, range, by)?;
    Ok(moved.map(|(list, _)| SetMarksCommand::new(score.id(), list)))
}
/// Schreibt die Akkorde eines Instruments ab `slot` als Noten in eine Stimme.
pub(super) fn realize(session: &mut DocumentSession, lane: Lane, slot: usize) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let part = score.instrument_at(lane.staff);
    let part = part.ok_or("Diese Notenzeile gibt es nicht.")?.id();
    let mut chords = Vec::new();
    for mark in &score.marks {
        let own = mark.kind == MarkKind::ChordSymbol
            && mark.scope
                == MarkScope::Instrument {
                    instrument_id: part,
                };
        if let (true, MarkAnchor::Position { time }, MarkParameters::Text(text)) =
            (own, mark.anchor, &mark.parameters)
        {
            let at = grid.position(time)?;
            let key = key::fifths(score, lane.staff, grid.locate(at)?.0)?;
            chords.push((at, ChordSymbol::in_key(text, key)));
        }
    }
    chords.sort_by_key(|c| c.0);
    let mut spans = Vec::new();
    for (i, (start, chord)) in chords.iter().enumerate() {
        let end = chords.get(i + 1).map_or(grid.end(), |c| c.0);
        let pitches = chord.pitches()?;
        if *start >= slot && !pitches.is_empty() {
            spans.push((*start, end, pitches));
        }
    }
    if spans.is_empty() {
        return Err("Ab hier stehen keine lesbaren Akkordsymbole.".into());
    }
    notes::write_spans(session, lane, &spans)
}

/// Spielweise, die ein Text ansagt, und ob sie gerade wirkt.
fn sounding(own: &mut Value, mark: &Mark, text: &str) {
    let Some(found) = velin_playback::color::technique(text) else {
        return;
    };
    let plucked = found
        .plucked
        .map(|on| if on { "gezupft" } else { "gestrichen" });
    let muted = found
        .muted
        .map(|on| if on { "mit Dämpfer" } else { "ohne Dämpfer" });
    let words: Vec<_> = plucked.into_iter().chain(muted).collect();
    own["technique"] = words.join(", ").into();
    own["silent"] = (mark.playback == PlaybackMode::Off).into();
}

/// Zeichen für Satz und Fenster. `top` liefert die erste Zeile eines
/// Instruments, `written` die geschriebene Ansicht.
pub(super) struct Reader<'a> {
    pub(super) score: &'a Score,
    pub(super) written: bool,
    letters: HashMap<ObjectId, String>,
}
impl<'a> Reader<'a> {
    pub(super) fn new(score: &'a Score, written: bool) -> Result<Self> {
        let grid = TickGrid::new(score)?;
        // Marken ohne eigenen Text zählen nach ihrer Lage: A, B, C.
        let mut marks = Vec::new();
        for mark in &score.marks {
            if let (MarkKind::RehearsalMark, MarkParameters::None, MarkAnchor::Position { time }) =
                (mark.kind, &mark.parameters, mark.anchor)
            {
                marks.push((grid.position(time)?, mark.id()));
            }
        }
        marks.sort_unstable();
        let letter = |i: usize| {
            let last = char::from(b'A' + (i % 26) as u8);
            match i / 26 {
                0 => last.to_string(),
                more => format!("{}{last}", char::from(b'A' + ((more - 1) % 26) as u8)),
            }
        };
        Ok(Self {
            score,
            written,
            letters: marks
                .into_iter()
                .enumerate()
                .map(|(i, m)| (m.1, letter(i)))
                .collect(),
        })
    }
    /// Beschreibung ohne Lage oder `None`, wenn es kein Text ist.
    pub(super) fn describe(&self, mark: &Mark, staff: usize) -> Result<Option<Value>> {
        let name = |t: Option<velin_notation::Tone>| t.map(velin_notation::Tone::name);
        let all = mark.scope == MarkScope::Default;
        Ok(Some(match (mark.kind, &mark.parameters) {
            (MarkKind::ChordSymbol, MarkParameters::Text(text)) if ChordSymbol::is_number(text) => {
                // Die Zahl steht im Bild, ihr Akkord folgt der Tonart.
                let key = match mark.anchor {
                    MarkAnchor::Position { time } => {
                        let grid = TickGrid::new(self.score)?;
                        key::fifths(self.score, staff, grid.locate(grid.position(time)?)?.0)?
                    }
                    _ => 0,
                };
                let chord = ChordSymbol::in_key(text, key);
                let shown = ChordSymbol::number_parts(text);
                json!({"kind":"chord","value":text,"heard":mark.playback == PlaybackMode::On,"unknown":chord.unknown,
                    "quality":chords::quality(shown[1].as_deref().unwrap_or("")),"shown":text,"parts":shown,"means":chord.text(),"hold":grip::of_mark(self.score, mark)})
            }
            (MarkKind::Analysis, MarkParameters::Text(text)) => {
                let part = self.score.instrument_at(staff).ok_or("Instrument fehlt")?;
                json!({"kind":"analysis","value":text,"foot":staff + part.staves.len() - 1})
            }
            (MarkKind::Figures, MarkParameters::Text(text)) => {
                json!({"kind":"figures","value":text})
            }
            (MarkKind::HarpPedal, MarkParameters::Text(text)) => {
                json!({"kind":"harp","value":text})
            }
            (MarkKind::Fretboard, MarkParameters::Text(text)) => grip::parts(text),
            (MarkKind::ChordSymbol, MarkParameters::Text(text)) => {
                let mut chord = ChordSymbol::parse(text);
                if self.written {
                    let bar = match mark.anchor {
                        MarkAnchor::Position { time } => time.measure_id(),
                        _ => None,
                    };
                    let bar = bar.and_then(|b| self.score.measure_index(b));
                    chord = chord.moved(written(self.score, staff, bar.unwrap_or(0)))?;
                }
                json!({"kind":"chord","value":chord.text(),"heard":mark.playback == PlaybackMode::On,"unknown":chord.unknown,
                    "quality":chords::quality(&chord.suffix),"shown":chords::spoken(&chord),"parts":[name(chord.root),chord.suffix,name(chord.bass)],"hold":grip::of_mark(self.score, mark)})
            }
            (MarkKind::Text, MarkParameters::Text(text)) => {
                let mut own =
                    json!({"kind":if all { "score" } else { "text" },"value":text,"all":all});
                if !all {
                    sounding(&mut own, mark, text);
                }
                own
            }
            (MarkKind::Expression, MarkParameters::Text(text)) => {
                let mut own = json!({"kind":"expression","value":text});
                sounding(&mut own, mark, text);
                own
            }
            (MarkKind::RehearsalMark, MarkParameters::Text(text)) => {
                json!({"kind":"mark","value":text,"all":true})
            }
            (MarkKind::RehearsalMark, _) => {
                json!({"kind":"mark","value":self.letters.get(&mark.id()),"auto":true,"all":true})
            }
            _ => return Ok(None),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;
    const Q: usize = TickGrid::WHOLE / 4;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn put(e: &mut Editor, kind: &str, staff: usize, slot: usize, text: &str) -> Value {
        ok(
            e,
            json!({"op":"text","kind":kind,"staff":staff,"slot":slot,"text":text}),
        )
    }
    fn values(state: &Value, kind: &str) -> Vec<String> {
        let marks = state["marks"].as_array().unwrap().iter();
        let mut own: Vec<_> = marks.filter(|m| m["kind"] == kind).collect();
        own.sort_by_key(|m| m["slot"].as_u64());
        own.iter()
            .map(|m| m["value"].as_str().unwrap().to_owned())
            .collect()
    }
    fn create(ensemble: &[&str]) -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":8,"meter":"4/4","title":"Text","ensemble":ensemble}),
        );
        e
    }
    fn part(e: &mut Editor, index: Option<usize>) -> Value {
        ok(
            e,
            json!({"op":"lens","part":index,"written":index.is_some()}),
        )
    }

    /// MS-212, MS-213 und MS-228 in Partitur und Auszügen.
    #[test]
    fn texts_reach_the_right_parts() {
        let mut e = create(&["flute", "oboe", "piano"]);
        put(&mut e, "text", 1, 0, "solo");
        put(&mut e, "score", 2, 0, "Ruhig fließend");
        put(&mut e, "mark", 0, 0, "");
        let state = put(&mut e, "mark", 0, (5 * 192 + 60) * U, "");
        assert_eq!(values(&state, "mark"), ["A", "B"]);
        let state = put(&mut e, "mark", 0, 2 * 192 * U, "");
        assert_eq!(values(&state, "mark"), ["A", "B", "C"]);
        for index in 0..3 {
            let state = part(&mut e, Some(index));
            assert_eq!(values(&state, "score"), ["Ruhig fließend"]);
            assert_eq!(values(&state, "mark"), ["A", "B", "C"]);
            assert_eq!(values(&state, "text").len(), usize::from(index == 1));
        }
        let state = part(&mut e, None);
        assert_eq!(state["marks"].as_array().unwrap().len(), 5);
        let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        let again = ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!(again["marks"], state["marks"]);
        let gone = ok(
            &mut e,
            json!({"op":"text","kind":"mark","staff":0,"slot":0,"text":"","remove":true}),
        );
        assert_eq!(values(&gone, "mark"), ["A", "B"]);
    }
    /// MS-214: dolce und p auf einer Grundlinie, getrennt änderbar.
    #[test]
    fn expression_shares_the_line_of_dynamics() {
        let mut e = create(&["violin"]);
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":0,"pitch":-4,"length":-2}),
        );
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":0,"text":"p"}),
        );
        let state = put(&mut e, "expression", 0, 0, "dolce");
        let find = |state: &Value, kind: &str| {
            let marks = state["marks"].as_array().unwrap().iter();
            marks.clone().find(|m| m["kind"] == kind).unwrap().clone()
        };
        let (p, dolce) = (find(&state, "dynamic"), find(&state, "expression"));
        assert_eq!(p["y"], dolce["y"]);
        // Der Ausdruck steht rechts neben der Dynamik am ersten Einsatz.
        let first = state["bars"][0]["origin"].as_f64().unwrap();
        assert!(dolce["x"].as_f64().unwrap() > first + velin_layout::SPACE);
        let state = put(&mut e, "expression", 0, 0, "cantabile");
        assert_eq!(find(&state, "dynamic")["value"], "p");
        assert_eq!(find(&state, "expression")["value"], "cantabile");
    }
    /// MS-223 und N09: Lage, Dauer und Ende der Begleitung.
    #[test]
    fn chords_sound_only_when_wanted_and_stop() {
        let mut e = create(&["flute", "piano"]);
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":0,"pitch":7,"length":0}),
        );
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":192 * U,"pitch":7,"length":0}),
        );
        put(&mut e, "chord", 0, 0, "C/E");
        let state = put(&mut e, "chord", 0, 6 * Q, "n.c.");
        assert_eq!(values(&state, "chord"), ["C/E", "N.C."]);
        let heard = |e: &Editor| -> Vec<_> {
            let score = &e.session.document().scores[0];
            let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
            let low = line.notes.iter().filter(|n| n.midi < 60);
            low.map(|n| (n.midi, n.start, n.end)).collect()
        };
        assert!(heard(&e).is_empty());
        ok(&mut e, json!({"op":"listen","on":true}));
        let end = 6 * 24000;
        assert_eq!(
            heard(&e),
            [(40, 0, end), (48, 0, end), (52, 0, end), (55, 0, end)]
        );
        // Ausgeschrieben stehen dieselben Töne in der freien linken Hand.
        put(&mut e, "chord", 1, 0, "Fm7");
        put(&mut e, "chord", 1, 192 * U, "B");
        let state = ok(&mut e, json!({"op":"realize","staff":2,"slot":0}));
        let low: Vec<_> = state["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["staff"] == 2)
            .map(|e| (e["slot"].clone(), e["pitches"].clone()))
            .collect();
        assert_eq!(low.len(), 8);
        assert_eq!(low[0], (json!(0), json!([-4, -2, 0, 2])));
        assert_eq!(low[1], (json!(192 * U), json!([-1, 1, 3])));
    }
    /// Symbole folgen dem Tonartwechsel und der geschriebenen Ansicht.
    #[test]
    fn chords_follow_key_and_transposition() {
        let mut e = create(&["bb-clarinet", "piano"]);
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":0,"pitch":0,"length":-2}),
        );
        put(&mut e, "chord", 0, 0, "Bbmaj7/D");
        let state = part(&mut e, Some(0));
        assert_eq!(values(&state, "chord"), ["Cmaj7/E"]);
        let state = put(&mut e, "chord", 0, 192 * U, "Dm");
        assert_eq!(values(&state, "chord"), ["Cmaj7/E", "Dm"]);
        let state = part(&mut e, None);
        assert_eq!(values(&state, "chord"), ["B♭maj7/D", "Cm"]);
        let state = ok(
            &mut e,
            json!({"op":"key","first":0,"last":0,"text":"d-dur","notes":"up"}),
        );
        assert_eq!(values(&state, "chord"), ["Cmaj7/E", "Cm"]);
        let state = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(values(&state, "chord"), ["B♭maj7/D", "Cm"]);
    }
}
