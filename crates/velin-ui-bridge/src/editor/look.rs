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
    /// Stichnoten, mit Tonhöhe nur dieser Kopf.
    Small,
    Slash {
        slash: SlashLook,
    },
    /// Ob Schrägstriche den Akkord ihres Symbols und Stichnoten sich selbst
    /// spielen.
    Sound {
        on: bool,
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

/// Eine Pause höher, tiefer oder an anderer Stelle. Pausen in Lücken gibt es
/// nur im Bild, sie entstehen dabei wirklich.
#[derive(Deserialize)]
pub(super) struct Rested {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    /// Gezeigter Wert, falls dort noch kein Einsatz steht.
    length: i8,
    #[serde(default)]
    dotted: u8,
    /// Linienabstände nach oben.
    #[serde(default)]
    by: i8,
    /// Neue Stelle. Was dazwischen steht, rückt dafür an ihren Platz.
    target: Option<usize>,
}
pub(super) fn rested(session: &mut DocumentSession, wanted: &Rested) -> Result<()> {
    let names = ("rest.move", "Pause verschieben", "Move rest");
    run(session, names, |work| {
        let place = Place {
            lane: wanted.lane,
            slot: wanted.slot,
        };
        let own = work.at(place.lane, place.slot)?;
        if own.is_some_and(|e| matches!(e.kind, EventKind::Chord { .. })) {
            return Err("Wähle zuerst eine Pause.".into());
        }
        let long = match own {
            Some(event) => work.grid.duration(event)?,
            None => work.sounding(place, TickGrid::value(wanted.length, wanted.dotted)?, &[])?,
        };
        if let Some(target) = wanted.target.filter(|t| *t != place.slot) {
            if own.is_some_and(|e| !e.tuplet_ids.is_empty()) {
                return Err("Eine Pause in einer Teilung bleibt an ihrer Stelle.".into());
            }
            // Die Pause tauscht den Platz mit allem bis zu ihrem Ziel.
            let ahead = target > place.slot;
            let (from, to) = match ahead {
                true => (place.slot + long, target + long),
                false => (target, place.slot),
            };
            if to > work.grid.end() {
                return Err("In dieser Richtung ist kein Platz mehr.".into());
            }
            let mut items = Vec::new();
            for bar in work.grid.locate(from)?.0..=work.grid.locate(to - 1)?.0 {
                for (start, end, event) in work.spans(place.lane, bar)? {
                    if start >= to || end <= from {
                        continue;
                    }
                    if start < from || end > to {
                        return Err(
                            "Dort endet keine Note. Ziehe die Pause bis zu einem Einsatz.".into(),
                        );
                    }
                    if !event.tuplet_ids.is_empty() {
                        return Err("Eine Pause wandert nicht über eine Teilung.".into());
                    }
                    items.push(super::phrase::Item {
                        start,
                        end,
                        event: event.clone(),
                    });
                }
            }
            super::phrase::take(work, place.lane, &items)?;
            for mut item in items {
                for at in [&mut item.start, &mut item.end] {
                    *at = if ahead { *at - long } else { *at + long };
                }
                super::phrase::lay(work, place.lane, item, true)?;
            }
            if let Some(event) = own {
                let id = event.id();
                let bar = work.grid.locate(place.slot)?.0;
                let events = work.edit.events_mut(place.lane, bar)?;
                events.retain(|e| e.id() != id);
                let item = super::phrase::Item {
                    start: target,
                    end: target + long,
                    event: event.clone(),
                };
                super::phrase::lay(work, place.lane, item, true)?;
            }
            return Ok(());
        }
        if wanted.by == 0 {
            return Ok(());
        }
        if own.is_none() {
            if !work.is_free(place.lane, place.slot, place.slot + long, &[])? {
                return Err("Wähle zuerst eine Pause.".into());
            }
            work.put(place, (wanted.length, wanted.dotted), &[], None)?;
        }
        let event = work.event_mut(place)?;
        let raise = event.look.raise.saturating_add(wanted.by);
        if !(-12..=12).contains(&raise) {
            return Err("Weiter lässt sich die Pause nicht verschieben.".into());
        }
        event.look.raise = raise;
        Ok(())
    })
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
        let (mut targets, mut found) = (Vec::new(), false);
        for bar in work.grid.locate(first)?.0..=work.grid.locate(last)?.0 {
            for (start, _, event) in work.spans(wanted.lane, bar)? {
                let chord = matches!(event.kind, EventKind::Chord { .. });
                // Zu Stichnoten gehören auch die Pausen dazwischen.
                let rest = matches!(wanted.step, Step::Small) && last > first;
                if (first..=last).contains(&start) && (chord || rest) {
                    targets.push((bar, event.id()));
                    found |= chord;
                }
            }
        }
        if !found {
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
                    Step::Small => {
                        let mut own = heads.iter().filter(|h| meant(concert, h));
                        event.look.small || own.all(|h| h.look.small)
                    }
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
                Step::Small if wanted.pitch.is_none() => look.small = !all,
                Step::Slash { slash } => {
                    look.slash = slash;
                    look.silent &= slash != SlashLook::None;
                }
                Step::Sound { on } if look.slash != SlashLook::None => look.silent = !on,
                Step::Sound { on } => {
                    let own = |h: &NoteHead| h.look.small;
                    let heads =
                        matches!(&event.kind, EventKind::Chord { heads } if heads.iter().all(own));
                    if !look.small && !heads {
                        return Err("Stumm werden nur Stichnoten und Schrägstriche.".into());
                    }
                    look.silent = !on;
                    event.playback = if on {
                        PlaybackMode::Auto
                    } else {
                        PlaybackMode::Off
                    };
                }
                Step::Reset => *look = EventLook::default(),
                _ => {}
            }
            // Schrägstriche haben keine eigene Tonhöhe, sie spielen den
            // Akkord, dessen Symbol gerade gilt.
            let slash = event.look.slash != SlashLook::None;
            if slash != slashed {
                event.playback = if slash {
                    PlaybackMode::Off
                } else {
                    PlaybackMode::Auto
                };
            }
            if matches!(wanted.step, Step::Small) {
                shrink(event, wanted.pitch.is_some().then_some(!all), |h| {
                    meant(concert, h)
                });
                found = true;
                continue;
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
/// Fasst kleine Köpfe aus einer Datei zusammen und lässt stumme schweigen.
pub(super) fn settle(event: &mut Event) {
    let some =
        matches!(&event.kind, EventKind::Chord { heads } if heads.iter().any(|h| h.look.small));
    let silent = std::mem::take(&mut event.look.silent);
    if some {
        shrink(event, Some(true), |h| h.look.small);
        if silent && event.look.small {
            event.look.silent = true;
            event.playback = PlaybackMode::Off;
        }
    }
}
/// Ordnet kleine Köpfe: Sind es alle, ist es eine Stichnote. `one` ändert nur
/// die gemeinten Köpfe. Was wieder groß ist, klingt auch wieder.
fn shrink(event: &mut Event, one: Option<bool>, meant: impl Fn(&NoteHead) -> bool) {
    let EventKind::Chord { heads } = &mut event.kind else {
        return;
    };
    let whole = event.look.small;
    for head in heads.iter_mut() {
        head.look.small = match one {
            None => false,
            Some(on) if meant(head) => on,
            Some(_) => head.look.small || whole,
        };
    }
    if one.is_some() {
        event.look.small = heads.iter().all(|h| h.look.small);
        if event.look.small {
            heads.iter_mut().for_each(|h| h.look.small = false);
        }
    }
    if !event.look.small && event.look.slash == SlashLook::None && event.look.silent {
        event.look.silent = false;
        event.playback = PlaybackMode::Auto;
    }
}
/// Ein Schrägstrich mit eigenem Wert an einer Stelle.
#[derive(Deserialize)]
pub(super) struct Strum {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    length: i8,
    #[serde(default)]
    dotted: u8,
    tuplet: Option<super::notes::Shape>,
}
pub(super) fn strum(session: &mut DocumentSession, wish: &Strum) -> Result<()> {
    let names = (
        "event.slash",
        "Schrägstrich schreiben",
        "Write rhythm slash",
    );
    run(session, names, |work| {
        if work.kit(wish.lane).is_some() {
            return Err("Schrägstriche stehen in Zeilen mit Tonhöhen.".into());
        }
        let place = Place {
            lane: wish.lane,
            slot: wish.slot,
        };
        let value = (wish.length, wish.dotted);
        TickGrid::value(value.0, value.1)?;
        let chord = |e: &Event| matches!(e.kind, EventKind::Chord { .. });
        if !work.at(place.lane, place.slot)?.is_some_and(chord) {
            super::notes::set(work, place, value, wish.tuplet, &[spell(6, 0)?])?;
        }
        // Über den Taktstrich gehaltene Werte bestehen aus mehreren Teilen.
        let event = work.event_mut(place)?;
        let EventKind::Chord { heads } = &event.kind else {
            return Err("Kein Einsatz gewählt".into());
        };
        let first = heads[0].id();
        let chain = work.edit.chain(first);
        work.change(place.lane, &chain, |event| {
            event.look.slash = SlashLook::Rhythm;
            event.playback = PlaybackMode::Off;
        })
    })
}
/// Noten oder eine Pause treten an die Stelle eines Schrägstrichs. Liefert,
/// ob dort einer stand.
pub(super) fn unslash(
    work: &mut Work<'_>,
    place: Place,
    pitches: &[velin_model::WrittenPitch],
) -> Result<bool> {
    let slashed = |e: &&Event| e.look.slash != SlashLook::None;
    let Some(old) = work.at(place.lane, place.slot)?.filter(slashed) else {
        return Ok(false);
    };
    let heads = pitches.iter().map(|p| work.head(place, old.id(), *p));
    let heads = heads.collect::<Result<Vec<_>>>()?;
    let event = work.event_mut(place)?;
    event.look.slash = SlashLook::None;
    event.look.silent = false;
    event.playback = PlaybackMode::Auto;
    event.kind = match heads.is_empty() {
        true => super::notes::rest(),
        false => EventKind::Chord { heads },
    };
    Ok(true)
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

/// Schrägstriche einer Tabulatur stehen in der Mitte, ihre Hälse wie die der
/// Bundzahlen außerhalb der Saiten.
pub(super) fn strike(event: &Event, entry: &mut Entry) {
    let slash = event.look.slash;
    if slash == SlashLook::None || entry.heads.is_empty() {
        return;
    }
    let stem = entry.stem;
    let own = entry.bare;
    dress(event, entry);
    let middle = (entry.rule.first() + entry.rule.last()) / 2;
    entry.heads = vec![(middle, 0)];
    entry.faces = vec![(middle, slant(event))];
    entry.shows = vec![(middle, Show::Never)];
    entry.stem = stem;
    entry.bare |= own;
}
/// Welche Köpfe ein Kreuz sind, auf einer Saite heißt das gedämpft.
pub(super) fn crossed(event: &Event) -> Vec<bool> {
    let EventKind::Chord { heads } = &event.kind else {
        return Vec::new();
    };
    let cross = |h: &velin_model::NoteHead| h.look.shape == Some(StrokeHead::Cross);
    heads.iter().map(cross).collect()
}
/// Kopf eines Schrägstrichs, gedämpft ein Kreuz.
fn slant(event: &Event) -> Face {
    match crossed(event).first() {
        Some(true) => Face::Cross,
        _ => Face::Slash,
    }
}
/// Überträgt das Aussehen eines Einsatzes in den Notensatz.
pub(super) fn dress(event: &Event, entry: &mut Entry) {
    let EventKind::Chord { heads } = &event.kind else {
        entry.raise = event.look.raise;
        entry.small = event.look.small;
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
    entry.small = look.small;
    entry.tilt = look.tilt;
    entry.fan = match look.fan {
        FanLook::None => 0,
        FanLook::Spread => 1,
        FanLook::Close => -1,
    };
    if look.slash != SlashLook::None {
        entry.heads = vec![(0, 0)];
        entry.faces = vec![(0, slant(event))];
        entry.shows = vec![(0, Show::Never)];
        // Der Schrägstrich steht für den ganzen Griff, ein Bogen genügt.
        for list in [&mut entry.ties, &mut entry.held, &mut entry.entering] {
            if !list.is_empty() {
                *list = vec![0];
            }
        }
        for leaving in [true, false] {
            let mut first = true;
            entry
                .bows
                .retain(|b| b.leaving != leaving || std::mem::take(&mut first));
        }
        entry.bows.iter_mut().for_each(|b| b.step = 0);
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
        if own.small && !look.small {
            entry.little.push(step);
        }
    }
}
/// Abweichungen von der Vorgabe für die Anzeige, sonst nichts.
pub(super) fn describe(event: &Event) -> Option<Value> {
    let EventKind::Chord { heads } = &event.kind else {
        let EventLook { raise, small, .. } = event.look;
        return (raise != 0 || small)
            .then(|| json!({"staff": 0, "raise": raise, "small": small, "heads": []}));
    };
    let plain = |h: &NoteHead| h.look == HeadLook::default();
    if event.look == EventLook::default() && heads.iter().all(plain) {
        return None;
    }
    let own: Vec<_> = heads
        .iter()
        .map(|h| {
            json!({"shape": h.look.shape, "sign": h.look.sign, "flipped": h.look.flipped,
                "small": h.look.small || event.look.small,
                "color": h.look.color.map(hex)})
        })
        .collect();
    let look = event.look;
    Some(
        json!({"stem": look.stem, "longer": look.longer, "beam": look.beam,
        "tilt": look.tilt, "fan": look.fan, "staff": look.staff,
        "slash": look.slash, "silent": look.silent, "hidden": look.hidden, "small": look.small, "heads": own}),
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
    /// Stichnoten zeichnen kleiner und klingen, bis man sie stumm schaltet.
    #[test]
    fn cue_notes_shrink_whole_chords_or_one_head() {
        let mut e = piece(&[4, 5, 6, 7]);
        let usual = plan(&mut e);
        look(&mut e, 0, 1, json!({"action":"small"}));
        let own = plan(&mut e);
        let small = |p: &Value| {
            let all = p["glyphs"].as_array().unwrap();
            all.iter().filter(|g| g[3] == 0.7).count()
        };
        assert_eq!((small(&usual), small(&own)), (0, 2));
        let state_ = state(&mut e);
        assert_eq!(state_["events"][0]["look"]["small"], true);
        // Ein Ton mehr im dritten Einsatz, nur er wird klein.
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":2 * E,"pitch":9,"length":-3}),
        );
        look(&mut e, 2, 2, json!({"action":"small","pitch":9}));
        assert_eq!(small(&plan(&mut e)), 3);
        // Beide klein ist eine ganze Stichnote, zusammen zurück auch wieder.
        look(&mut e, 2, 2, json!({"action":"small","pitch":6}));
        assert_eq!(state(&mut e)["events"][2]["look"]["small"], true);
        look(&mut e, 0, 0, json!({"action":"sound","on":false}));
        assert_eq!(state(&mut e)["events"][0]["look"]["silent"], true);
        let wrong = json!({"op":"look","staff":0,"slot":3 * E,"action":"sound","on":false});
        assert!(e.request(wrong.to_string().as_bytes())["error"].is_string());
        look(&mut e, 0, 2, json!({"action":"small"}));
        assert_eq!(small(&plan(&mut e)), 0);
        // Wieder groß klingt die Note auch wieder.
        assert!(state(&mut e)["events"][0]["look"].is_null());
        assert_eq!(
            plan(&mut e)["lines"].as_array().unwrap().len(),
            usual["lines"].as_array().unwrap().len()
        );
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(small(&plan(&mut e)), 4);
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
    /// Anschläge als Beginn in Millisekunden und Töne von tief nach hoch.
    fn struck(e: &Editor) -> Vec<(u64, Vec<u8>)> {
        let line =
            velin_playback::Timeline::piano(&e.session.document().scores[0], 0, 1., None).unwrap();
        let mut all: Vec<(u64, Vec<u8>)> = Vec::new();
        for note in &line.notes {
            let at = note.start / 48;
            match all.last_mut() {
                Some(last) if at - last.0 < 100 => last.1.push(note.midi),
                _ => all.push((at, vec![note.midi])),
            }
        }
        all.iter_mut().for_each(|a| a.1.sort_unstable());
        all
    }
    fn band(ids: &[&str]) -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":4,"meter":"4/4","title":"Slash","ensemble":ids}),
        );
        e
    }
    fn write(e: &mut Editor, staff: usize, slot: usize, length: i8) {
        let wish = json!({"op":"strum","staff":staff,"slot":slot * E,"length":length});
        ok(e, wish);
    }
    fn symbol(e: &mut Editor, staff: usize, slot: usize, text: &str) {
        let wish = json!({"op":"text","kind":"chord","staff":staff,"slot":slot * E,"text":text});
        ok(e, wish);
    }
    /// Schrägstriche schlagen den Griff des geltenden Symbols an.
    #[test]
    fn slashes_strum_the_chord_above() {
        for id in ["guitar-nylon-tablature", "electric-guitar"] {
            let mut e = band(&[id]);
            write(&mut e, 0, 0, -2);
            assert!(
                velin_playback::Timeline::piano(&e.session.document().scores[0], 0, 1., None)
                    .is_err()
            );
            symbol(&mut e, 0, 2, "C");
            symbol(&mut e, 0, 8, "G");
            symbol(&mut e, 0, 12, "N.C.");
            for (slot, length) in [(2, -3), (3, -3), (4, -2), (8, -2), (12, -2)] {
                write(&mut e, 0, slot, length);
            }
            let c = vec![48, 52, 55, 60, 64];
            let g = vec![43, 47, 50, 55, 59, 67];
            let own = struck(&e);
            let keys: Vec<_> = own.iter().map(|o| o.1.clone()).collect();
            assert_eq!(keys, [c.clone(), c.clone(), c, g.clone()], "{id}");
            // Ab von der tiefen Saite, auf dem Achtel dazwischen zurück.
            let score = &e.session.document().scores[0];
            let line = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
            let order = |range: std::ops::Range<usize>| -> Vec<u8> {
                line.notes[range].iter().map(|n| n.midi).collect()
            };
            assert_eq!(order(0..5), [48, 52, 55, 60, 64]);
            assert_eq!(order(5..10), [64, 60, 55, 52, 48]);
            assert!(line.notes[4].start > line.notes[0].start);
            // Abgeschaltet schweigt nur dieser Einsatz.
            look(&mut e, 8, 8, json!({"action":"sound","on":false}));
            assert_eq!(struck(&e).len(), 3);
            look(&mut e, 8, 8, json!({"action":"sound","on":true}));
            assert_eq!(struck(&e).last().unwrap().1, g);
        }
    }
    #[test]
    fn strums_follow_ties_shapes_and_other_parts() {
        let mut e = band(&["guitar-nylon", "electric-bass", "piano", "flute"]);
        symbol(&mut e, 0, 0, "Am/G");
        for staff in [0, 1, 2, 4] {
            write(&mut e, staff, 0, -2);
        }
        // Gitarre als Griff, Bass den tiefsten Ton, Klavier eng, Flöte nichts.
        let line = |e: &Editor, channel: u16| -> Vec<u8> {
            let score = &e.session.document().scores[0];
            let all = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
            let own = all.notes.iter().filter(|n| n.channel == channel);
            let mut own: Vec<_> = own.map(|n| n.midi).collect();
            own.sort_unstable();
            own
        };
        assert_eq!(line(&e, 0)[0], 43);
        assert!(line(&e, 0).len() > 3);
        assert_eq!(line(&e, 1), [31]);
        assert_eq!(line(&e, 2), [43, 57, 60, 64]);
        assert!(line(&e, 3).is_empty());
        // Ein eigenes Griffbild geht vor.
        ok(
            &mut e,
            json!({"op":"grip","staff":0,"slot":0,"text":"x02210"}),
        );
        assert_eq!(line(&e, 0), [45, 52, 57, 60, 64]);
        // Gebunden erklingt ein Anschlag, unter neuem Symbol ein zweiter.
        write(&mut e, 0, 2, -2);
        assert_eq!(line(&e, 0).len(), 10);
        ok(&mut e, json!({"op":"tie","staff":0,"slot":0,"length":-2}));
        assert_eq!(line(&e, 0).len(), 5);
        symbol(&mut e, 0, 2, "F");
        assert_eq!(line(&e, 0).len(), 11);
    }
    fn notes(e: &Editor) -> Vec<velin_playback::Note> {
        let score = &e.session.document().scores[0];
        velin_playback::Timeline::piano(score, 0, 1., None)
            .unwrap()
            .notes
    }
    /// Der gewählte Griff bestimmt den Klang, auch ohne gedruckt zu sein, und
    /// bleibt in jeder Datei erhalten.
    #[test]
    fn a_grip_plays_without_being_printed() {
        let mut e = band(&["guitar-steel"]);
        // Das Aussehen der Schrägstriche übersteht die Datei ebenso.
        for slot in [0, 8, 16] {
            symbol(&mut e, 0, slot, if slot == 8 { "F" } else { "C" });
            write(&mut e, 0, slot, -2);
        }
        let marks = |e: &mut Editor, kind: &str| -> Vec<Value> {
            let own = ok(e, json!({"op":"state"}));
            let own = own["marks"].as_array().unwrap().iter();
            own.filter(|m| m["kind"] == kind).cloned().collect()
        };
        let all = ok(&mut e, json!({"op":"grips","staff":0,"slot":0}));
        assert!(all["shapes"].as_array().unwrap().len() > 11);
        assert_eq!(all["shapes"][0]["strings"][1], 3);
        ok(
            &mut e,
            json!({"op":"grip","staff":0,"slot":0,"text":"8-10-10-9-8-8","shown":false,"same":true}),
        );
        let check = |e: &mut Editor| {
            assert!(marks(e, "grip").is_empty());
            let chords = marks(e, "chord");
            assert_eq!(chords.len(), 3);
            let held = |i: usize| chords[i]["hold"]["value"].as_str();
            assert!(held(0).is_some_and(|t| t.starts_with("8-10-10-9-8-8")));
            assert!(held(1).is_none() && held(2) == held(0));
            assert_eq!(chords[0]["hold"]["shown"], false);
            let own = notes(e);
            let first: Vec<_> = own[..6].iter().map(|n| (n.midi, n.pick.string)).collect();
            assert_eq!(first[0], (48, 6));
            assert_eq!(glyphs(&plan(e), '\u{e101}'), 1);
            assert_eq!(own[0].pick.fret, 8);
        };
        check(&mut e);
        for ending in ["velin", "musicxml"] {
            let path = std::env::temp_dir().join(format!("velin-{}.{ending}", id().unwrap()));
            let op = if ending == "velin" {
                "save"
            } else {
                "musicxml"
            };
            ok(&mut e, json!({"op":op,"path":path}));
            let mut again = Editor::new().unwrap();
            let op = if ending == "velin" { "open" } else { "import" };
            ok(&mut again, json!({"op":op,"path":path}));
            std::fs::remove_file(path).unwrap();
            check(&mut again);
        }
        // Einblenden ändert nur das Bild.
        ok(&mut e, json!({"op":"grip","staff":0,"slot":0,"shown":true}));
        let own = marks(&mut e, "grip");
        assert_eq!(own.len(), 1);
        assert!(own[0]["value"].as_str().unwrap().starts_with("8-10-10"));
        // Der Befehl zeigt auch die übrigen, verborgene mit ihrem Griff.
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":0,"text":"griffe"}),
        );
        let own = marks(&mut e, "grip");
        assert_eq!(own.len(), 3);
        let at = |slot: usize| own.iter().find(|m| m["slot"] == slot * E).unwrap();
        assert_eq!(at(16)["value"], at(0)["value"]);
        assert_ne!(at(8)["value"], at(0)["value"]);
    }
    /// Der gewählte Griff gehört zu seinem Akkordsymbol, auch in der Ablage.
    /// Auch zwischen engen Noten und Schrägstrichen bleibt jeder Haltebogen
    /// sichtbar. Ein Griff aus vielen Tönen zeigt nur einen.
    #[test]
    fn short_ties_stay_visible() {
        let mut e = band(&["flute", "guitar-steel", "guitar-nylon-tablature"]);
        let short = E / 2;
        for staff in 0..3 {
            for i in 0..16 {
                let op = if staff == 0 { "insert" } else { "strum" };
                let wish = json!({"op":op,"staff":staff,"slot":i * short,"pitch":2,"length":-4});
                ok(&mut e, wish);
            }
            for i in [0, 3, 9, 12] {
                let tie = json!({"op":"tie","staff":staff,"slot":i * short,"length":-4,
                    "dotted":false});
                ok(&mut e, tie);
            }
        }
        let state = ok(&mut e, json!({"op":"state"}));
        let bars = state["bars"].as_array().unwrap().len();
        for staff in 0..3 {
            let curves = state["plans"][staff * bars]["curves"].as_array().unwrap();
            assert_eq!(curves.len(), 4, "{staff}");
            for curve in curves {
                let at = |i: usize| curve[i].as_f64().unwrap();
                assert!(
                    at(1) - at(0) >= 1.4 && at(3).abs() >= 0.5,
                    "{staff}: {curve}"
                );
            }
        }
        // Der Bogen am Schrägstrich lässt sich wie jeder andere anfassen.
        assert_eq!(state["plans"][bars]["bows"].as_array().unwrap().len(), 4);
    }
    /// Vorgehört klingt ein Symbol in den Tönen der Begleitung, aber mit dem
    /// Instrument seiner Zeile.
    #[test]
    fn a_symbol_sounds_alone_as_in_the_accompaniment() {
        let mut e = band(&["guitar-steel", "piano"]);
        for staff in [0, 1] {
            symbol(&mut e, staff, 0, "C");
        }
        let grip = json!({"op":"grip","staff":0,"slot":0,"text":"8-10-10-9-8-8","shown":false});
        ok(&mut e, grip);
        ok(&mut e, json!({"op":"listen","on":true}));
        let score = &e.session.document().scores[0];
        let options = velin_playback::Options::default();
        let whole = velin_playback::Timeline::play(score, 0, 1., options).unwrap();
        let mut all: Vec<_> = whole.notes.iter().map(|n| n.midi).collect();
        let mut own = Vec::new();
        for mark in score
            .marks
            .iter()
            .filter(|m| m.kind == MarkKind::ChordSymbol)
        {
            let alone = velin_playback::Timeline::chord(score, mark.id()).unwrap();
            assert!(alone.notes.iter().all(|n| n.start == 0));
            let part = own.len();
            assert!(alone.notes.iter().all(|n| usize::from(n.channel) == part));
            // Die Gitarre greift jeden Ton auf seiner Saite.
            let strings = alone.notes.iter().filter(|n| n.pick.string > 0).count();
            assert_eq!(strings, if part == 0 { alone.notes.len() } else { 0 });
            own.push(alone.notes.iter().map(|n| n.midi).collect::<Vec<_>>());
            own.last_mut().unwrap().sort_unstable();
            all.retain(|n| !alone.notes.iter().any(|a| a.midi == *n));
        }
        assert!(own.contains(&vec![48, 55, 60, 64, 67, 72]), "{own:?}");
        assert!(all.is_empty(), "{all:?}");
        // Das Vorhören nimmt das Symbol an und gibt es nur einmal aus.
        let id = score.marks.iter().find(|m| m.kind == MarkKind::ChordSymbol);
        let id = id.unwrap().id().to_string();
        ok(&mut e, json!({"op":"audition","chord":id}));
        let order = e.order(0, 1., Some(0), false).unwrap();
        assert!(order.player(crate::editor::Guests::default()).is_some());
        assert!(e.harmony.borrow().is_empty());
        // Es klingen die Aufnahmen seines Instruments, nicht die des ersten.
        let score = &e.session.document().scores[0];
        let symbols = score.marks.iter();
        let ids: Vec<_> = symbols
            .filter(|m| m.kind == MarkKind::ChordSymbol)
            .map(|m| m.id().to_string())
            .collect();
        for (part, id) in ids.iter().enumerate() {
            ok(&mut e, json!({"op":"audition","chord":id}));
            let order = e.order(0, 1., Some(0), false).unwrap();
            let score = &e.session.document().scores[0];
            assert_eq!(order.only(score), Some(part));
        }
        let order = e.order(0, 1., Some(1), false).unwrap();
        assert_eq!(order.only(&e.session.document().scores[0]), Some(1));
    }
    #[test]
    fn a_grip_travels_with_its_symbol() {
        const OWN: &str = "8-10-10-9-8-8";
        let mut e = band(&["guitar-steel", "bass-guitar"]);
        for slot in [0, 8, 16, 24] {
            symbol(&mut e, 0, slot, if slot == 8 { "F" } else { "C" });
            write(&mut e, 0, slot, -2);
        }
        let take = |e: &mut Editor, slot: usize, text: &str| {
            ok(
                e,
                json!({"op":"grip","staff":0,"slot":slot * E,"text":text,"shown":false}),
            );
        };
        take(&mut e, 0, OWN);
        take(&mut e, 8, "133211");
        let chord = |e: &mut Editor, staff: usize, slot: usize| -> Value {
            let own = ok(e, json!({"op":"state"}));
            let mut own = own["marks"].as_array().unwrap().iter();
            let own =
                own.find(|m| m["kind"] == "chord" && m["slot"] == slot * E && m["staff"] == staff);
            own.cloned().unwrap_or(Value::Null)
        };
        let held = |e: &mut Editor, slot: usize| -> String {
            let own = chord(e, 0, slot)["hold"]["value"].clone();
            own.as_str().unwrap_or("").to_owned()
        };
        let grips = |e: &Editor| {
            let marks = &e.session.document().scores[0].marks;
            marks
                .iter()
                .filter(|m| m.kind == MarkKind::Fretboard)
                .count()
        };
        // Allein kopiert ersetzt es Symbol und Griff am Ziel.
        let id = chord(&mut e, 0, 0)["id"].clone();
        let state = ok(&mut e, json!({"op":"lift","ids":[id]}));
        assert_eq!(state["clip"]["signs"], 1);
        let stick = |staff: usize| json!({"op":"stick","staff":staff,"slot":8 * E,"last":8 * E});
        ok(&mut e, stick(0));
        assert_eq!(held(&mut e, 8), OWN);
        assert_eq!(chord(&mut e, 0, 8)["hold"]["shown"], false);
        assert_eq!(grips(&e), 2);
        // Vier Saiten greifen keinen Griff für sechs.
        ok(&mut e, stick(1));
        assert!(chord(&mut e, 1, 8)["hold"].is_null());
        assert_eq!(grips(&e), 2);
        ok(&mut e, json!({"op":"undo"}));
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(held(&mut e, 8), "133211");
        // Mit Noten: als Bereich, einzeln gewählt und dupliziert.
        let only = json!([[0, 0, 0]]);
        let block = |action: &str, only: &Value, ids: Value, skip: Value| {
            json!({"op":"block","action":action,"staff":0,"to":0,"slot":0,"end":8 * E,
                "only":only,"ids":ids,"skip":skip})
        };
        for (only, ids) in [(json!([]), json!([])), (only.clone(), json!([id]))] {
            for skip in [json!([]), json!(["sign"])] {
                ok(&mut e, block("copy", &only, ids.clone(), skip));
                ok(
                    &mut e,
                    json!({"op":"block","action":"paste","staff":0,"to":0,"slot":16 * E}),
                );
                assert_eq!(held(&mut e, 16), OWN, "{only}");
                ok(&mut e, json!({"op":"undo"}));
                assert_eq!(held(&mut e, 16), "");
            }
        }
        // Ausschneiden und Löschen lassen keinen Griff zurück.
        ok(&mut e, block("cut", &only, json!([id]), json!([])));
        assert_eq!(grips(&e), 1);
        ok(&mut e, json!({"op":"undo"}));
        ok(&mut e, json!({"op":"grip","staff":0,"slot":0,"shown":true}));
        let marks = &e.session.document().scores[0].marks;
        let shown = marks
            .iter()
            .find(|m| m.kind == MarkKind::Fretboard && m.visible);
        let shown = shown.unwrap().id().to_string();
        ok(
            &mut e,
            json!({"op":"each","list":[{"op":"remove","id":id},{"op":"remove","id":shown}]}),
        );
        assert_eq!(grips(&e), 1);
        // Ein anderer Akkord übernimmt den verborgenen Griff nicht.
        symbol(&mut e, 0, 8, "F");
        assert_eq!(held(&mut e, 8), "133211");
        symbol(&mut e, 0, 8, "Am");
        assert_eq!(held(&mut e, 8), "");
        assert_eq!(grips(&e), 0);
    }
    /// Klingende Akkordsymbole einer Gitarre folgen ebenfalls dem Griff.
    #[test]
    fn heard_symbols_use_the_grip() {
        let mut e = band(&["electric-guitar"]);
        symbol(&mut e, 0, 0, "C");
        ok(&mut e, json!({"op":"listen","on":true}));
        let keys = |e: &Editor| notes(e).iter().map(|n| n.midi).collect::<Vec<_>>();
        assert_eq!(keys(&e), [48, 52, 55, 60, 64]);
        ok(
            &mut e,
            json!({"op":"grip","staff":0,"slot":0,"text":"x35553","shown":false}),
        );
        assert_eq!(keys(&e), [48, 55, 60, 64, 67]);
        assert!(notes(&e).iter().all(|n| n.pick.string > 0));
    }
    /// Zwischen den Schlägen streicht das Plektrum zurück, Finger nicht.
    #[test]
    fn written_chords_alternate_the_stroke() {
        let first = |id: &str, slot: usize| {
            let mut e = band(&[id]);
            for at in 0..2 {
                ok(
                    &mut e,
                    json!({"op":"insert","staff":0,"slot":at * E,"pitch":0,"length":-3}),
                );
                for pitch in [2, 4, 7] {
                    ok(
                        &mut e,
                        json!({"op":"insert","staff":0,"slot":at * E,"pitch":pitch,"length":-3,"chord":true}),
                    );
                }
            }
            let own = notes(&e);
            assert_eq!(own.len(), 8);
            let own = &own[4 * slot..4 * slot + 4];
            let begin = own.iter().map(|n| n.start).min().unwrap();
            let early: Vec<_> = own.iter().filter(|n| n.start == begin).collect();
            (early.len(), early[0].midi)
        };
        assert_eq!(first("electric-guitar", 0).0, 4);
        let (count, highest) = first("electric-guitar", 1);
        assert_eq!(count, 1);
        assert!(highest >= 60);
        assert_eq!(first("guitar-nylon", 1).0, 4);
    }
    /// Ein Kreuz dämpft die Saite, in Noten, Tabulatur und Schrägstrichen.
    #[test]
    fn a_cross_mutes_the_string() {
        let mut e = band(&["guitar-steel"]);
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":0,"pitch":2,"length":-2}),
        );
        symbol(&mut e, 0, 2, "C");
        write(&mut e, 0, 2, -2);
        assert!(notes(&e).iter().all(|n| !n.pick.dead));
        look(&mut e, 0, 2, json!({"action":"head","shape":"cross"}));
        let own = notes(&e);
        assert_eq!(own.len(), 6);
        assert!(own.iter().all(|n| n.pick.dead && n.pick.string > 0));
        let own = plan(&mut e);
        assert_eq!((glyphs(&own, '\u{e0a9}'), glyphs(&own, '\u{e101}')), (2, 0));
        let mut e = band(&["guitar-nylon-tablature"]);
        ok(
            &mut e,
            json!({"op":"fret","staff":0,"slot":0,"string":3,"length":-2,"fret":7}),
        );
        assert_eq!(plan(&mut e)["numbers"][0][0], "7");
        look(&mut e, 0, 0, json!({"action":"head","shape":"cross"}));
        assert_eq!(plan(&mut e)["numbers"][0][0], "X");
        // Ein Klavier kennt keine Saiten zum Dämpfen.
        let mut e = band(&["piano"]);
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":0,"pitch":2,"length":-2}),
        );
        look(&mut e, 0, 0, json!({"action":"head","shape":"cross"}));
        assert!(notes(&e).iter().all(|n| !n.pick.dead));
    }
    #[test]
    fn slashes_stand_in_the_tablature() {
        let mut e = band(&["guitar-nylon-tablature"]);
        write(&mut e, 0, 0, -3);
        write(&mut e, 0, 1, -3);
        let own = plan(&mut e);
        assert_eq!(glyphs(&own, '\u{e101}'), 2);
        assert!(own["numbers"].is_null());
        // Hälse und Balken stehen auch dort, wo sonst nur Bünde sind.
        assert!(own["lines"].as_array().unwrap().len() >= 2);
        // Ein Bund ersetzt den Schrägstrich.
        ok(
            &mut e,
            json!({"op":"fret","staff":0,"slot":0,"string":1,"length":-3,"fret":3}),
        );
        let own = plan(&mut e);
        assert_eq!(glyphs(&own, '\u{e101}'), 1);
        assert_eq!(own["numbers"].as_array().unwrap().len(), 1);
        assert_eq!(struck(&e).len(), 1);
        // Und umgekehrt: Der Griff bleibt unter dem Schrägstrich erhalten.
        write(&mut e, 0, 0, -3);
        look(&mut e, 0, 0, json!({"action":"slash","slash":"none"}));
        assert_eq!(struck(&e)[0].1, [67]);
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
