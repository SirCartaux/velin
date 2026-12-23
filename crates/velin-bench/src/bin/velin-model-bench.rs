//! Entwicklungsbenchmark für das musikalische Datenmodell.
//!
//! Das Werkzeug baut den Notenereignis-Kern der P03-Profile S, M oder L als
//! `velin-model`-Satz auf und prüft ihn. Es enthält bewusst keine Layout-,
//! Wiedergabe-, Mixer- oder Dateifunktionen. Die Marken (Gabeln, Bindebögen,
//! Probenzeichen) und Auszüge der vollständigen P03-Fixture sind nicht Teil
//! dieses Modellbenchmarks; gemessen werden Ereignis-, Kopf- und Taktstruktur.
//!
//! Aufruf: `velin-model-bench <S|M|L>`. Die Prozessspitze kann außerhalb des
//! Programms mit `/usr/bin/time -l` gemessen werden.

#![forbid(unsafe_code)]

use std::env;
use std::hint::black_box;
use std::mem::size_of;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use velin_model::{
    Barline, Dots, Event, EventKind, EventSpec, Instrument, Measure, NoteHead, NoteValue, ObjectId,
    PitchStep, PlayingRange, Score, SoundingPitch, SoundingRange, Staff, StaffFamily, StaffMeasure,
    StaffType, TimeSignature, Transposition, VoiceNumber, WrittenPitch,
};
use velin_testkit::{P03_MELODY, P03Profile};
use velin_time::Rational64;

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let profile = match arguments.as_slice() {
        [argument] if argument.eq_ignore_ascii_case("S") => P03Profile::S,
        [argument] if argument.eq_ignore_ascii_case("M") => P03Profile::M,
        [argument] if argument.eq_ignore_ascii_case("L") => P03Profile::L,
        _ => {
            eprintln!("Aufruf: velin-model-bench <S|M|L>");
            return ExitCode::from(2);
        }
    };

    let mut ids = BenchIds::default();
    let build_started = Instant::now();
    let score = black_box(build_score(profile, &mut ids));
    let build_time = build_started.elapsed();
    let (event_count, event_capacity, head_count) = counts(&score);

    let validate_started = Instant::now();
    let validation = black_box(score.validate());
    let validate_time = validate_started.elapsed();

    if let Err(error) = validation {
        eprintln!("Modellvalidierung fehlgeschlagen: {error}");
        return ExitCode::from(1);
    }
    let expected = profile.note_event_count();
    if u64::try_from(event_count) != Ok(expected) {
        eprintln!("unerwartete Ereigniszahl: {event_count}, erwartet {expected}");
        return ExitCode::from(1);
    }

    println!(
        "profile\tinstruments\tmeasures\tnote_events\tevent_slots\theads\t\
         size_of_event\tsize_of_head\tbuild_ms\tvalidate_ms\tstatus"
    );
    println!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\tok",
        profile.label(),
        score.instruments.len(),
        score.measures.len(),
        event_count,
        event_capacity,
        head_count,
        size_of::<Event>(),
        size_of::<NoteHead>(),
        milliseconds(build_time),
        milliseconds(validate_time)
    );
    ExitCode::SUCCESS
}

struct BenchIds {
    next_id: u64,
    next_order: u64,
}

impl Default for BenchIds {
    fn default() -> Self {
        Self {
            next_id: 1,
            next_order: 1,
        }
    }
}

impl BenchIds {
    fn next_id(&mut self) -> ObjectId {
        let value = self.next_id;
        self.next_id += 1;
        let mut bytes = [0_u8; 16];
        bytes[..8].copy_from_slice(&value.to_le_bytes());
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = 0x80;
        ObjectId::from_v4_bytes(bytes).expect("Benchmark-ID ist eine gültige UUIDv4")
    }

    fn next_order(&mut self) -> u64 {
        let value = self.next_order;
        self.next_order += 1;
        value
    }
}

