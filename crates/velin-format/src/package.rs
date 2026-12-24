//! Native Vélin-Pakete als Ordner oder ZIP64-Container.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use velin_document::Revision;
use velin_model::{
    Document, Event, Mark, Measure, Metadata, Mixer, ObjectId, Resource, SchemaVersion, Score,
    ScoreView, Style, Tuplet,
};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::error::FormatError;
use crate::json::{decode, encode, sha256_hex};

/// Formatname im Manifest.
pub const FORMAT_NAME: &str = "Vélin";
/// Derzeit unterstützte Formatversion.
pub const FORMAT_VERSION: &str = "1.0";
/// Maximale Takte pro Musikblock.
pub const MEASURES_PER_BLOCK: usize = 32;

const MANIFEST_PATH: &str = "manifest.json";
const SCORE_PATH: &str = "score.json";
const MIXER_PATH: &str = "mixer.json";

static NEXT_TEMPORARY: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize, Deserialize)]
struct Manifest {
    format: String,
    version: String,
    document_id: ObjectId,
    #[serde(with = "velin_model::serde_u64")]
    revision: u64,
    required_features: Vec<String>,
    score_order: Vec<ObjectId>,
    files: Vec<ManifestFile>,
}

#[derive(Serialize, Deserialize)]
struct ManifestFile {
    path: String,
    #[serde(with = "velin_model::serde_u64")]
    length: u64,
    sha256: String,
}

#[derive(Serialize, Deserialize)]
struct ScoreFile {
    id: ObjectId,
    schema: SchemaVersion,
    metadata: Metadata,
    style: Option<ObjectId>,
    style_ids: Vec<ObjectId>,
    master_view: Option<ObjectId>,
    view_ids: Vec<ObjectId>,
    scores: Vec<Score>,
    resources: Vec<Resource>,
}

#[derive(Serialize, Deserialize)]
struct MusicChunk {
    score_id: ObjectId,
    chunk_index: u32,
    first_measure_id: ObjectId,
    measure_ids: Vec<ObjectId>,
    staff_events: Vec<StaffEvents>,
    tuplets: Vec<Tuplet>,
    marks: Vec<Mark>,
}

#[derive(Serialize, Deserialize)]
struct StaffEvents {
    staff_id: ObjectId,
    measures: Vec<MeasureEvents>,
}

#[derive(Serialize, Deserialize)]
struct MeasureEvents {
    measure_id: ObjectId,
    voices: [Vec<Event>; 4],
}

/// Ein gelesenes Dokument samt Revisionsnummer.
#[derive(Clone, Debug)]
pub struct LoadedDocument {
    /// Geprüfter Dokumentstand.
    pub document: Document,
    /// Revisionsnummer aus dem Manifest.
    pub revision: Revision,
}

/// Ergebnis einer erfolgreichen Dateisicherung.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SaveReport {
    /// Geschriebene Revision.
    pub revision: Revision,
    /// SHA-256 der geschriebenen `.velin`-Datei.
    pub sha256: String,
    /// Pfad der älteren Sicherung, sofern eine frühere Fassung existierte.
    pub backup: Option<PathBuf>,
}

/// Schreibt ein Dokument als atomar ersetzte `.velin`-ZIP-Datei.
///
/// Vor dem Ersetzen wird die neue Datei erneut gelesen und validiert. Eine
/// frühere Fassung wird in die rotierende Sicherungskette verschoben.
///
/// # Errors
///
/// Liefert Format-, Validierungs- oder Dateisystemfehler.
pub fn write_velin(
    document: &Document,
    revision: Revision,
    path: &Path,
) -> Result<(), FormatError> {
    save_velin(document, revision, path, None).map(|_| ())
}

