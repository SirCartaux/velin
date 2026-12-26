//! Blick auf die Partitur: ganze Partitur oder Einzelstimme, klingend oder
//! geschrieben. Der Blick ändert weder Noten noch Wiedergabe. Anfragen aus
//! dem Fenster zählen Zeilen und Tonhöhen so, wie das Fenster sie zeigt, und
//! werden hier in Zeilen und klingende Höhen der Partitur übersetzt.
use super::*;
use std::borrow::Cow;
use velin_model::{Document, MarkAnchor, MarkScope, VoiceNumber};

#[derive(Clone, Default, PartialEq)]
pub(super) struct Lens {
    /// Gezeigte Instrumente, leer für die ganze Partitur.
    pub(super) parts: Vec<ObjectId>,
    /// Nur diese Stimme eines einzelnen Instruments, gezählt ab 0.
    pub(super) voice: Option<u8>,
    pub(super) written: bool,
    /// Leere Takte eines Auszugs einzeln statt zusammengefasst.
    pub(super) single: bool,
    /// Alles in einer fortlaufenden Zeile.
    pub(super) endless: bool,
    /// Fließende Ansicht: Zeilen dieser Breite ohne Seiten.
    pub(super) flow: Option<u32>,
    /// Notengröße, mit der auch das höchste System auf die Seite passt.
    pub(super) fit: Option<i64>,
    /// Werte auf Probe, sie gelten vor denen der Ansicht.
    pub(super) trial: Vec<(&'static str, f64)>,
}
/// Ein Instrument, oder mehrere samt gewünschter Stimme ab 1.
#[derive(Deserialize)]
#[serde(untagged)]
enum Wanted {
    One(usize),
    Some {
        parts: Vec<usize>,
        #[serde(default)]
        voice: Option<u8>,
    },
}
#[derive(Deserialize)]
pub(super) struct Look {
    /// Ohne Angabe die ganze Partitur.
    part: Option<Wanted>,
    #[serde(default)]
    written: bool,
    #[serde(default)]
    single: bool,
    #[serde(default)]
    endless: bool,
    #[serde(default)]
    flow: Option<u32>,
}

impl Lens {
    pub(super) fn new(score: &Score, look: &Look) -> Result<Self> {
        let (mut wanted, voice) = match &look.part {
            None => (Vec::new(), None),
            Some(Wanted::One(part)) => (vec![*part], None),
            Some(Wanted::Some { parts, .. }) if parts.is_empty() => {
                return Err("Wähle mindestens ein Instrument.".into());
            }
            Some(Wanted::Some { parts, voice }) => (parts.clone(), *voice),
        };
        wanted.sort_unstable();
        wanted.dedup();
        if voice.is_some_and(|v| !(1..=4).contains(&v)) {
            return Err("Es gibt die Stimmen 1 bis 4.".into());
        }
        if voice.is_some() && wanted.len() > 1 {
            return Err("Eine einzelne Stimme zeigt nur der Auszug eines Instruments.".into());
        }
        let parts = wanted.into_iter().map(|index| {
            let part = score.instruments.get(index);
            Ok(part.ok_or("Dieses Instrument gibt es nicht.")?.id())
        });
        Ok(Self {
            parts: parts.collect::<Result<_>>()?,
            voice: voice.map(|v| v - 1),
            written: look.written,
            single: look.single,
            endless: look.endless,
            flow: look
                .flow
                .map(|w| w.clamp(600, 20_000))
                .filter(|_| !look.endless),
            fit: None,
            trial: Vec::new(),
        })
    }
    /// Ob beide dasselbe zeigen, gleich mit welcher Notengröße es passte.
    pub(super) fn shows(&self, other: &Self) -> bool {
        let plain = |own: &Self| Self {
            fit: None,
            ..own.clone()
        };
        plain(self) == plain(other)
    }
    /// Der Auszug eines einzelnen Instruments.
    pub(super) fn of_part(score: &Score, index: usize) -> Result<Self> {
        let part = score.instruments.get(index);
        Ok(Self {
            parts: vec![part.ok_or("Dieses Instrument gibt es nicht.")?.id()],
            ..Self::default()
        })
    }
    /// Gezeigte Instrumente, sofern noch besetzt. Leer für die Partitur.
    pub(super) fn parts(&self, score: &Score) -> Vec<usize> {
        let own = score.instruments.iter().enumerate();
        own.filter(|(_, i)| self.parts.contains(&i.id()))
            .map(|(i, _)| i)
            .collect()
    }
    /// Das eine gezeigte Instrument eines Auszugs.
    pub(super) fn part(&self, score: &Score) -> Option<usize> {
        match self.parts(score)[..] {
            [part] => Some(part),
            _ => None,
        }
    }
    /// Die eine gezeigte Stimme, gezählt ab 0.
    pub(super) fn voice(&self, score: &Score) -> Option<u8> {
        self.voice.filter(|_| self.part(score).is_some())
    }
    /// Gezeigte Zeilen, gezählt über die ganze Partitur.
    pub(super) fn staves(&self, score: &Score) -> Vec<usize> {
        let parts = self.parts(score);
        let owners = score.instruments.iter().enumerate();
        let owners = owners.flat_map(|(i, part)| part.staves.iter().map(move |_| i));
        owners
            .enumerate()
            .filter(|(_, owner)| parts.is_empty() || parts.contains(owner))
            .map(|(staff, _)| staff)
            .collect()
    }
    /// Name des Auszugs, leer für die Partitur.
    pub(super) fn title(&self, score: &Score) -> String {
        let parts = self.parts(score);
        let names: Vec<_> = parts
            .iter()
            .map(|&p| score.instruments[p].long_name.as_str())
            .collect();
        match self.voice(score) {
            Some(voice) => format!("{}, Stimme {}", names[0], voice + 1),
            None => names.join(", "),
        }
    }
    /// Auswahl, wie das Fenster sie nennt und zurückgibt.
    pub(super) fn wanted(&self, score: &Score) -> Value {
        match (&self.parts(score)[..], self.voice(score)) {
            ([], _) => Value::Null,
            ([part], None) => json!(part),
            (parts, None) => json!({"parts":parts}),
            (parts, Some(voice)) => json!({"parts":parts,"voice":voice + 1}),
        }
    }
    /// Partitur, wie dieser Blick sie zeigt. Eine einzelne Stimme steht darin
    /// allein und deshalb als erste, damit sie Hälse und Pausen wie eine
    /// Einzelstimme erhält.
    pub(super) fn filter<'a>(&self, doc: &'a Document) -> Result<Cow<'a, Document>> {
        let Some(voice) = self.voice(&doc.scores[0]) else {
            return Ok(Cow::Borrowed(doc));
        };
        let (own, first) = (VoiceNumber::new(voice + 1)?, VoiceNumber::new(1)?);
        let part = self.part(&doc.scores[0]).unwrap_or(0);
        let mut doc = doc.clone();
        let score = &mut doc.scores[0];
        let mut gone = std::collections::HashSet::new();
        let mut lines = std::collections::HashSet::new();
        for staff in &mut score.instruments[part].staves {
            lines.insert(staff.id());
            for measure in &mut staff.measures {
                let voices = &mut measure.voices.voices;
                voices.swap(0, usize::from(voice));
                for event in voices[1..].iter_mut().flat_map(std::mem::take) {
                    gone.insert(event.id());
                    if let EventKind::Chord { heads } = &event.kind {
                        gone.extend(heads.iter().map(velin_model::NoteHead::id));
                    }
                }
                for event in &mut voices[0] {
                    event.voice = first;
                }
            }
        }
        let foreign = |staff: ObjectId, voice| lines.contains(&staff) && voice != own;
        score.tuplets.retain(|t| !foreign(t.staff_id, t.voice));
        for tuplet in &mut score.tuplets {
            if lines.contains(&tuplet.staff_id) {
                tuplet.voice = first;
            }
        }
        score.marks.retain(|mark| {
            let kept = match mark.anchor {
                MarkAnchor::Head { head_id } => !gone.contains(&head_id),
                MarkAnchor::Event { event_id } => !gone.contains(&event_id),
                MarkAnchor::TwoHeads { first, second } => {
                    !gone.contains(&first) && !gone.contains(&second)
                }
                MarkAnchor::EventRange { first, last } => {
                    !gone.contains(&first) && !gone.contains(&last)
                }
                _ => true,
            };
            kept && !matches!(mark.scope, MarkScope::Voice { staff_id, voice } if foreign(staff_id, voice))
        });
        for mark in &mut score.marks {
            if let MarkScope::Voice { staff_id, voice } = &mut mark.scope
                && lines.contains(staff_id)
            {
                *voice = first;
            }
        }
        Ok(Cow::Owned(doc))
    }
}

