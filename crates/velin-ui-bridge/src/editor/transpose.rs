//! Transposition mit Vorschau. Vorschau und Übernahme teilen sich den Plan.
use super::*;
use std::collections::BTreeMap;
use velin_command::{TransposeCommand, TransposeIssue, TransposeOperation};
use velin_notation::{
    EnharmonicPreference, IntervalQuality, interval, pitch_name, respell, transpose_by_interval,
};

#[derive(Clone, Debug, Deserialize)]
pub(super) struct Params {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    last: usize,
    /// Musikalische Stufenzahl, 1 für die Prime und 8 für die Oktave.
    number: u8,
    #[serde(default)]
    quality: String,
    #[serde(default)]
    down: bool,
    #[serde(default)]
    diatonic: bool,
    #[serde(default)]
    spelling: String,
    /// Ob Akkordsymbole und Griffbilder mitwandern, üblich ist ja.
    symbols: Option<bool>,
    #[serde(default)]
    pub(super) preview: bool,
    /// Kennung aus der Vorschau. Pflicht bei der Übernahme.
    #[serde(default)]
    token: String,
}

const NUMBERS: [&str; 8] = [
    "Prime", "Sekunde", "Terz", "Quarte", "Quinte", "Sexte", "Septime", "Oktave",
];

impl Params {
    fn operation(&self) -> Result<(TransposeOperation, String)> {
        let direction = if self.down { "abwärts" } else { "aufwärts" };
        let name = *usize::from(self.number)
            .checked_sub(1)
            .and_then(|i| NUMBERS.get(i))
            .ok_or("Wähle ein Intervall von der Prime bis zur Oktave.")?;
        if self.diatonic {
            let steps = i16::from(self.number) - 1;
            if steps == 0 {
                return Err("Wähle mindestens eine Tonstufe.".into());
            }
            let unit = if steps == 1 { "Tonstufe" } else { "Tonstufen" };
            return Ok((
                TransposeOperation::Diatonic {
                    steps: if self.down { -steps } else { steps },
                },
                format!("{steps} {unit} {direction}"),
            ));
        }
        let (quality, adjective) = match self.quality.as_str() {
            "diminished" => (IntervalQuality::Diminished, "Verminderte"),
            "minor" => (IntervalQuality::Minor, "Kleine"),
            "perfect" => (IntervalQuality::Perfect, "Reine"),
            "major" => (IntervalQuality::Major, "Große"),
            "augmented" => (IntervalQuality::Augmented, "Übermäßige"),
            _ => return Err("Unbekannte Intervallqualität".into()),
        };
        let respell = match self.spelling.as_str() {
            "" | "interval" => None,
            "simple" => Some(EnharmonicPreference::Key),
            "sharps" => Some(EnharmonicPreference::Sharps),
            "flats" => Some(EnharmonicPreference::Flats),
            _ => return Err("Unbekannte Schreibweise".into()),
        };
        let interval = interval(self.number, quality, self.down)
            .ok_or("Diese Qualität gibt es bei diesem Intervall nicht.")?;
        Ok((
            TransposeOperation::Interval { interval, respell },
            format!("{adjective} {name} {direction}"),
        ))
    }
}

fn visible(pitch: WrittenPitch) -> bool {
    let alteration = pitch.alteration();
    alteration.denominator() == 1 && (-1..=1).contains(&alteration.numerator())
}

