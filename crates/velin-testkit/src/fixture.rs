use std::fmt;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::p03::{NoteEvent, P03Profile, P03Spec};

const SCHEMA: &str = "velin.p03-fixture/1";
const SPECIFICATION: &str = "Velin-Bauplan 1.0, P03";
const EVENT_FILE_HEADER: &[u8] =
    b"ordinal\tstaff\tmeasure\tvoice\toffset\tduration\twritten_de\tmidi\n";
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// Fehler beim Erzeugen oder Schreiben eines P03-Fixtures.
#[derive(Debug)]
pub enum FixtureError {
    /// Dateisystemfehler mit Kontext.
    Io {
        /// Die versuchte Operation.
        operation: &'static str,
        /// Der betroffene Pfad.
        path: PathBuf,
        /// Die zugrunde liegende Ursache.
        source: std::io::Error,
    },
    /// JSON konnte nicht erzeugt werden.
    Json(serde_json::Error),
    /// Ein erzeugter Zähler weicht von der P03-Anforderung ab.
    CountMismatch {
        /// Erwarteter Wert.
        expected: u64,
        /// Tatsächlich erzeugter Wert.
        actual: u64,
    },
}

impl FixtureError {
    fn io(operation: &'static str, path: &Path, source: std::io::Error) -> Self {
        Self::Io {
            operation,
            path: path.to_path_buf(),
            source,
        }
    }
}

impl fmt::Display for FixtureError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io {
                operation,
                path,
                source,
            } => write!(
                formatter,
                "E/A-Fehler bei '{operation}' für {}: {source}",
                path.display()
            ),
            Self::Json(error) => write!(formatter, "JSON-Fehler: {error}"),
            Self::CountMismatch { expected, actual } => write!(
                formatter,
                "Fixture-Zähler weicht ab: erwartet {expected}, erzeugt {actual}"
            ),
        }
    }
}

impl std::error::Error for FixtureError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json(error) => Some(error),
            Self::CountMismatch { .. } => None,
        }
    }
}

impl From<serde_json::Error> for FixtureError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

/// Ergebnis einer erzeugten Fixture-Dateigruppe.
#[derive(Debug)]
pub struct GeneratedFixture {
    profile: P03Profile,
    events_path: PathBuf,
    manifest_path: PathBuf,
    events_sha256: String,
    manifest_sha256: String,
}

impl GeneratedFixture {
    /// Das erzeugte Profil.
    #[must_use]
    pub const fn profile(&self) -> P03Profile {
        self.profile
    }

    /// Pfad der Ereignis-TSV.
    #[must_use]
    pub fn events_path(&self) -> &Path {
        &self.events_path
    }

    /// Pfad des Manifest-JSON.
    #[must_use]
    pub fn manifest_path(&self) -> &Path {
        &self.manifest_path
    }

    /// SHA-256 der Ereignis-TSV in Kleinschreibung.
    #[must_use]
    pub fn events_sha256(&self) -> &str {
        &self.events_sha256
    }

    /// SHA-256 des Manifest-JSON in Kleinschreibung.
    #[must_use]
    pub fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }
}

#[derive(Debug, Serialize)]
struct StaffManifest {
    staff: u32,
    name: String,
    instrument: &'static str,
    part: String,
    voice1_eighths: u64,
    voice2_quarters: u64,
}

#[derive(Debug, Serialize)]
struct HairpinManifest {
    staff: u32,
    measure: u32,
    start: &'static str,
    end: &'static str,
    from: &'static str,
    to: &'static str,
}

#[derive(Debug, Serialize)]
struct SlurManifest {
    staff: u32,
    measure: u32,
    start: &'static str,
    end: &'static str,
}

#[derive(Debug, Serialize)]
struct RehearsalMarkManifest {
    measure: u32,
    label: String,
}

#[derive(Debug, Serialize)]
struct AnnotationCounts {
    hairpins: u64,
    slurs: u64,
    rehearsal_marks: u64,
}

#[derive(Debug, Serialize)]
struct FixtureManifest {
    schema: &'static str,
    profile: &'static str,
    title: String,
    specification: &'static str,
    meter: &'static str,
    tempo_qpm: u32,
    key: &'static str,
    staff_count: u32,
    measure_count: u32,
    part_view_count: u32,
    note_events: u64,
    events_file: String,
    events_sha256: String,
    annotation_counts: AnnotationCounts,
    staves: Vec<StaffManifest>,
    hairpins: Vec<HairpinManifest>,
    slurs: Vec<SlurManifest>,
    rehearsal_marks: Vec<RehearsalMarkManifest>,
    conventions: Vec<&'static str>,
}

#[derive(Debug)]
struct Annotations {
    hairpins: Vec<HairpinManifest>,
    slurs: Vec<SlurManifest>,
    rehearsal_marks: Vec<RehearsalMarkManifest>,
}

