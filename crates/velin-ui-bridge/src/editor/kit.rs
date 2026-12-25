//! Schlagwerksets: Anlegen, Beschreiben und Anpassen der Schläge und Pads.
use super::*;
use velin_command::{EditCommand, SetEnsembleCommand};
use velin_instruments::{Beat, Profile, beats};

const FACES: [(char, StrokeHead); 5] = [
    ('o', StrokeHead::Oval),
    ('x', StrokeHead::Cross),
    ('c', StrokeHead::Circled),
    ('d', StrokeHead::Diamond),
    ('t', StrokeHead::Triangle),
];

/// Schläge für einen oder mehrere Einsätze an derselben Stelle.
#[derive(Clone, Deserialize)]
pub(super) struct Strike {
    pub staff: usize,
    pub slot: usize,
    /// Ausdrücklich gewählte Stimme, sonst gilt die des Schlags.
    pub voice: Option<usize>,
    pub length: i8,
    #[serde(default, deserialize_with = "notes::dots")]
    pub dotted: u8,
    pub tuplet: Option<notes::Shape>,
    /// Kennungen der Schläge.
    #[serde(default)]
    pub strokes: Vec<String>,
    /// Gespielte Tasten eines MIDI-Geräts.
    #[serde(default)]
    pub midi: Vec<u8>,
}

impl Strike {
    /// Gespielte Tasten, jede in der Stimme ihres Schlags.
    pub fn of(staff: usize, slot: usize, length: i8, midi: Vec<u8>) -> Self {
        Self {
            staff,
            slot,
            voice: None,
            length,
            dotted: 0,
            tuplet: None,
            strokes: Vec::new(),
            midi,
        }
    }
}
/// Angaben eines Schlags aus der Oberfläche.
#[derive(Clone, Deserialize)]
pub(super) struct Spec {
    name: String,
    key: u8,
    trigger: Option<u8>,
    letter: Option<char>,
    position: i8,
    head: StrokeHead,
    /// Stimme ab null.
    voice: u8,
    stem: StrokeStem,
    #[serde(default)]
    damping: u8,
    #[serde(default)]
    hidden: bool,
}
impl Spec {
    fn build(self, id: ObjectId) -> Result<Stroke> {
        let mut stroke = Stroke::new(id, self.name.trim(), self.key, self.position);
        stroke.trigger = self.trigger;
        stroke.letter = self.letter;
        stroke.head = self.head;
        stroke.voice = VoiceNumber::new(self.voice.saturating_add(1))?;
        stroke.stem = self.stem;
        stroke.damping = self.damping;
        stroke.hidden = self.hidden;
        Ok(stroke)
    }
}
#[derive(Clone, Deserialize)]
pub(super) struct Change {
    staff: usize,
    #[serde(flatten)]
    step: Step,
}
#[derive(Clone, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Step {
    /// Tauscht die Plätze zweier Pads.
    Swap { a: String, b: String },
    /// Pads je Reihe.
    Columns { count: u8 },
    /// Neue Angaben eines Schlags, ohne Kennung ein weiterer.
    Set { id: Option<String>, stroke: Spec },
    /// Entfernt einen Schlag. Vorhandene Noten übernimmt der Ersatz.
    Remove { id: String, instead: Option<String> },
    /// Grundausstattung, vorhandene Noten behalten ihre Schläge.
    Reset,
}

