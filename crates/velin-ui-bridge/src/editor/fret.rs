//! Saiten, Bünde und Kapodaster. Der Klang einer Note steht fest, ihre Lage
//! auf dem Griffbrett folgt daraus. Gespeichert wird nur die gewählte Saite.
use super::musicxml::Out;
use super::notes::{Place, Shape, Work};
use super::*;
use std::borrow::Cow;
use velin_format::xml::Node;
use velin_layout::{Around, Entry, Face};
use velin_model::{StaffType, StringFret};
use velin_notation::{EnharmonicPreference, KeyAlterations};
pub(super) use velin_tuning::strings;
use velin_tuning::{Board, midi};

const NONE: &str =
    "Dieses Instrument hat kein Griffbrett. Gitarren, E-Bass und Ukulele haben eins.";

/// Verschiebung der Schreibweise durch einen Kapodaster.
fn interval(capo: u8) -> Transposition {
    const STEPS: [i16; 13] = [0, 1, 1, 2, 2, 3, 3, 4, 5, 5, 6, 6, 7];
    let capo = capo.min(12);
    Transposition::new(STEPS[usize::from(capo)], i16::from(capo))
}
fn less(from: Transposition, by: Transposition) -> Transposition {
    Transposition::new(
        from.diatonic_steps() - by.diatonic_steps(),
        from.chromatic_semitones() - by.chromatic_semitones(),
    )
}
fn capo(part: &Instrument) -> u8 {
    part.strings.as_ref().map_or(0, |s| s.capo)
}
/// Transposition des Instruments ohne Kapodaster.
pub(super) fn uncapped(part: &Instrument) -> Transposition {
    less(part.transposition, interval(capo(part)))
}
/// Anteil des Kapodasters in einem Takt.
pub(super) fn raised(score: &Score, staff: usize, bar: usize) -> Transposition {
    let own = score.instrument_at(staff);
    let own = own.filter(|p| score.change_at(p, bar).is_none());
    interval(own.map_or(0, capo))
}
/// Transposition einer Zeile ohne Kapodaster.
pub(super) fn pure(score: &Score, staff: usize, bar: usize) -> Transposition {
    less(
        score.transposition_at(staff, bar),
        raised(score, staff, bar),
    )
}
/// Zeilentyp einer neuen Tabulatur. Steht sie allein, zeigt sie den Rhythmus.
pub(super) fn staff_type(part: &Instrument, rhythm: bool) -> Result<StaffType> {
    let count = strings(part).ok_or(NONE)?.open.len();
    let own = StaffType::new(StaffFamily::Tab, u8::try_from(count)?)?;
    Ok(own.styled(150, rhythm)?)
}
/// Gleicht die Linien der Tabulaturen an die Zahl der Saiten an.
pub(super) fn fit(part: &mut Instrument) {
    let Some(count) = strings(part).and_then(|s| u8::try_from(s.open.len()).ok()) else {
        return;
    };
    for staff in &mut part.staves {
        let track = staff.type_track.iter_mut().map(|c| &mut c.staff_type);
        for own in track.chain([&mut staff.staff_type]) {
            if own.family() == StaffFamily::Tab
                && let Ok(new) = StaffType::new(StaffFamily::Tab, count)
                && let Ok(new) = new.styled(own.spacing(), own.rhythm())
            {
                *own = new;
            }
        }
    }
}
pub(super) fn describe(part: &Instrument, rhythm: bool) -> Value {
    let own = strings(part);
    json!({"rhythm":rhythm,"open":own.as_ref().map(|s| &s.open),"frets":own.as_ref().map(|s| s.frets),
        "capo":capo(part),"fixed":own.is_some_and(|s| s.fixed)})
}
/// Saite ab 1 und Bund je Kopf, wie die Tabulatur sie zeigt.
pub(super) fn places(
    score: &Score,
    line: usize,
    bar: usize,
    heads: &[NoteHead],
) -> Vec<Option<(usize, u8)>> {
    let Some(board) = Board::at(score, line, bar) else {
        return vec![None; heads.len()];
    };
    let own = board.places(heads).into_iter();
    own.map(|p| p.map(|(string, fret)| (string + 1, fret)))
        .collect()
}
/// Saite und Bund je Kopf eines Einsatzes.
pub(super) fn of_event(
    score: &Score,
    event: &Event,
    heads: &[NoteHead],
) -> Vec<Option<(usize, u8)>> {
    let line = score.staves().position(|s| s.id() == event.staff_id);
    let bar = score.measures.iter();
    let bar = bar.map(Measure::id).position(|m| m == event.measure_id);
    match (line, bar) {
        (Some(line), Some(bar)) => places(score, line, bar, heads),
        _ => Vec::new(),
    }
}
/// Griffangabe einer Note aus einer Datei.
pub(super) fn read(note: &Node) -> Option<StringFret> {
    let own = note.child("notations")?.child("technical")?;
    let string = own.number::<u8>("string")?;
    let fret = own.number::<u8>("fret")?;
    ((1..=12).contains(&string) && fret <= 36).then_some(StringFret { string, fret })
}
/// Leere Saiten ab der höchsten und Kapodaster aus den Angaben einer Datei.
pub(super) fn tuning(part: &Node) -> Option<(Vec<u8>, u8)> {
    let own = part.children.iter().flat_map(|m| m.all("attributes"));
    let mut own = own.flat_map(|a| a.all("staff-details"));
    let own = own.find(|d| d.child("staff-tuning").is_some())?;
    let mut lines = Vec::new();
    for line in own.all("staff-tuning") {
        let step = "CDEFGAB".find(line.value("tuning-step")?.trim())?;
        let step = [0, 2, 4, 5, 7, 9, 11].get(step)?;
        let alter: i32 = line.number("tuning-alter").unwrap_or(0);
        let octave: i32 = line.number("tuning-octave")?;
        let key = u8::try_from(12 * (octave + 1) + step + alter).ok()?;
        lines.push((line.attribute("line")?.parse::<u8>().ok()?, key));
    }
    // Die erste Linie liegt unten und trägt die tiefste Saite.
    lines.sort_unstable_by(|a, b| b.cmp(a));
    let open = lines.into_iter().map(|l| l.1).collect();
    Some((open, own.number("capo").unwrap_or(0)))
}
/// Leere Saiten und Kapodaster einer Tabulatur, die unterste Linie zuerst.
pub(super) fn write_tuning(out: &mut Out, part: &Instrument) {
    let Some(own) = strings(part) else { return };
    let steps = [
        ("C", 0),
        ("C", 1),
        ("D", 0),
        ("D", 1),
        ("E", 0),
        ("F", 0),
        ("F", 1),
        ("G", 0),
        ("G", 1),
        ("A", 0),
        ("A", 1),
        ("B", 0),
    ];
    for (i, key) in own.open.iter().rev().enumerate() {
        let (step, alter) = steps[usize::from(key % 12)];
        out.open(&format!("staff-tuning line=\"{}\"", i + 1));
        out.leaf("tuning-step", step);
        if alter != 0 {
            out.leaf("tuning-alter", alter);
        }
        out.leaf("tuning-octave", i32::from(key / 12) - 1);
        out.shut("staff-tuning");
    }
    if capo(part) > 0 {
        out.leaf("capo", capo(part));
    }
}
/// Instrument mit so vielen Saiten, wie die Tabulatur Linien hat.
pub(super) fn guess(part: &Node) -> &'static str {
    // Auch die höchste Saite eines Basses liegt unter der h-Saite.
    if let Some((open, _)) = tuning(part) {
        let deep = open.iter().max().is_some_and(|k| *k <= 50);
        return if deep { "bass-guitar" } else { "guitar-nylon" };
    }
    let details = part.children.iter().flat_map(|m| m.all("attributes"));
    let mut details = details.flat_map(|a| a.all("staff-details"));
    match details.find_map(|d| d.number::<u8>("staff-lines").filter(|n| *n != 5)) {
        Some(4) => "bass-guitar",
        _ => "guitar-nylon",
    }
}
/// Eine Stimme ohne ihre letzte Zeile, wenn diese eine Tabulatur ist. Dort
/// stehen dieselben Noten ein zweites Mal.
pub(super) fn untabbed(part: &Node) -> (Cow<'_, Node>, bool) {
    let attributes = || part.children.iter().flat_map(|m| m.all("attributes"));
    let staves = attributes().filter_map(|a| a.number::<usize>("staves"));
    let last = staves.max().unwrap_or(1).to_string();
    let tab = |c: &Node| c.value("sign") == Some("TAB") && c.attribute("number") == Some(&last);
    if last == "1" || !attributes().any(|a| a.all("clef").any(tab)) {
        return (Cow::Borrowed(part), false);
    }
    let mut own = part.clone();
    for node in own.children.iter_mut().flat_map(|m| &mut m.children) {
        if node.name == "note" && node.value("staff") == Some(&last) {
            // Nur die erste Note eines Akkords rückt die Zeit weiter.
            let still = node.child("chord").is_some() || node.child("grace").is_some();
            let time = node.child("duration").filter(|_| !still).cloned();
            *node = Node::new("forward", time.into_iter().collect());
        }
    }
    for measure in &mut own.children {
        let idle = |n: &Node| n.name == "forward" && n.children.is_empty();
        measure.children.retain(|n| !idle(n));
    }
    (Cow::Owned(own), true)
}
/// Dasselbe Dokument ohne gekoppelte Zeilen, `None`, wenn es keine hat.
pub(super) fn uncoupled(document: &Document) -> Option<Document> {
    let score = document.scores.first()?;
    if score.staves().all(|s| s.source.is_none()) {
        return None;
    }
    let mut own = document.clone();
    for part in &mut own.scores[0].instruments {
        part.staves.retain(|s| s.source.is_none());
    }
    Some(own)
}
/// Macht aus einem Einsatz Zahlen auf Saiten.
pub(super) fn dress(
    entry: &mut Entry,
    places: &[Option<(usize, u8)>],
    rhythm: bool,
    harmonics: &[bool],
    dead: &[bool],
    coupled: bool,
) {
    let rule = |string: usize| i8::try_from(2 * string).unwrap_or(0);
    let lines = entry.rule.lines;
    let first = velin_layout::Rule {
        lines,
        tab: Some(rhythm),
        ..entry.rule
    }
    .first();
    let old = std::mem::take(&mut entry.heads);
    let held = std::mem::take(&mut entry.held);
    // Mit Rhythmus verbindet ein Bogen die Zahlen, sonst stehen gehaltene
    // Töne in Klammern.
    let ties = std::mem::take(&mut entry.ties);
    let entering = std::mem::take(&mut entry.entering);
    let bows = std::mem::take(&mut entry.bows);
    entry.faces.clear();
    let mut free = (0..usize::from(lines)).filter(|s| !places.contains(&Some((s + 1, 0))));
    for (i, ((step, _), place)) in old.iter().zip(places).enumerate() {
        let string = match place {
            Some((string, _)) => string - 1,
            None => free.next().unwrap_or(0),
        };
        let own = first + rule(string);
        if entry.heads.iter().any(|h| h.0 == own) {
            continue;
        }
        entry.heads.push((own, 0));
        if rhythm {
            let own_bows = bows.iter().filter(|b| b.step == *step);
            let moved = own_bows.map(|b| velin_layout::Bow { step: own, ..*b });
            entry.bows.extend(moved);
            let lists = [
                (&ties, &mut entry.ties),
                (&held, &mut entry.held),
                (&entering, &mut entry.entering),
            ];
            for (from, to) in lists {
                if from.contains(step) {
                    to.push(own);
                }
            }
        }
        let around = if dead.get(i) == Some(&true) {
            Around::Dead
        } else if !rhythm && held.contains(step) {
            Around::Held
        } else if harmonics.get(i) == Some(&true) {
            Around::Harmonic
        } else {
            Around::Nothing
        };
        let face = Face::Fret(place.map(|p| p.1), around);
        entry.faces.push((own, face));
        entry.shows.push((own, velin_layout::Show::Never));
    }
    if coupled {
        // Artikulation und Halsrichtung gehören der Notenzeile darüber.
        entry.signs.clear();
        entry.stem = None;
    }
    entry.fingers.clear();
    entry.before.clear();
    entry.after.clear();
    entry.strokes = 0;
    entry.cross = None;
    entry.rolled = false;
    entry.wrapped = false;
    if !rhythm {
        entry.bare = true;
        entry.share = (0, 0);
        entry.open = true;
    }
}

