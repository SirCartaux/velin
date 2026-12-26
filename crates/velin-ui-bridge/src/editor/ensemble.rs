//! Besetzung: Instrumente anlegen, ordnen, benennen und entfernen. Dazu das
//! Zeilenbild einer Akkolade für Zeichnung und Oberfläche.
use super::lens::Lens;
use super::*;
use velin_command::{Ensemble, SetEnsembleCommand};
use velin_instruments::{Family, PROFILES, Profile, Seat, StaffClef, TEMPLATES, profile, search};

/// Große Besetzungen, die Notengröße richtet sich nach der Zahl der Zeilen.
const MAX_STAVES: usize = 64;
/// Zeilen eines einzelnen Instruments.
pub(super) const MOST: usize = 4;

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
pub(super) enum Change {
    Add {
        profile: String,
    },
    Remove {
        index: usize,
    },
    Move {
        index: usize,
        to: usize,
    },
    Name {
        index: usize,
        name: String,
        short: String,
    },
    /// Klingender Tonumfang als MIDI-Nummern.
    Range {
        index: usize,
        low: u8,
        high: u8,
    },
    /// Eine weitere unabhängige Zeile unter den vorhandenen.
    Staff {
        index: usize,
    },
    /// Eine Zeile mit denselben Noten wie die erste, als Noten oder Tabulatur.
    Couple {
        index: usize,
        #[serde(default)]
        tab: bool,
    },
    /// Entfernt die unterste Zeile samt ihren Noten.
    Unstaff {
        index: usize,
    },
}

pub(super) fn clef(clef: StaffClef) -> Clef {
    let (line, octave_shift) = (2, 0);
    let c = |line| Clef::C { line, octave_shift };
    match clef {
        StaffClef::Treble => Clef::G { line, octave_shift },
        StaffClef::TrebleDown => Clef::G {
            line,
            octave_shift: -1,
        },
        StaffClef::Soprano => c(1),
        StaffClef::Mezzo => c(2),
        StaffClef::Alto => c(3),
        StaffClef::Tenor => c(4),
        StaffClef::Baritone => c(5),
        StaffClef::Bass => Clef::F {
            line: 4,
            octave_shift,
        },
        StaffClef::Drums | StaffClef::Line => Clef::Percussion,
        StaffClef::Tab => Clef::TabStandard,
    }
}
/// Notation im Klang des Instruments, das eine Zeile in einem Takt spielt.
pub(super) fn concert(score: &Score, staff: usize, bar: usize) -> Concert {
    // Reine Oktaven bleiben auch mit Kapodaster geschrieben.
    let own = Concert::new(fret::pure(score, staff, bar));
    if own.transposition() == Transposition::IDENTITY {
        return Concert::new(fret::raised(score, staff, bar));
    }
    Concert::new(score.transposition_at(staff, bar))
}

/// Spielbereich eines Profils.
pub(super) fn ranges(profile: &Profile) -> Result<PlayingRange> {
    let range = |(low, high): (u8, u8)| -> Result<SoundingRange> {
        let pitch = |n: u8| Rational64::new(i64::from(n), 1).map(|n| SoundingPitch::new(n, 0));
        Ok(SoundingRange::new(pitch(low)?, pitch(high)?))
    };
    Ok(PlayingRange::new(
        range(profile.comfortable)?,
        range(profile.extended)?,
    ))
}
/// Linien einer Zeile, bei einer Tabulatur je Saite eine.
pub(super) fn look(part: &Instrument, kind: StaffClef) -> Result<StaffType> {
    match kind {
        StaffClef::Tab => fret::staff_type(part, true),
        StaffClef::Line => Ok(StaffType::new(StaffFamily::Standard, 1)?),
        _ => Ok(StaffType::new(StaffFamily::Standard, 5)?),
    }
}
fn build(profile: &Profile, score: &Score) -> Result<(Instrument, MixerTrack)> {
    let (steps, semitones) = profile.transposition;
    let transposition = Transposition::new(steps, semitones);
    let (name, short) = profile.names();
    let mut part = Instrument::new(id()?, profile.id, name, short, transposition);
    part.kit = kit::fresh(profile)?;
    part.playing_range = Some(ranges(profile)?);
    let channel = id()?;
    part.sound_channel = Some(channel);
    let target = MixerTarget::Instrument {
        instrument_id: part.id(),
    };
    let start = TimeAnchor::measure_start(score.measures[0].id());
    for &kind in &profile.staves {
        let mut staff = Staff::new(id()?, part.id(), look(&part, kind)?);
        staff
            .clef_track
            .push(ClefChange::new(id()?, start, clef(kind)));
        // Die Tonart des Stücks gilt für alle Zeilen klingend.
        if let Some(other) = score.staff_at(0) {
            for change in &other.key_track {
                let change = KeyChange::new(id()?, change.anchor, change.signature.clone());
                staff.key_track.push(change);
            }
        }
        let bars = score.measures.iter();
        staff.measures = bars.map(|m| StaffMeasure::empty(m.id())).collect();
        part.staves.push(staff);
    }
    Ok((part, MixerTrack::new(channel, name, target)))
}
/// Zeile, aus der eine Zeile ihre Noten nimmt, sonst sie selbst.
pub(super) fn source(score: &Score, line: usize) -> usize {
    let own = score.staff_at(line).and_then(|s| s.source);
    let place = |id| score.staves().position(|s| s.id() == id);
    own.and_then(place).unwrap_or(line)
}
fn view_staves(instruments: &[Instrument]) -> Vec<ViewStaff> {
    let staves = instruments.iter().flat_map(|i| &i.staves);
    let shown = |staff: &Staff| ViewStaff {
        staff_id: staff.id(),
        voices: VoiceMask::ALL,
    };
    staves.map(shown).collect()
}
fn known(id: &str) -> Result<&'static Profile> {
    Ok(profile(id).ok_or("Dieses Instrument ist noch nicht im Katalog.")?)
}
fn fits(instruments: &[Instrument]) -> Result<()> {
    if instruments.iter().map(|i| i.staves.len()).sum::<usize>() > MAX_STAVES {
        return Err(format!("Eine Partitur zeigt höchstens {MAX_STAVES} Notenzeilen.").into());
    }
    Ok(())
}

