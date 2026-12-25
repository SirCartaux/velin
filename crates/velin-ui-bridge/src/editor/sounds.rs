//! Klangbank des Betriebssystems. Sie wird nur gelesen, nie weitergegeben.
use std::sync::{Arc, OnceLock};
use velin_audio::Bank;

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

#[cfg(test)]
mod tests {
    use super::super::*;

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