/// Neue Stimmung der Saiten oder ein Kapodaster. Was fehlt, bleibt.
#[derive(Deserialize)]
pub(super) struct Wish {
    staff: usize,
    open: Option<Vec<u8>>,
    frets: Option<u8>,
    capo: Option<u8>,
    /// Bundzahlen zählen weiter ab dem Sattel.
    fixed: Option<bool>,
    /// Beim Umstimmen bleiben die Bünde und der Klang folgt.
    #[serde(default)]
    keep_frets: bool,
}
impl Wish {
    /// Stimmung aus einer Datei. Die Töne klingen weiter wie dort.
    pub(super) const fn tuned(staff: usize, open: Vec<u8>, capo: u8, frets: Option<u8>) -> Self {
        Self {
            staff,
            open: Some(open),
            frets,
            capo: Some(capo),
            fixed: None,
            keep_frets: false,
        }
    }
}
/// Zahl der Bünde, wenn eine Datei über die üblichen hinausgeht.
pub(super) fn reached(part: &Node) -> Option<u8> {
    let notes = part.children.iter().flat_map(|m| m.all("note"));
    let most = notes.filter_map(read).map(|p| p.fret).max()?;
    (most > 22).then_some(most)
}
pub(super) fn tune(session: &mut DocumentSession, wish: &Wish) -> Result<()> {
    let score = &session.document().scores[0];
    let missing = "Diese Notenzeile gibt es nicht.";
    let part = score.instrument_at(wish.staff).ok_or(missing)?;
    let index = score.instruments.iter().position(|p| p.id() == part.id());
    let old = strings(part).ok_or(NONE)?;
    let mut new = old.clone();
    if let Some(open) = &wish.open {
        new.open.clone_from(open);
    }
    new.frets = wish.frets.unwrap_or(new.frets);
    new.capo = wish.capo.unwrap_or(new.capo);
    new.fixed = wish.fixed.unwrap_or(new.fixed);
    if !new.is_valid() {
        return Err("Möglich sind 1 bis 12 Saiten, 1 bis 36 Bünde und ein Kapodaster bis zum zwölften Bund.".into());
    }
    if new == old {
        return Ok(());
    }
    let same = wish.keep_frets && new.open.len() == old.open.len();
    let changes: Vec<_> = (0..score.measures.len())
        .map(|bar| score.change_at(part, bar).is_some())
        .collect();
    let (before, after) = (Board::new(&old), Board::new(&new));
    super::switch::write(
        session,
        index.ok_or(missing)?,
        "Saiten stimmen",
        |part, _| {
            if same {
                for staff in &mut part.staves {
                    for (bar, measure) in staff.measures.iter_mut().enumerate() {
                        if changes[bar] {
                            continue;
                        }
                        for event in measure.voices.voices.iter_mut().flatten() {
                            if let EventKind::Chord { heads } = &mut event.kind {
                                follow(heads, &before, &after)?;
                            }
                        }
                    }
                }
            }
            let base = uncapped(part);
            let by = interval(new.capo);
            part.transposition = Transposition::new(
                base.diatonic_steps() + by.diatonic_steps(),
                base.chromatic_semitones() + by.chromatic_semitones(),
            );
            if let Some(range) = &mut part.playing_range
                && new.open != old.open
            {
                let pitch =
                    |n: u8| Rational64::new(i64::from(n), 1).map(|n| SoundingPitch::new(n, 0));
                let low = new.open.iter().min().copied().unwrap_or(40);
                let high = new.open.iter().max().copied().unwrap_or(64);
                let (low, high) = (pitch(low)?, pitch((high + new.frets).min(127))?);
                range.extended = SoundingRange::new(low, high);
                // Tief gestimmt endet auch der einfache Bereich früher.
                let ends = range.simple.high.semitones() > high.semitones();
                let simple = if ends { high } else { range.simple.high };
                range.simple = SoundingRange::new(low, simple);
            }
            part.strings = Some(new);
            fit(part);
            Ok(())
        },
    )
}
/// Köpfe behalten Saite und Bund und klingen nach der neuen Stimmung.
fn follow(heads: &mut [NoteHead], before: &Board, after: &Board) -> Result<()> {
    let places = before.places(heads);
    for (head, place) in heads.iter_mut().zip(places) {
        let Some((string, fret)) = place else {
            continue;
        };
        head.string_fret = Some(StringFret {
            string: u8::try_from(string + 1)?,
            fret,
        });
        let by = i16::from(after.open[string]) - i16::from(before.open[string]);
        if by == 0 {
            continue;
        }
        let way = interval(u8::try_from(by.abs())?);
        let way = match by < 0 {
            true => Transposition::new(-way.diatonic_steps(), -way.chromatic_semitones()),
            false => way,
        };
        let mut written = velin_notation::transpose_by_interval(head.written, way)?;
        if written.alteration().numerator().abs() > 1 {
            let key = KeyAlterations::NEUTRAL;
            written = velin_notation::respell(written, key, EnharmonicPreference::Key)?;
        }
        head.written = written;
        let sound = head.sounding;
        let semitones = sound
            .semitones()
            .checked_add(Rational64::new(i64::from(by), 1)?)?;
        head.sounding = SoundingPitch::new(semitones, sound.fine_millicents());
    }
    Ok(())
}

