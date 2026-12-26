//! Klangbank des Betriebssystems, sie wird nur gelesen, nie weitergegeben,
//! und Vélins eigene Aufnahmen.
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use velin_audio::{Attack, Bank, Library, Seat, Set};
use velin_model::{MarkKind, MarkScope, Score};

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

/// Dateien mit eigenen Klängen: in der App, sonst aus dem eigenen Bau.
fn places() -> impl Iterator<Item = PathBuf> {
    let own = std::env::current_exe().ok();
    let own = own.and_then(|p| Some(p.parent()?.parent()?.join("Resources")));
    let built = Some(PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../.tools/klang"
    )));
    let wanted = std::env::var_os("VELIN_STRINGS").map(PathBuf::from);
    let all = [wanted, own, built].into_iter().flatten();
    let all: Vec<PathBuf> = all.collect();
    let find = move |name: &str| {
        let mut all = all.iter().map(|p| p.join(name));
        all.find(|p| p.is_file())
    };
    [
        "velin-strings.bank",
        "velin-winds.bank",
        "velin-guitars.bank",
        "velin-keys.bank",
    ]
    .into_iter()
    .filter_map(find)
}
fn libraries() -> &'static [Library] {
    static ALL: OnceLock<Vec<Library>> = OnceLock::new();
    ALL.get_or_init(|| places().filter_map(|p| Library::open(&p)).collect())
}
fn has(name: &str) -> bool {
    libraries().iter().any(|l| l.has(name))
}
/// Wie ein Instrument klingt.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Role {
    set: &'static str,
    /// Ein anderer Spieler desselben Instruments.
    other: Option<&'static str>,
    attack: Attack,
    /// So viele Einzelne bilden die Gruppe.
    players: u8,
    /// Die Aufnahme ist selbst schon eine Gruppe.
    group: bool,
}
/// Rolle eines Instruments. Verwandte Bauformen teilen sich einen Satz.
fn role(profile: &str) -> Option<Role> {
    let own = |set, other| Role {
        set,
        other,
        attack: Attack::Bow,
        players: 1,
        group: false,
    };
    let all = |set| Role {
        group: true,
        ..own(set, None)
    };
    let wind = |set, other| Role {
        attack: Attack::Wind,
        ..own(set, other)
    };
    let many = |set, other, players| Role {
        players,
        ..wind(set, Some(other))
    };
    let strike = |set, attack| Role {
        attack,
        ..own(set, None)
    };
    let named = match profile {
        "piano" | "grand-piano" | "upright-piano" => strike("piano", Attack::Piano),
        "12-string-guitar" => strike("guitar-steel", Attack::TwelveString),
        "harp" => strike("harp", Attack::Harp),
        "marimba" | "marimba-single" => strike("marimba", Attack::Marimba),
        "xylophone" => strike("xylophone", Attack::Xylophone),
        "glockenspiel" => strike("glockenspiel", Attack::Glockenspiel),
        "violin" => own("violin", Some("violin-2")),
        "viola" => own("viola", None),
        "violoncello" => own("cello", None),
        "contrabass" | "double-bass" => own("bass", None),
        "violins" => all("violins"),
        "violas" => all("violas"),
        "violoncellos" => all("cellos"),
        "contrabasses" => all("basses"),
        "flutes" => many("flute", "flute-2", 3),
        "clarinets" => many("clarinet", "clarinet-2", 3),
        "horns" => many("horn", "horn-2", 4),
        "trumpets" => many("trumpet", "trumpet-2", 3),
        "trombones" => many("trombone", "trombone-2", 3),
        _ => {
            let sound = velin_instruments::profile(profile)?.sound;
            if let Some(set) = guitar(sound, velin_instruments::program(profile)) {
                return Some(Role {
                    attack: Attack::Guitar,
                    ..own(set, None)
                });
            }
            return kin(sound).map(|(set, other)| wind(set, other));
        }
    };
    Some(named)
}
/// Gitarrensatz zu einer Klangkennung und dem üblichen Programm.
fn guitar(sound: &str, program: u8) -> Option<&'static str> {
    match sound.strip_prefix("pluck.guitar")? {
        ".electric" => Some("guitar-clean"),
        ".acoustic" => Some("guitar-steel"),
        ".nylon-string" => Some("guitar-nylon"),
        "" if program == 25 => Some("guitar-steel"),
        "" => Some("guitar-nylon"),
        _ => None,
    }
}
/// Bläsersatz zu einer Klangkennung aus `MusicXML`.
fn kin(sound: &str) -> Option<(&'static str, Option<&'static str>)> {
    let mut own = sound.split('.').skip(1);
    let (kind, mut form) = (own.next()?, own.next().unwrap_or(""));
    if matches!(kind, "flutes" | "reed") {
        let more = own.next().unwrap_or("");
        return Some(match (form, more) {
            ("flute", "piccolo") => ("piccolo", None),
            ("flute", "irish") => return None,
            ("flute", "alto") => ("alto-flute", None),
            ("flute", "") => ("flute", Some("flute-2")),
            ("flute", _) => ("bass-flute", None),
            ("oboe", "") => ("oboe", Some("oboe-2")),
            ("bassoon" | "contrabassoon", _) => ("bassoon", Some("bassoon-2")),
            ("clarinet", "eflat" | "piccolo") => ("eb-clarinet", None),
            ("clarinet", "bass" | "contra-alto" | "contrabass") => ("bass-clarinet", None),
            ("clarinet" | "basset-horn", _) => ("clarinet", Some("clarinet-2")),
            ("saxophone", "soprano" | "sopranino" | "sopraninissimo") => ("soprano-sax", None),
            ("saxophone", "alto" | "mezzo-soprano") => ("alto-sax", Some("alto-sax-2")),
            ("saxophone", "tenor" | "melody") => ("tenor-sax", Some("tenor-sax-2")),
            ("saxophone", "baritone" | "bass" | "contrabass" | "subcontrabass") => {
                ("baritone-sax", None)
            }
            _ => return None,
        });
    }
    if kind == "trombone" && matches!(form, "bass" | "contrabass") || kind == "cimbasso" {
        form = "bass";
    }
    Some(match (kind, form) {
        ("trombone" | "cimbasso", "bass") => ("bass-trombone", None),
        ("trombone", _) => ("trombone", Some("trombone-2")),
        ("trumpet", "baroque") => return None,
        ("trumpet" | "cornet" | "flugelhorn", _) => ("trumpet", Some("trumpet-2")),
        ("french-horn" | "vienna-horn" | "natural-horn" | "wagner-tuba" | "mellophone", _) => {
            ("horn", Some("horn-2"))
        }
        ("tuba" | "sousaphone" | "helicon" | "euphonium", _) => ("tuba", None),
        _ => return None,
    })
}
/// Gelesene Sätze. Wer einen zweiten braucht, wartet auf den ersten Leser.
static LOADED: Mutex<Vec<(&str, Arc<Set>)>> = Mutex::new(Vec::new());

