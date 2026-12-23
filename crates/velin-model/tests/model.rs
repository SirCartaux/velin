use velin_model::*;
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

impl Default for TestContext {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
struct NotePlacement {
    offset: Rational64,
    voice: VoiceNumber,
    base_value: NoteValue,
    dots: Dots,
}

struct Fixture {
    score: Score,
    staff_id: ObjectId,
    instrument_id: ObjectId,
    measure_ids: Vec<ObjectId>,
}

impl Fixture {
    fn new_44(ctx: &mut TestContext, measure_count: usize) -> Self {
        let signature = signature(4, 4);
        Self::with_signatures(ctx, vec![signature; measure_count])
    }

    fn with_signatures(ctx: &mut TestContext, signatures: Vec<TimeSignature>) -> Self {
        let measures = signatures
            .into_iter()
            .map(|signature| {
                let id = ctx.id();
                Measure::from_signature(id, signature, Barline::Single, Barline::Single)
                    .expect("gültige Taktart")
            })
            .collect();
        Self::from_measures(ctx, measures)
    }

    fn from_measures(ctx: &mut TestContext, measures: Vec<Measure>) -> Self {
        let score_id = ctx.id();
        let instrument_id = ctx.id();
        let staff_id = ctx.id();
        let measure_ids: Vec<ObjectId> = measures.iter().map(Measure::id).collect();
        let staff_type = StaffType::new(StaffFamily::Standard, 5).expect("fünf Linien");

        let mut score = Score::new(score_id, "Testsatz");
        score.measures = measures;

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
        instrument.staves.push(staff);
        score.instruments.push(instrument);

        Self {
            score,
            staff_id,
            instrument_id,
            measure_ids,
        }
    }

    fn event(&self, event_id: ObjectId) -> &Event {
        self.try_event(event_id).expect("Ereignis vorhanden")
    }

    fn try_event(&self, event_id: ObjectId) -> Option<&Event> {
        self.score
            .instruments
            .iter()
            .flat_map(|instrument| instrument.staves.iter())
            .flat_map(|staff| staff.measures.iter())
            .flat_map(|staff_measure| staff_measure.voices.voices.iter())
            .flat_map(|events| events.iter())
            .find(|event| event.id() == event_id)
    }

    fn event_mut(&mut self, event_id: ObjectId) -> &mut Event {
        self.score
            .instruments
            .iter_mut()
            .flat_map(|instrument| instrument.staves.iter_mut())
            .flat_map(|staff| staff.measures.iter_mut())
            .flat_map(|staff_measure| staff_measure.voices.voices.iter_mut())
            .flat_map(|events| events.iter_mut())
            .find(|event| event.id() == event_id)
            .expect("Ereignis vorhanden")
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

fn sounding_for(written: WrittenPitch) -> SoundingPitch {
    SoundingPitch::new(written.semitone().expect("repräsentierbare Tonhöhe"), 0)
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

fn prepare_document(ctx: &mut TestContext, document: &mut Document) {
    if document.style.is_none() {
        let style_id = ctx.id();
        document.styles.push(Style::new(style_id, "Teststil"));
        document.style = Some(style_id);
    }
    let mut tracks = Vec::new();
    for score in &mut document.scores {
        for instrument in &mut score.instruments {
            if instrument.sound_channel.is_none() {
                let track_id = ctx.id();
                instrument.sound_channel = Some(track_id);
                tracks.push(MixerTrack::new(
                    track_id,
                    instrument.long_name.clone(),
                    MixerTarget::Instrument {
                        instrument_id: instrument.id(),
                    },
                ));
            }
        }
    }
    document.mixer.tracks.extend(tracks);
}

fn document_from_fixture(ctx: &mut TestContext, fixture: Fixture) -> Document {
    let view_id = ctx.id();
    let mut view = ScoreView::new(
        view_id,
        "Partitur",
        ViewKind::Master,
        PitchDisplay::Sounding,
    );
    let mut source = ViewSource::new(fixture.score.id());
    for instrument in &fixture.score.instruments {
        for staff in &instrument.staves {
            source.staves.push(ViewStaff {
                staff_id: staff.id(),
                voices: VoiceMask::ALL,
            });
        }
    }
    view.sources.push(source);

    let mut document = Document::new(
        ctx.id(),
        Metadata::new("Testsatz", "Anonym", "Public Domain", "de"),
    );
    document.master_view = Some(view_id);
    document.views.push(view);
    document.scores.push(fixture.score);
    prepare_document(ctx, &mut document);
    document
}

fn make_chord_event(
    ctx: &mut TestContext,
    staff_id: ObjectId,
    measure_id: ObjectId,
    placement: NotePlacement,
    written: WrittenPitch,
) -> (ObjectId, ObjectId, Event) {
    let event_id = ctx.id();
    let head_id = ctx.id();
    let head = NoteHead::new(
        head_id,
        event_id,
        written,
        sounding_for(written),
        ctx.order(),
    );
    let event = Event::new(EventSpec {
        id: event_id,
        staff_id,
        measure_id,
        offset: placement.offset,
        voice: placement.voice,
        base_value: placement.base_value,
        dots: placement.dots,
        kind: EventKind::Chord { heads: vec![head] },
        creation_order: ctx.order(),
    })
    .expect("gültiges Ereignis");
    (event_id, head_id, event)
}

fn add_chord(
    ctx: &mut TestContext,
    fixture: &mut Fixture,
    measure_index: usize,
    placement: NotePlacement,
    written: WrittenPitch,
) -> (ObjectId, ObjectId) {
    let measure_id = fixture.measure_ids[measure_index];
    let (event_id, head_id, event) =
        make_chord_event(ctx, fixture.staff_id, measure_id, placement, written);
    fixture.score.instruments[0].staves[0].measures[measure_index]
        .voices
        .voices[placement.voice.index()]
    .push(event);
    (event_id, head_id)
}

fn add_rest(
    ctx: &mut TestContext,
    fixture: &mut Fixture,
    measure_index: usize,
    placement: NotePlacement,
) -> ObjectId {
    let event_id = ctx.id();
    let event = Event::new(EventSpec {
        id: event_id,
        staff_id: fixture.staff_id,
        measure_id: fixture.measure_ids[measure_index],
        offset: placement.offset,
        voice: placement.voice,
        base_value: placement.base_value,
        dots: placement.dots,
        kind: EventKind::Rest(Rest {
            kind: RestKind::Normal,
        }),
        creation_order: ctx.order(),
    })
    .expect("gültige Pause");
    fixture.score.instruments[0].staves[0].measures[measure_index]
        .voices
        .voices[placement.voice.index()]
    .push(event);
    event_id
}

fn add_mark(
    ctx: &mut TestContext,
    fixture: &mut Fixture,
    kind: MarkKind,
    anchor: MarkAnchor,
) -> ObjectId {
    let id = ctx.id();
    let mark = Mark::new(id, kind, anchor, ctx.order()).expect("gültiges Zeichen");
    fixture.score.marks.push(mark);
    id
}

fn tuplet(
    ctx: &mut TestContext,
    fixture: &Fixture,
    measure_index: usize,
    start: Rational64,
    end: Rational64,
) -> Tuplet {
    let measure_id = fixture.measure_ids[measure_index];
    Tuplet::new(
        ctx.id(),
        fixture.staff_id,
        VoiceNumber::ONE,
        TimeAnchor::measure_offset(measure_id, start),
        TimeAnchor::measure_offset(measure_id, end),
        TupletRatio::new(2, 3).expect("3:2"),
        NoteValue::EIGHTH,
    )
}

fn quarter(offset: Rational64, voice: VoiceNumber) -> NotePlacement {
    NotePlacement {
        offset,
        voice,
        base_value: NoteValue::QUARTER,
        dots: Dots::NONE,
    }
}

fn whole(offset: Rational64, voice: VoiceNumber) -> NotePlacement {
    NotePlacement {
        offset,
        voice,
        base_value: NoteValue::WHOLE,
        dots: Dots::NONE,
    }
}

fn first_head(event: &Event) -> &NoteHead {
    match &event.kind {
        EventKind::Chord { heads } => &heads[0],
        EventKind::Rest(_) => panic!("Ereignis hat keinen Kopf"),
    }
}

fn first_head_mut(event: &mut Event) -> &mut NoteHead {
    match &mut event.kind {
        EventKind::Chord { heads } => &mut heads[0],
        EventKind::Rest(_) => panic!("Ereignis hat keinen Kopf"),
    }
}

fn add_grace_group(
    ctx: &mut TestContext,
    fixture: &mut Fixture,
    event_id: ObjectId,
    placement: GracePlacement,
) {
    let group_id = ctx.id();
    let note_id = ctx.id();
    let head_id = ctx.id();
    let head = NoteHead::new(
        head_id,
        note_id,
        written_c(PitchStep::D, 4),
        sounding_for(written_c(PitchStep::D, 4)),
        ctx.order(),
    );
    let note = GraceNote::new(
        note_id,
        NoteValue::EIGHTH,
        Dots::NONE,
        vec![head],
        ctx.order(),
    )
    .expect("gültige Vorschlagsnote");
    let mut group = GraceGroup::new(group_id, placement);
    group.notes.push(note);
    fixture.event_mut(event_id).grace.push(group);
}

#[test]
fn empty_chord_and_invalid_anchor_are_rejected_at_construction() {
    let mut ctx = TestContext::new();
    let event_id = ctx.id();
    let error = Event::new(EventSpec {
        id: event_id,
        staff_id: ctx.id(),
        measure_id: ctx.id(),
        offset: Rational64::ZERO,
        voice: VoiceNumber::ONE,
        base_value: NoteValue::QUARTER,
        dots: Dots::NONE,
        kind: EventKind::Chord { heads: Vec::new() },
        creation_order: ctx.order(),
    })
    .expect_err("leerer Akkord muss abgelehnt werden");
    assert_eq!(error, ModelError::EmptyChord);

    let mark_id = ctx.id();
    let error = Mark::new(
        mark_id,
        MarkKind::Tie,
        MarkAnchor::Position {
            time: TimeAnchor::measure_start(ctx.id()),
        },
        ctx.order(),
    )
    .expect_err("falsche Ankerklasse muss abgelehnt werden");
    assert_eq!(error, ModelError::InvalidMarkAnchor);
}

#[test]
fn four_independent_voices_validate() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let voices = [
        VoiceNumber::ONE,
        VoiceNumber::TWO,
        VoiceNumber::THREE,
        VoiceNumber::FOUR,
    ];
    for (index, voice) in voices.iter().copied().enumerate() {
        let step = [PitchStep::C, PitchStep::E, PitchStep::G, PitchStep::C][index];
        add_chord(
            &mut ctx,
            &mut fixture,
            0,
            quarter(Rational64::ZERO, voice),
            written_c(step, 4),
        );
    }
    fixture
        .score
        .validate()
        .expect("vier Stimmen sind zulässig");
}

#[test]
fn overlapping_events_in_one_voice_are_rejected() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(rational(1, 8), VoiceNumber::ONE),
        written_c(PitchStep::E, 4),
    );
    let error = fixture
        .score
        .validate()
        .expect_err("überlappende Ereignisse müssen abgelehnt werden");
    assert_eq!(error.code(), ValidationCode::EventOverlap);
}

#[test]
fn event_beyond_the_measure_end_is_rejected() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(rational(7, 8), VoiceNumber::ONE),
        written_c(PitchStep::G, 4),
    );
    let error = fixture
        .score
        .validate()
        .expect_err("Ereignis hinter dem Taktende muss abgelehnt werden");
    assert_eq!(error.code(), ValidationCode::EventOutsideMeasure);
}

