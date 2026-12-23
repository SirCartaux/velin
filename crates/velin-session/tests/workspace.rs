use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use velin_command::InsertEventCommand;
use velin_document::Revision;
use velin_format::{FormatError, file_sha256, read_velin, recover_journal, write_velin};
use velin_model::*;
use velin_session::{
    DocumentWorkspace, JournalOutcome, WorkspaceError, inspect_recovery, pending_recovery,
};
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
                "velin-session-test-{}-{counter}",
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

struct Fixture {
    document: Document,
    staff_id: ObjectId,
    measure_id: ObjectId,
}

fn fixture(ctx: &mut TestContext) -> Fixture {
    let measure = Measure::from_signature(
        ctx.id(),
        TimeSignature::simple(4, 4).expect("4/4"),
        Barline::Single,
        Barline::Single,
    )
    .expect("Takt");
    let measure_id = measure.id();
    let score_id = ctx.id();
    let instrument_id = ctx.id();
    let staff_id = ctx.id();
    let style_id = ctx.id();
    let channel_id = ctx.id();
    let master_id = ctx.id();
    let document_id = ctx.id();

    let mut score = Score::new(score_id, "Sitzungssatz");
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
        Metadata::new("Sitzungstest", "Anonym", "Public Domain", "de"),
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
    document.validate().expect("gültiges Ausgangsdokument");
    Fixture {
        document,
        staff_id,
        measure_id,
    }
}

fn note_event(ctx: &mut TestContext, staff_id: ObjectId, measure_id: ObjectId) -> Event {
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
    Event::new(EventSpec {
        id: event_id,
        staff_id,
        measure_id,
        offset: Rational64::ZERO,
        voice: VoiceNumber::ONE,
        base_value: NoteValue::QUARTER,
        dots: Dots::NONE,
        kind: EventKind::Chord { heads: vec![head] },
        creation_order: ctx.order(),
    })
    .expect("gültiges Ereignis")
}

