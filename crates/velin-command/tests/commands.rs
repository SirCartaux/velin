use velin_command::{
    AddChordHeadCommand, ChangeMeasureSignatureCommand, CommandError, CommandResult, Cursor,
    DeleteEventCommand, DeleteMeasureCommand, DocumentSession, InsertEventCommand,
    InsertMeasureCommand, JoinMeasureCommand, RedistributeMeasuresCommand, RemoveChordHeadCommand,
    Selection, SelectionRange, SetEventValueCommand, SetHeadPitchCommand,
    SetTimeSignatureKeepCountCommand, SplitMeasureCommand, TransposeCommand, TransposeOperation,
};
use velin_document::Revision;
use velin_model::{
    Barline, Document, Dots, Event, EventKind, EventSpec, FormLink, FormLinkKind, Instrument, Mark,
    MarkAnchor, MarkKind, Measure, Metadata, NoteHead, NoteValue, ObjectId, PitchDisplay,
    PitchStep, PlayingRange, Score, ScoreView, Section, SoundingPitch, SoundingRange, Staff,
    StaffFamily, StaffMeasure, StaffType, Style, TimeAnchor, TimeSignature, Transposition,
    ViewBreak, ViewBreakKind, ViewKind, ViewSource, ViewStaff, VoiceMask, VoiceNumber,
    WrittenPitch,
};
use velin_time::Rational64;

struct TestContext {
    next_id: u64,
    next_order: u64,
}

impl TestContext {
    fn new() -> Self {
        Self {
            next_id: 1,
            next_order: 1,
        }
    }

    fn id(&mut self) -> ObjectId {
        let value = self.next_id;
        self.next_id += 1;
        let mut bytes = [0_u8; 16];
        bytes[..8].copy_from_slice(&value.to_le_bytes());
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = 0x80;
        ObjectId::from_v4_bytes(bytes).expect("Test-ID ist eine gültige UUIDv4")
    }

    fn order(&mut self) -> u64 {
        let value = self.next_order;
        self.next_order += 1;
        value
    }
}

fn rational(numerator: i64, denominator: i64) -> Rational64 {
    Rational64::new(numerator, denominator).expect("gültiger Bruch")
}

fn signature(count: u16, denominator: u16) -> TimeSignature {
    TimeSignature::simple(count, denominator).expect("gültige Taktart")
}

fn written_c(step: PitchStep, octave: i8) -> WrittenPitch {
    WrittenPitch::new(step, octave, Rational64::ZERO)
}

fn test_playing_range() -> PlayingRange {
    PlayingRange::new(
        SoundingRange::new(
            SoundingPitch::new(rational(36, 1), 0),
            SoundingPitch::new(rational(84, 1), 0),
        ),
        SoundingRange::new(
            SoundingPitch::new(rational(24, 1), 0),
            SoundingPitch::new(rational(96, 1), 0),
        ),
    )
}

struct Fixture {
    document: Document,
    staff_id: ObjectId,
    measure_ids: Vec<ObjectId>,
}

impl Fixture {
    fn new_44(ctx: &mut TestContext, measure_count: usize) -> Self {
        let measures = (0..measure_count)
            .map(|_| {
                Measure::from_signature(ctx.id(), signature(4, 4), Barline::Single, Barline::Single)
                    .expect("gültige Taktart")
            })
            .collect::<Vec<_>>();
        let measure_ids = measures.iter().map(Measure::id).collect::<Vec<_>>();
        let score_id = ctx.id();
        let instrument_id = ctx.id();
        let staff_id = ctx.id();
        let style_id = ctx.id();
        let channel_id = ctx.id();
        let master_id = ctx.id();
        let document_id = ctx.id();

        let mut score = Score::new(score_id, "Testsatz");
        score.measures = measures;
        let staff_type = StaffType::new(StaffFamily::Standard, 5).expect("fünf Linien");
        let mut staff = Staff::new(staff_id, instrument_id, staff_type);
        staff.measures = measure_ids
            .iter()
            .map(|measure_id| StaffMeasure::empty(*measure_id))
            .collect();
        let mut instrument = Instrument::new(
            instrument_id,
            "flute",
            "Flöte",
            "Fl.",
            Transposition::IDENTITY,
        );
        instrument.playing_range = Some(test_playing_range());
        instrument.sound_channel = Some(channel_id);
        instrument.staves.push(staff);
        score.instruments.push(instrument);

        let mut master = ScoreView::new(
            master_id,
            "Partitur",
            ViewKind::Master,
            PitchDisplay::Sounding,
        );
        let mut source = ViewSource::new(score_id);
        source.staves.push(ViewStaff {
            staff_id,
            voices: VoiceMask::ALL,
        });
        master.sources.push(source);

        let mut document = Document::new(
            document_id,
            Metadata::new("Testsatz", "Anonym", "Public Domain", "de"),
        );
        document.style = Some(style_id);
        document.styles.push(Style::new(style_id, "Teststil"));
        document.master_view = Some(master_id);
        document.views.push(master);
        document.scores.push(score);
        document.mixer.tracks.push(velin_model::MixerTrack::new(
            channel_id,
            "Flöte",
            velin_model::MixerTarget::Instrument { instrument_id },
        ));
        Self {
            document,
            staff_id,
            measure_ids,
        }
    }

    fn session(self) -> DocumentSession {
        DocumentSession::new(self.document).expect("gültiger Ausgangsstand")
    }
}

#[allow(clippy::too_many_arguments)]
fn note_event(
    ctx: &mut TestContext,
    staff_id: ObjectId,
    measure_id: ObjectId,
    offset: Rational64,
    voice: VoiceNumber,
    base_value: NoteValue,
    dots: Dots,
    heads: &[(WrittenPitch, i32)],
) -> Event {
    let event_id = ctx.id();
    let head_values = heads
        .iter()
        .map(|(written, fine)| {
            NoteHead::from_written(
                ctx.id(),
                event_id,
                *written,
                Transposition::IDENTITY,
                *fine,
                ctx.order(),
            )
            .expect("gültiger Kopf")
        })
        .collect();
    Event::new(EventSpec {
        id: event_id,
        staff_id,
        measure_id,
        offset,
        voice,
        base_value,
        dots,
        kind: EventKind::Chord { heads: head_values },
        creation_order: ctx.order(),
    })
    .expect("gültiges Ereignis")
}

fn event_in_voice(
    session: &DocumentSession,
    staff_id: ObjectId,
    measure_id: ObjectId,
    voice: VoiceNumber,
) -> Vec<&Event> {
    session
        .document()
        .scores
        .iter()
        .flat_map(|score| score.instruments.iter())
        .flat_map(|instrument| instrument.staves.iter())
        .find(|staff| staff.id() == staff_id)
        .and_then(|staff| {
            staff
                .measures
                .iter()
                .find(|measure| measure.measure_id == measure_id)
        })
        .map(|measure| measure.voices.voices[voice.index()].iter().collect())
        .unwrap_or_default()
}