#[test]
fn rests_are_events_without_heads() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let rest_id = add_rest(
        &mut ctx,
        &mut fixture,
        0,
        NotePlacement {
            offset: Rational64::ZERO,
            voice: VoiceNumber::ONE,
            base_value: NoteValue::WHOLE,
            dots: Dots::NONE,
        },
    );
    let event = fixture.event(rest_id);
    assert!(matches!(event.kind, EventKind::Rest(_)));
    assert!(event.grace.is_empty());
    fixture.score.validate().expect("Pause ist zulässig");
}

#[test]
fn complex_meter_boundaries_are_exact() {
    let mut ctx = TestContext::new();
    let seven_eight = TimeSignature::from_pairs(&[(3, 8), (2, 8), (2, 8)]).expect("7/8");
    let composite = TimeSignature::from_pairs(&[(2, 4), (3, 8)]).expect("2/4+3/8");
    let unusual = TimeSignature::simple(5, 6).expect("5/6");
    assert_eq!(seven_eight.duration(), rational(7, 8));
    assert_eq!(composite.duration(), rational(7, 8));
    assert_eq!(unusual.duration(), rational(5, 6));

    let fixture = Fixture::with_signatures(&mut ctx, vec![seven_eight, composite, unusual]);
    assert_eq!(
        fixture.score.measure_starts().expect("Zeitachse"),
        vec![Rational64::ZERO, rational(7, 8), rational(7, 4),]
    );
    fixture.score.validate().expect("Taktspuren sind zulässig");
}

#[test]
fn nested_triplet_and_quintuplet_durations_are_exact() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let measure_id = fixture.measure_ids[0];

    let triplet_id = ctx.id();
    let quintuplet_id = ctx.id();
    let mut triplet = Tuplet::new(
        triplet_id,
        fixture.staff_id,
        VoiceNumber::ONE,
        TimeAnchor::measure_start(measure_id),
        TimeAnchor::measure_offset(measure_id, rational(1, 4)),
        TupletRatio::new(2, 3).expect("3:2"),
        NoteValue::EIGHTH,
    );
    let mut quintuplet = Tuplet::new(
        quintuplet_id,
        fixture.staff_id,
        VoiceNumber::ONE,
        TimeAnchor::measure_start(measure_id),
        TimeAnchor::measure_offset(measure_id, rational(1, 12)),
        TupletRatio::new(4, 5).expect("5:4"),
        NoteValue::THIRTY_SECOND,
    );
    quintuplet.parent = Some(triplet_id);
    triplet.number_format = TupletNumberFormat::Normal;
    fixture.score.tuplets.push(triplet);
    fixture.score.tuplets.push(quintuplet);

    for index in 0..5 {
        let placement = NotePlacement {
            offset: rational(index, 60),
            voice: VoiceNumber::ONE,
            base_value: NoteValue::THIRTY_SECOND,
            dots: Dots::NONE,
        };
        let (event_id, _) = add_chord(
            &mut ctx,
            &mut fixture,
            0,
            placement,
            written_c(PitchStep::C, 4),
        );
        let event = fixture.event_mut(event_id);
        event.tuplet_ids = vec![triplet_id, quintuplet_id];
    }

    for offset in [rational(1, 12), rational(1, 6)] {
        let (event_id, _) = add_chord(
            &mut ctx,
            &mut fixture,
            0,
            NotePlacement {
                offset,
                voice: VoiceNumber::ONE,
                base_value: NoteValue::EIGHTH,
                dots: Dots::NONE,
            },
            written_c(PitchStep::G, 4),
        );
        fixture.event_mut(event_id).tuplet_ids = vec![triplet_id];
    }

    fixture
        .score
        .validate()
        .expect("verschachtelte Teilungen sind zulässig");
    let first_event = fixture.score.instruments[0].staves[0].measures[0]
        .voices
        .voices[0][0]
        .clone();
    assert_eq!(
        fixture.score.event_duration(&first_event).expect("Dauer"),
        rational(1, 60)
    );
    let last_event = fixture.score.instruments[0].staves[0].measures[0]
        .voices
        .voices[0][6]
        .clone();
    assert_eq!(
        fixture.score.event_duration(&last_event).expect("Dauer"),
        rational(1, 12)
    );
}

#[test]
fn anchor_at_measure_end_is_normalized_and_rejected() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 2);
    let first = fixture.measure_ids[0];
    let second = fixture.measure_ids[1];

    assert_eq!(
        fixture
            .score
            .time_of_anchor(TimeAnchor::measure_start(first))
            .expect("Taktanfang"),
        Rational64::ZERO
    );
    assert_eq!(
        fixture
            .score
            .time_of_anchor(TimeAnchor::measure_offset(first, rational(1, 4)))
            .expect("Innenpunkt"),
        rational(1, 4)
    );
    assert_eq!(
        fixture
            .score
            .time_of_anchor(TimeAnchor::measure_start(second))
            .expect("zweiter Takt"),
        rational(1, 1)
    );
    assert_eq!(
        fixture
            .score
            .time_of_anchor(TimeAnchor::measure(
                second,
                Rational64::ZERO,
                AnchorSide::Right,
            ))
            .expect("rechte Grenze"),
        rational(1, 1)
    );
    assert_eq!(
        fixture
            .score
            .time_of_anchor(TimeAnchor::score_end(fixture.score.id()))
            .expect("Satzende"),
        rational(2, 1)
    );
    assert_eq!(
        fixture
            .score
            .time_of_anchor(TimeAnchor::measure(
                first,
                rational(1, 1),
                AnchorSide::Right,
            ))
            .expect_err("Taktende muss als Folgeanker geschrieben werden")
            .code(),
        ValidationCode::InvalidAnchor
    );
}

#[test]
fn ties_span_three_measures_and_form_a_chain() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 3);
    let mut heads = Vec::new();
    for measure_index in 0..3 {
        let (_, head_id) = add_chord(
            &mut ctx,
            &mut fixture,
            measure_index,
            whole(Rational64::ZERO, VoiceNumber::ONE),
            written_c(PitchStep::C, 4),
        );
        heads.push(head_id);
    }
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Tie,
        MarkAnchor::TwoHeads {
            first: heads[0],
            second: heads[1],
        },
    );
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Tie,
        MarkAnchor::TwoHeads {
            first: heads[1],
            second: heads[2],
        },
    );

    fixture.score.validate().expect("Haltekette ist zulässig");
    assert_eq!(
        fixture.score.tie_chain(heads[0]).expect("Haltekette"),
        heads
    );
    assert_eq!(
        fixture.score.tie_chain(heads[1]).expect("Teilkette"),
        heads[1..].to_vec()
    );
}

#[test]
fn tie_between_different_sounding_heights_is_rejected() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 2);
    let (_, first_head) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        whole(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    let (_, second_head) = add_chord(
        &mut ctx,
        &mut fixture,
        1,
        whole(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::D, 4),
    );
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Tie,
        MarkAnchor::TwoHeads {
            first: first_head,
            second: second_head,
        },
    );
    let error = fixture
        .score
        .validate()
        .expect_err("Tonhöhenverschiedene Haltebögen müssen abgelehnt werden");
    assert_eq!(error.code(), ValidationCode::InvalidTie);
}