/// Neues, leeres Stück für die genannten Instrumente.
pub(super) fn compose(
    count: usize,
    meter: &TimeSignature,
    title: &str,
    profiles: &[String],
) -> Result<Document> {
    if !(1..=MAX_BARS).contains(&count) {
        return Err(format!("Wähle zwischen 1 und {MAX_BARS} Takten.").into());
    }
    if profiles.is_empty() {
        return Err("Wähle mindestens ein Instrument.".into());
    }
    let mut doc = Document::new(id()?, Metadata::new(title, "", "", "de"));
    let mut score = Score::new(id()?, "Partitur");
    for _ in 0..count {
        let (left, right) = (Barline::Single, Barline::Single);
        let measure = Measure::from_signature(id()?, meter.clone(), left, right)?;
        score.measures.push(measure);
    }
    for profile in profiles {
        let seat = Seat::read(profile);
        let (mut part, track) = build(known(seat.id)?, &score)?;
        if let Some((first, count)) = seat.keep {
            part.staves.truncate(first + count);
            part.staves.drain(..first);
        }
        if part.staves.is_empty() {
            return Err("Diese Zeile hat das Instrument nicht.".into());
        }
        score.instruments.push(part);
        doc.mixer.tracks.push(track);
    }
    fits(&score.instruments)?;
    let mut view = ScoreView::new(id()?, "Partitur", ViewKind::Master, PitchDisplay::Sounding);
    let mut source = ViewSource::new(score.id());
    source.staves = view_staves(&score.instruments);
    view.sources.push(source);
    doc.master_view = Some(view.id());
    doc.views.push(view);
    let style = id()?;
    doc.style = Some(style);
    doc.styles.push(Style::new(style, "Buch"));
    doc.scores.push(score);
    Ok(doc)
}

/// Entfernt, was nur zu diesem Instrument gehört.
fn detach(all: &mut Ensemble, part: &Instrument) {
    clear(all, &part.staves);
    all.tracks.retain(|t| Some(t.id()) != part.sound_channel);
    all.marks.retain(|mark| {
        !matches!(mark.scope, MarkScope::Instrument { instrument_id } if instrument_id == part.id())
    });
}
/// Entfernt, was an diesen Zeilen und ihren Noten hängt.
fn clear(all: &mut Ensemble, lines: &[Staff]) {
    let staves: Vec<_> = lines.iter().map(Staff::id).collect();
    let mut heads = std::collections::HashSet::new();
    let measures = lines.iter().flat_map(|s| &s.measures);
    for event in measures.flat_map(|m| m.voices.voices.iter().flatten()) {
        heads.insert(event.id());
        if let EventKind::Chord { heads: list } = &event.kind {
            heads.extend(list.iter().map(NoteHead::id));
        }
    }
    all.tuplets.retain(|t| !staves.contains(&t.staff_id));
    all.marks.retain(|mark| {
        let scoped = match mark.scope {
            MarkScope::Staff { staff_id } | MarkScope::Voice { staff_id, .. } => {
                staves.contains(&staff_id)
            }
            _ => false,
        };
        let tied = match mark.anchor {
            MarkAnchor::Head { head_id: id } | MarkAnchor::Event { event_id: id } => {
                heads.contains(&id)
            }
            MarkAnchor::TwoHeads {
                first,
                second: last,
            }
            | MarkAnchor::EventRange { first, last } => {
                heads.contains(&first) || heads.contains(&last)
            }
            _ => false,
        };
        !scoped && !tied
    });
}