#[test]
fn insert_and_undo_redo_restore_selection_and_cursor() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();
    session.mark_saved();

    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        rational(0, 1),
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    let event_id = event.id();
    let command = InsertEventCommand::new(event);
    let preview = session.preview(&command).expect("Vorschau");
    assert_eq!(preview.summary, "Ereignis einsetzen");
    assert!(
        session.document().scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0]
            .is_empty()
    );

    let before = session.snapshot();
    let result = session.execute(Box::new(command)).expect("Einfügung");
    assert_eq!(result.revision.get(), 1);
    assert_eq!(
        event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE)
            .iter()
            .map(|event| event.id())
            .collect::<Vec<_>>(),
        vec![event_id]
    );
    assert_eq!(session.selection().object_ids, vec![event_id]);
    assert_eq!(session.cursor().expect("Cursor").offset, Rational64::ZERO);
    assert_eq!(session.cursor().expect("Cursor").measure_id, measure_id);
    assert!(session.is_dirty());
    assert_eq!(session.undo_len(), 1);
    assert_eq!(session.redo_len(), 0);
    assert!(
        before.document().scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0]
            .is_empty()
    );
    assert_eq!(before.revision().get(), 0);

    session.set_selection(Default::default());
    session.set_cursor(None);
    let undone = session.undo().expect("Rückgängig").expect("Schritt");
    assert_eq!(undone.revision.get(), 2);
    assert_eq!(session.undo_len(), 0);
    assert_eq!(session.redo_len(), 1);
    assert_eq!(session.selection().object_ids.len(), 0);
    assert!(session.cursor().is_none());
    assert!(!session.is_dirty());
    assert!(event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE).is_empty());

    let redone = session.redo().expect("Wiederholen").expect("Schritt");
    assert_eq!(redone.revision.get(), 3);
    assert_eq!(session.undo_len(), 1);
    assert_eq!(session.redo_len(), 0);
    assert_eq!(session.selection().object_ids, vec![event_id]);
    assert!(session.cursor().is_some());
    assert!(session.is_dirty());

    let none = session.redo().expect("leerer Redo-Stapel");
    assert!(none.is_none());
}

#[test]
fn invalid_command_does_not_publish_or_change_revision() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();
    let first = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    session
        .execute(Box::new(InsertEventCommand::new(first)))
        .expect("erste Note");
    let snapshot = session.snapshot();
    let revision = session.revision();
    let overlap = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::HALF,
        Dots::NONE,
        &[(written_c(PitchStep::E, 4), 0)],
    );
    let error = session
        .execute(Box::new(InsertEventCommand::new(overlap)))
        .expect_err("überlappendes Ereignis");
    assert!(matches!(error, CommandError::Validation(_)));
    assert_eq!(session.revision(), revision);
    assert_eq!(session.document(), snapshot.document());
    assert_eq!(session.undo_len(), 1);
    assert_eq!(session.redo_len(), 0);

    let duplicate = snapshot.document().scores[0].instruments[0].staves[0].measures[0]
        .voices
        .voices[0][0]
        .clone();
    let error = session
        .execute(Box::new(InsertEventCommand::new(duplicate)))
        .expect_err("doppelte Identität");
    assert_eq!(
        error,
        CommandError::DuplicateIdentity(
            snapshot.document().scores[0].instruments[0].staves[0].measures[0]
                .voices
                .voices[0][0]
                .id()
        )
    );
    assert_eq!(session.revision(), revision);
    assert_eq!(session.document(), snapshot.document());
}

#[test]
fn undo_branch_is_discarded_by_a_new_command() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();
    let first = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    let second = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        rational(1, 4),
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::D, 4), 0)],
    );
    session
        .execute(Box::new(InsertEventCommand::new(first)))
        .expect("erste Note");
    session
        .execute(Box::new(InsertEventCommand::new(second)))
        .expect("zweite Note");
    session.undo().expect("Rückgängig").expect("Schritt");
    assert!(session.can_redo());
    let third = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        rational(1, 2),
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::E, 4), 0)],
    );
    session
        .execute(Box::new(InsertEventCommand::new(third)))
        .expect("dritte Note");
    assert!(!session.can_redo());
    assert_eq!(session.redo_len(), 0);
}

#[test]
fn head_pitch_value_and_deletion_round_trip() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();
    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 123)],
    );
    let event_id = event.id();
    let head_id = match &event.kind {
        EventKind::Chord { heads } => heads[0].id(),
        EventKind::Rest(_) => unreachable!("Akkord"),
    };
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Einfügung");

    session
        .execute(Box::new(SetHeadPitchCommand::new(
            event_id,
            head_id,
            WrittenPitch::new(PitchStep::D, 4, Rational64::ZERO),
        )))
        .expect("Tonhöhe");
    {
        let event = &session.document().scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0][0];
        let EventKind::Chord { heads } = &event.kind else {
            panic!("Akkord erwartet");
        };
        assert_eq!(heads[0].written.step(), PitchStep::D);
        assert_eq!(heads[0].sounding.semitones(), rational(62, 1));
        assert_eq!(heads[0].sounding.fine_millicents(), 123);
    }
    session.undo().expect("Rückgängig").expect("Schritt");
    {
        let event = &session.document().scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0][0];
        let EventKind::Chord { heads } = &event.kind else {
            panic!("Akkord erwartet");
        };
        assert_eq!(heads[0].written.step(), PitchStep::C);
        assert_eq!(heads[0].id(), head_id);
    }
    session.redo().expect("Wiederholen").expect("Schritt");

    session
        .execute(Box::new(SetEventValueCommand::new(
            event_id,
            NoteValue::EIGHTH,
            Dots::ONE,
        )))
        .expect("Notenwert");
    {
        let event = &session.document().scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0][0];
        assert_eq!(event.base_value, NoteValue::EIGHTH);
        assert_eq!(event.dots, Dots::ONE);
    }
    session.undo().expect("Rückgängig").expect("Schritt");
    {
        let event = &session.document().scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0][0];
        assert_eq!(event.base_value, NoteValue::QUARTER);
        assert_eq!(event.dots, Dots::NONE);
    }
    session.redo().expect("Wiederholen").expect("Schritt");

    session
        .execute(Box::new(DeleteEventCommand::new(event_id)))
        .expect("Löschen");
    assert!(event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE).is_empty());
    session.undo().expect("Rückgängig").expect("Schritt");
    assert_eq!(
        event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE)[0].id(),
        event_id
    );
}

#[test]
fn chord_heads_can_be_added_and_removed() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();
    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    let event_id = event.id();
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Einfügung");
    let new_head = NoteHead::from_written(
        ctx.id(),
        event_id,
        written_c(PitchStep::E, 4),
        Transposition::IDENTITY,
        0,
        ctx.order(),
    )
    .expect("Kopf");
    session
        .execute(Box::new(AddChordHeadCommand::new(event_id, new_head)))
        .expect("Kopf hinzufügen");
    assert!(matches!(
        &session.document().scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0][0]
            .kind,
        EventKind::Chord { heads } if heads.len() == 2
    ));
    session.undo().expect("Rückgängig").expect("Schritt");
    assert!(matches!(
        &session.document().scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0][0]
            .kind,
        EventKind::Chord { heads } if heads.len() == 1
    ));
    session.redo().expect("Wiederholen").expect("Schritt");
    let head_id = match &session.document().scores[0].instruments[0].staves[0].measures[0]
        .voices
        .voices[0][0]
        .kind
    {
        EventKind::Chord { heads } => heads[1].id(),
        EventKind::Rest(_) => unreachable!("Akkord"),
    };
    session
        .execute(Box::new(RemoveChordHeadCommand::new(event_id, head_id)))
        .expect("Kopf entfernen");
    assert!(matches!(
        &session.document().scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0][0]
            .kind,
        EventKind::Chord { heads } if heads.len() == 1
    ));
}

#[test]
fn execute_at_rejects_stale_revisions_and_dirty_tracks_content() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();
    assert!(session.is_dirty());
    session.mark_saved();
    assert!(!session.is_dirty());
    let stale = session.revision();

    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    let result: CommandResult = session
        .execute_at(stale, Box::new(InsertEventCommand::new(event)))
        .expect("gültige Revision");
    assert_eq!(result.revision.get(), 1);
    assert!(session.is_dirty());
    let error = session
        .execute_at(
            stale,
            Box::new(InsertEventCommand::new(note_event(
                &mut ctx,
                staff_id,
                measure_id,
                rational(1, 4),
                VoiceNumber::ONE,
                NoteValue::QUARTER,
                Dots::NONE,
                &[(written_c(PitchStep::D, 4), 0)],
            ))),
        )
        .expect_err("veraltete Revision");
    assert_eq!(
        error,
        CommandError::RevisionMismatch {
            expected: stale,
            actual: session.revision()
        }
    );
    session.undo().expect("Rückgängig").expect("Schritt");
    assert!(!session.is_dirty());
}