/// Ein Bund auf einer Saite. Steht dort schon ein Ton, ändert er sich.
#[derive(Deserialize)]
pub(super) struct Press {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    length: i8,
    #[serde(default)]
    dotted: u8,
    tuplet: Option<Shape>,
    /// Saite ab 1.
    string: usize,
    /// Bund, wie die Tabulatur ihn zählt.
    fret: u8,
}
pub(super) fn press(session: &mut DocumentSession, wish: &Press) -> Result<()> {
    let names = ("event.fret", "Bund eingeben", "Enter fret");
    super::notes::run(session, names, |work| {
        let (lane, slot) = (wish.lane, wish.slot);
        let bar = work.grid.locate(slot)?.0;
        let board = Board::at(work.score, lane.staff, bar).ok_or(NONE)?;
        let string = wish.string.checked_sub(1).filter(|s| *s < board.open.len());
        let string = string.ok_or("Diese Saite gibt es nicht.")?;
        if wish.fret > board.frets {
            return Err(format!("Das Griffbrett endet am Bund {}.", board.frets).into());
        }
        let midi = board.open[string] + wish.fret;
        let written = super::notes::played(work, lane, slot, &[midi], "")?[0];
        let place = Place { lane, slot };
        if super::look::unslash(work, place, &[written])? {
            let EventKind::Chord { heads } = &work.event_mut(place)?.kind else {
                return Err("Kein Einsatz gewählt".into());
            };
            let own = [heads[0].id()];
            return hold(work, lane, &own, string, wish.fret);
        }
        let known = work.at(lane, slot)?.and_then(|e| match &e.kind {
            EventKind::Chord { heads } => Some((e.id(), heads)),
            EventKind::Rest(_) => None,
        });
        let here = |heads: &[NoteHead]| {
            let own = board.places(heads).into_iter();
            own.zip(heads)
                .find(|(p, _)| p.is_some_and(|p| p.0 == string))
                .map(|(_, h)| h.id())
        };
        // Derselbe Ton darf auf einer zweiten Saite noch einmal klingen.
        let twin = known.and_then(|(_, heads)| {
            let concert = work.concert(lane, slot);
            let wanted = concert.show(written).ok().map(super::written_height);
            let old = here(heads);
            let mut others = heads.iter().filter(|h| Some(h.id()) != old);
            others.find(|h| Some(height(concert, h)) == wanted)
        });
        let mut stay = Vec::new();
        if let Some((_, heads)) = known {
            // Die übrigen Töne bleiben, wo sie stehen.
            for (place, head) in board.places(heads).into_iter().zip(heads) {
                if let Some((s, fret)) = place.filter(|p| p.0 != string) {
                    stay.push((work.edit.chain(head.id()), s, fret));
                }
            }
        }
        let old = known.and_then(|(event, heads)| Some((event, here(heads)?)));
        let chain = if let Some((event, old)) = old {
            let chain = work.edit.chain(old);
            let new = work.head(place, event, written)?;
            work.change(lane, &chain, |e| {
                super::notes::adopt(e, &chain, &new);
            })?;
            chain
        } else if let Some(twin) = twin {
            let own = work.edit.chain(twin.id());
            super::notes::join(work, place, &own, written)?
        } else {
            let value = (wish.length, wish.dotted);
            super::notes::set(work, place, value, wish.tuplet, &[written])?;
            let events = work.edit.events(lane, bar)?;
            let offset = work.grid.locate(slot)?.1;
            let event = events.iter().find(|e| e.offset == offset);
            let EventKind::Chord { heads } = &event.ok_or("Kein Einsatz gewählt")?.kind else {
                return Err("Kein Einsatz gewählt".into());
            };
            let own = heads.iter().find(|h| h.written == written);
            work.edit.chain(own.ok_or("Kein Einsatz gewählt")?.id())
        };
        stay.push((chain, string, wish.fret));
        for (chain, string, fret) in stay {
            hold(work, lane, &chain, string, fret)?;
        }
        Ok(())
    })
}
/// Schreibt die Saite an alle verbundenen Köpfe.
fn hold(
    work: &mut Work<'_>,
    lane: Lane,
    chain: &[ObjectId],
    string: usize,
    fret: u8,
) -> Result<()> {
    let own = StringFret {
        string: u8::try_from(string + 1)?,
        fret,
    };
    work.change(lane, chain, |e| {
        if let EventKind::Chord { heads } = &mut e.kind {
            let mut all = heads.iter_mut().filter(|h| chain.contains(&h.id()));
            all.by_ref().for_each(|h| h.string_fret = Some(own));
        }
    })
}