#[test]
fn grace_notes_do_not_change_metric_duration() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (main_event_id, _) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    let group_id = ctx.id();
    let grace_note_id = ctx.id();
    let grace_head_id = ctx.id();
    let grace_head = NoteHead::new(
        grace_head_id,
        grace_note_id,
        written_c(PitchStep::D, 4),
        sounding_for(written_c(PitchStep::D, 4)),
        ctx.order(),
    );
    let grace_note = GraceNote::new(
        grace_note_id,
        NoteValue::EIGHTH,
        Dots::NONE,
        vec![grace_head],
        ctx.order(),
    )
    .expect("gültige Vorschlagsnote");
    let mut group = GraceGroup::new(group_id, GracePlacement::Before);
    group.notes.push(grace_note);
    fixture.event_mut(main_event_id).grace.push(group);

    fixture
        .score
        .validate()
        .expect("Vorschlagsgruppe ist zulässig");
    let main_event = fixture.event(main_event_id).clone();
    assert_eq!(
        fixture.score.event_duration(&main_event).expect("Dauer"),
        rational(1, 4)
    );
}

#[test]
fn marks_cover_position_head_and_time_span_anchors() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let measure_id = fixture.measure_ids[0];
    let (_, head_id) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        NotePlacement {
            offset: Rational64::ZERO,
            voice: VoiceNumber::ONE,
            base_value: NoteValue::HALF,
            dots: Dots::NONE,
        },
        written_c(PitchStep::C, 4),
    );
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Fingering,
        MarkAnchor::Head { head_id },
    );
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Dynamic,
        MarkAnchor::Position {
            time: TimeAnchor::measure_start(measure_id),
        },
    );
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Pedal,
        MarkAnchor::TimeSpan {
            start: TimeAnchor::measure_start(measure_id),
            end: TimeAnchor::measure_offset(measure_id, rational(1, 2)),
        },
    );
    fixture
        .score
        .validate()
        .expect("Zeichen und Linie sind zulässig");
    let line_mark = fixture
        .score
        .marks
        .iter()
        .find(|mark| mark.kind == MarkKind::Pedal)
        .expect("Pedallinie");
    assert!(line_mark.line.is_some());
}

#[test]
fn linked_staff_references_the_source_without_events() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    let linked_id = ctx.id();
    let mut linked = Staff::new(
        linked_id,
        fixture.instrument_id,
        StaffType::new(StaffFamily::Standard, 5).expect("fünf Linien"),
    );
    linked.measures = fixture
        .measure_ids
        .iter()
        .map(|measure_id| StaffMeasure::empty(*measure_id))
        .collect();
    linked.source = Some(fixture.staff_id);
    fixture.score.instruments[0].staves.push(linked);

    fixture
        .score
        .validate()
        .expect("verknüpfte Zeile ist zulässig");
    let staff = fixture.score.staff(linked_id).expect("verknüpfte Zeile");
    assert_eq!(staff.source, Some(fixture.staff_id));
    assert!(
        staff
            .measures
            .iter()
            .all(|measure| { measure.voices.voices.iter().all(|events| events.is_empty()) })
    );
}

#[test]
fn views_are_links_without_duplicated_music() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::TWO),
        written_c(PitchStep::E, 4),
    );

    let master_id = ctx.id();
    let excerpt_id = ctx.id();
    let document_id = ctx.id();
    let mut master = ScoreView::new(
        master_id,
        "Partitur",
        ViewKind::Master,
        PitchDisplay::Sounding,
    );
    let mut master_source = ViewSource::new(fixture.score.id());
    master_source.staves.push(ViewStaff {
        staff_id: fixture.staff_id,
        voices: VoiceMask::ALL,
    });
    master.sources.push(master_source);

    let mut excerpt = ScoreView::new(
        excerpt_id,
        "Stimme 1",
        ViewKind::Excerpt,
        PitchDisplay::Written,
    );
    let mut excerpt_source = ViewSource::new(fixture.score.id());
    excerpt_source.staves.push(ViewStaff {
        staff_id: fixture.staff_id,
        voices: VoiceMask::only(VoiceNumber::ONE),
    });
    excerpt.sources.push(excerpt_source);

    let mut document = Document::new(
        document_id,
        Metadata::new("Testsatz", "Anonym", "Public Domain", "de"),
    );
    document.master_view = Some(master_id);
    document.views.push(master);
    document.views.push(excerpt);
    document.scores.push(fixture.score);
    prepare_document(&mut ctx, &mut document);

    document
        .validate()
        .expect("Dokument mit Sichten ist zulässig");
    assert_eq!(
        document.views[1].sources[0].staves[0].voices,
        VoiceMask::only(VoiceNumber::ONE)
    );
    assert_eq!(
        document.scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices
            .iter()
            .filter(|events| !events.is_empty())
            .count(),
        2
    );
}

#[test]
fn missing_master_view_is_rejected() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let excerpt_id = ctx.id();
    let document_id = ctx.id();
    let mut excerpt = ScoreView::new(
        excerpt_id,
        "Auszug",
        ViewKind::Excerpt,
        PitchDisplay::Written,
    );
    let mut source = ViewSource::new(fixture.score.id());
    source.staves.push(ViewStaff {
        staff_id: fixture.staff_id,
        voices: VoiceMask::ALL,
    });
    excerpt.sources.push(source);

    let mut document = Document::new(
        document_id,
        Metadata::new("Testsatz", "Anonym", "Public Domain", "de"),
    );
    document.views.push(excerpt);
    document.scores.push(fixture.score);
    prepare_document(&mut ctx, &mut document);

    let error = document.validate().expect_err("Masteransicht muss fehlen");
    assert_eq!(error.code(), ValidationCode::MissingMasterView);
}

#[test]
fn measure_sum_overflow_is_reported() {
    let mut ctx = TestContext::new();
    let huge = rational(i64::MAX, 1);
    let first_id = ctx.id();
    let second_id = ctx.id();
    let first = Measure::new(
        first_id,
        signature(4, 4),
        huge,
        Barline::Single,
        Barline::Single,
    )
    .expect("sehr langer Takt");
    let second = Measure::new(
        second_id,
        signature(4, 4),
        huge,
        Barline::Single,
        Barline::Single,
    )
    .expect("sehr langer Takt");
    let fixture = Fixture::from_measures(&mut ctx, vec![first, second]);

    assert_eq!(
        fixture
            .score
            .measure_starts()
            .expect_err("Summe läuft über")
            .code(),
        ValidationCode::TimeOverflow
    );
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Summe läuft über")
            .code(),
        ValidationCode::TimeOverflow
    );
}

#[test]
fn event_end_overflow_is_reported() {
    let mut ctx = TestContext::new();
    let measure_id = ctx.id();
    let measure = Measure::new(
        measure_id,
        signature(4, 4),
        rational(i64::MAX, 1),
        Barline::Single,
        Barline::Single,
    )
    .expect("sehr langer Takt");
    let mut fixture = Fixture::from_measures(&mut ctx, vec![measure]);
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        NotePlacement {
            offset: rational(i64::MAX, 1),
            voice: VoiceNumber::ONE,
            base_value: NoteValue::EIGHTH,
            dots: Dots::NONE,
        },
        written_c(PitchStep::C, 4),
    );

    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Ereignisende läuft über")
            .code(),
        ValidationCode::TimeOverflow
    );
}

#[test]
fn duplicated_identities_are_rejected() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let duplicate = fixture.measure_ids[0];
    let mut document = Document::new(
        duplicate,
        Metadata::new("Doppelt", "Anonym", "Public Domain", "de"),
    );
    document.master_view = Some(ctx.id());
    document.scores.push(fixture.score);
    prepare_document(&mut ctx, &mut document);
    assert_eq!(
        document.validate().expect_err("doppelte ID").code(),
        ValidationCode::DuplicateId
    );
}

#[test]
fn score_and_document_validation_are_separate() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    fixture.score.validate().expect("gültiger Satz");
    assert_eq!(
        fixture
            .score
            .time_of_anchor(TimeAnchor::score_end(fixture.score.id()))
            .expect("Satzende"),
        rational(1, 1)
    );
}

struct XorShift64(u64);

impl XorShift64 {
    fn next(&mut self) -> u64 {
        let mut value = self.0;
        value ^= value << 13;
        value ^= value >> 7;
        value ^= value << 17;
        self.0 = value;
        value
    }
}

#[test]
fn random_duration_law_is_reproducible() {
    fn run(seed: u64) -> Vec<Rational64> {
        let mut random = XorShift64(seed);
        let mut results = Vec::new();
        for _ in 0..2_000 {
            let exponent = -10 + i8::try_from(random.next() % 14).expect("klein");
            let dots = u8::try_from(random.next() % 5).expect("klein");
            let level_count = usize::try_from(random.next() % 5).expect("klein");
            let base = NoteValue::new(exponent).expect("gültiger Notenwert");
            let points = Dots::new(dots).expect("gültige Punktzahl");
            let mut ratios = Vec::with_capacity(level_count);
            for _ in 0..level_count {
                let normal = u8::try_from(1 + random.next() % 7).expect("klein");
                let actual = u8::try_from(2 + random.next() % 7).expect("klein");
                ratios.push(TupletRatio::new(normal, actual).expect("gültiges Verhältnis"));
            }
            let duration = notated_duration(base, points, &ratios).expect("Dauer ist darstellbar");
            assert!(duration.is_positive());
            assert!(duration.denominator() > 0);

            let mut expected = base.as_whole_notes();
            expected = expected
                .checked_mul(points.factor())
                .expect("Testwert bleibt darstellbar");
            for ratio in &ratios {
                expected = expected
                    .checked_mul(ratio.factor())
                    .expect("Testwert bleibt darstellbar");
            }
            assert_eq!(duration, expected);
            results.push(duration);
        }
        results
    }

    assert_eq!(run(0x9E37_79B9_7F4A_7C15), run(0x9E37_79B9_7F4A_7C15));
}

