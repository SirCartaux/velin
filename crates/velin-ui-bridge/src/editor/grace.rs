//! Vorschläge und Nachschläge über die Befehlszeile, etwa `vorschlag cis d`,
//! `vorschlag lang`, `nachschlag c h` oder `ohne vorschlag`.
use super::*;
use velin_command::VoiceEdit;
use velin_layout::Grace;

/// Halbtöne der Stufen C bis H und ihre deutschen Namen.
const LETTERS: [char; 7] = ['c', 'd', 'e', 'f', 'g', 'a', 'h'];

struct Wanted {
    placement: GracePlacement,
    long: bool,
    /// Je Note die Stufen und Vorzeichen, leer steht für den Nachbarton.
    tones: Vec<Vec<(i32, i64)>>,
    remove: bool,
}
/// Deutscher Tonname als Stufe und Vorzeichen.
fn tone(name: &str) -> Option<(i32, i64)> {
    let (alter, letter) = match name {
        "b" | "hes" => (-1, 'h'),
        "as" | "aes" => (-1, 'a'),
        "es" | "ees" => (-1, 'e'),
        _ => {
            let mut chars = name.chars();
            let letter = chars.next()?;
            let alter = match chars.as_str() {
                "" => 0,
                "is" => 1,
                "es" => -1,
                _ => return None,
            };
            (alter, letter)
        }
    };
    let step = LETTERS.iter().position(|l| *l == letter)?;
    Some((step as i32, alter))
}
fn parse(text: &str) -> Result<Option<Wanted>> {
    let mut words = text.split_whitespace();
    let mut first = words.next().unwrap_or("");
    let remove = first == "ohne";
    if remove {
        first = words.next().unwrap_or("");
    }
    let placement = match first {
        "vorschlag" | "vorschläge" | "grace" => GracePlacement::Before,
        "nachschlag" | "nachschläge" => GracePlacement::After,
        _ => return Ok(None),
    };
    let mut rest: Vec<_> = words.collect();
    let long = placement == GracePlacement::Before && rest.first() == Some(&"lang");
    if long || rest.first() == Some(&"kurz") {
        rest.remove(0);
    }
    let read = |word: &&str| word.split('+').map(tone).collect::<Option<Vec<_>>>();
    let tones = rest.iter().map(read).collect::<Option<Vec<_>>>();
    let tones = tones.filter(|t| t.len() <= 8 && (!remove || t.is_empty()));
    let tones = tones.ok_or("Schreibe Tonnamen, etwa vorschlag cis d oder vorschlag lang e+g.")?;
    Ok(Some(Wanted {
        placement,
        long,
        tones,
        remove,
    }))
}
/// Führt den Befehl aus, sofern er Vorschläge meint.
pub(super) fn command(
    session: &mut DocumentSession,
    lane: Lane,
    slot: usize,
    text: &str,
) -> Result<bool> {
    let Some(wanted) = parse(text)? else {
        return Ok(false);
    };
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let (bar, offset) = grid.locate(slot)?;
    let octaves = spans::Octaves::read(score, &grid)?.at(lane.staff, slot);
    let concert = ensemble::concert(score, lane.staff, bar).lifted(octaves);
    let line = score.staff_at(lane.staff);
    let line = line.ok_or("Diese Notenzeile gibt es nicht.")?;
    let event = lane.at(line, bar)?.iter().find(|e| e.offset == offset);
    let event = event.filter(|e| matches!(e.kind, EventKind::Chord { .. }));
    let event = event.ok_or("Wähle zuerst eine Note.")?;
    let slashed = wanted.placement == GracePlacement::Before && !wanted.long;
    let old = event.grace.iter().find(|g| g.placement == wanted.placement);
    // Ohne Töne schaltet derselbe Befehl die Gruppe wieder aus.
    let toggle = wanted.tones.is_empty() && old.is_some_and(|g| g.slashed == slashed);
    if wanted.remove && old.is_none() {
        return Err("An dieser Note steht keine solche Gruppe.".into());
    }
    let group = if wanted.remove || toggle {
        None
    } else {
        let order = session.revision().get().checked_add(1);
        let order = order.ok_or("Revision zu groß")?;
        let instrument = score.instrument_at(lane.staff);
        let transposition = score.transposition_at(lane.staff, bar);
        let key = key::alterations(score, lane.staff, bar).values();
        let mut near = pitches(concert, event).max().unwrap_or(0);
        let mut tones = wanted.tones;
        // Schläge erhalten ihren eigenen Vorschlag, den Flam.
        let kit = instrument.and_then(|i| i.kit.as_ref());
        if kit.is_some() {
            if !tones.is_empty() {
                return Err("Ein Vorschlag wiederholt im Schlagwerk den Schlag der Note.".into());
            }
            tones.push(vec![(near.rem_euclid(7), 0)]);
        }
        if tones.is_empty() {
            let step = near + 1;
            let alter = key[step.rem_euclid(7) as usize];
            tones.push(vec![(step.rem_euclid(7), alter.into())]);
        }
        let value = if tones.len() > 1 { -4 } else { -3 };
        let mut group = GraceGroup::new(id()?, wanted.placement);
        group.slashed = slashed;
        for chord in tones {
            let own = id()?;
            let mut heads = Vec::with_capacity(chord.len());
            for (i, (step, alter)) in chord.into_iter().enumerate() {
                // Nächstgelegene Oktave, im Akkord immer aufwärts.
                let up = (step - near).rem_euclid(7);
                near += if i > 0 && up == 0 {
                    7
                } else if i > 0 || up <= 3 {
                    up
                } else {
                    up - 7
                };
                let pitch = spell(i8::try_from(near)?, i8::try_from(alter)?)?;
                let mut head = NoteHead::from_written(
                    id()?,
                    own,
                    concert.store(pitch)?,
                    transposition,
                    0,
                    order,
                )?;
                if let (Some(kit), EventKind::Chord { heads }) = (kit, &event.kind) {
                    let above = |h: &&NoteHead| height(concert, h) == near;
                    let stroke = heads.iter().find(above).and_then(|h| kit.matching(h));
                    stroke.ok_or("Unbekannter Schlag")?.apply(&mut head);
                }
                heads.push(head);
            }
            let note = GraceNote::new(own, NoteValue::new(value)?, Dots::NONE, heads, order)?;
            group.notes.push(note);
        }
        Some(group)
    };
    let own = event.id();
    let mut edit = VoiceEdit::new(score);
    for event in edit.events_mut(lane, bar)? {
        if event.id() == own {
            event.grace.retain(|g| g.placement != wanted.placement);
            event.grace.extend(group.clone());
        }
    }
    let command = edit.finish("note.grace", "Vorschlag ändern", "Change grace notes")?;
    if command.changes() {
        session.execute(Box::new(command))?;
    }
    Ok(true)
}
fn pitches(concert: Concert, event: &Event) -> impl Iterator<Item = i32> {
    let heads = match &event.kind {
        EventKind::Chord { heads } => &heads[..],
        EventKind::Rest(_) => &[],
    };
    let shown = heads
        .iter()
        .filter_map(move |h| concert.show(h.written).ok());
    shown.map(written_height)
}