#[test]
fn hundred_thousand_changes_validate_and_round_trip() {
    const CHANGES: usize = 100_000;

    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();

    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    let event_id = event.id();
    let head_id = match &event.kind {
        EventKind::Chord { heads } => heads[0].id(),
        EventKind::Rest(_) => unreachable!("Akkord"),
    };
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Einfügung");
    let initial = session.document().clone();

    for index in 0..CHANGES {
        let target = if index % 2 == 0 {
            written_c(PitchStep::D, 4)
        } else {
            written_c(PitchStep::C, 4)
        };
        session
            .execute(Box::new(SetHeadPitchCommand::new(
                event_id, head_id, target,
            )))
            .expect("Tonhöhenänderung");
    }
    let final_document = session.document().clone();
    assert_eq!(session.revision().get(), 1 + CHANGES as u64);
    assert_eq!(session.undo_len(), 1 + CHANGES);

    for _ in 0..CHANGES {
        session
            .undo()
            .expect("Rückgängig")
            .expect("Verlaufseintrag");
    }
    assert_eq!(session.document(), &initial);
    assert_eq!(session.revision().get(), 1 + 2 * CHANGES as u64);
    assert_eq!(session.redo_len(), CHANGES);

    for _ in 0..CHANGES {
        session
            .redo()
            .expect("Wiederholen")
            .expect("Verlaufseintrag");
    }
    assert_eq!(session.document(), &final_document);
    assert_eq!(session.revision().get(), 1 + 3 * CHANGES as u64);
    assert_eq!(session.redo_len(), 0);
    assert_eq!(session.undo_len(), 1 + CHANGES);
}

#[test]
fn session_can_start_from_a_saved_revision() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let session =
        DocumentSession::from_saved(fixture.document, Revision::new(9)).expect("geladene Sitzung");
    assert_eq!(session.revision().get(), 9);
    assert!(!session.is_dirty());
    assert!(!session.can_undo());
    assert!(!session.can_redo());
}

#[test]
fn inserting_a_measure_preserves_events_and_staff_alignment() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let staff_id = fixture.staff_id;
    let first_measure_id = fixture.measure_ids[0];
    let second_measure_id = fixture.measure_ids[1];
    let mut session = fixture.session();
    let event = note_event(
        &mut ctx,
        staff_id,
        second_measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    let event_id = event.id();
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Ereignis");
    let before = session.document().clone();
    let selection_before = session.selection().clone();
    let measure =
        Measure::from_signature(ctx.id(), signature(3, 4), Barline::Single, Barline::Single)
            .expect("3/4");
    let measure_id = measure.id();
    let revision_before = session.revision();
    session
        .execute(Box::new(InsertMeasureCommand::new(score_id, 1, measure)))
        .expect("Takt einfügen");
    assert_eq!(session.revision().get(), revision_before.get() + 1);
    assert_eq!(session.selection(), &selection_before);
    let score = &session.document().scores[0];
    assert_eq!(score.measures.len(), 3);
    assert_eq!(score.measures[0].id(), first_measure_id);
    assert_eq!(score.measures[1].id(), measure_id);
    assert_eq!(score.measures[2].id(), second_measure_id);
    let staff = &score.instruments[0].staves[0];
    assert_eq!(staff.measures.len(), 3);
    assert_eq!(staff.measures[1].measure_id, measure_id);
    assert!(staff.measures[1].voices.voices.iter().all(Vec::is_empty));
    assert!(
        staff.measures[2].voices.voices[0]
            .iter()
            .any(|existing| existing.id() == event_id)
    );

    session.undo().expect("Takt zurücknehmen");
    assert_eq!(session.document(), &before);
    assert_eq!(session.selection(), &selection_before);
    session.redo().expect("Takt wiederholen");
    assert_eq!(session.document().scores[0].measures.len(), 3);
    assert_eq!(
        session.document().scores[0].instruments[0].staves[0].measures[1].measure_id,
        measure_id
    );
}

#[test]
fn deleting_a_measure_removes_contents_and_restores_them() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let second_measure_id = fixture.measure_ids[1];
    let mut session = fixture.session();
    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    let event_id = event.id();
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Ereignis");
    let before = session.document().clone();
    let mut selection = Selection::default();
    selection.measure_ids.push(measure_id);
    selection.object_ids.push(event_id);
    session.set_selection(selection);
    session.set_cursor(Some(Cursor {
        staff_id,
        measure_id,
        offset: Rational64::ZERO,
        voice: VoiceNumber::ONE,
    }));

    session
        .execute(Box::new(DeleteMeasureCommand::new(score_id, measure_id)))
        .expect("Takt löschen");
    let score = &session.document().scores[0];
    assert_eq!(score.measures.len(), 1);
    assert_eq!(score.measures[0].id(), second_measure_id);
    assert_eq!(score.instruments[0].staves[0].measures.len(), 1);
    assert!(session.selection().measure_ids.is_empty());
    assert!(session.selection().object_ids.is_empty());
    assert!(session.cursor().is_none());
    assert!(
        session
            .document()
            .scores
            .iter()
            .flat_map(|score| score.instruments.iter())
            .flat_map(|instrument| instrument.staves.iter())
            .flat_map(|staff| staff.measures.iter())
            .flat_map(|measure| measure.voices.voices.iter())
            .flat_map(|events| events.iter())
            .all(|event| event.id() != event_id)
    );

    session.undo().expect("Takt wiederherstellen");
    assert_eq!(session.document(), &before);
    assert!(session.selection().measure_ids.contains(&measure_id));
    assert!(session.selection().object_ids.contains(&event_id));
    session.redo().expect("Takt erneut löschen");
    assert_eq!(session.document().scores[0].measures.len(), 1);
}

#[test]
fn deleting_the_last_measure_clears_events_but_keeps_the_measure() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let score_id = fixture.document.scores[0].id();
    let measure_id = fixture.measure_ids[0];
    let staff_id = fixture.staff_id;
    let mut session = fixture.session();
    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Ereignis");
    let before = session.document().clone();
    let revision_before = session.revision();
    session
        .execute(Box::new(DeleteMeasureCommand::new(score_id, measure_id)))
        .expect("letzten Takt leeren");
    assert_eq!(session.revision().get(), revision_before.get() + 1);
    let score = &session.document().scores[0];
    assert_eq!(score.measures.len(), 1);
    assert_eq!(score.measures[0].id(), measure_id);
    assert_eq!(score.measures[0].nominal(), &signature(4, 4));
    let staff_measure = &score.instruments[0].staves[0].measures[0];
    assert_eq!(staff_measure.measure_id, measure_id);
    assert!(staff_measure.voices.voices.iter().all(Vec::is_empty));
    session.undo().expect("Taktinhalt wiederherstellen");
    assert_eq!(session.document(), &before);
}

#[test]
fn a_measure_that_still_owns_a_mark_cannot_be_deleted() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let measure_id = fixture.measure_ids[0];
    let mark = Mark::new(
        ctx.id(),
        MarkKind::Dynamic,
        MarkAnchor::Position {
            time: TimeAnchor::measure_start(measure_id),
        },
        ctx.order(),
    )
    .expect("Zeichen");
    fixture.document.scores[0].marks.push(mark);
    let before = fixture.document.clone();
    let mut session = fixture.session();
    let error = session
        .execute(Box::new(DeleteMeasureCommand::new(score_id, measure_id)))
        .expect_err("Takt mit Zeichen darf nicht still entfernt werden");
    assert!(matches!(error, CommandError::Validation(_)));
    assert_eq!(session.document(), &before);
    assert_eq!(session.undo_len(), 0);
}