fn p03_written(index: usize) -> WrittenPitch {
    const PITCHES: [(PitchStep, i8); 8] = [
        (PitchStep::C, 4),
        (PitchStep::E, 4),
        (PitchStep::G, 4),
        (PitchStep::A, 4),
        (PitchStep::G, 4),
        (PitchStep::E, 4),
        (PitchStep::D, 4),
        (PitchStep::B, 3),
    ];
    let (step, octave) = PITCHES[index];
    written_c(step, octave)
}

fn build_p03_m(ctx: &mut TestContext) -> Score {
    let score_id = ctx.id();
    let measure_count = 256;
    let signature = signature(4, 4);
    let mut measures = Vec::with_capacity(measure_count);
    let mut measure_ids = Vec::with_capacity(measure_count);
    for _ in 0..measure_count {
        let id = ctx.id();
        measures.push(
            Measure::from_signature(id, signature.clone(), Barline::Single, Barline::Single)
                .expect("4/4"),
        );
        measure_ids.push(id);
    }

    let mut score = Score::new(score_id, "P03 M");
    for instrument_index in 0..16 {
        let instrument_id = ctx.id();
        let staff_id = ctx.id();
        let mut staff = Staff::new(
            staff_id,
            instrument_id,
            StaffType::new(StaffFamily::Standard, 5).expect("fünf Linien"),
        );
        for (measure_index, measure_id) in measure_ids.iter().enumerate() {
            let mut staff_measure = StaffMeasure::empty(*measure_id);
            for index in 0..8 {
                let placement = NotePlacement {
                    offset: rational(i64::try_from(index).expect("klein"), 8),
                    voice: VoiceNumber::ONE,
                    base_value: NoteValue::EIGHTH,
                    dots: Dots::NONE,
                };
                let (_, _, event) =
                    make_chord_event(ctx, staff_id, *measure_id, placement, p03_written(index));
                staff_measure.voices.voices[0].push(event);
            }
            if (measure_index + 1) % 4 == 0 {
                for index in 0..4 {
                    let placement = NotePlacement {
                        offset: rational(i64::from(index), 4),
                        voice: VoiceNumber::TWO,
                        base_value: NoteValue::QUARTER,
                        dots: Dots::NONE,
                    };
                    let (_, _, event) = make_chord_event(
                        ctx,
                        staff_id,
                        *measure_id,
                        placement,
                        written_c(PitchStep::C, 3),
                    );
                    staff_measure.voices.voices[1].push(event);
                }
            }
            staff.measures.push(staff_measure);
        }
        let mut instrument = Instrument::new(
            instrument_id,
            format!("flute-{instrument_index}"),
            "Flöte",
            "Fl.",
            Transposition::IDENTITY,
        );
        instrument.playing_range = Some(test_playing_range());
        instrument.staves.push(staff);
        score.instruments.push(instrument);
    }
    score.measures = measures;
    score
}

#[test]
fn large_p03_m_score_validates() {
    let mut ctx = TestContext::new();
    let score = build_p03_m(&mut ctx);
    let event_count: usize = score
        .instruments
        .iter()
        .flat_map(|instrument| instrument.staves.iter())
        .flat_map(|staff| staff.measures.iter())
        .flat_map(|staff_measure| staff_measure.voices.voices.iter())
        .map(Vec::len)
        .sum();
    assert_eq!(score.instruments.len(), 16);
    assert_eq!(score.measures.len(), 256);
    assert_eq!(event_count, 36_864);
    score.validate().expect("große Partitur ist zulässig");
}

#[test]
fn storage_sizes_remain_compact() {
    assert!(std::mem::size_of::<ObjectId>() == 16);
    assert!(std::mem::size_of::<NoteValue>() == 1);
    assert!(std::mem::size_of::<Dots>() == 1);
    assert!(std::mem::size_of::<VoiceNumber>() == 1);
    assert!(std::mem::size_of::<Event>() <= 256);
    assert!(std::mem::size_of::<NoteHead>() <= 128);
}

#[test]
fn empty_structures_and_unsupported_schemas_are_rejected() {
    let mut ctx = TestContext::new();
    let metadata = || Metadata::new("Leer", "Anonym", "Public Domain", "de");

    let empty_document = Document::new(ctx.id(), metadata());
    assert_eq!(
        empty_document
            .validate()
            .expect_err("leeres Dokument")
            .code(),
        ValidationCode::EmptyDocument
    );

    let mut unsupported = Document::new(ctx.id(), metadata());
    unsupported.schema = SchemaVersion::new(2, 0);
    assert_eq!(
        unsupported
            .validate()
            .expect_err("unbekannte Hauptversion")
            .code(),
        ValidationCode::UnsupportedSchema
    );

    let no_measures = Fixture::new_44(&mut ctx, 0);
    assert_eq!(
        no_measures.score.validate().expect_err("kein Takt").code(),
        ValidationCode::EmptyMeasureList
    );

    let mut no_instruments = Fixture::new_44(&mut ctx, 1);
    no_instruments.score.instruments.clear();
    assert_eq!(
        no_instruments
            .score
            .validate()
            .expect_err("kein Instrument")
            .code(),
        ValidationCode::EmptyInstrumentList
    );

    let mut no_staves = Fixture::new_44(&mut ctx, 1);
    no_staves.score.instruments[0].staves.clear();
    assert_eq!(
        no_staves.score.validate().expect_err("keine Zeile").code(),
        ValidationCode::EmptyStaffList
    );
}

#[test]
fn staff_tracks_owners_and_links_are_checked() {
    let staff_type = StaffType::new(StaffFamily::Standard, 5).expect("fünf Linien");

    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    fixture.score.instruments[0].staves[0].measures.pop();
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Taktspur passt nicht")
            .code(),
        ValidationCode::InvalidStaffTrack
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let foreign_owner = ctx.id();
    fixture.score.instruments[0].staves[0].owner_instrument = foreign_owner;
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("falscher Eigentümer")
            .code(),
        ValidationCode::StaffOwnerMismatch
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let linked_id = ctx.id();
    let mut linked = Staff::new(linked_id, fixture.instrument_id, staff_type);
    linked.measures = fixture
        .measure_ids
        .iter()
        .map(|measure_id| StaffMeasure::empty(*measure_id))
        .collect();
    linked.source = Some(fixture.staff_id);
    let (_, _, event) = make_chord_event(
        &mut ctx,
        linked_id,
        fixture.measure_ids[0],
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    linked.measures[0].voices.voices[0].push(event);
    fixture.score.instruments[0].staves.push(linked);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("verknüpfte Zeile enthält Ereignisse")
            .code(),
        ValidationCode::LinkedStaffHasEvents
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let linked_id = ctx.id();
    let mut linked = Staff::new(linked_id, fixture.instrument_id, staff_type);
    linked.measures = fixture
        .measure_ids
        .iter()
        .map(|measure_id| StaffMeasure::empty(*measure_id))
        .collect();
    linked.source = Some(fixture.staff_id);
    fixture.score.instruments[0].staves[0].source = Some(linked_id);
    fixture.score.instruments[0].staves.push(linked);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Zyklus in Zeilenverknüpfung")
            .code(),
        ValidationCode::LinkedStaffCycle
    );
}

#[test]
fn sections_are_checked_against_measures() {
    let mut ctx = TestContext::new();

    let mut fixture = Fixture::new_44(&mut ctx, 2);
    let later = Section::new(ctx.id(), "B", fixture.measure_ids[1]);
    let earlier = Section::new(ctx.id(), "A", fixture.measure_ids[0]);
    fixture.score.sections.push(later);
    fixture.score.sections.push(earlier);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Abschnitte sind nicht geordnet")
            .code(),
        ValidationCode::InvalidSectionOrder
    );

    let mut fixture = Fixture::new_44(&mut ctx, 2);
    let section_id = ctx.id();
    fixture.score.measures[0].set_section(Some(section_id));
    fixture
        .score
        .sections
        .push(Section::new(section_id, "A", fixture.measure_ids[1]));
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Abschnittsverweis zeigt auf falschen Takt")
            .code(),
        ValidationCode::InvalidSectionOrder
    );

    let mut fixture = Fixture::new_44(&mut ctx, 2);
    let mut section = Section::new(ctx.id(), "A", fixture.measure_ids[1]);
    section.pause_before_seconds = Some(rational(-1, 1));
    fixture.score.sections.push(section);
    assert_eq!(
        fixture.score.validate().expect_err("negative Pause").code(),
        ValidationCode::InvalidSection
    );

    let mut fixture = Fixture::new_44(&mut ctx, 2);
    let section_id = ctx.id();
    fixture.score.measures[1].set_section(Some(section_id));
    fixture
        .score
        .sections
        .push(Section::new(section_id, "A", fixture.measure_ids[1]));
    fixture.score.validate().expect("gültiger Abschnitt");
}

#[test]
fn invalid_tuplet_sets_are_rejected() {
    let mut ctx = TestContext::new();

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let equal_bounds = tuplet(&mut ctx, &fixture, 0, Rational64::ZERO, Rational64::ZERO);
    fixture.score.tuplets.push(equal_bounds);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Teilung ohne Dauer")
            .code(),
        ValidationCode::InvalidTuplet
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let parent = tuplet(&mut ctx, &fixture, 0, Rational64::ZERO, rational(1, 2));
    let parent_id = parent.id();
    let mut child = tuplet(&mut ctx, &fixture, 0, rational(1, 2), rational(3, 4));
    child.parent = Some(parent_id);
    fixture.score.tuplets.push(parent);
    fixture.score.tuplets.push(child);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Kind liegt außerhalb des Elternintervalls")
            .code(),
        ValidationCode::InvalidTupletHierarchy
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    fixture.score.tuplets.push(tuplet(
        &mut ctx,
        &fixture,
        0,
        Rational64::ZERO,
        rational(1, 2),
    ));
    fixture.score.tuplets.push(tuplet(
        &mut ctx,
        &fixture,
        0,
        rational(1, 4),
        rational(3, 4),
    ));
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("überkreuzte Teilungsintervalle")
            .code(),
        ValidationCode::InvalidTupletHierarchy
    );
}

