//! Klangbank des Betriebssystems, sie wird nur gelesen, nie weitergegeben,
//! und Vélins eigene Streicher.
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use velin_audio::{Bank, Library, Seat, Set};
use velin_model::Score;

const PATH: &str =
    "/System/Library/Components/CoreAudio.component/Contents/Resources/gs_instruments.dls";

/// Einmal gelesen und danach geteilt, auf anderen Systemen keine.
pub(super) fn bank() -> Option<Arc<Bank>> {
    static BANK: OnceLock<Option<Arc<Bank>>> = OnceLock::new();
    let read = || {
        let bytes = std::fs::read(PATH).ok()?;
        Bank::read(&bytes).map(Arc::new)
    };
    BANK.get_or_init(read).clone()
}

/// Datei mit den Streichern: in der App, sonst aus dem eigenen Bau.
fn place() -> Option<PathBuf> {
    const NAME: &str = "velin-strings.bank";
    let own = std::env::current_exe().ok();
    let own = own.and_then(|p| Some(p.parent()?.parent()?.join("Resources").join(NAME)));
    let built =
        PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../.tools/klang")).join(NAME);
    let wanted = std::env::var_os("VELIN_STRINGS").map(PathBuf::from);
    let mut all = [wanted, own, Some(built)].into_iter().flatten();
    all.find(|p| p.is_file())
}
fn library() -> Option<&'static Library> {
    static LIBRARY: OnceLock<Option<Library>> = OnceLock::new();
    LIBRARY.get_or_init(|| Library::open(&place()?)).as_ref()
}
/// Satz eines Instruments und ob ihn eine Gruppe spielt.
fn set_of(profile: &str) -> Option<(&'static str, bool)> {
    Some(match profile {
        "violin" => ("violin", false),
        "viola" => ("viola", false),
        "violoncello" => ("cello", false),
        "contrabass" | "double-bass" => ("bass", false),
        "violins" => ("violins", true),
        "violas" => ("violas", true),
        "violoncellos" => ("cellos", true),
        "contrabasses" => ("basses", true),
        _ => return None,
    })
}
/// Gelesene Sätze. Wer einen zweiten braucht, wartet auf den ersten Leser.
static LOADED: Mutex<Vec<(&str, Arc<Set>)>> = Mutex::new(Vec::new());