#[test]
fn workspace_journals_edits_undo_redo_and_saves() {
    let mut ctx = TestContext::new();
    let fixture = fixture(&mut ctx);
    let initial_document = fixture.document.clone();
    let temporary = TemporaryDirectory::new();
    let path = temporary.path().join("sitzung.velin");
    let journal_path = temporary.path().join("sitzung.journal");
    write_velin(&fixture.document, Revision::new(1), &path).expect("Datei schreiben");
    let sha_before = file_sha256(&path).expect("Prüfsumme");
    let mut workspace = DocumentWorkspace::open(&path).expect("Sitzung öffnen");
    assert_eq!(workspace.revision(), Revision::new(1));
    assert!(!workspace.is_dirty());
    assert_eq!(workspace.expected_file_sha256(), Some(sha_before.as_str()));
    assert_eq!(workspace.file_path(), Some(path.as_path()));

    workspace
        .attach_journal(&journal_path)
        .expect("Journal anhängen");
    assert_eq!(workspace.journal_path(), Some(journal_path.as_path()));
    assert!(matches!(
        workspace.attach_journal(&journal_path),
        Err(WorkspaceError::JournalAlreadyAttached)
    ));

    let event = note_event(&mut ctx, fixture.staff_id, fixture.measure_id);
    let event_id = event.id();
    let executed = workspace
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Ereignis einsetzen");
    assert_eq!(executed.result.revision, Revision::new(2));
    assert!(matches!(executed.journal, JournalOutcome::Written(1)));
    assert!(workspace.is_dirty());
    let final_document = workspace.document().clone();

    let undone = workspace
        .undo()
        .expect("Rückgängig ausführen")
        .expect("Schritt vorhanden");
    assert_eq!(undone.result.revision, Revision::new(3));
    assert!(matches!(undone.journal, JournalOutcome::Written(2)));
    let redone = workspace
        .redo()
        .expect("Wiederholen ausführen")
        .expect("Schritt vorhanden");
    assert_eq!(redone.result.revision, Revision::new(4));
    assert!(matches!(redone.journal, JournalOutcome::Written(3)));
    assert_eq!(workspace.document(), &final_document);

    let unsaved_file = read_velin(&path).expect("alte Datei lesen");
    assert_eq!(unsaved_file.revision, Revision::new(1));
    assert_eq!(unsaved_file.document, initial_document);

    let report = workspace.save().expect("Datei sichern");
    assert_eq!(report.revision, Revision::new(4));
    assert_eq!(report.sha256, file_sha256(&path).expect("neue Prüfsumme"));
    assert!(!workspace.is_dirty());
    assert_eq!(
        workspace.expected_file_sha256(),
        Some(report.sha256.as_str())
    );
    let backup = report.backup.expect("Sicherung der Vorfassung");
    let backup_file = read_velin(&backup).expect("Sicherung lesen");
    assert_eq!(backup_file.revision, Revision::new(1));
    assert_eq!(backup_file.document, initial_document);
    let saved_file = read_velin(&path).expect("neue Datei lesen");
    assert_eq!(saved_file.revision, Revision::new(4));
    assert_eq!(saved_file.document, final_document);

    assert!(
        final_document.scores[0].instruments[0].staves[0].measures[0]
            .voices
            .voices[0]
            .iter()
            .any(|existing| existing.id() == event_id)
    );
    let recovery = recover_journal(&journal_path).expect("Journal wiederherstellen");
    assert_eq!(recovery.valid_entries, 3);
    assert_eq!(recovery.revision, Some(Revision::new(4)));
    assert_eq!(recovery.document.as_ref(), Some(&final_document));
    assert!(recovery.first_invalid_entry.is_none());
    assert!(
        pending_recovery(&journal_path)
            .expect("Recovery prüfen")
            .is_some()
    );

    let mut reopened = DocumentWorkspace::open(&path).expect("Datei erneut öffnen");
    assert!(matches!(
        reopened.attach_journal(&journal_path),
        Err(WorkspaceError::Format(FormatError::TargetExists(_)))
    ));
}

#[test]
fn workspace_detects_foreign_saves_and_can_discard_the_journal() {
    let mut ctx = TestContext::new();
    let fixture = fixture(&mut ctx);
    let temporary = TemporaryDirectory::new();
    let path = temporary.path().join("sitzung.velin");
    let journal_path = temporary.path().join("sitzung.journal");
    write_velin(&fixture.document, Revision::new(1), &path).expect("Datei schreiben");
    let mut workspace = DocumentWorkspace::open(&path).expect("Sitzung öffnen");
    workspace
        .attach_journal(&journal_path)
        .expect("Journal anhängen");
    let event = note_event(&mut ctx, fixture.staff_id, fixture.measure_id);
    let executed = workspace
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Ereignis einsetzen");
    assert!(matches!(executed.journal, JournalOutcome::Written(1)));

    let pending_document = workspace.document().clone();
    write_velin(&fixture.document, Revision::new(99), &path).expect("Fremdfassung schreiben");
    let foreign_sha = file_sha256(&path).expect("Fremdprüfsumme");
    let error = workspace
        .save()
        .expect_err("Fremdfassung darf nicht überschrieben werden");
    assert_eq!(workspace.document(), &pending_document);
    assert!(matches!(
        error,
        WorkspaceError::Format(FormatError::ConcurrentModification(_))
    ));
    assert_eq!(file_sha256(&path).expect("unverändert"), foreign_sha);
    assert_eq!(
        read_velin(&path).expect("Fremdfassung lesen").revision,
        Revision::new(99)
    );
    assert!(workspace.is_dirty());

    workspace.discard_journal().expect("Journal verwerfen");
    assert_eq!(workspace.journal_path(), None);
    assert!(!journal_path.exists());
    assert!(
        pending_recovery(&journal_path)
            .expect("Recovery prüfen")
            .is_none()
    );
    let undone = workspace
        .undo()
        .expect("Rückgängig ausführen")
        .expect("Schritt vorhanden");
    assert!(matches!(undone.journal, JournalOutcome::Disabled));
    assert!(matches!(
        workspace.discard_journal(),
        Err(WorkspaceError::NoJournal)
    ));
}

