//! Eingebettete Bilder: Einlesen, Maße und Palette.
use super::*;
use serde::{Deserialize, Serialize};
use std::path::Path;
use velin_model::{Content, EmbeddingRight, Resource, ResourceKind, ResourceOrigin};

const LIMIT: usize = 8 << 20;

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    let own = bytes.get(at..at + 4)?;
    Some(u32::from_be_bytes(own.try_into().ok()?))
}
/// Breite und Höhe eines JPEG aus seinem Rahmenkopf.
fn jpeg(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xff {
            return None;
        }
        let kind = *bytes.get(at + 1)?;
        if kind == 0xff {
            at += 1;
            continue;
        }
        let size = |i: usize| {
            let own = bytes.get(at + i..at + i + 2)?;
            Some(u32::from(u16::from_be_bytes([own[0], own[1]])))
        };
        if matches!(kind, 0xc0..=0xcf) && ![0xc4, 0xc8, 0xcc].contains(&kind) {
            return Some((size(7)?, size(5)?));
        }
        at += 2 + size(2)? as usize;
    }
}
/// Breite und Höhe eines SVG aus Angaben oder Sichtfeld, in Tausendsteln.
fn svg(text: &str) -> Option<(u32, u32)> {
    let at = text.find("<svg")?;
    let head = &text[at..at + text[at..].find('>')?];
    let value = |name: &str| {
        let own = head.split_once(&format!(" {name}=\""));
        let own = own.or_else(|| head.split_once(&format!("\n{name}=\"")))?.1;
        own.split('"').next()
    };
    let number = |name: &str| {
        let own = value(name)?.trim();
        if own.ends_with('%') {
            return None;
        }
        let end = own.find(|c: char| !c.is_ascii_digit() && c != '.');
        own[..end.unwrap_or(own.len())].parse::<f64>().ok()
    };
    let field = value("viewBox").map(|v| {
        let all = v.split([' ', ',']).filter(|n| !n.is_empty());
        all.filter_map(|n| n.parse::<f64>().ok())
            .collect::<Vec<_>>()
    });
    let (wide, high) = match (number("width"), number("height"), field) {
        (Some(w), Some(h), _) => (w, h),
        (_, _, Some(f)) if f.len() == 4 => (f[2], f[3]),
        _ => return None,
    };
    let part = |v: f64| (v.is_finite() && v > 0. && v < 1e6).then_some((v * 1000.) as u32);
    Some((part(wide)?, part(high)?))
}
/// Prüft Art und Maße am Inhalt, nicht am Namen der Datei.
pub(super) fn embed(name: &str, bytes: &[u8]) -> Result<Resource> {
    if bytes.len() > LIMIT {
        return Err("Ein Bild darf höchstens 8 MB groß sein.".into());
    }
    let size = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        word(bytes, 16).zip(word(bytes, 20))
    } else if bytes.starts_with(&[0xff, 0xd8]) {
        jpeg(bytes)
    } else {
        std::str::from_utf8(bytes).ok().and_then(svg)
    };
    let size = size.filter(|s| s.0 > 0 && s.1 > 0);
    let (width, height) = size.ok_or("Vélin liest Bilder als PNG, JPEG oder SVG.")?;
    let sum = velin_format::sha256(bytes);
    let mut own = Resource::new(
        id()?,
        sum,
        ResourceKind::Image,
        ResourceOrigin::Embedded,
        bytes.len() as u64,
        EmbeddingRight::Allowed,
    );
    own.content = Some(Content {
        name: name.chars().take(80).collect(),
        width,
        height,
        bytes: bytes.into(),
    });
    Ok(own)
}
/// Höhe eines Bilds zu seiner Breite.
pub(super) fn height(resource: &Resource, width: i32) -> i32 {
    let Some(own) = &resource.content else {
        return width;
    };
    let ratio = f64::from(own.height) / f64::from(own.width);
    (f64::from(width) * ratio).round() as i32
}
pub(super) fn show(resource: &Resource) -> Option<Value> {
    let own = resource.content.as_ref()?;
    Some(json!({"id":resource.id().to_string(),"name":own.name,
        "ratio":f64::from(own.height)/f64::from(own.width),"data":base64::encode(&own.bytes)}))
}

/// Bild einer Palette mit der zuletzt gewählten Breite.
#[derive(Serialize, Deserialize)]
struct Kept {
    name: String,
    width: i32,
    resource: Resource,
}
const ENDING: &str = "velinbild";
/// Legt ein Bild samt Breite in den Ordner der Palette.
pub(super) fn keep(folder: &Path, resource: &Resource, width: i32) -> Result<()> {
    let own = resource
        .content
        .as_ref()
        .ok_or("Dieses Bild ist nicht eingebettet.")?;
    let kept = Kept {
        name: own.name.clone(),
        width,
        resource: resource.clone(),
    };
    std::fs::create_dir_all(folder)?;
    let path = folder.join(format!(
        "{}.{ENDING}",
        &resource.checksum[..resource.checksum.len().min(24)]
    ));
    std::fs::write(path, serde_json::to_vec(&kept)?)?;
    Ok(())
}
fn read(folder: &Path) -> Vec<(PathBuf, Kept)> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let own = files
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| e == ENDING));
    let mut all: Vec<_> = own
        .filter_map(|p| {
            let kept = serde_json::from_slice::<Kept>(&std::fs::read(&p).ok()?).ok()?;
            Some((p, kept))
        })
        .collect();
    all.sort_by(|a, b| a.1.name.cmp(&b.1.name));
    all
}
/// Alle Bilder des Stücks und der Palette.
pub(super) fn list(doc: &Document, folder: Option<&Path>) -> Value {
    let own: Vec<_> = doc.resources.iter().filter_map(show).collect();
    let kept = folder.map(read).unwrap_or_default().into_iter();
    let kept = kept.filter_map(|(path, k)| {
        let mut own = show(&k.resource)?;
        own["path"] = json!(path);
        own["width"] = k.width.into();
        Some(own)
    });
    json!({"own": own, "kept": kept.collect::<Vec<_>>()})
}
/// Ein Bild aus einer Bilddatei oder der Palette, mit dessen Breite.
pub(super) fn load(path: &Path) -> Result<(Resource, Option<i32>)> {
    let bytes = std::fs::read(path).map_err(|_| "Diese Datei lässt sich nicht lesen.")?;
    if path.extension().is_some_and(|e| e == ENDING) {
        let kept: Kept = serde_json::from_slice(&bytes)?;
        let data = kept.resource.content.ok_or("Das Bild fehlt.")?;
        let mut own = Resource::new(
            id()?,
            kept.resource.checksum,
            ResourceKind::Image,
            ResourceOrigin::Embedded,
            kept.resource.byte_count,
            EmbeddingRight::Allowed,
        );
        own.content = Some(data);
        return Ok((own, Some(kept.width)));
    }
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    Ok((embed(&name, &bytes)?, None))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sizes_match_known_files() {
        assert_eq!(
            svg("<svg width=\"20mm\" height=\"10mm\">"),
            Some((20_000, 10_000))
        );
        assert_eq!(
            svg("<svg xmlns=\"x\" width=\"100%\" viewBox=\"0 0 3 2\">"),
            Some((3000, 2000))
        );
        assert!(embed("x", b"GIF89a").is_err());
        let head = [
            0xff, 0xd8, 0xff, 0xe0, 0, 4, 1, 2, 0xff, 0xc0, 0, 17, 8, 0, 7, 0, 9, 3,
        ];
        assert_eq!(jpeg(&head), Some((9, 7)));
    }
}