pub(super) fn change(session: &mut DocumentSession, change: Change) -> Result<()> {
    let document = session.document();
    let score = &document.scores[0];
    let mut all = SetEnsembleCommand::current(document, score.id()).ok_or("Partitur fehlt")?;
    let missing = "Dieses Instrument gibt es nicht.";
    let name = match change {
        Change::Add { profile } => {
            let new = known(&profile)?;
            let (part, track) = build(new, score)?;
            let rank = |id: &str| PROFILES.iter().position(|p| p.id == id);
            // Hinter dem letzten Instrument, das in der Partitur davor steht.
            let before = |i: &Instrument| rank(&i.profile_id) <= rank(new.id);
            let at = all
                .instruments
                .iter()
                .rposition(before)
                .map_or(0, |i| i + 1);
            all.instruments.insert(at, part);
            all.tracks.push(track);
            fits(&all.instruments)?;
            "Instrument hinzufügen"
        }
        Change::Remove { index } => {
            if index >= all.instruments.len() {
                return Err(missing.into());
            }
            if all.instruments.len() == 1 {
                return Err("Das letzte Instrument bleibt erhalten.".into());
            }
            let part = all.instruments.remove(index);
            detach(&mut all, &part);
            "Instrument entfernen"
        }
        Change::Move { index, to } => {
            if index.max(to) >= all.instruments.len() {
                return Err(missing.into());
            }
            if index == to {
                return Ok(());
            }
            let part = all.instruments.remove(index);
            all.instruments.insert(to, part);
            "Instrument verschieben"
        }
        Change::Name { index, name, short } => {
            let part = all.instruments.get_mut(index).ok_or(missing)?;
            let clean = |text: &str| -> Result<String> {
                let text = text.trim();
                if text.is_empty()
                    || text.chars().count() > 40
                    || text.chars().any(char::is_control)
                {
                    return Err("Ein Name hat 1 bis 40 Zeichen.".into());
                }
                Ok(text.to_owned())
            };
            let (name, short) = (clean(&name)?, clean(&short)?);
            if part.long_name == name && part.short_name == short {
                return Ok(());
            }
            (part.long_name, part.short_name) = (name, short);
            "Instrument benennen"
        }
        Change::Range { index, low, high } => {
            let part = all.instruments.get_mut(index).ok_or(missing)?;
            if part.kit.is_some() {
                return Err("Schlagwerk hat keinen Tonumfang.".into());
            }
            if low > high || high > 127 {
                return Err("Der tiefste Ton liegt unter dem höchsten.".into());
            }
            let pitch = |n: u8| Rational64::new(i64::from(n), 1).map(|n| SoundingPitch::new(n, 0));
            let (low, high) = (pitch(low)?, pitch(high)?);
            let whole = SoundingRange::new(low, high);
            // Die bequeme Lage des Katalogs gilt, soweit sie hineinpasst.
            let easy = match profile(&part.profile_id) {
                Some(p) => SoundingRange::new(pitch(p.comfortable.0)?, pitch(p.comfortable.1)?),
                None => whole,
            };
            let under = |a: SoundingPitch, b: SoundingPitch| a.semitones() < b.semitones();
            let from = if under(easy.low, low) { low } else { easy.low };
            let to = if under(high, easy.high) {
                high
            } else {
                easy.high
            };
            let easy = if under(to, from) {
                whole
            } else {
                SoundingRange::new(from, to)
            };
            let range = Some(PlayingRange::new(easy, whole));
            if part.playing_range == range {
                return Ok(());
            }
            part.playing_range = range;
            "Tonumfang ändern"
        }
        Change::Staff { index } => {
            let part = all.instruments.get_mut(index).ok_or(missing)?;
            if part.kit.is_some() {
                return Err("Schlagwerk bleibt auf einer Zeile.".into());
            }
            if part.staves.len() >= MOST {
                return Err(format!("Ein Instrument hat höchstens {MOST} Zeilen.").into());
            }
            let last = part.staves.last().ok_or(missing)?;
            let mut staff = Staff::new(id()?, part.id(), last.staff_type);
            let start = TimeAnchor::measure_start(score.measures[0].id());
            let clef = last.clef_track.first().ok_or(missing)?.clef;
            staff.clef_track.push(ClefChange::new(id()?, start, clef));
            for change in &last.key_track {
                let own = KeyChange::new(id()?, change.anchor, change.signature.clone());
                staff.key_track.push(own);
            }
            let bars = score.measures.iter();
            staff.measures = bars.map(|m| StaffMeasure::empty(m.id())).collect();
            part.staves.push(staff);
            fits(&all.instruments)?;
            "Zeile hinzufügen"
        }
        Change::Couple { index, tab } => {
            let part = all.instruments.get_mut(index).ok_or(missing)?;
            if part.kit.is_some() {
                return Err("Schlagwerk bleibt auf einer Zeile.".into());
            }
            if part.staves.len() >= MOST {
                return Err(format!("Ein Instrument hat höchstens {MOST} Zeilen.").into());
            }
            let first = part.staves.first().ok_or(missing)?;
            let kind = match tab {
                true => fret::staff_type(part, false)?,
                false => StaffType::new(StaffFamily::Standard, 5)?,
            };
            let mut staff = Staff::new(id()?, part.id(), kind);
            staff.source = Some(first.id());
            let deep = fret::strings(part).is_some_and(|s| s.open.iter().all(|k| *k < 52));
            let octave = part.transposition.chromatic_semitones() == -12;
            let usual = clef(match (deep, octave) {
                (true, _) => StaffClef::Bass,
                (_, true) => StaffClef::TrebleDown,
                _ => StaffClef::Treble,
            });
            for change in first
                .clef_track
                .iter()
                .take(if tab { 1 } else { usize::MAX })
            {
                let clef = match change.clef {
                    _ if tab => Clef::TabStandard,
                    // Neben einer Tabulatur stehen gewöhnliche Noten.
                    Clef::TabStandard => usual,
                    own => own,
                };
                staff
                    .clef_track
                    .push(ClefChange::new(id()?, change.anchor, clef));
            }
            for change in &first.key_track {
                let own = KeyChange::new(id()?, change.anchor, change.signature.clone());
                staff.key_track.push(own);
            }
            let bars = score.measures.iter();
            staff.measures = bars.map(|m| StaffMeasure::empty(m.id())).collect();
            part.staves.push(staff);
            fits(&all.instruments)?;
            if tab {
                "Tabulatur koppeln"
            } else {
                "Zeile koppeln"
            }
        }
        Change::Unstaff { index } => {
            let part = all.instruments.get_mut(index).ok_or(missing)?;
            if part.staves.len() < 2 {
                return Err("Die letzte Zeile bleibt erhalten.".into());
            }
            let last = part.staves.pop().ok_or(missing)?;
            // Köpfe dieses Instruments auf der entfernten Zeile kehren heim.
            let most = part.staves.len() as i64;
            for (i, staff) in part.staves.iter_mut().enumerate() {
                let events = staff.measures.iter_mut();
                for event in events.flat_map(|m| m.voices.voices.iter_mut().flatten()) {
                    if i as i64 + i64::from(event.look.staff) >= most {
                        event.look.staff = 0;
                    }
                }
            }
            clear(&mut all, &[last]);
            "Zeile entfernen"
        }
    };
    all.staves = view_staves(&all.instruments);
    let kept: Vec<_> = all.staves.iter().map(|s| s.staff_id).collect();
    let gone = score.staves().map(velin_model::Staff::id);
    let gone: Vec<_> = gone.filter(|s| !kept.contains(s)).collect();
    let command = Box::new(SetEnsembleCommand::new(score.id(), name, all));
    session.execute(super::place::cleaned(document, command, &gone)?)?;
    Ok(())
}