#[test]
fn measure_signature_can_change_display_or_duration_with_undo() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let score_id = fixture.document.scores[0].id();
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();
    let original = session.document().clone();

    session
        .execute(Box::new(ChangeMeasureSignatureCommand::display_only(
            score_id,
            measure_id,
            signature(3, 4),
        )))
        .expect("nur Anzeige ändern");
    let measure = &session.document().scores[0].measures[0];
    assert_eq!(measure.nominal(), &signature(3, 4));
    assert_eq!(measure.effective_duration(), rational(1, 1));
    session.undo().expect("Anzeige zurücknehmen");
    assert_eq!(session.document(), &original);

    session
        .execute(Box::new(ChangeMeasureSignatureCommand::new(
            score_id,
            measure_id,
            signature(3, 4),
            rational(3, 4),
        )))
        .expect("Taktart und Länge ändern");
    let measure = &session.document().scores[0].measures[0];
    assert_eq!(measure.nominal(), &signature(3, 4));
    assert_eq!(measure.effective_duration(), rational(3, 4));
    session.undo().expect("Taktart zurücknehmen");
    assert_eq!(session.document(), &original);
    session.redo().expect("Taktart wiederholen");
    assert_eq!(
        session.document().scores[0].measures[0].effective_duration(),
        rational(3, 4)
    );
}

#[test]
fn shrinking_a_measure_below_its_ending_event_is_rejected() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let score_id = fixture.document.scores[0].id();
    let measure_id = fixture.measure_ids[0];
    let staff_id = fixture.staff_id;
    let mut session = fixture.session();
    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::WHOLE,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("ganze Note einsetzen");
    let before = session.document().clone();

    session
        .execute(Box::new(ChangeMeasureSignatureCommand::display_only(
            score_id,
            measure_id,
            signature(3, 4),
        )))
        .expect("nur Anzeige ändern");
    assert_eq!(
        session.document().scores[0].measures[0].effective_duration(),
        rational(1, 1)
    );
    session.undo().expect("Anzeige zurücknehmen");
    assert_eq!(session.document(), &before);

    let revision_before = session.revision();
    let error = session
        .execute(Box::new(ChangeMeasureSignatureCommand::new(
            score_id,
            measure_id,
            signature(3, 4),
            rational(3, 4),
        )))
        .expect_err("überhängende Note muss die Kürzung sperren");
    assert!(matches!(error, CommandError::Validation(_)));
    assert_eq!(session.document(), &before);
    assert_eq!(session.revision(), revision_before);
    assert_eq!(session.undo_len(), 1);
}

#[test]
fn split_and_join_restore_measures_events_anchors_and_selection() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let score_id = fixture.document.scores[0].id();
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mark_id = ctx.id();
    fixture.document.scores[0].marks.push(
        Mark::new(
            mark_id,
            MarkKind::Dynamic,
            MarkAnchor::Position {
                time: TimeAnchor::measure_offset(measure_id, rational(1, 2)),
            },
            ctx.order(),
        )
        .expect("Zeichen"),
    );
    fixture.document.views[0].local_breaks.push(ViewBreak::new(
        ctx.id(),
        TimeAnchor::measure_offset(measure_id, rational(1, 2)),
        ViewBreakKind::Line,
    ));
    let mut session = fixture.session();
    for (index, (offset, step)) in [
        (rational(0, 1), PitchStep::C),
        (rational(1, 4), PitchStep::D),
        (rational(1, 2), PitchStep::E),
        (rational(3, 4), PitchStep::F),
    ]
    .into_iter()
    .enumerate()
    {
        let event = note_event(
            &mut ctx,
            staff_id,
            measure_id,
            offset,
            VoiceNumber::ONE,
            NoteValue::QUARTER,
            Dots::NONE,
            &[(written_c(step, 4), 0)],
        );
        session
            .execute(Box::new(InsertEventCommand::new(event)))
            .unwrap_or_else(|error| panic!("Ereignis {index}: {error}"));
    }
    session.set_selection(Selection {
        object_ids: Vec::new(),
        range: Some(SelectionRange {
            staff_ids: vec![staff_id],
            start: TimeAnchor::measure_offset(measure_id, rational(1, 2)),
            end: TimeAnchor::measure_offset(measure_id, rational(3, 4)),
        }),
        measure_ids: vec![measure_id],
    });
    session.set_cursor(Some(Cursor {
        staff_id,
        measure_id,
        offset: rational(1, 2),
        voice: VoiceNumber::ONE,
    }));

    let before = session.document().clone();
    let before_selection = session.selection().clone();
    let before_cursor = session.cursor().cloned();
    let before_event_ids = event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE)
        .into_iter()
        .map(Event::id)
        .collect::<Vec<_>>();
    assert_eq!(before_event_ids.len(), 4);

    let new_measure_id = ctx.id();
    session
        .execute(Box::new(SplitMeasureCommand::new(
            score_id,
            measure_id,
            rational(1, 4),
            new_measure_id,
        )))
        .expect("Takt teilen");
    let split_document = session.document().clone();
    let split_selection = session.selection().clone();
    let split_cursor = session.cursor().cloned();
    let measures = &session.document().scores[0].measures;
    assert_eq!(measures.len(), 2);
    assert_eq!(measures[0].id(), measure_id);
    assert_eq!(measures[1].id(), new_measure_id);
    assert_eq!(measures[0].effective_duration(), rational(1, 4));
    assert_eq!(measures[1].effective_duration(), rational(3, 4));
    assert_eq!(measures[0].nominal(), &signature(4, 4));
    assert_eq!(measures[1].nominal(), &signature(4, 4));
    assert_eq!(measures[0].right_barline(), Barline::Single);
    assert_eq!(measures[1].left_barline(), Barline::Single);
    assert_eq!(measures[1].right_barline(), Barline::Single);

    let left = event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE);
    let right = event_in_voice(&session, staff_id, new_measure_id, VoiceNumber::ONE);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].offset, rational(0, 1));
    assert_eq!(
        right.iter().map(|event| event.offset).collect::<Vec<_>>(),
        vec![rational(0, 1), rational(1, 4), rational(1, 2)]
    );
    let mut after_event_ids = left.iter().map(|event| event.id()).collect::<Vec<_>>();
    after_event_ids.extend(right.iter().map(|event| event.id()));
    assert_eq!(after_event_ids, before_event_ids);

    assert_eq!(
        session.selection().range.as_ref().expect("Bereich").start,
        TimeAnchor::measure_offset(new_measure_id, rational(1, 4))
    );
    assert_eq!(
        session.selection().range.as_ref().expect("Bereich").end,
        TimeAnchor::measure_offset(new_measure_id, rational(1, 2))
    );
    assert_eq!(session.selection().measure_ids, vec![measure_id]);
    assert_eq!(
        session.cursor(),
        Some(&Cursor {
            staff_id,
            measure_id: new_measure_id,
            offset: rational(1, 4),
            voice: VoiceNumber::ONE,
        })
    );
    let mark = session.document().scores[0]
        .marks
        .iter()
        .find(|mark| mark.id() == mark_id)
        .expect("Zeichen");
    assert_eq!(
        mark.anchor,
        MarkAnchor::Position {
            time: TimeAnchor::measure_offset(new_measure_id, rational(1, 4)),
        }
    );
    assert_eq!(
        session.document().views[0].local_breaks[0].anchor,
        TimeAnchor::measure_offset(new_measure_id, rational(1, 4))
    );

    session
        .execute(Box::new(JoinMeasureCommand::new(
            score_id,
            measure_id,
            new_measure_id,
        )))
        .expect("Takte verbinden");
    assert_eq!(session.document(), &before);
    assert_eq!(session.selection(), &before_selection);
    assert_eq!(session.cursor(), before_cursor.as_ref());

    assert!(session.undo().expect("Verbindung zurücknehmen").is_some());
    assert_eq!(session.document(), &split_document);
    assert_eq!(session.selection(), &split_selection);
    assert_eq!(session.cursor(), split_cursor.as_ref());
    assert!(session.undo().expect("Teilung zurücknehmen").is_some());
    assert_eq!(session.document(), &before);
    assert_eq!(session.selection(), &before_selection);
    assert_eq!(session.cursor(), before_cursor.as_ref());
    assert!(session.redo().expect("Teilung wiederholen").is_some());
    assert_eq!(session.document(), &split_document);
    assert_eq!(session.selection(), &split_selection);
    assert_eq!(session.cursor(), split_cursor.as_ref());
    assert!(session.redo().expect("Verbindung wiederholen").is_some());
    assert_eq!(session.document(), &before);
    assert_eq!(session.selection(), &before_selection);
    assert_eq!(session.cursor(), before_cursor.as_ref());
}