fn build_score(profile: P03Profile, ids: &mut BenchIds) -> Score {
    let spec = profile.spec();
    let score_id = ids.next_id();
    let signature = TimeSignature::simple(4, 4).expect("4/4");
    let mut measures = Vec::new();
    for _ in 0..spec.measure_count {
        let id = ids.next_id();
        measures.push(
            Measure::from_signature(id, signature.clone(), Barline::Single, Barline::Single)
                .expect("gültiger Takt"),
        );
    }

    let mut score = Score::new(score_id, format!("P03 {}", profile.label()));
    for staff_index in 0..spec.staff_count {
        let instrument_id = ids.next_id();
        let staff_id = ids.next_id();
        let mut staff = Staff::new(
            staff_id,
            instrument_id,
            StaffType::new(StaffFamily::Standard, 5).expect("fünf Linien"),
        );
        for (measure_index, measure) in measures.iter().enumerate() {
            let mut staff_measure = StaffMeasure::empty(measure.id());
            for (index, (_, midi)) in P03_MELODY.iter().enumerate() {
                let offset = Rational64::new(i64::try_from(index).expect("maximal acht"), 8)
                    .expect("Achteloffset");
                let event = make_event(
                    ids,
                    staff_id,
                    measure.id(),
                    offset,
                    VoiceNumber::ONE,
                    NoteValue::EIGHTH,
                    *midi,
                );
                staff_measure.voices.voices[0].push(event);
            }
            if (measure_index + 1) % 4 == 0 {
                for index in 0..4_i64 {
                    let event = make_event(
                        ids,
                        staff_id,
                        measure.id(),
                        Rational64::new(index, 4).expect("Vierteloffset"),
                        VoiceNumber::TWO,
                        NoteValue::QUARTER,
                        48,
                    );
                    staff_measure.voices.voices[1].push(event);
                }
            }
            staff.measures.push(staff_measure);
        }
        let mut instrument = Instrument::new(
            instrument_id,
            format!("flute-{staff_index}"),
            "Flöte",
            "Fl.",
            Transposition::IDENTITY,
        );
        instrument.playing_range = Some(benchmark_playing_range());
        instrument.staves.push(staff);
        score.instruments.push(instrument);
    }
    score.measures = measures;
    score
}

fn benchmark_playing_range() -> PlayingRange {
    PlayingRange::new(
        SoundingRange::new(
            SoundingPitch::new(Rational64::new(36, 1).expect("C2"), 0),
            SoundingPitch::new(Rational64::new(84, 1).expect("C6"), 0),
        ),
        SoundingRange::new(
            SoundingPitch::new(Rational64::new(24, 1).expect("C1"), 0),
            SoundingPitch::new(Rational64::new(96, 1).expect("C7"), 0),
        ),
    )
}

fn make_event(
    ids: &mut BenchIds,
    staff_id: ObjectId,
    measure_id: ObjectId,
    offset: Rational64,
    voice: VoiceNumber,
    base_value: NoteValue,
    midi: u8,
) -> Event {
    let event_id = ids.next_id();
    let head_id = ids.next_id();
    let head = NoteHead::new(
        head_id,
        event_id,
        written_from_midi(midi),
        SoundingPitch::new(Rational64::new(i64::from(midi), 1).expect("MIDI-Höhe"), 0),
        ids.next_order(),
    );
    Event::new(EventSpec {
        id: event_id,
        staff_id,
        measure_id,
        offset,
        voice,
        base_value,
        dots: Dots::NONE,
        kind: EventKind::Chord { heads: vec![head] },
        creation_order: ids.next_order(),
    })
    .expect("gültiges Benchmark-Ereignis")
}

fn written_from_midi(midi: u8) -> WrittenPitch {
    let octave = i8::try_from(midi / 12).expect("MIDI-Oktave") - 1;
    let step = match midi % 12 {
        0 => PitchStep::C,
        2 => PitchStep::D,
        4 => PitchStep::E,
        5 => PitchStep::F,
        7 => PitchStep::G,
        9 => PitchStep::A,
        11 => PitchStep::B,
        _ => panic!("P03 enthält nur natürliche Tonstufen"),
    };
    WrittenPitch::new(step, octave, Rational64::ZERO)
}

fn counts(score: &Score) -> (usize, usize, usize) {
    let mut events = 0_usize;
    let mut capacity = 0_usize;
    let mut heads = 0_usize;
    for instrument in &score.instruments {
        for staff in &instrument.staves {
            for staff_measure in &staff.measures {
                for voice in &staff_measure.voices.voices {
                    events += voice.len();
                    capacity += voice.capacity();
                    for event in voice {
                        if let EventKind::Chord { heads: chord_heads } = &event.kind {
                            heads += chord_heads.len();
                        }
                    }
                }
            }
        }
    }
    (events, capacity, heads)
}

fn milliseconds(duration: Duration) -> String {
    format!("{:.3}", duration.as_secs_f64() * 1_000.0)
}