/// Gleich benannte Instrumente erhalten laufende Nummern ab 1, Streicher
/// wie üblich römische.
fn numbered(instruments: &[Instrument]) -> Vec<(String, String)> {
    let same = |a: &Instrument, b: &Instrument| a.long_name == b.long_name;
    let name = |(i, part): (usize, &Instrument)| {
        if instruments.iter().filter(|other| same(part, other)).count() == 1 {
            return (part.long_name.clone(), part.short_name.clone());
        }
        let earlier = instruments[..i].iter().filter(|other| same(part, other));
        let number = earlier.count() + 1;
        let strings = profile(&part.profile_id).is_some_and(|p| p.family == Family::Strings);
        let number = match (strings, number) {
            (true, 1..=8) => {
                ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"][number - 1].to_owned()
            }
            _ => number.to_string(),
        };
        (
            format!("{} {number}", part.long_name),
            format!("{} {number}", part.short_name),
        )
    };
    instruments.iter().enumerate().map(name).collect()
}

/// Liste für den Besetzungsdialog.
pub(super) fn list(doc: &Document, lens: &Lens) -> Value {
    let score = &doc.scores[0];
    let (hide, kept) = place::sparing(doc, lens);
    let above = place::above(doc);
    let meterless = place::meterless(doc);
    let names = numbered(&score.instruments);
    let rows = score.instruments.iter().zip(names).map(|(part, name)| {
        let sounds = |bar: &usize| {
            let events = part.staves.iter().filter_map(|s| s.measures.get(*bar));
            let mut events = events.flat_map(|m| m.voices.voices.iter().flatten());
            events.any(|e| matches!(e.kind, EventKind::Chord { .. }))
        };
        json!({
            "name": name.0, "long": part.long_name, "short": part.short_name,
            "family": profile(&part.profile_id).map(|p| p.family.names().0),
            "profile": part.profile_id, "strings": fret::strings(part).is_some(), "staves": part.staves.len(), "kept": kept.contains(&part.id()), "above": above.contains(&part.id()), "meterless": meterless.contains(&part.id()),
            "style": place::style(doc, &part.id()),
            "range": part.playing_range.map(|r| [r.extended.low, r.extended.high].map(|p| p.semitones().numerator() / p.semitones().denominator())),
            "bars": (0..score.measures.len()).filter(sounds).count()
        })
    });
    json!({"instruments": rows.collect::<Vec<_>>(), "sparing": hide})
}
/// Ausgeblendete Zeilen je System, leer solange alle stehen. Ein Instrument
/// weicht nur ganz, und nur wo es weder Noten noch Zeichen hat. Das erste
/// System nennt immer die ganze Besetzung.
pub(super) fn silent(
    doc: &Document,
    lens: &Lens,
    bars: &[velin_layout::Bar],
    lines: &[(i8, Vec<Vec<velin_layout::Entry>>)],
    labels: &[Value],
) -> Vec<Vec<bool>> {
    let score = &doc.scores[0];
    let (hide, kept) = place::sparing(doc, lens);
    if !hide || !lens.parts(score).is_empty() || lens.endless {
        return Vec::new();
    }
    let rows = bars.last().map_or(0, |b| b.row + 1);
    let mut busy = vec![vec![false; lines.len()]; rows];
    for (staff, (_, own)) in lines.iter().enumerate() {
        for (bar, entries) in bars.iter().zip(own) {
            busy[bar.row][staff] |= entries.iter().any(|e| !e.heads.is_empty());
        }
    }
    let number = |m: &Value, key: &str| m[key].as_u64().unwrap_or(0) as usize;
    for mark in labels.iter().filter(|m| m["all"] != true) {
        let (staff, from) = (number(mark, "staff"), number(mark, "slot"));
        let to = number(mark, "end").max(from + 1);
        for bar in bars {
            if bar.start < to && bar.start + bar.ticks as usize > from {
                busy[bar.row][staff] = true;
            }
        }
    }
    let mut hidden = vec![vec![false; lines.len()]; rows];
    for (row, busy) in busy.iter().enumerate().skip(1) {
        let mut first = 0;
        for part in &score.instruments {
            let own = first..first + part.staves.len();
            first = own.end;
            if !kept.contains(&part.id()) && !busy[own.clone()].contains(&true) {
                hidden[row][own].fill(true);
            }
        }
        if !hidden[row].contains(&false) {
            hidden[row].fill(false);
        }
    }
    hidden
}
/// Suchtreffer im Katalog und Vorlagen mit passendem Namen.
pub(super) fn catalog(text: &str) -> Value {
    let found: Vec<_> = search(text)
        .into_iter()
        .map(|p| {
            json!({"id":p.id,"name":p.names().0,"family":p.family.names().0,
                "kit":!velin_instruments::beats(p.id).is_empty(),
                "range":[p.comfortable.0,p.comfortable.1]})
        })
        .collect();
    let templates: Vec<_> = TEMPLATES
        .iter()
        .map(|t| {
            let seats = t.instruments.iter().map(|s| Seat::read(s));
            let names = seats.filter_map(|s| profile(s.id).map(|p| p.names().0));
            json!({"id":t.id,"name":t.name(),"group":t.group(),"common":t.common,
                "meter":t.meter,"instruments":t.instruments,
                "parts":names.collect::<Vec<_>>()})
        })
        .collect();
    let drums = (35..=81).map(|key| json!({"key":key,"name":velin_instruments::drum_name(key)}));
    let drums: Vec<_> = drums.collect();
    json!({"found": found, "templates": templates, "drums": drums})
}

