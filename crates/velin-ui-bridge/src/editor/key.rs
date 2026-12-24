//! Tonarten der Klavieransicht. Vorschau und Übernahme teilen sich den Plan.
use super::*;
use velin_command::{
    CommandGroup, DeleteMeasureCommand, EditCommand, SetKeyCommand, TransposeCommand,
    TransposeOperation,
};
use velin_layout::{Bar, Signature};
use velin_notation::{
    KeyAlterations, german_key_name, key_alterations, key_at, key_fifths, key_interval,
    parse_german_key, transpose_key,
};

#[derive(Deserialize)]
pub(super) struct Params {
    first: usize,
    last: usize,
    text: String,
    /// `keep` erhält den Klang, `up`, `down` und `near` nehmen die Noten mit.
    #[serde(default)]
    notes: String,
    /// Nur diese Zeile oder die Zeilen bis `to`, sonst alle.
    staff: Option<usize>,
    to: Option<usize>,
    #[serde(default)]
    pub(super) preview: bool,
}

pub(super) fn major() -> KeySignature {
    KeySignature::Key {
        tonic: PitchStep::C,
        tonic_alteration: Rational64::ZERO,
        mode: KeyMode::Major,
    }
}

pub(super) fn parse(text: &str) -> Result<KeySignature> {
    let signature = parse_german_key(text)
        .ok_or("Beispiele: D-Dur, fis-Moll, D dorisch, atonal oder eigene Zeichen wie fis b.")?;
    supported(&signature)?;
    Ok(signature)
}

fn supported(signature: &KeySignature) -> Result<i8> {
    if let KeySignature::Custom { alterations } = signature {
        let signs = alterations.iter().map(|a| a.alteration);
        if signs
            .clone()
            .any(|a| a.denominator() != 1 || a.numerator().abs() > 2)
        {
            return Err("Die Ansicht zeigt nur einfache und doppelte Vorzeichen.".into());
        }
        // Jedes Kreuz zählt eine Quinte aufwärts, jedes Be eine abwärts.
        let sum: i64 = signs.map(|a| a.numerator()).sum();
        return Ok(sum.clamp(-7, 7) as i8);
    }
    key_fifths(signature)
        .filter(|fifths| (-7..=7).contains(fifths))
        .and_then(|fifths| i8::try_from(fifths).ok())
        .ok_or_else(|| {
            let name = german_key_name(signature);
            format!("{name} bräuchte doppelte Vorzeichen in der Vorzeichnung.").into()
        })
}

/// Klingende Tonart einer Zeile am Beginn eines Takts.
fn at_bar(score: &Score, staff: usize, bar: usize) -> KeySignature {
    let staff = score.staff_at(staff);
    let own = staff.and_then(|s| key_at(score, s, bar, Rational64::ZERO));
    own.cloned().unwrap_or_else(major)
}

/// Vorzeichen der klingenden Tonart, B-Tonarten negativ.
pub(super) fn fifths(score: &Score, staff: usize, bar: usize) -> Result<i8> {
    supported(&at_bar(score, staff, bar))
}

/// Ob die Zeile hier bewusst ohne Tonart steht.
pub(super) fn open(score: &Score, staff: usize, bar: usize) -> bool {
    let own = at_bar(score, staff, bar);
    matches!(own, KeySignature::Free | KeySignature::Atonal)
}
pub(super) fn name(score: &Score, staff: usize, bar: usize) -> String {
    german_key_name(&at_bar(score, staff, bar))
}

pub(super) fn alterations(score: &Score, staff: usize, bar: usize) -> KeyAlterations {
    key_alterations(&at_bar(score, staff, bar)).unwrap_or_default()
}

