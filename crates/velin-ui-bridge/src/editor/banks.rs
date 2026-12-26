//! SoundFonts als Klang eines Kanalzugs. Das Dokument merkt sich Datei, Satz
//! und Programm, gelesen wird vor dem Start der Wiedergabe. Fehlt die Datei,
//! spielt der Klang von Vélin mit denselben Noten weiter.
use super::*;
use std::{path::Path, time::SystemTime};
use velin_audio::{Bank, Font};
use velin_model::Plugin;

const KIND: &str = "sf:";
/// Gelesene Klänge der letzten Wiedergabe.
pub(super) type Kept = Vec<(Wanted, Arc<Bank>)>;

/// Alles, wovon ein gelesener Klang abhängt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Wanted {
    path: PathBuf,
    changed: Option<SystemTime>,
    place: (u16, u16),
    /// Programmnummern, unter denen Noten stehen, die erste ist die übliche.
    programs: Vec<u8>,
}
/// Der eigene Ordner steht im Dokument als Tilde.
fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}
fn short(path: &Path) -> String {
    let own = home().and_then(|h| Some(PathBuf::from("~").join(path.strip_prefix(h).ok()?)));
    own.as_deref().unwrap_or(path).display().to_string()
}
fn full(text: &str) -> PathBuf {
    match (text.strip_prefix("~/"), home()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => text.into(),
    }
}
/// Name eines Klangs für die Suche nach einer Spieltechnik.
const fn technique(program: u8) -> &'static str {
    match program {
        26 => "jazz",
        28 => "mute",
        29 => "overdr",
        30 => "dist",
        31 => "harm",
        44 => "trem",
        45 => "pizz",
        59 => "mute",
        _ => "",
    }
}
/// Ob ein Kanalzug seinen Klang aus einer Datei nimmt.
pub(super) fn is(plugin: &Plugin) -> bool {
    plugin.id.starts_with(KIND)
}
/// Satz, Programm und Datei.
fn parts(id: &str) -> Option<((u16, u16), PathBuf)> {
    let mut own = id.strip_prefix(KIND)?.splitn(3, ':');
    let mut number = || own.next()?.parse().ok();
    let place = (number()?, number()?);
    Some((place, full(own.next()?)))
}
/// Klänge einer Datei zur Auswahl.
pub(super) fn list(path: &Path) -> Result<Value> {
    let font = Font::open(path).ok_or("Diese Datei ist kein lesbares SoundFont.")?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let own = short(path);
    let rows = font.presets().iter().map(|p| {
        let maker = match p.bank {
            128 => format!("{name}  ·  Schlagzeug  ·  Programm {}", p.program + 1),
            0 => format!("{name}  ·  Programm {}", p.program + 1),
            bank => format!("{name}  ·  Satz {bank}  ·  Programm {}", p.program + 1),
        };
        json!({"id": format!("{KIND}{}:{}:{own}", p.bank, p.program),
            "name": if p.name.is_empty() { "Ohne Namen" } else { &p.name }, "maker": maker})
    });
    Ok(json!({"name": name, "path": path, "presets": rows.collect::<Vec<_>>()}))
}