#[test]
fn events_must_match_their_tuplet_region() {
    let mut ctx = TestContext::new();

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    fixture.score.tuplets.push(tuplet(
        &mut ctx,
        &fixture,
        0,
        Rational64::ZERO,
        rational(1, 2),
    ));
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Ereignis nennt seine Teilung nicht")
            .code(),
        ValidationCode::InvalidTupletChain
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    fixture.score.tuplets.push(tuplet(
        &mut ctx,
        &fixture,
        0,
        Rational64::ZERO,
        rational(1, 2),
    ));
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        NotePlacement {
            offset: rational(1, 4),
            voice: VoiceNumber::ONE,
            base_value: NoteValue::HALF,
            dots: Dots::NONE,
        },
        written_c(PitchStep::G, 4),
    );
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Ereignis überschneidet die Teilungsgrenze")
            .code(),
        ValidationCode::InvalidTupletCoverage
    );
}

#[test]
fn ties_are_unique_and_must_be_adjacent() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 3);
    let mut heads = Vec::new();
    for measure_index in 0..3 {
        let (_, head) = add_chord(
            &mut ctx,
            &mut fixture,
            measure_index,
            whole(Rational64::ZERO, VoiceNumber::ONE),
            written_c(PitchStep::C, 4),
        );
        heads.push(head);
    }
    let tie_anchor = MarkAnchor::TwoHeads {
        first: heads[0],
        second: heads[1],
    };
    add_mark(&mut ctx, &mut fixture, MarkKind::Tie, tie_anchor);
    add_mark(&mut ctx, &mut fixture, MarkKind::Tie, tie_anchor);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("doppelte Halteverbindung")
            .code(),
        ValidationCode::InvalidTie
    );

    let mut fixture = Fixture::new_44(&mut ctx, 2);
    let (_, first_head) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    let (_, second_head) = add_chord(
        &mut ctx,
        &mut fixture,
        1,
        whole(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Tie,
        MarkAnchor::TwoHeads {
            first: first_head,
            second: second_head,
        },
    );
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Haltebogen über eine Lücke")
            .code(),
        ValidationCode::InvalidTie
    );
}

#[test]
fn event_order_context_and_execution_are_validated() {
    let mut ctx = TestContext::new();

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(rational(1, 2), VoiceNumber::ONE),
        written_c(PitchStep::E, 4),
    );
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Ereignisse sind nicht nach Einsatz sortiert")
            .code(),
        ValidationCode::EventOrder
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (event_id, _) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    fixture.event_mut(event_id).voice = VoiceNumber::TWO;
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Stimme passt nicht zum Listenplatz")
            .code(),
        ValidationCode::EventContextMismatch
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (event_id, _) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    fixture.event_mut(event_id).execution.absolute_velocity = Some(128);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Anschlag über 127")
            .code(),
        ValidationCode::InvalidEventContent
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(rational(-1, 4), VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("negativer Einsatz")
            .code(),
        ValidationCode::EventOffsetInvalid
    );
}

#[test]
fn notehead_data_is_validated() {
    let mut ctx = TestContext::new();

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (event_id, _) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    first_head_mut(fixture.event_mut(event_id)).sounding = SoundingPitch::new(rational(-1, 1), 0);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("negative klingende Höhe")
            .code(),
        ValidationCode::InvalidNoteHead
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (event_id, _) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    first_head_mut(fixture.event_mut(event_id)).string_fret =
        Some(StringFret { string: 0, fret: 0 });
    assert_eq!(
        fixture.score.validate().expect_err("Saite 0").code(),
        ValidationCode::InvalidNoteHead
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (event_id, _) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    let foreign_chord = ctx.id();
    first_head_mut(fixture.event_mut(event_id)).chord_id = foreign_chord;
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Kopf verweist auf falschen Akkord")
            .code(),
        ValidationCode::HeadChordMismatch
    );
}

#[test]
fn grace_groups_are_only_valid_on_chords() {
    let mut ctx = TestContext::new();

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let rest_id = add_rest(
        &mut ctx,
        &mut fixture,
        0,
        whole(Rational64::ZERO, VoiceNumber::ONE),
    );
    add_grace_group(&mut ctx, &mut fixture, rest_id, GracePlacement::Before);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Vorschlag an einer Pause")
            .code(),
        ValidationCode::InvalidGraceGroup
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (event_id, _) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    add_grace_group(&mut ctx, &mut fixture, event_id, GracePlacement::Before);
    add_grace_group(&mut ctx, &mut fixture, event_id, GracePlacement::Before);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("zwei Gruppen an derselben Vorschlagsseite")
            .code(),
        ValidationCode::InvalidGraceGroup
    );
}

#[test]
fn mark_anchors_scopes_and_lines_are_validated() {
    let mut ctx = TestContext::new();

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (_, head_id) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Fingering,
        MarkAnchor::Head { head_id },
    );
    let foreign_instrument = ctx.id();
    fixture.score.marks.last_mut().expect("Zeichen").scope = MarkScope::Instrument {
        instrument_id: foreign_instrument,
    };
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("unbekanntes Instrument im Geltungsbereich")
            .code(),
        ValidationCode::InvalidMarkScope
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (_, head_id) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Fingering,
        MarkAnchor::Head { head_id },
    );
    fixture.score.marks.last_mut().expect("Zeichen").kind = MarkKind::Tie;
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Ankerklasse passt nicht zum Zeichentyp")
            .code(),
        ValidationCode::InvalidMark
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let measure_id = fixture.measure_ids[0];
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Pedal,
        MarkAnchor::TimeSpan {
            start: TimeAnchor::measure_start(measure_id),
            end: TimeAnchor::measure_offset(measure_id, rational(1, 2)),
        },
    );
    fixture.score.marks.last_mut().expect("Zeichen").line = None;
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Linie ohne Geometrie")
            .code(),
        ValidationCode::InvalidMark
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let measure_id = fixture.measure_ids[0];
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Pedal,
        MarkAnchor::TimeSpan {
            start: TimeAnchor::measure_offset(measure_id, rational(1, 2)),
            end: TimeAnchor::measure_offset(measure_id, rational(1, 4)),
        },
    );
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Zeitspanne endet vor ihrem Anfang")
            .code(),
        ValidationCode::InvalidMark
    );

    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let missing_head = ctx.id();
    add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Fingering,
        MarkAnchor::Head {
            head_id: missing_head,
        },
    );
    assert_eq!(
        fixture.score.validate().expect_err("fehlender Kopf").code(),
        ValidationCode::MissingReference
    );
}

#[test]
fn views_validate_sources_and_master_role() {
    let mut ctx = TestContext::new();

    let fixture = Fixture::new_44(&mut ctx, 1);
    let view_id = ctx.id();
    let view = ScoreView::new(view_id, "Leer", ViewKind::Master, PitchDisplay::Sounding);
    let mut document = Document::new(
        ctx.id(),
        Metadata::new("Testsatz", "Anonym", "Public Domain", "de"),
    );
    document.master_view = Some(view_id);
    document.views.push(view);
    document.scores.push(fixture.score);
    prepare_document(&mut ctx, &mut document);
    assert_eq!(
        document.validate().expect_err("Sicht ohne Quelle").code(),
        ValidationCode::InvalidView
    );

    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let master_id = ctx.id();
    let excerpt_id = ctx.id();
    let mut master = ScoreView::new(
        master_id,
        "Partitur",
        ViewKind::Master,
        PitchDisplay::Sounding,
    );
    let mut master_source = ViewSource::new(fixture.score.id());
    master_source.staves.push(ViewStaff {
        staff_id: fixture.staff_id,
        voices: VoiceMask::ALL,
    });
    master.sources.push(master_source);
    let mut excerpt = ScoreView::new(
        excerpt_id,
        "Auszug",
        ViewKind::Excerpt,
        PitchDisplay::Written,
    );
    let mut excerpt_source = ViewSource::new(fixture.score.id());
    excerpt_source.staves.push(ViewStaff {
        staff_id: fixture.staff_id,
        voices: VoiceMask::ALL,
    });
    excerpt.sources.push(excerpt_source);
    let mut document = Document::new(
        ctx.id(),
        Metadata::new("Testsatz", "Anonym", "Public Domain", "de"),
    );
    document.master_view = Some(excerpt_id);
    document.views.push(master);
    document.views.push(excerpt);
    document.scores.push(fixture.score);
    prepare_document(&mut ctx, &mut document);
    assert_eq!(
        document
            .validate()
            .expect_err("Masterverweis zeigt auf Auszug")
            .code(),
        ValidationCode::MasterViewInvalid
    );
}