/// Versetzt eigene Vorzeichen samt der Stufen ohne Vorzeichen. Kreuze und Be
/// folgen danach dem Quintenzirkel.
pub(super) fn moved(signature: &KeySignature, by: Transposition) -> Result<Vec<(i8, i8)>> {
    let values = key_alterations(signature).unwrap_or_default().values();
    let mut signs = [0_i8; 7];
    for (step, alter) in STEPS.into_iter().zip(values) {
        let tone = WrittenPitch::new(step, 4, Rational64::new(alter.into(), 1)?);
        let tone = velin_notation::transpose_by_interval(tone, by)?;
        signs[tone.step() as usize] = i8::try_from(tone.alteration().numerator())?;
    }
    if signs.iter().any(|a| a.abs() > 2) {
        return Err("Diese Vorzeichnung bräuchte dreifache Vorzeichen.".into());
    }
    let sharps = [3, 0, 4, 1, 5, 2, 6].map(|s| (s, signs[s as usize]));
    let flats = sharps.iter().rev().filter(|s| s.1 < 0);
    let all = sharps.iter().filter(|s| s.1 > 0).chain(flats);
    Ok(all.copied().collect())
}
const STEPS: [PitchStep; 7] = [
    PitchStep::C,
    PitchStep::D,
    PitchStep::E,
    PitchStep::F,
    PitchStep::G,
    PitchStep::A,
    PitchStep::B,
];
/// Eigene Vorzeichnung aus Stufen über C.
pub(super) fn custom(signs: &[(i8, i8)]) -> KeySignature {
    let signs = signs
        .iter()
        .filter_map(|s| Some((*STEPS.get(usize::try_from(s.0).ok()?)?, s.1)));
    velin_notation::custom_key(&signs.collect::<Vec<_>>())
}
/// Klingende Vorzeichnung einer Zeile für das Satzbild.
fn sounding(signature: &KeySignature) -> Result<Signature> {
    let fifths = supported(signature)?;
    let KeySignature::Custom { alterations } = signature else {
        return Ok(Signature::usual(fifths));
    };
    let mut list: Vec<_> = alterations.iter().collect();
    list.sort_by_key(|a| a.order);
    let free = list
        .iter()
        .map(|a| (a.step as i8, a.alteration.numerator() as i8));
    Ok(Signature {
        fifths: 0,
        free: free.collect(),
    })
}
/// Vorzeichnung in der geschriebenen Ansicht und der Schritt, um den sie
/// enharmonisch ausweicht. Ohne Tonart steht auch transponiert kein Zeichen.
pub(super) fn written(score: &Score, staff: usize, bar: usize) -> Result<(Signature, i16)> {
    let own = at_bar(score, staff, bar);
    match &own {
        KeySignature::Free | KeySignature::Atonal => Ok((Signature::default(), 0)),
        KeySignature::Custom { .. } => {
            let by = ensemble::concert(score, staff, bar).transposition();
            if by.diatonic_steps() % 7 == 0 && by.chromatic_semitones() % 12 == 0 {
                return Ok((sounding(&own)?, 0));
            }
            let by = Transposition::new(-by.diatonic_steps(), -by.chromatic_semitones());
            let free = moved(&own, by)?;
            Ok((Signature { fifths: 0, free }, 0))
        }
        KeySignature::Key { .. } => {
            let (fifths, step) = lens::written_key(score, staff, bar, supported(&own)?);
            Ok((Signature::usual(fifths), step))
        }
    }
}