/// Grenzen der Klavieransicht. Der Kern selbst kennt sie nicht.
pub(super) fn check_view(
    plan: &TransposeCommand,
    operation: TransposeOperation,
    score: &Score,
) -> std::result::Result<(), TransposeIssue> {
    let mut chords: BTreeMap<_, Vec<WrittenPitch>> = BTreeMap::new();
    for change in plan.changes() {
        let (from, to) = change.shown();
        let issue = |cause: String, remedy: &str| TransposeIssue {
            measure: Some(change.measure),
            cause,
            remedy: remedy.into(),
        };
        if !(-21..=21).contains(&written_height(to)) {
            return Err(issue(
                format!(
                    "Aus {} würde {}. Die Ansicht reicht von C1 bis C7.",
                    pitch_name(from),
                    pitch_name(to)
                ),
                "Wähle ein kleineres Intervall oder die andere Richtung.",
            ));
        }
        if !visible(to) {
            let simple = match operation {
                TransposeOperation::Interval { interval, .. } => {
                    transpose_by_interval(from, interval)
                        .and_then(|p| {
                            let has = |s: &Staff| {
                                let own = &s.measures[change.measure].voices.voices;
                                own.iter().flatten().any(|e| e.id() == change.event_id)
                            };
                            let staff = score.staves().position(has).unwrap_or(0);
                            respell(
                                p,
                                key::alterations(score, staff, change.measure),
                                EnharmonicPreference::Key,
                            )
                        })
                        .ok()
                        .filter(|&p| visible(p))
                }
                TransposeOperation::Diatonic { .. } => None,
            };
            return Err(issue(
                format!(
                    "Aus {} würde {}. Die Ansicht zeigt nur einfache Vorzeichen.",
                    pitch_name(from),
                    pitch_name(to)
                ),
                &simple.map_or_else(
                    || "Wähle ein anderes Intervall.".to_owned(),
                    |p| {
                        format!(
                            "Wähle die Schreibweise „Einfach“, dann entsteht {}.",
                            pitch_name(p)
                        )
                    },
                ),
            ));
        }
        let chord = chords.entry(change.event_id).or_default();
        if let Some(other) = chord
            .iter()
            .find(|&&p| written_height(p) == written_height(to))
        {
            return Err(issue(
                format!(
                    "{} und {} lägen im selben Akkord auf einer Stufe.",
                    pitch_name(*other),
                    pitch_name(to)
                ),
                "Wähle die Schreibweise „Wie Intervall“.",
            ));
        }
        chord.push(to);
    }
    Ok(())
}

