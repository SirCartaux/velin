//! Kleiner XML-Leser für Austauschformate. Er löst keine externen Verweise
//! auf und begrenzt Größe und Tiefe, damit fremde Dateien nicht schaden.
use std::io::{Read, Write};
use std::path::Path;

const LIMIT: u64 = 64 * 1024 * 1024;
const DEPTH: usize = 64;

/// Ein Element mit Attributen, Kindern und eigenem Text.
#[derive(Clone, Debug, Default)]
pub struct Node {
    /// Name ohne Namensraum.
    pub name: String,
    attributes: Vec<(String, String)>,
    /// Kinder in Dateireihenfolge.
    pub children: Vec<Node>,
    text: String,
    /// Stelle im Text, an der jedes gelesene Kind steht.
    splits: Vec<usize>,
}
/// Ein Stück gemischten Inhalts.
#[derive(Clone, Copy, Debug)]
pub enum Piece<'a> {
    /// Text zwischen zwei Elementen, mit allem Leerraum.
    Text(&'a str),
    /// Element an seiner Stelle.
    Child(&'a Node),
}
impl Node {
    /// Element ohne Attribute und Text.
    #[must_use]
    pub fn new(name: &str, children: Vec<Self>) -> Self {
        Self {
            name: name.into(),
            children,
            ..Self::default()
        }
    }
    /// Wert eines Attributs.
    #[must_use]
    pub fn attribute(&self, name: &str) -> Option<&str> {
        let own = self.attributes.iter().find(|a| a.0 == name);
        own.map(|a| a.1.as_str())
    }
    /// Eigener Text ohne Leerraum am Rand.
    #[must_use]
    pub fn text(&self) -> &str {
        self.text.trim()
    }
    /// Eigener Text mit allem Leerraum.
    #[must_use]
    pub fn raw(&self) -> &str {
        &self.text
    }
    /// Text und Kinder in der Folge der Datei.
    #[must_use]
    pub fn mixed(&self) -> Vec<Piece<'_>> {
        let mut all = Vec::new();
        let mut from = 0;
        for (child, &at) in self.children.iter().zip(&self.splits) {
            if at > from {
                all.push(Piece::Text(&self.text[from..at]));
            }
            all.push(Piece::Child(child));
            from = at;
        }
        if from < self.text.len() {
            all.push(Piece::Text(&self.text[from..]));
        }
        all
    }
    /// Erstes Kind dieses Namens.
    #[must_use]
    pub fn child(&self, name: &str) -> Option<&Self> {
        self.children.iter().find(|c| c.name == name)
    }
    /// Alle Kinder dieses Namens.
    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Self> {
        self.children.iter().filter(move |c| c.name == name)
    }
    /// Text eines Kindes.
    #[must_use]
    pub fn value(&self, name: &str) -> Option<&str> {
        self.child(name).map(Self::text)
    }
    /// Zahl eines Kindes.
    #[must_use]
    pub fn number<T: std::str::FromStr>(&self, name: &str) -> Option<T> {
        self.value(name)?.parse().ok()
    }
}

fn decode(text: &str) -> Result<String, String> {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        result.push_str(&rest[..at]);
        let end = rest[at..].find(';').ok_or("Unvollständiges Zeichen")? + at;
        let name = &rest[at + 1..end];
        let number = |digits: &str, radix| {
            let code = u32::from_str_radix(digits, radix).ok()?;
            char::from_u32(code)
        };
        result.push(
            match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => match (name.strip_prefix("#x"), name.strip_prefix('#')) {
                    (Some(hex), _) => number(hex, 16),
                    (_, Some(digits)) => number(digits, 10),
                    _ => None,
                },
            }
            .ok_or("Unbekanntes Zeichen in der Datei")?,
        );
        rest = &rest[end + 1..];
    }
    result.push_str(rest);
    Ok(result)
}
fn open(tag: &str) -> Result<Node, String> {
    let broken = "Beschädigtes Element";
    let end = tag.find(char::is_whitespace).unwrap_or(tag.len());
    let mut node = Node {
        name: tag[..end].rsplit(':').next().unwrap_or("").to_owned(),
        ..Node::default()
    };
    let mut rest = tag[end..].trim_start();
    while !rest.is_empty() {
        let (name, after) = rest.split_once('=').ok_or(broken)?;
        let after = after.trim_start();
        let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''));
        let (value, after) = after[1.min(after.len())..]
            .split_once(quote.ok_or(broken)?)
            .ok_or(broken)?;
        node.attributes
            .push((name.trim().to_owned(), decode(value)?));
        rest = after.trim_start();
    }
    Ok(node)
}