#[test]
fn enharmonic_and_microtonal_heads_are_preserved() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (sharp_event, _) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        WrittenPitch::new(PitchStep::C, 4, Rational64::ONE),
    );
    let (flat_event, _) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::TWO),
        WrittenPitch::new(PitchStep::D, 4, rational(-1, 1)),
    );
    let sharp = first_head(fixture.event(sharp_event)).clone();
    let flat = first_head(fixture.event(flat_event)).clone();
    assert_ne!(sharp.written, flat.written);
    assert!(
        sharp
            .sounding
            .same_height(flat.sounding)
            .expect("Vergleich")
    );

    first_head_mut(fixture.event_mut(sharp_event)).sounding =
        SoundingPitch::new(rational(123, 2), 37);
    fixture.score.validate().expect("mikrotonaler Kopf");
    let stored = first_head(fixture.event(sharp_event));
    assert_eq!(stored.sounding.semitones(), rational(123, 2));
    assert_eq!(stored.sounding.fine_millicents(), 37);
}

fn build_seeded_score(seed: u64) -> Score {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let mut random = XorShift64(seed);
    for index in 0..8_i64 {
        let step = match random.next() % 7 {
            0 => PitchStep::C,
            1 => PitchStep::D,
            2 => PitchStep::E,
            3 => PitchStep::F,
            4 => PitchStep::G,
            5 => PitchStep::A,
            _ => PitchStep::B,
        };
        let alteration = match random.next() % 3 {
            0 => -1,
            1 => 0,
            _ => 1,
        };
        add_chord(
            &mut ctx,
            &mut fixture,
            0,
            NotePlacement {
                offset: rational(index, 8),
                voice: VoiceNumber::ONE,
                base_value: NoteValue::EIGHTH,
                dots: Dots::NONE,
            },
            WrittenPitch::new(step, 4, rational(alteration, 1)),
        );
    }
    fixture.score.validate().expect("deterministischer Satz");
    fixture.score
}

#[test]
fn identical_seeded_builds_are_identical() {
    const SEED: u64 = 0x5EED_1234_C0DE_5678;
    assert_eq!(build_seeded_score(SEED), build_seeded_score(SEED));
}

#[test]
fn documents_require_style_and_mixer_channels() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let mut document = document_from_fixture(&mut ctx, fixture);
    document.validate().expect("Ausgangsdokument ist gültig");

    document.style = None;
    assert_eq!(
        document
            .validate()
            .expect_err("Dokumentstil muss gesetzt sein")
            .code(),
        ValidationCode::InvalidStyle
    );

    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let mut document = document_from_fixture(&mut ctx, fixture);
    let channel_id = document.scores[0].instruments[0]
        .sound_channel
        .expect("Klangkanal");
    document
        .mixer
        .tracks
        .retain(|track| track.id() != channel_id);
    assert_eq!(
        document
            .validate()
            .expect_err("Klangkanal muss im Mixer vorhanden sein")
            .code(),
        ValidationCode::MissingReference
    );

    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let mut document = document_from_fixture(&mut ctx, fixture);
    document.scores[0].instruments[0].sound_channel = None;
    assert_eq!(
        document
            .validate()
            .expect_err("Instrument braucht einen Klangkanal")
            .code(),
        ValidationCode::InvalidInstrument
    );
}

#[test]
fn style_bases_settings_and_references_are_validated() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let mut document = document_from_fixture(&mut ctx, fixture);
    let base_id = document.style.expect("Dokumentstil");
    let child_id = ctx.id();
    let mut child = Style::new(child_id, "Auszug");
    child.base = Some(base_id);
    child.settings.push(StyleSetting::new(
        "text",
        StyleValue::Text("eigener Wert".into()),
    ));
    document.styles.push(child);
    document.views[0].style_base = Some(child_id);
    document.validate().expect("Stilbasis ist gültig");

    let duplicate_id = ctx.id();
    let mut duplicate = Style::new(duplicate_id, "Doppelt");
    duplicate
        .settings
        .push(StyleSetting::new("same", StyleValue::Boolean(true)));
    duplicate
        .settings
        .push(StyleSetting::new("same", StyleValue::Boolean(false)));
    document.styles.push(duplicate);
    assert_eq!(
        document
            .validate()
            .expect_err("doppelte Stilfelder sind ungültig")
            .code(),
        ValidationCode::InvalidStyle
    );
    document.styles.pop();

    let first_id = ctx.id();
    let second_id = ctx.id();
    let mut first = Style::new(first_id, "Zyklus A");
    first.base = Some(second_id);
    let mut second = Style::new(second_id, "Zyklus B");
    second.base = Some(first_id);
    document.styles.push(first);
    document.styles.push(second);
    assert_eq!(
        document
            .validate()
            .expect_err("Stilbasis darf keinen Zyklus bilden")
            .code(),
        ValidationCode::InvalidStyle
    );
    document.styles.pop();
    document.styles.pop();

    let missing_base_id = ctx.id();
    let mut missing_base = Style::new(missing_base_id, "Ohne Basis");
    missing_base.base = Some(ctx.id());
    document.styles.push(missing_base);
    assert_eq!(
        document.validate().expect_err("fehlende Stilbasis").code(),
        ValidationCode::MissingReference
    );
    document.styles.pop();

    let mark_id = ctx.id();
    let measure_id = document.scores[0].measures[0].id();
    let mut mark = Mark::new(
        mark_id,
        MarkKind::Dynamic,
        MarkAnchor::Position {
            time: TimeAnchor::measure_start(measure_id),
        },
        0,
    )
    .expect("gültiger Anker");
    mark.style_ref = Some(base_id);
    document.scores[0].marks.push(mark);
    document
        .validate()
        .expect("gültige Stilreferenz am Zeichen");

    document.scores[0].marks[0].style_ref = Some(ctx.id());
    assert_eq!(
        document
            .validate()
            .expect_err("fehlende Stilreferenz am Zeichen")
            .code(),
        ValidationCode::MissingReference
    );
    document.scores[0].marks[0].style_ref = None;
    document.scores[0].marks[0].style_overrides = vec![
        StyleSetting::new("same", StyleValue::Boolean(true)),
        StyleSetting::new("same", StyleValue::Boolean(false)),
    ];
    assert_eq!(
        document
            .validate()
            .expect_err("doppelte lokale Stilfelder")
            .code(),
        ValidationCode::InvalidStyle
    );
    document.scores[0].marks.pop();

    document.views[0].style_base = Some(ctx.id());
    assert_eq!(
        document
            .validate()
            .expect_err("fehlende Stilbasis der Sicht")
            .code(),
        ValidationCode::MissingReference
    );
    document.views[0].style_base = None;
    document.views[0].style_overrides = vec![
        StyleSetting::new("same", StyleValue::Boolean(true)),
        StyleSetting::new("same", StyleValue::Boolean(false)),
    ];
    assert_eq!(
        document
            .validate()
            .expect_err("doppelte Stilfelder der Sicht")
            .code(),
        ValidationCode::InvalidStyle
    );
}

#[test]
fn resource_fields_and_references_are_validated() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let mut document = document_from_fixture(&mut ctx, fixture);
    let first_id = ctx.id();
    let second_id = ctx.id();
    let first = Resource::new(
        first_id,
        "sha256:erste",
        ResourceKind::Image,
        ResourceOrigin::Embedded,
        10,
        EmbeddingRight::Allowed,
    );
    let mut second = Resource::new(
        second_id,
        "sha256:zweite",
        ResourceKind::Other("bank".to_owned()),
        ResourceOrigin::BuiltIn,
        20,
        EmbeddingRight::Unknown,
    );
    second.replacement = Some(first_id);
    second.preview = Some(first_id);
    document.resources.push(first);
    document.resources.push(second);
    document.validate().expect("gültiges Ressourcenverzeichnis");

    document.resources[0].checksum = " ".to_owned();
    assert_eq!(
        document.validate().expect_err("leere Prüfsumme").code(),
        ValidationCode::InvalidResource
    );
    document.resources[0].checksum = "sha256:erste".to_owned();

    document.resources[0].kind = ResourceKind::Other(String::new());
    assert_eq!(
        document
            .validate()
            .expect_err("leerer Ressourcentyp")
            .code(),
        ValidationCode::InvalidResource
    );
    document.resources[0].kind = ResourceKind::Image;

    document.resources[0].origin = ResourceOrigin::External {
        path: String::new(),
    };
    assert_eq!(
        document
            .validate()
            .expect_err("leerer externer Pfad")
            .code(),
        ValidationCode::InvalidResource
    );
    document.resources[0].origin = ResourceOrigin::Embedded;

    document.resources[1].preview = Some(second_id);
    assert_eq!(
        document
            .validate()
            .expect_err("Ressource darf sich nicht selbst ersetzen")
            .code(),
        ValidationCode::InvalidResource
    );
    document.resources[1].preview = Some(first_id);

    document.resources[1].replacement = Some(ctx.id());
    assert_eq!(
        document
            .validate()
            .expect_err("fehlender Ressourcenersatz")
            .code(),
        ValidationCode::MissingReference
    );
    document.resources[1].replacement = Some(first_id);

    document.resources[0].replacement = Some(first_id);
    assert_eq!(
        document
            .validate()
            .expect_err("Selbstersatz ist ungültig")
            .code(),
        ValidationCode::InvalidResource
    );
}

