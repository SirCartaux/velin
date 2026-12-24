//! Tonarten der Klavieransicht. Vorschau und Übernahme teilen sich den Plan.
use super::*;
use velin_command::{
    CommandGroup, DeleteMeasureCommand, EditCommand, SetKeyCommand, TransposeCommand,
    TransposeOperation,
};
use velin_layout::Bar;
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
    let signature =
        parse_german_key(text).ok_or("Beispiele: D-Dur, fis-Moll, D dorisch oder atonal.")?;
    supported(&signature)?;
    Ok(signature)
}

fn supported(signature: &KeySignature) -> Result<i8> {
    key_fifths(signature)
        .filter(|fifths| (-7..=7).contains(fifths))
        .and_then(|fifths| i8::try_from(fifths).ok())
        .ok_or_else(|| {
            let name = german_key_name(signature);
            format!("{name} bräuchte doppelte Vorzeichen in der Vorzeichnung.").into()
        })
}

/// Klingende Tonart am Beginn eines Takts, für alle Zeilen gleich.
fn at_bar(score: &Score, bar: usize) -> KeySignature {
    key_at(
        score,
        &score.instruments[0].staves[0],
        bar,
        Rational64::ZERO,
    )
    .cloned()
    .unwrap_or_else(major)
}

/// Vorzeichen der klingenden Tonart, B-Tonarten negativ.
pub(super) fn fifths(score: &Score, bar: usize) -> Result<i8> {
    supported(&at_bar(score, bar))
}

pub(super) fn alterations(score: &Score, bar: usize) -> KeyAlterations {
    key_alterations(&at_bar(score, bar)).unwrap_or_default()
}

/// Überträgt die Vorzeichnung ins Satzbild und liefert die Namen je Takt.
pub(super) fn apply_to_bars(score: &Score, bars: &mut [Bar]) -> Result<Vec<String>> {
    let staves: Vec<_> = score.staves().collect();
    let msg = "Diese Vorschau zeigt nur Tonarten, die am Taktanfang für alle Zeilen gelten.";
    let track = |staff: &Staff| -> Vec<_> {
        let changes = staff.key_track.iter();
        changes.map(|c| (c.anchor, c.signature.clone())).collect()
    };
    if staves.iter().any(|staff| track(staff) != track(staves[0]))
        || staves[0].key_track.iter().any(|change| {
            change
                .anchor
                .measure_id()
                .is_none_or(|id| change.anchor != TimeAnchor::measure_start(id))
        })
    {
        return Err(msg.into());
    }
    let mut names = Vec::with_capacity(bars.len());
    for (index, bar) in bars.iter_mut().enumerate() {
        let signature = at_bar(score, index);
        bar.fifths = supported(&signature)?;
        bar.key = alterations(score, index).values();
        names.push(german_key_name(&signature));
    }
    Ok(names)
}

/// Entfernt einen Takt. Die Tonart rechts der Naht bleibt erhalten.
pub(super) fn remove_bar(score: &Score, bar: usize) -> Result<Box<dyn EditCommand>> {
    let target = score.measures.get(bar).ok_or("Der Takt fehlt.")?;
    let delete = DeleteMeasureCommand::new(score.id(), target.id());
    let mut steps: Vec<Box<dyn EditCommand>> =
        super::form::without(score, bar)?.into_iter().collect();
    steps.extend(super::clefs::without(score, bar)?);
    let starts_here = score.instruments[0].staves[0]
        .key_track
        .iter()
        .any(|change| change.anchor.measure_id() == Some(target.id()));
    if (!starts_here || bar == 0) && steps.is_empty() {
        return Ok(Box::new(delete));
    }
    // Der Bereich endet hinter dem Takt, dort wird die Tonart neu gesetzt.
    if starts_here && bar > 0 {
        let keys = SetKeyCommand::plan(score, bar, &[at_bar(score, bar - 1)])?;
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
    let old = at_bar(score, first);
    let mut wanted = vec![target.clone(); last - first + 1];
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
        for (offset, signature) in wanted.iter_mut().enumerate() {
            let before = at_bar(score, first + offset);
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
            .flat_map(|staff| &staff.measures[first..=last])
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
        if let Some(chords) = super::texts::moved(score, first..=last, interval)? {
            commands.push(Box::new(chords));
        }
    }
    let keys = SetKeyCommand::plan(score, first, &wanted)?;
    let changed = keys.changes(score);
    let reply = json!({"name":german_key_name(&target),"from":german_key_name(&old),
        "fifths":supported(&target)?,"heads":heads,"changed":changed || heads > 0});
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
