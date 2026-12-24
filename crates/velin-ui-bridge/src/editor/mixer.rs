//! Mischer nach W08: ein Zug je Instrument, dazu Akkordsymbole, Metronom,
//! Hall und Summe. Beim Ziehen ändert sich nur das Pult, erst das Loslassen
//! schreibt einen Schritt in die Partitur.
use super::*;
use velin_audio::Desk;
use velin_command::SetMixerCommand;
use velin_model::{Document, MixerTarget, MixerTrack, Plugin};

#[derive(Clone, Copy, Deserialize)]
pub(super) struct Change {
    /// Nummer des Zugs in der Reihenfolge der Anzeige.
    strip: usize,
    /// Dezibel in Zehnteln.
    volume: Option<i64>,
    /// −100 bis 100.
    pan: Option<i64>,
    /// Anteil zum Hall in Zehnteln, −600 schaltet ihn ab.
    hall: Option<i64>,
    mute: Option<bool>,
    solo: Option<bool>,
    /// Nur hören, noch nicht schreiben.
    #[serde(default)]
    pub live: bool,
}

/// Wählt das Instrument eines Zugs oder merkt sich dessen Einstellungen.
#[derive(Deserialize)]
pub(super) struct Voice {
    strip: usize,
    /// Leer steht für den eigenen Klang.
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    state: String,
}
/// Größte gespeicherte Einstellung eines Instruments.
const STATE: usize = 48 * 1024 * 1024;
/// Kurze Kennung, an der sich geänderte Einstellungen erkennen lassen.
fn mark(state: &str) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    state.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

/// Alle Züge in Partiturreihenfolge, fehlende mit ihren Vorgaben.
fn strips(document: &Document) -> Result<Vec<MixerTrack>> {
    let score = document.scores.first().ok_or("Die Partitur fehlt.")?;
    let find = |target| document.mixer.tracks.iter().find(|t| t.target == target);
    let mut list = Vec::with_capacity(score.instruments.len() + 3);
    for part in &score.instruments {
        let target = MixerTarget::Instrument {
            instrument_id: part.id(),
        };
        list.push(find(target).ok_or("Der Kanalzug fehlt.")?.clone());
    }
    for (target, name) in [
        (MixerTarget::ChordSymbols, "Akkordsymbole"),
        (MixerTarget::Metronome, "Metronom"),
        (MixerTarget::Aux { index: 1 }, "Hall"),
        (MixerTarget::Master, "Summe"),
    ] {
        list.push(match find(target) {
            Some(track) => track.clone(),
            None => {
                let mut track = MixerTrack::new(id()?, name, target);
                track.volume_decibels = Rational64::new(home(target), 1)?;
                track
            }
        });
    }
    Ok(list)
}
/// Vorgabe in Dezibel.
fn home(target: MixerTarget) -> i64 {
    if target == MixerTarget::Metronome {
        -12
    } else {
        0
    }
}
/// Vorgabe des Anteils zum Hall in Dezibel, nur für Züge mit Instrument.
const HALL: i64 = -18;
fn plays(track: &MixerTrack) -> bool {
    !matches!(
        track.target,
        MixerTarget::Metronome | MixerTarget::Master | MixerTarget::Aux { .. }
    )
}
/// Zehntel Dezibel zum Hall.
fn hall(track: &MixerTrack) -> Option<i64> {
    let own = track
        .hall_decibels
        .map(|d| (10. * number(d)).round() as i64);
    plays(track).then(|| own.unwrap_or(10 * HALL))
}
fn sends(list: &[MixerTrack]) -> Vec<f32> {
    let share = |t| hall(t).filter(|h| *h > -600);
    let factor = |h: i64| 10_f64.powf(h as f64 / 200.) as f32;
    list.iter().map(|t| share(t).map_or(0., factor)).collect()
}
fn apply(list: &mut [MixerTrack], change: &Change) -> Result<()> {
    let track = list.get_mut(change.strip);
    let track = track.ok_or("Diesen Kanalzug gibt es nicht.")?;
    if let Some(volume) = change.volume {
        if !(-600..=120).contains(&volume) {
            return Err("Pegel von −60 bis +12 dB wählen.".into());
        }
        track.volume_decibels = Rational64::new(volume, 10)?;
    }
    if let Some(pan) = change.pan {
        if !(-100..=100).contains(&pan) {
            return Err("Panorama von −100 bis 100 wählen.".into());
        }
        track.pan = Rational64::new(pan, 1)?;
    }
    if let Some(share) = change.hall {
        if !plays(track) {
            return Err("Dieser Zug speist keinen Hall.".into());
        }
        if !(-600..=120).contains(&share) {
            return Err("Anteil von −60 bis +12 dB wählen.".into());
        }
        track.hall_decibels = Some(Rational64::new(share, 10)?);
    }
    track.muted = change.mute.unwrap_or(track.muted);
    track.solo = change.solo.unwrap_or(track.solo);
    Ok(())
}
fn number(value: Rational64) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}
/// Faktoren links und rechts. Stumm gewinnt gegen Solo, Metronom, Hall
/// und Summe nehmen am Solo nicht teil.
fn gains(list: &[MixerTrack]) -> Vec<[f32; 2]> {
    let apart = |t: &MixerTrack| !plays(t);
    let solo = list.iter().any(|t| t.solo && !apart(t));
    let gain = |track: &MixerTrack| {
        if track.muted || (solo && !track.solo && !apart(track)) {
            return [0.; 2];
        }
        let level = 10_f64.powf(number(track.volume_decibels) / 20.);
        // Bei Mitte unverändert, die abgewandte Seite fällt per Cosinus.
        let pan = number(track.pan) / 100.;
        let side = |away: f64| (level * (away.max(0.) * std::f64::consts::FRAC_PI_2).cos()) as f32;
        let far = |away: f64| if away >= 1. { 0. } else { side(away) };
        [far(pan), far(-pan)]
    };
    list.iter().map(gain).collect()
}