/// Liest ein Dokument und gibt sein Wurzelelement zurück.
///
/// # Errors
///
/// Liefert eine Beschreibung, wenn die Datei kein gültiges XML enthält.
pub fn parse(source: &str) -> Result<Node, String> {
    let mut stack = vec![Node::default()];
    let mut rest = source;
    while let Some(at) = rest.find('<') {
        let top = stack.last_mut().ok_or("Beschädigte Datei")?;
        top.text.push_str(&decode(&rest[..at])?);
        rest = &rest[at..];
        let skip = |mark: &str| {
            let end = rest.find(mark).ok_or("Unvollständige Datei");
            end.map(|end| end + mark.len())
        };
        if rest.starts_with("<!--") {
            rest = &rest[skip("-->")?..];
        } else if rest.starts_with("<![CDATA[") {
            let end = skip("]]>")?;
            top.text.push_str(&rest[9..end - 3]);
            rest = &rest[end..];
        } else if rest.starts_with("<?") {
            rest = &rest[skip("?>")?..];
        } else if rest.starts_with("<!") {
            // Eine Dokumentart darf eigene Angaben in Klammern enthalten.
            let end = skip(">")?;
            let end = match rest[..end].find('[') {
                Some(_) => rest.find("]>").ok_or("Unvollständige Datei")? + 2,
                None => end,
            };
            rest = &rest[end..];
        } else {
            let end = skip(">")?;
            let tag = &rest[1..end - 1];
            rest = &rest[end..];
            if let Some(name) = tag.strip_prefix('/') {
                let done = stack.pop().ok_or("Beschädigte Datei")?;
                if name.trim().rsplit(':').next() != Some(&done.name) {
                    return Err("Die Elemente der Datei passen nicht zusammen.".into());
                }
                let parent = stack.last_mut().ok_or("Beschädigte Datei")?;
                parent.splits.push(parent.text.len());
                parent.children.push(done);
            } else if let Some(tag) = tag.strip_suffix('/') {
                top.splits.push(top.text.len());
                top.children.push(open(tag)?);
            } else {
                if stack.len() > DEPTH {
                    return Err("Die Datei ist zu tief verschachtelt.".into());
                }
                stack.push(open(tag)?);
            }
        }
    }
    let mut root = stack.pop().ok_or("Beschädigte Datei")?;
    if !stack.is_empty() || root.children.len() != 1 {
        return Err("Die Datei endet zu früh.".into());
    }
    Ok(root.children.remove(0))
}

