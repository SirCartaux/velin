//! Echtzeitaufnahme. Das Fenster sammelt gespielte Töne mit ihrer Stelle in
//! der Partitur, hier werden sie gerastert und als ein Schritt geschrieben.
use super::*;
use std::collections::BTreeMap;
use velin_command::DocumentSession;

/// Takte, die der Klick über das Ende des Stücks hinaus weiterzählt.
const BEYOND: usize = 64;

#[derive(Deserialize)]
pub(super) struct Take {
    #[serde(flatten)]
    lane: Lane,
    /// Beginn der Aufnahme.
    slot: usize,
    /// Kleinster Wert in Ticks.
    step: usize,
    /// Taste, Beginn und Ende in Ticks.
    tones: Vec<(u8, f64, f64)>,
    #[serde(default)]
    spelling: String,
    /// Ersetzt die zuletzt geschriebene Fassung derselben Aufnahme.
    #[serde(default)]
    again: bool,
}
/// Gleichzeitig beginnende Tasten mit gerasterter Lage.
#[derive(Debug, PartialEq, Eq)]
struct Group {
    from: usize,
    to: usize,
    keys: Vec<u8>,
}
/// Legt Töne auf das Raster ihres Takts. `bounds` nennt alle Taktgrenzen,
/// dahinter geht es mit der Länge des letzten Takts weiter.
fn quantize(take: &Take, bounds: &[usize]) -> Vec<Group> {
    let step = take.step as f64;
    let last = bounds.len() - 1;
    let round = |time: f64| -> usize {
        let i = bounds.partition_point(|b| *b as f64 <= time).max(1) - 1;
        let start = if i < last {
            bounds[i] as f64
        } else {
            let long = (bounds[last] - bounds[last - 1]) as f64;
            let over = ((time - bounds[last] as f64) / long).floor();
            bounds[last] as f64 + over * long
        };
        (start + ((time - start) / step).round() * step) as usize
    };
    let mut groups: BTreeMap<usize, (f64, usize, Vec<u8>)> = BTreeMap::new();
    for &(key, from, to) in &take.tones {
        let start = round(from).max(take.slot);
        let end = round(to).max(start + take.step);
        let own = groups.entry(start).or_insert((0., end, Vec::new()));
        own.0 = own.0.max(to - from);
        own.1 = own.1.max(end);
        own.2.push(key);
    }
    let starts: Vec<_> = groups.keys().copied().collect();
    let groups = groups.into_iter().enumerate();
    let groups = groups.map(|(i, (from, (long, end, mut keys)))| {
        keys.sort_unstable();
        keys.dedup();
        let to = match starts.get(i + 1).copied() {
            // Ein leicht zu früh gelöster Ton reicht bis zum nächsten.
            Some(next) if end >= next => next,
            Some(next) if next - end <= take.step && 2. * long >= (next - from) as f64 => next,
            _ => end,
        };
        Group { from, to, keys }
    });
    groups.collect()
}
/// Größter einfacher Wert, der in `ticks` passt, für Schläge.
fn value_in(ticks: usize) -> (i8, usize) {
    let all = (-6..=-2).rev().filter_map(|length| {
        let own = TickGrid::value(length, 0).ok()?;
        (own <= ticks).then_some((length, own))
    });
    all.max_by_key(|v| v.1).unwrap_or((-6, 0))
}
impl Editor {
    pub(super) fn record(&mut self, take: &Take) -> Result<()> {
        if take.step == 0 || !(4 * take.step).is_multiple_of(TickGrid::WHOLE / 16) {
            return Err("Dieses Raster gibt es nicht.".into());
        }
        let bad = |t: &(u8, f64, f64)| t.0 > 127 || !(t.1.is_finite() && t.2.is_finite());
        if take.tones.is_empty() || take.tones.iter().any(bad) {
            return Err("Die Aufnahme enthält noch keine Töne.".into());
        }
        let undone = take.again && self.taken == Some(self.session.revision().get());
        if undone {
            self.session.undo()?;
        }
        self.taken = None;
        let done = self.write_take(take);
        if done.is_err() && undone {
            self.session.redo()?;
        }
        // Auch die vorige Fassung bleibt ersetzbar.
        if done.is_ok() || undone {
            self.taken = Some(self.session.revision().get());
        }
        done
    }
    fn write_take(&mut self, take: &Take) -> Result<()> {
        let score = &self.session.document().scores[0];
        let bounds = TickGrid::new(score)?.bounds().to_vec();
        let drums = score.instrument_at(take.lane.staff);
        let drums = drums.is_some_and(|i| i.kit.is_some());
        let groups = quantize(take, &bounds);
        let end = groups.iter().map(|g| g.to).max().unwrap_or(take.slot);
        self.at_once("Aufnahme", |editor| {
            let last = bounds.len() - 1;
            if end > bounds[last] {
                let long = bounds[last] - bounds[last - 1];
                editor.edit(Request::Extend {
                    after: last - 1,
                    count: (end - bounds[last]).div_ceil(long),
                    before: false,
                })?;
            }
            if drums {
                // Schläge kommen zu denen dazu, die schon dastehen.
                for (i, group) in groups.iter().enumerate() {
                    let next = groups.get(i + 1).map_or(usize::MAX, |g| g.from);
                    let beat = group.from + TickGrid::WHOLE / 4;
                    let own = (next.min(beat) - group.from).min(group.to - group.from);
                    let strike = kit::Strike::of(
                        take.lane.staff,
                        group.from,
                        value_in(own.max(take.step)).0,
                        group.keys.clone(),
                    );
                    notes::strike(&mut editor.session, &strike)?;
                }
                return Ok(());
            }
            // Nur die eigene Stimme weicht, Dynamik und Texte bleiben.
            let voices = (0..Lane::VOICES).filter(|v| *v != take.lane.voice);
            let mut keep: std::collections::BTreeSet<String> =
                voices.map(|v| format!("voice{}", v + 1)).collect();
            keep.extend(["dynamic", "chord", "text"].map(String::from));
            editor.empty(take.lane.staff, 1, (take.slot, end), &keep)?;
            notes::write_played(
                &mut editor.session,
                take.lane,
                &take.spelling,
                groups.iter().map(|g| (g.from, g.to, &g.keys[..])),
            )
        })
    }
    /// Klingt sofort im laufenden Spieler, Schläge mit ihrem eigenen Ton.
    pub(super) fn press(&self, staff: usize, key: u8, velocity: u8) -> Result<()> {
        let score = &self.session.document().scores[0];
        let mut from = 0;
        for (i, own) in score.instruments.iter().enumerate() {
            from += own.staves.len();
            if staff >= from {
                continue;
            }
            let stroke = own.kit.as_ref().map(|kit| {
                let own = kit.strokes.iter().find(|s| s.trigger == Some(key));
                own.map(|s| s.key)
            });
            if let Some(key) = stroke.unwrap_or(Some(key)) {
                self.desk.borrow().press(i as u16, key, velocity);
            }
            return Ok(());
        }
        Err("Diese Notenzeile gibt es nicht.".into())
    }
    /// Klick und Begleitung einer Aufnahme: jeder Takt einmal, bis zum Ende.
    pub(super) fn along(
        &self,
        score: &velin_model::Score,
        start: usize,
        speed: f64,
    ) -> std::result::Result<velin_playback::Timeline, &'static str> {
        let end = TickGrid::new(score).map(|g| g.end())?;
        let options = velin_playback::Options {
            stop: Some(end),
            cycle: false,
            blank: true,
            ..self.transport.options(true, false)
        };
        velin_playback::Timeline::play(score, start, speed, options)
    }
    /// Die Partitur, zu der aufgenommen wird: ohne die Stimme, die gerade
    /// entsteht, und mit leeren Takten hinter dem Ende.
    pub(super) fn backing(&self, lane: Lane) -> Result<velin_model::Document> {
        let mut document = self.session.document().clone();
        let score = &mut document.scores[0];
        let drums = score.instrument_at(lane.staff);
        let drums = drums.is_some_and(|i| i.kit.is_some());
        let id = score
            .staff_at(lane.staff)
            .ok_or("Diese Notenzeile gibt es nicht.")?
            .id();
        if !drums {
            let mut gone = std::collections::BTreeSet::new();
            let staves = score.instruments.iter_mut().flat_map(|i| &mut i.staves);
            for measure in staves
                .filter(|s| s.id() == id)
                .flat_map(|s| &mut s.measures)
            {
                let Some(events) = measure.voices.voices.get_mut(lane.voice) else {
                    continue;
                };
                for event in events.drain(..) {
                    gone.insert(event.id());
                    if let EventKind::Chord { heads } = &event.kind {
                        gone.extend(heads.iter().map(NoteHead::id));
                    }
                }
            }
            score.marks.retain(|m| match m.anchor {
                MarkAnchor::Event { event_id } => !gone.contains(&event_id),
                MarkAnchor::Head { head_id } => !gone.contains(&head_id),
                MarkAnchor::TwoHeads { first, second } => {
                    !gone.contains(&first) && !gone.contains(&second)
                }
                MarkAnchor::EventRange { first, last } => {
                    !gone.contains(&first) && !gone.contains(&last)
                }
                _ => true,
            });
        }
        let last = document.scores[0].measures.len();
        let count = BEYOND.min(MAX_BARS - last);
        let mut editor = Self::around(DocumentSession::new(document)?, None);
        if count > 0 {
            editor.edit(Request::Extend {
                after: last - 1,
                count,
                before: false,
            })?;
        }
        Ok(editor.session.document().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const Q: usize = TickGrid::WHOLE / 4;
    const BAR: usize = 4 * Q;

    fn ok(e: &mut Editor, command: &Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn piece(count: usize, part: &str) -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            &json!({"op":"create","count":count,"meter":"4/4","title":"Aufnahme","ensemble":[part]}),
        );
        e
    }
    /// Beginn, Dauer und Höhen aller Einsätze einer Stimme.
    fn events(state: &Value, voice: usize) -> Vec<(usize, usize, Value)> {
        let all = state["events"].as_array().unwrap().iter();
        let own = all.filter(|e| e["voice"] == voice && e["staff"] == 0);
        let number = |v: &Value| v.as_u64().unwrap() as usize;
        own.map(|e| {
            (
                number(&e["slot"]),
                number(&e["ticks"]),
                e["pitches"].clone(),
            )
        })
        .collect()
    }
    /// Zeit in Vierteln als Lage im Stück.
    fn at(quarters: f64) -> f64 {
        quarters * Q as f64
    }

    fn along(e: &Editor) -> velin_playback::Timeline {
        let own = e.backing(0.into()).unwrap();
        e.along(&own.scores[0], 0, 1.).unwrap()
    }

    /// MS-035: vier Töne ungefähr zum Klick werden vier Viertel.
    #[test]
    fn ms035_playing_to_the_click_gives_quarters() {
        let mut e = piece(4, "flute");
        let tones = json!([
            [60, at(-0.04), at(0.7)],
            [62, at(1.06), at(1.98)],
            [64, at(1.95), at(2.6)],
            [65, at(3.1), at(4.05)]
        ]);
        let state = ok(
            &mut e,
            &json!({"op":"take","staff":0,"slot":0,"step":Q,"tones":tones}),
        );
        let own: Vec<_> = (0..4).map(|i| (i * Q, Q, json!([i]))).collect();
        assert_eq!(events(&state, 0), own);
        assert_eq!(state["bars"][0]["numerator"], 4);
        let back = ok(&mut e, &json!({"op":"undo"}));
        assert!(events(&back, 0).is_empty());
    }
    /// Jede weitere Fassung ersetzt die vorige und bleibt ein Schritt.
    #[test]
    fn a_growing_take_stays_one_step() {
        let mut e = piece(1, "flute");
        for i in 0..4 {
            ok(
                &mut e,
                &json!({"op":"insert","staff":0,"slot":i * Q,"pitch":7,"length":-2}),
            );
        }
        ok(
            &mut e,
            &json!({"op":"expression","staff":0,"slot":0,"text":"f"}),
        );
        let before = ok(&mut e, &json!({"op":"state"}));
        let tone = |key: u8, from: f64, to: f64| json!([key, at(from), at(to)]);
        let take = |tones: Vec<Value>, again: bool| json!({"op":"take","staff":0,"slot":Q,"step":Q / 4,"tones":tones,"again":again});
        let first = vec![tone(60, 1., 1.45)];
        let state = ok(&mut e, &take(first.clone(), false));
        assert_eq!(
            events(&state, 0),
            [
                (0, Q, json!([7])),
                (Q, Q / 2, json!([0])),
                (2 * Q, Q, json!([7])),
                (3 * Q, Q, json!([7]))
            ]
        );
        // Ein Akkord über den Taktstrich hinaus hängt Takte an.
        let more = [first, vec![tone(64, 3.02, 9.), tone(67, 2.98, 8.9)]].concat();
        let state = ok(&mut e, &take(more, true));
        assert_eq!(state["bars"].as_array().unwrap().len(), 3);
        let own = events(&state, 0);
        assert_eq!(own[2], (3 * Q, Q, json!([2, 4])));
        assert_eq!(own[3], (BAR, BAR, json!([2, 4])));
        assert_eq!(own[4], (2 * BAR, Q, json!([2, 4])));
        assert!(state["events"][2]["tied"] == true && state["events"][3]["tied"] == true);
        assert_eq!(state["marks"].as_array().unwrap().len(), 1);
        let back = ok(&mut e, &json!({"op":"undo"}));
        assert_eq!(
            (&back["events"], &back["bars"]),
            (&before["events"], &before["bars"])
        );
        // Nach dem Rückgängig beginnt eine neue Aufnahme, nichts davor weicht.
        ok(&mut e, &take(vec![tone(60, 1., 2.)], true));
        let back = ok(&mut e, &json!({"op":"undo"}));
        assert_eq!(back["events"], before["events"]);
    }
    /// Kurze Töne lassen Pausen, knapp gelöste nicht.
    #[test]
    fn short_tones_leave_rests() {
        let take = Take {
            lane: 0.into(),
            slot: 0,
            step: Q / 2,
            tones: vec![
                (60, at(0.), at(0.4)),
                (62, at(1.), at(1.6)),
                (64, at(2.), at(2.2)),
                (65, at(4.6), at(5.4)),
            ],
            spelling: String::new(),
            again: false,
        };
        let own = quantize(&take, &[0, BAR]);
        let spans: Vec<_> = own.iter().map(|g| (g.from, g.to)).collect();
        let half = Q / 2;
        assert_eq!(
            spans,
            [
                (0, half),
                (Q, 2 * Q),
                (2 * Q, 2 * Q + half),
                (BAR + half, BAR + 3 * half)
            ]
        );
    }
    /// Schläge kommen hinzu, ohne vorhandene zu löschen.
    #[test]
    fn drums_are_layered() {
        let mut e = piece(2, "drumset");
        for i in 0..4 {
            ok(
                &mut e,
                &json!({"op":"strike","staff":0,"slot":i * Q,"length":-2,"midi":[36]}),
            );
        }
        let tones = json!([
            [42, at(0.), at(0.1)],
            [42, at(0.5), at(0.6)],
            [42, at(1.), at(1.1)]
        ]);
        let state = ok(
            &mut e,
            &json!({"op":"take","staff":0,"slot":0,"step":Q / 2,"tones":tones}),
        );
        assert_eq!(state["events"].as_array().unwrap().len(), 7);
        let own = events(&state, 0);
        assert_eq!(own.iter().map(|e| e.0).collect::<Vec<_>>(), [0, Q / 2, Q]);
    }
    /// Beim Aufnehmen läuft der Klick auch in leeren Takten und hinter dem
    /// Ende weiter, die entstehende Stimme schweigt.
    #[test]
    fn the_click_runs_past_the_end() {
        let mut e = piece(1, "piano");
        ok(
            &mut e,
            &json!({"op":"insert","staff":0,"slot":0,"pitch":7,"length":0}),
        );
        ok(
            &mut e,
            &json!({"op":"insert","staff":1,"slot":0,"pitch":-7,"length":0}),
        );
        ok(
            &mut e,
            &json!({"op":"transport","click":true,"count":1,"record":true,"staff":0,"voice":0}),
        );
        let line = along(&e);
        assert_eq!(line.notes.iter().map(|n| n.midi).collect::<Vec<_>>(), [48]);
        assert_eq!(line.clicks.len(), 4 * (1 + 1 + BEYOND));
        // Auch ein ganz leeres Stück lässt sich bespielen.
        let mut e = piece(1, "flute");
        ok(
            &mut e,
            &json!({"op":"transport","click":true,"record":true,"staff":0,"voice":0}),
        );
        assert_eq!(along(&e).clicks.len(), 4 * (1 + BEYOND));
        assert!(e.player(0, 1., None, false, Guests::default()).is_some());
    }
}