/// Satz, Pult und Gruppe je Kanal einer Partitur.
fn casting(score: &Score) -> Vec<(u16, &'static str, u8, bool)> {
    let two = library().is_some_and(|l| l.has("violin-2"));
    let mut all: Vec<(u16, &str, u8, bool)> = Vec::new();
    for (channel, part) in score.instruments.iter().enumerate() {
        let Some((name, group)) = set_of(&part.profile_id) else {
            continue;
        };
        let count = |names: &[&str]| all.iter().filter(|c| names.contains(&c.1)).count();
        // Eine zweite Solovioline ist ein anderes Instrument.
        let (name, desk) = match (name, count(&["violin", "violin-2"])) {
            ("violin", place) if two && place % 2 == 1 => ("violin-2", place / 2),
            ("violin", place) if two => (name, place / 2),
            _ => (name, count(&[name])),
        };
        if let Ok(channel) = channel.try_into() {
            all.push((channel, name, desk.min(3) as u8, group));
        }
    }
    all
}
fn load(name: &'static str) -> Option<Arc<Set>> {
    let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(known) = loaded.iter().find(|l| l.0 == name) {
        return Some(known.1.clone());
    }
    let set = Arc::new(library()?.load(name)?);
    loaded.push((name, set.clone()));
    Some(set)
}
/// Streicher einer Partitur. Nicht mehr gebrauchte Sätze werden frei.
pub(super) fn seats(score: &Score) -> Vec<Seat> {
    let cast = casting(score);
    let seats = cast.iter().filter_map(|&(channel, name, desk, group)| {
        Some(Seat {
            channel,
            set: load(name)?,
            desk,
            group,
        })
    });
    let seats = seats.collect();
    let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
    loaded.retain(|l| cast.iter().any(|c| c.1 == l.0) || Arc::strong_count(&l.1) > 1);
    seats
}
/// Liest die Klänge einer Partitur im Hintergrund, damit der erste Druck auf
/// Wiedergabe nicht wartet. `known` merkt sich die letzte Besetzung.
pub(super) fn warm(score: &Score, known: &mut Vec<&'static str>) {
    let mut names: Vec<_> = casting(score).iter().map(|c| c.1).collect();
    names.sort_unstable();
    names.dedup();
    if names == *known || library().is_none() {
        return;
    }
    known.clone_from(&names);
    std::thread::spawn(move || {
        for name in names {
            load(name);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::*;

    /// Solo und Gruppe folgen dem Instrument, gleiche Sätze sitzen an
    /// verschiedenen Pulten.
    #[test]
    fn strings_take_their_seats() {
        let parts = ["violins", "violins", "violas", "flute", "contrabass"];
        let e = Editor::create(1, "4/4", "", &parts.map(str::to_owned)).unwrap();
        let cast = sounds::casting(&e.session.document().scores[0]);
        let expected = [
            (0, "violins", 0, true),
            (1, "violins", 1, true),
            (2, "violas", 0, true),
            (4, "bass", 0, false),
        ];
        assert_eq!(cast, expected);
        let seats = sounds::seats(&e.session.document().scores[0]);
        assert!(seats.is_empty() || seats.len() == 4);
    }

    /// Jedes Instrument klingt mit eigener Aufnahme und ohne Übersteuern.
    #[test]
    fn every_instrument_has_a_recorded_sound() {
        if sounds::bank().is_none() {
            return;
        }
        let ask = |e: &mut Editor, command: Value| {
            let reply = e.request(command.to_string().as_bytes());
            assert!(reply.get("error").is_none(), "{command}: {reply}");
        };
        let mut wrong = Vec::new();
        for profile in velin_instruments::PROFILES.iter() {
            let mut e = Editor::create(1, "4/4", "", &[profile.id.to_owned()]).unwrap();
            ask(&mut e, json!({"op":"recorded","on":true}));
            let key = i32::from(u16::midpoint(
                profile.comfortable.0.into(),
                profile.comfortable.1.into(),
            ));
            // Reine Oktaven sind geschrieben, alles andere steht klingend da.
            let by = i32::from(profile.transposition.1);
            let key = if by % 12 == 0 { key - by } else { key };
            let pitch = (key - 60).div_euclid(12) * 7 + 2;
            let note = match velin_instruments::beats(profile.id).first() {
                None => json!({"op":"insert","staff":0,"slot":0,"pitch":pitch,"length":-1}),
                Some(own) => {
                    json!({"op":"strike","staff":0,"slot":0,"midi":[own.key],"length":-1})
                }
            };
            ask(&mut e, note);
            let mut player = e.player(0, 1., None, false, Guests::default()).unwrap();
            let mut sound = vec![0.; 48_000];
            player.render(&mut sound);
            let loud = (sound.iter().map(|x| x * x).sum::<f32>() / 48_000.).sqrt();
            let peak = sound.iter().fold(0_f32, |a, b| a.max(b.abs()));
            if std::env::var_os("VELIN_LEVELS").is_some() {
                println!("{:20} {loud:.3} {peak:.3}", profile.id);
            }
            if loud <= 0.004 || peak >= 0.8 {
                wrong.push(format!("{} {loud:.4} {peak:.3}", profile.id));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// NT13: Jedes Instrument steht nach dem Umweg über `MusicXML` wieder
    /// da, auch unter einem eigenen Namen.
    #[test]
    fn every_instrument_survives_musicxml() {
        let mut wrong = Vec::new();
        for profile in velin_instruments::PROFILES.iter() {
            let kit = !velin_instruments::beats(profile.id).is_empty();
            let mut e = Editor::create(1, "4/4", "", &[profile.id.to_owned()]).unwrap();
            if !kit {
                let name = json!({"op":"ensemble","action":"name","index":0,
                    "name":"Solo","short":"S."});
                let reply = e.request(name.to_string().as_bytes());
                assert!(reply.get("error").is_none(), "{reply}");
            }
            let text = musicxml::export(e.session.document()).unwrap();
            let root = velin_format::xml::parse(&text).unwrap();
            let (back, _) = musicxml::import(&root).unwrap();
            let look = |e: &Editor| {
                let part = &e.session.document().scores[0].instruments[0];
                let lines = part.staves.iter();
                let lines = lines.map(|s| (s.staff_type, s.clef_track[0].clef));
                let lines: Vec<_> = lines.collect();
                format!("{} {:?} {lines:?}", part.profile_id, part.transposition)
            };
            if look(&e) != look(&back) {
                wrong.push(format!("{}\n  {}", look(&e), look(&back)));
            }
        }
        assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
    }
}