/// Eine einzelne kleine Note: höher, tiefer, anderer Wert, an eine andere
/// Hauptnote oder ganz weg.
#[derive(Deserialize)]
pub(super) struct Touch {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    /// 0 steht vor der Hauptnote, 1 dahinter.
    side: u8,
    /// Platz in der Gruppe und im Akkord.
    note: usize,
    #[serde(default)]
    head: usize,
    /// Stufen in der Tonart, ohne sie und mit `down` ein Halbton.
    #[serde(default)]
    steps: i8,
    down: Option<bool>,
    length: Option<i8>,
    /// Neue Hauptnote.
    target: Option<usize>,
    #[serde(default)]
    remove: bool,
}
pub(super) fn touch(session: &mut DocumentSession, wanted: &Touch) -> Result<()> {
    let names = ("note.grace_touch", "Vorschlag ändern", "Change grace note");
    notes::run(session, names, |work| {
        let side = match wanted.side {
            0 => GracePlacement::Before,
            _ => GracePlacement::After,
        };
        let place = notes::Place {
            lane: wanted.lane,
            slot: wanted.slot,
        };
        let concert = work.concert(place.lane, place.slot);
        let bar = work.grid.locate(place.slot)?.0;
        let key = key::alterations(work.score, place.lane.staff, bar).values();
        let kit = work.kit(place.lane).is_some();
        let event = work.at(place.lane, place.slot)?;
        let mut own = event.ok_or("Wähle zuerst eine Note.")?.grace.clone();
        let mut count = 0;
        let found = own.iter().enumerate().find_map(|(i, g)| {
            let here = if g.placement == side {
                g.notes.len()
            } else {
                0
            };
            count += here;
            (wanted.note < count).then(|| (i, wanted.note + here - count))
        });
        let (i, k) = found.ok_or("Diesen Vorschlag gibt es nicht mehr.")?;
        if let Some(target) = wanted.target {
            let slashed = own[i].slashed;
            let mut note = own[i].notes.remove(k);
            if kit {
                return Err("Ein Vorschlag wiederholt im Schlagwerk den Schlag der Note.".into());
            }
            let written: Vec<_> = note.heads.iter().map(|h| h.written).collect();
            let written = work.carried(place.lane, (place.slot, target), &written)?;
            for (head, written) in note.heads.iter_mut().zip(written) {
                head.written = written;
            }
            let there = work.at(place.lane, target)?;
            let there = there.filter(|e| matches!(e.kind, EventKind::Chord { .. }));
            let there = there.ok_or("Ein Vorschlag braucht eine Note, zu der er gehört.")?;
            let mut other = there.grace.clone();
            match other.iter_mut().find(|g| g.placement == side) {
                Some(group) if group.notes.len() >= 8 => {
                    return Err("Mehr als acht kleine Noten stehen nicht beieinander.".into());
                }
                Some(group) => group.notes.push(note),
                None => {
                    let mut group = GraceGroup::new(id()?, side);
                    group.slashed = slashed;
                    group.notes.push(note);
                    other.push(group);
                }
            }
            work.event_mut(notes::Place {
                slot: target,
                ..place
            })?
            .grace = other;
        } else if wanted.remove {
            let heads = &mut own[i].notes[k].heads;
            if heads.len() > 1 && wanted.head < heads.len() {
                heads.remove(wanted.head);
            } else {
                own[i].notes.remove(k);
            }
        } else if let Some(length) = wanted.length {
            if !(-6..=0).contains(&length) {
                return Err("Vorschläge reichen von der Ganzen bis zur Vierundsechzigstel.".into());
            }
            own[i].notes[k].base_value = NoteValue::new(length)?;
        } else {
            if kit {
                return Err("Ein Vorschlag wiederholt im Schlagwerk den Schlag der Note.".into());
            }
            let note = &mut own[i].notes[k];
            let taken: Vec<_> = note.heads.iter().map(|h| h.written).collect();
            let chord = note.id();
            let head = note.heads.get_mut(wanted.head).ok_or("Kein Notenkopf")?;
            let now = shown(concert, head);
            let next = match wanted.down {
                _ if wanted.steps != 0 => {
                    let own = written_height(now);
                    let goal = own + i32::from(wanted.steps);
                    let at = |height: i32| key[height.rem_euclid(7) as usize];
                    let sign = now.alteration().numerator() as i8;
                    let sign = (sign - at(own) + at(goal)).clamp(-2, 2);
                    spell(i8::try_from(goal)?, sign)?
                }
                Some(down) => notes::neighbour(now, down, key)?,
                None => return Ok(()),
            };
            let new = work.head(place, chord, concert.store(next)?)?;
            if taken.contains(&new.written) {
                return Err("Ton bereits im Akkord.".into());
            }
            head.written = new.written;
            head.sounding = new.sounding;
        }
        own.retain(|g| !g.notes.is_empty());
        work.event_mut(place)?.grace = own;
        Ok(())
    })
}

