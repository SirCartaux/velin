//! First editable piano view. All mutations use the shared command session.
mod expression;
mod key;
mod meter;
mod range;
mod recovery;
mod transpose;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::PathBuf;
use velin_command::{
    AddChordHeadCommand, DeleteEventCommand, DocumentSession, InsertEventCommand,
    RemoveChordHeadCommand, ReplaceKindCommand, SetEventValueCommand, SetHeadPitchCommand,
};
use velin_model::*;
use velin_time::Rational64;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const STEPS: [PitchStep; 7] = [
    PitchStep::C,
    PitchStep::D,
    PitchStep::E,
    PitchStep::F,
    PitchStep::G,
    PitchStep::A,
    PitchStep::B,
];
fn id() -> Result<ObjectId> {
    Ok(ObjectId::new_v4()?)
}
fn written_height(pitch: WrittenPitch) -> i32 {
    (i32::from(pitch.octave()) - 4) * 7 + pitch.step() as i32
}
fn height(head: &NoteHead) -> i32 {
    written_height(head.written)
}
fn spell(height: i8, alter: i8) -> Result<WrittenPitch> {
    if !(-21..=21).contains(&height) {
        return Err("Ton außerhalb des Bereichs".into());
    }
    if !(-1..=1).contains(&alter) {
        return Err("Ungültiges Vorzeichen".into());
    }
    Ok(WrittenPitch::new(
        STEPS[height.rem_euclid(7) as usize],
        4 + height.div_euclid(7),
        Rational64::new(i64::from(alter), 1)?,
    ))
}
const MAX_BARS: usize = 256;
fn piano(count: usize, meter: TimeSignature, title: &str) -> Result<Document> {
    if !(1..=MAX_BARS).contains(&count) {
        return Err("Wähle zwischen 1 und 256 Takten.".into());
    }
    let mut doc = Document::new(id()?, Metadata::new(title, "", "", "de"));
    let mut score = Score::new(id()?, "Klavier");
    for _ in 0..count {
        score.measures.push(Measure::from_signature(
            id()?,
            meter.clone(),
            Barline::Single,
            Barline::Single,
        )?);
    }
    let mut view = ScoreView::new(id()?, "Partitur", ViewKind::Master, PitchDisplay::Sounding);
    let mut source = ViewSource::new(score.id());
    let mut piano = Instrument::new(id()?, "piano", "Klavier", "Klav.", Transposition::IDENTITY);
    let channel = id()?;
    let range = SoundingRange::new(
        SoundingPitch::new(Rational64::new(21, 1)?, 0),
        SoundingPitch::new(Rational64::new(108, 1)?, 0),
    );
    piano.playing_range = Some(PlayingRange::new(range, range));
    piano.sound_channel = Some(channel);
    doc.mixer.tracks.push(MixerTrack::new(
        channel,
        "Klavier",
        MixerTarget::Instrument {
            instrument_id: piano.id(),
        },
    ));
    for clef in [
        Clef::G {
            line: 2,
            octave_shift: 0,
        },
        Clef::F {
            line: 4,
            octave_shift: 0,
        },
    ] {
        let mut staff = Staff::new(id()?, piano.id(), StaffType::new(StaffFamily::Standard, 5)?);
        staff.clef_track.push(ClefChange::new(
            id()?,
            TimeAnchor::measure_start(score.measures[0].id()),
            clef,
        ));
        staff.measures = score
            .measures
            .iter()
            .map(|m| StaffMeasure::empty(m.id()))
            .collect();
        source.staves.push(ViewStaff {
            staff_id: staff.id(),
            voices: VoiceMask::ALL,
        });
        piano.staves.push(staff);
    }
    score.instruments.push(piano);
    view.sources.push(source);
    doc.master_view = Some(view.id());
    doc.views.push(view);
    let style = id()?;
    doc.style = Some(style);
    doc.styles.push(Style::new(style, "Buch"));
    doc.scores.push(score);
    Ok(doc)
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Request {
    State,
    Copy {
        staff: usize,
        slot: usize,
        last: usize,
    },
    Paste {
        staff: usize,
        slot: usize,
        #[serde(default)]
        scale: i8,
    },
    Repeat {
        staff: usize,
        slot: usize,
        last: usize,
    },
    Key(key::Params),
    Transpose(transpose::Params),
    Cut(range::Cut),
    Shift(range::Shift),
    Create {
        count: usize,
        meter: String,
        title: String,
        #[serde(default)]
        key: String,
    },
    Extend {
        after: usize,
        count: usize,
    },
    Removebar {
        bar: usize,
    },
    Meter {
        first: usize,
        last: usize,
        text: String,
        #[serde(default)]
        preview: bool,
    },
    Credits {
        title: String,
        author: String,
    },
    Expression {
        end: Option<usize>,
        staff: usize,
        slot: usize,
        text: String,
    },
    Undo,
    Redo,
    New,
    Open {
        path: PathBuf,
    },
    Save {
        path: PathBuf,
    },
    /// Startet die automatische Sicherung in einem lokalen Ordner.
    Recovery {
        path: PathBuf,
    },
    Recoveries,
    Recover {
        id: String,
    },
    Forget {
        id: String,
    },
    /// Verwirft die ungespeicherten Änderungen vor dem Schließen.
    Discard,
    Backup,
    Insert {
        staff: usize,
        slot: usize,
        pitch: Option<i8>,
        alter: Option<i8>,
        length: i8,
        #[serde(default)]
        dotted: bool,
    },
    Resize {
        staff: usize,
        slot: usize,
        length: i8,
        #[serde(default)]
        dotted: bool,
    },
    Move {
        staff: usize,
        slot: usize,
        pitch: i8,
        delta: i8,
        alter: Option<i8>,
    },
    Erase {
        staff: usize,
        slot: usize,
        pitch: i8,
    },
    Delete {
        staff: usize,
        slot: usize,
    },
}

pub(crate) struct Editor {
    clipboard: Option<velin_command::PianoClip>,
    layout: Vec<velin_layout::MeasureCache>,
    session: DocumentSession,
    file: Option<(PathBuf, String)>,
    recovery: Option<recovery::Recovery>,
}

impl Editor {
    pub(crate) fn new() -> Result<Self> {
        Self::create(16, "4/4", "Ohne Titel")
    }
    fn create(count: usize, meter: &str, title: &str) -> Result<Self> {
        let title = title.trim();
        if title.chars().count() > 128 || title.chars().any(char::is_control) {
            return Err("Ungültiger Titel".into());
        }
        let mut session = DocumentSession::new(piano(
            count,
            meter::parse(meter)?,
            if title.is_empty() {
                "Ohne Titel"
            } else {
                title
            },
        )?)?;
        session.mark_saved();
        Ok(Self {
            clipboard: None,
            layout: Vec::new(),
            session,
            file: None,
            recovery: None,
        })
    }
    fn replace(&mut self, mut other: Self) {
        other.clipboard = self.clipboard.take();
        other.recovery = self.recovery.take();
        *self = other;
    }
    fn edit(&mut self, req: Request) -> Result<()> {
        match req {
            Request::State | Request::Discard => {}
            Request::Recovery { .. }
            | Request::Recoveries
            | Request::Recover { .. }
            | Request::Forget { .. }
            | Request::Backup => return Err("Nur über die Sicherung verfügbar.".into()),
            Request::Cut(cut) => self.cut(&cut)?,
            Request::Shift(shift) => {
                self.shift(&shift)?;
            }
            Request::Copy { staff, slot, last } => {
                self.clipboard = Some(velin_command::PianoClip::capture(
                    &self.session.document().scores[0],
                    staff,
                    slot,
                    last,
                )?);
            }
            Request::Repeat { staff, slot, .. } | Request::Paste { staff, slot, .. } => {
                let score = &self.session.document().scores[0];
                let order = self
                    .session
                    .revision()
                    .get()
                    .checked_add(1)
                    .ok_or("Revision zu groß")?;
                let (command, _) = match req {
                    Request::Repeat { last, .. } => {
                        let clip = velin_command::PianoClip::capture(score, staff, slot, last)?;
                        clip.paste(score, staff, slot + clip.duration(), 0, order)?
                    }
                    Request::Paste { scale, .. } => self
                        .clipboard
                        .as_ref()
                        .ok_or("Kopiere zuerst Noten oder Pausen.")?
                        .paste(score, staff, slot, scale, order)?,
                    _ => unreachable!(),
                };
                self.session.execute(Box::new(command))?;
            }
            Request::Key(params) => {
                key::change(&mut self.session, &params)?;
            }
            Request::Transpose(params) => {
                transpose::run(&mut self.session, &params)?;
            }
            Request::Create {
                count,
                meter,
                title,
                key,
            } => {
                let mut created = Self::create(count, &meter, &title)?;
                if !key.trim().is_empty() {
                    let signatures = vec![key::parse(&key)?; count];
                    let score = &created.session.document().scores[0];
                    let command = velin_command::SetKeyCommand::plan(score, 0, &signatures)?;
                    let mut document = created.session.document().clone();
                    velin_command::EditCommand::execute(
                        &mut { command },
                        &mut document,
                        &mut Default::default(),
                    )?;
                    created.session = DocumentSession::new(document)?;
                    created.session.mark_saved();
                }
                self.replace(created);
            }
            Request::Extend { after, count } => {
                use velin_command::{CommandGroup, EditCommand, InsertMeasureCommand};
                let score = &self.session.document().scores[0];
                if count == 0 || count > MAX_BARS - score.measures.len() {
                    return Err("Wähle eine positive Anzahl bis insgesamt 256 Takte.".into());
                }
                let template = score.measures.get(after).ok_or("Der Takt fehlt.")?;
                let mut commands: Vec<Box<dyn EditCommand>> = Vec::with_capacity(count);
                for i in 0..count {
                    let m = Measure::from_signature(
                        id()?,
                        template.nominal().clone(),
                        Barline::Single,
                        Barline::Single,
                    )?;
                    commands.push(Box::new(InsertMeasureCommand::new(
                        score.id(),
                        after + 1 + i,
                        m,
                    )));
                }
                let mut info = commands[0].metadata();
                info.id = "measure.insert_many";
                info.name_german = "Takte einfügen";
                info.name_english = "Insert measures";
                self.session
                    .execute(Box::new(CommandGroup::new(info, commands)?))?;
            }
            Request::Removebar { bar } => {
                let score = &self.session.document().scores[0];
                if score.measures.len() < 2 || bar == 0 {
                    return Err("Der erste Takt trägt die Schlüssel und bleibt erhalten.".into());
                }
                if bar >= score.measures.len() {
                    return Err("Der Takt fehlt.".into());
                }
                if score.instruments[0]
                    .staves
                    .iter()
                    .any(|s| !s.measures[bar].voices.voices[0].is_empty())
                {
                    return Err("Es lassen sich nur leere Takte entfernen.".into());
                }
                let command = key::remove_bar(score, bar)?;
                self.session
                    .execute(command)
                    .map_err(|_| "Dieser Takt trägt noch Zeichen oder Verweise.")?;
            }
            Request::Meter {
                first,
                last,
                text,
                preview,
            } => {
                meter::change(&mut self.session, first, last, &text, preview)?;
            }
            Request::Credits { title, author } => {
                let (title, author) = (title.trim(), author.trim());
                let metadata = &self.session.document().metadata;
                if title != metadata.title || author != metadata.author {
                    self.session
                        .execute(Box::new(velin_command::SetCreditsCommand::new(
                            title.into(),
                            author.into(),
                        )))?;
                }
            }
            Request::Expression {
                staff,
                slot,
                text,
                end,
            } => expression::command(&mut self.session, staff, slot, end, &text)?,
            Request::Undo => {
                self.session.undo()?;
            }
            Request::Redo => {
                self.session.redo()?;
            }
            Request::New => {
                self.replace(Self::new()?);
            }
            Request::Save { path } => {
                let doc = self.session.document();
                let rev = self.session.revision();
                let saved = match &self.file {
                    Some((current, hash)) if current == &path => {
                        velin_format::save_velin(doc, rev, &path, Some(hash))?
                    }
                    _ => velin_format::create_velin(doc, rev, &path)?,
                };
                self.file = Some((path, saved.sha256));
                self.session.mark_saved();
            }
            Request::Open { path } => {
                let hash = velin_format::file_sha256(&path)?;
                let loaded = velin_format::read_velin(&path)?;
                if hash != velin_format::file_sha256(&path)? {
                    return Err("Datei wurde während des Lesens geändert".into());
                }
                let mut candidate = Self {
                    clipboard: None,
                    layout: Vec::new(),
                    session: DocumentSession::from_saved(loaded.document, loaded.revision)?,
                    file: Some((path, hash)),
                    recovery: None,
                };
                candidate.snapshot()?;
                self.replace(candidate);
            }
            Request::Erase { staff, slot, .. }
            | Request::Move { staff, slot, .. }
            | Request::Resize { staff, slot, .. }
            | Request::Insert { staff, slot, .. }
            | Request::Delete { staff, slot } => {
                if staff > 1 {
                    return Err("Außerhalb des Klavierstücks".into());
                }
                let line = &self.session.document().scores[0].instruments[0].staves[staff];
                let grid = EighthGrid::new(&self.session.document().scores[0])?;
                let (bar, offset) = grid.locate(slot)?;
                let measure = &line.measures[bar];
                let existing = measure.voices.voices[0].iter().find(|e| e.offset == offset);
                if let Request::Resize { length, dotted, .. } = req {
                    let event = existing.ok_or("Kein Einsatz gewählt")?;
                    if !(-3..=0).contains(&length) {
                        return Err("Ungültige Notenlänge".into());
                    }
                    let value = NoteValue::new(length)?;
                    if dotted && length == -3 {
                        return Err("Punktierte Achtel benötigen ein feineres Raster.".into());
                    }
                    let dots = if dotted { Dots::ONE } else { Dots::NONE };
                    if value != event.base_value || dots != event.dots {
                        self.session
                            .execute(Box::new(SetEventValueCommand::new(event.id(), value, dots)))
                            .map_err(
                                |_| "Zu wenig Platz bis zum nächsten Einsatz oder Taktstrich.",
                            )?;
                    }
                    return Ok(());
                }
                if let Request::Erase { pitch, .. } = req {
                    let event = existing.ok_or("Kein Einsatz gewählt")?;
                    match &event.kind {
                        EventKind::Chord { heads } if heads.len() > 1 => {
                            let head = heads
                                .iter()
                                .find(|h| height(h) == i32::from(pitch))
                                .ok_or("Kein Notenkopf")?;
                            self.session.execute(Box::new(RemoveChordHeadCommand::new(
                                event.id(),
                                head.id(),
                            )))?;
                        }
                        EventKind::Chord { .. } => {
                            self.session.execute(Box::new(ReplaceKindCommand::new(
                                event.id(),
                                EventKind::Rest(Rest {
                                    kind: RestKind::Normal,
                                }),
                            )))?;
                        }
                        EventKind::Rest(_) => {
                            self.session
                                .execute(Box::new(DeleteEventCommand::new(event.id())))?;
                        }
                    }
                    return Ok(());
                }
                if let Request::Move {
                    pitch,
                    delta,
                    alter,
                    ..
                } = req
                {
                    let event = existing.ok_or("Kein Einsatz gewählt")?;
                    let EventKind::Chord { heads } = &event.kind else {
                        return Err("Pausen haben keine Tonhöhe.".into());
                    };
                    let head = heads
                        .iter()
                        .min_by_key(|h| height(h).abs_diff(i32::from(pitch)))
                        .ok_or("Kein Notenkopf")?;
                    let new_height = height(head) + i32::from(delta);
                    let written = spell(
                        i8::try_from(new_height)?,
                        alter.unwrap_or_else(|| {
                            // Eine Stufe weiter bleibt der Ton in der Tonart.
                            let key =
                                key::alterations(&self.session.document().scores[0], bar).values();
                            let at = |height: i32| key[height.rem_euclid(7) as usize];
                            let shown = head.written.alteration().numerator() as i8;
                            shown - at(height(head)) + at(new_height)
                        }),
                    )?;
                    if written == head.written {
                        return Ok(());
                    }
                    if heads
                        .iter()
                        .any(|h| h.id() != head.id() && height(h) == new_height)
                    {
                        return Err("Ton bereits im Akkord.".into());
                    }
                    self.session.execute(Box::new(SetHeadPitchCommand::new(
                        event.id(),
                        head.id(),
                        written,
                    )))?;
                    return Ok(());
                }
                let Request::Insert {
                    pitch,
                    dotted,
                    length,
                    alter,
                    ..
                } = req
                else {
                    let event = existing.ok_or("Kein Einsatz gewählt")?;
                    self.session
                        .execute(Box::new(DeleteEventCommand::new(event.id())))?;
                    return Ok(());
                };
                if !(-3..=0).contains(&length) {
                    return Err("Notenwert außerhalb der Vorschau".into());
                }
                if dotted && length == -3 {
                    return Err("Punktierte Achtel benötigen ein feineres Raster.".into());
                }
                let ticks = (if dotted { 12usize } else { 8usize }) >> (-length);
                if existing.is_none() && slot + ticks > grid.bounds()[bar + 1] {
                    return Err("Notenwert reicht über den Taktstrich hinaus.".into());
                }
                let value = NoteValue::new(length)?;
                let order = self
                    .session
                    .revision()
                    .get()
                    .checked_add(1)
                    .ok_or("Revision zu groß")?;
                let event_id = match existing {
                    Some(e) => e.id(),
                    None => id()?,
                };
                let kind = if let Some(step) = pitch {
                    let previous = measure.voices.voices[0]
                        .iter()
                        .filter(|e| e.offset < offset)
                        .filter_map(|e| match &e.kind {
                            EventKind::Chord { heads } => heads
                                .iter()
                                .find(|h| height(h) == i32::from(step))
                                .map(|h| (e.offset, h.written.alteration().numerator() as i8)),
                            EventKind::Rest(_) => None,
                        })
                        .max_by_key(|item| item.0);
                    let written = spell(step, {
                        let regular = key::alterations(&self.session.document().scores[0], bar)
                            .values()[step.rem_euclid(7) as usize];
                        alter.or(previous.map(|item| item.1)).unwrap_or(regular)
                    })?;
                    let head = NoteHead::from_written(
                        id()?,
                        event_id,
                        written,
                        Transposition::IDENTITY,
                        0,
                        order,
                    )?;
                    if let Some(event) = existing {
                        let EventKind::Chord { heads } = &event.kind else {
                            self.session.execute(Box::new(ReplaceKindCommand::new(
                                event_id,
                                EventKind::Chord { heads: vec![head] },
                            )))?;
                            return Ok(());
                        };
                        if let Some(old) = heads.iter().find(|h| height(h) == i32::from(step)) {
                            if old.written != written {
                                return Err("Ändere das Vorzeichen in der Auswahl.".into());
                            }
                            return Ok(());
                        }
                        self.session
                            .execute(Box::new(AddChordHeadCommand::new(event_id, head)))?;
                        return Ok(());
                    }
                    EventKind::Chord { heads: vec![head] }
                } else {
                    EventKind::Rest(Rest {
                        kind: RestKind::Normal,
                    })
                };
                if let Some(event) = existing {
                    if !matches!(event.kind, EventKind::Rest(_)) {
                        self.session
                            .execute(Box::new(ReplaceKindCommand::new(event_id, kind)))?;
                    }
                    return Ok(());
                }
                let event = Event::new(EventSpec {
                    id: event_id,
                    staff_id: line.id(),
                    measure_id: measure.measure_id,
                    offset,
                    voice: VoiceNumber::ONE,
                    base_value: value,
                    dots: if dotted { Dots::ONE } else { Dots::NONE },
                    kind,
                    creation_order: order,
                })?;
                self.session
                    .execute(Box::new(InsertEventCommand::new(event)))?;
            }
        }
        Ok(())
    }

    fn snapshot(&mut self) -> Result<Value> {
        let doc = self.session.document();
        let msg = "Diese Vorschau öffnet nur einfache Vélin-Klavierstücke mit 1 bis 256 Takten auf dem Achtelraster.";
        let score = doc.scores.first().ok_or(msg)?;
        let grid = EighthGrid::new(score)?;
        if doc.scores.len() != 1
            || score.instruments.len() != 1
            || !(1..=MAX_BARS).contains(&score.measures.len())
            || score.instruments[0].profile_id != "piano"
            || score.instruments[0].transposition != Transposition::IDENTITY
            || !score.instruments[0].change_lane.is_empty()
            || !score.time_tracks.is_empty()
            || !score.form_links.is_empty()
            || score.instruments[0].staves.len() != 2
            || !score.tuplets.is_empty()
            || score.measures.iter().any(|m| {
                m.is_pickup()
                    || m.is_unmeasured()
                    || m.is_hidden_duration()
                    || m.is_compensation()
                    || m.left_barline() != Barline::Single
                    || m.right_barline() != Barline::Single
                    || m.effective_duration() != m.nominal().duration()
            })
        {
            return Err(msg.into());
        }
        let mut bars = score
            .measures
            .iter()
            .enumerate()
            .map(|(i, m)| meter::bar(m.nominal(), grid.bounds()[i]))
            .collect::<Result<Vec<_>>>()?;
        let key_names = key::apply_to_bars(score, &mut bars)?;
        velin_layout::space_systems(&mut bars);
        self.layout.resize_with(2 * bars.len(), Default::default);
        let mut notes = Vec::new();
        let mut plans = Vec::new();
        for (line, staff) in score.instruments[0].staves.iter().enumerate() {
            let clef = if line == 0 {
                Clef::G {
                    line: 2,
                    octave_shift: 0,
                }
            } else {
                Clef::F {
                    line: 4,
                    octave_shift: 0,
                }
            };
            if staff.measures.len() != bars.len()
                || staff.staff_type != StaffType::new(StaffFamily::Standard, 5)?
                || staff.source.is_some()
                || staff.clef_track.len() != 1
                || staff.clef_track[0].clef != clef
                || staff.clef_track[0].anchor != TimeAnchor::measure_start(score.measures[0].id())
            {
                return Err(msg.into());
            }
            for (bar, measure) in staff.measures.iter().enumerate() {
                if measure.voices.voices[1..].iter().any(|v| !v.is_empty()) {
                    return Err(msg.into());
                }
                let mut entries = Vec::new();
                for e in &measure.voices.voices[0] {
                    let tick = e.offset.checked_mul(Rational64::new(8, 1)?)?;
                    let length = e.base_value.exponent();
                    if tick.denominator() != 1
                        || !(-3..=0).contains(&length)
                        || e.dots.count() > 1
                        || (length == -3 && e.dots == Dots::ONE)
                        || !e.grace.is_empty()
                        || matches!(&e.kind,EventKind::Rest(r) if r.kind!=RestKind::Normal)
                    {
                        return Err(msg.into());
                    }
                    let mut heights = Vec::new();
                    let mut alterations = Vec::new();
                    if let EventKind::Chord { heads } = &e.kind {
                        for h in heads {
                            let alter = h.written.alteration();
                            if alter.denominator() != 1
                                || !(-1..=1).contains(&alter.numerator())
                                || heights.contains(&height(h))
                            {
                                return Err(msg.into());
                            }
                            if !(-21..=21).contains(&height(h)) {
                                return Err(msg.into());
                            }
                            heights.push(height(h));
                            alterations.push(alter.numerator());
                        }
                    }
                    let ticks = u8::try_from(EighthGrid::ticks(score.event_duration(e)?)?)?;
                    entries.push(velin_layout::Entry {
                        start: u8::try_from(tick.numerator())?,
                        ticks,
                        heads: heights
                            .iter()
                            .zip(alterations.iter())
                            .map(|(&h, &sign)| {
                                ((if line == 0 { 6 } else { -6 }) - h as i8, sign as i8)
                            })
                            .collect(),
                    });
                    notes.push(json!({"staff":line,"slot":grid.bounds()[bar]+tick.numerator() as usize,"length":length,"ticks":ticks,"dotted":e.dots==Dots::ONE,"pitches":heights,"alterations":alterations}));
                }
                plans.push(serde_json::to_value(
                    self.layout[bars.len() * line + bar].update_bar(
                        &entries,
                        &bars[bar],
                        if line == 0 { 6 } else { -6 },
                    )?,
                )?);
            }
        }
        let bars = bars
            .iter()
            .zip(key_names)
            .map(|(bar, name)| {
                let mut value = serde_json::to_value(bar)?;
                value["key_name"] = name.into();
                value["key_glyphs"] = serde_json::to_value(bar.signature_glyphs())?;
                Ok(value)
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(
            json!({"clip":self.clipboard.as_ref().map(|c|json!({"version":1,"staff":c.source_staff(),"count":c.count(),"ticks":c.duration()})),"bars":bars,"end":grid.end(),"marks":expression::snapshot(score)?,"plans":plans,"events":notes,"undo":self.session.can_undo(),"redo":self.session.can_redo(),"dirty":self.session.is_dirty(),
            "path":self.file.as_ref().map(|f|&f.0),"title":doc.metadata.title,"author":doc.metadata.author}),
        )
    }
    pub(crate) fn request(&mut self, bytes: &[u8]) -> Value {
        let result = serde_json::from_slice(bytes)
            .map_err(Into::into)
            .and_then(|r| match r {
                Request::Meter {
                    first,
                    last,
                    text,
                    preview: true,
                } => meter::change(&mut self.session, first, last, &text, true),
                Request::Key(params) if params.preview => key::change(&mut self.session, &params),
                Request::Transpose(params) if params.preview => {
                    transpose::run(&mut self.session, &params)
                }
                Request::Recovery { path } => self.start_recovery(path),
                Request::Recoveries => self.recoveries(),
                Request::Recover { id } => self.recover(&id),
                Request::Forget { id } => self.forget(&id),
                Request::Backup => Ok(self.backup_state()),
                Request::Shift(shift) => {
                    let before = self.session.revision().get();
                    let selection = self.shift(&shift)?;
                    self.track(recovery::Effect::Edit, before);
                    let mut view = self.snapshot()?;
                    view["selection"] = selection;
                    Ok(view)
                }
                _ => {
                    let effect = match r {
                        Request::New
                        | Request::Create { .. }
                        | Request::Open { .. }
                        | Request::Save { .. }
                        | Request::Discard => recovery::Effect::Settled,
                        _ => recovery::Effect::Edit,
                    };
                    let before = self.session.revision().get();
                    self.edit(r)?;
                    self.track(effect, before);
                    self.snapshot()
                }
            });
        result.unwrap_or_else(|e| json!({"error":e.to_string()}))
    }
}

impl Editor {
    pub(crate) fn player(
        &self,
        start: usize,
        speed: f64,
        preview: Option<usize>,
    ) -> Option<velin_audio::Player> {
        let score = self.session.document().scores.first()?;
        velin_playback::Timeline::piano(score, start, speed, preview)
            .ok()
            .map(velin_audio::Player::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edit_selection_and_reject_invalid_commands() -> Result<()> {
        let mut editor = Editor::new()?;
        let send = |editor: &mut Editor, cmd: Value| editor.request(cmd.to_string().as_bytes());
        for slot in [0, 2] {
            editor.edit(Request::Insert {
                dotted: false,
                staff: 0,
                slot,
                alter: None,
                pitch: Some(0),
                length: -2,
            })?;
        }
        let before = editor.snapshot()?;
        for cmd in [
            json!({"op":"resize","staff":0,"slot":0,"length":0}),
            json!({"op":"move","staff":0,"slot":0,"pitch":0,"delta":64}),
            json!({"op":"delete","staff":2,"slot":0}),
        ] {
            assert!(send(&mut editor, cmd)["error"].is_string());
            assert_eq!(editor.snapshot()?, before);
        }
        editor.edit(Request::Resize {
            dotted: false,
            staff: 0,
            slot: 0,
            length: -3,
        })?;
        editor.edit(Request::Move {
            staff: 0,
            slot: 0,
            pitch: 0,
            alter: None,
            delta: 1,
        })?;
        assert_eq!(editor.snapshot()?["events"][0]["pitches"], json!([1]));
        editor.edit(Request::Undo)?;
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["events"], before["events"]);
        Ok(())
    }
    #[test]
    fn scaled_clipboard_and_repeat_are_atomic() -> Result<()> {
        let mut e = Editor::new()?;
        for slot in [0, 2, 4, 6] {
            e.edit(Request::Insert {
                staff: 0,
                slot,
                dotted: false,
                pitch: Some(0),
                alter: Some(-1),
                length: -2,
            })?;
        }
        let rev = e.session.revision();
        e.edit(Request::Copy {
            staff: 0,
            slot: 0,
            last: 6,
        })?;
        assert_eq!(e.session.revision(), rev);
        for (target, scale) in [(0, 0), (7, 0), (127, 1), (8, 2)] {
            assert!(
                e.edit(Request::Paste {
                    staff: 0,
                    slot: target,
                    scale
                })
                .is_err()
            );
            assert_eq!(e.session.revision(), rev);
        }
        e.edit(Request::Paste {
            staff: 1,
            slot: 0,
            scale: -1,
        })?;
        let source = &e.session.document().scores[0].instruments[0].staves;
        let old = &source[0].measures[0].voices.voices[0][0];
        let new = &source[1].measures[0].voices.voices[0][0];
        assert_ne!(old.id(), new.id());
        let (EventKind::Chord { heads: a }, EventKind::Chord { heads: b }) = (&old.kind, &new.kind)
        else {
            panic!()
        };
        assert_eq!(a[0].sounding, b[0].sounding);
        assert_ne!(a[0].id(), b[0].id());
        assert_eq!(new.id(), b[0].chord_id);
        let pasted = new.id();
        assert_eq!(e.snapshot()?["events"][7]["slot"], 3);
        e.edit(Request::Undo)?;
        assert_eq!(e.snapshot()?["events"].as_array().unwrap().len(), 4);
        e.edit(Request::Redo)?;
        assert_eq!(
            e.session.document().scores[0].instruments[0].staves[1].measures[0]
                .voices
                .voices[0][0]
                .id(),
            pasted
        );
        e.edit(Request::Repeat {
            staff: 1,
            slot: 0,
            last: 1,
        })
        .expect_err("occupied");
        e.edit(Request::Repeat {
            staff: 1,
            slot: 0,
            last: 3,
        })?;
        e.edit(Request::New)?;
        e.edit(Request::Paste {
            staff: 0,
            slot: 0,
            scale: 1,
        })?;
        let snap = e.snapshot()?;
        assert_eq!(snap["events"][3]["slot"], 12);
        assert_eq!(snap["events"][3]["ticks"], 4);
        assert_eq!(snap["events"][3]["alterations"][0], -1);
        Ok(())
    }
    #[test]
    fn clipboard_protects_gaps_and_preserves_chords_and_rests() -> Result<()> {
        let mut e = Editor::new()?;
        for (slot, pitch) in [(0, Some(0)), (0, Some(2)), (4, None), (10, Some(1))] {
            e.edit(Request::Insert {
                staff: 0,
                slot,
                dotted: false,
                pitch,
                alter: None,
                length: -2,
            })?;
        }
        e.edit(Request::Copy {
            staff: 0,
            slot: 0,
            last: 4,
        })?;
        let before = e.snapshot()?;
        assert!(
            e.edit(Request::Paste {
                staff: 0,
                slot: 8,
                scale: 0
            })
            .is_err()
        );
        assert_eq!(e.snapshot()?, before);
        e.edit(Request::Repeat {
            staff: 0,
            slot: 0,
            last: 4,
        })
        .expect_err("end occupied");
        e.edit(Request::Paste {
            staff: 1,
            slot: 8,
            scale: 0,
        })?;
        let result = e.snapshot()?;
        assert_eq!(result["events"][3]["pitches"], json!([0, 2]));
        assert_eq!(result["events"][4]["pitches"], json!([]));
        assert_eq!(result["events"][4]["slot"], 12);
        Ok(())
    }
    #[test]
    fn accidental_memory_and_erase() -> Result<()> {
        let mut editor = Editor::new()?;
        for slot in [0, 2, 8] {
            editor.edit(Request::Insert {
                dotted: false,
                staff: 0,
                slot,
                pitch: Some(3),
                length: -2,
                alter: (slot == 0).then_some(1),
            })?;
        }
        let notes = editor.snapshot()?["events"].clone();
        for (i, expected) in [1, 1, 0].into_iter().enumerate() {
            assert_eq!(notes[i]["alterations"], json!([expected]));
        }
        editor.edit(Request::Erase {
            staff: 0,
            slot: 0,
            pitch: 3,
        })?;
        assert_eq!(editor.snapshot()?["events"][0]["pitches"], json!([]));
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["events"], notes);
        editor.edit(Request::Redo)?;
        editor.edit(Request::Insert {
            dotted: false,
            staff: 0,
            slot: 0,
            pitch: Some(6),
            alter: Some(-1),
            length: -2,
        })?;
        assert_eq!(editor.snapshot()?["events"][0]["alterations"], json!([-1]));
        Ok(())
    }
    #[test]
    fn grow_and_shrink_preserves_the_next_measure_and_its_anchors() -> Result<()> {
        let mut e = Editor::create(2, "6/8", "Ballade")?;
        e.edit(Request::Insert {
            slot: 6,
            pitch: Some(0),
            staff: 1,
            length: -2,
            dotted: true,
            alter: None,
        })?;
        expression::command(&mut e.session, 1, 6, None, "mf")?;
        let initial = e.snapshot()?;
        e.edit(Request::Extend {
            after: 0,
            count: 31,
        })?;
        let grown = e.snapshot()?;
        assert_eq!(grown["events"][0]["slot"], 192);
        assert_eq!(grown["marks"][0]["slot"], 192);
        let id = e.session.document().scores[0].measures[16].id();
        e.edit(Request::Undo)?;
        assert_eq!(e.snapshot()?["bars"], initial["bars"]);
        e.edit(Request::Redo)?;
        assert_eq!(e.session.document().scores[0].measures[16].id(), id);
        assert!(e.edit(Request::Removebar { bar: 32 }).is_err());
        assert!(
            e.edit(Request::Extend {
                after: 0,
                count: usize::MAX
            })
            .is_err()
        );
        assert_eq!(e.snapshot()?, grown);
        e.edit(Request::Removebar { bar: 31 })?;
        assert_eq!(e.snapshot()?["events"][0]["slot"], 186);
        e.edit(Request::Undo)?;
        assert_eq!(e.snapshot()?["events"], grown["events"]);
        Ok(())
    }
    #[test]
    fn dotted_values_survive_editing_and_playback() -> Result<()> {
        let mut editor = Editor::new()?;
        meter::change(&mut editor.session, 0, 0, "6/8", false)?;
        for slot in [0, 3] {
            editor.edit(Request::Insert {
                staff: 0,
                slot,
                dotted: true,
                pitch: Some(0),
                alter: None,
                length: -2,
            })?;
        }
        let snapshot = editor.snapshot()?;
        assert_eq!(snapshot["events"][0]["ticks"], 3);
        assert!(
            editor
                .edit(Request::Resize {
                    staff: 0,
                    slot: 0,
                    length: -1,
                    dotted: true
                })
                .is_err()
        );
        assert_eq!(editor.snapshot()?, snapshot);
        let plan =
            velin_playback::Timeline::piano(&editor.session.document().scores[0], 0, 1., None)?;
        assert_eq!(
            (plan.notes[0].end, plan.notes[1].start, plan.end),
            (36000, 36000, 72000)
        );
        Ok(())
    }
    #[test]
    fn piano_edits_and_file_round_trip() -> Result<()> {
        let mut editor = Editor::new()?;
        editor.edit(Request::Credits {
            title: "Morgenlicht".into(),
            author: "A. Bach".into(),
        })?;
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["title"], "Ohne Titel");
        editor.edit(Request::Redo)?;
        for pitch in [0, 2, 4] {
            editor.edit(Request::Insert {
                dotted: false,
                staff: 0,
                slot: 0,
                alter: None,
                pitch: Some(pitch),
                length: -2,
            })?;
        }
        editor.edit(Request::Insert {
            dotted: false,
            staff: 1,
            slot: 127,
            alter: None,
            pitch: None,
            length: -3,
        })?;
        let path = std::env::temp_dir().join(format!("{}.velin", id()?));
        editor.edit(Request::Save { path: path.clone() })?;
        let saved = editor.snapshot()?["events"].clone();
        assert_eq!(saved[0]["pitches"], json!([0, 2, 4]));
        editor.edit(Request::Delete { staff: 0, slot: 0 })?;
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["events"], saved);
        editor.edit(Request::Redo)?;
        editor.edit(Request::Open { path: path.clone() })?;
        assert_eq!(editor.snapshot()?["events"], saved);
        assert_eq!(editor.snapshot()?["title"], "Morgenlicht");
        assert_eq!(editor.snapshot()?["author"], "A. Bach");
        std::fs::remove_file(path)?;
        Ok(())
    }
}