#[test]
fn split_rejects_crossing_events_and_invalid_boundaries_without_mutation() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let score_id = fixture.document.scores[0].id();
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();
    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::WHOLE,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("ganze Note einsetzen");
    let before = session.document().clone();
    let revision_before = session.revision();
    let undo_len = session.undo_len();
    let new_measure_id = ctx.id();
    for boundary in [Rational64::ZERO, rational(1, 4), rational(1, 1)] {
        let error = session
            .execute(Box::new(SplitMeasureCommand::new(
                score_id,
                measure_id,
                boundary,
                new_measure_id,
            )))
            .expect_err("Teilung muss abgelehnt werden");
        assert!(matches!(error, CommandError::InvalidArgument(_)));
        assert_eq!(session.document(), &before);
        assert_eq!(session.revision(), revision_before);
        assert_eq!(session.undo_len(), undo_len);
    }
}

#[test]
fn join_rejects_non_adjacent_measures_and_different_meters_without_mutation() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let mut session = fixture.session();
    let before = session.document().clone();
    let revision_before = session.revision();
    let undo_len = session.undo_len();
    let error = session
        .execute(Box::new(JoinMeasureCommand::new(score_id, second, first)))
        .expect_err("nicht benachbarte Takte müssen abgelehnt werden");
    assert!(matches!(error, CommandError::InvalidArgument(_)));
    assert_eq!(session.document(), &before);
    assert_eq!(session.revision(), revision_before);
    assert_eq!(session.undo_len(), undo_len);

    session
        .execute(Box::new(ChangeMeasureSignatureCommand::display_only(
            score_id,
            second,
            signature(3, 4),
        )))
        .expect("Taktart des zweiten Takts ändern");
    let before = session.document().clone();
    let revision_before = session.revision();
    let error = session
        .execute(Box::new(JoinMeasureCommand::new(score_id, first, second)))
        .expect_err("Takte mit verschiedener Taktart müssen abgelehnt werden");
    assert!(matches!(error, CommandError::InvalidArgument(_)));
    assert_eq!(session.document(), &before);
    assert_eq!(session.revision(), revision_before);
}

#[test]
fn preserve_time_redistribution_builds_exact_sequence_and_remaps_events() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let staff_id = fixture.staff_id;
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let mark_id = ctx.id();
    fixture.document.scores[0].marks.push(
        Mark::new(
            mark_id,
            MarkKind::Dynamic,
            MarkAnchor::Position {
                time: TimeAnchor::measure_offset(second, rational(1, 2)),
            },
            ctx.order(),
        )
        .expect("Zeichen"),
    );
    fixture.document.views[0].local_breaks.push(ViewBreak::new(
        ctx.id(),
        TimeAnchor::measure_offset(first, rational(0, 1)),
        ViewBreakKind::Line,
    ));
    let mut session = fixture.session();
    for measure_id in [first, second] {
        for offset in [
            rational(0, 1),
            rational(1, 4),
            rational(1, 2),
            rational(3, 4),
        ] {
            let event = note_event(
                &mut ctx,
                staff_id,
                measure_id,
                offset,
                VoiceNumber::ONE,
                NoteValue::QUARTER,
                Dots::NONE,
                &[(written_c(PitchStep::C, 4), 0)],
            );
            session
                .execute(Box::new(InsertEventCommand::new(event)))
                .expect("Viertelnote einsetzen");
        }
    }
    session.set_selection(Selection {
        object_ids: vec![second],
        range: Some(SelectionRange {
            staff_ids: vec![staff_id],
            start: TimeAnchor::measure_offset(first, rational(1, 2)),
            end: TimeAnchor::measure_offset(second, rational(3, 4)),
        }),
        measure_ids: vec![second],
    });
    session.set_cursor(Some(Cursor {
        staff_id,
        measure_id: second,
        offset: rational(1, 4),
        voice: VoiceNumber::ONE,
    }));
    let before = session.document().clone();
    let before_selection = session.selection().clone();
    let before_cursor = session.cursor().cloned();
    let before_event_ids = [first, second]
        .into_iter()
        .flat_map(|measure_id| {
            event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE)
                .into_iter()
                .map(Event::id)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(before_event_ids.len(), 8);

    let new_first = ctx.id();
    let new_last = ctx.id();
    let command = RedistributeMeasuresCommand::new(
        score_id,
        first,
        second,
        signature(3, 4),
        vec![new_first, new_last],
    );
    let preview = session.preview(&command).expect("Vorschau");
    assert!(preview.summary.contains("Zeiterhalt"));
    session
        .execute(Box::new(command))
        .expect("Taktfolge umverteilen");
    let after = session.document().clone();
    let after_selection = session.selection().clone();
    let after_cursor = session.cursor().cloned();

    let measures = &session.document().scores[0].measures;
    assert_eq!(measures.len(), 3);
    assert_eq!(
        measures.iter().map(Measure::id).collect::<Vec<_>>(),
        vec![first, new_first, new_last]
    );
    assert_eq!(
        measures
            .iter()
            .map(Measure::effective_duration)
            .collect::<Vec<_>>(),
        vec![rational(3, 4), rational(3, 4), rational(1, 2)]
    );
    assert!(
        measures
            .iter()
            .all(|measure| measure.nominal() == &signature(3, 4))
    );
    assert_eq!(
        measures
            .iter()
            .map(Measure::is_compensation)
            .collect::<Vec<_>>(),
        vec![false, false, true]
    );
    assert!(!measures.iter().any(|measure| measure.id() == second));
    assert_eq!(measures[0].left_barline(), Barline::Single);
    assert_eq!(measures[2].right_barline(), Barline::Single);

    for (measure_id, expected_offsets) in [
        (first, vec![rational(0, 1), rational(1, 4), rational(1, 2)]),
        (
            new_first,
            vec![rational(0, 1), rational(1, 4), rational(1, 2)],
        ),
        (new_last, vec![rational(0, 1), rational(1, 4)]),
    ] {
        assert_eq!(
            event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE)
                .into_iter()
                .map(|event| event.offset)
                .collect::<Vec<_>>(),
            expected_offsets
        );
    }
    let after_event_ids = [first, new_first, new_last]
        .into_iter()
        .flat_map(|measure_id| {
            event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE)
                .into_iter()
                .map(Event::id)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(after_event_ids, before_event_ids);

    let mark = session.document().scores[0]
        .marks
        .iter()
        .find(|mark| mark.id() == mark_id)
        .expect("Zeichen");
    assert_eq!(
        mark.anchor,
        MarkAnchor::Position {
            time: TimeAnchor::measure_offset(new_last, rational(0, 1)),
        }
    );
    assert_eq!(
        session.document().views[0].local_breaks[0].anchor,
        TimeAnchor::measure_offset(first, rational(0, 1))
    );

    let range = session.selection().range.as_ref().expect("Bereich");
    assert_eq!(
        range.start,
        TimeAnchor::measure_offset(first, rational(1, 2))
    );
    assert_eq!(
        range.end,
        TimeAnchor::measure_offset(new_last, rational(1, 4))
    );
    assert_eq!(session.selection().measure_ids, vec![new_first]);
    assert_eq!(session.selection().object_ids, vec![new_first]);
    assert_eq!(
        session.cursor(),
        Some(&Cursor {
            staff_id,
            measure_id: new_first,
            offset: rational(1, 2),
            voice: VoiceNumber::ONE,
        })
    );

    assert!(session.undo().expect("Umverteilung zurücknehmen").is_some());
    assert_eq!(session.document(), &before);
    assert_eq!(session.selection(), &before_selection);
    assert_eq!(session.cursor(), before_cursor.as_ref());
    assert!(session.redo().expect("Umverteilung wiederholen").is_some());
    assert_eq!(session.document(), &after);
    assert_eq!(session.selection(), &after_selection);
    assert_eq!(session.cursor(), after_cursor.as_ref());
}

