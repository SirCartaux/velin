//! Schlüssel und ihre Wechsel an Taktanfängen. Ein Wechsel ändert nur, wo
//! ein Ton steht, nie seinen Klang.
use super::*;
use velin_command::{EditCommand, SetClefCommand};
use velin_layout::ClefLook;

/// Namen für Befehl und Menü.
const NAMES: [(&str, Clef); 16] = [
    ("violin", g(2, 0)),
    ("violin 8 tiefer", g(2, -1)),
    ("violin 8 höher", g(2, 1)),
    ("violin 15 höher", g(2, 2)),
    ("bass", f(4, 0)),
    ("bass 8 tiefer", f(4, -1)),
    ("bass 8 höher", f(4, 1)),
    ("bariton", f(3, 0)),
    ("sopran", c(1)),
    ("mezzosopran", c(2)),
    ("alt", c(3)),
    ("tenor", c(4)),
    ("schlagzeug", Clef::Percussion),
    ("französisch", g(1, 0)),
    ("tabulatur", Clef::TabStandard),
    ("tabulatur 4 saiten", Clef::TabSerif),
];
const fn g(line: u8, octave_shift: i8) -> Clef {
    Clef::G { line, octave_shift }
}
const fn f(line: u8, octave_shift: i8) -> Clef {
    Clef::F { line, octave_shift }
}
const fn c(line: u8) -> Clef {
    Clef::C {
        line,
        octave_shift: 0,
    }
}

/// Aussehen eines Schlüssels. `sound` ist die Transposition des Instruments:
/// Klingt es ohnehin in der Oktave des Schlüssels, bleibt die Notation.
pub(super) fn look(clef: Clef, sound: Transposition) -> Option<ClefLook> {
    // Bezugston auf seiner Linie und Lage der Kreuze im Vergleich zu G.
    let (glyph, line, tone, octave) = match clef {
        Clef::G { line, octave_shift } => {
            let glyph = match octave_shift {
                0 => '\u{e050}',
                -1 => '\u{e052}',
                1 => '\u{e053}',
                -2 => '\u{e051}',
                2 => '\u{e054}',
                _ => return None,
            };
            (glyph, line, 4, octave_shift)
        }
        Clef::F { line, octave_shift } => {
            let glyph = match octave_shift {
                0 => '\u{e062}',
                -1 => '\u{e064}',
                1 => '\u{e065}',
                -2 => '\u{e063}',
                2 => '\u{e066}',
                _ => return None,
            };
            (glyph, line, -4, octave_shift)
        }
        Clef::C {
            line,
            octave_shift: 0,
        } => ('\u{e05c}', line, 0, 0),
        Clef::Percussion => ('\u{e069}', 3, 6, 0),
        Clef::TabStandard => ('\u{e06d}', 3, 6, 0),
        Clef::TabSerif => ('\u{e06e}', 3, 6, 0),
        _ => return None,
    };
    let base = i8::try_from(3 - i16::from(line)).ok()?;
    let own = sound.diatonic_steps() == 7 * i16::from(octave)
        && sound.chromatic_semitones() == 12 * i16::from(octave);
    let written = tone + 2 * base;
    let middle = written + if own { 0 } else { 7 * octave };
    // Die Vorzeichnung bleibt innerhalb des Systems.
    let shift = (written - 6 + 2).rem_euclid(7) - 2;
    Some(ClefLook {
        glyph,
        y: base,
        middle,
        shift,
    })
}
/// Schlüssel je Takt und Zeile. Leer, solange keine Zeile wechselt.
pub(super) fn read(score: &Score, shown: &[usize], bars: &mut [velin_layout::Bar]) -> Result<()> {
    let error = "Das Stück enthält einen noch nicht unterstützten Schlüssel.";
    let staves = || {
        score
            .staves()
            .enumerate()
            .filter(|(i, _)| shown.contains(i))
    };
    for (_, staff) in staves() {
        let first = staff.clef_track.first().ok_or(error)?;
        if first.anchor != TimeAnchor::measure_start(score.measures[0].id()) {
            return Err(error.into());
        }
    }
    let still = |i: usize| {
        score
            .instrument_at(i)
            .is_none_or(|p| p.change_lane.is_empty())
    };
    if staves().all(|(i, s)| s.clef_track.len() == 1 && still(i)) {
        return Ok(());
    }
    for (index, staff) in staves() {
        let mut changes = Vec::new();
        for change in &staff.clef_track {
            let bar = change
                .anchor
                .measure_id()
                .and_then(|m| score.measure_index(m));
            let bar = bar.ok_or(error)?;
            if change.anchor != TimeAnchor::measure_start(score.measures[bar].id()) {
                return Err(error.into());
            }
            changes.push((bar, change.clef));
        }
        for (i, bar) in bars.iter_mut().enumerate() {
            let next = changes.partition_point(|c| c.0 <= i);
            let sound = fret::pure(score, index, i);
            let own = look(changes[next - 1].1, sound).ok_or(error)?;
            bar.clefs.push(own);
        }
    }
    Ok(())
}
fn at(score: &Score, staff: &Staff, bar: usize) -> Option<Clef> {
    let own = |c: &&ClefChange| {
        let start = c.anchor.measure_id().and_then(|m| score.measure_index(m));
        start.is_some_and(|start| start <= bar)
    };
    staff.clef_track.iter().rev().find(own).map(|c| c.clef)
}