#[test]
fn mixer_channels_targets_and_ranges_are_validated() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let mut document = document_from_fixture(&mut ctx, fixture);
    let instrument_id = document.scores[0].instruments[0].id();
    let channel_id = document.scores[0].instruments[0]
        .sound_channel
        .expect("Klangkanal");
    let channel_index = document
        .mixer
        .tracks
        .iter()
        .position(|track| track.id() == channel_id)
        .expect("Mixerstreifen");
    document.validate().expect("gültiger Mixer");

    document.mixer.tracks[channel_index].volume_decibels = rational(13, 1);
    assert_eq!(
        document
            .validate()
            .expect_err("Faderwert außerhalb des Bereichs")
            .code(),
        ValidationCode::InvalidMixer
    );
    document.mixer.tracks[channel_index].volume_decibels = Rational64::ZERO;

    let unknown_track = ctx.id();
    document.mixer.tracks.push(MixerTrack::new(
        unknown_track,
        "Unbekannt",
        MixerTarget::Instrument {
            instrument_id: ctx.id(),
        },
    ));
    assert_eq!(
        document
            .validate()
            .expect_err("Mixerziel muss existieren")
            .code(),
        ValidationCode::MissingReference
    );
    document.mixer.tracks.pop();

    let aux_track = ctx.id();
    document.mixer.tracks.push(MixerTrack::new(
        aux_track,
        "Aux 3",
        MixerTarget::Aux { index: 3 },
    ));
    assert_eq!(
        document
            .validate()
            .expect_err("nur Aux 1 und 2 sind definiert")
            .code(),
        ValidationCode::InvalidMixer
    );
    document.mixer.tracks.pop();

    let duplicate_track = ctx.id();
    document.mixer.tracks.push(MixerTrack::new(
        duplicate_track,
        "Doppelt",
        MixerTarget::Instrument { instrument_id },
    ));
    assert_eq!(
        document
            .validate()
            .expect_err("Ziel darf nur einmal vorkommen")
            .code(),
        ValidationCode::InvalidMixer
    );
    document.mixer.tracks.pop();

    let chords_track = ctx.id();
    document.mixer.tracks.push(MixerTrack::new(
        chords_track,
        "Akkorde",
        MixerTarget::ChordSymbols,
    ));
    document.scores[0].instruments[0].sound_channel = Some(chords_track);
    assert_eq!(
        document
            .validate()
            .expect_err("Klangkanal muss das Instrument bedienen")
            .code(),
        ValidationCode::InvalidMixer
    );
    document.scores[0].instruments[0].sound_channel = Some(channel_id);
    document.mixer.tracks.pop();

    document.scores[0].instruments[0].sound_channel = None;
    assert_eq!(
        document
            .validate()
            .expect_err("Instrument ohne Klangkanal")
            .code(),
        ValidationCode::InvalidInstrument
    );
    document.scores[0].instruments[0].sound_channel = Some(channel_id);

    let removed = document.mixer.tracks.remove(channel_index);
    assert_eq!(
        document
            .validate()
            .expect_err("Klangkanal ohne Mixerstreifen")
            .code(),
        ValidationCode::MissingReference
    );
    document.mixer.tracks.insert(channel_index, removed);
}

#[test]
fn playing_ranges_are_required_and_validated() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    fixture.score.instruments[0].playing_range = None;
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Instrument braucht einen Spielbereich")
            .code(),
        ValidationCode::InvalidInstrument
    );

    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    fixture.score.instruments[0].playing_range = Some(PlayingRange::new(
        SoundingRange::new(
            SoundingPitch::new(rational(84, 1), 0),
            SoundingPitch::new(rational(36, 1), 0),
        ),
        test_playing_range().extended,
    ));
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("untere Grenze darf nicht über der oberen liegen")
            .code(),
        ValidationCode::InvalidInstrument
    );

    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let mut range = test_playing_range();
    range.extended = SoundingRange::new(
        SoundingPitch::new(rational(48, 1), 0),
        SoundingPitch::new(rational(96, 1), 0),
    );
    fixture.score.instruments[0].playing_range = Some(range);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("erweiterter Bereich muss den einfachen umfassen")
            .code(),
        ValidationCode::InvalidInstrument
    );
}

#[test]
fn instrument_change_lanes_are_validated() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 2);
    let first_measure = fixture.measure_ids[0];
    let second_measure = fixture.measure_ids[1];
    let change_id = ctx.id();
    let mut change =
        InstrumentChange::new(change_id, TimeAnchor::measure_start(first_measure), "oboe");
    change.end = Some(TimeAnchor::measure_offset(first_measure, rational(1, 2)));
    change.playing_range = Some(test_playing_range());
    fixture.score.instruments[0].change_lane.push(change);
    fixture.score.validate().expect("gültige Wechselspur");

    let mut order_ctx = TestContext::new();
    let mut out_of_order = Fixture::new_44(&mut order_ctx, 2);
    let order_measure = out_of_order.measure_ids[0];
    out_of_order.score.instruments[0].change_lane = vec![
        InstrumentChange::new(
            order_ctx.id(),
            TimeAnchor::measure_offset(order_measure, rational(1, 2)),
            "oboe",
        ),
        InstrumentChange::new(
            order_ctx.id(),
            TimeAnchor::measure_start(order_measure),
            "flute",
        ),
    ];
    assert_eq!(
        out_of_order
            .score
            .validate()
            .expect_err("Wechselspur muss zeitlich aufsteigen")
            .code(),
        ValidationCode::InvalidInstrumentChange
    );

    fixture.score.instruments[0].change_lane[0].end =
        Some(TimeAnchor::measure_start(first_measure));
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Wechselende muss nach dem Beginn liegen")
            .code(),
        ValidationCode::InvalidInstrumentChange
    );
    fixture.score.instruments[0].change_lane[0].end =
        Some(TimeAnchor::measure_start(second_measure));

    fixture.score.instruments[0].change_lane[0].profile_id = String::new();
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Wechsel braucht ein Zielprofil")
            .code(),
        ValidationCode::InvalidInstrumentChange
    );
    fixture.score.instruments[0].change_lane[0].profile_id = "oboe".to_owned();

    fixture.score.instruments[0].change_lane[0].playing_range = Some(PlayingRange::new(
        SoundingRange::new(
            SoundingPitch::new(rational(84, 1), 0),
            SoundingPitch::new(rational(36, 1), 0),
        ),
        test_playing_range().extended,
    ));
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("ungültiger Spielbereich im Wechsel")
            .code(),
        ValidationCode::InvalidInstrumentChange
    );
}

#[test]
fn staff_clef_and_key_tracks_are_validated() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let measure_id = fixture.measure_ids[0];
    let clef_change_id = ctx.id();
    let key_change_id = ctx.id();
    fixture.score.instruments[0].staves[0]
        .clef_track
        .push(ClefChange::new(
            clef_change_id,
            TimeAnchor::measure_start(measure_id),
            Clef::G {
                line: 2,
                octave_shift: 0,
            },
        ));
    fixture.score.instruments[0].staves[0]
        .key_track
        .push(KeyChange::new(
            key_change_id,
            TimeAnchor::measure_offset(measure_id, rational(1, 2)),
            KeySignature::Key {
                tonic: PitchStep::C,
                tonic_alteration: Rational64::ZERO,
                mode: KeyMode::Major,
            },
        ));
    fixture
        .score
        .validate()
        .expect("gültige Schlüssel- und Tonartspur");

    fixture.score.instruments[0].staves[0].clef_track[0].clef = Clef::G {
        line: 3,
        octave_shift: 0,
    };
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("G-Schlüssel liegt auf Linie 1 oder 2")
            .code(),
        ValidationCode::InvalidClef
    );
    fixture.score.instruments[0].staves[0].clef_track[0].clef = Clef::G {
        line: 2,
        octave_shift: 0,
    };

    let accidental = KeyAccidental {
        step: PitchStep::C,
        alteration: Rational64::ZERO,
        symbol: None,
        order: 0,
        octave: None,
    };
    fixture.score.instruments[0].staves[0].key_track[0].signature = KeySignature::Custom {
        alterations: vec![accidental, accidental],
    };
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("doppelte Tonartalteration")
            .code(),
        ValidationCode::InvalidKeySignature
    );
    fixture.score.instruments[0].staves[0].key_track[0].signature = KeySignature::Key {
        tonic: PitchStep::C,
        tonic_alteration: Rational64::ZERO,
        mode: KeyMode::Major,
    };

    fixture.score.instruments[0].staves[0]
        .clef_track
        .push(ClefChange::new(
            ctx.id(),
            TimeAnchor::measure_start(measure_id),
            Clef::F {
                line: 4,
                octave_shift: 0,
            },
        ));
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Schlüsselspur muss streng aufsteigen")
            .code(),
        ValidationCode::InvalidTrack
    );
}

#[test]
fn global_time_tracks_are_validated() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let measure_id = fixture.measure_ids[0];
    let early = add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Tempo,
        MarkAnchor::Position {
            time: TimeAnchor::measure_start(measure_id),
        },
    );
    let late = add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::Tempo,
        MarkAnchor::Position {
            time: TimeAnchor::measure_offset(measure_id, rational(1, 2)),
        },
    );
    let rehearsal = add_mark(
        &mut ctx,
        &mut fixture,
        MarkKind::RehearsalMark,
        MarkAnchor::Position {
            time: TimeAnchor::measure_offset(measure_id, rational(1, 4)),
        },
    );
    let mut track = TimeTrack::new(ctx.id(), "Tempo", TimeTrackKind::Tempo);
    track.markers = vec![early, late];
    fixture.score.time_tracks.push(track);
    fixture.score.validate().expect("gültige globale Zeitspur");

    fixture.score.time_tracks[0].markers = vec![rehearsal];
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Tempospur darf nur Tempozeichen führen")
            .code(),
        ValidationCode::InvalidTimeTrack
    );

    fixture.score.time_tracks[0].markers = vec![late, early];
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Marken der Zeitspur müssen aufsteigen")
            .code(),
        ValidationCode::InvalidTimeTrack
    );

    fixture.score.time_tracks[0].markers = vec![ctx.id()];
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("fehlende Marke in der Zeitspur")
            .code(),
        ValidationCode::MissingReference
    );

    fixture.score.time_tracks[0].markers = vec![early, late];
    fixture.score.time_tracks[0].name = " ".to_owned();
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Zeitspur braucht einen Namen")
            .code(),
        ValidationCode::InvalidTimeTrack
    );
}