/// Schreibt ein Dokument mit Prüfung der erwarteten Vorfassung.
///
/// Ist `expected_sha256` gesetzt, wird nur gespeichert, wenn die vorhandene
/// Datei exakt diese Prüfsumme hat. Eine veränderte Fremdfassung wird nicht
/// überschrieben. Die neue Datei wird vor dem Ersetzen erneut gelesen und
/// validiert; die alte Datei bleibt bis zum erfolgreichen Austausch und
/// zusätzlich in der rotierenden Sicherung erhalten.
///
/// # Errors
///
/// Liefert [`FormatError::ConcurrentModification`], wenn die erwartete
/// Vorfassung fehlt oder abweicht, sowie Format- und Dateisystemfehler.
pub fn save_velin(
    document: &Document,
    revision: Revision,
    path: &Path,
    expected_sha256: Option<&str>,
) -> Result<SaveReport, FormatError> {
    let existing_sha256 = if path.exists() {
        Some(file_sha256(path)?)
    } else {
        None
    };
    if let Some(expected) = expected_sha256
        && existing_sha256.as_deref() != Some(expected)
    {
        return Err(FormatError::ConcurrentModification(
            path.display().to_string(),
        ));
    }

    let entries = build_entries(document, revision)?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    if let Some(parent) = parent {
        fs::create_dir_all(parent)?;
    }
    let temporary = create_temporary_file(path)?;
    let result = (|| -> Result<_, FormatError> {
        write_zip_package(&entries, &temporary)?;
        read_velin(&temporary)?;
        step()?;
        let sha256 = file_sha256(&temporary)?;
        let backup = backup_existing(path, existing_sha256.as_deref())?;
        step()?;
        fs::rename(&temporary, path)?;
        Ok((sha256, backup))
    })();
    let (sha256, backup) = match result {
        Ok(saved) => saved,
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            return Err(error);
        }
    };
    // Ab hier ist die neue Fassung veröffentlicht.
    let _ = sync_parent_directory(path);
    Ok(SaveReport {
        revision,
        sha256,
        backup,
    })
}

/// Legt ein neues `.velin`-Paket an, ohne ein vorhandenes Ziel zu ersetzen.
///
/// Die Paketdatei wird zunächst als vollständig geprüfte temporäre Datei im
/// Zielordner erzeugt und erst danach über einen exklusiven Hardlink unter
/// dem Zielnamen veröffentlicht. Existiert das Ziel bereits, bleibt es
/// unverändert und der Aufruf liefert [`FormatError::TargetExists`].
///
/// # Errors
///
/// Liefert Format-, Validierungs- oder Dateisystemfehler.
pub fn create_velin(
    document: &Document,
    revision: Revision,
    path: &Path,
) -> Result<SaveReport, FormatError> {
    if path.exists() {
        return Err(FormatError::TargetExists(path.display().to_string()));
    }
    let entries = build_entries(document, revision)?;
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    if let Some(parent) = parent {
        fs::create_dir_all(parent)?;
    }
    let temporary = create_temporary_file(path)?;
    let result = (|| -> Result<(), FormatError> {
        write_zip_package(&entries, &temporary)?;
        read_velin(&temporary)?;
        Ok(())
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    let sha256 = file_sha256(&temporary)?;
    match fs::hard_link(&temporary, path) {
        Ok(()) => {
            // Der Zielname ist veröffentlicht; ein verbleibender Temp-Name
            // würde die gültige Datei nicht verändern.
            let _ = fs::remove_file(&temporary);
            sync_parent_directory(path)?;
            Ok(SaveReport {
                revision,
                sha256,
                backup: None,
            })
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let _ = fs::remove_file(&temporary);
            Err(FormatError::TargetExists(path.display().to_string()))
        }
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            Err(error.into())
        }
    }
}

/// Gibt die SHA-256-Prüfsumme einer vorhandenen Datei zurück.
///
/// # Errors
///
/// Liefert Dateisystemfehler.
pub fn file_sha256(path: &Path) -> Result<String, FormatError> {
    Ok(sha256_hex(&fs::read(path)?))
}

fn write_zip_package(entries: &BTreeMap<String, Vec<u8>>, path: &Path) -> Result<(), FormatError> {
    let file = OpenOptions::new().write(true).create_new(true).open(path)?;
    let mut archive = ZipWriter::new(file);
    for (name, bytes) in entries {
        if !package_path_is_safe(name) {
            return Err(FormatError::invalid("unsicherer Paketpfad"));
        }
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Deflated)
            .compression_level(Some(3))
            .large_file(true);
        archive.start_file(name.as_str(), options)?;
        archive.write_all(bytes)?;
        step()?;
    }
    let file = archive.finish()?;
    step()?;
    file.sync_all()?;
    Ok(())
}