#[test]
fn redistribution_reuses_measure_ids_at_identical_starts_without_compensation() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let mut session = fixture.session();
    let new_a = ctx.id();
    let new_b = ctx.id();
    session
        .execute(Box::new(RedistributeMeasuresCommand::new(
            score_id,
            first,
            second,
            signature(2, 4),
            vec![new_a, new_b],
        )))
        .expect("auf 2/4 umverteilen");
    let measures = &session.document().scores[0].measures;
    assert_eq!(measures.len(), 4);
    assert_eq!(
        measures.iter().map(Measure::id).collect::<Vec<_>>(),
        vec![first, new_a, second, new_b]
    );
    assert!(
        measures
            .iter()
            .all(|measure| measure.effective_duration() == rational(1, 2))
    );
    assert!(measures.iter().all(|measure| !measure.is_compensation()));
}

#[test]
fn redistribute_splits_chords_and_rejects_wrong_id_counts() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let score_id = fixture.document.scores[0].id();
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();
    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::WHOLE,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("ganze Note einsetzen");
    let before = session.document().clone();
    let revision_before = session.revision();
    let command = RedistributeMeasuresCommand::new(
        score_id,
        measure_id,
        measure_id,
        signature(3, 4),
        vec![ctx.id()],
    );
    let preview = session.preview(&command).unwrap();
    assert!(preview.confirmation_required);
    assert_eq!(session.document(), &before);
    assert_eq!(session.revision(), revision_before);
    session.execute(Box::new(command)).unwrap();
    let after = session.document().clone();
    let score = &after.scores[0];
    let measures = &score.instruments[0].staves[0].measures;
    assert_eq!(
        score
            .event_duration(&measures[0].voices.voices[0][0])
            .unwrap(),
        Rational64::new(3, 4).unwrap()
    );
    assert_eq!(
        score
            .event_duration(&measures[1].voices.voices[0][0])
            .unwrap(),
        Rational64::new(1, 4).unwrap()
    );
    assert_eq!(score.marks.len(), 1);
    assert_eq!(score.marks[0].kind, MarkKind::Tie);
    session.undo().unwrap();
    assert_eq!(session.document(), &before);
    session.redo().unwrap();
    assert_eq!(session.document(), &after);

    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let mut session = fixture.session();
    let before = session.document().clone();
    let revision_before = session.revision();
    let error = session
        .execute(Box::new(RedistributeMeasuresCommand::new(
            score_id,
            first,
            second,
            signature(3, 4),
            vec![ctx.id()],
        )))
        .expect_err("falsche Zahl neuer Takt-IDs muss abgelehnt werden");
    assert!(matches!(error, CommandError::InvalidArgument(_)));
    assert_eq!(session.document(), &before);
    assert_eq!(session.revision(), revision_before);
}

#[test]
fn redistribute_rejects_special_barlines_and_protected_markers() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let mut fixture = fixture;
    fixture.document.scores[0].measures[0].set_right_barline(Barline::Double);
    let mut session = fixture.session();
    let before = session.document().clone();
    let error = session
        .execute(Box::new(RedistributeMeasuresCommand::new(
            score_id,
            first,
            second,
            signature(3, 4),
            vec![ctx.id(), ctx.id()],
        )))
        .expect_err("innerer Doppelstrich muss abgelehnt werden");
    assert!(matches!(error, CommandError::InvalidArgument(_)));
    assert_eq!(session.document(), &before);

    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let mut fixture = fixture;
    fixture.document.views[0].local_breaks.push(ViewBreak::new(
        ctx.id(),
        TimeAnchor::measure_offset(second, rational(0, 1)),
        ViewBreakKind::Line,
    ));
    let mut session = fixture.session();
    let before = session.document().clone();
    let error = session
        .execute(Box::new(RedistributeMeasuresCommand::new(
            score_id,
            first,
            second,
            signature(3, 4),
            vec![ctx.id(), ctx.id()],
        )))
        .expect_err("Sichtumbruch innerhalb eines neuen Takts muss abgelehnt werden");
    assert!(matches!(error, CommandError::InvalidArgument(_)));
    assert_eq!(session.document(), &before);

    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let mut fixture = fixture;
    fixture.document.scores[0].form_links.push(FormLink::new(
        ctx.id(),
        FormLinkKind::Segno,
        TimeAnchor::measure_offset(second, rational(1, 4)),
    ));
    let mut session = fixture.session();
    let before = session.document().clone();
    let error = session
        .execute(Box::new(RedistributeMeasuresCommand::new(
            score_id,
            first,
            second,
            signature(3, 4),
            vec![ctx.id(), ctx.id()],
        )))
        .expect_err("Formeintrag innerhalb eines neuen Takts muss abgelehnt werden");
    assert!(matches!(error, CommandError::InvalidArgument(_)));
    assert_eq!(session.document(), &before);

    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let mut fixture = fixture;
    fixture.document.scores[0]
        .sections
        .push(Section::new(ctx.id(), "A", first));
    let mut session = fixture.session();
    let before = session.document().clone();
    let error = session
        .execute(Box::new(RedistributeMeasuresCommand::new(
            score_id,
            first,
            second,
            signature(3, 4),
            vec![ctx.id(), ctx.id()],
        )))
        .expect_err("Abschnitt im Bereich muss abgelehnt werden");
    assert!(matches!(error, CommandError::InvalidArgument(_)));
    assert_eq!(session.document(), &before);
}

#[test]
fn measure_can_be_shorter_than_its_nominal_signature() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let mut session = fixture.session();
    session
        .execute(Box::new(ChangeMeasureSignatureCommand::new(
            score_id,
            first,
            signature(3, 4),
            rational(1, 2),
        )))
        .expect("3/4 mit realer 2/4-Länge setzen");
    let score = &session.document().scores[0];
    assert_eq!(score.measures[0].nominal(), &signature(3, 4));
    assert_eq!(score.measures[0].effective_duration(), rational(1, 2));
    assert_eq!(score.measures[1].id(), second);
    assert_eq!(score.measures[1].nominal(), &signature(4, 4));
    assert_eq!(
        score.measure_starts().expect("Taktstarts"),
        vec![Rational64::ZERO, rational(1, 2)]
    );
}