pub(super) fn shape(head: char) -> Option<StrokeHead> {
    FACES.iter().find(|f| f.0 == head).map(|f| f.1)
}
pub(super) fn made(beat: &Beat, id: ObjectId) -> Result<Stroke> {
    let mut stroke = Stroke::new(id, beat.name, beat.key, beat.position);
    stroke.head = shape(beat.head).ok_or("Unbekannte Kopfform")?;
    stroke.letter = Some(beat.letter).filter(|l| *l != ' ');
    stroke.voice = VoiceNumber::new(beat.voice)?;
    stroke.stem = if beat.voice.is_multiple_of(2) {
        StrokeStem::Down
    } else {
        StrokeStem::Up
    };
    stroke.damping = beat.damping;
    Ok(stroke)
}
/// Set eines neuen Instruments, mit Tonhöhe keines.
pub(super) fn fresh(profile: &Profile) -> Result<Option<Kit>> {
    let strokes = beats(profile.id).iter().map(|b| made(b, id()?));
    let strokes = strokes.collect::<Result<Vec<_>>>()?;
    Ok((!strokes.is_empty()).then_some(Kit {
        strokes,
        columns: 8,
    }))
}
/// Ausgangshöhe des Cursors: die Mitte des Sets.
pub(super) fn home(kit: &Kit) -> i32 {
    let snare = kit.strokes.iter().find(|s| s.position == 3);
    snare
        .or(kit.strokes.first())
        .map_or(0, |s| s.height().into())
}
pub(super) fn face(stroke: &Stroke) -> velin_layout::Face {
    look::face(stroke.head)
}
/// Pads für die Oberfläche in ihrer Reihenfolge.
pub(super) fn describe(kit: &Kit) -> Result<Value> {
    let pad = |s: &Stroke| -> Result<Value> {
        let glyphs = [0, -1, -2].map(|base| face(s).glyph(base));
        Ok(json!({
            "id": s.id().to_string(), "name": s.name, "key": s.key, "trigger": s.trigger,
            "letter": s.letter, "position": s.position, "height": s.height(),
            "head": s.head, "glyphs": glyphs, "voice": s.voice.index(),
            "stem": s.stem, "damping": s.damping, "hidden": s.hidden
        }))
    };
    let pads = kit.strokes.iter().map(pad).collect::<Result<Vec<_>>>()?;
    Ok(json!({"pads": pads, "columns": kit.columns}))
}

/// Alle Köpfe eines Instruments, auch kleine Noten.
fn heads(part: &mut Instrument) -> impl Iterator<Item = &mut NoteHead> {
    let measures = part.staves.iter_mut().flat_map(|s| &mut s.measures);
    let events = measures.flat_map(|m| m.voices.voices.iter_mut().flatten());
    events.flat_map(|event| {
        let small = event.grace.iter_mut().flat_map(|g| &mut g.notes);
        let own = match &mut event.kind {
            EventKind::Chord { heads } => &mut heads[..],
            EventKind::Rest(_) => &mut [],
        };
        own.iter_mut().chain(small.flat_map(|n| &mut n.heads))
    })
}

