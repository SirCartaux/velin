//! Fremde Formate, die Vélin nur liest. Jedes führt über ein gemeinsames
//! Zwischenstück zum Baum von MusicXML.
mod bb;
mod bww;
mod bytes;
mod capella;
mod gp;
mod gpif;
mod musedata;
mod ove;
mod ptb;
mod song;

use crate::xml::{Node, parse};
use std::path::Path;

/// Eine gelesene fremde Datei.
pub struct Foreign {
    /// Dieselbe Musik als MusicXML.
    pub root: Node,
    /// Was nicht übernommen wurde.
    pub lost: Vec<String>,
}
/// Liest eine fremde Datei, falls ihr Inhalt eines der Formate ist.
#[must_use]
pub fn read(path: &Path) -> Option<Result<Foreign, String>> {
    let data = std::fs::read(path).ok()?;
    let song = if gp::is(&data) {
        gp::read(&data)
    } else if gpif::is(&data) {
        gpif::read_packed(&data)
    } else if bb::is(&data, path) {
        bb::read(&data)
    } else if bww::is(&data) {
        bww::read(&data)
    } else if musedata::is(&data) {
        musedata::read(&data)
    } else if ove::is(&data) {
        ove::read(&data)
    } else if ptb::is(&data) {
        ptb::read(&data)
    } else if capella::is(&data) {
        capella::read(&data)
    } else if data.starts_with(b"PK") {
        gpif::read_zip(&data).or_else(|| capella::read_zip(&data))?
    } else {
        return None;
    };
    Some(song.and_then(|mut song| {
        if song.bars.is_empty() || song.parts.is_empty() {
            return Err("Die Datei enthält keine Noten.".to_owned());
        }
        if song.title.trim().is_empty() {
            let name = path.file_stem().unwrap_or_default();
            song.title = name.to_string_lossy().into_owned();
        }
        let (text, lost) = song.write();
        let lost = lost.0.iter().map(|(what, n)| format!("{what}: {n}"));
        Ok(Foreign {
            root: parse(&text)?,
            lost: lost.collect(),
        })
    }))
}