/// Einzug der ersten und aller weiteren Akkoladen für die Namen links davon.
/// Ein einzelnes Instrument steht im Kopf der Seite und braucht keinen.
pub(super) fn inset(score: &Score, lens: &Lens) -> [f64; 2] {
    if score.instruments.len() < 2 || lens.part(score).is_some() {
        return [0.; 2];
    }
    let parts = lens.parts(score);
    let mut names = numbered(&score.instruments);
    if !parts.is_empty() {
        names = parts.iter().map(|&p| names[p].clone()).collect();
    }
    let width = |name: &String| 7.8 * f64::from(u8::try_from(name.chars().count()).unwrap_or(40));
    let room = |widest: f64| (widest + 72. - 80.).clamp(0., 170.).round();
    let long = names.iter().map(|n| width(&n.0)).fold(0., f64::max);
    let short = names.iter().map(|n| width(&n.1)).fold(0., f64::max);
    [room(long), room(short)]
}

/// Zeilenbild einer Akkolade in Einheiten der Seite.
pub(super) fn frame(doc: &Document, lens: &Lens) -> Result<Value> {
    let score = &doc.scores[0];
    let format = super::place::format(doc, lens);
    let message = "Diese Partitur enthält ein Instrument oder einen Schlüssel, den die Ansicht noch nicht zeigt.";
    fits(&score.instruments)?;
    let mut parts = lens.parts(score);
    let excerpt = !parts.is_empty();
    if !excerpt {
        parts = (0..score.instruments.len()).collect();
    }
    let shown: Vec<_> = parts.iter().map(|&i| &score.instruments[i]).collect();
    let names = numbered(&score.instruments);
    let names: Vec<_> = parts.iter().map(|&i| names[i].clone()).collect();
    let mut staves = Vec::new();
    let mut spans = Vec::new();
    let mut groups = Vec::new();
    let meterless = place::meterless(doc);
    let mut y = 0.;
    // Zeilen eines Instruments stehen dichter beieinander als fremde.
    for (i, part) in shown.iter().enumerate() {
        if part.staves.is_empty() {
            return Err(message.into());
        }
        let from = staves.len();
        for (k, staff) in part.staves.iter().enumerate() {
            let first = staff.clef_track.first().ok_or(message)?;
            let look = clefs::look(first.clef, fret::uncapped(part)).ok_or(message)?;
            let tab = rules::rule(staff.staff_type).tab;
            // Eingabe beginnt bei C4, im Bassbereich eine Oktave tiefer.
            let home = match &part.kit {
                Some(kit) => kit::home(kit),
                None if look.middle < -3 => -7,
                None => 0,
            };
            if !staves.is_empty() {
                y += format.gaps[usize::from(k == 0)];
            }
            let mut row = json!({
                "y": y, "clef": look.glyph, "clef_y": look.y, "middle": look.middle, "shift": look.shift,
                "id": staff.id().to_string(), "home": home, "instrument": parts[i], "part": k, "parts": part.staves.len(),
                "name": names[i].0, "short": names[i].1,
                "hands": profile(&part.profile_id).is_some_and(|p| p.staves.len() > 1)
            });
            if meterless.contains(&part.id()) || staff.source.is_some() && tab.is_some() {
                row["meterless"] = true.into();
            }
            if staff.source.is_some() {
                row["coupled"] = true.into();
            }
            if let Some(rhythm) = tab {
                row["tab"] = fret::describe(part, rhythm);
            } else if fret::strings(part).is_some() {
                row["board"] = fret::describe(part, false);
            }
            if let Some(kit) = &part.kit {
                row["kit"] = kit::describe(kit)?;
            }
            staves.push(row);
        }
        spans.push((from, staves.len() - 1));
        if part.staves.len() > 1 {
            groups.push(json!({"from":from,"to":staves.len() - 1,"brace":true}));
        }
    }
    let family = |i: usize| profile(&shown[i].profile_id).map(|p| p.family);
    let mut lines: Vec<(usize, usize)> = Vec::new();
    // Mensurstriche stehen zwischen Singstimmen, ohne solche zwischen allen.
    let mut between = Vec::new();
    let mut i = 0;
    while i < spans.len() {
        let mut end = i;
        let grouped = |k: usize| shown[k].staves.len() == 1 && family(k).is_some();
        while end + 1 < spans.len()
            && family(end + 1) == family(i)
            && grouped(i)
            && grouped(end + 1)
        {
            end += 1;
        }
        if end > i {
            groups.push(json!({"from":spans[i].0,"to":spans[end].1,"brace":false}));
        }
        // Singstimmen behalten eigene Taktstriche, damit der Text frei steht.
        if format.between && end > i && family(i) == Some(Family::Voice) {
            between.push(lines.len());
            lines.push((spans[i].0, spans[end].1));
        } else if family(i) == Some(Family::Voice) {
            lines.extend(&spans[i..=end]);
        } else {
            lines.push((spans[i].0, spans[end].1));
        }
        i = end + 1;
    }
    if format.between && between.is_empty() && staves.len() > 1 {
        lines = vec![(0, staves.len() - 1)];
        between.push(0);
    }
    let most = format.page.lowest - 180.;
    if y > most {
        for staff in &mut staves {
            let old = staff["y"].as_f64().unwrap_or(0.);
            staff["y"] = (old * most / y).into();
        }
        y = most;
    }
    // Ein Klavier behält sechs Akkoladen, einzelne Zeilen stehen dichter.
    let most = if staves.len() == 1 { 12. } else { 6. };
    let usual = velin_layout::BETWEEN;
    let apart = usual * format.page.between;
    let top = velin_layout::FIRST.min(format.page.top);
    // Kleinere Noten, größeres Papier und engere Systeme fassen mehr.
    let more = ((format.page.lowest - top) / 1215.).max(1.) * (y + usual) / (y + apart);
    let most = (most * more.max(1.)).round();
    let rows = match format.rows {
        Some(rows) => rows as f64,
        None => (((format.page.lowest - top - y) / (y + apart)).floor() + 1.).clamp(1., most),
    };
    let [first, further] = inset(score, lens).map(|i| i + 80. + format.shift);
    let first = first + format.indent;
    let label = if shown.len() == 1 {
        match lens.voice(score) {
            Some(voice) => format!("{}, Stimme {}", names[0].0, voice + 1),
            None => names[0].0.clone(),
        }
    } else {
        String::new()
    };
    Ok(json!({
        "staves": staves, "rows": rows as u8,
        "part": lens.wanted(score), "title": lens.title(score),
        "gathers": excerpt && shown.len() == 1, "written": lens.written, "single": lens.single, "endless": lens.endless, "flow": lens.flow,
        "groups": groups, "lines": lines, "between": between, "label": label, "left": [first, further], "page": format.state
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;

    fn ask(e: &mut Editor, command: &Value) -> Value {
        e.request(command.to_string().as_bytes())
    }
    fn ok(e: &mut Editor, command: &Value) -> Value {
        let reply = ask(e, command);
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    fn create(ensemble: &[&str]) -> (Editor, Value) {
        let mut e = Editor::new().unwrap();
        let state = ok(
            &mut e,
            &json!({"op":"create","count":4,"meter":"4/4","title":"Probe","ensemble":ensemble}),
        );
        (e, state)
    }
    fn note(e: &mut Editor, staff: usize, slot: usize, pitch: i32, alter: i32) -> Value {
        ok(
            e,
            &json!({"op":"insert","staff":staff,"slot":slot,"pitch":pitch,"length":-2,"dotted":false,"alter":alter}),
        )
    }
    fn first_head(e: &Editor, staff: usize) -> NoteHead {
        let score = &e.session.document().scores[0];
        let events = &score.staff_at(staff).unwrap().measures[0].voices.voices[0];
        let EventKind::Chord { heads } = &events[0].kind else {
            panic!("Kein Akkord")
        };
        heads[0].clone()
    }

    #[test]
    fn every_template_and_profile_opens_saves_and_plays() -> Result<()> {
        let singles = PROFILES.iter().map(|p| vec![p.id]);
        for ensemble in TEMPLATES
            .iter()
            .map(|t| t.instruments.clone())
            .chain(singles)
        {
            let (mut e, state) = create(&ensemble);
            let count = state["frame"]["staves"].as_array().unwrap().len();
            for staff in 0..count {
                let middle = state["frame"]["staves"][staff]["middle"].as_i64().unwrap();
                let state = note(&mut e, staff, 0, middle as i32, 1);
                let event = &state["events"].as_array().unwrap().iter();
                let event = event
                    .clone()
                    .find(|x| x["staff"] == staff && x["slot"] == 0);
                // Ein Set hat nur auf manchen Höhen einen Schlag.
                if state["frame"]["staves"][staff]["kit"].is_null() {
                    assert_eq!(event.unwrap()["pitches"], json!([middle]), "{ensemble:?}");
                }
            }
            assert!(
                e.player(0, 1., None, false, Guests::default()).is_some(),
                "{ensemble:?}"
            );
            e.session.document().validate()?;
        }
        Ok(())
    }
    /// Klingendes H3 wird für die B-Klarinette als cis1 gespeichert.
    #[test]
    fn transposing_instruments_store_written_pitch() {
        let (mut e, _) = create(&["bb-clarinet", "violoncello"]);
        note(&mut e, 0, 0, -1, 0);
        let head = first_head(&e, 0);
        assert_eq!(head.written.step(), PitchStep::C);
        assert_eq!(head.written.alteration().numerator(), 1);
        assert_eq!(head.sounding.semitones().numerator(), 59);
        // Verschoben zum Cello bleibt der Klang, die Schreibweise wechselt.
        ok(
            &mut e,
            &json!({"op":"shift","staff":0,"slot":0,"last":0,"to":1}),
        );
        let head = first_head(&e, 1);
        assert_eq!(head.written.step(), PitchStep::B);
        assert_eq!(head.sounding.semitones().numerator(), 59);
    }
    #[test]
    fn instruments_come_and_go_as_single_steps() {
        let (mut e, _) = create(&["violin", "violoncello"]);
        note(&mut e, 1, 0, -7, 0);
        ok(
            &mut e,
            &json!({"op":"expression","staff":1,"slot":0,"end":null,"text":"ff"}),
        );
        let before = e.session.document().clone();
        let state = ok(
            &mut e,
            &json!({"op":"ensemble","action":"add","profile":"viola"}),
        );
        let names: Vec<_> = state["frame"]["staves"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["name"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(names, ["Violine", "Viola", "Violoncello"]);
        assert_eq!(state["marks"][0]["staff"], 2);
        ok(&mut e, &json!({"op":"undo"}));
        assert_eq!(e.session.document().scores, before.scores);
        assert_eq!(e.session.document().mixer, before.mixer);

        // Zwei gleiche Instrumente werden nummeriert.
        let state = ok(
            &mut e,
            &json!({"op":"ensemble","action":"add","profile":"violin"}),
        );
        assert_eq!(state["frame"]["staves"][1]["name"], "Violine II");
        let moved = ok(
            &mut e,
            &json!({"op":"ensemble","action":"move","index":2,"to":0}),
        );
        assert_eq!(moved["events"][0]["staff"], 0);
        // Entfernen nimmt Noten und Zeichen mit, ein Schritt holt sie zurück.
        let less = ok(
            &mut e,
            &json!({"op":"ensemble","action":"remove","index":0}),
        );
        assert_eq!(less["marks"], json!([]));
        assert_eq!(e.session.document().mixer.tracks.len(), 2);
        let back = ok(&mut e, &json!({"op":"undo"}));
        assert_eq!(back["marks"][0]["value"], "ff");
        ok(
            &mut e,
            &json!({"op":"ensemble","action":"remove","index":0}),
        );
        ok(
            &mut e,
            &json!({"op":"ensemble","action":"remove","index":0}),
        );
        assert!(
            ask(
                &mut e,
                &json!({"op":"ensemble","action":"remove","index":0})
            )["error"]
                .is_string()
        );
    }
    #[test]
    fn dynamics_belong_to_one_instrument() -> Result<()> {
        let (mut e, _) = create(&["violin", "violoncello"]);
        note(&mut e, 0, 0, 6, 0);
        note(&mut e, 1, 0, -7, 0);
        ok(
            &mut e,
            &json!({"op":"expression","staff":1,"slot":0,"end":null,"text":"ff"}),
        );
        let timeline =
            velin_playback::Timeline::piano(&e.session.document().scores[0], 0, 1., None)?;
        let loud: Vec<_> = timeline.notes.iter().map(|n| n.velocity).collect();
        assert_eq!(loud.len(), 2);
        assert_ne!(loud[0], loud[1]);
        Ok(())
    }
    #[test]
    fn range_and_size_limits_are_reported() {
        let (mut e, _) = create(&["violin"]);
        assert_eq!(note(&mut e, 0, 0, -7, 0)["events"][0]["beyond"], 2);
        assert_eq!(note(&mut e, 0, 48 * U, 6, 0)["events"][1]["beyond"], 0);
        for _ in 1..MAX_STAVES {
            ok(
                &mut e,
                &json!({"op":"ensemble","action":"add","profile":"flute"}),
            );
        }
        let full = ask(
            &mut e,
            &json!({"op":"ensemble","action":"add","profile":"flute"}),
        );
        assert!(full["error"].as_str().unwrap().contains("64"));
        assert_eq!(ask(&mut e, &json!({"op":"state"}))["frame"]["rows"], 1);
        assert!(
            ask(
                &mut e,
                &json!({"op":"ensemble","action":"add","profile":"kazoo"})
            )["error"]
                .is_string()
        );
    }

    fn names(state: &Value) -> Vec<&str> {
        let staves = state["frame"]["staves"].as_array().unwrap();
        staves.iter().map(|s| s["name"].as_str().unwrap()).collect()
    }
    /// MS-001 und MS-002: freie Besetzung und Vorlage.
    #[test]
    fn two_flutes_with_piano_and_the_quartet_template() {
        let (e, state) = create(&["flute", "flute", "piano"]);
        assert_eq!(e.session.document().scores[0].instruments.len(), 3);
        assert_eq!(names(&state), ["Flöte 1", "Flöte 2", "Klavier", "Klavier"]);
        let quartet = TEMPLATES.iter().find(|t| t.name() == "Streichquartett");
        let (_, state) = create(&quartet.unwrap().instruments);
        assert_eq!(
            names(&state),
            ["Violine I", "Violine II", "Viola", "Violoncello"]
        );
    }
    /// MS-319: Neue Zeilen tragen Namen in der gewählten Sprache, gefunden wird
    /// in beiden, und vorhandene Namen bleiben stehen.
    #[test]
    fn names_follow_the_language() {
        let (mut e, _) = create(&["violin", "piano"]);
        ok(
            &mut e,
            &json!({"op":"prefer","english":true,"speak":true,"delay":500}),
        );
        let state = ok(
            &mut e,
            &json!({"op":"ensemble","action":"add","profile":"flute"}),
        );
        assert!(names(&state).contains(&"Flute"));
        assert!(names(&state).contains(&"Klavier"));
        for word in ["Geige", "Violine", "violin"] {
            assert_eq!(catalog(word)["found"][0]["name"], "Violin");
        }
        for (text, wanted) in [
            ("Eb major", "Es-Dur"),
            ("f# minor", "fis-Moll"),
            ("B♭ major", "B-Dur"),
            ("b minor", "h-Moll"),
            ("D dorian", "D dorisch"),
            ("C sharp minor", "cis-Moll"),
        ] {
            let own =
                json!({"op":"key","text":text,"first":0,"last":0,"notes":"keep","preview":true});
            assert_eq!(ok(&mut e, &own)["name"], wanted);
        }
        ok(
            &mut e,
            &json!({"op":"prefer","english":false,"speak":false,"delay":500}),
        );
        assert_eq!(catalog("violin")["found"][0]["name"], "Violine");
    }
    /// MS-063: Noten, Taktwechsel und Kanäle folgen ihrem Instrument.
    #[test]
    fn an_oboe_moves_above_the_flute_with_everything() {
        let (mut e, _) = create(&["flute", "oboe"]);
        note(&mut e, 0, 0, 7, 0);
        note(&mut e, 1, 48 * U, 9, 0);
        ok(
            &mut e,
            &json!({"op":"meter","first":2,"last":2,"text":"3/4"}),
        );
        let by_id = |e: &Editor| {
            let mut parts = e.session.document().scores[0].instruments.clone();
            parts.sort_by_key(|p| p.profile_id.clone());
            parts
        };
        let before = by_id(&e);
        let mixer = e.session.document().mixer.clone();
        let state = ok(
            &mut e,
            &json!({"op":"ensemble","action":"move","index":1,"to":0}),
        );
        assert_eq!(names(&state), ["Oboe", "Flöte"]);
        assert_eq!(state["events"][0]["pitches"], json!([9]));
        assert_eq!(state["bars"][2]["numerator"], 3);
        assert_eq!(by_id(&e), before);
        assert_eq!(e.session.document().mixer, mixer);
    }
    /// MS-072: Klammern bleiben nach neuem Umbruch bestehen.
    #[test]
    fn woodwinds_share_a_bracket_and_the_piano_a_brace() {
        let (mut e, state) = create(&["flute", "oboe", "bb-clarinet", "piano"]);
        let groups = json!([
            {"from":0,"to":2,"brace":false}, {"from":3,"to":4,"brace":true}
        ]);
        let sorted = |state: &Value| {
            let mut list = state["frame"]["groups"].as_array().unwrap().clone();
            list.sort_by_key(|g| g["from"].as_u64());
            Value::from(list)
        };
        assert_eq!(sorted(&state), groups);
        let state = ok(&mut e, &json!({"op":"extend","after":0,"count":9}));
        assert_eq!(state["bars"][12]["row"], 2);
        assert_eq!(sorted(&state), groups);
    }
    /// Zwischenstände kommen beim nächsten Öffnen vollständig zurück.
    #[test]
    fn an_ensemble_survives_saving() -> Result<()> {
        let path = std::env::temp_dir().join(format!("velin-{}.velin", id()?));
        let (mut e, _) = create(&["bb-clarinet", "viola", "piano"]);
        note(&mut e, 0, 0, 2, -1);
        let saved = ok(&mut e, &json!({"op":"save","path":path}));
        let mut other = Editor::new()?;
        let opened = ok(&mut other, &json!({"op":"open","path":path}));
        std::fs::remove_file(&path)?;
        assert_eq!(opened["frame"], saved["frame"]);
        assert_eq!(opened["events"], saved["events"]);
        Ok(())
    }
}
