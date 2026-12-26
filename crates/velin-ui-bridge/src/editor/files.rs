//! Werkangaben, frühere Fassungen einer Datei und eigene Vorlagen.
use super::*;
use std::path::Path;
use velin_command::SetMetadataCommand;
use velin_model::{Document, Metadata, MetadataField, StaffMeasure, TimeAnchor};

/// Alle Angaben eines Werks, wie das Fenster sie zeigt.
#[derive(Deserialize)]
pub(super) struct Details {
    title: String,
    #[serde(default)]
    subtitle: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    lyricist: String,
    #[serde(default)]
    rights: String,
    /// Eigene Felder als Name und Wert.
    #[serde(default)]
    fields: Vec<(String, String)>,
}
pub(super) fn details(metadata: &Metadata) -> Value {
    let fields = metadata.fields.iter().map(|f| json!([f.name, f.value]));
    json!({
        "title": metadata.title, "subtitle": metadata.subtitle.as_deref().unwrap_or(""),
        "author": metadata.author, "lyricist": metadata.lyricist, "rights": metadata.rights,
        "fields": fields.collect::<Vec<_>>()
    })
}
pub(super) fn describe(session: &mut DocumentSession, wish: &Details) -> Result<()> {
    let clean = |text: &str| text.trim().to_owned();
    let mut fields: Vec<MetadataField> = Vec::new();
    for (name, value) in &wish.fields {
        let (name, value) = (clean(name), clean(value));
        if name.is_empty() && value.is_empty() {
            continue;
        }
        if name.is_empty() {
            return Err("Gib dem Feld einen Namen.".into());
        }
        if fields.iter().any(|f| f.name == name) {
            return Err(format!("Das Feld „{name}“ gibt es schon.").into());
        }
        fields.push(MetadataField { name, value });
    }
    let old = &session.document().metadata;
    let subtitle = clean(&wish.subtitle);
    let new = Metadata {
        title: clean(&wish.title),
        subtitle: Some(subtitle).filter(|s| !s.is_empty()),
        author: clean(&wish.author),
        lyricist: clean(&wish.lyricist),
        rights: clean(&wish.rights),
        language: old.language.clone(),
        fields,
    };
    if new != *old {
        session.execute(Box::new(SetMetadataCommand::new(new)))?;
    }
    Ok(())
}