#[test]
fn redistribution_of_a_later_range_keeps_earlier_measures_untouched() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 3);
    let score_id = fixture.document.scores[0].id();
    let staff_id = fixture.staff_id;
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let third = fixture.measure_ids[2];
    let mut session = fixture.session();
    let first_event = note_event(
        &mut ctx,
        staff_id,
        first,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::QUARTER,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    session
        .execute(Box::new(InsertEventCommand::new(first_event)))
        .expect("Ereignis im ersten Takt");
    for measure_id in [second, third] {
        for offset in [
            rational(0, 1),
            rational(1, 4),
            rational(1, 2),
            rational(3, 4),
        ] {
            let event = note_event(
                &mut ctx,
                staff_id,
                measure_id,
                offset,
                VoiceNumber::ONE,
                NoteValue::QUARTER,
                Dots::NONE,
                &[(written_c(PitchStep::C, 4), 0)],
            );
            session
                .execute(Box::new(InsertEventCommand::new(event)))
                .expect("Viertelnote einsetzen");
        }
    }
    let first_measure_before = session.document().scores[0].measures[0].clone();
    let first_events_before = event_in_voice(&session, staff_id, first, VoiceNumber::ONE)
        .into_iter()
        .map(Event::id)
        .collect::<Vec<_>>();
    let new_a = ctx.id();
    let new_b = ctx.id();
    session
        .execute(Box::new(RedistributeMeasuresCommand::new(
            score_id,
            second,
            third,
            signature(3, 4),
            vec![new_a, new_b],
        )))
        .expect("Bereich ab Takt 2 umverteilen");
    let score = &session.document().scores[0];
    assert_eq!(score.measures.len(), 4);
    assert_eq!(score.measures[0], first_measure_before);
    assert_eq!(
        score.measures.iter().map(Measure::id).collect::<Vec<_>>(),
        vec![first, second, new_a, new_b]
    );
    assert_eq!(
        score
            .measures
            .iter()
            .map(Measure::effective_duration)
            .collect::<Vec<_>>(),
        vec![
            rational(1, 1),
            rational(3, 4),
            rational(3, 4),
            rational(1, 2)
        ]
    );
    assert!(score.measures[3].is_compensation());
    assert_eq!(
        event_in_voice(&session, staff_id, first, VoiceNumber::ONE)
            .into_iter()
            .map(|event| event.id())
            .collect::<Vec<_>>(),
        first_events_before
    );
    assert_eq!(
        event_in_voice(&session, staff_id, second, VoiceNumber::ONE)
            .into_iter()
            .map(|event| event.offset)
            .collect::<Vec<_>>(),
        vec![rational(0, 1), rational(1, 4), rational(1, 2)]
    );
    assert_eq!(
        event_in_voice(&session, staff_id, new_a, VoiceNumber::ONE)
            .into_iter()
            .map(|event| event.offset)
            .collect::<Vec<_>>(),
        vec![rational(0, 1), rational(1, 4), rational(1, 2)]
    );
    assert_eq!(
        event_in_voice(&session, staff_id, new_b, VoiceNumber::ONE)
            .into_iter()
            .map(|event| event.offset)
            .collect::<Vec<_>>(),
        vec![rational(0, 1), rational(1, 4)]
    );
}

#[test]
fn keep_count_changes_meters_without_changing_measure_count_or_events() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let score_id = fixture.document.scores[0].id();
    let staff_id = fixture.staff_id;
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];
    let mut fixture = fixture;
    fixture.document.scores[0].measures[0].set_compensation(true);
    let mut session = fixture.session();
    for measure_id in [first, second] {
        let event = note_event(
            &mut ctx,
            staff_id,
            measure_id,
            rational(0, 1),
            VoiceNumber::ONE,
            NoteValue::QUARTER,
            Dots::NONE,
            &[(written_c(PitchStep::C, 4), 0)],
        );
        session
            .execute(Box::new(InsertEventCommand::new(event)))
            .expect("Viertelnote einsetzen");
    }
    let before = session.document().clone();
    let before_events = [first, second]
        .into_iter()
        .map(|measure_id| {
            event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE)
                .into_iter()
                .map(Event::id)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let command = SetTimeSignatureKeepCountCommand::new(score_id, first, second, signature(3, 4));
    let preview = session.preview(&command).expect("Vorschau");
    assert!(preview.summary.contains("Taktzahl"));
    session
        .execute(Box::new(command))
        .expect("Taktart mit Taktzahl halten ändern");
    let score = &session.document().scores[0];
    assert_eq!(score.measures.len(), 2);
    assert_eq!(
        score.measures.iter().map(Measure::id).collect::<Vec<_>>(),
        vec![first, second]
    );
    assert!(
        score
            .measures
            .iter()
            .all(|measure| measure.nominal() == &signature(3, 4))
    );
    assert!(
        score
            .measures
            .iter()
            .all(|measure| measure.effective_duration() == rational(3, 4))
    );
    assert!(
        score
            .measures
            .iter()
            .all(|measure| !measure.is_compensation())
    );
    assert_eq!(
        score.measure_starts().expect("Taktstarts"),
        vec![Rational64::ZERO, rational(3, 4)]
    );
    let after_events = [first, second]
        .into_iter()
        .map(|measure_id| {
            event_in_voice(&session, staff_id, measure_id, VoiceNumber::ONE)
                .into_iter()
                .map(Event::id)
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(after_events, before_events);
    let after = session.document().clone();
    assert!(
        session
            .undo()
            .expect("Taktzahl halten zurücknehmen")
            .is_some()
    );
    assert_eq!(session.document(), &before);
    assert!(
        session
            .redo()
            .expect("Taktzahl halten wiederholen")
            .is_some()
    );
    assert_eq!(session.document(), &after);
}

#[test]
fn keep_count_rejects_overhanging_events_anchors_and_pickups() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let score_id = fixture.document.scores[0].id();
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_ids[0];
    let mut session = fixture.session();
    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::WHOLE,
        Dots::NONE,
        &[(written_c(PitchStep::C, 4), 0)],
    );
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("ganze Note einsetzen");
    let before = session.document().clone();
    let revision_before = session.revision();
    let error = session
        .execute(Box::new(SetTimeSignatureKeepCountCommand::new(
            score_id,
            measure_id,
            measure_id,
            signature(3, 4),
        )))
        .expect_err("überhängende Note muss die Änderung sperren");
    assert!(matches!(error, CommandError::InvalidArgument(_)));
    assert_eq!(session.document(), &before);
    assert_eq!(session.revision(), revision_before);

    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let score_id = fixture.document.scores[0].id();
    let measure_id = fixture.measure_ids[0];
    fixture.document.scores[0].marks.push(
        Mark::new(
            ctx.id(),
            MarkKind::Dynamic,
            MarkAnchor::Position {
                time: TimeAnchor::measure_offset(measure_id, rational(3, 4)),
            },
            ctx.order(),
        )
        .expect("Zeichen"),
    );
    let mut session = fixture.session();
    let before = session.document().clone();
    let error = session
        .execute(Box::new(SetTimeSignatureKeepCountCommand::new(
            score_id,
            measure_id,
            measure_id,
            signature(3, 4),
        )))
        .expect_err("Anker hinter der neuen Taktgrenze muss sperren");
    assert!(matches!(error, CommandError::InvalidArgument(_)));
    assert_eq!(session.document(), &before);

    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let score_id = fixture.document.scores[0].id();
    let measure_id = fixture.measure_ids[0];
    fixture.document.scores[0].measures[0].set_pickup(true);
    let mut session = fixture.session();
    let before = session.document().clone();
    let error = session
        .execute(Box::new(SetTimeSignatureKeepCountCommand::new(
            score_id,
            measure_id,
            measure_id,
            signature(3, 4),
        )))
        .expect_err("Auftakt muss die konservative Änderung sperren");
    assert!(matches!(error, CommandError::InvalidArgument(_)));
    assert_eq!(session.document(), &before);
}