/// Schreibschritt. Im Test bricht hier wahlweise ein Fehler oder ein Absturz
/// den Vorgang ab, sonst ist der Aufruf wirkungslos.
#[cfg(not(test))]
#[inline(always)]
const fn step() -> Result<(), FormatError> {
    Ok(())
}
#[cfg(test)]
use fault::step;

#[cfg(test)]
mod fault {
    use super::FormatError;
    use std::cell::Cell;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Fault {
        DiskFull,
        Crash,
    }
    thread_local! {
        pub static NEXT: Cell<Option<(u32, Fault)>> = const { Cell::new(None) };
    }
    pub fn step() -> Result<(), FormatError> {
        match NEXT.get() {
            Some((0, fault)) => {
                NEXT.set(None);
                assert!(fault != Fault::Crash, "simulierter Absturz");
                Err(std::io::Error::from(std::io::ErrorKind::StorageFull).into())
            }
            Some((n, fault)) => {
                NEXT.set(Some((n - 1, fault)));
                Ok(())
            }
            None => Ok(()),
        }
    }
}

fn backup_existing(path: &Path, expected: Option<&str>) -> Result<Option<PathBuf>, FormatError> {
    if !path.exists() {
        return Ok(None);
    }
    let bytes = fs::read(path)?;
    if expected != Some(sha256_hex(&bytes).as_str()) {
        return Err(FormatError::ConcurrentModification(
            path.display().to_string(),
        ));
    }
    let temporary_backup = create_temporary_file(path)?;
    let result = (|| -> Result<PathBuf, FormatError> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary_backup)?;
        step()?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        step()?;

        let backups = (1..=BACKUPS)
            .map(|index| backup_path(path, index))
            .collect::<Vec<_>>();
        if backups[4].exists() {
            fs::remove_file(&backups[4])?;
        }
        for index in (1..5).rev() {
            if backups[index - 1].exists() {
                fs::rename(&backups[index - 1], &backups[index])?;
                step()?;
            }
        }
        fs::rename(&temporary_backup, &backups[0])?;
        Ok(backups[0].clone())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary_backup);
    }
    result.map(Some)
}

/// So viele frühere Fassungen bleiben neben der Datei erhalten.
pub const BACKUPS: usize = 5;

/// Pfad einer früheren Fassung, 1 nennt die jüngste.
#[must_use]
pub fn backup_path(path: &Path, index: usize) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_default();
    name.push(format!(".bak{index}"));
    path.with_file_name(name)
}