#[test]
fn new_workspace_requires_save_as_and_refuses_existing_targets() {
    let mut ctx = TestContext::new();
    let fixture = fixture(&mut ctx);
    let initial = fixture.document.clone();
    let temporary = TemporaryDirectory::new();
    let path = temporary.path().join("neu.velin");
    let mut workspace = DocumentWorkspace::new(fixture.document).expect("neue Sitzung");
    assert_eq!(workspace.revision(), Revision::INITIAL);
    assert_eq!(workspace.file_path(), None);
    assert_eq!(workspace.expected_file_sha256(), None);
    assert!(workspace.is_dirty());
    assert!(matches!(workspace.save(), Err(WorkspaceError::NoFile)));

    let report = workspace.save_as_new(&path).expect("neu speichern");
    assert_eq!(report.revision, Revision::INITIAL);
    assert_eq!(workspace.file_path(), Some(path.as_path()));
    assert_eq!(
        workspace.expected_file_sha256(),
        Some(report.sha256.as_str())
    );
    assert!(!workspace.is_dirty());
    let loaded = read_velin(&path).expect("neue Datei lesen");
    assert_eq!(loaded.document, initial);

    let original_bytes = fs::read(&path).expect("Datei lesen");
    let error = workspace
        .save_as_new(&path)
        .expect_err("vorhandene Datei darf nicht ersetzt werden");
    assert!(matches!(
        error,
        WorkspaceError::Format(FormatError::TargetExists(_))
    ));
    assert_eq!(fs::read(&path).expect("Datei erneut lesen"), original_bytes);
}

#[test]
fn recovered_journal_can_be_saved_as_a_new_copy_without_touching_original() {
    let mut ctx = TestContext::new();
    let fixture = fixture(&mut ctx);
    let original_document = fixture.document.clone();
    let temporary = TemporaryDirectory::new();
    let original_path = temporary.path().join("original.velin");
    let journal_path = temporary.path().join("original.journal");
    let copy_path = temporary.path().join("wiederhergestellt.velin");
    write_velin(&fixture.document, Revision::new(1), &original_path).expect("Datei schreiben");
    let mut workspace = DocumentWorkspace::open(&original_path).expect("Sitzung öffnen");
    workspace
        .attach_journal(&journal_path)
        .expect("Journal anhängen");
    let event = note_event(&mut ctx, fixture.staff_id, fixture.measure_id);
    workspace
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Ereignis einsetzen");
    drop(workspace);

    let recovery = recover_journal(&journal_path).expect("Journal wiederherstellen");
    let recovered_document = recovery.document.expect("wiederhergestelltes Dokument");
    let recovered_revision = recovery.revision.expect("wiederhergestellte Revision");
    let expected_document = recovered_document.clone();
    let mut copy = DocumentWorkspace::from_recovered(recovered_document, recovered_revision)
        .expect("wiederhergestellte Sitzung");
    assert_eq!(copy.file_path(), None);
    assert!(copy.is_dirty());
    assert_eq!(copy.revision(), recovered_revision);
    let report = copy.save_as_new(&copy_path).expect("Kopie speichern");
    assert_eq!(report.revision, recovered_revision);
    let saved_copy = read_velin(&copy_path).expect("Kopie lesen");
    assert_eq!(saved_copy.revision, recovered_revision);
    assert_eq!(saved_copy.document, expected_document);
    let original = read_velin(&original_path).expect("Original lesen");
    assert_eq!(original.revision, Revision::new(1));
    assert_eq!(original.document, original_document);
    assert!(original_path.is_file());
    assert!(copy_path.is_file());
}

