//! Gemeinsame Werte von Oberfläche und Audiothread. Alles ist atomar, der
//! Audiothread wartet nie.
use super::effect::{Effect, Slot, Unit};
use super::front::{Front, Stage};
use super::hall::Hall;
use super::{BLOCK, RATE};
use std::sync::atomic::{
    AtomicU32, AtomicU64,
    Ordering::{Acquire, Relaxed, Release},
};

/// Frames, über die ein geänderter Regler gleitet: 5 ms.
const GLIDE: u32 = 240;
/// Bis hierher bleibt die Summe unverändert.
const KNEE: f32 = 0.8;

type Pair = [AtomicU32; 2];

/// Verstärkung und Spitzenwert je Kanalzug, der letzte ist die Summe.
#[derive(Debug)]
pub struct Desk {
    gains: Box<[Pair]>,
    peaks: Box<[Pair]>,
    /// Anteil je Zug zum Hall, der vor der Summe zurückkommt.
    sends: Option<Box<[AtomicU32]>>,
    /// Effektkette je Zug vor dem Regler, ohne Angabe überall leer.
    racks: Vec<Vec<Slot>>,
    /// Tasten, die gerade jemand spielt.
    keys: Keys,
    /// Zeilen, die allein zu hören sind, je ein Bit. Null heißt alle.
    lit: [AtomicU64; 2],
    /// Wer vorn steht: Zug plus eins und Tiefe in Prozent. Null heißt niemand.
    front: AtomicU32,
}
/// Schlange von der Oberfläche zum Audiothread, ohne Warten auf einer Seite.
#[derive(Debug, Default)]
struct Keys {
    list: [AtomicU32; 32],
    written: AtomicU32,
    read: AtomicU32,
}
fn pair(values: [f32; 2]) -> Pair {
    values.map(|v| AtomicU32::new(v.to_bits()))
}
fn read(pair: &Pair) -> [f32; 2] {
    [0, 1].map(|i| f32::from_bits(pair[i].load(Relaxed)))
}
impl Desk {
    /// Faktoren für links und rechts je Kanalzug, zuletzt die Summe.
    #[must_use]
    pub fn new(gains: &[[f32; 2]]) -> Self {
        Self {
            gains: gains.iter().map(|g| pair(*g)).collect(),
            peaks: gains.iter().map(|_| pair([0.; 2])).collect(),
            sends: None,
            racks: Vec::new(),
            keys: Keys::default(),
            lit: Default::default(),
            front: AtomicU32::new(0),
        }
    }
    /// Schlägt eine Taste neben der Wiedergabe an, Stärke 0 lässt sie los.
    /// Nur die Oberfläche ruft das auf. Ist die Schlange voll, entfällt sie.
    pub fn press(&self, channel: u16, pitch: u8, velocity: u8) -> bool {
        let at = self.keys.written.load(Relaxed);
        if at.wrapping_sub(self.keys.read.load(Acquire)) >= self.keys.list.len() as u32 {
            return false;
        }
        let own = u32::from(channel) << 16 | u32::from(pitch & 127) << 8 | u32::from(velocity);
        self.keys.list[at as usize % self.keys.list.len()].store(own, Relaxed);
        self.keys.written.store(at.wrapping_add(1), Release);
        true
    }
    /// Nächste Taste für den Audiothread: Kanal, Höhe und Stärke.
    pub(crate) fn key(&self) -> Option<(u16, u8, u8)> {
        let at = self.keys.read.load(Relaxed);
        if at == self.keys.written.load(Acquire) {
            return None;
        }
        let own = self.keys.list[at as usize % self.keys.list.len()].load(Relaxed);
        self.keys.read.store(at.wrapping_add(1), Release);
        Some(((own >> 16) as u16, (own >> 8) as u8, own as u8))
    }
    /// Nur diese Zeilen klingen, ein Bit je Zeile von oben. Null spielt alle.
    /// Wirkt mitten im Spielen, auch in Tönen, die schon klingen.
    pub fn light(&self, staves: u128) {
        self.lit[0].store(staves as u64, Relaxed);
        self.lit[1].store((staves >> 64) as u64, Relaxed);
    }
    /// Stellt ein Instrument vor die anderen. Wirkt mitten im Spielen.
    pub fn put(&self, front: Option<Front>) {
        let own = front.map_or(0, |f| {
            (u32::from(f.strip) + 1) << 16 | (f.depth.clamp(0., 2.) * 100.).round() as u32
        });
        self.front.store(own, Relaxed);
    }
    pub(crate) fn front(&self) -> Option<Front> {
        let own = self.front.load(Relaxed);
        Some(Front {
            strip: u16::try_from((own >> 16).checked_sub(1)?).ok()?,
            depth: (own & 0xffff) as f32 / 100.,
        })
    }
    pub(crate) fn lit(&self) -> u128 {
        let [low, high] = [0, 1].map(|i| u128::from(self.lit[i].load(Relaxed)));
        high << 64 | low
    }
    /// Pult mit Hall. Sein Rückweg ist der vorletzte Zug, `sends` nennt den
    /// Anteil jedes Zugs hinter dessen Regler.
    #[must_use]
    pub fn with_hall(gains: &[[f32; 2]], sends: &[f32]) -> Self {
        debug_assert!(gains.len() > 1 && gains.len() == sends.len());
        let sends = sends.iter().map(|s| AtomicU32::new(s.to_bits()));
        Self {
            sends: Some(sends.collect()),
            ..Self::new(gains)
        }
    }
    /// Setzt die Effektketten ein, eine je Zug.
    #[must_use]
    pub fn with_racks(mut self, racks: Vec<Vec<Slot>>) -> Self {
        debug_assert!(racks.len() <= self.gains.len());
        self.racks = racks;
        self
    }
    /// Neue Reglerwerte eines Effekts, falls dieses Pult ihn kennt.
    pub fn tune(&self, strip: usize, place: usize, on: bool, values: &[i32]) {
        if let Some(slot) = self.racks.get(strip).and_then(|r| r.get(place)) {
            slot.set(on, values);
        }
    }
    /// Übernimmt neue Anteile zum Hall, falls es ihn gibt.
    pub fn send(&self, sends: &[f32]) {
        for (own, new) in self.sends.iter().flatten().zip(sends) {
            own.store(new.to_bits(), Relaxed);
        }
    }
    /// Frames, die Hall und Effekte hinter dem Stück noch ausklingen.
    pub(crate) fn tail(&self) -> u64 {
        let second = u64::from(RATE);
        // Nach 1,4 s liegt der Hall 60 dB tiefer.
        let hall = self.sends.as_ref().map_or(0, |_| second + second / 2);
        let racks = self.racks.iter();
        let racks = racks.map(|r| r.iter().map(Slot::tail).sum::<u64>());
        (hall + racks.max().unwrap_or(0)).min(12 * second)
    }
    fn share(&self, index: usize) -> f32 {
        let own = self.sends.as_ref().and_then(|s| s.get(index));
        own.map_or(0., |s| f32::from_bits(s.load(Relaxed)))
    }
    /// Übernimmt neue Faktoren, solange die Zahl der Züge gleich bleibt.
    pub fn set(&self, gains: &[[f32; 2]]) -> bool {
        if gains.len() != self.gains.len() {
            return false;
        }
        for (own, new) in self.gains.iter().zip(gains) {
            own[0].store(new[0].to_bits(), Relaxed);
            own[1].store(new[1].to_bits(), Relaxed);
        }
        true
    }
    fn master_rack(&self) -> &[Slot] {
        self.racks
            .get(self.gains.len().saturating_sub(1))
            .map_or(&[], Vec::as_slice)
    }
    pub(crate) fn master_delay(&self) -> u64 {
        self.master_rack().iter().map(Slot::delay).sum()
    }
    /// Größte Absenkung in Zehntel-dB je Summeneffekt seit der letzten Abfrage.
    pub fn reductions(&self) -> Vec<i32> {
        self.master_rack().iter().map(Slot::reduction).collect()
    }
    /// Spitzen seit der letzten Abfrage.
    pub fn peaks(&self) -> Vec<[f32; 2]> {
        let take = |p: &Pair| [0, 1].map(|i| f32::from_bits(p[i].swap(0, Relaxed)));
        self.peaks.iter().map(take).collect()
    }
}

