//! Mischer nach W08: ein Zug je Instrument, dazu Akkordsymbole, Metronom,
//! Hall und Summe. Beim Ziehen ändert sich nur das Pult, erst das Loslassen
//! schreibt einen Schritt in die Partitur.
use super::*;
use velin_audio::{Desk, Front, Kind, Slot};
use velin_command::SetMixerCommand;
use velin_model::{Document, Insert, MixerTarget, MixerTrack, Plugin, Temperament, Tuning};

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
    /// Vorn steht immer nur ein Instrument.
    front: Option<bool>,
    /// Wie weit vorn, in Prozent.
    depth: Option<u16>,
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
/// Gewünschte Stimmung, was fehlt, bleibt.
#[derive(Deserialize)]
pub(super) struct Pitch {
    /// Kammerton in Zehntelhertz.
    reference: Option<u16>,
    temperament: Option<String>,
    /// Grundton als Halbton über C.
    root: Option<u8>,
    /// Eigene Abweichungen in Zehntelcent, ab C.
    own: Option<[i16; 12]>,
    /// Kennung einer fertigen Tabelle wie `w22`.
    preset: Option<String>,
    /// Versatz aller Töne in Zehntelcent.
    shift: Option<i16>,
}
const TEMPERAMENTS: [(&str, Temperament); 7] = [
    ("equal", Temperament::Equal),
    ("pythagorean", Temperament::Pythagorean),
    ("pure", Temperament::Pure),
    ("meantone", Temperament::Meantone),
    ("werckmeister", Temperament::Werckmeister),
    ("kirnberger", Temperament::Kirnberger),
    ("vallotti", Temperament::Vallotti),
];
pub(super) fn tune(session: &mut DocumentSession, wish: &Pitch) -> Result<()> {
    let old = session.document().mixer.tuning;
    let mut new = old.unwrap_or_default();
    new.reference = wish.reference.unwrap_or(new.reference);
    new.root = wish.root.unwrap_or(new.root);
    if let Some(name) = &wish.temperament {
        let own = TEMPERAMENTS.iter().find(|t| t.0 == name);
        new.temperament = own.ok_or("Diese Stimmung gibt es nicht.")?.1;
    }
    new.shift = wish.shift.unwrap_or(new.shift);
    if let Some(id) = &wish.preset {
        let own = velin_tuning::PRESETS.iter().find(|p| p.id == id);
        new.temperament = Temperament::Own(own.ok_or("Diese Stimmung gibt es nicht.")?.steps);
    }
    if let Some(own) = wish.own {
        new.temperament = Temperament::Own(own);
    }
    if !new.is_valid() {
        return Err("Der Kammerton liegt zwischen 380 und 480 Hz, eigene Abweichungen und der Versatz höchstens bei 100 Cent.".into());
    }
    let new = Some(new).filter(|t| *t != Tuning::default());
    if new != old {
        session.execute(Box::new(SetMixerCommand::tuning(new)))?;
    }
    Ok(())
}
fn tuning(own: Option<Tuning>) -> Value {
    let own = own.unwrap_or_default();
    let name = TEMPERAMENTS.iter().find(|t| t.1 == own.temperament);
    let cents = velin_tuning::cents(own.temperament);
    let preset = velin_tuning::PRESETS.iter();
    let mut preset = preset.filter(|p| own.temperament == Temperament::Own(p.steps));
    json!({"reference":own.reference,"temperament":name.map_or("own", |t| t.0),"root":own.root,
        "preset":preset.next().map_or("", |p| p.id),"shift":own.shift,
        "cents":cents.map(|c| (c * 10.).round() as i64)})
}
/// Alle fertigen Tabellen mit ihren Namen.
pub(super) fn tunings() -> Value {
    let all = velin_tuning::PRESETS.iter();
    let all = all.map(|p| json!({"id":p.id,"name":p.names.0,"english":p.names.1,"cents":p.steps}));
    json!({"tunings":all.collect::<Vec<_>>()})
}
/// Abweichung der zwölf Töne in Halbtönen, sonst gleichstufig bei 440 Hz.
pub(super) fn offsets(tuning: Option<Tuning>) -> [f64; 12] {
    tuning.map_or([0.; 12], |t| velin_tuning::offsets(&t))
}
/// Ändert die Effektkette eines Zugs.
#[derive(Deserialize)]
pub(super) struct Rack {
    strip: usize,
    #[serde(flatten)]
    step: Step,
}
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Step {
    /// Hängt einen Effekt an, `id` und `name` nennen einen fremden.
    Add {
        kind: String,
        #[serde(default)]
        id: String,
        #[serde(default)]
        name: String,
    },
    Remove {
        place: usize,
    },
    Move {
        place: usize,
        to: usize,
    },
    Bypass {
        place: usize,
        on: bool,
    },
    Knob {
        place: usize,
        knob: usize,
        value: i32,
        /// Nur hören, noch nicht schreiben.
        #[serde(default)]
        live: bool,
    },
    /// Merkt sich die Einstellungen eines fremden Effekts.
    State {
        place: usize,
        state: String,
    },
}
impl Rack {
    pub fn live(&self) -> bool {
        matches!(self.step, Step::Knob { live: true, .. })
    }
}
fn kind(insert: &Insert) -> Option<Kind> {
    let all = Kind::OWN.into_iter().chain([Kind::Foreign]);
    all.into_iter().find(|k| k.id() == insert.kind)
}
/// Unbekannte Effekte lassen den Klang unverändert.
fn slot(insert: &Insert) -> Slot {
    let on = !insert.bypassed;
    match kind(insert) {
        Some(kind) => Slot::new(kind, on, &insert.values),
        None => Slot::new(Kind::Foreign, false, &[]),
    }
}
fn racks(list: &[MixerTrack]) -> Vec<Vec<Slot>> {
    let rack = |t: &MixerTrack| t.inserts.iter().map(slot).collect();
    list.iter().map(rack).collect()
}
/// Alle Reglerwerte, fehlende mit ihrer Vorgabe.
fn values(insert: &Insert) -> Vec<i32> {
    let knobs = kind(insert).map_or(&[][..], Kind::knobs).iter().enumerate();
    let value = |(i, k): (usize, &velin_audio::Knob)| insert.values.get(i).map_or(k.home, |v| *v);
    knobs.map(value).collect()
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
pub(super) fn strips(document: &Document) -> Result<Vec<MixerTrack>> {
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
pub(super) fn usual() -> Result<Rational64> {
    Ok(Rational64::new(HALL, 1)?)
}
pub(super) fn plays(track: &MixerTrack) -> bool {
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
/// Übliche Tiefe, im Export heißt sie „deutlich“.
const DEPTH: u16 = 100;
/// Der Mischer, wie er klingt, wenn ein Instrument vorn steht. Es gilt dieselbe
/// Bühne wie für eine Übefassung, nur Stumm und Solo gehen vor.
fn staged(list: Vec<MixerTrack>) -> Result<(Vec<MixerTrack>, Option<Front>)> {
    let solo = list.iter().any(|t| t.solo && plays(t));
    let own = list
        .iter()
        .position(|t| t.front && !t.muted && (t.solo || !solo));
    let Some(own) = own else {
        return Ok((list, None));
    };
    let wish = practice::Practice::ahead(own, list[own].front_depth.unwrap_or(DEPTH));
    let mut heard = list.clone();
    wish.arrange(&mut heard)?;
    for (track, old) in heard.iter_mut().zip(&list) {
        (track.muted, track.solo) = (old.muted, old.solo);
    }
    Ok((heard, wish.front()))
}
fn apply(list: &mut [MixerTrack], change: &Change) -> Result<()> {
    if change.front == Some(true) {
        list.iter_mut().for_each(|t| t.front = false);
    }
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
    if change.front.is_some() || change.depth.is_some() {
        if !matches!(track.target, MixerTarget::Instrument { .. }) {
            return Err("Nur ein Instrument kann vorn stehen.".into());
        }
        if change.depth.is_some_and(|d| !(10..=200).contains(&d)) {
            return Err("Tiefe von 10 bis 200 % wählen.".into());
        }
        track.front = change.front.unwrap_or(track.front);
        track.front_depth = change.depth.or(track.front_depth).filter(|d| *d != DEPTH);
    }
    Ok(())
}
pub(super) fn number(value: Rational64) -> f64 {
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
    /// In einer Einzelstimme steht deren Instrument von selbst vorn. Das
    /// gehört zur Ansicht und ändert nichts an der Partitur.
    fn lean(&self, list: &mut [MixerTrack]) -> Result<()> {
        let score = self.session.document().scores.first();
        let score = score.ok_or("Die Partitur fehlt.")?;
        let Some(part) = self.lens.part(score) else {
            return Ok(());
        };
        let own = self.forward.unwrap_or(Some(score.instruments[part].id()));
        for track in list {
            track.front = matches!(track.target,
                MixerTarget::Instrument { instrument_id } if Some(instrument_id) == own);
        }
        Ok(())
    }
    /// Stellt das laufende Pult auf den Mischer dieser Ansicht.
    pub(super) fn hear(&self) -> Result<()> {
        self.sound(strips(self.session.document())?)
    }
    fn sound(&self, mut list: Vec<MixerTrack>) -> Result<()> {
        self.lean(&mut list)?;
        let (heard, front) = staged(list)?;
        let desk = self.desk.borrow();
        desk.set(&gains(&heard));
        desk.send(&sends(&heard));
        desk.put(front);
        Ok(())
    }
    /// Eigenes Pult mit den geschriebenen Werten. Eine Ausgabe klingt wie die
    /// Partitur, gleich welche Ansicht offen ist.
    pub(super) fn desk(&self, wish: practice::Practice, export: bool) -> Result<Desk> {
        let mut list = strips(self.session.document())?;
        if !export {
            self.lean(&mut list)?;
        }
        wish.arrange(&mut list)?;
        let front;
        (list, front) = match wish.part {
            Some(_) => (list, wish.front()),
            None => staged(list)?,
        };
        let desk = if self.hall {
            Desk::with_hall(&gains(&list), &sends(&list))
        } else {
            Desk::new(&gains(&list))
        };
        desk.put(front);
        Ok(desk.with_racks(racks(&list)))
    }
    pub(super) fn mixer(&self) -> Result<Value> {
        let document = self.session.document();
        if document.scores.is_empty() {
            return Err("Die Partitur fehlt.".into());
        }
        let names = ensemble::list(document, &lens::Lens::default());
        let mut list = strips(document)?;
        self.lean(&mut list)?;
        let pitch = tuning(document.mixer.tuning);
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
                "front": track.front, "depth": track.front_depth.unwrap_or(DEPTH),
                "plugin": track.plugin.as_ref().map(|p| &*p.name),
                "voice": track.plugin.as_ref().map(|p| &*p.id),
                "missing": track.plugin.as_ref().is_some_and(|p| self.missing(p)),
                "inserts": track.inserts.iter().map(|own| json!({
                    "kind": own.kind, "on": !own.bypassed, "values": values(own),
                    "name": match (&own.plugin, kind(own)) {
                        (Some(plugin), _) => &*plugin.name,
                        (None, Some(kind)) => kind.name(),
                        _ => "Unbekannter Effekt",
                    },
                })).collect::<Vec<_>>(),
            })
        });
        let effects = Kind::OWN.map(|kind| {
            let knobs = kind.knobs().iter();
            let knobs = knobs.map(|k| {
                json!({"name": k.name, "unit": k.unit, "least": k.least,
                    "most": k.most, "home": k.home})
            });
            json!({"kind": kind.id(), "name": kind.name(), "knobs": knobs.collect::<Vec<_>>()})
        });
        Ok(json!({"strips": rows.collect::<Vec<_>>(), "effects": effects, "tuning": pitch}))
    }
    /// Fremde Instrumente je Kanal und Effekte mit ihrem Platz. Die
    /// Einstellungen selbst gibt es einzeln.
    pub(super) fn voices(&self, strip: Option<usize>, place: Option<usize>) -> Result<Value> {
        let list = strips(self.session.document())?;
        if let Some(strip) = strip {
            let plugin = list.get(strip).and_then(|t| match place {
                Some(place) => t.inserts.get(place)?.plugin.as_ref(),
                None => t.plugin.as_ref(),
            });
            return Ok(json!({"state": plugin.map(|p| &*p.state)}));
        }
        let row = |strip: usize, key, place: Option<usize>, own: &Plugin| {
            json!({"strip": strip, "place": place, "key": key, "id": own.id,
                "name": own.name, "mark": mark(&own.state)})
        };
        let rows =
            list.iter().enumerate().flat_map(|(i, track)| {
                let voice = track
                    .plugin
                    .iter()
                    .filter(|p| !banks::is(p))
                    .map(move |p| row(i, track.id(), None, p));
                let effects = track.inserts.iter().enumerate();
                voice.chain(effects.filter_map(move |(k, own)| {
                    Some(row(i, own.id(), Some(k), own.plugin.as_ref()?))
                }))
            });
        let problems = self.banks(self.session.document()).1;
        Ok(json!({"voices": rows.collect::<Vec<_>>(), "problems": problems}))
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
    pub(super) fn rack(&mut self, change: Rack) -> Result<()> {
        let mut list = strips(self.session.document())?;
        let track = list.get_mut(change.strip);
        let track = track.ok_or("Diesen Kanalzug gibt es nicht.")?;
        let chain = &mut track.inserts;
        let gone = "Diesen Effekt gibt es nicht.";
        let live = change.live();
        // Regler wirken sofort, ein neuer Aufbau erst mit dem nächsten Start.
        let mut heard = None;
        match change.step {
            Step::Add {
                kind: wanted,
                id: plugin,
                name,
            } => {
                if chain.len() >= Insert::MOST {
                    return Err("Je Zug sind 16 Effekte möglich.".into());
                }
                let mut own = Insert::new(id()?, wanted);
                match kind(&own) {
                    Some(Kind::Limiter) if track.target != MixerTarget::Master => {
                        return Err("Der Limiter gehört auf die Summe.".into());
                    }
                    Some(Kind::Foreign) if plugin.is_empty() => {
                        return Err("Einen Effekt wählen.".into());
                    }
                    Some(Kind::Foreign) => {
                        own.plugin = Some(Plugin {
                            id: plugin,
                            name,
                            state: "".into(),
                        });
                    }
                    Some(_) => own.values = values(&own),
                    None => return Err("Diesen Effekt kennt Vélin nicht.".into()),
                }
                chain.push(own);
            }
            Step::Remove { place } if place < chain.len() => {
                chain.remove(place);
            }
            Step::Move { place, to } if place.max(to) < chain.len() => {
                let own = chain.remove(place);
                chain.insert(to, own);
            }
            Step::Bypass { place, on } => {
                chain.get_mut(place).ok_or(gone)?.bypassed = on;
                heard = Some(place);
            }
            Step::Knob {
                place, knob, value, ..
            } => {
                let own = chain.get_mut(place).ok_or(gone)?;
                let knobs = kind(own).map_or(&[][..], Kind::knobs);
                let bounds = knobs.get(knob).ok_or("Diesen Regler gibt es nicht.")?;
                if !(bounds.least..=bounds.most).contains(&value) {
                    return Err("Der Wert liegt außerhalb des Reglers.".into());
                }
                own.values = values(own);
                own.values[knob] = value;
                heard = Some(place);
            }
            Step::State { place, state } => {
                if state.len() > STATE {
                    return Err("Die Einstellungen des Effekts sind zu groß.".into());
                }
                let own = chain.get_mut(place).and_then(|e| e.plugin.as_mut());
                own.ok_or(gone)?.state = state.into();
            }
            _ => return Err(gone.into()),
        }
        if let Some(place) = heard {
            let own = &chain[place];
            let desk = self.desk.borrow();
            desk.tune(change.strip, place, !own.bypassed, &own.values);
        }
        if live {
            return Ok(());
        }
        self.write(list, change.strip)
    }
    /// Spitzen je Zug als Zehntel Dezibel, ab −60.
    pub(super) fn meters(&self) -> Value {
        let level = |peak: f32| (200. * f64::from(peak.max(1e-3)).log10()).round() as i64;
        let desk = self.desk.borrow();
        let peaks = desk.peaks().into_iter();
        json!({"peaks": peaks.map(|p| p.map(level)).collect::<Vec<_>>(), "reductions": desk.reductions()})
    }
    pub(super) fn mix(&mut self, change: &Change) -> Result<()> {
        let mut list = strips(self.session.document())?;
        let mut change = *change;
        if let Some(on) = change.front
            && let Some(score) = self.session.document().scores.first()
            && self.lens.part(score).is_some()
            && let Some(part) = score.instruments.get(change.strip)
        {
            self.forward = Some(on.then_some(part.id()));
            change.front = None;
        }
        apply(&mut list, &change)?;
        self.sound(list.clone())?;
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
        let mut player = e.player(0, 1., None, false, Guests::default()).unwrap();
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

    /// „Vorn“ klingt wie die Übefassung, steht in der Datei und gilt für eins.
    #[test]
    fn one_instrument_stands_in_front() {
        let sound = |e: &Editor, export: bool| {
            let mut player = e.player(0, 1., None, export, Guests::default()).unwrap();
            let mut sound = vec![0.; 4 * 192_000];
            player.render(&mut sound);
            sound
        };
        let mut e = relay(&["flute", "oboe", "violoncello"]);
        let plain = sound(&e, true);
        for depth in [100, 160] {
            ok(
                &mut e,
                json!({"op":"practice","part":1,"mode":"front","depth":depth}),
            );
            let wanted = sound(&e, true);
            assert!(wanted != plain);
            ok(&mut e, json!({"op":"mix","strip":0,"front":true}));
            ok(
                &mut e,
                json!({"op":"mix","strip":1,"front":true,"depth":depth}),
            );
            assert!(sound(&e, true) == wanted, "{depth}");
            let strips = ok(&mut e, json!({"op":"mixer"}))["strips"].clone();
            let on = [0, 1, 2].map(|i: usize| strips[i]["front"].as_bool().unwrap());
            assert_eq!(on, [false, true, false]);
            assert_eq!(strips[1]["depth"], depth);
            // Aus und wieder an behält die Stufe.
            ok(&mut e, json!({"op":"mix","strip":1,"front":false}));
            assert!(sound(&e, true) == plain);
            assert_eq!(
                ok(&mut e, json!({"op":"mixer"}))["strips"][1]["depth"],
                depth
            );
            ok(&mut e, json!({"op":"undo"}));
            assert!(sound(&e, true) == wanted);
        }
        let path = std::env::temp_dir().join(format!("velin-{}.velin", id().unwrap()));
        let kept = sound(&e, true);
        ok(&mut e, json!({"op":"save","path":path}));
        ok(&mut e, json!({"op":"open","path":path}));
        assert!(sound(&e, true) == kept);
        std::fs::remove_file(path).unwrap();
        // Stumm geht vor, dann tritt niemand zurück.
        ok(&mut e, json!({"op":"mix","strip":1,"mute":true}));
        let muted = sound(&e, true);
        ok(&mut e, json!({"op":"mix","strip":1,"front":false}));
        assert!(sound(&e, true) == muted);
        for bad in [
            json!({"strip":3,"front":true}),
            json!({"strip":0,"depth":900}),
        ] {
            let mut bad = bad;
            bad["op"] = json!("mix");
            assert!(e.request(bad.to_string().as_bytes()).get("error").is_some());
        }
    }

    /// Einzelstimmen stellen ihr Instrument von selbst vor.
    #[test]
    fn a_part_stands_in_front_of_itself() {
        let mut e = relay(&["flute", "oboe", "violoncello"]);
        let on = |e: &mut Editor| {
            let strips = ok(e, json!({"op":"mixer"}))["strips"].clone();
            (0..3)
                .filter(|i: &usize| strips[*i]["front"] == true)
                .collect::<Vec<_>>()
        };
        let whole = heard(&e, 3);
        let look = |e: &mut Editor, part: Value| ok(e, json!({"op":"lens","part":part}));
        assert!(on(&mut e).is_empty());
        look(&mut e, json!(1));
        assert_eq!(on(&mut e), [1]);
        let part = heard(&e, 3);
        assert!(
            part[1][0] > whole[1][0] && part[0][0] < whole[0][0],
            "{part:?} {whole:?}"
        );
        // Die Partitur bleibt unberührt, auch ihre Ausgabe.
        assert!(e.session.document().mixer.tracks.iter().all(|t| !t.front));
        // Abgeschaltet gilt für diese Stimme, auch in einer anderen Ansicht.
        ok(&mut e, json!({"op":"mix","strip":1,"front":false}));
        ok(&mut e, json!({"op":"lens","part":1,"endless":true}));
        assert!(on(&mut e).is_empty());
        look(&mut e, json!(2));
        assert_eq!(on(&mut e), [2]);
        look(&mut e, json!(1));
        assert_eq!(on(&mut e), [1]);
        // Die Stufe bleibt in der Datei, die Wahl der Partitur kehrt zurück.
        ok(
            &mut e,
            json!({"op":"mix","strip":1,"front":true,"depth":160}),
        );
        look(&mut e, Value::Null);
        assert!(on(&mut e).is_empty());
        ok(&mut e, json!({"op":"mix","strip":0,"front":true}));
        look(&mut e, json!(1));
        assert_eq!(on(&mut e), [1]);
        assert_eq!(ok(&mut e, json!({"op":"mixer"}))["strips"][1]["depth"], 160);
        look(&mut e, Value::Null);
        assert_eq!(on(&mut e), [0]);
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
            let mut player = e.player(0, 1., None, true, Guests::default()).unwrap();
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
    /// MS-266: Zwei Effekte, einer überbrückt. Reihenfolge und Zustand
    /// bestimmen den Klang und überleben die Datei.
    #[test]
    fn limiter_on_the_sum_preserves_export_timing_and_bypass() {
        let mut e = relay(&["flute"]);
        let master = e.mixer().unwrap()["strips"].as_array().unwrap().len() - 1;
        let render = |e: &Editor| {
            let mut player = e.player(0, 1., None, true, Guests::default()).unwrap();
            let mut data = vec![0.; player.remaining() as usize * 2];
            for part in data.chunks_mut(256) {
                player.render(part);
            }
            data
        };
        let dry = render(&e);
        let add = |strip| json!({"op":"rack","strip":strip,"action":"add","kind":"limiter"});
        assert!(
            e.request(add(0).to_string().as_bytes())
                .get("error")
                .is_some()
        );
        ok(&mut e, add(master));
        let set = |knob, value| json!({"op":"rack","strip":master,"action":"knob","place":0,"knob":knob,"value":value});
        ok(&mut e, set(1, 0));
        assert_eq!(render(&e), dry);
        ok(&mut e, set(0, -240));
        ok(&mut e, set(1, -60));
        let limited = render(&e);
        assert_eq!(limited.len(), dry.len());
        assert_ne!(limited, dry);
        assert!(limited.iter().all(|v| v.abs() <= 10_f32.powf(-0.3)));
        let mut player = e.player(0, 1., None, false, Guests::default()).unwrap();
        let mut live = vec![0.; player.remaining() as usize * 2];
        for part in live.chunks_mut(256) {
            player.render(part);
        }
        assert!(live.len() > limited.len());
        assert_eq!(&live[live.len() - limited.len()..], limited);
        assert!(e.meters()["reductions"][0].as_i64().unwrap() > 0);
        assert_eq!(e.meters()["reductions"][0], 0);
        let path = std::env::temp_dir().join(format!("velin-{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        ok(
            &mut e,
            json!({"op":"rack","strip":master,"action":"bypass","place":0,"on":true}),
        );
        assert_eq!(render(&e), dry);
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(render(&e), limited);
        ok(&mut e, json!({"op":"redo"}));
        assert_eq!(render(&e), dry);
        ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!(render(&e), limited);
    }
    #[test]
    fn a_rack_keeps_its_order_and_its_bypass() {
        let mut e = relay(&["flute", "oboe"]);
        let sound = |e: &Editor| {
            let mut sound = vec![0.; 400_000];
            let mut player = e.player(0, 1., None, true, Guests::default()).unwrap();
            player.render(&mut sound);
            sound
        };
        let step = |e: &mut Editor, own: Value| {
            let mut all = json!({"op":"rack","strip":0});
            all.as_object_mut()
                .unwrap()
                .extend(own.as_object().unwrap().clone());
            ok(e, all)
        };
        let dry = sound(&e);
        step(&mut e, json!({"action":"add","kind":"compressor"}));
        step(&mut e, json!({"action":"add","kind":"echo"}));
        for (place, knob, value) in [
            (0, 0, -400),
            (0, 1, 200),
            (1, 0, 200),
            (1, 1, 60),
            (1, 2, 90),
        ] {
            step(
                &mut e,
                json!({"action":"knob","place":place,"knob":knob,"value":value}),
            );
        }
        let both = sound(&e);
        step(&mut e, json!({"action":"move","place":1,"to":0}));
        let turned = sound(&e);
        assert_ne!(both, turned);
        // Das zweite Instrument bleibt unberührt, sobald das Echo verklingt.
        step(&mut e, json!({"action":"bypass","place":0,"on":true}));
        let squeezed = sound(&e);
        assert_ne!(squeezed, turned);
        assert_eq!(squeezed[200_000..], dry[200_000..]);
        let rows = |e: &mut Editor| ok(e, json!({"op":"mixer"}))["strips"][0]["inserts"].clone();
        let chain = rows(&mut e);
        assert_eq!(
            (&chain[0]["kind"], &chain[0]["on"]),
            (&json!("echo"), &json!(false))
        );
        assert_eq!(chain[1]["values"], json!([-400, 200, 150, 0]));
        let path = std::env::temp_dir().join(format!("velin-{}.velin", id().unwrap()));
        ok(&mut e, json!({"op":"save","path":path}));
        step(&mut e, json!({"action":"bypass","place":1,"on":true}));
        assert_eq!(sound(&e), dry);
        ok(&mut e, json!({"op":"undo"}));
        assert_eq!(sound(&e), squeezed);
        ok(&mut e, json!({"op":"open","path":path}));
        std::fs::remove_file(path).unwrap();
        assert_eq!((rows(&mut e), sound(&e)), (chain, squeezed));
        step(&mut e, json!({"action":"remove","place":1}));
        step(&mut e, json!({"action":"remove","place":0}));
        assert_eq!(sound(&e), dry);
        for bad in [
            json!({"action":"add","kind":"zauber"}),
            json!({"action":"add","kind":"plugin"}),
            json!({"action":"remove","place":0}),
        ] {
            let mut all = json!({"op":"rack","strip":0});
            all.as_object_mut()
                .unwrap()
                .extend(bad.as_object().unwrap().clone());
            assert!(e.request(all.to_string().as_bytes()).get("error").is_some());
        }
    }
    /// Ein fremder Effekt sitzt an seinem Platz und behält seine Werte.
    #[test]
    fn a_foreign_effect_works_at_its_place() {
        struct Half;
        impl velin_audio::Effect for Half {
            fn render(&mut self, sound: &mut [[f32; 2]]) {
                sound.iter_mut().flatten().for_each(|x| *x *= 0.5);
            }
        }
        let mut e = relay(&["flute", "oboe"]);
        let dry = heard(&e, 2);
        ok(
            &mut e,
            json!({"op":"rack","strip":1,"action":"add","kind":"equalizer"}),
        );
        ok(
            &mut e,
            json!({"op":"rack","strip":1,"action":"add","kind":"plugin","id":"au:y","name":"Halb"}),
        );
        ok(
            &mut e,
            json!({"op":"rack","strip":1,"action":"state","place":1,"state":"QUJD"}),
        );
        let list = ok(&mut e, json!({"op":"voices"}))["voices"].clone();
        assert_eq!(
            (&list[0]["strip"], &list[0]["place"]),
            (&json!(1), &json!(1))
        );
        assert_eq!(
            ok(&mut e, json!({"op":"voices","strip":1,"place":1}))["state"],
            "QUJD"
        );
        let guests = Guests {
            effects: vec![(1, 1, Box::new(Half))],
            ..Guests::default()
        };
        let mut player = e.player(0, 1., None, false, guests).unwrap();
        let mut sound = vec![0.; 384_000];
        player.render(&mut sound);
        let level = |s: &[f32]| s.iter().step_by(2).map(|x| x * x).sum::<f32>().sqrt();
        assert!(near(level(&sound[..192_000]), dry[0][0]));
        assert!((level(&sound[192_000..]) / dry[1][0] - 0.5).abs() < 0.01);
    }
    /// Ziehen wirkt im laufenden Klang gleitend und ohne eigenen Schritt.
    #[test]
    fn dragging_is_heard_without_a_written_step() {
        let mut e = relay(&["flute"]);
        let saved = e.session.revision();
        let mut player = e.player(0, 1., None, false, Guests::default()).unwrap();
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
        // Auch ein gezogener Effektregler klingt sofort und schreibt nichts.
        assert_eq!(e.session.revision(), saved);
        // Eine Ausgabe als Datei folgt nur den geschriebenen Werten.
        let mut export = e.player(0, 1., None, true, Guests::default()).unwrap();
        export.render(&mut sound);
        assert!(sound.iter().any(|x| x.abs() > 0.05));
    }
}
