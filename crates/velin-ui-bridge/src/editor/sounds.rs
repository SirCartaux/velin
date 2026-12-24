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
        for profile in velin_instruments::PROFILES {
            let mut e = Editor::create(1, "4/4", "", &[profile.id.to_owned()]).unwrap();
            ask(&mut e, json!({"op":"recorded","on":true}));
            let key = i32::from(u16::midpoint(
                profile.comfortable.0.into(),
                profile.comfortable.1.into(),
            ));
            let pitch = (key - 60).div_euclid(12) * 7 + 2;
            let note = if velin_instruments::beats(profile.id).is_empty() {
                json!({"op":"insert","staff":0,"slot":0,"pitch":pitch,"length":-1})
            } else {
                json!({"op":"strike","staff":0,"slot":0,"midi":[38, 63],"length":-1})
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
            assert!(loud > 0.004 && peak < 0.8, "{} {loud} {peak}", profile.id);
        }
    }
}
