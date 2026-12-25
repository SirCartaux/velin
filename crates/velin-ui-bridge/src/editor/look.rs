//! Aussehen einzelner Noten: Kopf, Hals, Balken, Vorzeichen, Farbe und
//! Sichtbarkeit. Klang und Dauer ändern sich dabei nicht.
use super::notes::{Place, Work, run};
use super::*;
use std::collections::HashMap;
use velin_layout::{Beam, Entry, Face, Show};
use velin_model::FanLook;
use velin_model::{
    BeamLook, Dots, EventLook, HeadLook, NoteValue, PlaybackMode, SignLook, SlashLook, StemLook,
};

#[derive(Deserialize)]
pub(super) struct Change {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    #[serde(default)]
    last: usize,
    /// Nur dieser Kopf, sonst ganze Akkorde.
    pitch: Option<i8>,
    #[serde(flatten)]
    step: Step,
    /// Gezeigte Halsrichtung je Einsatz, oben ist wahr.
    #[serde(skip)]
    ups: HashMap<usize, bool>,
}
impl Change {
    /// Bereich, dessen Halsrichtung gebraucht wird.
    pub(super) fn turns(&self) -> Option<(Lane, usize, usize)> {
        let own = matches!(self.step, Step::Turn);
        own.then_some((self.lane, self.slot, self.last.max(self.slot)))
    }
    pub(super) fn standing(mut self, ups: HashMap<usize, bool>) -> Self {
        self.ups = ups;
        self
    }
}
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Step {
    Head {
        shape: Option<StrokeHead>,
    },
    Stem {
        stem: StemLook,
    },
    /// Hals auf die andere Seite, unter einem Balken alle zusammen.
    Turn,
    /// Länge des Halses in halben Linienabständen, 0 nimmt sie zurück.
    Length {
        by: i8,
    },
    Beam {
        beam: BeamLook,
    },
    /// Anstieg in halben Linienabständen, ohne Angabe nach den Noten.
    Tilt {
        tilt: Option<i8>,
    },
    Fan {
        fan: FanLook,
    },
    /// Köpfe auf die Zeile darüber (−1), darunter (1) oder zurück (0).
    Staff {
        to: i8,
    },
    Sign {
        sign: SignLook,
    },
    /// Farbe als #rrggbb, ohne Angabe die des Blatts.
    Color {
        color: Option<String>,
    },
    /// Jede Tonklasse bekommt ihre Farbe.
    Classes,
    Flip,
    Hide,
    Slash {
        slash: SlashLook,
    },
    /// Alles zurück auf Automatik.
    Reset,
}

/// Zwölf Farben im Quintenzirkel, Nachbarn klingen verwandt.
fn class_color(semitone: i64) -> [u8; 3] {
    const RING: [[u8; 3]; 12] = [
        [214, 48, 49],
        [225, 102, 28],
        [201, 138, 4],
        [140, 150, 12],
        [76, 153, 36],
        [15, 145, 92],
        [8, 145, 150],
        [10, 126, 190],
        [44, 91, 209],
        [98, 68, 205],
        [150, 52, 190],
        [196, 42, 128],
    ];
    RING[usize::try_from((semitone * 7).rem_euclid(12)).unwrap_or(0)]
}
pub(super) fn color(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#').filter(|d| d.len() == 6)?;
    let part = |i: usize| u8::from_str_radix(digits.get(i..i + 2)?, 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}
pub(super) fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}
pub(super) fn face(shape: StrokeHead) -> Face {
    match shape {
        StrokeHead::Oval => Face::Oval,
        StrokeHead::Cross => Face::Cross,
        StrokeHead::Circled => Face::Circled,
        StrokeHead::Diamond => Face::Diamond,
        StrokeHead::Triangle => Face::Triangle,
        StrokeHead::Slash => Face::Slash,
        StrokeHead::Mensural => Face::Mensural,
        StrokeHead::Empty => Face::Empty,
    }
}