#[test]
fn form_links_validate_repeats_voltas_and_jumps() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let measure_id = fixture.measure_ids[0];
    let repeat_id = ctx.id();
    let mut repeat = FormLink::new(
        repeat_id,
        FormLinkKind::Repeat,
        TimeAnchor::measure_start(measure_id),
    );
    repeat.end = Some(TimeAnchor::measure_offset(measure_id, rational(1, 2)));
    repeat.repeat_count = Some(3);

    let volta_id = ctx.id();
    let mut volta = FormLink::new(
        volta_id,
        FormLinkKind::Volta,
        TimeAnchor::measure_start(measure_id),
    );
    volta.end = Some(TimeAnchor::measure_offset(measure_id, rational(1, 2)));
    volta.target = Some(repeat_id);
    volta.volta_numbers = vec![1, 2];

    let segno_id = ctx.id();
    let segno = FormLink::new(
        segno_id,
        FormLinkKind::Segno,
        TimeAnchor::measure_start(measure_id),
    );
    let coda_id = ctx.id();
    let coda = FormLink::new(
        coda_id,
        FormLinkKind::Coda,
        TimeAnchor::measure_offset(measure_id, rational(1, 4)),
    );

    let dal_segno_id = ctx.id();
    let mut dal_segno = FormLink::new(
        dal_segno_id,
        FormLinkKind::DalSegno,
        TimeAnchor::measure_offset(measure_id, rational(1, 8)),
    );
    dal_segno.target = Some(segno_id);

    let to_coda_id = ctx.id();
    let mut to_coda = FormLink::new(
        to_coda_id,
        FormLinkKind::ToCoda,
        TimeAnchor::measure_offset(measure_id, rational(3, 4)),
    );
    to_coda.target = Some(coda_id);

    fixture
        .score
        .form_links
        .extend([repeat, volta, segno, coda, dal_segno, to_coda]);
    fixture.score.validate().expect("gültige Formverbindungen");

    fixture.score.form_links[0].end = None;
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Wiederholung braucht ein Ende")
            .code(),
        ValidationCode::InvalidFormLink
    );
    fixture.score.form_links[0].end = Some(TimeAnchor::measure_offset(measure_id, rational(1, 2)));

    fixture.score.form_links[4].target = Some(coda_id);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Dal Segno muss auf ein Segno zeigen")
            .code(),
        ValidationCode::InvalidFormLink
    );
    fixture.score.form_links[4].target = Some(segno_id);

    fixture.score.form_links[4].target = Some(ctx.id());
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("fehlendes Formziel")
            .code(),
        ValidationCode::MissingReference
    );
    fixture.score.form_links[4].target = Some(segno_id);

    fixture.score.form_links[0].repeat_count = Some(1);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Durchlaufzahl muss zwischen 2 und 99 liegen")
            .code(),
        ValidationCode::InvalidFormLink
    );
}

#[test]
fn view_layout_overrides_are_validated() {
    let mut ctx = TestContext::new();
    let fixture = Fixture::new_44(&mut ctx, 1);
    let mut document = document_from_fixture(&mut ctx, fixture);
    let measure_id = document.scores[0].measures[0].id();
    document.views[0].paper = Paper::new("Letter", rational(216, 1), rational(279, 1));
    document.views[0].local_breaks.push(ViewBreak::new(
        ctx.id(),
        TimeAnchor::measure_start(measure_id),
        ViewBreakKind::Line,
    ));
    document.views[0]
        .position_overrides
        .push(ViewPositionOverride::new(
            measure_id,
            rational(1, 10),
            rational(0, 1),
        ));
    document.validate().expect("gültige Sichtangaben");

    let paper = document.views[0].paper.clone();
    document.views[0].paper.name.clear();
    assert_eq!(
        document
            .validate()
            .expect_err("Papier braucht einen Namen")
            .code(),
        ValidationCode::InvalidView
    );
    document.views[0].paper = paper;

    document.views[0].paper.width_mm = Rational64::ZERO;
    assert_eq!(
        document
            .validate()
            .expect_err("Papierbreite muss positiv sein")
            .code(),
        ValidationCode::InvalidView
    );
    document.views[0].paper.width_mm = rational(216, 1);

    document.views[0].local_breaks.push(ViewBreak::new(
        ctx.id(),
        TimeAnchor::measure_start(measure_id),
        ViewBreakKind::Page,
    ));
    assert_eq!(
        document
            .validate()
            .expect_err("Umbruchanker darf nur einmal vorkommen")
            .code(),
        ValidationCode::InvalidView
    );
    document.views[0].local_breaks.pop();

    let breaks = document.views[0].local_breaks.clone();
    document.views[0].local_breaks = vec![ViewBreak::new(
        ctx.id(),
        TimeAnchor::measure_start(ctx.id()),
        ViewBreakKind::Line,
    )];
    assert_eq!(
        document
            .validate()
            .expect_err("Umbruch muss zu einer Quelle gehören")
            .code(),
        ValidationCode::InvalidView
    );
    document.views[0].local_breaks = breaks;

    let positions = document.views[0].position_overrides.clone();
    document.views[0].position_overrides = vec![ViewPositionOverride::new(
        ctx.id(),
        Rational64::ZERO,
        Rational64::ZERO,
    )];
    assert_eq!(
        document
            .validate()
            .expect_err("Positionsabweichung muss ein Objekt treffen")
            .code(),
        ValidationCode::InvalidView
    );
    document.views[0].position_overrides = positions;
}

#[test]
fn mixer_can_target_an_instrument_change() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 2);
    let measure_id = fixture.measure_ids[0];
    let instrument_id = fixture.score.instruments[0].id();
    let change_id = ctx.id();
    fixture.score.instruments[0]
        .change_lane
        .push(InstrumentChange::new(
            change_id,
            TimeAnchor::measure_start(measure_id),
            "oboe",
        ));
    let mut document = document_from_fixture(&mut ctx, fixture);
    let track_id = ctx.id();
    document.mixer.tracks.push(MixerTrack::new(
        track_id,
        "Oboe",
        MixerTarget::InstrumentChange {
            instrument_id,
            change_id,
        },
    ));
    document
        .validate()
        .expect("Mixerstreifen darf einen Wechsel bedienen");

    document.mixer.tracks.last_mut().expect("Streifen").target = MixerTarget::InstrumentChange {
        instrument_id,
        change_id: ctx.id(),
    };
    assert_eq!(
        document
            .validate()
            .expect_err("Wechselziel muss existieren")
            .code(),
        ValidationCode::MissingReference
    );
}

#[test]
fn execution_values_cover_w06_ranges() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 1);
    let (event_id, _) = add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(Rational64::ZERO, VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    {
        let execution = &mut fixture.event_mut(event_id).execution;
        execution.absolute_velocity = Some(127);
        execution.velocity_offset = Some(-127);
        execution.time_offset_milliseconds = Some(rational(-500, 1));
        execution.sounding_duration_percent = Some(rational(1, 1));
        execution.fine_tuning_cents = Some(rational(-1200, 1));
    }
    fixture
        .score
        .validate()
        .expect("Grenzwerte der Ausführung sind zulässig");

    fixture.event_mut(event_id).execution.velocity_offset = Some(128);
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Anschlagsversatz über 127")
            .code(),
        ValidationCode::InvalidEventContent
    );
    fixture.event_mut(event_id).execution.velocity_offset = Some(-127);

    fixture
        .event_mut(event_id)
        .execution
        .time_offset_milliseconds = Some(rational(501, 1));
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Zeitversatz über 500 ms")
            .code(),
        ValidationCode::InvalidEventContent
    );
    fixture
        .event_mut(event_id)
        .execution
        .time_offset_milliseconds = Some(rational(500, 1));

    fixture
        .event_mut(event_id)
        .execution
        .sounding_duration_percent = Some(rational(0, 1));
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("klingende Dauer unter 1 %")
            .code(),
        ValidationCode::InvalidEventContent
    );
    fixture
        .event_mut(event_id)
        .execution
        .sounding_duration_percent = Some(rational(400, 1));

    fixture.event_mut(event_id).execution.fine_tuning_cents = Some(rational(1201, 1));
    assert_eq!(
        fixture
            .score
            .validate()
            .expect_err("Feinabstimmung über 1200 Cent")
            .code(),
        ValidationCode::InvalidEventContent
    );
    fixture.event_mut(event_id).execution.fine_tuning_cents = Some(rational(1200, 1));
    fixture
        .score
        .validate()
        .expect("obere Grenzen der Ausführung sind zulässig");
}

#[test]
fn dense_tuplets_allow_adjacent_siblings_and_detect_missing_membership() {
    let mut ctx = TestContext::new();
    let mut fixture = Fixture::new_44(&mut ctx, 2048);
    let count = 2048;
    for i in (0..count).rev() {
        let span = tuplet(&mut ctx, &fixture, i, rational(1, 4), rational(1, 2));
        fixture.score.tuplets.push(span);
    }
    fixture.score.validate().expect("adjacent intervals");
    add_chord(
        &mut ctx,
        &mut fixture,
        0,
        quarter(rational(1, 8), VoiceNumber::ONE),
        written_c(PitchStep::C, 4),
    );
    assert_eq!(
        fixture.score.validate().unwrap_err().code(),
        ValidationCode::InvalidTupletCoverage
    );
}