impl Editor {
    /// Eigenes Pult mit den geschriebenen Werten.
    pub(super) fn desk(&self) -> Result<Desk> {
        let list = strips(self.session.document())?;
        Ok(if self.hall {
            Desk::with_hall(&gains(&list), &sends(&list))
        } else {
            Desk::new(&gains(&list))
        })
    }
    pub(super) fn mixer(&self) -> Result<Value> {
        let document = self.session.document();
        let score = document.scores.first().ok_or("Die Partitur fehlt.")?;
        let names = ensemble::list(score);
        let list = strips(document)?;
        let rows = list.iter().enumerate().map(|(i, track)| {
            let name = names["instruments"][i]["name"].as_str();
            json!({
                "name": name.unwrap_or(&track.name),
                "kind": match track.target {
                    MixerTarget::ChordSymbols => "chords",
                    MixerTarget::Metronome => "click",
                    MixerTarget::Master => "master",
                    MixerTarget::Aux { .. } => "hall",
                    _ => "part",
                },
                "volume": (number(track.volume_decibels) * 10.).round() as i64,
                "home": 10 * home(track.target),
                "pan": number(track.pan).round() as i64,
                "hall": hall(track), "hall_home": 10 * HALL,
                "mute": track.muted, "solo": track.solo,
                "plugin": track.plugin.as_ref().map(|p| &*p.name),
            })
        });
        Ok(json!({"strips": rows.collect::<Vec<_>>()}))
    }
    /// Fremde Instrumente je Kanal. Die Einstellungen selbst gibt es einzeln.
    pub(super) fn voices(&self, strip: Option<usize>) -> Result<Value> {
        let list = strips(self.session.document())?;
        if let Some(strip) = strip {
            let plugin = list.get(strip).and_then(|t| t.plugin.as_ref());
            return Ok(json!({"state": plugin.map(|p| &*p.state)}));
        }
        let rows = list.iter().enumerate().filter_map(|(i, track)| {
            let own = track.plugin.as_ref()?;
            Some(
                json!({"strip": i, "key": track.id(), "id": own.id, "name": own.name,
                "mark": mark(&own.state)}),
            )
        });
        Ok(json!({"voices": rows.collect::<Vec<_>>()}))
    }
    pub(super) fn voice(&mut self, wanted: Voice) -> Result<()> {
        let mut list = strips(self.session.document())?;
        let track = list.get_mut(wanted.strip);
        let track = track.ok_or("Diesen Kanalzug gibt es nicht.")?;
        if !plays(track) {
            return Err("Dieser Zug hat kein Instrument.".into());
        }
        if wanted.state.len() > STATE {
            return Err("Die Einstellungen des Instruments sind zu groß.".into());
        }
        track.plugin = (!wanted.id.is_empty()).then(|| Plugin {
            id: wanted.id,
            name: wanted.name,
            state: wanted.state.into(),
        });
        self.write(list, wanted.strip)
    }
    /// Spitzen je Zug als Zehntel Dezibel, ab −60.
    pub(super) fn meters(&self) -> Value {
        let level = |peak: f32| (200. * f64::from(peak.max(1e-3)).log10()).round() as i64;
        let peaks = self.desk.borrow().peaks().into_iter();
        json!({"peaks": peaks.map(|p| p.map(level)).collect::<Vec<_>>()})
    }
    pub(super) fn mix(&mut self, change: &Change) -> Result<()> {
        let mut list = strips(self.session.document())?;
        apply(&mut list, change)?;
        self.desk.borrow().set(&gains(&list));
        self.desk.borrow().send(&sends(&list));
        if change.live {
            return Ok(());
        }
        self.write(list, change.strip)
    }
    fn write(&mut self, list: Vec<MixerTrack>, strip: usize) -> Result<()> {
        // Unveränderte Vorgaben brauchen keinen Eintrag in der Datei.
        let known = &self.session.document().mixer.tracks;
        let written = |t: &MixerTrack| known.iter().any(|k| k.id() == t.id());
        let mut all = known.clone();
        for (i, track) in list.into_iter().enumerate() {
            if written(&track) {
                let own = all.iter_mut().find(|k| k.id() == track.id());
                *own.ok_or("Der Kanalzug fehlt.")? = track;
            } else if i == strip {
                all.push(track);
            }
        }
        if all != *known {
            self.session.execute(Box::new(SetMixerCommand::new(all)))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    /// Jedes Instrument spielt allein einen Takt, in Partiturreihenfolge.
    fn relay(parts: &[&str]) -> Editor {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":parts.len(),"meter":"4/4","title":"Mischer","ensemble":parts}),
        );
        for staff in 0..parts.len() {
            ok(
                &mut e,
                json!({"op":"insert","staff":staff,"slot":staff*192 * U,"pitch":2,"length":0}),
            );
        }
        e
    }
    /// Ein fremdes Instrument überlebt Speichern und Rückgängig.
    #[test]
    fn a_plugin_belongs_to_its_strip() {
        let mut e = relay(&["violin", "violoncello"]);
        let voices = |e: &mut Editor| ok(e, json!({"op":"voices"}))["voices"].clone();
        assert_eq!(voices(&mut e), json!([]));
        ok(
            &mut e,
            json!({"op":"voice","strip":1,"id":"au:x","name":"Probe","state":"QUJD"}),
        );
        let list = voices(&mut e);
        assert_eq!(
            (&list[0]["strip"], &list[0]["id"]),
            (&json!(1), &json!("au:x"))
        );
        assert_eq!(
            ok(&mut e, json!({"op":"voices","strip":1}))["state"],
            "QUJD"
        );
        let strips = ok(&mut e, json!({"op":"mixer"}))["strips"].clone();
        assert_eq!(
            (&strips[0]["plugin"], &strips[1]["plugin"]),
            (&Value::Null, &json!("Probe"))
        );
        let path = std::env::temp_dir().join(format!("velin-{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(voices(&mut e), json!([]));
        ok(&mut e, json!({"op":"open","path":path}));
        assert_eq!(voices(&mut e), list);
        std::fs::remove_file(path).unwrap();
        let bad = json!({"op":"voice","strip":3,"id":"au:x"}).to_string();
        assert!(e.request(bad.as_bytes()).get("error").is_some());
    }
    /// Lautstärke links und rechts je Takt.
    fn heard(e: &Editor, bars: usize) -> Vec<[f32; 2]> {
        let mut player = e.player(0, 1., None, false, Vec::new()).unwrap();
        let bar = |_| {
            let mut sound = vec![0.; 192_000];
            player.render(&mut sound);
            let side = |i: usize| sound[i..].iter().step_by(2).map(|x| x * x).sum::<f32>();
            [side(0).sqrt(), side(1).sqrt()]
        };
        (0..bars).map(bar).collect()
    }
    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1e-3 * a.abs().max(b.abs())
    }

    /// MS-263: Pegel und Panorama wirken nur auf ihren Zug.
    #[test]
    fn a_strip_moves_only_its_instrument() {
        let mut e = relay(&["flute", "oboe"]);
        let before = heard(&e, 2);
        ok(&mut e, json!({"op":"mix","strip":0,"volume":-60}));
        ok(&mut e, json!({"op":"mix","strip":1,"pan":100}));
        let after = heard(&e, 2);
        let half = 10_f32.powf(-6. / 20.);
        assert!(near(after[0][0], before[0][0] * half));
        assert!(near(after[0][1], before[0][1] * half));
        assert_eq!(after[1][0], 0.);
        assert!(near(after[1][1], before[1][1]));
        let state = ok(&mut e, json!({"op":"mixer"}));
        assert_eq!(state["strips"].as_array().unwrap().len(), 6);
        assert_eq!(state["strips"][0]["volume"], -60);
        assert_eq!(state["strips"][1]["pan"], 100);
        // Ein Schritt zurück stellt genau die letzte Änderung wieder her.
        ok(&mut e, json!({"op":"undo"}));
        assert!(near(heard(&e, 2)[1][0], before[1][0]));
    }
    /// MS-264: Zwei Solozüge, einer davon stumm.
    #[test]
    fn mute_wins_over_solo() {
        let mut e = relay(&["flute", "oboe", "violoncello"]);
        ok(&mut e, json!({"op":"mix","strip":0,"solo":true}));
        ok(&mut e, json!({"op":"mix","strip":1,"solo":true}));
        ok(&mut e, json!({"op":"mix","strip":0,"mute":true}));
        let levels = heard(&e, 3);
        assert_eq!((levels[0], levels[2]), ([0.; 2], [0.; 2]));
        assert!(levels[1][0] > 0.1);
    }
    /// MS-265: Die Summe senkt alle gleich, die Regler bleiben stehen.
    #[test]
    fn the_master_lowers_everything_alike() {
        let mut e = relay(&["flute", "oboe"]);
        ok(&mut e, json!({"op":"mix","strip":1,"volume":-30}));
        let before = heard(&e, 2);
        ok(&mut e, json!({"op":"mix","strip":5,"volume":-120}));
        let after = heard(&e, 2);
        for (a, b) in after.iter().flatten().zip(before.iter().flatten()) {
            assert!(near(*a, b * 10_f32.powf(-12. / 20.)));
        }
        let path = std::env::temp_dir().join(format!("{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        let state = ok(&mut e, json!({"op":"mixer"}));
        let volumes: Vec<_> = (0..6)
            .map(|i| state["strips"][i]["volume"].clone())
            .collect();
        assert_eq!(json!(volumes), json!([0, -30, 0, -120, 0, -120]));
    }
    /// MS-267: Zwei Instrumente am Hall, ein Anteil auf null.
    #[test]
    fn only_a_raised_send_feeds_the_hall() {
        let mut e = relay(&["flute", "oboe"]);
        let dry = heard(&e, 2);
        e.hall = true;
        // Beide Instrumente ruhen, zu hören bleibt nur der Hall.
        let wet = |e: &Editor, bar: usize| {
            let mut player = e.player(0, 1., None, true, Vec::new()).unwrap();
            let mut sound = vec![0.; 192_000 * bar + 20_000];
            player.render(&mut sound);
            let rest = &sound[192_000 * bar + 10_000..];
            rest.iter().map(|x| x * x).sum::<f32>().sqrt()
        };
        assert!(heard(&e, 2)[0][0] > 0.1);
        ok(&mut e, json!({"op":"mix","strip":0,"hall":-600}));
        // Takt 1 speist nichts mehr, Takt 2 weiterhin.
        let first = heard(&e, 2);
        assert_eq!(first[0], dry[0]);
        assert_ne!(first[1], dry[1]);
        let normal = wet(&e, 2);
        assert!(normal > 1e-3, "{normal}");
        // Hinter dem Regler: Ein leiser Zug speist entsprechend weniger.
        ok(&mut e, json!({"op":"mix","strip":1,"volume":-200}));
        assert!((wet(&e, 2) / normal - 0.1).abs() < 0.002);
        ok(&mut e, json!({"op":"undo"}));
        // Solo lässt den Hall offen, der stumme Rückweg gibt nur Trockenes.
        ok(&mut e, json!({"op":"mix","strip":1,"solo":true}));
        assert!((wet(&e, 2) / normal - 1.).abs() < 1e-3);
        ok(&mut e, json!({"op":"undo"}));
        ok(&mut e, json!({"op":"mix","strip":4,"mute":true}));
        assert_eq!(heard(&e, 2), dry);
        let rows = ok(&mut e, json!({"op":"mixer"}))["strips"].clone();
        let shares: Vec<_> = (0..6).map(|i| rows[i]["hall"].clone()).collect();
        assert_eq!(json!(shares), json!([-600, -180, -180, null, null, null]));
        let bad = json!({"op":"mix","strip":3,"hall":0}).to_string();
        assert!(e.request(bad.as_bytes()).get("error").is_some());
    }
    /// Ziehen wirkt im laufenden Klang gleitend und ohne eigenen Schritt.
    #[test]
    fn dragging_is_heard_without_a_written_step() {
        let mut e = relay(&["flute"]);
        let saved = e.session.revision();
        let mut player = e.player(0, 1., None, false, Vec::new()).unwrap();
        let mut sound = vec![0.; 20_000];
        player.render(&mut sound);
        let peaks = e.request(br#"{"op":"meters"}"#);
        assert!(peaks["peaks"][0][0].as_i64().unwrap() > -400);
        ok(
            &mut e,
            json!({"op":"mix","strip":0,"mute":true,"live":true}),
        );
        assert_eq!(e.session.revision(), saved);
        player.render(&mut sound);
        assert!(sound[..200].iter().any(|x| x.abs() > 0.01));
        assert!(sound[480..].iter().all(|x| x.abs() < 1e-6));
        // Eine Ausgabe als Datei folgt nur den geschriebenen Werten.
        let mut export = e.player(0, 1., None, true, Vec::new()).unwrap();
        export.render(&mut sound);
        assert!(sound.iter().any(|x| x.abs() > 0.05));
    }
}