/// Ein Spieler oder eine aufgenommene Gruppe an einem Kanal.
#[derive(Clone, Copy, Debug)]
struct Chair {
    channel: u16,
    name: &'static str,
    desk: u8,
    place: (u8, u8),
    role: Role,
}
/// Alle Spieler einer Partitur.
fn casting(score: &Score) -> Vec<Chair> {
    let mut all: Vec<Chair> = Vec::new();
    for (channel, part) in score.instruments.iter().enumerate() {
        let (Some(role), Ok(channel)) = (role(&part.profile_id), channel.try_into()) else {
            continue;
        };
        let other = role.other.filter(|o| has(o));
        for place in 0..role.players {
            let count = |name| all.iter().filter(|c| c.name == name).count();
            // Der zweite Spieler nimmt ein anderes Instrument.
            let name = match other {
                Some(other) if count(other) < count(role.set) => other,
                _ => role.set,
            };
            all.push(Chair {
                channel,
                name,
                desk: count(name).min(3) as u8,
                place: (place, role.players),
                role,
            });
        }
    }
    // Klingende Akkordsymbole einer Gitarre greift dieselbe Gitarre.
    let heard = score
        .marks
        .iter()
        .filter(|m| m.kind == MarkKind::ChordSymbol && m.playback == velin_model::PlaybackMode::On);
    let owner = heard.filter_map(|m| match m.scope {
        MarkScope::Instrument { instrument_id } => {
            let part = score.instruments.iter().find(|p| p.id() == instrument_id);
            role(&part?.profile_id)
        }
        _ => None,
    });
    let owner = owner.into_iter().next().filter(|r| r.attack.guitar());
    if let (Some(role), Ok(channel)) = (owner, score.instruments.len().try_into()) {
        all.push(Chair {
            channel,
            name: role.set,
            desk: 0,
            place: (0, 1),
            role,
        });
    }
    all
}
fn load(name: &'static str) -> Option<Arc<Set>> {
    let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(known) = loaded.iter().find(|l| l.0 == name) {
        return Some(known.1.clone());
    }
    let set = Arc::new(libraries().iter().find_map(|l| l.load(name))?);
    loaded.push((name, set.clone()));
    Some(set)
}
/// Eigene Aufnahmen einer Partitur, auf Wunsch nur die eines Kanals. Nicht
/// mehr gebrauchte Sätze werden frei.
pub(super) fn seats(score: &Score, only: Option<usize>) -> Vec<Seat> {
    let cast = casting(score);
    let wanted = |c: &&Chair| only.is_none_or(|o| usize::from(c.channel) == o);
    let seats = cast.iter().filter(wanted).filter_map(|chair| {
        Some(Seat {
            channel: chair.channel,
            set: load(chair.name)?,
            desk: chair.desk,
            group: chair.role.group,
            attack: chair.role.attack,
            place: chair.place,
            gain: 1.,
        })
    });
    let seats = seats.collect();
    let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
    loaded.retain(|l| cast.iter().any(|c| c.name == l.0) || Arc::strong_count(&l.1) > 1);
    seats
}
/// Liest die Klänge einer Partitur im Hintergrund, damit der erste Druck auf
/// Wiedergabe nicht wartet. `known` merkt sich die letzte Besetzung. Wahr,
/// wenn sie sich geändert hat.
pub(super) fn warm(score: &Score, known: &mut Vec<&'static str>) -> bool {
    let mut names: Vec<_> = casting(score).iter().map(|c| c.name).collect();
    names.sort_unstable();
    names.dedup();
    if names == *known || libraries().is_empty() {
        return false;
    }
    known.clone_from(&names);
    std::thread::spawn(move || {
        for name in names {
            load(name);
        }
    });
    true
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
        let cast = cast.iter().map(|c| (c.channel, c.role.set, c.role.group));
        let cast: Vec<_> = cast.collect();
        let expected = [
            (0, "violins", true),
            (1, "violins", true),
            (2, "violas", true),
            (3, "flute", false),
            (4, "bass", false),
        ];
        assert_eq!(cast, expected);
        let seats = sounds::seats(&e.session.document().scores[0], None);
        assert!(seats.len() <= 5);
    }

    /// Eine Bläsergruppe besteht aus Einzelnen, die sich unterscheiden.
    #[test]
    fn wind_sections_are_made_of_players() {
        let parts = ["horns", "bb-trumpet", "bb-trumpet", "bass-trombone"];
        let e = Editor::create(1, "4/4", "", &parts.map(str::to_owned)).unwrap();
        let cast = sounds::casting(&e.session.document().scores[0]);
        let of = |channel| cast.iter().filter(move |c| c.channel == channel);
        assert_eq!(of(0).count(), 4);
        let horns: std::collections::BTreeSet<_> = of(0).map(|c| (c.name, c.desk)).collect();
        assert_eq!(horns.len(), 4);
        let single = |c: u16| of(c).map(|c| (c.name, c.desk)).next().unwrap();
        assert_ne!(single(1), single(2));
        assert_eq!(single(3).0, "bass-trombone");
        assert!(
            cast.iter()
                .all(|c| c.role.attack == velin_audio::Attack::Wind)
        );
    }

    #[test]
    fn the_new_recordings_follow_the_selected_profile() {
        use velin_audio::Attack;
        for (profile, set, attack) in [
            ("piano", "piano", Attack::Piano),
            ("upright-piano", "piano", Attack::Piano),
            ("harp", "harp", Attack::Harp),
            ("marimba", "marimba", Attack::Marimba),
            ("marimba-single", "marimba", Attack::Marimba),
            ("glockenspiel", "glockenspiel", Attack::Glockenspiel),
            ("xylophone", "xylophone", Attack::Xylophone),
            ("12-string-guitar", "guitar-steel", Attack::TwelveString),
        ] {
            let e = Editor::create(1, "4/4", "", &[profile.to_owned()]).unwrap();
            let score = &e.session.document().scores[0];
            let cast = sounds::casting(score);
            assert_eq!(cast.len(), 1);
            assert_eq!((cast[0].name, cast[0].role.attack), (set, attack));
            if std::env::var_os("VELIN_STRINGS").is_some() {
                let seats = sounds::seats(score, None);
                assert_eq!(seats.len(), 1, "{profile}");
                assert_eq!(seats[0].attack, attack);
            }
        }
        for other in ["electric-piano", "toy-piano", "honky-tonk-piano"] {
            assert!(sounds::role(other).is_none());
        }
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