/// Setzt einen Schlüssel ab einem Takt bis zum nächsten Wechsel.
pub(super) fn change(
    session: &mut DocumentSession,
    staff: usize,
    slot: usize,
    name: &str,
) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let bar = grid.locate(slot.min(grid.end() - 1))?.0;
    let name = name.trim().to_lowercase();
    let name = name.trim_end_matches("schlüssel").trim();
    let clef = NAMES.iter().find(|n| n.0 == name);
    let clef = clef.ok_or("Zum Beispiel: schlüssel bass, alt, tenor oder violin 8 tiefer.")?;
    let line = score
        .staff_at(staff)
        .ok_or("Diese Notenzeile gibt es nicht.")?;
    let tab = matches!(clef.1, Clef::TabStandard | Clef::TabSerif);
    if tab != (line.staff_type.family() == StaffFamily::Tab) {
        return Err(match tab {
            true => "Dieser Schlüssel gehört zu einer Tabulatur, der Befehl tabulatur zeigt eine.",
            false => "Eine Tabulatur behält ihren eigenen Schlüssel.",
        }
        .into());
    }
    if at(score, line, bar) == Some(clef.1) {
        return Err("Dieser Schlüssel gilt hier schon.".into());
    }
    let start = TimeAnchor::measure_start(score.measures[bar].id());
    let track = put(score, line, bar, ClefChange::new(id()?, start, clef.1));
    let command = SetClefCommand::new(score.id(), vec![(line.id(), track)]);
    session.execute(Box::new(command))?;
    Ok(())
}
/// Spur mit einem neuen Wechsel, ohne Wechsel auf denselben Schlüssel.
fn put(score: &Score, staff: &Staff, bar: usize, change: ClefChange) -> Vec<ClefChange> {
    let index = |c: &ClefChange| c.anchor.measure_id().and_then(|m| score.measure_index(m));
    let mut track: Vec<_> = staff.clef_track.clone();
    track.retain(|c| c.anchor != change.anchor);
    let place = track.partition_point(|c| index(c).is_some_and(|i| i < bar));
    track.insert(place, change);
    track.dedup_by(|b, a| a.clef == b.clef);
    track
}
/// Vor dem Entfernen eines Takts wandern seine Wechsel in den nächsten.
pub(super) fn without(score: &Score, bar: usize) -> Result<Option<Box<dyn EditCommand>>> {
    let start = TimeAnchor::measure_start(score.measures[bar].id());
    let mut tracks = Vec::new();
    for staff in score.staves() {
        let Some(own) = staff.clef_track.iter().find(|c| c.anchor == start) else {
            continue;
        };
        let mut track = staff.clef_track.clone();
        track.retain(|c| c.anchor != start);
        if let Some(next) = score.measures.get(bar + 1) {
            let next = TimeAnchor::measure_start(next.id());
            if !track.iter().any(|c| c.anchor == next) {
                let place = staff.clef_track.iter().position(|c| c.anchor == start);
                let moved = ClefChange::new(own.id(), next, own.clef);
                track.insert(place.unwrap_or(0), moved);
            }
        }
        track.dedup_by(|b, a| a.clef == b.clef);
        tracks.push((staff.id(), track));
    }
    Ok(if tracks.is_empty() {
        None
    } else {
        Some(Box::new(SetClefCommand::new(score.id(), tracks)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;
    const BAR: usize = TickGrid::WHOLE;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn piece(part: &str) -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":6,"meter":"4/4","title":"Schlüssel","ensemble":[part]}),
        );
        for bar in 0..6 {
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":bar*BAR,"pitch":0,"length":0}),
            );
        }
        e
    }
    fn sounds(e: &Editor) -> Vec<u8> {
        let score = &e.session.document().scores[0];
        let options = velin_playback::Options::default();
        let line = velin_playback::Timeline::play(score, 0, 1., options).unwrap();
        line.notes.iter().map(|n| n.midi).collect()
    }
    /// Höhe des Kopfes über der Mittellinie in sp, nach unten positiv.
    fn head(state: &Value, bar: usize) -> f64 {
        let glyphs = state["plans"][bar]["glyphs"].as_array().unwrap();
        let head = glyphs.iter().find(|g| g[0] == "\u{e0a2}").unwrap();
        head[2].as_f64().unwrap()
    }

    /// MS-114: C4 klingt gleich und steht über statt unter dem System.
    #[test]
    fn a_note_keeps_its_sound_under_a_new_clef() {
        let mut e = piece("violin");
        let sound = sounds(&e);
        let state = ok(
            &mut e,
            json!({"op":"clef","staff":0,"slot":2*BAR+48*U,"text":"bass"}),
        );
        assert_eq!([head(&state, 1), head(&state, 2)], [3., -3.]);
        assert_eq!(state["events"][2]["pitches"], json!([0]));
        assert_eq!(sounds(&e), sound);
        // Der neue Schlüssel steht klein am Ende des Takts davor.
        let turn = &state["bars"][1]["turns"][0];
        assert_eq!(turn[1], "\u{e062}");
        let x = turn[2].as_f64().unwrap();
        assert!(x > state["bars"][1]["columns"][0][1].as_f64().unwrap());
        assert!(x < state["bars"][1]["right"].as_f64().unwrap());
        assert!(state["bars"][2]["turns"].is_null());
        // Zurück auf Violin am selben Takt entfernt den Wechsel.
        let state = ok(
            &mut e,
            json!({"op":"clef","staff":0,"slot":2*BAR,"text":"violin"}),
        );
        assert!(state["bars"][0]["clefs"].is_null());
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(sounds(&e), sound);
    }
    /// MS-115: Jeder Schlüssel übersteht Speichern und erneutes Öffnen.
    #[test]
    fn every_clef_survives_a_file() {
        let mut e = piece("violin");
        let sound = sounds(&e);
        let tab = |n: &&(&str, Clef)| matches!(n.1, Clef::TabStandard | Clef::TabSerif);
        for (name, clef) in NAMES.iter().skip(1).filter(|n| !tab(n)) {
            ok(
                &mut e,
                json!({"op":"clef","staff":0,"slot":BAR,"text":name}),
            );
            let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
            ok(&mut e, json!({"op":"save","path":path}));
            ok(&mut e, json!({"op":"open","path":path}));
            std::fs::remove_file(path).unwrap();
            let score = &e.session.document().scores[0];
            assert_eq!(at(score, score.staff_at(0).unwrap(), 4), Some(*clef));
            assert_eq!(sounds(&e), sound, "{name}");
        }
        // Schlüssel einer Tabulatur gehören nur dorthin.
        for name in ["tabulatur", "tabulatur 4 saiten"] {
            let wish = json!({"op":"clef","staff":0,"slot":0,"text":name});
            let reply = e.request(wish.to_string().as_bytes());
            assert!(reply["error"].as_str().unwrap().contains("Tabulatur"));
        }
        // Mittellinie jedes Schlüssels als Höhe über C4.
        let middle = |name: &str| {
            let clef = NAMES.iter().find(|n| n.0 == name).unwrap().1;
            look(clef, Transposition::IDENTITY).unwrap().middle
        };
        let names = ["violin", "bass", "alt", "tenor", "sopran", "bariton"];
        assert_eq!(names.map(middle), [6, -6, 0, -2, 4, -4]);
        assert_eq!(middle("violin 8 tiefer"), -1);
        // Die Gitarre ist schon oktaviert notiert.
        let down = Transposition::new(-7, -12);
        assert_eq!(look(g(2, -1), down).unwrap().middle, 6);
    }
    /// Die Kreuze liegen in jedem Schlüssel zwischen den Linien des Systems.
    #[test]
    fn signatures_stay_on_the_staff() {
        for (name, clef) in NAMES {
            let shift = look(clef, Transposition::IDENTITY).unwrap().shift;
            assert!((-2..=4).contains(&shift), "{name} {shift}");
        }
        let shift = |clef| look(clef, Transposition::IDENTITY).unwrap().shift;
        let usual = [g(2, 0), f(4, 0), c(3), c(4)].map(shift);
        assert_eq!(usual, [0, 2, 1, -1]);
    }
    #[test]
    fn a_removed_bar_passes_its_clef_on() {
        let mut e = piece("violin");
        ok(
            &mut e,
            json!({"op":"clef","staff":0,"slot":2*BAR,"text":"bass"}),
        );
        ok(&mut e, json!({"op":"delete","staff":0,"slot":2*BAR}));
        let state = ok(&mut e, json!({"op":"removebar","bar":2}));
        assert_eq!(state["bars"][2]["clefs"][0]["middle"], -6);
        assert_eq!(state["bars"][1]["clefs"][0]["middle"], 6);
    }
}