/// Ein Kanalzug im Audiothread.
struct Strip {
    sum: Box<[[f32; 2]]>,
    rack: Vec<Unit>,
    gain: [f32; 2],
    target: [f32; 2],
    send: f32,
    wanted: f32,
    left: u32,
    peak: [f32; 2],
}
impl Strip {
    fn limited(&self) -> f32 {
        let last = self.rack.iter().rev().find(|unit| unit.active());
        f32::from(u8::from(last.is_some_and(Unit::limiting)))
    }
    /// Ein Frame hinter Regler und Panorama.
    fn take(&mut self, at: usize) -> [f32; 2] {
        if self.left > 0 {
            for i in 0..2 {
                self.gain[i] += (self.target[i] - self.gain[i]) / self.left as f32;
            }
            self.send += (self.wanted - self.send) / self.left as f32;
            self.left -= 1;
        }
        let sum = std::mem::take(&mut self.sum[at]);
        let out = [sum[0] * self.gain[0], sum[1] * self.gain[1]];
        self.peak = [
            self.peak[0].max(out[0].abs()),
            self.peak[1].max(out[1].abs()),
        ];
        out
    }
}
/// Fremder Effekt mit Zug und Platz.
pub type Placed = (u16, u16, Box<dyn Effect>);
pub(crate) struct Strips {
    list: Vec<Strip>,
    hall: Option<Box<Hall>>,
    /// Was die Züge in diesem Block zum Hall geben.
    feed: Box<[[f32; 2]]>,
    /// Trockener Klang, während ein Effekt überblendet.
    room: Box<[[f32; 2]]>,
    /// Stellt einen Zug vor die anderen.
    stage: Option<Stage>,
    limited: f32,
}
fn block() -> Box<[[f32; 2]]> {
    vec![[0.; 2]; BLOCK].into()
}
impl Strips {
    pub fn new(desk: &Desk, mut foreign: Vec<Placed>) -> Self {
        let mut guest = |strip: usize, place: usize| {
            let own = |e: &Placed| (usize::from(e.0), usize::from(e.1)) == (strip, place);
            let at = foreign.iter().position(own)?;
            Some(foreign.swap_remove(at).2)
        };
        let strips = desk.gains.iter().map(read).enumerate();
        let strips = strips.map(|(i, gain)| {
            let rack = desk.racks.get(i).into_iter().flatten().enumerate();
            Strip {
                sum: block(),
                rack: rack.map(|(k, slot)| Unit::new(slot, guest(i, k))).collect(),
                gain,
                target: gain,
                send: desk.share(i),
                wanted: desk.share(i),
                left: 0,
                peak: [0.; 2],
            }
        });
        let list: Vec<_> = strips.collect();
        Self {
            limited: list.last().map_or(0., Strip::limited),
            list,
            hall: desk.sends.as_ref().map(|_| Box::new(Hall::new())),
            feed: block(),
            room: block(),
            stage: None,
        }
    }
    /// Der letzte Zug ist die Summe, sie gehört nicht zur Bühne.
    pub fn arrange(&mut self, stage: impl FnOnce(usize) -> Stage) {
        self.stage = Some(stage(self.list.len() - 1));
    }
    /// Kanalzug eines Tons, unbekannte gehen direkt in die Summe.
    pub fn index(&self, channel: u16) -> usize {
        usize::from(channel).min(self.list.len() - 1)
    }
    pub fn load(&mut self, desk: &Desk) {
        if let Some(stage) = &mut self.stage {
            stage.want(desk.front());
        }
        for (i, (strip, gains)) in self.list.iter_mut().zip(&desk.gains).enumerate() {
            let (wanted, send) = (read(gains), desk.share(i));
            if wanted != strip.target || send != strip.wanted {
                strip.target = wanted;
                strip.wanted = send;
                strip.left = GLIDE;
            }
            for (unit, slot) in strip
                .rack
                .iter_mut()
                .zip(desk.racks.get(i).into_iter().flatten())
            {
                unit.load(slot);
            }
        }
    }
    pub fn add(&mut self, index: usize, at: usize, (left, right): (f32, f32)) {
        let sum = &mut self.list[index].sum[at];
        sum[0] += left;
        sum[1] += right;
    }
    /// Ein Block hinter dem Summenregler, die Züge sind danach leer.
    /// `start` ist seine Stelle im Stück.
    pub fn mix(&mut self, out: &mut [[f32; 2]], start: u64) {
        let count = out.len();
        let Some((master, strips)) = self.list.split_last_mut() else {
            return;
        };
        self.feed[..count].fill([0.; 2]);
        if let Some(stage) = &mut self.stage {
            stage.render(strips.iter_mut().map(|s| &mut s.sum[..]), count, start);
        }
        let last = strips.len();
        for (i, strip) in strips.iter_mut().enumerate() {
            if i + 1 == last
                && let Some(hall) = &mut self.hall
            {
                for (sum, feed) in strip.sum.iter_mut().zip(&self.feed[..count]) {
                    let wet = hall.step(*feed);
                    sum[0] += wet[0];
                    sum[1] += wet[1];
                }
            }
            for unit in &mut strip.rack {
                unit.render(&mut strip.sum[..count], &mut self.room);
            }
            for at in 0..count {
                let [left, right] = strip.take(at);
                self.feed[at][0] += left * strip.send;
                self.feed[at][1] += right * strip.send;
                master.sum[at][0] += left;
                master.sum[at][1] += right;
            }
        }
        for unit in &mut master.rack {
            unit.render(&mut master.sum[..count], &mut self.room);
        }
        // Kein zweites weiches Knie hinter dem letzten aktiven Limiter.
        // Der Summenregler folgt gemäß W08. Über 0 dB bleibt der Geräteschutz.
        let target = master.limited();
        if self.limited == 0. && target == 0. {
            for (at, out) in out.iter_mut().enumerate() {
                *out = master.take(at).map(limit);
            }
            return;
        }
        for (at, out) in out.iter_mut().enumerate() {
            let step = 1. / GLIDE as f32;
            self.limited += (target - self.limited).clamp(-step, step);
            *out = master.take(at).map(|x| {
                let safe = x.clamp(-1., 1.);
                if self.limited == 1. {
                    return safe;
                }
                let soft = limit(x);
                soft + self.limited * (safe - soft)
            });
        }
    }
    pub fn store(&mut self, desk: &Desk) {
        if let Some(master) = self.list.last_mut() {
            for (unit, slot) in master.rack.iter_mut().zip(desk.master_rack()) {
                unit.report(slot);
            }
        }
        for (strip, peaks) in self.list.iter_mut().zip(&desk.peaks) {
            for (own, shared) in strip.peak.iter_mut().zip(peaks) {
                // Positive Zahlen ordnen sich wie ihre Bitmuster.
                shared.fetch_max(std::mem::take(own).to_bits(), Relaxed);
            }
        }
    }
}
/// Fängt nur Spitzen über dem Knie weich ab, darunter bleibt alles linear.
fn limit(x: f32) -> f32 {
    let over = x.abs() - KNEE;
    if over <= 0. {
        return x;
    }
    let room = 1. - KNEE;
    (KNEE + room * over / (room + over)).copysign(x)
}
