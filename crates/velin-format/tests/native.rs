use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;
use velin_document::Revision;
use velin_format::{
    FormatError, Journal, create_velin, file_sha256, read_folder, read_velin, recover_journal,
    save_velin, write_folder, write_velin,
};
use velin_model::*;
use velin_time::Rational64;

static NEXT_TEMPORARY: AtomicU64 = AtomicU64::new(0);

struct TemporaryDirectory {
    path: PathBuf,
}

impl TemporaryDirectory {
    fn new() -> Self {
        loop {
            let counter = NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "velin-format-test-{}-{counter}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self { path },
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("temporäres Verzeichnis: {error}"),
            }
        }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TemporaryDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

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
        ObjectId::from_v4_bytes(bytes).expect("gültige UUIDv4")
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

fn playing_range() -> PlayingRange {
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

fn note_event(
    ctx: &mut TestContext,
    staff_id: ObjectId,
    measure_id: ObjectId,
    offset: Rational64,
) -> Event {
    let event_id = ctx.id();
    let written = WrittenPitch::new(PitchStep::C, 4, Rational64::ZERO);
    let head = NoteHead::from_written(
        ctx.id(),
        event_id,
        written,
        Transposition::IDENTITY,
        250,
        ctx.order(),
    )
    .expect("gültiger Kopf");
    let mut event = Event::new(EventSpec {
        id: event_id,
        staff_id,
        measure_id,
        offset,
        voice: VoiceNumber::ONE,
        base_value: NoteValue::QUARTER,
        dots: Dots::NONE,
        kind: EventKind::Chord { heads: vec![head] },
        creation_order: ctx.order(),
    })
    .expect("gültiges Ereignis");
    event.execution.time_offset_milliseconds = Some(rational(1, 10));
    event.execution.sounding_duration_percent = Some(rational(125, 1));
    event.execution.fine_tuning_cents = Some(rational(-10, 1));
    event
}

struct Fixture {
    document: Document,
    score_id: ObjectId,
    measure_ids: Vec<ObjectId>,
}

fn fixture() -> Fixture {
    let mut ctx = TestContext::new();
    let signature = TimeSignature::simple(4, 4).expect("4/4");
    let measures = (0..33)
        .map(|_| {
            Measure::from_signature(
                ctx.id(),
                signature.clone(),
                Barline::Single,
                Barline::Single,
            )
            .expect("Takt")
        })
        .collect::<Vec<_>>();
    let measure_ids = measures.iter().map(Measure::id).collect::<Vec<_>>();
    let score_id = ctx.id();
    let instrument_id = ctx.id();
    let staff_id = ctx.id();
    let style_id = ctx.id();
    let child_style_id = ctx.id();
    let channel_id = ctx.id();
    let master_id = ctx.id();
    let excerpt_id = ctx.id();
    let document_id = ctx.id();
    let resource_id = ctx.id();

    let mut score = Score::new(score_id, "Formatstattsatz");
    score.measures = measures;
    let staff_type = StaffType::new(StaffFamily::Standard, 5).expect("fünf Linien");
    let mut staff = Staff::new(staff_id, instrument_id, staff_type);
    staff.measures = measure_ids
        .iter()
        .map(|measure_id| StaffMeasure::empty(*measure_id))
        .collect();
    let first_event = note_event(&mut ctx, staff_id, measure_ids[0], Rational64::ZERO);
    staff.measures[0].voices.voices[0].push(first_event);
    let last_event = note_event(&mut ctx, staff_id, measure_ids[32], Rational64::ZERO);
    staff.measures[32].voices.voices[0].push(last_event);

    let mark_id = ctx.id();
    let mut mark = Mark::new(
        mark_id,
        MarkKind::Dynamic,
        MarkAnchor::Position {
            time: TimeAnchor::measure_start(measure_ids[0]),
        },
        ctx.order(),
    )
    .expect("Zeichen");
    mark.style_ref = Some(child_style_id);
    mark.style_overrides.push(StyleSetting::new(
        "text",
        StyleValue::Text("marcato".to_owned()),
    ));
    score.marks.push(mark);

    let mut instrument = Instrument::new(
        instrument_id,
        "flute",
        "Flöte",
        "Fl.",
        Transposition::IDENTITY,
    );
    instrument.playing_range = Some(playing_range());
    instrument.sound_channel = Some(channel_id);
    instrument.staves.push(staff);
    score.instruments.push(instrument);

    let mut root_style = Style::new(style_id, "Buch");
    root_style.settings.push(StyleSetting::new(
        "paper",
        StyleValue::Text("A4".to_owned()),
    ));
    let mut child_style = Style::new(child_style_id, "Auszug");
    child_style.base = Some(style_id);
    child_style.settings.push(StyleSetting::new(
        "size",
        StyleValue::Number(rational(1, 1)),
    ));

    let mut master = ScoreView::new(
        master_id,
        "Partitur",
        ViewKind::Master,
        PitchDisplay::Sounding,
    );
    let mut master_source = ViewSource::new(score_id);
    master_source.staves.push(ViewStaff {
        staff_id,
        voices: VoiceMask::ALL,
    });
    master.sources.push(master_source);

    let mut excerpt = ScoreView::new(
        excerpt_id,
        "Stimme 1",
        ViewKind::Excerpt,
        PitchDisplay::Written,
    );
    excerpt.style_base = Some(child_style_id);
    let mut excerpt_source = ViewSource::new(score_id);
    excerpt_source.staves.push(ViewStaff {
        staff_id,
        voices: VoiceMask::only(VoiceNumber::ONE),
    });
    excerpt.sources.push(excerpt_source);

    let resource = Resource::new(
        resource_id,
        "sha256:formattest",
        ResourceKind::Image,
        ResourceOrigin::Embedded,
        42,
        EmbeddingRight::Allowed,
    );

    let mut document = Document::new(
        document_id,
        Metadata::new("Formattest", "Anonym", "Public Domain", "de"),
    );
    document.styles.push(root_style);
    document.styles.push(child_style);
    document.style = Some(style_id);
    document.master_view = Some(master_id);
    document.views.push(master);
    document.views.push(excerpt);
    document.scores.push(score);
    document.mixer.tracks.push(MixerTrack::new(
        channel_id,
        "Flöte",
        MixerTarget::Instrument { instrument_id },
    ));
    document.resources.push(resource);
    document.validate().expect("gültiges Ausgangsdokument");

    Fixture {
        document,
        score_id,
        measure_ids,
    }
}

fn chunk_path(fixture: &Fixture, measure_id: ObjectId) -> String {
    format!("music/{}/{}.json", fixture.score_id, measure_id)
}

#[test]
fn folder_and_zip_round_trip_preserve_document() {
    let fixture = fixture();
    let temporary = TemporaryDirectory::new();
    let folder = temporary.path().join("package");
    let revision = Revision::new(42);

    write_folder(&fixture.document, revision, &folder).expect("Ordner schreiben");
    let loaded_folder = read_folder(&folder).expect("Ordner lesen");
    assert_eq!(loaded_folder.document, fixture.document);
    assert_eq!(loaded_folder.revision, revision);

    let first_chunk = folder.join(chunk_path(&fixture, fixture.measure_ids[0]));
    let second_chunk = folder.join(chunk_path(&fixture, fixture.measure_ids[32]));
    assert!(first_chunk.is_file());
    assert!(second_chunk.is_file());
    let first_json: Value =
        serde_json::from_slice(&fs::read(&first_chunk).expect("Block lesen")).expect("JSON");
    let second_json: Value =
        serde_json::from_slice(&fs::read(&second_chunk).expect("Block lesen")).expect("JSON");
    assert_eq!(first_json["chunk_index"], 0);
    assert_eq!(second_json["chunk_index"], 1);
    assert_eq!(first_json["marks"].as_array().expect("Marken").len(), 1);
    assert!(second_json["marks"].as_array().expect("Marken").is_empty());
    let score_json: Value =
        serde_json::from_slice(&fs::read(folder.join("score.json")).expect("score.json lesen"))
            .expect("JSON");
    assert!(
        score_json["scores"][0]["marks"]
            .as_array()
            .expect("Marken im Skelett")
            .is_empty()
    );

    let zip_path = temporary.path().join("test.velin");
    write_velin(&fixture.document, revision, &zip_path).expect("ZIP schreiben");
    let loaded_zip = read_velin(&zip_path).expect("ZIP lesen");
    assert_eq!(loaded_zip.document, fixture.document);
    assert_eq!(loaded_zip.revision, revision);
}

#[test]
fn package_detects_corruption_and_unsupported_headers() {
    let fixture = fixture();
    let temporary = TemporaryDirectory::new();
    let folder = temporary.path().join("corrupt");
    write_folder(&fixture.document, Revision::new(7), &folder).expect("Ordner schreiben");

    let score_path = folder.join("score.json");
    let mut score_bytes = fs::read(&score_path).expect("score.json lesen");
    score_bytes[0] = b'[';
    fs::write(&score_path, score_bytes).expect("score.json beschädigen");
    assert!(matches!(
        read_folder(&folder),
        Err(FormatError::ChecksumMismatch { .. })
    ));

    let feature_folder = temporary.path().join("feature");
    write_folder(&fixture.document, Revision::new(7), &feature_folder).expect("Ordner schreiben");
    let manifest_path = feature_folder.join("manifest.json");
    let mut manifest: Value =
        serde_json::from_slice(&fs::read(&manifest_path).expect("Manifest lesen")).expect("JSON");
    manifest["required_features"] = Value::Array(vec![Value::String("future-feature".to_owned())]);
    fs::write(
        &manifest_path,
        serde_json::to_vec(&manifest).expect("Manifest serialisieren"),
    )
    .expect("Manifest schreiben");
    assert!(matches!(
        read_folder(&feature_folder),
        Err(FormatError::UnsupportedFeature(_))
    ));

    let version_folder = temporary.path().join("version");
    write_folder(&fixture.document, Revision::new(7), &version_folder).expect("Ordner schreiben");
    let manifest_path = version_folder.join("manifest.json");
    let mut manifest: Value =
        serde_json::from_slice(&fs::read(&manifest_path).expect("Manifest lesen")).expect("JSON");
    manifest["version"] = Value::String("2.0".to_owned());
    fs::write(
        &manifest_path,
        serde_json::to_vec(&manifest).expect("Manifest serialisieren"),
    )
    .expect("Manifest schreiben");
    assert!(matches!(
        read_folder(&version_folder),
        Err(FormatError::UnsupportedVersion(_))
    ));

    let zip_path = temporary.path().join("broken.velin");
    write_velin(&fixture.document, Revision::new(7), &zip_path).expect("ZIP schreiben");
    let mut bytes = fs::read(&zip_path).expect("ZIP lesen");
    bytes.truncate(bytes.len().saturating_sub(11));
    let broken_path = temporary.path().join("truncated.velin");
    fs::write(&broken_path, bytes).expect("defektes ZIP schreiben");
    assert!(read_velin(&broken_path).is_err());
}

#[test]
fn existing_folder_is_not_overwritten() {
    let mut ctx = TestContext::new();
    let signature = TimeSignature::simple(4, 4).expect("4/4");
    let measure = Measure::from_signature(ctx.id(), signature, Barline::Single, Barline::Single)
        .expect("Takt");
    let measure_id = measure.id();
    let score_id = ctx.id();
    let instrument_id = ctx.id();
    let staff_id = ctx.id();
    let style_id = ctx.id();
    let channel_id = ctx.id();
    let master_id = ctx.id();
    let document_id = ctx.id();
    let mut score = Score::new(score_id, "Klein");
    score.measures.push(measure);
    let mut staff = Staff::new(
        staff_id,
        instrument_id,
        StaffType::new(StaffFamily::Standard, 5).expect("fünf Linien"),
    );
    staff.measures.push(StaffMeasure::empty(measure_id));
    let mut instrument = Instrument::new(
        instrument_id,
        "flute",
        "Flöte",
        "Fl.",
        Transposition::IDENTITY,
    );
    instrument.playing_range = Some(playing_range());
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
        Metadata::new("Klein", "Anonym", "Public Domain", "de"),
    );
    document.style = Some(style_id);
    document.styles.push(Style::new(style_id, "Teststil"));
    document.master_view = Some(master_id);
    document.views.push(master);
    document.scores.push(score);
    document.mixer.tracks.push(MixerTrack::new(
        channel_id,
        "Flöte",
        MixerTarget::Instrument { instrument_id },
    ));

    let temporary = TemporaryDirectory::new();
    let folder = temporary.path().join("exists");
    fs::create_dir(&folder).expect("Zielordner");
    assert!(matches!(
        write_folder(&document, Revision::INITIAL, &folder),
        Err(FormatError::TargetExists(_))
    ));
    assert!(folder.is_dir());
}

#[test]
fn safe_save_checks_foreign_versions_and_keeps_backup() {
    let mut fixture = fixture();
    let temporary = TemporaryDirectory::new();
    let path = temporary.path().join("doc.velin");
    write_velin(&fixture.document, Revision::new(1), &path).expect("erste Sicherung");
    let first_sha = file_sha256(&path).expect("Prüfsumme");
    let original = read_velin(&path).expect("lesen").document;

    fixture.document.metadata.title = "Neue Fassung".to_owned();
    let report = save_velin(&fixture.document, Revision::new(2), &path, Some(&first_sha))
        .expect("zweite Sicherung");
    assert_eq!(report.revision, Revision::new(2));
    assert_eq!(report.sha256, file_sha256(&path).expect("neue Prüfsumme"));
    let backup = report.backup.expect("Sicherung der Vorfassung");
    assert_eq!(backup, path.with_file_name("doc.velin.bak1"));
    assert_eq!(
        read_velin(&backup).expect("Sicherung lesen").document,
        original
    );
    assert_eq!(
        read_velin(&path).expect("neue Fassung lesen").document,
        fixture.document
    );

    let current_sha = file_sha256(&path).expect("aktuelle Prüfsumme");
    fixture.document.metadata.title = "Fremde Fassung".to_owned();
    let error = save_velin(
        &fixture.document,
        Revision::new(3),
        &path,
        Some("0000000000000000000000000000000000000000000000000000000000000000"),
    )
    .expect_err("Fremdfassung darf nicht überschrieben werden");
    assert!(matches!(error, FormatError::ConcurrentModification(_)));
    assert_eq!(file_sha256(&path).expect("unverändert"), current_sha);

    let mut invalid = fixture.document.clone();
    invalid.scores.clear();
    let error = save_velin(&invalid, Revision::new(4), &path, Some(&current_sha))
        .expect_err("ungültiges Dokument");
    assert!(matches!(error, FormatError::Document(_)));
    assert_eq!(
        file_sha256(&path).expect("weiterhin unverändert"),
        current_sha
    );
}

#[test]
fn journal_recovers_until_the_first_incomplete_or_inconsistent_block() {
    let mut fixture = fixture();
    let temporary = TemporaryDirectory::new();
    let path = temporary.path().join("doc.journal");
    let mut journal =
        Journal::begin(&path, &fixture.document, Revision::INITIAL).expect("Journal beginnen");
    fixture.document.metadata.title = "Version 1".to_owned();
    assert_eq!(
        journal
            .append(&fixture.document, Revision::new(1))
            .expect("Eintrag 1"),
        1
    );
    let first_version = fixture.document.clone();
    fixture.document.metadata.title = "Version 2".to_owned();
    assert_eq!(
        journal
            .append(&fixture.document, Revision::new(2))
            .expect("Eintrag 2"),
        2
    );
    drop(journal);
    assert!(matches!(
        Journal::begin(&path, &fixture.document, Revision::INITIAL),
        Err(FormatError::TargetExists(_))
    ));

    let recovery = recover_journal(&path).expect("Recovery");
    assert_eq!(recovery.valid_entries, 2);
    assert_eq!(recovery.revision, Some(Revision::new(2)));
    assert_eq!(recovery.document.as_ref(), Some(&fixture.document));
    assert!(recovery.first_invalid_entry.is_none());
    assert_eq!(recovery.base_revision, Revision::INITIAL);

    let bytes = fs::read(&path).expect("Journal lesen");
    let truncated_path = temporary.path().join("truncated.journal");
    let mut truncated = bytes.clone();
    truncated.truncate(truncated.len().saturating_sub(5));
    fs::write(&truncated_path, truncated).expect("Journal kürzen");
    let recovery = recover_journal(&truncated_path).expect("Recovery nach Abbruch");
    assert_eq!(recovery.valid_entries, 1);
    assert_eq!(recovery.revision, Some(Revision::new(1)));
    assert_eq!(recovery.document.as_ref(), Some(&first_version));
    assert_eq!(recovery.first_invalid_entry, Some(2));

    let corrupted_path = temporary.path().join("corrupted.journal");
    let mut corrupted = bytes.clone();
    let needle = b"Version 2";
    let position = corrupted
        .windows(needle.len())
        .position(|window| window == needle)
        .expect("zweite Fassung im Journal");
    corrupted[position + needle.len() - 1] = b'3';
    fs::write(&corrupted_path, corrupted).expect("Journal beschädigen");
    let recovery = recover_journal(&corrupted_path).expect("Recovery nach Beschädigung");
    assert_eq!(recovery.valid_entries, 1);
    assert_eq!(recovery.document.as_ref(), Some(&first_version));
    assert_eq!(recovery.first_invalid_entry, Some(2));
}

#[test]
fn large_integers_are_written_as_decimal_strings_and_survive_round_trip() {
    let mut fixture = fixture();
    fixture.document.resources[0].byte_count = u64::MAX;
    fixture.document.scores[0].marks[0].creation_order = u64::MAX;
    let revision = Revision::new(u64::MAX);
    let temporary = TemporaryDirectory::new();
    let folder = temporary.path().join("large");
    write_folder(&fixture.document, revision, &folder).expect("Ordner schreiben");

    let manifest: Value =
        serde_json::from_slice(&fs::read(folder.join("manifest.json")).expect("Manifest lesen"))
            .expect("JSON");
    assert_eq!(manifest["revision"], Value::String(u64::MAX.to_string()));
    let score_file: Value =
        serde_json::from_slice(&fs::read(folder.join("score.json")).expect("score.json lesen"))
            .expect("JSON");
    assert_eq!(
        score_file["resources"][0]["byte_count"],
        Value::String(u64::MAX.to_string())
    );
    let chunk: Value = serde_json::from_slice(
        &fs::read(folder.join(chunk_path(&fixture, fixture.measure_ids[0]))).expect("Block lesen"),
    )
    .expect("JSON");
    assert_eq!(
        chunk["marks"][0]["creation_order"],
        Value::String(u64::MAX.to_string())
    );

    let loaded = read_folder(&folder).expect("Ordner lesen");
    assert_eq!(loaded.revision, revision);
    assert_eq!(loaded.document.resources[0].byte_count, u64::MAX);
    assert_eq!(loaded.document.scores[0].marks[0].creation_order, u64::MAX);
}

#[test]
fn journal_large_revisions_are_stored_as_strings() {
    let mut fixture = fixture();
    let temporary = TemporaryDirectory::new();
    let path = temporary.path().join("large.journal");
    let base_revision = Revision::new(u64::MAX - 2);
    let next_revision = Revision::new(u64::MAX - 1);
    let mut journal =
        Journal::begin(&path, &fixture.document, base_revision).expect("Journal beginnen");
    fixture.document.metadata.title = "Große Revision".to_owned();
    journal
        .append(&fixture.document, next_revision)
        .expect("Eintrag");
    drop(journal);

    let bytes = fs::read(&path).expect("Journal lesen");
    let mut lines = bytes.split(|byte| *byte == b'\n');
    let header: Value =
        serde_json::from_slice(lines.next().expect("Kopfzeile")).expect("Header-JSON");
    assert_eq!(
        header["base_revision"],
        Value::String(base_revision.get().to_string())
    );
    let entry: Value =
        serde_json::from_slice(lines.next().expect("Eintrag")).expect("Eintrags-JSON");
    assert_eq!(
        entry["revision"],
        Value::String(next_revision.get().to_string())
    );

    let recovery = recover_journal(&path).expect("Recovery");
    assert_eq!(recovery.revision, Some(next_revision));
    assert_eq!(recovery.document.as_ref(), Some(&fixture.document));
}

#[test]
fn create_velin_writes_new_files_and_refuses_existing_targets() {
    let fixture = fixture();
    let temporary = TemporaryDirectory::new();
    let path = temporary.path().join("neu.velin");
    let report =
        create_velin(&fixture.document, Revision::new(12), &path).expect("neue Datei anlegen");
    assert_eq!(report.revision, Revision::new(12));
    assert!(report.backup.is_none());
    assert_eq!(report.sha256, file_sha256(&path).expect("Prüfsumme"));
    let loaded = read_velin(&path).expect("neue Datei lesen");
    assert_eq!(loaded.revision, Revision::new(12));
    assert_eq!(loaded.document, fixture.document);
    let original_bytes = fs::read(&path).expect("Datei lesen");

    let error = create_velin(&fixture.document, Revision::new(13), &path)
        .expect_err("vorhandene Datei darf nicht ersetzt werden");
    assert!(matches!(error, FormatError::TargetExists(_)));
    assert_eq!(fs::read(&path).expect("Datei erneut lesen"), original_bytes);
    assert_eq!(
        read_velin(&path).expect("Datei erneut öffnen").revision,
        Revision::new(12)
    );
}

#[test]
fn compensation_measure_flag_round_trips() {
    let mut fixture = fixture();
    fixture.document.scores[0].measures[0].set_compensation(true);
    let temporary = TemporaryDirectory::new();
    let path = temporary.path().join("ausgleich.velin");
    write_velin(&fixture.document, Revision::new(1), &path).expect("Datei schreiben");
    let loaded = read_velin(&path).expect("Datei lesen");
    assert!(loaded.document.scores[0].measures[0].is_compensation());
    assert_eq!(loaded.document, fixture.document);
}