/// Überträgt die Vorzeichnungen der gezeigten Zeilen ins Satzbild und liefert
/// je Takt die Namen je Zeile.
pub(super) fn apply_to_bars(
    score: &Score,
    shown: &[usize],
    as_written: bool,
    bars: &mut [Bar],
) -> Result<Vec<Vec<String>>> {
    let msg = "Diese Vorschau zeigt nur Tonarten, die am Taktanfang beginnen.";
    let mut changes = score.staves().flat_map(|s| &s.key_track);
    if changes.any(|change| {
        let id = change.anchor.measure_id();
        id.is_none_or(|id| change.anchor != TimeAnchor::measure_start(id))
    }) {
        return Err(msg.into());
    }
    let drums = |s: usize| score.instrument_at(s).is_some_and(|i| i.kit.is_some());
    let mut own = Vec::with_capacity(bars.len());
    let mut names = Vec::with_capacity(bars.len());
    for (index, bar) in bars.iter_mut().enumerate() {
        let first = at_bar(score, shown.first().copied().unwrap_or(0), index);
        bar.fifths = supported(&first)?;
        bar.key = key_alterations(&first).unwrap_or_default().values();
        let lines = shown.iter().map(|&s| match (drums(s), as_written) {
            (true, _) => Ok(Signature::default()),
            (_, true) => Ok(written(score, s, index)?.0),
            _ => sounding(&at_bar(score, s, index)),
        });
        own.push(lines.collect::<Result<Vec<_>>>()?);
        let all = shown
            .iter()
            .map(|&s| german_key_name(&at_bar(score, s, index)));
        names.push(all.collect::<Vec<_>>());
    }
    // Gleiche übliche Vorzeichnungen stehen einmal für alle Zeilen.
    let same = |(lines, bar): (&Vec<Signature>, &Bar)| {
        let usual = Signature::usual(bar.fifths);
        lines.iter().all(|s| *s == usual)
    };
    if as_written || !own.iter().zip(&*bars).all(same) {
        for (bar, lines) in bars.iter_mut().zip(own) {
            let lines = lines.into_iter().map(|now| velin_layout::Own {
                now,
                ..Default::default()
            });
            bar.staves = lines.collect();
        }
    }
    Ok(names)
}

/// Entfernt einen Takt. Die Tonart rechts der Naht bleibt erhalten.
pub(super) fn remove_bar(document: &Document, bar: usize) -> Result<Box<dyn EditCommand>> {
    let score = &document.scores[0];
    let target = score.measures.get(bar).ok_or("Der Takt fehlt.")?;
    let delete = DeleteMeasureCommand::new(score.id(), target.id());
    let mut steps: Vec<Box<dyn EditCommand>> =
        super::switch::without(document, bar)?.into_iter().collect();
    steps.extend(super::form::without(score, bar)?);
    steps.extend(super::clefs::without(score, bar)?);
    let mut changes = score.staves().flat_map(|s| &s.key_track);
    let starts_here = changes.any(|c| c.anchor.measure_id() == Some(target.id()));
    if (!starts_here || bar == 0) && steps.is_empty() {
        return Ok(Box::new(delete));
    }
    // Der Bereich endet hinter dem Takt, dort wird die Tonart neu gesetzt.
    if starts_here && bar > 0 {
        let lines = 0..score.staves().count();
        let before: Vec<_> = lines
            .map(|s| Some(vec![at_bar(score, s, bar - 1)]))
            .collect();
        let keys = SetKeyCommand::plan_lines(score, bar, &before)?;
        steps.push(Box::new(keys));
    }
    let metadata = delete.metadata();
    steps.push(Box::new(delete));
    Ok(Box::new(CommandGroup::new(metadata, steps)?))
}

