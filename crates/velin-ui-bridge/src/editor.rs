//! First editable piano view. All mutations use the shared command session.
mod expression;
mod key;
mod meter;
mod notes;
mod range;
mod recovery;
mod transpose;
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::PathBuf;
use velin_command::DocumentSession;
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
    Insert(notes::Insert),
    Resize(notes::Resize),
    Move(notes::Repitch),
    /// Bindet den Einsatz an den nächsten oder verlängert ihn am Cursor.
    Tie(notes::Tie),
    /// Teilt den Einsatz in eine Triole oder fasst sie wieder zusammen.
    Triplet(notes::Place),
    Erase {
        staff: usize,
        slot: usize,
        pitch: i8,
    },
    Delete(notes::Place),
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
            Request::Insert(insert) => notes::insert(&mut self.session, &insert)?,
            Request::Resize(resize) => notes::resize(&mut self.session, &resize)?,
            Request::Move(shift) => notes::repitch(&mut self.session, &shift)?,
            Request::Tie(tie) => notes::tie(&mut self.session, &tie)?,
            Request::Triplet(place) => notes::triplet(&mut self.session, place)?,
            Request::Erase { staff, slot, pitch } => {
                notes::erase(&mut self.session, notes::Place { staff, slot }, Some(pitch))?;
            }
            Request::Delete(place) => notes::erase(&mut self.session, place, None)?,
        }
        Ok(())
    }

    fn snapshot(&mut self) -> Result<Value> {
        let doc = self.session.document();
        let msg = "Diese Vorschau öffnet nur einfache Vélin-Klavierstücke mit 1 bis 256 Takten und Werten bis zur Vierundsechzigstel.";
        let score = doc.scores.first().ok_or(msg)?;
        let grid = TickGrid::new(score)?;
        if doc.scores.len() != 1
            || score.instruments.len() != 1
            || !(1..=MAX_BARS).contains(&score.measures.len())
            || score.instruments[0].profile_id != "piano"
            || score.instruments[0].transposition != Transposition::IDENTITY
            || !score.instruments[0].change_lane.is_empty()
            || !score.time_tracks.is_empty()
            || !score.form_links.is_empty()
            || score.instruments[0].staves.len() != 2
            || score.tuplets.iter().any(|t| !notes::is_triplet(t))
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
        self.layout.resize_with(2 * bars.len(), Default::default);
        let mut notes = Vec::new();
        let mut lines = Vec::with_capacity(2);
        let ties = notes::Ties::new(score);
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
            let mut bars_of_line = Vec::with_capacity(bars.len());
            for (bar, measure) in staff.measures.iter().enumerate() {
                if measure.voices.voices[1..].iter().any(|v| !v.is_empty()) {
                    return Err(msg.into());
                }
                let mut entries = Vec::new();
                for e in &measure.voices.voices[0] {
                    let tick = TickGrid::ticks(e.offset)?;
                    let ticks = grid.duration(e)?;
                    if !e.grace.is_empty()
                        || e.tuplet_ids.len() > 1
                        || matches!(&e.kind,EventKind::Rest(r) if r.kind!=RestKind::Normal)
                    {
                        return Err(msg.into());
                    }
                    let mut heights = Vec::new();
                    let mut alterations = Vec::new();
                    let (mut tied, mut held) = (Vec::new(), Vec::new());
                    let middle = notes::middle(line);
                    if let EventKind::Chord { heads } = &e.kind {
                        for h in heads {
                            let alter = h.written.alteration();
                            if alter.denominator() != 1
                                || !(-1..=1).contains(&alter.numerator())
                                || heights.contains(&height(h))
                                || !(-21..=21).contains(&height(h))
                            {
                                return Err(msg.into());
                            }
                            let step = middle - height(h) as i8;
                            if ties.leaves(h.id()) {
                                tied.push(step);
                            }
                            if ties.reaches(h.id()) {
                                held.push(step);
                            }
                            heights.push(height(h));
                            alterations.push(alter.numerator());
                        }
                    }
                    let tuplet = match e.tuplet_ids.first() {
                        Some(id) => {
                            1 + score
                                .tuplets
                                .iter()
                                .filter(|t| t.staff_id == staff.id())
                                .filter(|t| t.start.measure_id() == Some(measure.measure_id))
                                .position(|t| t.id() == *id)
                                .ok_or(msg)?
                        }
                        None => 0,
                    };
                    notes.push(json!({"staff":line,"slot":grid.bounds()[bar]+tick,"length":e.base_value.exponent(),"ticks":ticks,"dotted":e.dots==Dots::ONE,"pitches":heights,"alterations":alterations,"tied":!tied.is_empty(),"held":!held.is_empty(),"triplet":tuplet>0}));
                    entries.push(velin_layout::Entry {
                        start: u16::try_from(tick)?,
                        ticks: u16::try_from(ticks)?,
                        base: e.base_value.exponent(),
                        dotted: e.dots == Dots::ONE,
                        heads: heights
                            .iter()
                            .zip(&alterations)
                            .map(|(&h, &sign)| (middle - h as i8, sign as i8))
                            .collect(),
                        ties: tied,
                        held,
                        tuplet: u8::try_from(tuplet)?,
                    });
                }
                entries.sort_by_key(|e| e.start);
                bars_of_line.push(entries);
            }
            lines.push((notes::middle(line), bars_of_line));
        }
        let views: Vec<velin_layout::Line> = lines.iter().map(|l| (l.0, &l.1[..])).collect();
        velin_layout::layout_systems(&mut bars, &views);
        let mut plans = Vec::with_capacity(2 * bars.len());
        for (line, (middle, entries)) in lines.iter().enumerate() {
            for (bar, entries) in entries.iter().enumerate() {
                let cache = &mut self.layout[bars.len() * line + bar];
                plans.push(serde_json::to_value(
                    cache.update_bar(entries, &bars[bar], *middle)?,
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
    const E: usize = TickGrid::EIGHTH;
    #[test]
    fn edit_selection_and_reject_invalid_commands() -> Result<()> {
        let mut editor = Editor::new()?;
        let send = |editor: &mut Editor, cmd: Value| editor.request(cmd.to_string().as_bytes());
        for slot in [0, 2].map(|slot| slot * E) {
            editor.edit(Request::Insert(notes::Insert {
                triplet: false,
                dotted: false,
                staff: 0,
                slot,
                alter: None,
                pitch: Some(0),
                length: -2,
            }))?;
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
        editor.edit(Request::Resize(notes::Resize {
            dotted: false,
            staff: 0,
            slot: 0,
            length: -3,
        }))?;
        editor.edit(Request::Move(notes::Repitch {
            staff: 0,
            slot: 0,
            pitch: 0,
            alter: None,
            delta: 1,
        }))?;
        assert_eq!(editor.snapshot()?["events"][0]["pitches"], json!([1]));
        editor.edit(Request::Undo)?;
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["events"], before["events"]);
        Ok(())
    }
    #[test]
    fn scaled_clipboard_and_repeat_are_atomic() -> Result<()> {
        let mut e = Editor::new()?;
        for slot in [0, 2, 4, 6].map(|slot| slot * E) {
            e.edit(Request::Insert(notes::Insert {
                triplet: false,
                staff: 0,
                slot,
                dotted: false,
                pitch: Some(0),
                alter: Some(-1),
                length: -2,
            }))?;
        }
        let rev = e.session.revision();
        e.edit(Request::Copy {
            staff: 0,
            slot: 0,
            last: 6 * E,
        })?;
        assert_eq!(e.session.revision(), rev);
        for (target, scale) in [(0, 0), (7 * E, 0), (127 * E, 1), (8 * E, 2)] {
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
        assert_eq!(e.snapshot()?["events"][7]["slot"], 3 * E);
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
            last: E,
        })
        .expect_err("occupied");
        e.edit(Request::Repeat {
            staff: 1,
            slot: 0,
            last: 3 * E,
        })?;
        e.edit(Request::New)?;
        e.edit(Request::Paste {
            staff: 0,
            slot: 0,
            scale: 1,
        })?;
        let snap = e.snapshot()?;
        assert_eq!(snap["events"][3]["slot"], 12 * E);
        assert_eq!(snap["events"][3]["ticks"], 4 * E);
        assert_eq!(snap["events"][3]["alterations"][0], -1);
        Ok(())
    }
    #[test]
    fn clipboard_protects_gaps_and_preserves_chords_and_rests() -> Result<()> {
        let mut e = Editor::new()?;
        for (slot, pitch) in [(0, Some(0)), (0, Some(2)), (4 * E, None), (10 * E, Some(1))] {
            e.edit(Request::Insert(notes::Insert {
                triplet: false,
                staff: 0,
                slot,
                dotted: false,
                pitch,
                alter: None,
                length: -2,
            }))?;
        }
        e.edit(Request::Copy {
            staff: 0,
            slot: 0,
            last: 4 * E,
        })?;
        let before = e.snapshot()?;
        assert!(
            e.edit(Request::Paste {
                staff: 0,
                slot: 8 * E,
                scale: 0
            })
            .is_err()
        );
        assert_eq!(e.snapshot()?, before);
        e.edit(Request::Repeat {
            staff: 0,
            slot: 0,
            last: 4 * E,
        })
        .expect_err("end occupied");
        e.edit(Request::Paste {
            staff: 1,
            slot: 8 * E,
            scale: 0,
        })?;
        let result = e.snapshot()?;
        assert_eq!(result["events"][3]["pitches"], json!([0, 2]));
        assert_eq!(result["events"][4]["pitches"], json!([]));
        assert_eq!(result["events"][4]["slot"], 12 * E);
        Ok(())
    }
    #[test]
    fn accidental_memory_and_erase() -> Result<()> {
        let mut editor = Editor::new()?;
        for slot in [0, 2, 8].map(|slot| slot * E) {
            editor.edit(Request::Insert(notes::Insert {
                triplet: false,
                dotted: false,
                staff: 0,
                slot,
                pitch: Some(3),
                length: -2,
                alter: (slot == 0).then_some(1),
            }))?;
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
        editor.edit(Request::Insert(notes::Insert {
            triplet: false,
            dotted: false,
            staff: 0,
            slot: 0,
            pitch: Some(6),
            alter: Some(-1),
            length: -2,
        }))?;
        assert_eq!(editor.snapshot()?["events"][0]["alterations"], json!([-1]));
        Ok(())
    }
    #[test]
    fn grow_and_shrink_preserves_the_next_measure_and_its_anchors() -> Result<()> {
        let mut e = Editor::create(2, "6/8", "Ballade")?;
        e.edit(Request::Insert(notes::Insert {
            triplet: false,
            slot: 6 * E,
            pitch: Some(0),
            staff: 1,
            length: -2,
            dotted: true,
            alter: None,
        }))?;
        expression::command(&mut e.session, 1, 6 * E, None, "mf")?;
        let initial = e.snapshot()?;
        e.edit(Request::Extend {
            after: 0,
            count: 31,
        })?;
        let grown = e.snapshot()?;
        assert_eq!(grown["events"][0]["slot"], 192 * E);
        assert_eq!(grown["marks"][0]["slot"], 192 * E);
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
        assert_eq!(e.snapshot()?["events"][0]["slot"], 186 * E);
        e.edit(Request::Undo)?;
        assert_eq!(e.snapshot()?["events"], grown["events"]);
        Ok(())
    }
    #[test]
    fn dotted_values_survive_editing_and_playback() -> Result<()> {
        let mut editor = Editor::new()?;
        meter::change(&mut editor.session, 0, 0, "6/8", false)?;
        for slot in [0, 3].map(|slot| slot * E) {
            editor.edit(Request::Insert(notes::Insert {
                triplet: false,
                staff: 0,
                slot,
                dotted: true,
                pitch: Some(0),
                alter: None,
                length: -2,
            }))?;
        }
        let snapshot = editor.snapshot()?;
        assert_eq!(snapshot["events"][0]["ticks"], 3 * E);
        assert!(
            editor
                .edit(Request::Resize(notes::Resize {
                    staff: 0,
                    slot: 0,
                    length: -1,
                    dotted: true
                }))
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
            editor.edit(Request::Insert(notes::Insert {
                triplet: false,
                dotted: false,
                staff: 0,
                slot: 0,
                alter: None,
                pitch: Some(pitch),
                length: -2,
            }))?;
        }
        editor.edit(Request::Insert(notes::Insert {
            triplet: false,
            dotted: false,
            staff: 1,
            slot: 127 * E,
            alter: None,
            pitch: None,
            length: -3,
        }))?;
        let path = std::env::temp_dir().join(format!("{}.velin", id()?));
        editor.edit(Request::Save { path: path.clone() })?;
        let saved = editor.snapshot()?["events"].clone();
        assert_eq!(saved[0]["pitches"], json!([0, 2, 4]));
        editor.edit(Request::Delete(notes::Place { staff: 0, slot: 0 }))?;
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