pub(crate) fn text(bytes: Vec<u8>) -> Result<String, String> {
    let wide = |join: fn([u8; 2]) -> u16| {
        let units = bytes[2..].as_chunks().0.iter().map(|p| join(*p));
        String::from_utf16(&units.collect::<Vec<_>>())
    };
    let broken = "Die Zeichencodierung der Datei wird nicht unterstützt.";
    match bytes.get(..2) {
        Some([0xFF, 0xFE]) => wide(u16::from_le_bytes).map_err(|_| broken.into()),
        Some([0xFE, 0xFF]) => wide(u16::from_be_bytes).map_err(|_| broken.into()),
        _ => String::from_utf8(bytes).map_err(|_| broken.into()),
    }
}
pub(crate) fn limited(source: impl Read) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let read = source.take(LIMIT + 1).read_to_end(&mut bytes);
    let read = read.map_err(|e| format!("Die Datei ist nicht lesbar: {e}"))?;
    if read as u64 > LIMIT {
        return Err("Die Datei ist zu groß.".into());
    }
    Ok(bytes)
}
/// Liest MusicXML, unkomprimiert oder als MXL.
///
/// # Errors
///
/// Liefert eine Beschreibung, wenn Datei oder Archiv nicht lesbar sind.
pub fn read_music_xml(path: &Path) -> Result<Node, String> {
    let file = std::fs::File::open(path);
    let bytes = limited(file.map_err(|e| format!("Die Datei ist nicht lesbar: {e}"))?)?;
    if !bytes.starts_with(b"PK") {
        return parse(text(bytes)?.trim_start_matches('\u{feff}'));
    }
    let broken = "Das MXL-Archiv ist beschädigt.";
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| broken)?;
    let mut entry = |name: &str| -> Result<Node, String> {
        let file = archive.by_name(name).map_err(|_| broken)?;
        parse(text(limited(file)?)?.trim_start_matches('\u{feff}'))
    };
    let container = entry("META-INF/container.xml")?;
    let files = container.child("rootfiles").ok_or(broken)?;
    let first = files
        .child("rootfile")
        .and_then(|f| f.attribute("full-path"));
    entry(first.ok_or(broken)?)
}

/// Schreibt MusicXML, bei der Endung `mxl` als Archiv. Eine vorhandene Datei
/// wird erst ersetzt, wenn die neue vollständig ist.
///
/// # Errors
///
/// Liefert eine Beschreibung, wenn die Datei nicht geschrieben werden kann.
pub fn write_music_xml(path: &Path, text: &str) -> Result<(), String> {
    let failed = |e: &dyn std::fmt::Display| format!("Die Datei ist nicht beschreibbar: {e}");
    let packed = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("mxl"));
    let bytes = if packed {
        let mut archive = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let container = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<container><rootfiles>\
            <rootfile full-path=\"score.musicxml\" \
            media-type=\"application/vnd.recordare.musicxml+xml\"/></rootfiles></container>\n";
        for (name, content) in [
            ("META-INF/container.xml", container),
            ("score.musicxml", text),
        ] {
            let options = zip::write::SimpleFileOptions::default();
            archive.start_file(name, options).map_err(|e| failed(&e))?;
            archive
                .write_all(content.as_bytes())
                .map_err(|e| failed(&e))?;
        }
        archive.finish().map_err(|e| failed(&e))?.into_inner()
    } else {
        text.as_bytes().to_vec()
    };
    crate::replace_file(path, &bytes).map_err(|e| failed(&e))
}

/// Schreibt Text so, dass er als Inhalt und als Attribut gilt.
#[must_use]
pub fn escape(text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    text.replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements_entities_and_comments() {
        let source = "<?xml version='1.0'?><!DOCTYPE a [<!ENTITY x \"y\">]>\n\
            <a k=\"1 &lt; 2\"><!-- <b> --><b>Gr&#252;n &amp; blau</b><b/><![CDATA[<x>]]></a>";
        let root = parse(source).unwrap();
        assert_eq!(root.attribute("k"), Some("1 < 2"));
        assert_eq!(root.value("b"), Some("Grün & blau"));
        assert_eq!((root.all("b").count(), root.text()), (2, "<x>"));
        assert_eq!(escape("a<\"b\"&"), "a&lt;&quot;b&quot;&amp;");
    }
    #[test]
    fn mixed_content_keeps_its_order() {
        let root = parse("<a>vor <b>x</b> zwischen <c/>nach</a>").unwrap();
        let all: Vec<_> = root
            .mixed()
            .iter()
            .map(|p| match p {
                Piece::Text(text) => (*text).to_owned(),
                Piece::Child(node) => format!("[{}]", node.name),
            })
            .collect();
        assert_eq!(all, ["vor ", "[b]", " zwischen ", "[c]", "nach"]);
    }
    #[test]
    fn damaged_files_are_refused() {
        for source in ["", "<a>", "<a></b>", "<a b=c/>", "<a>&nix;</a>", "<a", "a"] {
            assert!(parse(source).is_err(), "{source}");
        }
        assert!(parse(&"<a>".repeat(100_000)).is_err());
    }
}