pub(super) fn change(session: &mut DocumentSession, params: &Params) -> Result<Value> {
    let score = &session.document().scores[0];
    let (first, last) = (params.first, params.last);
    if first > last || last >= score.measures.len() {
        return Err("Ungültiger Taktbereich".into());
    }
    let target = parse(&params.text)?;
    let count = score.staves().count();
    let lines = match params.staff {
        Some(staff) => staff..=params.to.unwrap_or(staff),
        None => 0..=count - 1,
    };
    if lines.is_empty() || *lines.end() >= count {
        return Err("Diese Notenzeile gibt es nicht.".into());
    }
    let old = at_bar(score, *lines.start(), first);
    let mut wanted: Vec<_> = (0..count)
        .map(|s| {
            lines
                .contains(&s)
                .then(|| vec![target.clone(); last - first + 1])
        })
        .collect();
    let mut commands: Vec<Box<dyn EditCommand>> = Vec::new();
    let mut heads = 0;
    if params.notes != "keep" {
        let up = key_interval(&old, &target)
            .ok_or("Zum Mitnehmen der Noten brauchen beide Tonarten einen Grundton.")?;
        let down = Transposition::new(up.diatonic_steps() - 7, up.chromatic_semitones() - 12);
        let unison = up == Transposition::IDENTITY;
        let interval = match params.notes.as_str() {
            _ if unison => up,
            "up" => up,
            "down" => down,
            "near" if up.chromatic_semitones() <= 6 => up,
            "near" => down,
            _ => return Err("Unbekannte Notenbehandlung".into()),
        };
        // Spätere Wechsel im Bereich wandern um dasselbe Intervall mit.
        let each = wanted.iter_mut().enumerate();
        let each =
            each.flat_map(|(s, own)| own.iter_mut().flatten().enumerate().map(move |o| (s, o)));
        for (staff, (offset, signature)) in each {
            let before = at_bar(score, staff, first + offset);
            if before != old {
                *signature = transpose_key(&before, interval)
                    .filter(|key| supported(key).is_ok())
                    .ok_or_else(|| {
                        format!(
                            "{} in Takt {} hätte danach zu viele Vorzeichen.",
                            german_key_name(&before),
                            first + offset + 1
                        )
                    })?;
            }
        }
        let events: Vec<_> = score
            .staves()
            .enumerate()
            .filter(|(s, _)| lines.contains(s))
            .flat_map(|(_, staff)| &staff.measures[first..=last])
            .flat_map(|measure| measure.voices.voices.iter().flatten())
            .filter(|event| matches!(event.kind, EventKind::Chord { .. }))
            .map(Event::id)
            .collect();
        if !unison && !events.is_empty() {
            let operation = TransposeOperation::Interval {
                interval,
                respell: None,
            };
            let plan = TransposeCommand::plan(score, &events, operation)
                .and_then(|plan| {
                    super::transpose::check_view(&plan, operation, score).map(|()| plan)
                })
                .map_err(|issue| {
                    let bar = issue
                        .measure
                        .map_or(String::new(), |m| format!("Takt {}: ", m + 1));
                    format!("{bar}{} {}", issue.cause, issue.remedy)
                })?;
            heads = plan.changes().len();
            commands.push(Box::new(plan));
        }
        if let Some(chords) = super::texts::moved(score, first..=last, &lines, interval)? {
            commands.push(Box::new(chords));
        }
    }
    let keys = SetKeyCommand::plan_lines(score, first, &wanted)?;
    let changed = keys.changes(score);
    let reply = json!({"name":german_key_name(&target),"from":german_key_name(&old),
        "fifths":supported(&target)?,"own":matches!(target, KeySignature::Custom { .. }),"heads":heads,"changed":changed || heads > 0});
    if !params.preview && (changed || !commands.is_empty()) {
        let metadata = keys.metadata();
        commands.insert(0, Box::new(keys));
        session.execute(Box::new(CommandGroup::new(metadata, commands)?))?;
    }
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = TickGrid::EIGHTH;

    fn ask(editor: &mut Editor, request: Value) -> Value {
        editor.request(request.to_string().as_bytes())
    }
    fn ok(editor: &mut Editor, request: Value) -> Value {
        let reply = ask(editor, request);
        assert!(reply["error"].is_null(), "{reply}");
        reply
    }
    fn set(editor: &mut Editor, first: usize, last: usize, text: &str, notes: &str) -> Value {
        ok(
            editor,
            json!({"op":"key","first":first,"last":last,"text":text,"notes":notes}),
        )
    }
    fn note(editor: &mut Editor, slot: usize, pitch: i8) -> Value {
        ok(
            editor,
            json!({"op":"insert","staff":0,"slot":slot,"pitch":pitch,"length":-2}),
        )
    }
    fn midi(editor: &Editor) -> Vec<u8> {
        let score = &editor.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        line.notes.iter().map(|note| note.midi).collect()
    }
    fn glyphs(view: &Value, bar: usize, glyph: char) -> usize {
        let glyphs = view["plans"][bar]["glyphs"].as_array().unwrap();
        glyphs.iter().filter(|g| g[0] == glyph.to_string()).count()
    }
    fn keys(view: &Value) -> Vec<&str> {
        let bars = view["bars"].as_array().unwrap();
        bars.iter()
            .map(|bar| bar["key_name"].as_str().unwrap())
            .collect()
    }

    #[test]
    fn input_and_accidentals_follow_the_key() {
        let mut e = Editor::new().unwrap();
        set(&mut e, 0, 15, "D-Dur", "keep");
        note(&mut e, 0, 3); // F wird zu Fis
        let view = note(&mut e, 2 * E, 1); // D bleibt
        assert_eq!(midi(&e), [66, 62]);
        for sign in ['\u{e260}', '\u{e261}', '\u{e262}'] {
            assert_eq!(glyphs(&view, 0, sign), 0);
        }
        // Eine Stufe höher bleibt in der Tonart, eine Abweichung wird gezeigt.
        ok(
            &mut e,
            json!({"op":"move","staff":0,"slot":2 * E,"pitch":1,"delta":2}),
        );
        assert_eq!(midi(&e), [66, 66]);
        let view = ok(
            &mut e,
            json!({"op":"move","staff":0,"slot":2 * E,"pitch":3,"delta":0,"alter":0}),
        );
        assert_eq!(glyphs(&view, 0, '\u{e261}'), 1);
    }

    #[test]
    fn a_new_signature_keeps_the_sound_and_ends_after_its_range() {
        let mut e = Editor::new().unwrap();
        for slot in [0, 8, 24].map(|slot| slot * E) {
            note(&mut e, slot, 3);
        }
        let before = midi(&e);
        let view = set(&mut e, 1, 2, "D-Dur", "keep");
        assert_eq!(midi(&e), before);
        assert_eq!(
            keys(&view)[..5],
            ["C-Dur", "D-Dur", "D-Dur", "C-Dur", "C-Dur"]
        );
        assert_eq!(glyphs(&view, 0, '\u{e261}'), 0);
        assert_eq!(glyphs(&view, 1, '\u{e261}'), 1);
        assert_eq!(glyphs(&view, 3, '\u{e261}'), 0);
        // D-Dur durch F-Dur ersetzen (MS-116).
        let view = set(&mut e, 1, 2, "F-Dur", "keep");
        assert_eq!(view["bars"][1]["fifths"], -1);
        assert_eq!(view["bars"][1]["cancel"], 0);
        set(&mut e, 0, 0, "D-Dur", "keep");
        let view = ok(&mut e, json!({"op":"state"}));
        assert_eq!(view["bars"][1]["cancel"], 2);
        for _ in 0..3 {
            ok(&mut e, json!({"op":"undo"}));
        }
        assert!(
            e.session.document().scores[0].instruments[0].staves[0]
                .key_track
                .is_empty()
        );
    }

    #[test]
    fn a_passage_moves_to_the_target_key_with_its_signature() {
        let mut e = Editor::new().unwrap();
        for (slot, pitch) in [(0, 0), (2 * E, 2), (4 * E, 4)] {
            note(&mut e, slot, pitch);
        }
        assert_eq!(midi(&e), [60, 64, 67]);
        let preview = ok(
            &mut e,
            json!({"op":"key","first":0,"last":15,"text":"es-dur","notes":"near","preview":true}),
        );
        assert_eq!(
            (&preview["heads"], &preview["from"]),
            (&json!(3), &json!("C-Dur"))
        );
        assert_eq!(midi(&e), [60, 64, 67]);
        let view = set(&mut e, 0, 15, "es-dur", "near");
        assert_eq!(midi(&e), [63, 67, 70]);
        assert_eq!(view["events"][2]["alterations"], json!([-1]));
        assert_eq!(glyphs(&view, 0, '\u{e260}'), 0);
        assert_eq!(
            set(&mut e, 0, 15, "c-dur", "down")["events"][0]["pitches"],
            json!([0])
        );
        assert_eq!(midi(&e), [60, 64, 67]);
        ok(&mut e, json!({"op":"undo"}));
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(midi(&e), [60, 64, 67]);
    }

    /// MS-120: C-Dur mit C4, E4, G4 wird D-Dur mit D4, Fis4, A4.
    #[test]
    fn a_c_major_chord_becomes_d_major_with_its_signature() {
        let mut e = Editor::new().unwrap();
        for pitch in [0, 2, 4] {
            note(&mut e, 0, pitch);
        }
        let view = set(&mut e, 0, 15, "D-Dur", "up");
        assert_eq!(midi(&e), [62, 66, 69]);
        assert_eq!(view["events"][0]["pitches"], json!([1, 3, 5]));
        assert_eq!(view["events"][0]["alterations"], json!([0, 1, 0]));
        assert_eq!(
            (&view["bars"][0]["fifths"], keys(&view)[0]),
            (&json!(2), "D-Dur")
        );
        assert_eq!(glyphs(&view, 0, '\u{e262}'), 0);
        // Ein Schritt nimmt Töne und Vorzeichnung gemeinsam zurück.
        let view = ok(&mut e, json!({"op":"undo"}));
        assert_eq!((midi(&e), keys(&view)[0]), (vec![60, 64, 67], "C-Dur"));
    }

    #[test]
    fn steps_and_spelling_use_the_key_of_each_bar() {
        let mut e = Editor::new().unwrap();
        let view = ok(
            &mut e,
            json!({"op":"create","count":4,"meter":"4/4","title":"Test","key":"As-Dur"}),
        );
        assert_eq!((keys(&view)[3], &view["dirty"]), ("As-Dur", &json!(false)));
        set(&mut e, 1, 3, "E-Dur", "keep");
        for (slot, pitch) in [(0, 0), (8 * E, 1)] {
            note(&mut e, slot, pitch);
        }
        assert_eq!(midi(&e), [60, 63]);
        let mut request = json!({"op":"transpose","staff":0,"slot":0,"last":8 * E,"number":2,
            "diatonic":true,"preview":true});
        let mut step = |e: &mut Editor, last: Value| {
            for (key, value) in last.as_object().unwrap() {
                request[key] = value.clone();
            }
            request["preview"] = true.into();
            let token = ok(e, request.clone())["token"].clone();
            request["preview"] = false.into();
            request["token"] = token;
            ok(e, request.clone())
        };
        // C4 wird in As-Dur zu Des4, Dis4 in E-Dur zu E4.
        step(&mut e, json!({}));
        assert_eq!(midi(&e), [61, 64]);
        ok(&mut e, json!({"op":"undo"}));
        // Frei gewählt folgt die Schreibweise der Vorzeichnung am Ort.
        let view = step(
            &mut e,
            json!({"diatonic":false,"quality":"minor","spelling":"simple"}),
        );
        assert_eq!(midi(&e), [61, 64]);
        assert_eq!(view["events"][0]["alterations"], json!([-1]));
        assert_eq!(view["events"][0]["pitches"], json!([1]));
    }

    #[test]
    fn removing_the_bar_of_a_change_keeps_the_key_to_its_right() {
        let mut e = Editor::new().unwrap();
        set(&mut e, 2, 15, "As-Dur", "keep");
        let view = ok(&mut e, json!({"op":"removebar","bar":2}));
        assert_eq!(keys(&view)[..4], ["C-Dur", "C-Dur", "As-Dur", "As-Dur"]);
        let view = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(view["bars"].as_array().unwrap().len(), 16);
        assert_eq!(keys(&view)[2], "As-Dur");
    }

    #[test]
    fn keys_survive_a_file_and_atonal_differs_from_c_major() {
        let mut e = Editor::new().unwrap();
        set(&mut e, 0, 3, "fis-moll", "keep");
        set(&mut e, 4, 15, "atonal", "keep");
        let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        let view = ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!((keys(&view)[0], keys(&view)[4]), ("fis-Moll", "Atonal"));
        let view = set(&mut e, 4, 15, "c-dur", "keep");
        assert_eq!(keys(&view)[4], "C-Dur");
        for (text, notes) in [("x-dur", "keep"), ("gis-dur", "keep"), ("atonal", "up")] {
            let reply = ask(
                &mut e,
                json!({"op":"key","first":0,"last":0,"text":text,"notes":notes}),
            );
            assert!(reply["error"].is_string(), "{text}");
        }
    }
}