/// Frühere Fassungen der offenen Datei, die jüngste zuerst.
pub(super) fn versions(file: Option<&Path>) -> Value {
    let list = file.into_iter().flat_map(|path| {
        (1..=velin_format::BACKUPS).filter_map(move |index| {
            let own = velin_format::backup_path(path, index);
            let changed = own.metadata().ok()?.modified().ok()?;
            let seconds = changed.duration_since(std::time::UNIX_EPOCH).ok()?;
            let title = velin_format::read_velin(&own).ok()?.document.metadata.title;
            Some(json!({"index": index, "title": title, "time": seconds.as_secs()}))
        })
    });
    json!({"versions": list.collect::<Vec<_>>()})
}
/// Besetzung, Klänge, Ansichten und Stil von `source` mit den leeren Takten
/// von `frame`. Kennung, Titel und Noten stammen nie aus der Vorlage.
fn blank(source: &Document, frame: &Document) -> Result<Document> {
    let mut doc = Document::new(id()?, frame.metadata.clone());
    doc.metadata.author.clone_from(&source.metadata.author);
    doc.metadata.lyricist.clone_from(&source.metadata.lyricist);
    doc.metadata.rights.clone_from(&source.metadata.rights);
    doc.styles.clone_from(&source.styles);
    doc.style = source.style;
    doc.master_view = source.master_view;
    doc.mixer = source.mixer.clone();
    doc.resources.clone_from(&source.resources);
    let old = &source.scores[0];
    let new = &frame.scores[0];
    let mut score = velin_model::Score::new(old.id(), old.name.clone());
    score.measures.clone_from(&new.measures);
    score.instruments.clone_from(&old.instruments);
    let start = TimeAnchor::measure_start(new.measures[0].id());
    let first = old.measures[0].id();
    for part in &mut score.instruments {
        part.change_lane.clear();
        for staff in &mut part.staves {
            staff
                .clef_track
                .retain(|c| c.anchor.measure_id() == Some(first));
            staff.clef_track.truncate(1);
            for clef in &mut staff.clef_track {
                clef.anchor = start;
            }
            staff.key_track.clear();
            let ids = new.measures.iter().map(velin_model::Measure::id);
            staff.measures = ids.map(StaffMeasure::empty).collect();
        }
    }
    doc.scores.push(score);
    doc.views.clone_from(&source.views);
    for view in &mut doc.views {
        view.local_breaks.clear();
        view.placements.clear();
        view.position_overrides.clear();
        view.excluded.clear();
    }
    doc.validate()?;
    Ok(doc)
}
/// Merkmal einer Vorlage, die ihre Noten mitbringt.
const MUSIC: (&str, &str) = ("velin-vorlage", "musik");
/// Ob eine Datei eine Vorlage mit Musik ist.
fn musical(doc: &Document) -> bool {
    let mut fields = doc.metadata.fields.iter();
    fields.any(|f| (&*f.name, &*f.value) == MUSIC)
}
/// Alles aus `source` außer Kennung, Titel und Dateien.
fn whole(source: &Document, title: &str) -> Result<Document> {
    let mut doc = Document::new(id()?, source.metadata.clone());
    title.clone_into(&mut doc.metadata.title);
    doc.metadata.fields.retain(|f| f.name != MUSIC.0);
    doc.styles.clone_from(&source.styles);
    doc.style = source.style;
    doc.master_view = source.master_view;
    doc.mixer = source.mixer.clone();
    doc.resources.clone_from(&source.resources);
    doc.scores.clone_from(&source.scores);
    doc.views.clone_from(&source.views);
    doc.validate()?;
    Ok(doc)
}
/// Ob diese Vorlage Noten mitbringt.
pub(super) fn brings_music(path: &Path) -> Result<bool> {
    Ok(musical(&velin_format::read_velin(path)?.document))
}
/// Neues Werk aus einer Vorlage. Es kennt weder deren Datei noch Kennung.
pub(super) fn from_template(path: &Path, frame: &Document) -> Result<DocumentSession> {
    let source = velin_format::read_velin(path)?.document;
    let own = match musical(&source) {
        true => whole(&source, &frame.metadata.title)?,
        false => blank(&source, frame)?,
    };
    let mut session = DocumentSession::new(own)?;
    session.mark_saved();
    Ok(session)
}
/// Name, Datei und Instrumente jeder lesbaren Vorlage, nach Namen geordnet.
pub(super) fn templates(folder: &Path) -> Value {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut list: Vec<(String, Value)> = files
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| e == "velin"))
        .filter_map(|path| {
            let doc = velin_format::read_velin(&path).ok()?.document;
            let name = path.file_stem()?.to_string_lossy().into_owned();
            let parts = doc.scores.first()?.instruments.iter();
            let parts: Vec<_> = parts.map(|i| i.long_name.clone()).collect();
            let entry = json!({"name": name, "path": path, "parts": parts, "music": musical(&doc)});
            Some((name.to_lowercase(), entry))
        })
        .collect();
    list.sort_by(|a, b| a.0.cmp(&b.0));
    let list: Vec<_> = list.into_iter().map(|t| t.1).collect();
    json!({"templates": list})
}
impl Editor {
    /// Neues Fenster auf ein Dokument, noch ohne Datei.
    pub(super) fn around(session: DocumentSession, file: Option<(PathBuf, String)>) -> Self {
        Self {
            gaps: view::Gaps::new(),
            held: held::Held::default(),
            layout: Vec::new(),
            book: None,
            demands: velin_layout::Demands::default(),
            lens: lens::Lens::default(),
            ahead: ahead::Ahead::default(),
            ready: None,
            forward: None,
            linear: false,
            transport: Transport::default(),
            live: None,
            taken: None,
            audition: RefCell::default(),
            harmony: RefCell::default(),
            knock: RefCell::default(),
            saving: None,
            practice: RefCell::default(),
            unfold: Default::default(),
            desk: RefCell::new(Arc::new(velin_audio::Desk::new(&[[1.; 2]]))),
            link: view::Link::default(),
            bank: None,
            fonts: RefCell::default(),
            hall: false,
            recorded: false,
            strings: Vec::new(),
            session,
            file,
            recovery: None,
        }
    }
    /// Holt eine frühere Fassung zurück. Erst das nächste Speichern ersetzt
    /// die Datei, die dabei selbst zur früheren Fassung wird.
    pub(super) fn restore(&mut self, index: usize) -> Result<()> {
        let missing = "Diese Fassung gibt es nicht.";
        let (path, _) = self.file.clone().ok_or(missing)?;
        if !(1..=velin_format::BACKUPS).contains(&index) {
            return Err(missing.into());
        }
        let loaded = velin_format::read_velin(&velin_format::backup_path(&path, index))?;
        let hash = velin_format::file_sha256(&path)?;
        let session = DocumentSession::from_recovered(loaded.document, loaded.revision)?;
        let mut candidate = Self::around(session, Some((path, hash)));
        candidate.snapshot()?;
        self.replace(candidate);
        Ok(())
    }
    /// Sichert die Besetzung als Vorlage, ein gleicher Name wird ersetzt.
    pub(super) fn template(&self, path: &Path, music: bool) -> Result<()> {
        let frame = Self::create(4, "4/4", "Ohne Titel", &["piano".to_owned()])?;
        let doc = if music {
            let source = self.session.document();
            let mut doc = whole(source, &source.metadata.title)?;
            let (name, value) = (MUSIC.0.to_owned(), MUSIC.1.to_owned());
            doc.metadata.fields.push(MetadataField { name, value });
            doc
        } else {
            blank(self.session.document(), frame.session.document())?
        };
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let revision = frame.session.revision();
        // Eine Vorlage hat keine früheren Fassungen neben sich.
        if path.exists() {
            let hash = velin_format::file_sha256(path)?;
            velin_format::save_velin(&doc, revision, path, Some(&hash))?;
            for index in 1..=velin_format::BACKUPS {
                let _ = std::fs::remove_file(velin_format::backup_path(path, index));
            }
        } else {
            velin_format::create_velin(&doc, revision, path)?;
        }
        Ok(())
    }
}