impl Editor {
    /// Die Datei an ihrem Platz oder neben der Partitur.
    fn font(&self, path: PathBuf) -> Option<PathBuf> {
        let beside = || {
            let own = self.file.as_ref()?.0.parent()?.join(path.file_name()?);
            own.is_file().then_some(own)
        };
        if path.is_file() {
            return Some(path);
        }
        beside()
    }
    /// Derselbe Stand als eigene Datei. Klänge neben der Partitur nennt er mit
    /// vollem Ort, weil er woanders liegt. Geschrieben wird im Hintergrund: Die
    /// Datei erscheint erst fertig, bei einem Fehler erscheint `.fehler`.
    pub(super) fn twin(&self, path: &Path) -> Result<()> {
        let mut document = self.session.document().clone();
        let plugins = document.mixer.tracks.iter_mut();
        for plugin in plugins.filter_map(|t| t.plugin.as_mut()).filter(|p| is(p)) {
            let Some(((bank, program), own)) = parts(&plugin.id) else {
                continue;
            };
            if let Some(own) = self.font(own) {
                plugin.id = format!("{KIND}{bank}:{program}:{}", short(&own));
            }
        }
        let (revision, path) = (self.session.revision(), path.to_owned());
        std::thread::Builder::new().spawn(move || {
            if let Err(error) = velin_format::create_velin(&document, revision, &path) {
                let _ = std::fs::write(path.with_extension("fehler"), error.to_string());
            }
        })?;
        Ok(())
    }
    pub(super) fn missing(&self, plugin: &Plugin) -> bool {
        let own = || self.font(parts(&plugin.id)?.1);
        is(plugin) && own().is_none()
    }
    /// Gelesene Klänge je Kanal und was dabei fehlt.
    pub(super) fn banks(&self, document: &Document) -> (Vec<(u16, Arc<Bank>)>, Vec<String>) {
        let (mut found, mut problems, mut next) = (Vec::new(), Vec::new(), Kept::new());
        let mut kept = self.fonts.borrow_mut();
        for (channel, track) in mixer::strips(document)
            .unwrap_or_default()
            .iter()
            .enumerate()
        {
            let Some(plugin) = track.plugin.as_ref().filter(|p| is(p)) else {
                continue;
            };
            let part = document.scores[0].instruments.get(channel);
            let mut programs = vec![part.map_or(0, program)];
            if let Some(part) = part.filter(|p| p.kit.is_none()) {
                let changes = part.change_lane.iter();
                let changes = changes.map(|c| velin_instruments::program(&c.profile_id));
                for own in [programs[0]].into_iter().chain(changes) {
                    let technique = velin_playback::color::technique_of(own);
                    let more = velin_playback::color::announced(&document.scores[0], part);
                    for own in [own].into_iter().chain(technique).chain(more) {
                        if !programs.contains(&own) {
                            programs.push(own);
                        }
                    }
                }
            }
            let read = || {
                let (place, path) = parts(&plugin.id).ok_or("lässt sich nicht lesen")?;
                let path = self.font(path).ok_or("fehlt")?;
                let changed = path.metadata().and_then(|m| m.modified()).ok();
                let wanted = Wanted {
                    path,
                    changed,
                    place,
                    programs,
                };
                let known = kept.iter().chain(&next).find(|k| k.0 == wanted);
                if let Some(known) = known {
                    return Ok(known.clone());
                }
                let font = Font::open(&wanted.path).ok_or("lässt sich nicht lesen")?;
                let load = wanted
                    .programs
                    .iter()
                    .enumerate()
                    .filter_map(|(i, program)| {
                        if i == 0 {
                            return Some((*program, place));
                        }
                        let own = font.technique(place.0, *program, technique(*program))?;
                        Some((*program, (own.bank, own.program)))
                    });
                let bank = font.load(&load.collect::<Vec<_>>());
                let bank = bank.filter(|b| b.plays(wanted.programs[0]));
                Ok::<_, &str>((wanted, Arc::new(bank.ok_or("hat diesen Klang nicht")?)))
            };
            match read() {
                Ok(own) => {
                    if let Ok(channel) = u16::try_from(channel) {
                        found.push((channel, own.1.clone()));
                    }
                    if !next.iter().any(|k| k.0 == own.0) {
                        next.push(own);
                    }
                }
                Err(problem) => {
                    let file = parts(&plugin.id).map(|p| p.1).unwrap_or_default();
                    let file = file.file_name().unwrap_or_default().to_string_lossy();
                    let text = format!(
                        "{file} {problem}, „{}“ klingt vorerst mit dem Klang von Vélin.",
                        plugin.name
                    );
                    if !problems.contains(&text) {
                        problems.push(text);
                    }
                }
            }
        }
        *kept = next;
        (found, problems)
    }
}
pub(super) fn program(part: &velin_model::Instrument) -> u8 {
    match part.kit {
        Some(_) => velin_audio::DRUMS,
        None => velin_instruments::program(&part.profile_id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROBE: &[u8] = include_bytes!("../../../../tests/fixtures/probe.sf2");
    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }

    fn level(sound: &[f32]) -> f32 {
        (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
    }
    fn heard(e: &Editor) -> Vec<f32> {
        let mut player = e.player(0, 1., None, true, Guests::default()).unwrap();
        let mut sound = vec![0.; 192_000];
        player.render(&mut sound);
        sound
    }
    /// Nulldurchgänge links je Sekunde, im ersten Takt.
    fn hertz(sound: &[f32]) -> f64 {
        let left: Vec<f32> = sound[24_000..72_000].iter().step_by(2).copied().collect();
        let up = left.windows(2).filter(|w| w[0] <= 0. && w[1] > 0.);
        up.count() as f64 * 48_000. / left.len() as f64
    }
    #[test]
    fn a_soundfont_plays_and_falls_back() {
        let folder = std::env::temp_dir().join(format!("velin-bank-{}", id().unwrap()));
        std::fs::create_dir_all(&folder).unwrap();
        let (font, away) = (folder.join("Probe.sf2"), folder.join("weg.sf2"));
        // Die gezupfte Fassung klingt eine Oktave höher.
        std::fs::write(&font, PROBE).unwrap();
        let mut e = Editor::create(2, "4/4", "", &["violin".into(), "flute".into()]).unwrap();
        ok(
            &mut e,
            json!({"op":"insert","staff":0,"slot":0,"pitch":5,"length":0}),
        );
        let own = heard(&e);
        let all = ok(&mut e, json!({"op":"soundfont","path":font}));
        assert_eq!(all["presets"].as_array().unwrap().len(), 3);
        let pick = |i: usize| json!({"op":"voice","strip":0,"id":all["presets"][i]["id"],"name":all["presets"][i]["name"]});
        ok(&mut e, pick(1));
        let strips = heard(&e);
        assert!((hertz(&strips) - 440.).abs() < 6., "{}", hertz(&strips));
        // „pizz.“ holt die gezupfte Aufnahme derselben Datei.
        ok(
            &mut e,
            json!({"op":"text","kind":"text","staff":0,"slot":0,"text":"pizz."}),
        );
        assert!((hertz(&heard(&e)) - 880.).abs() < 6.);
        ok(&mut e, json!({"op":"undo"}));
        // Ein anderer Satz, gespeichert und wieder geöffnet.
        ok(&mut e, pick(2));
        let other = heard(&e);
        assert!((hertz(&other) - 880.).abs() < 6.);
        let score = folder.join("a.velin");
        ok(&mut e, json!({"op":"save","path":score}));
        ok(&mut e, json!({"op":"open","path":score}));
        assert_eq!(heard(&e), other);
        let voices = ok(&mut e, json!({"op":"voices"}));
        assert_eq!(
            (&voices["voices"], &voices["problems"]),
            (&json!([]), &json!([]))
        );
        // Ohne die Datei bleibt die Musik mit dem Klang von Vélin hörbar.
        std::fs::rename(&font, &away).unwrap();
        let voices = ok(&mut e, json!({"op":"voices"}));
        let text = voices["problems"][0].as_str().unwrap();
        assert!(text.starts_with("Probe.sf2 fehlt, „Hoch“"), "{text}");
        assert_eq!(
            ok(&mut e, json!({"op":"mixer"}))["strips"][0]["missing"],
            true
        );
        assert_eq!(heard(&e), own);
        assert!(level(&own) > 0.004);
        std::fs::write(&font, b"kaputt").unwrap();
        let voices = ok(&mut e, json!({"op":"voices"}));
        assert!(
            voices["problems"][0]
                .as_str()
                .unwrap()
                .contains("nicht lesen")
        );
        assert_eq!(heard(&e), own);
        // Kommt sie zurück, klingt sie wieder.
        std::fs::rename(&away, &font).unwrap();
        assert_eq!(heard(&e), other);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