#[test]
fn save_copy_preserves_current_target_original_and_dirty_state() {
    let mut ctx = TestContext::new();
    let fixture = fixture(&mut ctx);
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_id;
    let temporary = TemporaryDirectory::new();
    let original_path = temporary.path().join("original.velin");
    let copy_path = temporary.path().join("kopie.velin");
    write_velin(&fixture.document, Revision::new(1), &original_path).expect("Datei schreiben");
    let original_file = read_velin(&original_path).expect("Original lesen");
    let original_sha = file_sha256(&original_path).expect("Prüfsumme");
    let mut workspace = DocumentWorkspace::open(&original_path).expect("Sitzung öffnen");
    let event = note_event(&mut ctx, staff_id, measure_id);
    workspace
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Ereignis einsetzen");
    let expected_document = workspace.document().clone();
    let expected_revision = workspace.revision();
    assert!(workspace.is_dirty());
    assert_eq!(workspace.file_path(), Some(original_path.as_path()));
    assert_eq!(
        workspace.expected_file_sha256(),
        Some(original_sha.as_str())
    );

    let report = workspace.save_copy(&copy_path).expect("Kopie speichern");
    assert_eq!(report.revision, expected_revision);
    let copy = read_velin(&copy_path).expect("Kopie lesen");
    assert_eq!(copy.document, expected_document);
    assert_eq!(copy.revision, expected_revision);
    let original_after_copy = read_velin(&original_path).expect("Original erneut lesen");
    assert_eq!(original_after_copy.document, original_file.document);
    assert_eq!(original_after_copy.revision, Revision::new(1));
    assert_eq!(workspace.file_path(), Some(original_path.as_path()));
    assert_eq!(
        workspace.expected_file_sha256(),
        Some(original_sha.as_str())
    );
    assert!(workspace.is_dirty());
    let error = workspace
        .save_copy(&copy_path)
        .expect_err("vorhandene Kopie darf nicht ersetzt werden");
    assert!(matches!(
        error,
        WorkspaceError::Format(FormatError::TargetExists(_))
    ));

    workspace.save().expect("Original speichern");
    let original_after_save = read_velin(&original_path).expect("Original nach Speichern lesen");
    assert_eq!(original_after_save.document, expected_document);
    assert_eq!(original_after_save.revision, expected_revision);
    assert!(!workspace.is_dirty());
}

#[test]
fn inspect_recovery_exposes_journal_name_time_and_counts() {
    let mut ctx = TestContext::new();
    let fixture = fixture(&mut ctx);
    let staff_id = fixture.staff_id;
    let measure_id = fixture.measure_id;
    let temporary = TemporaryDirectory::new();
    let original_path = temporary.path().join("original.velin");
    let journal_path = temporary.path().join("original.journal");
    write_velin(&fixture.document, Revision::new(1), &original_path).expect("Datei schreiben");
    let mut workspace = DocumentWorkspace::open(&original_path).expect("Sitzung öffnen");
    workspace
        .attach_journal(&journal_path)
        .expect("Journal anhängen");
    let event = note_event(&mut ctx, staff_id, measure_id);
    workspace
        .execute(Box::new(InsertEventCommand::new(event)))
        .expect("Ereignis einsetzen");
    drop(workspace);

    let info = inspect_recovery(&journal_path)
        .expect("Journal prüfen")
        .expect("Journal vorhanden");
    assert_eq!(info.journal_path, journal_path);
    assert_eq!(info.journal_file_name, "original.journal");
    assert!(info.modified.is_some());
    assert_eq!(info.recovery.valid_entries, 1);
    assert_eq!(info.recovery.first_invalid_entry, None);
    assert_eq!(info.recovery.revision, Some(Revision::new(2)));
    assert!(info.recovery.document.is_some());
    assert_eq!(
        info.recovery.document.as_ref(),
        Some(&info.recovery.document.clone().unwrap())
    );
    assert!(
        inspect_recovery(&temporary.path().join("fehlt.journal"))
            .expect("fehlendes Journal")
            .is_none()
    );
}