/// Erzeugt die Fixture-Dateigruppe eines P03-Profils deterministisch.
///
/// Die Funktion legt `p03-<profil>.events.tsv` und
/// `p03-<profil>.manifest.json` im Zielordner an. Es werden keine
/// Zeitstempel, Zufallszahlen oder absoluten Pfade gespeichert.
///
/// # Errors
///
/// Liefert [`FixtureError`] bei Dateisystem-, JSON- oder Zählerfehlern.
pub fn generate_fixture(
    profile: P03Profile,
    output_directory: &Path,
) -> Result<GeneratedFixture, FixtureError> {
    let spec = profile.spec();
    validate_profile_shape(profile, spec)?;

    fs::create_dir_all(output_directory)
        .map_err(|source| FixtureError::io("Zielordner anlegen", output_directory, source))?;

    let events_file = format!("{}.events.tsv", profile.file_stem());
    let manifest_file = format!("{}.manifest.json", profile.file_stem());
    let events_path = output_directory.join(&events_file);
    let manifest_path = output_directory.join(manifest_file);

    let (events_sha256, event_count) = write_events(profile, &events_path)?;
    let expected_events = profile.note_event_count();
    if event_count != expected_events {
        return Err(FixtureError::CountMismatch {
            expected: expected_events,
            actual: event_count,
        });
    }

    let annotations = build_annotations(profile);
    validate_annotation_counts(profile, &annotations)?;

    let staves = build_staves(spec);
    let manifest = FixtureManifest {
        schema: SCHEMA,
        profile: profile.label(),
        title: format!("P03-Belastungsszenario {}", profile.label()),
        specification: SPECIFICATION,
        meter: "4/4",
        tempo_qpm: 120,
        key: "C major",
        staff_count: spec.staff_count,
        measure_count: spec.measure_count,
        part_view_count: spec.part_view_count,
        note_events: event_count,
        events_file,
        events_sha256: events_sha256.clone(),
        annotation_counts: AnnotationCounts {
            hairpins: profile.hairpin_count(),
            slurs: profile.slur_count(),
            rehearsal_marks: profile.rehearsal_mark_count(),
        },
        staves,
        hairpins: annotations.hairpins,
        slurs: annotations.slurs,
        rehearsal_marks: annotations.rehearsal_marks,
        conventions: vec![
            "P03 bestimmt 4/4, das Achtelmuster, Stimme 2 in jedem vierten Takt, Gabel und Bindebogen in jedem achten Takt sowie ein globales Probenzeichen je acht Takte.",
            "Nicht von P03 festgelegte Fixture-Vorgaben: Viertel = 120 und C-Dur.",
            "Probenzeichen stehen in den Takten 1, 9, 17, ... und werden A, B, ..., Z, AA, ... benannt.",
            "Gabeln und Bindebögen stehen in den Takten 8, 16, 24, ...; ein Bindebogen umspannt den ganzen Takt.",
            "Diese Dateien sind deterministische Testkit-Fixtures und noch nicht das native .velin-Produktformat.",
        ],
    };

    let mut manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    manifest_bytes.push(b'\n');
    let manifest_sha256 = hex_encode(&Sha256::digest(&manifest_bytes));

    if let Some(parent) = manifest_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|source| FixtureError::io("Manifestordner anlegen", parent, source))?;
        }
    }
    fs::write(&manifest_path, &manifest_bytes)
        .map_err(|source| FixtureError::io("Manifest schreiben", &manifest_path, source))?;

    Ok(GeneratedFixture {
        profile,
        events_path,
        manifest_path,
        events_sha256,
        manifest_sha256,
    })
}

/// Schreibt eine TSV-Zusammenfassung der erzeugten Fixtures.
///
/// Die Reihenfolge der Zeilen entspricht der Reihenfolge in `fixtures`.
///
/// # Errors
///
/// Liefert [`FixtureError`] bei Dateisystemfehlern.
pub fn write_summary(
    fixtures: &[GeneratedFixture],
    summary_path: &Path,
) -> Result<(), FixtureError> {
    if let Some(parent) = summary_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|source| FixtureError::io("Summary-Ordner anlegen", parent, source))?;
        }
    }

    let file = File::create(summary_path)
        .map_err(|source| FixtureError::io("Summary anlegen", summary_path, source))?;
    let mut writer = BufWriter::new(file);
    writer
        .write_all(
            b"profile\tstaffs\tmeasures\tpart_views\tnote_events\thairpins\tslurs\trehearsal_marks\tevents_sha256\tmanifest_sha256\n",
        )
        .map_err(|source| FixtureError::io("Summary-Kopf schreiben", summary_path, source))?;

    for fixture in fixtures {
        let profile = fixture.profile;
        let spec = profile.spec();
        writeln!(
            writer,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            profile.label(),
            spec.staff_count,
            spec.measure_count,
            spec.part_view_count,
            profile.note_event_count(),
            profile.hairpin_count(),
            profile.slur_count(),
            profile.rehearsal_mark_count(),
            fixture.events_sha256,
            fixture.manifest_sha256
        )
        .map_err(|source| FixtureError::io("Summary schreiben", summary_path, source))?;
    }

    writer
        .flush()
        .map_err(|source| FixtureError::io("Summary abschließen", summary_path, source))
}

