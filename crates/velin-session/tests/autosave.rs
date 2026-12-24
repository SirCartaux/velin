//! Automatische Sicherung und Wiederherstellung mit temporären Dateien.
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use velin_document::{DocumentSnapshot, Revision};
use velin_format::Journal;
use velin_model::*;
use velin_session::{AutoSave, AutoSaveTiming, find_recoveries};
use velin_time::Rational64;

struct Folder(PathBuf);
impl Folder {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("velin-{}", ObjectId::new_v4().unwrap())))
    }
    fn files(&self) -> usize {
        fs::read_dir(&self.0).map_or(0, Iterator::count)
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn document(id: ObjectId, title: String) -> Document {
    let mut document = Document::new(id, Metadata::new(title, "", "", "de"));
    let new_id = || ObjectId::new_v4().unwrap();
    let mut score = Score::new(new_id(), "Satz");
    let bar = Measure::from_signature(
        new_id(),
        TimeSignature::simple(4, 4).unwrap(),
        Barline::Single,
        Barline::Single,
    );
    let bar = bar.unwrap();
    let mut piano = Instrument::new(new_id(), "piano", "Klavier", "Kl.", Transposition::IDENTITY);
    let staff_type = StaffType::new(StaffFamily::Standard, 5).unwrap();
    let mut staff = Staff::new(new_id(), piano.id(), staff_type);
    staff.measures.push(StaffMeasure::empty(bar.id()));
    let mut source = ViewSource::new(score.id());
    source.staves.push(ViewStaff {
        staff_id: staff.id(),
        voices: VoiceMask::ALL,
    });
    let range = SoundingRange::new(
        SoundingPitch::new(Rational64::new(21, 1).unwrap(), 0),
        SoundingPitch::new(Rational64::new(108, 1).unwrap(), 0),
    );
    piano.playing_range = Some(PlayingRange::new(range, range));
    let track = MixerTrack::new(
        new_id(),
        "Klavier",
        MixerTarget::Instrument {
            instrument_id: piano.id(),
        },
    );
    piano.sound_channel = Some(track.id());
    document.mixer.tracks.push(track);
    piano.staves.push(staff);
    score.instruments.push(piano);
    score.measures.push(bar);
    let mut view = ScoreView::new(
        new_id(),
        "Partitur",
        ViewKind::Master,
        PitchDisplay::Sounding,
    );
    view.sources.push(source);
    let style = Style::new(new_id(), "Stil");
    document.style = Some(style.id());
    document.styles.push(style);
    document.master_view = Some(view.id());
    document.views.push(view);
    document.scores.push(score);
    document
}
fn state(id: ObjectId, revision: u64) -> DocumentSnapshot {
    let document = document(id, format!("Stand {revision}"));
    DocumentSnapshot::new(Revision::new(revision), Arc::new(document))
}
fn title(folder: &Folder) -> String {
    let found = find_recoveries(&folder.0).unwrap();
    assert_eq!(found.len(), 1);
    let content = found[0].content.as_ref().unwrap();
    content.document.as_ref().unwrap().metadata.title.clone()
}

#[test]
fn changes_survive_the_end_of_a_session_and_continue_after_recovery() {
    let folder = Folder::new();
    let id = ObjectId::new_v4().unwrap();
    let save = AutoSave::start(folder.0.clone(), AutoSaveTiming::default()).unwrap();
    save.reset(state(id, 3), Some("/tmp/Lied.velin".into()));
    save.flush();
    assert_eq!(folder.files(), 0);
    for revision in 4..=20 {
        save.change(state(id, revision));
    }
    save.flush();
    // Eine laufende Sitzung wird anderen Instanzen nicht angeboten.
    assert!(find_recoveries(&folder.0).unwrap().is_empty());
    save.change(state(id, 21));
    drop(save);

    let found = find_recoveries(&folder.0).unwrap();
    let content = found[0].content.as_ref().unwrap();
    assert_eq!(content.source.as_deref(), Some("/tmp/Lied.velin".as_ref()));
    assert_eq!(content.base_revision, Revision::new(3));
    assert_eq!(content.revision, Some(Revision::new(21)));
    assert_eq!(
        content.valid_entries, 2,
        "schnelle Folgen werden zusammengefasst"
    );

    let (journal, _) = Journal::resume(&found[0].path).unwrap();
    let save = AutoSave::start(folder.0.clone(), AutoSaveTiming::default()).unwrap();
    save.adopt(journal);
    save.change(state(id, 22));
    drop(save);
    assert_eq!(folder.files(), 1);
    assert_eq!(title(&folder), "Stand 22");

    let (journal, _) = Journal::resume(&find_recoveries(&folder.0).unwrap()[0].path).unwrap();
    let save = AutoSave::start(folder.0.clone(), AutoSaveTiming::default()).unwrap();
    save.adopt(journal);
    save.reset(state(id, 22), None);
    drop(save);
    assert_eq!(folder.files(), 0);
}

#[test]
fn every_truncation_yields_the_last_complete_state() {
    let folder = Folder::new();
    let id = ObjectId::new_v4().unwrap();
    let save = AutoSave::start(folder.0.clone(), AutoSaveTiming::default()).unwrap();
    save.reset(state(id, 0), None);
    for revision in 1..=3 {
        save.change(state(id, revision));
        save.flush();
    }
    drop(save);
    let path = find_recoveries(&folder.0).unwrap()[0].path.clone();
    let bytes = fs::read(&path).unwrap();
    let ends: Vec<_> = (0..bytes.len()).filter(|&i| bytes[i] == b'\n').collect();
    let near = ends.iter().flat_map(|&end| end.saturating_sub(2)..end + 4);
    let lengths = (0..bytes.len()).step_by(23).chain(near);
    for length in lengths.filter(|&n| n > ends[0] && n <= bytes.len()) {
        fs::write(&path, &bytes[..length]).unwrap();
        let recovery = velin_format::recover_journal(&path).unwrap();
        let complete = ends.iter().filter(|&&end| end < length).count() - 1;
        assert_eq!(recovery.valid_entries, complete as u64);
        assert_eq!(
            recovery.revision.map(Revision::get),
            (complete > 0).then_some(complete as u64)
        );
        let clean = ends[complete] + 1 == length;
        assert_eq!(recovery.first_invalid_entry.is_none(), clean);
    }
    // Ein gekipptes Zeichen im zweiten Eintrag verwirft ihn und alles danach.
    let mut damaged = bytes.clone();
    let at = ends[0] + (ends[2] - ends[0]) * 3 / 4;
    damaged[at] ^= 1;
    fs::write(&path, &damaged).unwrap();
    assert_eq!(title(&folder), "Stand 1");
    fs::write(&path, b"kein Journal").unwrap();
    assert!(find_recoveries(&folder.0).unwrap()[0].content.is_err());
    assert!(
        path.exists(),
        "Unlesbares wird nicht stillschweigend gelöscht"
    );
}

#[test]
fn compaction_bounds_the_file_and_failures_are_retried() {
    let folder = Folder::new();
    let id = ObjectId::new_v4().unwrap();
    let timing = AutoSaveTiming {
        delay: Duration::from_millis(1),
        retry: Duration::from_millis(10),
        compact_entries: 5,
        ..AutoSaveTiming::default()
    };
    fs::write(&folder.0, b"blockiert den Ordner").unwrap();
    let save = AutoSave::start(folder.0.clone(), timing).unwrap();
    save.reset(state(id, 0), None);
    save.change(state(id, 1));
    save.flush();
    assert!(save.error().is_some());
    // Ohne weitere Eingabe holt der Schreiber die Sicherung nach.
    fs::remove_file(&folder.0).unwrap();
    let started = Instant::now();
    while save.error().is_some() {
        assert!(started.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(5));
    }
    for revision in 2..=23 {
        save.change(state(id, revision));
        save.flush();
        assert_eq!(save.error(), None);
    }
    drop(save);
    let found = find_recoveries(&folder.0).unwrap();
    let content = found[0].content.as_ref().unwrap();
    assert!(content.valid_entries <= 5);
    assert_eq!(content.base_revision, Revision::INITIAL);
    assert_eq!(title(&folder), "Stand 23");
}

/// Läuft nur als Kindprozess des Absturztests.
#[test]
fn crash_child() {
    let Ok(folder) = std::env::var("VELIN_CRASH_FOLDER") else {
        return;
    };
    let id = ObjectId::new_v4().unwrap();
    let save = AutoSave::start(folder.into(), AutoSaveTiming::default()).unwrap();
    save.reset(state(id, 0), None);
    save.change(state(id, 1));
    save.flush();
    println!("bereit");
    // Begrenzt, damit ohne Elternprozess nichts zurückbleibt.
    for revision in 2..20_000 {
        save.change(state(id, revision));
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn a_killed_process_leaves_a_recoverable_journal() {
    use std::io::{BufRead, BufReader};
    let folder = Folder::new();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "crash_child", "--nocapture"])
        .env("VELIN_CRASH_FOLDER", &folder.0)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let output = BufReader::new(child.stdout.take().unwrap());
    let ready = output.lines().any(|line| line.unwrap().contains("bereit"));
    assert!(ready);
    assert!(find_recoveries(&folder.0).unwrap().is_empty());
    std::thread::sleep(Duration::from_millis(1200));
    child.kill().unwrap();
    child.wait().unwrap();
    let found = find_recoveries(&folder.0).unwrap();
    let content = found[0].content.as_ref().unwrap();
    // Nach 1,2 s muss mindestens eine weitere Sicherung vorliegen.
    assert!(content.valid_entries >= 2);
    assert_eq!(found.len(), 1);
}