/// Kleine Noten eines Einsatzes für den Satz und ihre Namen als Befehl.
pub(super) struct Shown {
    pub(super) before: Vec<Grace>,
    pub(super) after: Vec<Grace>,
    pub(super) names: Vec<&'static str>,
    /// Lage, Wert, Höhen und Vorzeichen für das Fenster.
    pub(super) list: Vec<Value>,
}
pub(super) fn read(
    event: &Event,
    middle: i8,
    show: impl Fn(WrittenPitch) -> Result<WrittenPitch>,
) -> Result<Shown> {
    let mut all = Shown {
        before: Vec::new(),
        after: Vec::new(),
        names: Vec::new(),
        list: Vec::new(),
    };
    for group in &event.grace {
        let before = group.placement == GracePlacement::Before;
        all.names.push(match (before, group.slashed) {
            (true, true) => "vorschlag",
            (true, false) => "vorschlag lang",
            _ => "nachschlag",
        });
        let list = if before {
            &mut all.before
        } else {
            &mut all.after
        };
        for note in &group.notes {
            let mut heads = Vec::with_capacity(note.heads.len());
            let mut shows = Vec::new();
            for head in &note.heads {
                let pitch = show(head.written)?;
                let (height, alter) = (written_height(pitch), pitch.alteration());
                if alter.denominator() != 1
                    || !(-2..=2).contains(&alter.numerator())
                    || !(-35..=35).contains(&height)
                {
                    return Err("Ein Vorschlag liegt außerhalb des darstellbaren Bereichs.".into());
                }
                heads.push((middle - height as i8, alter.numerator() as i8));
                if matches!(head.look.sign, SignLook::Show | SignLook::Bracket) {
                    shows.push(middle - height as i8);
                }
            }
            let base = note.base_value.exponent();
            let highs: Vec<_> = heads.iter().map(|h| middle - h.0).collect();
            let signs: Vec<_> = heads.iter().map(|h| h.1).collect();
            all.list
                .push(json!([u8::from(!before), base, highs, signs]));
            heads.sort_unstable();
            heads.dedup_by_key(|h| h.0);
            list.push(Grace {
                base: note.base_value.exponent().clamp(-6, 0),
                slash: group.slashed,
                heads,
                shows,
            });
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;

    fn ask(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn say(e: &mut Editor, slot: usize, text: &str) -> Value {
        ask(
            e,
            json!({"op":"expression","staff":0,"slot":slot,"text":text}),
        )
    }
    /// Viertel D5 auf den Schlägen 1 bis 4.
    fn piece() -> Editor {
        let mut e = Editor::new().unwrap();
        for i in 0..4 {
            ask(
                &mut e,
                json!({"op":"insert","staff":0,"slot":48*i * U,"pitch":8,"length":-2,"alter":0}),
            );
        }
        e
    }
    /// Beginn und Ende in Frames mit Taste, 120 Schläge je Minute.
    fn notes(e: &Editor) -> Vec<(u64, u64, u8)> {
        let score = &e.session.document().scores[0];
        let options = velin_playback::Options::default();
        let line = velin_playback::Timeline::play(score, 0, 1., options).unwrap();
        let mut notes: Vec<_> = line
            .notes
            .iter()
            .map(|n| (n.start, n.end, n.midi))
            .collect();
        notes.sort_unstable();
        notes
    }
    const BEAT: u64 = 24_000;

    /// MS-154: Kurz, lang und mehrstimmig, die Hauptzeiten bleiben stehen.
    #[test]
    fn grace_notes_keep_the_written_time() {
        let mut e = piece();
        let before = ask(&mut e, json!({"op":"state"}));
        let state = say(&mut e, 48 * U, "vorschlag");
        assert_eq!(state["events"][1]["signs"], json!(["vorschlag"]));
        assert_eq!(state["events"][1]["ticks"], before["events"][1]["ticks"]);
        assert_eq!(state["end"], before["end"]);
        // 80 ms vor dem Schlag, der Vorgänger endet dort.
        let own = notes(&e);
        assert_eq!(own[1], (BEAT - 3840, BEAT, 76));
        assert!(own[0].1 <= BEAT - 3840);
        assert_eq!(own[2].0, BEAT);
        // Am Anfang fehlt der Vorgänger, die Hauptnote gibt Zeit ab.
        say(&mut e, 0, "vorschlag cis+e");
        let own = notes(&e);
        assert_eq!((own[0], own[1]), ((0, 3840, 73), (0, 3840, 76)));
        assert_eq!((own[2].0, own[2].2), (3840, 74));
        // Lang nimmt die Hälfte, ein Nachschlag das letzte Viertel.
        say(&mut e, 96 * U, "vorschlag lang e");
        say(&mut e, 144 * U, "nachschlag cis d");
        let own = notes(&e);
        let from = |beat: u64| own.iter().filter(move |n| n.0 >= beat * BEAT);
        let third: Vec<_> = from(2).map(|n| (n.0 - 2 * BEAT, n.2)).take(2).collect();
        assert_eq!(third, [(0, 76), (BEAT / 2, 74)]);
        let last: Vec<_> = from(3).map(|n| (n.0 - 3 * BEAT, n.2)).collect();
        assert_eq!(last, [(0, 74), (BEAT * 3 / 4, 73), (BEAT * 7 / 8, 74)]);
        // Nochmals derselbe Befehl nimmt die Gruppe zurück.
        let state = say(&mut e, 48 * U, "vorschlag");
        assert!(state["events"][1].get("signs").is_none());
        let error = json!({"op":"expression","staff":0,"slot":48 * U,"text":"ohne vorschlag"});
        let error = e.request(error.to_string().as_bytes());
        assert!(error.get("error").is_some());
    }
    /// Die Gruppe folgt ihrer Note durch Speichern, Kopieren und Löschen.
    #[test]
    fn grace_notes_stay_with_their_note() {
        let mut e = piece();
        say(&mut e, 0, "vorschlag e fis");
        let whole = notes(&e);
        let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
        ask(&mut e, json!({"op":"save","path":path}));
        ask(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!(notes(&e), whole);
        ask(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":0}));
        let state = ask(&mut e, json!({"op":"paste","staff":0,"slot":192 * U}));
        assert_eq!(state["events"][4]["signs"], json!(["vorschlag"]));
        assert_eq!(notes(&e).len(), whole.len() + 3);
        let state = ask(
            &mut e,
            json!({"op":"erase","staff":0,"slot":192 * U,"pitch":8}),
        );
        assert_eq!(state["events"][4]["pitches"], json!([]));
        assert_eq!(notes(&e), whole);
        // MusicXML trägt Werte, Schrägstrich und Töne.
        let path = std::env::temp_dir().join(format!("{}.musicxml", id().unwrap()));
        say(&mut e, 144 * U, "nachschlag c+e");
        say(&mut e, 96 * U, "vorschlag lang c");
        let whole = notes(&e);
        ask(&mut e, json!({"op":"musicxml","path":path}));
        let mut back = Editor::new().unwrap();
        let reply = ask(&mut back, json!({"op":"import","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!(reply["selection"]["report"], json!([]));
        assert_eq!(notes(&back), whole);
    }
}