pub(super) fn apply(session: &mut DocumentSession, wanted: &Change) -> Result<()> {
    let names = (
        "note-look",
        "Notenbild ändern",
        "Das Aussehen der Auswahl kann nicht geändert werden.",
    );
    let color = match &wanted.step {
        Step::Color { color: Some(text) } => {
            Some(color(text).ok_or("Gib eine Farbe wie #2c5bd1 an.")?)
        }
        _ => None,
    };
    run(session, names, |work| {
        if let Step::Slash {
            slash: SlashLook::Beat,
        } = wanted.step
            && fill(work, wanted)?
        {
            return Ok(());
        }
        let (first, last) = (wanted.slot, wanted.last.max(wanted.slot));
        let mut targets = Vec::new();
        for bar in work.grid.locate(first)?.0..=work.grid.locate(last)?.0 {
            for (start, _, event) in work.spans(wanted.lane, bar)? {
                if (first..=last).contains(&start) && matches!(event.kind, EventKind::Chord { .. })
                {
                    targets.push((bar, event.id()));
                }
            }
        }
        if targets.is_empty() {
            return Err("Wähle zuerst Noten aus.".into());
        }
        match wanted.step {
            // Form und Neigung gehören dem ganzen Balken.
            Step::Tilt { .. } | Step::Fan { .. } | Step::Turn => {
                let single = targets.clone();
                let mut groups = beams::whole(work.score, &work.grid, wanted.lane)?;
                let meant = |id: &ObjectId| targets.iter().any(|t| t.1 == *id);
                groups.retain(|g| g.len() > 1 && g.iter().any(meant));
                let mut all = Vec::new();
                // Ein Balken reicht höchstens einen Takt weiter.
                let bars = work.grid.locate(first)?.0.saturating_sub(1)
                    ..=(work.grid.locate(last)?.0 + 1).min(work.score.measures.len() - 1);
                for bar in bars {
                    let own = work.spans(wanted.lane, bar)?.into_iter();
                    let own = own.map(|s| s.2.id());
                    let own = own.filter(|id| groups.iter().any(|g| g.contains(id)));
                    all.extend(own.map(|id| (bar, id)));
                }
                if matches!(wanted.step, Step::Turn) {
                    let more = single.into_iter().filter(|t| !all.contains(t));
                    let more: Vec<_> = more.collect();
                    all.extend(more);
                }
                if all.is_empty() {
                    return Err("Wähle Noten unter einem Balken.".into());
                }
                targets = all;
            }
            Step::Staff { to } if to != 0 => {
                let message = "Dieses Instrument hat dort keine Zeile.";
                let staff = wanted.lane.staff;
                let other = staff.checked_add_signed(isize::from(to.signum()));
                let mut at = 0;
                let home = work.score.instruments.iter().any(|i| {
                    let own = at..at + i.staves.len();
                    at = own.end;
                    own.contains(&staff) && other.is_some_and(|o| own.contains(&o))
                });
                if !home || work.kit(wanted.lane).is_some() {
                    return Err(message.into());
                }
            }
            _ => {}
        }
        let concerts: Vec<_> = targets
            .iter()
            .map(|t| work.concert(wanted.lane, work.grid.bounds()[t.0]))
            .collect();
        let meant = |concert, head: &NoteHead| {
            wanted
                .pitch
                .is_none_or(|p| height(concert, head) == i32::from(p))
        };
        // Umschalter gelten erst dann als an, wenn sie überall an sind.
        let mut all = true;
        for (&(bar, id), &concert) in targets.iter().zip(&concerts) {
            for event in work.edit.events(wanted.lane, bar)? {
                if event.id() != id {
                    continue;
                }
                let EventKind::Chord { heads } = &event.kind else {
                    continue;
                };
                all &= match wanted.step {
                    Step::Hide => event.look.hidden,
                    Step::Flip => heads
                        .iter()
                        .filter(|h| meant(concert, h))
                        .all(|h| h.look.flipped),
                    _ => true,
                };
            }
        }
        let mut found = false;
        for (&(bar, id), &concert) in targets.iter().zip(&concerts) {
            let events = work.edit.events_mut(wanted.lane, bar)?;
            let Some(event) = events.iter_mut().find(|e| e.id() == id) else {
                continue;
            };
            let slashed = event.look.slash != SlashLook::None;
            let start = work.grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
            let look = &mut event.look;
            match wanted.step {
                Step::Stem { stem } => look.stem = stem,
                Step::Turn if look.stem == StemLook::None => {}
                Step::Turn => {
                    look.stem = match wanted.ups.get(&start) {
                        Some(true) => StemLook::Down,
                        _ => StemLook::Up,
                    };
                }
                Step::Length { by: 0 } => look.longer = 0,
                Step::Length { by } => {
                    look.longer = look.longer.saturating_add(by).clamp(-5, 16);
                }
                Step::Beam { beam } => look.beam = beam,
                Step::Tilt { tilt } => look.tilt = tilt.map(|t| t.clamp(-16, 16)),
                Step::Fan { fan } => look.fan = fan,
                Step::Staff { to } => {
                    if to != 0 && !event.grace.is_empty() {
                        return Err("Noten mit Vorschlägen bleiben auf ihrer Zeile.".into());
                    }
                    look.staff = to.signum();
                }
                Step::Hide => look.hidden = !all,
                Step::Slash { slash } => look.slash = slash,
                Step::Reset => *look = EventLook::default(),
                _ => {}
            }
            // Schrägstriche deuten nur an, was die Begleitung spielt.
            let slash = event.look.slash != SlashLook::None;
            if slash != slashed {
                event.playback = if slash {
                    PlaybackMode::Off
                } else {
                    PlaybackMode::Auto
                };
            }
            let EventKind::Chord { heads } = &mut event.kind else {
                continue;
            };
            for head in heads.iter_mut().filter(|h| meant(concert, h)) {
                found = true;
                let look = &mut head.look;
                match wanted.step {
                    Step::Head { shape } => look.shape = shape,
                    Step::Sign { sign } => look.sign = sign,
                    Step::Color { .. } => look.color = color,
                    Step::Classes => {
                        let semitone = head.sounding.semitones();
                        let whole = semitone.numerator().div_euclid(semitone.denominator());
                        look.color = Some(class_color(whole));
                    }
                    Step::Flip => look.flipped = !all,
                    Step::Reset => *look = HeadLook::default(),
                    _ => {}
                }
            }
        }
        if found {
            Ok(())
        } else {
            Err("Wähle zuerst Noten aus.".into())
        }
    })
}
/// Füllt leere Takte mit einem Schrägstrich je Schlag.
fn fill(work: &mut Work<'_>, wanted: &Change) -> Result<bool> {
    let last = wanted.last.max(wanted.slot);
    let bars = work.grid.locate(wanted.slot)?.0..=work.grid.locate(last)?.0;
    let mut free = Vec::new();
    for bar in bars {
        let spans = work.spans(wanted.lane, bar)?;
        if spans
            .iter()
            .any(|s| matches!(s.2.kind, EventKind::Chord { .. }))
        {
            return Ok(false);
        }
        free.push(bar);
    }
    if work.kit(wanted.lane).is_some() {
        return Err("Schrägstriche stehen in Zeilen mit Tonhöhen.".into());
    }
    for bar in free {
        let (mut at, end) = (work.grid.bounds()[bar], work.grid.bounds()[bar + 1]);
        work.edit.events_mut(wanted.lane, bar)?.clear();
        let here = Place {
            lane: wanted.lane,
            slot: at,
        };
        let whole = work.written(here, end - at, &[])?;
        let eighths = !whole.is_multiple_of(2 * TickGrid::EIGHTH);
        let beat = if eighths { (-3, 0) } else { (-2, 0) };
        let size = work.sounding(here, TickGrid::value(beat.0, beat.1)?, &[])?;
        while at + size <= end {
            let middle = spell(6, 0)?;
            let place = Place {
                lane: wanted.lane,
                slot: at,
            };
            work.put(place, beat, &[middle], None)?;
            let event = work.event_mut(place)?;
            event.look.slash = SlashLook::Beat;
            event.playback = PlaybackMode::Off;
            event.base_value = NoteValue::new(beat.0)?;
            event.dots = Dots::NONE;
            at += size;
        }
    }
    Ok(true)
}