fn validate_profile_shape(profile: P03Profile, spec: P03Spec) -> Result<(), FixtureError> {
    if spec.staff_count == 0
        || spec.measure_count == 0
        || spec.measure_count % 8 != 0
        || spec.part_view_count != spec.staff_count
    {
        return Err(FixtureError::CountMismatch {
            expected: profile.note_event_count(),
            actual: 0,
        });
    }
    Ok(())
}

fn validate_annotation_counts(
    profile: P03Profile,
    annotations: &Annotations,
) -> Result<(), FixtureError> {
    let hairpins =
        u64::try_from(annotations.hairpins.len()).map_err(|_| FixtureError::CountMismatch {
            expected: profile.hairpin_count(),
            actual: u64::MAX,
        })?;
    let slurs =
        u64::try_from(annotations.slurs.len()).map_err(|_| FixtureError::CountMismatch {
            expected: profile.slur_count(),
            actual: u64::MAX,
        })?;
    let marks = u64::try_from(annotations.rehearsal_marks.len()).map_err(|_| {
        FixtureError::CountMismatch {
            expected: profile.rehearsal_mark_count(),
            actual: u64::MAX,
        }
    })?;

    if hairpins != profile.hairpin_count() {
        return Err(FixtureError::CountMismatch {
            expected: profile.hairpin_count(),
            actual: hairpins,
        });
    }
    if slurs != profile.slur_count() {
        return Err(FixtureError::CountMismatch {
            expected: profile.slur_count(),
            actual: slurs,
        });
    }
    if marks != profile.rehearsal_mark_count() {
        return Err(FixtureError::CountMismatch {
            expected: profile.rehearsal_mark_count(),
            actual: marks,
        });
    }
    Ok(())
}

fn build_staves(spec: P03Spec) -> Vec<StaffManifest> {
    let voice1_eighths = u64::from(spec.measure_count) * 8;
    let voice2_quarters = u64::from(spec.measure_count / 4) * 4;
    (1..=spec.staff_count)
        .map(|staff| StaffManifest {
            staff,
            name: format!("Flöte {staff}"),
            instrument: "flute",
            part: format!("Flöte {staff}"),
            voice1_eighths,
            voice2_quarters,
        })
        .collect()
}

fn build_annotations(profile: P03Profile) -> Annotations {
    let spec = profile.spec();
    let mut hairpins = Vec::new();
    let mut slurs = Vec::new();
    let mut rehearsal_marks = Vec::new();

    for staff in 1..=spec.staff_count {
        for measure in (8..=spec.measure_count).step_by(8) {
            hairpins.push(HairpinManifest {
                staff,
                measure,
                start: "0/1",
                end: "1/1",
                from: "p",
                to: "f",
            });
            slurs.push(SlurManifest {
                staff,
                measure,
                start: "0/1",
                end: "1/1",
            });
        }
    }

    for (index, measure) in (1..=spec.measure_count).step_by(8).enumerate() {
        let index = u32::try_from(index).expect("Probenzeichenindex passt in u32");
        rehearsal_marks.push(RehearsalMarkManifest {
            measure,
            label: rehearsal_label(index),
        });
    }

    Annotations {
        hairpins,
        slurs,
        rehearsal_marks,
    }
}

fn rehearsal_label(index: u32) -> String {
    let mut value = index + 1;
    let mut label = Vec::new();
    while value > 0 {
        value -= 1;
        let digit = u8::try_from(value % 26).expect("Rest ist kleiner als 26");
        label.push(char::from(b'A' + digit));
        value /= 26;
    }
    label
        .iter()
        .rev()
        .fold(String::new(), |mut output, character| {
            output.push(*character);
            output
        })
}

fn write_events(profile: P03Profile, events_path: &Path) -> Result<(String, u64), FixtureError> {
    let file = File::create(events_path)
        .map_err(|source| FixtureError::io("Ereignisdatei anlegen", events_path, source))?;
    let buffered = BufWriter::with_capacity(1024 * 1024, file);
    let mut writer = HashingWriter::new(buffered);

    writer
        .write_all(EVENT_FILE_HEADER)
        .map_err(|source| FixtureError::io("Ereigniskopf schreiben", events_path, source))?;

    let mut event_count = 0_u64;
    profile.try_for_each_note_event::<FixtureError>(|event| {
        write_event_line(&mut writer, events_path, event)?;
        event_count += 1;
        Ok(())
    })?;

    let digest = writer
        .finish()
        .map_err(|source| FixtureError::io("Ereignisdatei abschließen", events_path, source))?;

    Ok((hex_encode(&digest), event_count))
}