/// Vorzeichnung einer Zeile in der geschriebenen Ansicht und der Schritt, um
/// den sie enharmonisch ausweicht, damit nie mehr als sieben Zeichen stehen.
pub(super) fn written_key(score: &Score, staff: usize, bar: usize, fifths: i8) -> (i8, i16) {
    let by = ensemble::concert(score, staff, bar).transposition();
    let own = i16::from(fifths) - (7 * by.chromatic_semitones() - 12 * by.diatonic_steps());
    let (own, step) = match own {
        8.. => (own - 12, 1),
        ..=-8 => (own + 12, -1),
        _ => (own, 0),
    };
    (own as i8, step)
}
/// Geschriebene Höhe in der gezeigten Vorzeichnung.
pub(super) fn written(pitch: WrittenPitch, step: i16) -> Result<WrittenPitch> {
    let by = Transposition::new(step, 0);
    Ok(velin_notation::transpose_by_interval(pitch, by)?)
}

impl Editor {
    /// Übersetzt Zeilen und Höhen einer Anfrage in die der Partitur.
    pub(super) fn translate(&self, bytes: &[u8]) -> Result<Value> {
        self.translate_value(serde_json::from_slice(bytes)?)
    }
    pub(super) fn translate_value(&self, mut request: Value) -> Result<Value> {
        let Some(score) = self.session.document().scores.first() else {
            return Ok(request);
        };
        let op = request["op"].as_str().unwrap_or("").to_owned();
        // Braille überträgt genau, was das Fenster zeigt.
        if op == "braille" {
            return Ok(request);
        }
        let shown = self.lens.staves(score);
        let gaps = shown.windows(2).any(|w| w[1] != w[0] + 1);
        let voice = self.lens.voice(score);
        // Einzeln Gewähltes nennt jede Zeile selbst.
        let single = voice.is_none() && request["only"].as_array().is_some_and(|o| !o.is_empty());
        let single = single && request["action"] != "paste" && request["action"] != "double";
        if op == "block" && (gaps || voice.is_some()) && !single {
            // Sonst träfe die Änderung auch, was gerade nicht zu sehen ist.
            return Err("Diese Auswahl ginge über ausgeblendete Zeilen oder Stimmen hinweg. Zeige dafür die Partitur.".into());
        }
        if op != "ensemble" && shown.len() < score.staves().count() {
            let place = |line: u64| {
                let line = usize::try_from(line).unwrap_or(usize::MAX);
                shown.get(line).copied().unwrap_or(usize::from(u16::MAX))
            };
            for key in ["staff", "to"] {
                if let Some(staff) = request[key].as_u64() {
                    request[key] = place(staff).into();
                }
            }
            if let Some(own) = request.get_mut("only").and_then(Value::as_array_mut) {
                for one in own {
                    one[0] = place(one[0].as_u64().unwrap_or(0)).into();
                }
            }
            if let Some(lines) = request.get_mut("lines").and_then(Value::as_array_mut) {
                for line in lines {
                    *line = place(line.as_u64().unwrap_or(0)).into();
                }
            }
        }
        if !["clef", "rule", "ensemble", "couple"].contains(&op.as_str())
            && let Some(line) = request["staff"].as_u64()
        {
            // Eine gekoppelte Zeile zeigt fremde Noten, geändert werden diese.
            request["staff"] = ensemble::source(score, usize::try_from(line)?).into();
        }
        if let Some(own) = request.get_mut("solo").and_then(Value::as_array_mut) {
            for line in own {
                let row = usize::try_from(line.as_u64().unwrap_or(0))?;
                let real = shown.get(row).copied().unwrap_or(usize::from(u16::MAX));
                *line = ensemble::source(score, real).into();
            }
        }
        if let Some(voice) = voice
            && request.get("staff").is_some()
        {
            request["voice"] = voice.into();
        }
        if !self.lens.written
            || !matches!(
                op.as_str(),
                "insert" | "move" | "erase" | "nudge" | "respell" | "string"
            )
        {
            return Ok(request);
        }
        let number = |key: &str| request[key].as_i64();
        let (Some(staff), Some(slot), Some(pitch)) =
            (number("staff"), number("slot"), number("pitch"))
        else {
            return Ok(request);
        };
        let (staff, slot) = (usize::try_from(staff)?, usize::try_from(slot)?);
        let Ok((bar, _)) = TickGrid::new(score)?.locate(slot) else {
            return Ok(request);
        };
        let by = ensemble::concert(score, staff, bar).transposition();
        let (_, step) = key::written(score, staff, bar)?;
        let by = Transposition::new(by.diatonic_steps() - step, by.chromatic_semitones());
        let moved = pitch + i64::from(by.diatonic_steps());
        request["pitch"] = moved.into();
        if let Some(sign) = number_of(&request, "alter") {
            // Ein ausdrückliches Vorzeichen gilt für die geschriebene Note.
            let delta = number_of(&request, "delta").unwrap_or(0);
            let target = spell(i8::try_from(pitch + delta)?, i8::try_from(sign)?)?;
            let mut target = velin_notation::transpose_by_interval(target, by)?;
            if target.alteration().numerator().abs() > 2 {
                // Ein dreifaches Vorzeichen entfällt, der Klang bleibt.
                let plain = velin_notation::KeyAlterations::NEUTRAL;
                let prefer = velin_notation::EnharmonicPreference::Key;
                target = velin_notation::respell(target, plain, prefer)?;
                let height = i64::from(written_height(target));
                if request.get("delta").is_some() {
                    request["delta"] = (height - moved).into();
                } else {
                    request["pitch"] = height.into();
                }
            }
            request["alter"] = target.alteration().numerator().into();
        }
        Ok(request)
    }
}
fn number_of(request: &Value, key: &str) -> Option<i64> {
    request.get(key).and_then(Value::as_i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;

    fn ask(e: &mut Editor, command: &Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn create(ensemble: &[&str], key: &str) -> Editor {
        let mut e = Editor::new().unwrap();
        ask(
            &mut e,
            &json!({"op":"create","count":4,"meter":"4/4","title":"Probe","key":key,"ensemble":ensemble}),
        );
        e
    }
    fn heard(e: &Editor) -> Vec<(u64, u8, u8)> {
        let score = &e.session.document().scores[0];
        let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
        line.notes
            .iter()
            .map(|n| (n.start, n.midi, n.velocity))
            .collect()
    }

    /// MS-119: Geschriebenes C4 der B-Klarinette erscheint klingend als B3.
    #[test]
    fn switching_the_view_keeps_every_sound() {
        let mut e = create(&["bb-clarinet", "piano"], "C-Dur");
        ask(&mut e, &json!({"op":"lens","part":null,"written":true}));
        let state = ask(
            &mut e,
            &json!({"op":"insert","staff":0,"slot":0,"pitch":0,"length":-2,"alter":0}),
        );
        assert_eq!(state["events"][0]["pitches"], json!([0]));
        assert_eq!(state["events"][0]["alterations"], json!([0]));
        // Klingend C-Dur steht für die Klarinette in D-Dur, fürs Klavier in C.
        assert_eq!(
            state["bars"][0]["key_lines"][0].as_array().unwrap().len(),
            2
        );
        assert_eq!(state["bars"][0]["key_lines"][1], json!([]));
        let (sound, saved) = (heard(&e), e.session.revision());
        assert_eq!(sound[0].1, 58);
        let state = ask(&mut e, &json!({"op":"lens","part":null,"written":false}));
        assert_eq!(state["events"][0]["pitches"], json!([-1]));
        assert_eq!(state["events"][0]["alterations"], json!([-1]));
        assert_eq!(heard(&e), sound);
        assert_eq!(e.session.revision(), saved);
    }
    /// Eingabe nach Vorzeichnung, Versetzen und Löschen in beiden Ansichten.
    #[test]
    fn writing_in_the_written_view_follows_its_signature() {
        for profile in [
            "bb-clarinet",
            "alto-saxophone",
            "horn",
            "eb-clarinet",
            "contrabass",
            "piccolo",
        ] {
            for key in ["C-Dur", "E-Dur", "H-Dur", "Des-Dur", "Fis-Dur"] {
                let mut e = create(&[profile], key);
                let state = ask(&mut e, &json!({"op":"lens","part":0,"written":true}));
                let signs = state["bars"][0]["key_lines"][0].as_array().unwrap().len();
                assert!(signs <= 7, "{profile} {key}");
                let (mut seen, mut slot) = (0, 0);
                for pitch in 0..7 {
                    let state = ask(
                        &mut e,
                        &json!({"op":"insert","staff":0,"slot":slot,"pitch":pitch,"length":-3}),
                    );
                    let event = &state["events"][pitch as usize];
                    assert_eq!(event["pitches"], json!([pitch]), "{profile} {key}");
                    let sign = event["alterations"][0].as_i64().unwrap();
                    assert!(sign.abs() <= 1);
                    seen += sign.abs();
                    slot += TickGrid::EIGHTH;
                }
                // Jede Stufe folgt der gezeigten Vorzeichnung.
                assert_eq!(seen, signs as i64, "{profile} {key}");
                let state = ask(
                    &mut e,
                    &json!({"op":"move","staff":0,"slot":0,"pitch":0,"delta":2,"alter":1}),
                );
                // Eis darf in weit entfernten Tonarten als F stehen.
                let event = &state["events"][0];
                let now = (
                    event["pitches"][0].as_i64(),
                    event["alterations"][0].as_i64(),
                );
                assert!(
                    [(Some(2), Some(1)), (Some(3), Some(0))].contains(&now),
                    "{profile} {key} {now:?}"
                );
                let state = ask(
                    &mut e,
                    &json!({"op":"erase","staff":0,"slot":0,"pitch":now.0}),
                );
                assert_eq!(state["events"][0]["pitches"], json!([]));
                ask(&mut e, &json!({"op":"lens","part":null,"written":false}));
            }
        }
    }
    /// MS-076: Drei Auszüge mit eigener Musik und gemeinsamem Tempo.
    #[test]
    fn three_parts_show_their_music_and_the_shared_tempo() {
        let mut e = create(&["flute", "bb-clarinet", "piano"], "C-Dur");
        for (staff, pitch) in [(0, 7), (1, 4), (3, -7)] {
            ask(
                &mut e,
                &json!({"op":"insert","staff":staff,"slot":48 * U,"pitch":pitch,"length":-2}),
            );
        }
        ask(
            &mut e,
            &json!({"op":"expression","staff":0,"slot":0,"end":null,"text":"tempo 96"}),
        );
        ask(
            &mut e,
            &json!({"op":"expression","staff":3,"slot":48 * U,"end":null,"text":"ff"}),
        );
        let sound = heard(&e);
        for (part, name, staves, staff, shown) in [
            (0, "Flöte", 1, 0, 7),
            (1, "B-Klarinette", 1, 0, 5),
            (2, "Klavier", 2, 1, -7),
        ] {
            let state = ask(&mut e, &json!({"op":"lens","part":part,"written":true}));
            assert_eq!(state["frame"]["label"], name);
            assert_eq!(state["frame"]["staves"].as_array().unwrap().len(), staves);
            let events = state["events"].as_array().unwrap().iter();
            let notes: Vec<_> = events.filter(|x| x["pitches"] != json!([])).collect();
            assert_eq!(notes.len(), 1);
            assert_eq!(notes[0]["staff"], staff);
            assert_eq!(notes[0]["pitches"], json!([shown]));
            let marks = state["marks"].as_array().unwrap();
            assert!(
                marks
                    .iter()
                    .any(|m| m["kind"] == "tempo" && m["value"] == "96")
            );
            assert_eq!(marks.iter().any(|m| m["kind"] == "dynamic"), part == 2);
        }
        // Bearbeiten im Auszug wirkt in der Partitur an der richtigen Zeile.
        ask(
            &mut e,
            &json!({"op":"insert","staff":0,"slot":96 * U,"pitch":0,"length":-2}),
        );
        let state = ask(&mut e, &json!({"op":"lens","part":null,"written":false}));
        let added = state["events"].as_array().unwrap().iter();
        assert_eq!(
            added
                .filter(|x| x["staff"] == 2 && x["slot"] == 96 * U)
                .count(),
            1
        );
        ask(&mut e, &json!({"op":"undo"}));
        assert_eq!(heard(&e), sound);
        // Entfällt das gezeigte Instrument, erscheint wieder die Partitur.
        ask(&mut e, &json!({"op":"lens","part":1,"written":true}));
        let state = ask(
            &mut e,
            &json!({"op":"ensemble","action":"remove","index":1}),
        );
        assert_eq!(state["frame"]["staves"].as_array().unwrap().len(), 3);
    }
}