/// Überträgt das Aussehen eines Einsatzes in den Notensatz.
pub(super) fn dress(event: &Event, entry: &mut Entry) {
    let EventKind::Chord { heads } = &event.kind else {
        return;
    };
    let look = event.look;
    match look.stem {
        StemLook::Auto => {}
        StemLook::Up => entry.stem = Some(true),
        StemLook::Down => entry.stem = Some(false),
        StemLook::None => entry.bare = true,
    }
    entry.longer = look.longer;
    entry.beam = match look.beam {
        BeamLook::Auto => Beam::Auto,
        BeamLook::Break => Beam::Break,
        BeamLook::Inner => Beam::Inner,
        BeamLook::Join => Beam::Join,
        BeamLook::Alone => Beam::Alone,
    };
    entry.hidden = look.hidden;
    entry.tilt = look.tilt;
    entry.fan = match look.fan {
        FanLook::None => 0,
        FanLook::Spread => 1,
        FanLook::Close => -1,
    };
    if look.slash != SlashLook::None {
        entry.heads = vec![(0, 0)];
        entry.faces = vec![(0, Face::Slash)];
        entry.shows = vec![(0, Show::Never)];
        entry.ties.clear();
        entry.held.clear();
        entry.fingers.clear();
        entry.bare |= look.slash == SlashLook::Beat;
        entry.stem = entry.stem.or(Some(true));
        return;
    }
    for (head, &(step, _)) in heads.iter().zip(&entry.heads) {
        let own = head.look;
        if let Some(shape) = own.shape {
            entry.faces.retain(|f| f.0 != step);
            entry.faces.push((step, face(shape)));
        }
        let show = match own.sign {
            SignLook::Auto => None,
            SignLook::Show => Some(Show::Always),
            SignLook::Bracket => Some(Show::Bracket),
            SignLook::Hide => Some(Show::Never),
        };
        entry.shows.extend(show.map(|s| (step, s)));
        entry.colors.extend(own.color.map(|c| (step, c)));
        if own.flipped {
            entry.flipped.push(step);
        }
    }
}
/// Abweichungen von der Vorgabe für die Anzeige, sonst nichts.
pub(super) fn describe(event: &Event) -> Option<Value> {
    let EventKind::Chord { heads } = &event.kind else {
        return None;
    };
    let plain = |h: &NoteHead| h.look == HeadLook::default();
    if event.look == EventLook::default() && heads.iter().all(plain) {
        return None;
    }
    let own: Vec<_> = heads
        .iter()
        .map(|h| {
            json!({"shape": h.look.shape, "sign": h.look.sign, "flipped": h.look.flipped,
                "color": h.look.color.map(hex)})
        })
        .collect();
    let look = event.look;
    Some(
        json!({"stem": look.stem, "longer": look.longer, "beam": look.beam,
        "tilt": look.tilt, "fan": look.fan, "staff": look.staff,
        "slash": look.slash, "hidden": look.hidden, "heads": own}),
    )
}