fn write_event_line(
    writer: &mut impl Write,
    events_path: &Path,
    event: NoteEvent,
) -> Result<(), FixtureError> {
    writeln!(
        writer,
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        event.ordinal,
        event.staff,
        event.measure,
        event.voice,
        event.offset,
        event.duration,
        event.written_de,
        event.midi
    )
    .map_err(|source| FixtureError::io("Ereigniszeile schreiben", events_path, source))
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
        output.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
    }
    output
}

struct HashingWriter<W> {
    inner: W,
    hasher: Sha256,
}

impl<W> HashingWriter<W> {
    fn new(inner: W) -> Self {
        Self {
            inner,
            hasher: Sha256::new(),
        }
    }
}

impl<W: Write> HashingWriter<W> {
    fn finish(mut self) -> std::io::Result<[u8; 32]> {
        self.inner.flush()?;
        let digest = self.hasher.finalize();
        let mut output = [0_u8; 32];
        output.copy_from_slice(&digest);
        Ok(output)
    }
}

impl<W: Write> Write for HashingWriter<W> {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        let written = self.inner.write(buffer)?;
        self.hasher.update(&buffer[..written]);
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::{FixtureError, P03Profile, generate_fixture, write_summary};
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(name: &str) -> PathBuf {
        let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let directory = std::env::temp_dir().join(format!(
            "velin-testkit-{}-{name}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&directory).expect("temporärer Ordner");
        directory
    }

    #[test]
    fn s_fixture_is_byte_reproducible() -> Result<(), FixtureError> {
        let first_dir = temp_dir("s-first");
        let second_dir = temp_dir("s-second");

        let first = generate_fixture(P03Profile::S, &first_dir)?;
        let second = generate_fixture(P03Profile::S, &second_dir)?;

        assert_eq!(first.events_sha256(), second.events_sha256());
        assert_eq!(first.manifest_sha256(), second.manifest_sha256());
        assert_eq!(
            fs::read(first.events_path()).expect("erste Ereignisdatei"),
            fs::read(second.events_path()).expect("zweite Ereignisdatei")
        );
        assert_eq!(
            fs::read(first.manifest_path()).expect("erstes Manifest"),
            fs::read(second.manifest_path()).expect("zweites Manifest")
        );

        fs::remove_dir_all(first_dir).expect("Aufräumen");
        fs::remove_dir_all(second_dir).expect("Aufräumen");
        Ok(())
    }

    #[test]
    fn manifest_counts_match_generated_events() -> Result<(), FixtureError> {
        let directory = temp_dir("manifest-counts");
        let generated = generate_fixture(P03Profile::S, &directory)?;
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(generated.manifest_path()).expect("Manifest lesen"))
                .expect("Manifest ist JSON");

        assert_eq!(manifest["schema"], "velin.p03-fixture/1");
        assert_eq!(manifest["profile"], "S");
        assert_eq!(manifest["note_events"], 576);
        assert_eq!(manifest["annotation_counts"]["hairpins"], 8);
        assert_eq!(manifest["annotation_counts"]["slurs"], 8);
        assert_eq!(manifest["annotation_counts"]["rehearsal_marks"], 4);
        assert_eq!(manifest["events_file"], "p03-s.events.tsv");
        assert_eq!(manifest["events_sha256"], generated.events_sha256());
        assert_eq!(manifest["staves"].as_array().expect("Stäbe").len(), 2);
        assert_eq!(manifest["hairpins"].as_array().expect("Gabeln").len(), 8);
        assert_eq!(manifest["slurs"].as_array().expect("Bögen").len(), 8);
        assert_eq!(
            manifest["rehearsal_marks"]
                .as_array()
                .expect("Marken")
                .len(),
            4
        );

        fs::remove_dir_all(directory).expect("Aufräumen");
        Ok(())
    }

    #[test]
    fn summary_contains_all_requested_profiles() -> Result<(), FixtureError> {
        let directory = temp_dir("summary");
        let fixtures = vec![
            generate_fixture(P03Profile::S, &directory)?,
            generate_fixture(P03Profile::M, &directory)?,
        ];
        let summary_path = directory.join("summary.tsv");
        write_summary(&fixtures, &summary_path)?;

        let summary = fs::read_to_string(&summary_path).expect("Summary lesen");
        let lines: Vec<&str> = summary.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("profile\tstaffs\tmeasures"));
        assert!(lines[1].starts_with("S\t2\t32\t"));
        assert!(lines[2].starts_with("M\t16\t256\t"));

        fs::remove_dir_all(directory).expect("Aufräumen");
        Ok(())
    }
}