/// Ohne eigene Vorschau, wenn viele Stellen zusammen wandern.
pub(super) fn direct(session: &mut DocumentSession, mut params: Params) -> Result<()> {
    params.preview = true;
    let plan = run(session, &params)?;
    plan["token"]
        .as_str()
        .unwrap_or("")
        .clone_into(&mut params.token);
    params.preview = false;
    run(session, &params)?;
    Ok(())
}
pub(super) fn run(session: &mut DocumentSession, params: &Params) -> Result<Value> {
    let document = session.document();
    let revision = session.revision();
    let token = format!("{}:{}", document.id(), revision.get());
    if !params.preview && params.token != token {
        return Err(
            "Die Partitur hat sich seit der Vorschau geändert. Prüfe die Vorschau erneut.".into(),
        );
    }
    let (operation, name) = params.operation()?;
    let score = &document.scores[0];
    let grid = TickGrid::new(score)?;
    let staff = score
        .staff_at(params.lane.staff)
        .ok_or("Diese Notenzeile gibt es nicht.")?;
    if params.last < params.slot {
        return Err("Ungültiger Bereich".into());
    }
    let (first_bar, last_bar) = (
        grid.locate(params.slot)
            .map_err(|_| "Wähle zuerst eine Note oder einen Bereich.")?
            .0,
        grid.locate(params.last)?.0,
    );
    let mut events = Vec::new();
    let mut rests = 0;
    let mut end = params.last + 1;
    for bar in first_bar..=last_bar {
        for event in params.lane.at(staff, bar)? {
            let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
            if (params.slot..=params.last).contains(&at) {
                rests += usize::from(matches!(event.kind, EventKind::Rest(_)));
                events.push(event.id());
                end = end.max(at + grid.duration(event)?);
            }
        }
    }
    if events.is_empty() {
        return Err("Wähle zuerst eine Note oder einen Bereich.".into());
    }
    let planned = TransposeCommand::plan(score, &events, operation)
        .and_then(|plan| check_view(&plan, operation, score).map(|()| plan));
    let plan = match planned {
        Ok(plan) => plan,
        Err(issue) if params.preview => {
            return Ok(json!({"name":name,"problem":{
                "bar":issue.measure.map(|m| m + 1),"cause":issue.cause,"remedy":issue.remedy}}));
        }
        Err(issue) => return Err(format!("{} {}", issue.cause, issue.remedy).into()),
    };
    // Symbole gehören zum ganzen Instrument. Sie folgen seiner obersten Zeile,
    // damit eine Auswahl über mehrere Zeilen sie nur einmal versetzt.
    let part = score.instrument_at(params.lane.staff);
    let part = part.ok_or("Diese Notenzeile gibt es nicht.")?;
    let leads = part.staves.first().is_some_and(|s| s.id() == staff.id())
        && params.lane == Lane::from(params.lane.staff);
    let carried = match operation {
        TransposeOperation::Interval { interval, .. } if leads => {
            grip::carried(score, &grid, &[part.id()], params.slot..end, interval)?
        }
        _ => None,
    };
    if !params.preview {
        let mut steps: Vec<Box<dyn velin_command::EditCommand>> = vec![Box::new(plan)];
        if let Some((list, _)) = carried.filter(|_| params.symbols != Some(false)) {
            let own = velin_command::SetMarksCommand::new(score.id(), list);
            steps.push(Box::new(own));
        }
        let info = steps[0].metadata();
        let group = velin_command::CommandGroup::new(info, steps)?;
        session.execute_at(revision, Box::new(group))?;
        return Ok(Value::Null);
    }
    // Erster und letzter betroffener Einsatz als Vorher/Nachher-Beispiel.
    let changes = plan.changes();
    let example = |id: ObjectId| {
        let mut heads: Vec<_> = changes.iter().filter(|c| c.event_id == id).collect();
        heads.sort_by_key(|c| written_height(c.shown().0));
        let names = |pick: fn(&velin_command::PitchChange) -> WrittenPitch| {
            heads
                .iter()
                .map(|c| pitch_name(pick(c)))
                .collect::<Vec<_>>()
                .join("  ")
        };
        json!({"bar":heads[0].measure + 1,"before":names(|c| c.shown().0),"after":names(|c| c.shown().1)})
    };
    let (first, last) = (changes[0].event_id, changes[changes.len() - 1].event_id);
    let mut examples = vec![example(first)];
    if last != first {
        examples.push(example(last));
    }
    Ok(json!({"token":token,"name":name,"examples":examples,
        "events":events.len() - rests,"heads":changes.len(),"rests":rests,
        "symbols":carried.map_or(0, |c| c.1)}))
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = TickGrid::EIGHTH;

    fn insert(
        e: &mut Editor,
        staff: usize,
        slot: usize,
        pitch: Option<i8>,
        alter: i8,
    ) -> Result<()> {
        e.edit(Request::Insert(notes::Insert {
            stroke: None,
            push: false,
            triplet: false,
            tuplet: None,
            lane: staff.into(),
            slot,
            pitch,
            alter: Some(alter),
            length: -2,
            dotted: 0,
        }))
    }
    fn send(e: &mut Editor, command: Value) -> Value {
        e.request(command.to_string().as_bytes())
    }
    fn with(mut command: Value, key: &str, value: Value) -> Value {
        command[key] = value;
        command
    }
    fn request(slot: usize, last: usize, number: u8, quality: &str) -> Value {
        json!({"op":"transpose","staff":0,"slot":slot,"last":last,"number":number,"quality":quality,"preview":true})
    }
    /// Vorschau, Übernahme mit deren Kennung, neuer Stand.
    fn apply(e: &mut Editor, command: Value) -> Value {
        let preview = send(e, command.clone());
        assert!(preview["token"].is_string(), "{preview}");
        let command = with(
            with(command, "preview", json!(false)),
            "token",
            preview["token"].clone(),
        );
        let state = send(e, command);
        assert!(state["error"].is_null(), "{state}");
        state
    }
    fn midi(e: &Editor) -> Result<Vec<u8>> {
        let score = &e.session.document().scores[0];
        let plan = velin_playback::Timeline::piano(score, 0, 1., None)?;
        Ok(plan.notes.iter().map(|n| n.midi).collect())
    }

    #[test]
    fn chord_preview_apply_history_playback_and_file() -> Result<()> {
        let mut e = Editor::new()?;
        for pitch in [0, 2, 4] {
            insert(&mut e, 0, 0, Some(pitch), 0)?;
        }
        insert(&mut e, 0, 2 * E, None, 0)?;
        insert(&mut e, 0, 4 * E, Some(0), 0)?;
        insert(&mut e, 1, 0, Some(-14), 0)?;
        expression::command(&mut e.session, 0, 0, None, "mf")?;
        e.session.mark_saved();
        let before = e.session.document().clone();
        let (revision, undo) = (e.session.revision(), e.session.undo_len());
        let command = request(0, 0, 2, "major");
        let preview = send(&mut e, command.clone());
        assert_eq!(preview["name"], "Große Sekunde aufwärts");
        assert_eq!(
            preview["examples"],
            json!([{"bar":1,"before":"C4  E4  G4","after":"D4  F♯4  A4"}])
        );
        assert_eq!(
            (&preview["events"], &preview["heads"]),
            (&json!(1), &json!(3))
        );
        assert_eq!(e.session.document(), &before);
        assert_eq!(
            (e.session.revision(), e.session.undo_len()),
            (revision, undo)
        );
        assert!(!e.session.is_dirty());

        let state = apply(&mut e, command);
        assert_eq!(state["events"][0]["pitches"], json!([1, 3, 5]));
        assert_eq!(state["events"][0]["alterations"], json!([0, 1, 0]));
        assert_eq!(e.session.undo_len(), undo + 1);
        assert_eq!(midi(&e)?, [36, 62, 66, 69, 60]);
        let after = e.session.document().clone();
        // Außer den Tonhöhen des Akkords ist alles unverändert.
        let mut reverted = after.clone();
        reverted.scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0][0]
            .kind = before.scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0][0]
            .kind
            .clone();
        assert_eq!(reverted, before);
        let ids = |d: &Document| match &d.scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0][0]
            .kind
        {
            EventKind::Chord { heads } => heads.iter().map(NoteHead::id).collect::<Vec<_>>(),
            EventKind::Rest(_) => Vec::new(),
        };
        assert_eq!(ids(&after), ids(&before));
        e.edit(Request::Undo)?;
        assert_eq!(e.session.document(), &before);
        assert!(!e.session.is_dirty());
        e.edit(Request::Redo)?;
        assert_eq!(e.session.document(), &after);

        let path = std::env::temp_dir().join(format!("{}.velin", id()?));
        e.edit(Request::Save { path: path.clone() })?;
        e.edit(Request::New)?;
        e.edit(Request::Open { path: path.clone() })?;
        std::fs::remove_file(path)?;
        assert_eq!(e.session.document(), &after);
        Ok(())
    }

    #[test]
    fn diatonic_step_and_descent_across_the_octave() -> Result<()> {
        let mut e = Editor::new()?;
        for (slot, pitch) in [(0, 2), (2 * E, 0), (4 * E, 6)] {
            insert(&mut e, 0, slot, Some(pitch), 0)?;
        }
        let state = apply(&mut e, with(request(0, 0, 2, ""), "diatonic", json!(true)));
        assert_eq!(state["events"][0]["pitches"], json!([3]));
        assert_eq!(state["events"][0]["alterations"], json!([0]));
        // C4 und H4 eine kleine Sekunde abwärts ergeben H3 und Ais4.
        let down = with(request(2 * E, 4 * E, 2, "minor"), "down", json!(true));
        let preview = send(&mut e, down.clone());
        assert_eq!(preview["examples"][0]["after"], "H3");
        assert_eq!(preview["examples"][1]["after"], "A♯4");
        let flats = with(down.clone(), "spelling", json!("flats"));
        assert_eq!(send(&mut e, flats)["examples"][1]["after"], "B4");
        let state = apply(&mut e, down);
        assert_eq!(state["events"][1]["pitches"], json!([-1]));
        assert_eq!(midi(&e)?, [65, 59, 70]);
        Ok(())
    }

    #[test]
    fn range_across_the_page_break_leaves_everything_else() -> Result<()> {
        let mut e = Editor::create(20, "4/4", "Seiten", &["piano".into()])?;
        for (staff, slot, pitch) in [
            (0, 124, Some(0)),
            (0, 126, Some(6)),
            (0, 128, None),
            (0, 130, Some(3)),
            (0, 132, Some(4)),
            (1, 126, Some(-7)),
            (1, 130, Some(-5)),
        ] {
            insert(&mut e, staff, slot * E, pitch, 0)?;
        }
        let before = e.snapshot()?;
        let command = request(126 * E, 130 * E, 3, "minor");
        let preview = send(&mut e, command.clone());
        assert_eq!(
            (&preview["heads"], &preview["rests"]),
            (&json!(2), &json!(1))
        );
        assert_eq!(
            preview["examples"][0],
            json!({"bar":16,"before":"H4","after":"D5"})
        );
        assert_eq!(
            preview["examples"][1],
            json!({"bar":17,"before":"F4","after":"A♭4"})
        );
        let state = apply(&mut e, command);
        for (i, event) in state["events"]
            .as_array()
            .ok_or("Ereignisse")?
            .iter()
            .enumerate()
        {
            let old = &before["events"][i];
            if i == 1 || i == 3 {
                for key in ["slot", "ticks", "dotted", "staff"] {
                    assert_eq!(event[key], old[key]);
                }
                assert_ne!(event["pitches"], old["pitches"]);
            } else {
                assert_eq!(event, old);
            }
        }
        Ok(())
    }

    #[test]
    fn outdated_previews_and_view_limits_change_nothing() -> Result<()> {
        let mut e = Editor::new()?;
        insert(&mut e, 0, 0, Some(0), 0)?;
        insert(&mut e, 0, 8 * E, Some(6), 1)?;
        insert(&mut e, 0, 16 * E, Some(20), 0)?;
        insert(&mut e, 0, 24 * E, None, 0)?;
        insert(&mut e, 0, 32 * E, Some(0), 0)?;
        insert(&mut e, 0, 32 * E, Some(1), -1)?;
        let before = e.session.document().clone();
        let revision = e.session.revision();
        // Doppelkreuz: gesamter Bereich abgelehnt, Takt und Ausweg benannt.
        let sharp = request(0, 8 * E, 2, "major");
        let problem = send(&mut e, sharp.clone())["problem"].clone();
        assert_eq!(problem["bar"], 2);
        assert!(
            problem["cause"]
                .as_str()
                .ok_or("Ursache")?
                .contains("H♯4 würde C♯♯5")
        );
        assert!(
            problem["remedy"]
                .as_str()
                .ok_or("Ausweg")?
                .contains("entsteht D5")
        );
        let simple = with(sharp, "spelling", json!("simple"));
        assert_eq!(send(&mut e, simple)["examples"][1]["after"], "D5");
        assert_eq!(
            send(&mut e, request(16 * E, 16 * E, 3, "major"))["problem"]["bar"],
            3
        );
        assert!(send(&mut e, request(24 * E, 24 * E, 3, "major"))["problem"]["cause"].is_string());
        // C4 und Des4 fielen bei freier Schreibweise auf eine Stufe.
        let close = with(
            request(32 * E, 32 * E, 2, "major"),
            "spelling",
            json!("simple"),
        );
        assert_eq!(send(&mut e, close)["problem"]["bar"], 5);
        for bad in [
            request(E, E, 2, "major"),
            request(999 * E, 999 * E, 2, "major"),
            request(0, 0, 3, "perfect"),
            request(0, 0, 9, "major"),
            with(request(0, 0, 1, ""), "diatonic", json!(true)),
            with(request(0, 0, 2, "major"), "preview", json!(false)),
        ] {
            assert!(send(&mut e, bad)["error"].is_string());
        }
        assert_eq!(e.session.document(), &before);
        assert_eq!(e.session.revision(), revision);

        let good = request(0, 0, 2, "major");
        let token = send(&mut e, good.clone())["token"].clone();
        let commit = with(with(good, "preview", json!(false)), "token", token);
        insert(&mut e, 0, 40 * E, Some(0), 0)?;
        let current = e.session.document().clone();
        assert!(send(&mut e, commit.clone())["error"].is_string());
        assert_eq!(e.session.document(), &current);
        // Ein anderes Dokument darf dieselbe Revisionsnummer tragen.
        let mut other = Editor::new()?;
        for slot in [0, 2, 4, 6, 8, 10].map(|slot| slot * E) {
            insert(&mut other, 0, slot, Some(0), 0)?;
        }
        assert_eq!(other.session.revision(), revision);
        assert!(send(&mut other, commit)["error"].is_string());
        Ok(())
    }

    #[test]
    fn a_full_length_hand_moves_in_one_step() -> Result<()> {
        let mut e = Editor::create(256, "4/4", "Lang", &["piano".into()])?;
        for slot in (0..2048 * E).step_by(2 * E) {
            insert(&mut e, 0, slot, Some((slot / (2 * E) % 7) as i8), 0)?;
        }
        let before = e.session.document().clone();
        let started = std::time::Instant::now();
        let command = request(0, 2046 * E, 5, "perfect");
        let preview = send(&mut e, command.clone());
        let previewed = started.elapsed();
        assert_eq!(preview["heads"], 1024);
        let state = apply(&mut e, command);
        println!(
            "Vorschau {previewed:?}, Vorschau und Übernahme {:?}",
            started.elapsed()
        );
        assert_eq!(state["events"][3]["alterations"], json!([0]));
        e.edit(Request::Undo)?;
        assert_eq!(e.session.document(), &before);
        Ok(())
    }
}