/// Setzt einen Ton auf eine andere Saite, sein Klang bleibt.
#[derive(Deserialize)]
pub(super) struct Shift {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    #[serde(default)]
    pitch: Option<i32>,
    /// Saiten nach unten, negativ nach oben.
    by: i32,
    /// Beim Ziehen genau so viele Saiten, sonst die nächste freie.
    #[serde(default)]
    exact: bool,
    /// Unter gleichen Tönen dieser Kopf.
    #[serde(default)]
    head: Option<usize>,
    /// Beginn des letzten Einsatzes, wenn es mehrere sind.
    #[serde(default)]
    last: Option<usize>,
}
/// Setzt die gezogenen Töne genau `by` Saiten weiter. Ohne `pitch` sind es
/// alle Töne eines Griffs, ohne freien Platz bleibt alles, wie es ist.
fn carry(work: &mut Work<'_>, wish: &Shift) -> Result<()> {
    let lane = wish.lane;
    let first = work.grid.locate(wish.slot)?.0;
    let last = wish.last.unwrap_or(wish.slot).max(wish.slot);
    let mut all = Vec::new();
    for (slot, _, event) in work.spans(lane, first)? {
        if slot < wish.slot || slot > last {
            continue;
        }
        let EventKind::Chord { heads } = &event.kind else {
            continue;
        };
        let bar = work.grid.locate(slot)?.0;
        let board = Board::at(work.score, lane.staff, bar).ok_or(NONE)?;
        let concert = work.concert(lane, slot);
        let places = board.places(heads);
        let named = wish.head.filter(|h| {
            let own = heads.get(*h).map(|h| height(concert, h));
            own.is_some() && own == wish.pitch
        });
        let named = named.or_else(|| {
            let mut all = heads.iter();
            all.position(|h| Some(height(concert, h)) == wish.pitch)
        });
        if wish.pitch.is_some() && named.is_none() {
            return Err("Wähle zuerst einen Ton.".into());
        }
        let mut next = places.clone();
        for (i, head) in heads.iter().enumerate() {
            if wish.pitch.is_some() && named != Some(i) {
                continue;
            }
            let sound = midi(head).ok_or("Dieser Ton liegt auf keiner Saite.")?;
            let from = places[i].ok_or("Dieser Ton liegt auf keiner Saite.")?.0;
            let string = i32::try_from(from)? + wish.by;
            let string = usize::try_from(string).ok();
            let place = string.and_then(|s| {
                let fret = sound.checked_sub(*board.open.get(s)?)?;
                (fret <= board.frets).then_some((s, fret))
            });
            next[i] = Some(place.ok_or("Auf dieser Saite gibt es den Ton nicht.")?);
        }
        for (i, own) in next.iter().enumerate() {
            if own.is_some_and(|o| next[..i].iter().flatten().any(|p| p.0 == o.0)) {
                return Err("Auf dieser Saite liegt schon ein Ton.".into());
            }
        }
        for (head, place) in heads.iter().zip(next) {
            all.extend(place.map(|p| (head.id(), p)));
        }
    }
    if all.is_empty() {
        return Err("Wähle zuerst einen Ton.".into());
    }
    for (head, (string, fret)) in all {
        let chain = work.edit.chain(head);
        hold(work, lane, &chain, string, fret)?;
    }
    Ok(())
}
pub(super) fn shift(session: &mut DocumentSession, wish: &Shift) -> Result<()> {
    let names = ("event.string", "Saite wechseln", "Change string");
    super::notes::run(session, names, |work| {
        if wish.exact {
            return carry(work, wish);
        }
        let (lane, slot) = (wish.lane, wish.slot);
        let bar = work.grid.locate(slot)?.0;
        let board = Board::at(work.score, lane.staff, bar).ok_or(NONE)?;
        let event = work.at(lane, slot)?.ok_or("Kein Einsatz gewählt")?;
        let EventKind::Chord { heads } = &event.kind else {
            return Err("Eine Pause liegt auf keiner Saite.".into());
        };
        let concert = work.concert(lane, slot);
        let places = board.places(heads);
        let own = heads
            .iter()
            .position(|h| Some(height(concert, h)) == wish.pitch);
        let own = own.ok_or("Wähle zuerst einen Ton.")?;
        let sound = midi(&heads[own]).ok_or("Dieser Ton liegt auf keiner Saite.")?;
        let step = wish.by.signum();
        let mut string = places[own].map_or(-1, |p| p.0 as i32);
        // Die nächste freie Saite, auf der dieser Ton liegt.
        let target = loop {
            string += step;
            let next = usize::try_from(string).ok();
            let Some(next) = next.filter(|s| *s < board.open.len()) else {
                return Err("In dieser Richtung liegt der Ton auf keiner freien Saite.".into());
            };
            let fret = sound.checked_sub(board.open[next]);
            let taken = places.iter().flatten().any(|p| p.0 == next);
            if let Some(fret) = fret.filter(|f| *f <= board.frets && !taken) {
                break (next, fret);
            }
        };
        for (i, place) in places.iter().enumerate() {
            let place = if i == own { Some(target) } else { *place };
            if let Some((string, fret)) = place {
                let chain = work.edit.chain(heads[i].id());
                hold(work, lane, &chain, string, fret)?;
            }
        }
        Ok(())
    })
}