#[cfg(test)]
mod tests {
    use super::super::*;
    const E: usize = TickGrid::EIGHTH;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    /// Acht Achtel im ersten Takt.
    fn piece(steps: &[i8]) -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":4,"meter":"4/4","title":"Bild","ensemble":["flute"]}),
        );
        for (i, step) in steps.iter().enumerate() {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":i * E,"pitch":step,"length":-3}),
            );
        }
        e
    }
    fn look(e: &mut Editor, slot: usize, last: usize, more: Value) -> Value {
        let mut command = json!({"op":"look","staff":0,"slot":slot * E,"last":last * E});
        for (key, value) in more.as_object().unwrap() {
            command[key] = value.clone();
        }
        ok(e, command)
    }
    fn state(e: &mut Editor) -> Value {
        ok(e, json!({"op":"state"}))
    }
    fn plan(e: &mut Editor) -> Value {
        // Ein frisches Bild enthält jeden Takt, nicht nur geänderte.
        let bytes = e.session.document().clone();
        let mut fresh = Editor::new().unwrap();
        fresh.session = DocumentSession::new(bytes).unwrap();
        state(&mut fresh)["plans"][0].clone()
    }
    fn thick(plan: &Value) -> Vec<Value> {
        let lines = plan["lines"].as_array().unwrap();
        lines.iter().filter(|l| l[4] == 0.5).cloned().collect()
    }
    fn glyphs(plan: &Value, code: char) -> usize {
        let all = plan["glyphs"].as_array().unwrap();
        all.iter().filter(|g| g[0] == code.to_string()).count()
    }

    #[test]
    fn stems_turn_grow_and_return() {
        let mut e = piece(&[4]);
        let usual = plan(&mut e);
        assert_eq!(glyphs(&usual, '\u{e240}'), 1);
        look(&mut e, 0, 0, json!({"action":"stem","stem":"down"}));
        let down = plan(&mut e);
        assert_eq!(glyphs(&down, '\u{e241}'), 1);
        look(&mut e, 0, 0, json!({"action":"length","by":4}));
        let long = plan(&mut e);
        let flag = |p: &Value| {
            let all = p["glyphs"].as_array().unwrap();
            let own = all.iter().find(|g| g[0] == "\u{e241}").unwrap();
            own[2].as_f64().unwrap()
        };
        assert!(flag(&long) - flag(&down) >= 1.5);
        look(&mut e, 0, 0, json!({"action":"reset"}));
        assert_eq!(plan(&mut e), usual);
        assert!(state(&mut e)["events"][0].get("look").is_none());
    }
    #[test]
    fn beams_split_join_and_span_rests() {
        let mut e = piece(&[4, 5, 6, 7]);
        assert_eq!(thick(&plan(&mut e)).len(), 2);
        look(&mut e, 2, 2, json!({"action":"beam","beam":"join"}));
        assert_eq!(thick(&plan(&mut e)).len(), 1);
        look(&mut e, 2, 2, json!({"action":"beam","beam":"break"}));
        assert_eq!(thick(&plan(&mut e)).len(), 2);
        look(&mut e, 1, 1, json!({"action":"beam","beam":"alone"}));
        assert_eq!(glyphs(&plan(&mut e), '\u{e240}'), 2);
        // Achtel, Pause, Achtel.
        let mut e = piece(&[4, 5, 6]);
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":E,"pitch":null,"length":-3}),
        );
        assert_eq!(thick(&plan(&mut e)).len(), 0);
        look(&mut e, 2, 2, json!({"action":"beam","beam":"join"}));
        let joined = plan(&mut e);
        assert_eq!(thick(&joined).len(), 1);
        assert!(glyphs(&joined, '\u{e4e6}') > 0);
    }
    #[test]
    fn the_second_beam_breaks_alone() {
        let mut e = piece(&[]);
        for i in 0..4 {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":i * E / 2,"pitch":4,"length":-4}),
            );
        }
        assert_eq!(thick(&plan(&mut e)).len(), 2);
        look(&mut e, 1, 1, json!({"action":"beam","beam":"inner"}));
        assert_eq!(thick(&plan(&mut e)).len(), 3);
    }
    #[test]
    fn heads_change_shape_side_and_color() {
        let mut e = piece(&[4, 5]);
        for (name, code) in [
            ("cross", '\u{e0a9}'),
            ("diamond", '\u{e0db}'),
            ("triangle", '\u{e0be}'),
            ("slash", '\u{e101}'),
            ("mensural", '\u{e93d}'),
        ] {
            look(&mut e, 0, 0, json!({"action":"head","shape":name}));
            assert_eq!(glyphs(&plan(&mut e), code), 1, "{name}");
        }
        look(&mut e, 0, 0, json!({"action":"head","shape":null}));
        assert_eq!(glyphs(&plan(&mut e), '\u{e0a4}'), 2);
        look(&mut e, 0, 0, json!({"action":"flip"}));
        let at = |p: &Value, i: usize| p["glyphs"][i][1].as_f64().unwrap();
        let flipped = plan(&mut e);
        look(&mut e, 0, 0, json!({"action":"flip"}));
        assert!((at(&flipped, 0) - at(&plan(&mut e), 0)).abs() > 0.9);
        look(&mut e, 0, 1, json!({"action":"classes"}));
        let tinted = plan(&mut e)["tinted"].as_array().unwrap().clone();
        assert_eq!(tinted.len(), 2);
        assert_ne!(tinted[0][3], tinted[1][3]);
        ok(&mut e, json!({"op":"undo"}));
        assert!(plan(&mut e).get("tinted").is_none());
    }
    #[test]
    fn courtesy_signs_leave_the_sound() {
        let mut e = piece(&[3]);
        look(&mut e, 0, 0, json!({"action":"sign","sign":"show"}));
        assert_eq!(glyphs(&plan(&mut e), '\u{e261}'), 1);
        look(&mut e, 0, 0, json!({"action":"sign","sign":"bracket"}));
        let own = plan(&mut e);
        assert_eq!((glyphs(&own, '\u{e26a}'), glyphs(&own, '\u{e26b}')), (1, 1));
        assert_eq!(state(&mut e)["events"][0]["alterations"], json!([0]));
        ok(
            &mut e,
            json!({"op":"move","staff":0,"slot":0,"pitch":3,"delta":0,"alter":1}),
        );
        look(&mut e, 0, 0, json!({"action":"sign","sign":"hide"}));
        assert_eq!(glyphs(&plan(&mut e), '\u{e262}'), 0);
    }
    #[test]
    fn hidden_notes_sound_but_only_show_while_editing() {
        let mut e = piece(&[4, 5]);
        let before = velin_playback::Timeline::piano(&e.session.document().scores[0], 0, 1., None)
            .map(|p| p.notes.len());
        look(&mut e, 0, 0, json!({"action":"hide"}));
        let own = plan(&mut e);
        assert_eq!(glyphs(&own, '\u{e0a4}'), 1);
        assert_eq!(own["ghost"]["glyphs"].as_array().unwrap().len(), 2);
        let after = velin_playback::Timeline::piano(&e.session.document().scores[0], 0, 1., None)
            .map(|p| p.notes.len());
        assert_eq!(before.unwrap(), after.unwrap());
        look(&mut e, 0, 0, json!({"action":"hide"}));
        assert!(plan(&mut e).get("ghost").is_none());
    }
    #[test]
    fn slashes_keep_rhythm_and_stay_silent() {
        let mut e = piece(&[4, 7, 2]);
        let notes = |e: &Editor| {
            let all = velin_playback::Timeline::piano(&e.session.document().scores[0], 0, 1., None);
            all.map_or(0, |line| line.notes.len())
        };
        assert_eq!(notes(&e), 3);
        let start: Vec<_> = state(&mut e)["events"].as_array().unwrap().to_vec();
        look(&mut e, 0, 2, json!({"action":"slash","slash":"rhythm"}));
        let own = plan(&mut e);
        assert_eq!(glyphs(&own, '\u{e101}'), 3);
        assert_eq!(notes(&e), 0);
        let after = state(&mut e)["events"].clone();
        for (a, b) in start.iter().zip(after.as_array().unwrap()) {
            assert_eq!((&a["slot"], &a["ticks"]), (&b["slot"], &b["ticks"]));
        }
        look(&mut e, 0, 2, json!({"action":"slash","slash":"none"}));
        assert_eq!(notes(&e), 3);
        // Ein leerer Takt bekommt einen Strich je Viertel.
        look(&mut e, 8, 8, json!({"action":"slash","slash":"beat"}));
        let after = state(&mut e)["events"].clone();
        let bar: Vec<_> = after.as_array().unwrap().iter().skip(3).collect();
        let slots: Vec<_> = bar.iter().map(|b| b["slot"].as_u64().unwrap()).collect();
        assert_eq!(slots, [8, 10, 12, 14].map(|n| n * E as u64));
        assert_eq!(notes(&e), 3);
    }
    #[test]
    fn copies_and_files_keep_the_look() {
        let mut e = piece(&[4, 5]);
        look(&mut e, 0, 0, json!({"action":"head","shape":"cross"}));
        look(&mut e, 0, 0, json!({"action":"stem","stem":"down"}));
        look(&mut e, 0, 0, json!({"action":"color","color":"#2c5bd1"}));
        ok(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":0}));
        ok(&mut e, json!({"op":"paste","staff":0,"slot":8 * E}));
        let events = state(&mut e)["events"].clone();
        assert_eq!(events[0]["look"], events[2]["look"]);
        assert_eq!(events[2]["look"]["heads"][0]["color"], "#2c5bd1");
        let text = musicxml::export(e.session.document()).unwrap();
        for part in ["<stem>down</stem>", "color=\"#2c5bd1\">x</notehead>"] {
            assert!(text.contains(part), "{part}");
        }
        let error = e.request(
            json!({"op":"look","staff":0,"slot":0,"action":"color","color":"rot"})
                .to_string()
                .as_bytes(),
        );
        assert!(error["error"].is_string());
    }
}