pub(super) fn change(session: &mut DocumentSession, change: Change) -> Result<()> {
    let document = session.document();
    let score = &document.scores[0];
    let mut all = SetEnsembleCommand::current(document, score.id()).ok_or("Partitur fehlt")?;
    let mut first = 0;
    let part = all.instruments.iter_mut().find(|part| {
        first += part.staves.len();
        change.staff < first
    });
    let part = part.ok_or("Dieses Instrument gibt es nicht.")?;
    let mut kit = part.kit.clone().ok_or("Hier steht kein Schlagwerk.")?;
    let missing = "Diesen Schlag gibt es im Set nicht.";
    let place = |kit: &Kit, wanted: &str| -> Result<usize> {
        let at = kit
            .strokes
            .iter()
            .position(|s| s.id().to_string() == wanted);
        Ok(at.ok_or(missing)?)
    };
    let name = match change.step {
        Step::Swap { a, b } => {
            let (a, b) = (place(&kit, &a)?, place(&kit, &b)?);
            kit.strokes.swap(a, b);
            "Pads tauschen"
        }
        Step::Columns { count } => {
            kit.columns = count;
            "Pads anordnen"
        }
        Step::Set { id: None, stroke } => {
            kit.strokes.push(stroke.build(id()?)?);
            "Schlag hinzufügen"
        }
        Step::Set {
            id: Some(own),
            stroke,
        } => {
            let at = place(&kit, &own)?;
            kit.strokes[at] = stroke.build(kit.strokes[at].id())?;
            "Schlag ändern"
        }
        Step::Remove { id: own, instead } => {
            let at = place(&kit, &own)?;
            let old = kit.strokes.remove(at).id();
            let new = match instead {
                Some(new) => Some(kit.strokes[place(&kit, &new)?].id()),
                None => None,
            };
            for head in heads(part).filter(|h| h.percussion_id == Some(old)) {
                if new.is_none() {
                    return Err("Dieser Schlag steht noch in den Noten. Wähle einen Ersatz.".into());
                }
                head.percussion_id = new;
            }
            "Schlag entfernen"
        }
        Step::Reset => {
            let used: std::collections::HashSet<_> =
                heads(part).filter_map(|h| h.percussion_id).collect();
            let mut old = std::mem::take(&mut kit.strokes);
            for beat in beats(&part.profile_id) {
                let known = old.iter().position(|s| s.key == beat.key);
                let own = known.map_or_else(id, |at| Ok(old.remove(at).id()))?;
                kit.strokes.push(made(beat, own)?);
            }
            // Eigene Schläge bleiben, solange Noten sie brauchen.
            old.retain(|s| used.contains(&s.id()));
            for mut stroke in old {
                (stroke.trigger, stroke.letter, stroke.hidden) = (None, None, true);
                kit.strokes.push(stroke);
            }
            kit.columns = 8;
            "Set zurücksetzen"
        }
    };
    kit.check()?;
    if part.kit.as_ref() == Some(&kit) {
        return Ok(());
    }
    for head in heads(part) {
        let own = head.percussion_id.and_then(|id| kit.stroke(id));
        own.ok_or(missing)?.apply(head);
    }
    part.kit = Some(kit);
    let command: Box<dyn EditCommand> = Box::new(SetEnsembleCommand::new(score.id(), name, all));
    execute_visible(session, command)
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::fresh;
    const E: usize = TickGrid::EIGHTH;

    fn ask(e: &mut Editor, command: Value) -> Value {
        e.request(command.to_string().as_bytes())
    }
    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = ask(e, command.clone());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn drums() -> Editor {
        Editor::create(2, "4/4", "", &["drumset".to_owned()]).unwrap()
    }
    fn pads(state: &Value) -> Vec<Value> {
        state["frame"]["staves"][0]["kit"]["pads"]
            .as_array()
            .unwrap()
            .clone()
    }
    fn pad(state: &Value, name: &str) -> String {
        let all = pads(state);
        let own = all.iter().find(|p| p["name"] == name).unwrap();
        own["id"].as_str().unwrap().to_owned()
    }
    /// Stimme, Beginn in Achteln, Dauer in Achteln und Schläge.
    fn events(state: &Value) -> Vec<(u64, u64, u64, String)> {
        let n = |e: &Value, key: &str| e[key].as_u64().unwrap();
        let mut list: Vec<_> = state["events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                let names = e["strokes"].as_array().cloned().unwrap_or_default();
                let names: Vec<_> = names.iter().filter_map(Value::as_str).collect();
                (
                    n(e, "voice"),
                    n(e, "slot") / E as u64,
                    n(e, "ticks") / E as u64,
                    names.join("+"),
                )
            })
            .collect();
        list.sort();
        list
    }

    #[test]
    fn every_kit_is_valid() {
        let kits = velin_instruments::PROFILES.iter();
        let kits = kits.filter_map(|p| Some((p.id, fresh(p).unwrap()?)));
        let kits: Vec<_> = kits.collect();
        assert_eq!(kits.len(), 108);
        for (id, kit) in kits {
            assert_eq!(kit.check(), Ok(()), "{id}");
        }
    }
    /// MS-199 und MS-200: Zwei Tasten am selben Schlag behalten Kopf, Platz,
    /// Stimme und Klang.
    #[test]
    fn a_kick_and_a_hat_keep_place_head_and_sound() {
        let mut e = drums();
        let state = ok(
            &mut e,
            json!({"op":"strike","staff":0,"slot":0,"length":-2,"midi":[36,42]}),
        );
        assert_eq!(
            events(&state),
            [
                (0, 0, 2, "Hi-Hat geschlossen".into()),
                (1, 0, 2, "Bassdrum".into())
            ]
        );
        let heights: Vec<_> = state["events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["pitches"][0].as_i64().unwrap())
            .collect();
        assert_eq!(heights, [11, 3]);
        let plan = e.layout[0].plan().unwrap();
        let glyphs: Vec<_> = plan.glyphs.iter().map(|g| (g.0, g.2)).collect();
        assert!(glyphs.contains(&('\u{e0a9}', -2.5)), "{glyphs:?}");
        assert!(glyphs.contains(&('\u{e0a4}', 1.5)), "{glyphs:?}");
        let line = velin_playback::Timeline::play(
            &e.session.document().scores[0],
            0,
            1.,
            velin_playback::Options::default(),
        )
        .unwrap();
        let mut keys: Vec<_> = line.notes.iter().map(|n| (n.midi, n.rings)).collect();
        keys.sort_unstable();
        assert_eq!(keys, [(36, true), (42, true)]);
        // Eine Taste ohne Schlag ändert nichts.
        let reply = ask(
            &mut e,
            json!({"op":"strike","staff":0,"slot":0,"length":-2,"midi":[20]}),
        );
        assert!(reply["error"].as_str().unwrap().contains("kein Schlag"));
    }

    /// N07: Gleiche Dauer ergibt einen Akkord, andere die erste freie Stimme.
    /// Vorhandene Werte werden nie gekürzt.
    #[test]
    fn other_lengths_take_the_first_free_voice() {
        let mut e = drums();
        let state = ok(&mut e, json!({"op":"state"}));
        let hit = |e: &mut Editor, name: &str, slot: usize, length: i8| {
            let id = pad(&state, name);
            ok(
                e,
                json!({"op":"strike","staff":0,"slot":slot * E,"length":length,"strokes":[id]}),
            )
        };
        hit(&mut e, "Hi-Hat geschlossen", 0, -3);
        hit(&mut e, "Snare", 0, -3);
        hit(&mut e, "Crash", 0, -2);
        let now = hit(&mut e, "Bassdrum", 0, -2);
        assert_eq!(
            events(&now),
            [
                (0, 0, 1, "Hi-Hat geschlossen+Snare".into()),
                (1, 0, 2, "Crash+Bassdrum".into())
            ]
        );
        // Auf demselben Platz ersetzt der offene den geschlossenen Schlag.
        let now = hit(&mut e, "Hi-Hat offen", 0, -3);
        assert_eq!(events(&now)[0].3, "Hi-Hat offen+Snare");
        let back = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(events(&back)[0].3, "Hi-Hat geschlossen+Snare");
    }

    /// N07: Geschlossene und getretene Hi-Hat dämpfen die offene, auch aus
    /// einer anderen Stimme. Becken klingen frei aus.
    #[test]
    fn a_closed_hat_damps_the_open_one() {
        let mut e = drums();
        for (slot, key) in [(0, 46), (0, 49), (2, 44), (4, 46), (6, 42)] {
            ok(
                &mut e,
                json!({"op":"strike","staff":0,"slot":slot * E,"length":-3,"midi":[key]}),
            );
        }
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::play(score, 0, 1., velin_playback::Options::default())
            .unwrap();
        let mut notes: Vec<_> = line
            .notes
            .iter()
            .map(|n| (n.start, n.midi, n.rings, n.end))
            .collect();
        notes.sort_unstable();
        let beat = notes[2].0;
        assert_eq!((notes[0].1, notes[0].2, notes[0].3), (46, false, beat));
        assert_eq!((notes[1].1, notes[1].2), (49, true));
        assert_eq!((notes[3].1, notes[3].2, notes[3].3), (46, false, 3 * beat));
        assert_eq!((notes[4].1, notes[4].2), (42, true));
    }

    /// MS-201 und MS-203: Angepasste Schläge und Pads bleiben nach dem
    /// Öffnen, vorhandene Noten folgen Platz und Klang mit alter Kennung.
    #[test]
    fn a_custom_kit_survives_a_file_and_moves_its_notes() {
        let mut e = drums();
        let state = ok(
            &mut e,
            json!({"op":"strike","staff":0,"slot":0,"length":-2,"midi":[38]}),
        );
        let (snare, kick) = (pad(&state, "Snare"), pad(&state, "Bassdrum"));
        ok(
            &mut e,
            json!({"op":"kit","staff":0,"action":"swap","a":snare,"b":kick}),
        );
        ok(
            &mut e,
            json!({"op":"kit","staff":0,"action":"columns","count":4}),
        );
        let stroke = json!({"name":"Snare 2","key":40,"trigger":60,"letter":"Q","position":-5,
            "head":"diamond","voice":2,"stem":"down"});
        let now = ok(
            &mut e,
            json!({"op":"kit","staff":0,"action":"set","id":snare,"stroke":stroke}),
        );
        assert_eq!(now["events"][0]["pitches"], json!([15]));
        assert_eq!(now["events"][0]["strokes"], json!(["Snare 2"]));
        let path = std::env::temp_dir().join(format!("velin-kit-{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(&path).unwrap();
        let now = ok(
            &mut e,
            json!({"op":"strike","staff":0,"slot":2 * E,"length":-2,"midi":[60]}),
        );
        assert_eq!(now["frame"]["staves"][0]["kit"]["columns"], 4);
        assert_eq!(pads(&now)[0]["name"], "Snare 2");
        assert_eq!(pads(&now)[1]["name"], "Bassdrum");
        assert_eq!(
            events(&now),
            [(0, 0, 2, "Snare 2".into()), (2, 2, 2, "Snare 2".into())]
        );
        // Benutzte Schläge brauchen beim Entfernen einen Ersatz.
        let gone = json!({"op":"kit","staff":0,"action":"remove","id":snare});
        assert!(
            ask(&mut e, gone)["error"]
                .as_str()
                .unwrap()
                .contains("Ersatz")
        );
        let now = ok(
            &mut e,
            json!({"op":"kit","staff":0,"action":"remove","id":snare,"instead":kick}),
        );
        assert_eq!(events(&now)[0].3, "Bassdrum");
        let twice = json!({"name":"X","key":40,"trigger":36,"letter":null,"position":0,
            "head":"oval","voice":0,"stem":"up"});
        let reply = ask(
            &mut e,
            json!({"op":"kit","staff":0,"action":"set","stroke":twice}),
        );
        assert!(reply["error"].as_str().unwrap().contains("zwei Schläge"));
        let now = ok(&mut e, json!({"op":"kit","staff":0,"action":"reset"}));
        assert_eq!(pads(&now).len(), 13);
        assert_eq!(events(&now)[0].3, "Bassdrum");
    }

    /// Verschieben wählt Schläge des Sets. Töne und Schläge mischen sich nie.
    #[test]
    fn strokes_move_within_the_kit_and_stay_in_it() {
        let names = ["drumset", "piano"].map(str::to_owned);
        let mut e = Editor::create(2, "4/4", "", &names).unwrap();
        ok(
            &mut e,
            json!({"op":"strike","staff":0,"slot":0,"length":-2,"midi":[38]}),
        );
        let now = ok(
            &mut e,
            json!({"op":"move","staff":0,"slot":0,"pitch":7,"delta":1}),
        );
        assert_eq!(events(&now)[0].3, "Tom mittel");
        let now = ok(&mut e, json!({"op":"nudge","staff":0,"slot":0,"down":true}));
        assert_eq!(events(&now)[0].3, "Rimclick");
        // Ein Klick setzt den Schlag dieser Höhe, der gewählte geht vor.
        let open = pad(&now, "Hi-Hat offen");
        let now = ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":2 * E,"pitch":11,"length":-2,"stroke":open}),
        );
        assert_eq!(events(&now)[1].3, "Hi-Hat offen");
        ok(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":2 * E}));
        let now = ok(&mut e, json!({"op":"paste","staff":0,"slot":8 * E}));
        assert_eq!(events(&now)[3].3, "Hi-Hat offen");
        let reply = ask(&mut e, json!({"op":"paste","staff":1,"slot":0}));
        assert!(reply["error"].as_str().unwrap().contains("Schlagzeugzeile"));
        // Transponieren lässt Schläge stehen.
        let request =
            json!({"op":"transpose","staff":0,"slot":0,"last":2 * E,"number":2,"preview":true});
        let reply = ask(&mut e, request);
        assert!(reply["error"].as_str().is_some(), "{reply}");
        let now = ok(&mut e, json!({"op":"state"}));
        assert_eq!(events(&now)[0].3, "Rimclick");
    }

    /// Schläge, Köpfe, Hälse, Vorschlag und Klang überstehen MusicXML.
    #[test]
    fn strokes_survive_musicxml_and_midi() {
        let mut e = drums();
        ok(&mut e, json!({"op":"credits","title":"Beat","author":""}));
        for (slot, keys) in [
            (0, vec![36, 42]),
            (1, vec![46]),
            (2, vec![38, 42]),
            (4, vec![49]),
        ] {
            ok(
                &mut e,
                json!({"op":"strike","staff":0,"slot":slot * E,"length":-3,"midi":keys}),
            );
        }
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":2 * E,"text":"vorschlag"}),
        );
        let before = ok(&mut e, json!({"op":"state"}));
        let small = before["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["signs"].as_array().is_some_and(|s| !s.is_empty()));
        assert_eq!(small.count(), 1);
        let name = format!("velin-beat-{}", id().unwrap());
        let path = std::env::temp_dir().join(&name);
        let (xml, midi) = (path.with_extension("musicxml"), path.with_extension("mid"));
        ok(&mut e, json!({"op":"musicxml","path":xml}));
        ok(&mut e, json!({"op":"midi","path":midi}));
        let text = std::fs::read_to_string(&xml).unwrap();
        assert!(text.contains("<midi-unpitched>43</midi-unpitched>"));
        assert!(text.contains("<notehead>circle-x</notehead>"));
        let sounds = |e: &Editor| {
            let score = &e.session.document().scores[0];
            let options = velin_playback::Options::default();
            let line = velin_playback::Timeline::play(score, 0, 1., options).unwrap();
            let mut list: Vec<_> = line.notes.iter().map(|n| (n.start, n.midi)).collect();
            list.sort_unstable();
            list
        };
        let played = sounds(&e);
        let mut own = drums();
        let reply = ok(&mut own, json!({"op":"import","path":xml}));
        assert_eq!(reply["selection"]["report"], json!([]), "{reply}");
        let after = ok(&mut own, json!({"op":"state"}));
        assert_eq!(events(&after), events(&before));
        let look = |s: &Value| {
            let drop = |mut p: Value| {
                p.as_object_mut().unwrap().remove("id");
                p
            };
            pads(s).into_iter().map(drop).collect::<Vec<_>>()
        };
        assert_eq!(look(&after), look(&before));
        assert_eq!(sounds(&own), played);
        // MIDI kennt keine Schreibweise, aber Zeit und Klang jedes Schlags.
        let mut own = drums();
        ok(&mut own, json!({"op":"import","path":midi}));
        let now = ok(&mut own, json!({"op":"state"}));
        let names: Vec<_> = events(&now).into_iter().map(|e| (e.0, e.1, e.3)).collect();
        assert!(names.contains(&(1, 0, "Bassdrum".into())), "{names:?}");
        assert!(names.contains(&(0, 1, "Hi-Hat offen".into())), "{names:?}");
        assert!(names.contains(&(0, 4, "Crash".into())), "{names:?}");
        std::fs::remove_file(&xml).unwrap();
        std::fs::remove_file(&midi).unwrap();
    }
}