#[test]
fn rebar_chord_and_rest_across_four_measures() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let id = fixture.measure_ids[0];
    let staff = fixture.staff_id;
    let score_id = fixture.document.scores[0].id();
    let mut session = fixture.session();
    let chord = note_event(
        &mut ctx,
        staff,
        id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::WHOLE,
        Dots::NONE,
        &[
            (written_c(PitchStep::C, 4), 0),
            (written_c(PitchStep::E, 4), 0),
        ],
    );
    let EventKind::Chord { heads } = &chord.kind else {
        panic!()
    };
    let starts = heads.iter().map(NoteHead::id).collect::<Vec<_>>();
    session
        .execute(Box::new(InsertEventCommand::new(chord)))
        .unwrap();
    let rest = Event::new(EventSpec {
        id: ctx.id(),
        staff_id: staff,
        measure_id: id,
        offset: Rational64::ZERO,
        voice: VoiceNumber::TWO,
        base_value: NoteValue::WHOLE,
        dots: Dots::NONE,
        kind: EventKind::Rest(velin_model::Rest {
            kind: velin_model::RestKind::Hidden,
        }),
        creation_order: ctx.order(),
    })
    .unwrap();
    session
        .execute(Box::new(InsertEventCommand::new(rest)))
        .unwrap();
    let before = session.document().clone();
    session
        .execute(Box::new(RedistributeMeasuresCommand::new(
            score_id,
            id,
            id,
            signature(1, 4),
            vec![ctx.id(), ctx.id(), ctx.id()],
        )))
        .unwrap();
    let after = session.document().clone();
    let score = &after.scores[0];
    assert_eq!(score.marks.len(), 6);
    for head in starts {
        assert_eq!(score.tie_chain(head).unwrap().len(), 4);
    }
    for m in &score.instruments[0].staves[0].measures {
        let r = &m.voices.voices[1][0];
        assert_eq!(r.base_value, NoteValue::QUARTER);
        assert!(matches!(
            r.kind,
            EventKind::Rest(velin_model::Rest {
                kind: velin_model::RestKind::Hidden
            })
        ));
    }
    session.undo().unwrap();
    assert_eq!(session.document(), &before);
    session.redo().unwrap();
    assert_eq!(session.document(), &after);
}

fn major_second_up() -> TransposeOperation {
    TransposeOperation::Interval {
        interval: Transposition::new(1, 2),
        respell: None,
    }
}

#[test]
fn transpose_moves_complete_tie_chains_and_reports_partial_ones() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let score_id = fixture.document.scores[0].id();
    let (staff_id, measure_id) = (fixture.staff_id, fixture.measure_ids[0]);
    let mut session = fixture.session();
    let event = note_event(
        &mut ctx,
        staff_id,
        measure_id,
        Rational64::ZERO,
        VoiceNumber::ONE,
        NoteValue::WHOLE,
        Dots::NONE,
        &[
            (written_c(PitchStep::C, 4), 0),
            (written_c(PitchStep::E, 4), 0),
        ],
    );
    session
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Akkord");
    session
        .execute(Box::new(RedistributeMeasuresCommand::new(
            score_id,
            measure_id,
            measure_id,
            signature(3, 4),
            vec![ctx.id()],
        )))
        .expect("Teilung mit Haltebögen");
    let before = session.document().clone();
    let revision = session.revision();
    let score = &before.scores[0];
    let ids: Vec<_> = score.instruments[0].staves[0]
        .measures
        .iter()
        .flat_map(|m| &m.voices.voices[0])
        .map(Event::id)
        .collect();
    assert_eq!((ids.len(), score.marks.len()), (2, 2));
    for (index, id) in ids.iter().enumerate() {
        let issue = TransposeCommand::plan(score, &[*id], major_second_up())
            .expect_err("angeschnittene Haltekette");
        assert_eq!(issue.measure, Some(index));
        assert!(issue.cause.contains("Haltebogen"));
        assert!(issue.remedy.contains(["nach rechts", "nach links"][index]));
    }
    let command = TransposeCommand::plan(score, &ids, major_second_up()).expect("ganze Kette");
    assert_eq!(command.changes().len(), 4);
    assert_eq!(session.document(), &before);
    assert_eq!(session.revision(), revision);
    session
        .execute_at(revision, Box::new(command))
        .expect("Transposition");
    let after = session.document().clone();
    assert_eq!(after.scores[0].marks, before.scores[0].marks);
    session.undo().expect("Rückgängig");
    assert_eq!(session.document(), &before);
    session.redo().expect("Wiederholen");
    assert_eq!(session.document(), &after);
}

#[test]
fn transpose_keeps_tuning_and_rejects_outdated_plans_completely() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let (staff_id, bars) = (fixture.staff_id, fixture.measure_ids.clone());
    let mut session = fixture.session();
    let mut ids = Vec::new();
    for bar in bars {
        let mut event = note_event(
            &mut ctx,
            staff_id,
            bar,
            Rational64::ZERO,
            VoiceNumber::TWO,
            NoteValue::QUARTER,
            Dots::NONE,
            &[(WrittenPitch::new(PitchStep::F, 4, Rational64::ONE), -12_345)],
        );
        let event_id = event.id();
        let EventKind::Chord { heads } = &mut event.kind else {
            unreachable!()
        };
        heads[0].accidental = Some(velin_model::Accidental::Sharp);
        ids.push((event_id, heads[0].id()));
        session
            .execute(Box::new(InsertEventCommand::new(event)))
            .expect("Note");
    }
    let events = [ids[0].0, ids[1].0];
    let minor_second = TransposeOperation::Interval {
        interval: Transposition::new(1, 1),
        respell: None,
    };
    let plan = |session: &DocumentSession| {
        TransposeCommand::plan(&session.document().scores[0], &events, minor_second).expect("Plan")
    };
    let stale = plan(&session);
    let stale_revision = session.revision();
    // Nur der zweite Kopf ändert sich nach der Vorschau.
    session
        .execute(Box::new(SetHeadPitchCommand::new(
            ids[1].0,
            ids[1].1,
            WrittenPitch::new(PitchStep::A, 4, Rational64::ONE),
        )))
        .expect("Zwischenänderung");
    let current = session.document().clone();
    let revision = session.revision();
    assert!(matches!(
        session.execute_at(stale_revision, Box::new(plan(&session))),
        Err(CommandError::RevisionMismatch { .. })
    ));
    assert!(matches!(
        session.execute(Box::new(stale)),
        Err(CommandError::InvalidTarget(id)) if id == ids[1].1
    ));
    assert_eq!(session.document(), &current);
    assert_eq!(session.revision(), revision);
    session.undo().expect("Zwischenänderung zurück");
    session.execute(Box::new(plan(&session))).expect("gültig");
    for bar in &session.document().scores[0].instruments[0].staves[0].measures {
        let EventKind::Chord { heads } = &bar.voices.voices[1][0].kind else {
            unreachable!()
        };
        assert_eq!(heads[0].written, written_c(PitchStep::G, 4));
        assert_eq!(
            heads[0].sounding,
            SoundingPitch::new(rational(67, 1), -12_345)
        );
        assert_eq!(heads[0].accidental, Some(velin_model::Accidental::Natural));
    }
    let missing = TransposeCommand::plan(
        &session.document().scores[0],
        &[ctx.id()],
        major_second_up(),
    );
    assert!(missing.expect_err("fehlendes Ziel").measure.is_none());
}
