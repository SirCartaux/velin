//! Dateien von MuseScore: das Archiv `mscz`, die einzelne Datei `mscx` und der
//! Ordner, in dem sie mit Stil und Bildern liegt.
use crate::xml::{Node, limited, parse, text};
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

const BROKEN: &str = "Das MuseScore-Archiv ist beschädigt.";
const STYLE: &str = "score_style.mss";
/// Texte stehen samt Auszeichnung als ein Stück im Baum.
const TEXTS: [&str; 5] = ["text", "beginText", "continueText", "endText", "name"];

/// Eine gelesene Partitur mit allem, worauf sie verweist.
#[derive(Clone, Debug, Default)]
pub struct Muse {
    /// Wurzel der Partitur.
    pub score: Node,
    /// Eigene Stildatei neuerer Fassungen.
    pub style: Option<Node>,
    /// Dateiname und Inhalt der Bilder.
    pub pictures: Vec<(String, Vec<u8>)>,
    /// Ob eigene Auszüge dabei sind.
    pub excerpts: bool,
}

/// Macht aus Auszeichnungen in Texten gewöhnliche Zeichen.
fn literal(source: &str) -> String {
    let mut out = String::with_capacity(source.len() + source.len() / 16);
    let mut rest = source;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let name = TEXTS.into_iter().find(|t| {
            let own = rest[1..].strip_prefix(t);
            own.is_some_and(|r| r.starts_with('>'))
        });
        let found = name.and_then(|name| {
            let start = name.len() + 2;
            let end = rest.find(&format!("</{name}>"))?;
            Some((start, end))
        });
        if let Some((start, end)) = found {
            out.push_str(&rest[..start]);
            let own = rest[start..end].replace('&', "&amp;");
            out.push_str(&own.replace('<', "&lt;").replace('>', "&gt;"));
            rest = &rest[end..];
        }
        out.push_str(&rest[..1]);
        rest = &rest[1..];
    }
    out + rest
}
fn tree(bytes: Vec<u8>) -> Result<Node, String> {
    parse(&literal(text(bytes)?.trim_start_matches('\u{feff}')))
}
/// Bild nach seiner Endung.
fn picture(name: &str) -> bool {
    let kind = Path::new(name).extension().unwrap_or_default();
    ["png", "jpg", "jpeg", "svg"]
        .iter()
        .any(|k| kind.eq_ignore_ascii_case(k))
}
fn last(name: &str) -> String {
    let own = Path::new(name).file_name().unwrap_or_default();
    own.to_string_lossy().into_owned()
}
/// Die Partitur eines entpackten Ordners.
#[must_use]
pub fn unpacked(folder: &Path) -> Option<PathBuf> {
    let files = std::fs::read_dir(folder).ok()?.flatten().map(|f| f.path());
    let own = files.filter(|p| {
        p.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("mscx"))
    });
    own.min()
}
/// Ob die Endung zu MuseScore gehört.
#[must_use]
pub fn is_muse(path: &Path) -> bool {
    let kind = path.extension().unwrap_or_default();
    kind.eq_ignore_ascii_case("mscz") || kind.eq_ignore_ascii_case("mscx")
}

/// Liest `mscz` oder `mscx` samt Stil und Bildern daneben.
///
/// # Errors
///
/// Liefert eine Beschreibung, wenn Datei oder Archiv nicht lesbar sind.
pub fn read_muse(path: &Path) -> Result<Muse, String> {
    let open = |path: &Path| {
        let file = std::fs::File::open(path);
        limited(file.map_err(|e| format!("Die Datei ist nicht lesbar: {e}"))?)
    };
    let bytes = open(path)?;
    if !bytes.starts_with(b"PK") {
        let folder = path.parent().unwrap_or(Path::new("."));
        let style = open(&folder.join(STYLE)).ok().map(tree).transpose()?;
        let files = std::fs::read_dir(folder.join("Pictures"))
            .into_iter()
            .flatten()
            .flatten();
        let files = files
            .map(|f| f.path())
            .filter(|p| picture(&p.to_string_lossy()));
        let files = files.filter_map(|p| Some((last(&p.to_string_lossy()), open(&p).ok()?)));
        return Ok(Muse {
            score: tree(bytes)?,
            style,
            pictures: files.collect(),
            excerpts: folder.join("Excerpts").is_dir(),
        });
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| BROKEN)?;
    let names: Vec<String> = archive.file_names().map(str::to_owned).collect();
    let mut entry = |name: &str| -> Result<Vec<u8>, String> {
        limited(archive.by_name(name).map_err(|_| BROKEN)?)
    };
    let inner = |n: &&String| n.starts_with("Excerpts/");
    let kind = |n: &&String| n.to_lowercase().ends_with(".mscx");
    let score = names.iter().find(|n| kind(n) && !inner(n)).ok_or(BROKEN)?;
    let mut muse = Muse {
        score: tree(entry(score)?)?,
        excerpts: names.iter().any(|n| inner(&n)),
        ..Muse::default()
    };
    if names.iter().any(|n| n == STYLE) {
        muse.style = Some(tree(entry(STYLE)?)?);
    }
    for name in names
        .iter()
        .filter(|n| !n.contains("humbnail") && picture(n))
    {
        muse.pictures.push((last(name), entry(name)?));
    }
    Ok(muse)
}
/// Schreibt eine Partitur als `mscx` oder, je nach Endung, als `mscz`. Bilder
/// gehen ins Archiv oder in einen Ordner `Pictures` daneben.
///
/// # Errors
///
/// Liefert eine Beschreibung, wenn die Datei nicht geschrieben werden kann.
pub fn write_muse(path: &Path, text: &str, pictures: &[(String, Vec<u8>)]) -> Result<(), String> {
    let failed = |e: &dyn std::fmt::Display| format!("Die Datei ist nicht beschreibbar: {e}");
    let packed = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("mscz"));
    if !packed {
        if !pictures.is_empty() {
            let folder = path.with_file_name("Pictures");
            std::fs::create_dir_all(&folder).map_err(|e| failed(&e))?;
            for (name, bytes) in pictures {
                crate::replace_file(&folder.join(name), bytes).map_err(|e| failed(&e))?;
            }
        }
        return crate::replace_file(path, text.as_bytes()).map_err(|e| failed(&e));
    }
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let name = format!("{name}.mscx");
    let mut files = vec![(name.clone(), text.as_bytes())];
    files.extend(
        pictures
            .iter()
            .map(|(n, b)| (format!("Pictures/{n}"), b.as_slice())),
    );
    let list = files
        .iter()
        .map(|(n, _)| format!("<rootfile full-path=\"{}\"/>", crate::xml::escape(n)));
    let container = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<container><rootfiles>{}</rootfiles>\
        </container>\n",
        list.collect::<String>()
    );
    files.insert(0, ("META-INF/container.xml".into(), container.as_bytes()));
    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        let options = zip::write::SimpleFileOptions::default();
        archive.start_file(name, options).map_err(|e| failed(&e))?;
        archive.write_all(bytes).map_err(|e| failed(&e))?;
    }
    let bytes = archive.finish().map_err(|e| failed(&e))?.into_inner();
    crate::replace_file(path, &bytes).map_err(|e| failed(&e))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markup_in_texts_stays_together() {
        let own = tree(b"<a><text>x &amp; <b>y</b> z</text><b>1</b></a>".to_vec()).unwrap();
        assert_eq!(own.value("text"), Some("x &amp; <b>y</b> z"));
        assert_eq!(own.value("b"), Some("1"));
    }
}