fn sync_parent_directory(path: &Path) -> Result<(), FormatError> {
    #[cfg(unix)]
    {
        if let Some(parent) = path.parent() {
            let parent = if parent.as_os_str().is_empty() {
                Path::new(".")
            } else {
                parent
            };
            File::open(parent)?.sync_all()?;
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
    Ok(())
}

/// Liest ein `.velin`-ZIP-Paket.
///
/// # Errors
///
/// Liefert Fehler bei beschädigten Containern, Prüfsummen oder
/// nicht unterstützten Pflichtmerkmalen.
pub fn read_velin(path: &Path) -> Result<LoadedDocument, FormatError> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut names = HashSet::new();
    let mut entries = BTreeMap::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name().to_owned();
        if !package_path_is_safe(&name) {
            return Err(FormatError::invalid("unsicherer Pfad im ZIP-Paket"));
        }
        if !names.insert(name.clone()) {
            return Err(FormatError::invalid(format!(
                "doppelter ZIP-Eintrag: {name}"
            )));
        }
        if entry.is_dir() {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        entries.insert(name, bytes);
    }
    assemble_document(&entries)
}

/// Schreibt ein Dokument als neuen Ordner im nativen Paketformat.
///
/// Der Ordner wird zunächst vollständig in einem temporären Nachbarordner
/// angelegt und erst danach umbenannt. Eine bestehende Zielstruktur wird
/// nicht überschrieben.
///
/// # Errors
///
/// Liefert Format-, Validierungs- oder Dateisystemfehler.
pub fn write_folder(
    document: &Document,
    revision: Revision,
    directory: &Path,
) -> Result<(), FormatError> {
    if directory.exists() {
        return Err(FormatError::TargetExists(directory.display().to_string()));
    }
    let entries = build_entries(document, revision)?;
    let parent = directory
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    if let Some(parent) = parent {
        fs::create_dir_all(parent)?;
    }
    let staging = create_temporary_directory(directory)?;
    let result = (|| -> Result<(), FormatError> {
        for (name, bytes) in &entries {
            if !package_path_is_safe(name) {
                return Err(FormatError::invalid("unsicherer Paketpfad"));
            }
            write_folder_entry(&staging, name, bytes)?;
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
        return result;
    }
    if let Err(error) = fs::rename(&staging, directory) {
        let _ = fs::remove_dir_all(&staging);
        return Err(error.into());
    }
    Ok(())
}

/// Liest ein Dokument aus einem Ordner im nativen Paketformat.
///
/// # Errors
///
/// Liefert Fehler bei fehlenden, beschädigten oder nicht unterstützten
/// Dateien und Merkmalen.
pub fn read_folder(directory: &Path) -> Result<LoadedDocument, FormatError> {
    let manifest_bytes = fs::read(directory.join(MANIFEST_PATH))?;
    let manifest: Manifest = decode(&manifest_bytes)?;
    let mut entries = BTreeMap::new();
    entries.insert(MANIFEST_PATH.to_owned(), manifest_bytes);
    for file in &manifest.files {
        if !package_path_is_safe(&file.path) {
            return Err(FormatError::invalid(format!(
                "unsicherer Manifestpfad: {}",
                file.path
            )));
        }
        let bytes = fs::read(join_package_path(directory, &file.path))?;
        entries.insert(file.path.clone(), bytes);
    }
    assemble_document(&entries)
}

fn build_entries(
    document: &Document,
    revision: Revision,
) -> Result<BTreeMap<String, Vec<u8>>, FormatError> {
    document.validate()?;
    let mut entries = BTreeMap::new();
    let mut skeleton_scores = Vec::with_capacity(document.scores.len());
    let mut score_order = Vec::with_capacity(document.scores.len());

    for score in &document.scores {
        score_order.push(score.id());
        skeleton_scores.push(skeleton_score(score));
        for (chunk_index, measures) in score.measures.chunks(MEASURES_PER_BLOCK).enumerate() {
            let chunk = build_chunk(score, chunk_index, measures)?;
            entries.insert(
                music_path(score.id(), chunk.first_measure_id),
                encode(&chunk)?,
            );
        }
    }

    let score_file = ScoreFile {
        id: document.id(),
        schema: document.schema,
        metadata: document.metadata.clone(),
        style: document.style,
        style_ids: document.styles.iter().map(Style::id).collect(),
        master_view: document.master_view,
        view_ids: document.views.iter().map(ScoreView::id).collect(),
        scores: skeleton_scores,
        resources: document.resources.iter().map(without_bytes).collect(),
    };
    for resource in &document.resources {
        if let Some(content) = &resource.content {
            entries.insert(
                media_path(resource.id(), &content.bytes),
                content.bytes.to_vec(),
            );
        }
    }
    entries.insert(SCORE_PATH.to_owned(), encode(&score_file)?);
    entries.insert(MIXER_PATH.to_owned(), encode(&document.mixer)?);
    for style in &document.styles {
        entries.insert(style_path(style.id()), encode(style)?);
    }
    for view in &document.views {
        entries.insert(view_path(view.id()), encode(view)?);
    }

    let mut files = Vec::with_capacity(entries.len());
    for (path, bytes) in &entries {
        files.push(ManifestFile {
            path: path.clone(),
            length: u64::try_from(bytes.len())
                .map_err(|_| FormatError::invalid("Datei ist zu groß"))?,
            sha256: sha256_hex(bytes),
        });
    }
    let manifest = Manifest {
        format: FORMAT_NAME.to_owned(),
        version: FORMAT_VERSION.to_owned(),
        document_id: document.id(),
        revision: revision.get(),
        required_features: Vec::new(),
        score_order,
        files,
    };
    entries.insert(MANIFEST_PATH.to_owned(), encode(&manifest)?);
    Ok(entries)
}

fn skeleton_score(score: &Score) -> Score {
    let mut skeleton = score.clone();
    for instrument in &mut skeleton.instruments {
        for staff in &mut instrument.staves {
            for staff_measure in &mut staff.measures {
                for events in &mut staff_measure.voices.voices {
                    events.clear();
                }
            }
        }
    }
    skeleton.tuplets.clear();
    skeleton.marks.clear();
    skeleton
}

fn build_chunk(
    score: &Score,
    chunk_index: usize,
    measures: &[Measure],
) -> Result<MusicChunk, FormatError> {
    let start_index = chunk_index
        .checked_mul(MEASURES_PER_BLOCK)
        .ok_or_else(|| FormatError::invalid("Blockindex läuft über"))?;
    let first_measure_id = measures
        .first()
        .ok_or_else(|| FormatError::invalid("leerer Musikblock"))?
        .id();
    let measure_ids = measures.iter().map(Measure::id).collect::<Vec<_>>();
    let mut staff_events = Vec::new();
    for instrument in &score.instruments {
        for staff in &instrument.staves {
            let mut events_by_measure = Vec::with_capacity(measures.len());
            for (offset, measure) in measures.iter().enumerate() {
                let staff_measure = staff
                    .measures
                    .get(start_index + offset)
                    .ok_or_else(|| FormatError::invalid("Zeilen-Taktspur ist zu kurz"))?;
                if staff_measure.measure_id != measure.id() {
                    return Err(FormatError::invalid("Zeilen-Taktspur ist versetzt"));
                }
                events_by_measure.push(MeasureEvents {
                    measure_id: measure.id(),
                    voices: staff_measure.voices.voices.clone(),
                });
            }
            staff_events.push(StaffEvents {
                staff_id: staff.id(),
                measures: events_by_measure,
            });
        }
    }
    let chunks = u32::try_from(chunk_index)
        .map_err(|_| FormatError::invalid("Blockindex ist nicht darstellbar"))?;
    let (tuplets, marks) = if chunk_index == 0 {
        (score.tuplets.clone(), score.marks.clone())
    } else {
        (Vec::new(), Vec::new())
    };
    Ok(MusicChunk {
        score_id: score.id(),
        chunk_index: chunks,
        first_measure_id,
        measure_ids,
        staff_events,
        tuplets,
        marks,
    })
}

fn assemble_document(entries: &BTreeMap<String, Vec<u8>>) -> Result<LoadedDocument, FormatError> {
    let manifest_bytes = entries
        .get(MANIFEST_PATH)
        .ok_or_else(|| FormatError::MissingEntry(MANIFEST_PATH.to_owned()))?;
    let manifest: Manifest = decode(manifest_bytes)?;
    if manifest.format != FORMAT_NAME {
        return Err(FormatError::invalid("Formatname im Manifest ist fremd"));
    }
    if manifest.version != FORMAT_VERSION {
        return Err(FormatError::UnsupportedVersion(manifest.version));
    }
    if let Some(feature) = manifest.required_features.first() {
        return Err(FormatError::UnsupportedFeature(feature.clone()));
    }

    let mut manifest_paths = HashSet::new();
    for file in &manifest.files {
        if !manifest_paths.insert(file.path.as_str()) {
            return Err(FormatError::invalid(format!(
                "doppelter Manifestpfad: {}",
                file.path
            )));
        }
        let bytes = entries
            .get(&file.path)
            .ok_or_else(|| FormatError::MissingEntry(file.path.clone()))?;
        if u64::try_from(bytes.len()).ok() != Some(file.length) {
            return Err(FormatError::LengthMismatch {
                path: file.path.clone(),
            });
        }
        if sha256_hex(bytes) != file.sha256 {
            return Err(FormatError::ChecksumMismatch {
                path: file.path.clone(),
            });
        }
    }

    let score_bytes = entries
        .get(SCORE_PATH)
        .ok_or_else(|| FormatError::MissingEntry(SCORE_PATH.to_owned()))?;
    let score_file: ScoreFile = decode(score_bytes)?;
    if score_file.id != manifest.document_id {
        return Err(FormatError::invalid(
            "Dokument-ID im Manifest und in score.json stimmen nicht überein",
        ));
    }
    if score_file.scores.iter().map(Score::id).collect::<Vec<_>>() != manifest.score_order {
        return Err(FormatError::invalid(
            "Satzreihenfolge im Manifest und in score.json stimmt nicht überein",
        ));
    }

    let mut styles = Vec::with_capacity(score_file.style_ids.len());
    for id in &score_file.style_ids {
        let path = style_path(*id);
        let bytes = entries
            .get(&path)
            .ok_or_else(|| FormatError::MissingEntry(path.clone()))?;
        let style: Style = decode(bytes)?;
        if style.id() != *id {
            return Err(FormatError::invalid("Stil-ID stimmt nicht zum Dateinamen"));
        }
        styles.push(style);
    }
    let mut views = Vec::with_capacity(score_file.view_ids.len());
    for id in &score_file.view_ids {
        let path = view_path(*id);
        let bytes = entries
            .get(&path)
            .ok_or_else(|| FormatError::MissingEntry(path.clone()))?;
        let view: ScoreView = decode(bytes)?;
        if view.id() != *id {
            return Err(FormatError::invalid("Sicht-ID stimmt nicht zum Dateinamen"));
        }
        views.push(view);
    }
    let mixer_bytes = entries
        .get(MIXER_PATH)
        .ok_or_else(|| FormatError::MissingEntry(MIXER_PATH.to_owned()))?;
    let mixer: Mixer = decode(mixer_bytes)?;

    let mut scores = score_file.scores;
    let mut chunks = HashMap::new();
    for file in &manifest.files {
        if let Some(name) = file.path.strip_prefix("music/") {
            let _ = name;
            let bytes = entries
                .get(&file.path)
                .ok_or_else(|| FormatError::MissingEntry(file.path.clone()))?;
            let chunk: MusicChunk = decode(bytes)?;
            if chunks.insert(file.path.clone(), chunk).is_some() {
                return Err(FormatError::invalid("Musikblock kommt mehrfach vor"));
            }
        }
    }

    for score in &mut scores {
        let expected_chunks = score.measures.len().div_ceil(MEASURES_PER_BLOCK);
        for chunk_index in 0..expected_chunks {
            let start = chunk_index * MEASURES_PER_BLOCK;
            let end = (start + MEASURES_PER_BLOCK).min(score.measures.len());
            let expected_measures = &score.measures[start..end];
            let first_measure_id = expected_measures
                .first()
                .ok_or_else(|| FormatError::invalid("leerer Musikblock"))?
                .id();
            let path = music_path(score.id(), first_measure_id);
            let chunk = chunks
                .remove(&path)
                .ok_or_else(|| FormatError::MissingEntry(path.clone()))?;
            let expected_measure_ids = expected_measures
                .iter()
                .map(Measure::id)
                .collect::<Vec<_>>();
            apply_chunk(
                score,
                chunk,
                chunk_index,
                start,
                first_measure_id,
                &expected_measure_ids,
            )?;
        }
    }
    if !chunks.is_empty() {
        return Err(FormatError::invalid(
            "Musikblock konnte keinem Satz und Taktbereich zugeordnet werden",
        ));
    }

    let mut document = Document::new(score_file.id, score_file.metadata);
    document.schema = score_file.schema;
    document.styles = styles;
    document.style = score_file.style;
    document.master_view = score_file.master_view;
    document.scores = scores;
    document.views = views;
    document.mixer = mixer;
    document.resources = score_file.resources;
    for resource in &mut document.resources {
        let id = resource.id();
        if let Some(content) = &mut resource.content {
            let own = MEDIA_KINDS.map(|kind| format!("media/{id}.{kind}"));
            let bytes = own.iter().find_map(|path| entries.get(path));
            let bytes = bytes.ok_or_else(|| FormatError::MissingEntry(own[0].clone()))?;
            content.bytes = bytes.as_slice().into();
        }
    }
    document.validate()?;
    Ok(LoadedDocument {
        document,
        revision: Revision::new(manifest.revision),
    })
}

fn apply_chunk(
    score: &mut Score,
    chunk: MusicChunk,
    chunk_index: usize,
    start: usize,
    first_measure_id: ObjectId,
    expected_measure_ids: &[ObjectId],
) -> Result<(), FormatError> {
    if chunk.score_id != score.id()
        || chunk.chunk_index != u32::try_from(chunk_index).unwrap_or(u32::MAX)
        || chunk.first_measure_id != first_measure_id
        || chunk.measure_ids != expected_measure_ids
    {
        return Err(FormatError::invalid("Musikblock passt nicht zum Satz"));
    }
    let staff_count = score
        .instruments
        .iter()
        .map(|instrument| instrument.staves.len())
        .sum::<usize>();
    if chunk.staff_events.len() != staff_count {
        return Err(FormatError::invalid("Musikblock enthält nicht alle Zeilen"));
    }
    let mut seen_staves = HashSet::new();
    for staff_events in chunk.staff_events {
        if !seen_staves.insert(staff_events.staff_id) {
            return Err(FormatError::invalid(
                "Zeile kommt im Musikblock mehrfach vor",
            ));
        }
        let staff = score
            .instruments
            .iter_mut()
            .flat_map(|instrument| instrument.staves.iter_mut())
            .find(|staff| staff.id() == staff_events.staff_id)
            .ok_or_else(|| FormatError::invalid("Unbekannte Zeile im Musikblock"))?;
        if staff_events.measures.len() != expected_measure_ids.len() {
            return Err(FormatError::invalid(
                "Zeile enthält nicht alle Takte des Musikblocks",
            ));
        }
        let mut seen_measures = HashSet::new();
        for measure_events in staff_events.measures {
            if !seen_measures.insert(measure_events.measure_id) {
                return Err(FormatError::invalid(
                    "Takt kommt im Musikblock mehrfach vor",
                ));
            }
            let local_index = expected_measure_ids
                .iter()
                .position(|id| *id == measure_events.measure_id)
                .ok_or_else(|| FormatError::invalid("Takt gehört nicht zum Musikblock"))?;
            let staff_measure = staff
                .measures
                .get_mut(start + local_index)
                .ok_or_else(|| FormatError::invalid("Zeilen-Taktspur ist zu kurz"))?;
            if staff_measure.measure_id != measure_events.measure_id {
                return Err(FormatError::invalid("Zeilen-Taktspur ist versetzt"));
            }
            if staff_measure
                .voices
                .voices
                .iter()
                .any(|events| !events.is_empty())
            {
                return Err(FormatError::invalid("Skelett enthält bereits Ereignisse"));
            }
            staff_measure.voices.voices = measure_events.voices;
        }
        if seen_measures.len() != expected_measure_ids.len() {
            return Err(FormatError::invalid(
                "Zeile enthält nicht alle Takte des Musikblocks",
            ));
        }
    }

    if chunk_index == 0 {
        if !score.tuplets.is_empty() || !score.marks.is_empty() {
            return Err(FormatError::invalid(
                "Startblock würde vorhandene globale Objekte überschreiben",
            ));
        }
        score.tuplets = chunk.tuplets;
        score.marks = chunk.marks;
    } else if !chunk.tuplets.is_empty() || !chunk.marks.is_empty() {
        return Err(FormatError::invalid(
            "Globale Objekte dürfen nur im Startblock liegen",
        ));
    }
    Ok(())
}

fn style_path(id: ObjectId) -> String {
    format!("styles/{id}.json")
}

fn view_path(id: ObjectId) -> String {
    format!("views/{id}.json")
}

const MEDIA_KINDS: [&str; 3] = ["png", "jpg", "svg"];
/// Bilder liegen unverändert im Paket, die Endung folgt ihrem Inhalt.
fn media_path(id: ObjectId, bytes: &[u8]) -> String {
    let kind = match bytes {
        [0x89, ..] => MEDIA_KINDS[0],
        [0xff, ..] => MEDIA_KINDS[1],
        _ => MEDIA_KINDS[2],
    };
    format!("media/{id}.{kind}")
}
/// Verzeichniseintrag ohne die Bytes, die als eigene Datei folgen.
fn without_bytes(resource: &Resource) -> Resource {
    let mut own = resource.clone();
    if let Some(content) = &mut own.content {
        content.bytes = std::sync::Arc::default();
    }
    own
}

fn music_path(score_id: ObjectId, first_measure_id: ObjectId) -> String {
    format!("music/{score_id}/{first_measure_id}.json")
}

fn package_path_is_safe(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && path
            .split('/')
            .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

fn join_package_path(base: &Path, package_path: &str) -> PathBuf {
    package_path
        .split('/')
        .fold(base.to_path_buf(), |path, segment| path.join(segment))
}

fn write_folder_entry(base: &Path, package_path: &str, bytes: &[u8]) -> Result<(), FormatError> {
    let target = join_package_path(base, package_path);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(target, bytes)?;
    Ok(())
}

fn create_temporary_file(target: &Path) -> Result<PathBuf, FormatError> {
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("velin");
    loop {
        let counter = NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".{name}.{}.{counter}.tmp", std::process::id()));
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
}

fn create_temporary_directory(target: &Path) -> Result<PathBuf, FormatError> {
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("velin");
    loop {
        let counter = NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".{name}.{}.{counter}.tmp", std::process::id()));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fault::{Fault, NEXT};
    use super::*;
    use velin_model::*;
    use velin_time::Rational64;

    fn titled(id: ObjectId, title: &str) -> Document {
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
        let mut piano =
            Instrument::new(new_id(), "piano", "Klavier", "Kl.", Transposition::IDENTITY);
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

    #[test]
    fn every_interrupted_write_step_keeps_a_complete_version() {
        let directory = std::env::temp_dir().join(format!("velin-{}", ObjectId::new_v4().unwrap()));
        let path = directory.join("Stück.velin");
        let id = ObjectId::new_v4().unwrap();
        let title = |path: &Path| read_velin(path).unwrap().document.metadata.title;
        let mut saved = "0".to_owned();
        let mut hash = create_velin(&titled(id, &saved), Revision::INITIAL, &path)
            .unwrap()
            .sha256;
        // Mehrere Sicherungen, damit auch die Rotation durchlaufen wird.
        for n in 1..=6 {
            saved = n.to_string();
            hash = save_velin(&titled(id, &saved), Revision::new(n), &path, Some(&hash))
                .unwrap()
                .sha256;
        }
        let mut revision = 6;
        for fault in [Fault::DiskFull, Fault::Crash] {
            let mut failures = 0;
            loop {
                revision += 1;
                let next = titled(id, &revision.to_string());
                NEXT.set(Some((failures, fault)));
                let result = std::panic::catch_unwind(|| {
                    save_velin(&next, Revision::new(revision), &path, Some(&hash))
                });
                let finished = NEXT.take().is_some();
                if finished {
                    saved = revision.to_string();
                    hash = result.unwrap().unwrap().sha256;
                    assert_eq!(title(&path), saved);
                    break;
                }
                assert_eq!(result.is_err(), fault == Fault::Crash);
                assert_eq!(title(&path), saved, "{fault:?} nach Schritt {failures}");
                assert_eq!(file_sha256(&path).unwrap(), hash);
                for index in 1..=5 {
                    let backup = backup_path(&path, index);
                    assert!(!backup.exists() || read_velin(&backup).is_ok());
                }
                failures += 1;
            }
            assert!(failures >= 10, "nur {failures} Schritte geprüft");
            let leftovers = fs::read_dir(&directory)
                .unwrap()
                .filter(|e| e.as_ref().unwrap().path().extension() == Some("tmp".as_ref()))
                .count();
            if fault == Fault::DiskFull {
                assert_eq!(leftovers, 0);
            }
        }
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn a_foreign_change_during_saving_is_not_replaced() {
        let path = std::env::temp_dir().join(format!("{}.velin", ObjectId::new_v4().unwrap()));
        fs::write(&path, b"fremd").unwrap();
        assert!(matches!(
            backup_existing(&path, Some("andere")),
            Err(FormatError::ConcurrentModification(_))
        ));
        assert_eq!(fs::read(&path).unwrap(), b"fremd");
        fs::remove_file(path).unwrap();
    }
}
