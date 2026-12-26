//! Players for a sound bank, foreign instruments and a compact harmonic
//! piano as fallback. All storage and pitch coefficients are
//! prepared on the control thread. Rendering uses fixed-size voice slots.
#![forbid(unsafe_code)]
mod bank;
mod click;
mod desk;
mod effect;
mod font;
mod front;
mod hall;
mod light;
mod listen;
mod strings;
pub use bank::{Bank, DRUMS};
use bank::{LAYERS, Tone};
use desk::Strips;
pub use desk::{Desk, Placed};
pub use effect::{Effect, Kind, Knob, Slot};
pub use font::{Font, Preset};
pub use front::Front;
use light::Light;
pub use listen::{HEARD_RATE, Heard, listen};
use std::f64::consts::TAU;
use std::sync::Arc;
use strings::Bowed;
pub use strings::{Attack, Library, Seat, Set};
use velin_playback::bend::Bend;
use velin_playback::{Note, RATE, Timeline};

const VOICES: usize = 256;
const RELEASE: u64 = 1440;
const ATTACK: u64 = 192;
/// Frames from the attack of an fp to its quiet continuation.
const SETTLE: u32 = 4800;
/// Length of a metronome click.
const CLICK: u64 = 1200;
/// Time for sampled notes to ring out behind the last one, faded at its end.
const TAIL: u64 = RATE as u64;
const FADE: u64 = 2400;
/// Level of sampled notes against the harmonic piano.
const LEVEL: f32 = 0.9;
/// Level of the built-in recordings, which are all equally loud.
const STRINGS: f32 = 1.7;
/// A mute keeps this share per frame, a low pass near 1.5 kHz, and level.
const MUTE: f32 = 0.82;
const SOFT: f32 = 0.75;
/// Played keys taken up per block, the rest waits for the next.
const LIVE: usize = 32;
/// Longest stretch handed to a foreign instrument at once.
const BLOCK: usize = 512;

/// A key pressed or, without velocity, released inside a block.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Event {
    pub offset: u32,
    pub pitch: u8,
    pub velocity: u8,
}
/// An instrument that renders a whole channel. It runs on the audio thread.
pub trait Instrument: Send {
    /// Fill one block, at most 512 frames, with the events inside it.
    fn render(&mut self, events: &[Event], out: &mut [[f32; 2]]);
}
/// Where the channels get their sound from.
#[derive(Default)]
pub struct Sounds {
    pub bank: Option<Arc<Bank>>,
    /// Channels with a sound of their own from a file.
    pub fonts: Vec<(u16, Arc<Bank>)>,
    /// Players of the built-in recordings, several make a section.
    pub seats: Vec<Seat>,
    /// General MIDI program per channel.
    pub programs: Vec<u8>,
    /// Channels played by foreign instruments.
    pub guests: Vec<(u16, Box<dyn Instrument>)>,
    /// Foreign effects, each with its strip and place in the rack.
    pub effects: Vec<Placed>,
    /// Offsets of the twelve pitch classes from equal temperament at 440 Hz
    /// in semitones.
    pub tuning: [f64; 12],
}
struct Guest {
    instrument: Box<dyn Instrument>,
    strip: usize,
    /// Every key movement in time order: frame, pitch, velocity and light.
    keys: Vec<(u64, u8, u8, u8)>,
    /// Places in the light, more than one for the hands of a piano.
    places: Vec<u8>,
    /// Who struck a key that is still down.
    down: [Option<u8>; 128],
    next: usize,
    home: usize,
    events: Vec<Event>,
    out: [[f32; 2]; BLOCK],
}
impl Guest {
    fn new(channel: u16, instrument: Box<dyn Instrument>, line: &Timeline, strip: usize) -> Self {
        let own = line.notes.iter().filter(|n| n.channel == channel);
        // Eine Schleife lässt jeden Ton noch in ihrer Runde los.
        let last = line.cycle.map_or(u64::MAX, |_| line.end.saturating_sub(1));
        let mut keys: Vec<_> = own
            .flat_map(Note::steps)
            .flat_map(|n| {
                let end = n.end.max(n.start + 1).min(last);
                let own = light::place(&n);
                let struck = (n.start, n.midi, n.velocity.max(1), own);
                [struck, (end, n.midi, 0, own)]
            })
            .collect();
        keys.sort_unstable_by_key(|k| (k.0, k.2, k.1));
        let mut places: Vec<_> = keys.iter().map(|k| k.3).collect();
        places.sort_unstable();
        places.dedup();
        Self {
            instrument,
            strip,
            home: keys.partition_point(|k| k.0 < line.lead),
            // Mehr Bewegungen passen nie in einen Block.
            events: Vec::with_capacity(keys.len() + LIVE + 128),
            keys,
            places,
            down: [None; 128],
            next: 0,
            out: [[0.; 2]; BLOCK],
        }
    }
    /// Gespielte Tasten stehen schon in `events`.
    fn render(&mut self, frame: u64, count: usize, light: &Light) {
        // Mehrere Zeilen kommen aus einem Klang. Dunkle schlagen dort nicht
        // an, eine einzelne läuft weiter und wird nur leiser.
        let shared = self.places.len() > 1;
        for (pitch, own) in (0..).zip(&mut self.down) {
            if shared && own.is_some_and(|p| !light.shines(p)) {
                *own = None;
                self.events.push(Event {
                    offset: 0,
                    pitch,
                    velocity: 0,
                });
            }
        }
        while let Some(&(at, pitch, velocity, own)) = self.keys.get(self.next)
            && at < frame + count as u64
        {
            self.next += 1;
            if shared && !light.shines(own) {
                continue;
            }
            if let Some(down) = self.down.get_mut(usize::from(pitch)) {
                *down = (velocity > 0).then_some(own);
            }
            self.events.push(Event {
                offset: at.saturating_sub(frame) as u32,
                pitch,
                velocity,
            });
        }
        self.out[..count].fill([0.; 2]);
        self.instrument.render(&self.events, &mut self.out[..count]);
        self.events.clear();
    }
    /// Level of the brightest staff it plays.
    fn level(&self, light: &Light) -> f32 {
        let all = self.places.iter().map(|p| light.level(*p));
        all.reduce(f32::max).unwrap_or(1.)
    }
}
/// Bank of a channel, unknown channels take the usual one.
fn owner(owners: &[Option<u8>], usual: Option<u8>, channel: u16) -> Option<u8> {
    let own = owners.get(usize::from(channel));
    own.copied().unwrap_or(usual)
}
/// Factor of the pitch at one point of a curve.
fn factor(bend: Bend, part: f64) -> f64 {
    2f64.powf(bend.at(part) / 1200.)
}
#[derive(Clone, Copy, Default)]
struct Voice {
    start: u64,
    end: u64,
    /// Angle per frame and its growth while sliding.
    angle: f64,
    slope: f64,
    /// Curve of the pitch, its length and the current factor.
    curve: Option<(Bend, f64)>,
    pull: f64,
    sine: f64,
    cosine: f64,
    ds: f64,
    dc: f64,
    gain: f32,
    /// Factor per frame and frames left until the level settles.
    fall: f32,
    falling: u32,
    left: f32,
    right: f32,
    /// Metronome click instead of a string.
    click: bool,
    /// Finished sound of the click, computed without one.
    knock: Option<&'static [f32]>,
    /// Mixer strip.
    strip: usize,
    /// Place in the light, 0 is always bright.
    light: u8,
    /// Recording instead of a computed string, and the bank it lies in.
    tone: Option<Tone>,
    bank: u8,
    /// Bowed or plucked recording, `bank` is then its seat.
    bowed: Option<Bowed>,
    /// Share of the last value kept by a mute, none without one.
    dull: f32,
    last: [f32; 2],
    /// Channel and pitch while a player holds the key.
    held: Option<(u16, u8)>,
}
impl Voice {
    /// The same voice with one layer at its place in the room.
    fn placed(self, tone: Option<Tone>) -> Self {
        let pan = tone.map_or(0., |t| t.pan);
        Self {
            tone,
            left: self.left * (1. - pan).min(1.),
            right: self.right * (1. + pan).min(1.),
            ..self
        }
    }
    /// Whether a recording sounds, which may ring on past a seam.
    const fn recorded(&self) -> bool {
        self.tone.is_some() || self.bowed.is_some()
    }
    /// Level of a released recording.
    fn released(&self) -> Option<f32> {
        match (&self.tone, &self.bowed) {
            (Some(tone), _) => tone.released(),
            (_, Some(bowed)) => bowed.released(),
            _ => None,
        }
    }
    fn play(&mut self, frame: u64, stock: &Stock) -> (f32, f32) {
        let (left, right) = self.voice(frame, stock);
        if self.dull == 0. {
            return (left, right);
        }
        // Ein Tiefpass nimmt Glanz und etwas Lautstärke.
        let keep = self.dull;
        let soft = |last: &mut f32, now: f32| {
            *last = *last * keep + now * (1. - keep) * SOFT;
            *last
        };
        let [a, b] = &mut self.last;
        (soft(a, left), soft(b, right))
    }
    fn voice(&mut self, frame: u64, stock: &Stock) -> (f32, f32) {
        if let Some(bowed) = &mut self.bowed {
            let seat = stock.seats.get(usize::from(self.bank));
            let Some([left, right]) = seat.and_then(|s| bowed.next(&s.set)) else {
                self.end = frame;
                return (0., 0.);
            };
            return (left * self.gain, right * self.gain);
        }
        let bank = stock.banks.get(usize::from(self.bank));
        let (Some(tone), Some(bank)) = (&mut self.tone, bank) else {
            return self.sample(frame);
        };
        let Some(mut out) = tone.next(bank) else {
            self.end = frame;
            return (0., 0.);
        };
        if self.falling > 0 {
            self.falling -= 1;
            self.gain *= self.fall;
        }
        out *= self.gain;
        (out * self.left, out * self.right)
    }
    fn sample(&mut self, frame: u64) -> (f32, f32) {
        let s = self.sine as f32;
        let c = self.cosine as f32;
        (self.sine, self.cosine) = (
            self.sine * self.dc + self.cosine * self.ds,
            self.cosine * self.dc - self.sine * self.ds,
        );
        if let Some(own) = self.knock {
            let out = own.get((frame - self.start) as usize);
            let out = out.map_or(0., |v| v * self.gain);
            return (out, out);
        }
        if self.click {
            // 25 ms Sinus mit 1 ms Anstieg und linearem Abfall.
            let rise = (frame - self.start).min(48) as f32 / 48.;
            let fall = (self.end - frame) as f32 / CLICK as f32;
            let out = s * self.gain * rise * fall;
            return (out, out);
        }
        if self.slope != 1. && (frame - self.start) % 32 == 31 {
            self.angle *= self.slope;
            (self.ds, self.dc) = (self.angle * self.pull).sin_cos();
        }
        if let Some((bend, length)) = self.curve
            && (frame - self.start).is_multiple_of(32)
        {
            self.pull = factor(bend, (frame - self.start) as f64 / length);
            (self.ds, self.dc) = (self.angle * self.pull).sin_cos();
        }
        let attack = (frame - self.start).min(ATTACK) as f32 / ATTACK as f32;
        let release = (self.end - frame).min(RELEASE) as f32 / RELEASE as f32;
        let tone = s * (1. + 0.48 * c + 0.12 * (4. * c * c - 1.));
        let out = tone * self.gain * attack * release;
        self.gain *= 0.999982;
        if self.falling > 0 {
            self.falling -= 1;
            self.gain *= self.fall;
        }
        (out * self.left, out * self.right)
    }
}

/// Recordings of a piece, read before it starts.
struct Stock {
    banks: Vec<Arc<Bank>>,
    seats: Vec<Seat>,
}
/// Techniques with a recording, everything else belongs to another bank.
/// Frames of a muted string on banks without a sound for it.
const DEAD: u64 = 2400;
fn plays(seat: &Seat, note: &Note) -> bool {
    let own = match note.color.program {
        None => true,
        Some(44 | 45) => seat.attack == Attack::Bow,
        // Mit dem Handballen gedämpft spielt die eigene Gitarre selbst.
        Some(28) => seat.attack.guitar(),
        Some(59) => seat.attack == Attack::Wind,
        _ => false,
    };
    seat.channel == note.channel && own
}
pub struct Player {
    queue: Vec<Voice>,
    next: usize,
    active: [Voice; VOICES],
    count: usize,
    line: Timeline,
    frame: u64,
    end: u64,
    /// First voice behind the count-in and rounds already played.
    home: usize,
    round: u32,
    desk: Arc<Desk>,
    strips: Strips,
    light: Light,
    stock: Arc<Stock>,
    live_turns: Vec<[usize; 128]>,
    owners: Vec<Option<u8>>,
    guests: Vec<Guest>,
    programs: Vec<u8>,
    tuning: [f64; 12],
    /// Frames to ring out behind the music.
    tail: u64,
    /// Master lookahead, in addition to the natural tail.
    delay: u64,
    /// Beginning and end of notes longer than `ROLL`.
    long: Vec<(u64, u64)>,
}
/// Frames rendered silently before a player takes over in the middle, so
/// that every sound still ringing there is already on its way.
const ROLL: u64 = 4 * RATE as u64;
impl Player {
    /// Play through a desk whose controls may move meanwhile.
    pub fn new(timeline: Timeline, desk: Arc<Desk>) -> Self {
        Self::with(timeline, desk, Sounds::default())
    }
    /// Play with recorded sounds and foreign instruments.
    pub fn with(mut timeline: Timeline, desk: Arc<Desk>, sounds: Sounds) -> Self {
        let mut strips = Strips::new(&desk, sounds.effects);
        strips.arrange(|count| front::Stage::new(desk.front(), &timeline.notes, count));
        let own = sounds.guests.into_iter();
        let guests: Vec<_> = own
            .map(|(channel, own)| Guest::new(channel, own, &timeline, strips.index(channel)))
            .collect();
        let banked = sounds.bank.is_some() || !sounds.fonts.is_empty() || !sounds.seats.is_empty();
        let tail = if timeline.cycle.is_none() && (banked || !guests.is_empty()) {
            TAIL
        } else {
            0
        };
        let tail = if timeline.cycle.is_none() {
            tail.max(desk.tail())
        } else {
            tail
        };
        // Je Kanal die Nummer seiner Bank. Die gemeinsame steht vorn.
        let usual = sounds.bank.as_ref().map(|_| 0);
        let mut owners = vec![usual; sounds.programs.len()];
        let mut banks: Vec<_> = sounds.bank.into_iter().collect();
        for (channel, own) in sounds.fonts {
            let known = banks.iter().position(|b| Arc::ptr_eq(b, &own));
            let at = known.unwrap_or(banks.len());
            if known.is_none() {
                banks.push(own);
            }
            if let (Some(owner), Ok(at)) = (owners.get_mut(usize::from(channel)), at.try_into()) {
                *owner = Some(at);
            }
        }
        let spans = timeline.notes.iter().map(|n| (n.start, n.end));
        let long = spans.filter(|s| s.1.saturating_sub(s.0) > ROLL).collect();
        let seats = sounds.seats;
        // Jede Taste wechselt ihre Aufnahme auch in mehrstimmigen Akkorden.
        let mut turns = vec![[0_usize; 128]; seats.len()];
        let mut queue = Vec::with_capacity(timeline.notes.len() + timeline.clicks.len());
        let strokes = strings::strokes(&timeline.notes, &seats);
        for (note, stroke) in std::mem::take(&mut timeline.notes).into_iter().zip(strokes) {
            let offset = sounds.tuning[usize::from(note.midi % 12)];
            let frequency = 440. * 2f64.powf((f64::from(note.midi) + offset - 69.) / 12.);
            let (ds, dc) = (TAU * frequency / f64::from(RATE)).sin_cos();
            let strip = strips.index(note.channel);
            let light = light::place(&note);
            if guests.iter().any(|g| g.strip == strip) {
                continue;
            }
            let mut played = false;
            for (at, seat) in seats.iter().enumerate().filter(|s| plays(s.1, &note)) {
                played = true;
                let turn = &mut turns[at][usize::from(note.midi.min(127))];
                *turn += 1;
                let voice = Voice {
                    end: u64::MAX,
                    gain: STRINGS,
                    strip,
                    light,
                    bank: at.try_into().unwrap_or(u8::MAX),
                    dull: if strings::damped(&note) && !seat.mutes() && !seat.attack.guitar() {
                        MUTE
                    } else {
                        0.
                    },
                    ..Voice::default()
                };
                let mut emit = |part: strings::Part| {
                    queue.push(Voice {
                        start: part.start,
                        bowed: Some(part.tone),
                        ..voice
                    });
                };
                if seat.attack.guitar() {
                    seat.pluck(&note, offset, stroke, &mut emit);
                } else {
                    seat.parts(&note, offset, timeline.lead, *turn, &mut emit);
                }
            }
            if played {
                continue;
            }
            let usual = sounds.programs.get(usize::from(note.channel)).copied();
            // Schlagwerk kennt weder Stimmung noch Klangwechsel.
            let drums = usual == Some(DRUMS);
            let program = note.color.program.filter(|_| !drums);
            let program = program.or(usual).unwrap_or(0);
            let offset = if drums { 0. } else { offset };
            let hold = if note.rings {
                u64::MAX
            } else if note.pick.dead {
                // Ohne eigene Aufnahme bleibt ein sehr kurzer Ton.
                DEAD
            } else {
                note.end.saturating_sub(note.start)
            };
            let bank = owner(&owners, usual, note.channel);
            let own = bank.and_then(|b| banks.get(usize::from(b)));
            let mut tones = own.map_or([None; LAYERS], |bank| {
                let program = match bank.plays(program) || !bank.layered {
                    true => program,
                    // Ohne Klang für die Spieltechnik bleibt der gewählte.
                    false => sounds.programs[usize::from(note.channel)],
                };
                let mut own = bank.tones(program, (note.midi, offset), note.velocity, hold);
                std::array::from_fn(|_| own.next())
            });
            let layered = own.is_some_and(|b| b.layered);
            // Nur Tasteninstrumente liegen von links nach rechts.
            let wide = tones[0].is_none() || program < 8 && !layered;
            let pan = ((f32::from(note.midi) - 60.) / 96.).clamp(-0.4, 0.4);
            let pan = if wide { pan } else { 0. };
            // Die Tonhöhe rückt alle 32 Frames gleichmäßig weiter.
            let length = note.end.saturating_sub(note.start).max(1) as f64;
            let slope = 2f64.powf(f64::from(note.glide) / 12. * 32. / length);
            let curve = note.bend.map(|b| (b, length));
            if layered && tones[0].is_none() {
                // Die Datei hat für diese Taste nichts.
                continue;
            }
            for tone in &mut tones {
                *tone = tone.map(|t| t.gliding(slope).curved(curve));
            }
            let first = tones[0];
            let voice = Voice {
                curve,
                pull: 1.,
                angle: TAU * frequency / f64::from(RATE),
                slope,
                start: note.start,
                end: if first.is_some() { u64::MAX } else { note.end },
                sine: 0.,
                cosine: 1.,
                ds,
                dc,
                gain: if first.is_some() {
                    LEVEL
                } else {
                    0.14 * f32::from(note.velocity) / 127.
                },
                fall: (f32::from(note.settle.max(1)) / f32::from(note.velocity.max(1)))
                    .min(1.)
                    .powf(1. / SETTLE as f32),
                falling: if note.settle < note.velocity {
                    SETTLE
                } else {
                    0
                },
                left: 1. - pan,
                right: 1. + pan,
                click: false,
                strip,
                light,
                tone: first,
                bank: bank.unwrap_or(0),
                dull: if note.color.muted { MUTE } else { 0. },
                ..Voice::default()
            };
            queue.push(voice.placed(first));
            queue.extend(tones[1..].iter().flatten().map(|t| voice.placed(Some(*t))));
        }
        for &(start, frequency) in &timeline.clicks {
            let (ds, dc) = (TAU * frequency / f64::from(RATE)).sin_cos();
            let knock = click::sound(timeline.click, frequency > velin_playback::ACCENTED);
            queue.push(Voice {
                start,
                end: start + knock.map_or(CLICK, |k| k.len() as u64),
                knock,
                cosine: 1.,
                ds,
                dc,
                gain: 1.,
                slope: 1.,
                pull: 1.,
                click: true,
                strip: strips.index(timeline.click_channel),
                ..Voice::default()
            });
        }
        queue.sort_by_key(|v| v.start);
        let home = queue.partition_point(|v| v.start < timeline.lead);
        turns.fill([0; 128]);
        Self {
            live_turns: turns,
            queue,
            next: 0,
            active: [Voice::default(); VOICES],
            count: 0,
            frame: 0,
            end: timeline.end,
            line: timeline,
            home,
            round: 0,
            delay: desk.master_delay(),
            light: Light::new(desk.lit()),
            desk,
            strips,
            stock: Arc::new(Stock { banks, seats }),
            owners,
            guests,
            programs: sounds.programs,
            tuning: sounds.tuning,
            tail,
            long,
        }
    }
    /// Frames since the beginning of the music, in a loop of this round. They
    /// count as at the usual tempo, so players of any speed can be compared.
    pub fn elapsed(&self) -> u64 {
        let own = self.frame.saturating_sub(self.line.lead);
        (own as f64 * self.pace()).round() as u64
    }
    fn pace(&self) -> f64 {
        if self.line.speed > 0. {
            self.line.speed
        } else {
            1.
        }
    }
    /// Get ready to sound from `place` on, where another player has reached it
    /// after `near` frames. The returned number of frames has to be rendered
    /// first. Guests keep their own time and cannot follow.
    pub fn seek(&mut self, place: f64, near: u64) -> Option<u64> {
        let lead = self.line.lead;
        let target = self
            .line
            .find(place, lead as f64 + near as f64 / self.pace())?;
        let ringing = self.long.iter().filter(|s| s.0 < target && s.1 > target);
        let from = ringing
            .map(|s| s.0)
            .fold(target.saturating_sub(ROLL), u64::min);
        let from = from.max(target.saturating_sub(5 * ROLL)).max(lead);
        self.frame = from;
        self.next = self.queue.partition_point(|v| v.start < from);
        self.count = 0;
        Some(target.max(from) - from)
    }
    /// Take up keys somebody plays along, from here on without allocation.
    fn listen(&mut self) {
        for _ in 0..LIVE {
            let Some((channel, midi, velocity)) = self.desk.key() else {
                return;
            };
            let strip = self.strips.index(channel);
            if let Some(guest) = self.guests.iter_mut().find(|g| g.strip == strip) {
                if guest.events.len() < guest.events.capacity() {
                    guest.events.push(Event {
                        offset: 0,
                        pitch: midi,
                        velocity,
                    });
                }
                continue;
            }
            let held = Some((channel, midi));
            for voice in &mut self.active[..self.count] {
                if voice.held == held {
                    voice.held = None;
                    match (&mut voice.tone, &mut voice.bowed) {
                        (Some(tone), _) => tone.release(),
                        (_, Some(bowed)) => bowed.release(),
                        _ => voice.end = self.frame + RELEASE,
                    }
                }
            }
            if velocity > 0 {
                let voice = self.struck(channel, midi, strip);
                self.sound(voice, channel, (midi, velocity));
            }
        }
    }
    /// Program and offset of a key.
    fn pitch(&self, channel: u16, midi: u8) -> (u8, f64) {
        let own = self.programs.get(usize::from(channel));
        let program = own.copied().unwrap_or(0);
        let offset = if program == DRUMS {
            0.
        } else {
            self.tuning[usize::from(midi % 12)]
        };
        (program, offset)
    }
    /// Start every layer of a struck key, without one a computed string.
    fn sound(&mut self, voice: Voice, channel: u16, (midi, velocity): (u8, u8)) {
        let (program, offset) = self.pitch(channel, midi);
        let stock = self.stock.clone();
        let mut played = false;
        for (at, seat) in stock.seats.iter().enumerate() {
            if seat.channel != channel {
                continue;
            }
            played = true;
            let note = Note {
                start: self.frame,
                end: u64::MAX,
                midi,
                velocity,
                settle: velocity,
                channel,
                staff: 0,
                rings: false,
                glide: 0,
                bend: None,
                color: velin_playback::Color::default(),
                bow: velin_playback::Bow::default(),
                pick: velin_playback::Pick::default(),
            };
            let count = &mut self.live_turns[at][usize::from(midi)];
            *count = count.wrapping_add(1);
            let turn = *count;
            seat.parts(&note, offset, self.frame, turn, &mut |part| {
                self.admit(Voice {
                    gain: STRINGS,
                    bank: at.try_into().unwrap_or(u8::MAX),
                    bowed: Some(part.tone),
                    ..voice
                });
            });
        }
        if played {
            return;
        }
        let bank = owner(
            &self.owners,
            (!stock.banks.is_empty()).then_some(0),
            channel,
        );
        let own = bank.and_then(|b| stock.banks.get(usize::from(b)));
        let mut any = false;
        for tone in own
            .into_iter()
            .flat_map(|b| b.tones(program, (midi, offset), velocity, u64::MAX))
        {
            any = true;
            let voice = Voice {
                gain: LEVEL,
                bank: bank.unwrap_or(0),
                ..voice
            };
            self.admit(voice.placed(Some(tone)));
        }
        if !any && !own.is_some_and(|b| b.layered) {
            self.admit(Voice {
                gain: 0.14 * f32::from(velocity) / 127.,
                ..voice
            });
        }
    }
    fn struck(&self, channel: u16, midi: u8, strip: usize) -> Voice {
        let (_, offset) = self.pitch(channel, midi);
        let angle = TAU * 440. * 2f64.powf((f64::from(midi) + offset - 69.) / 12.);
        let angle = angle / f64::from(RATE);
        let (ds, dc) = angle.sin_cos();
        Voice {
            angle,
            slope: 1.,
            pull: 1.,
            start: self.frame,
            end: u64::MAX,
            cosine: 1.,
            ds,
            dc,
            left: 1.,
            right: 1.,
            strip,
            held: Some((channel, midi)),
            ..Voice::default()
        }
    }
    /// Remove the latency of the frozen master chain from an offline render.
    /// Keep processing at the end so the last delayed sample is included.
    pub fn align_export(&mut self) {
        if self.frame == 0 && self.line.cycle.is_none() {
            let mut left = self.delay;
            let mut scratch = [0.; 2 * BLOCK];
            while left > 0 {
                let count = left.min(BLOCK as u64) as usize;
                self.render(&mut scratch[..2 * count]);
                left -= count as u64;
            }
        }
    }
    /// Frames left, without end while looping.
    pub fn remaining(&self) -> u64 {
        if self.line.cycle.is_some() {
            return u64::MAX;
        }
        (self.end + self.tail + self.delay).saturating_sub(self.frame)
    }
    /// Start the next round. Sums of exact lengths keep long loops in time.
    fn rewind(&mut self, length: f64) {
        self.round = self.round.wrapping_add(1);
        let edge = |round: u32| (f64::from(round) * length).round_ties_even() as u64;
        self.frame = self.line.lead;
        self.end = self.line.lead + (edge(self.round + 1) - edge(self.round)).max(1);
        self.next = self.home;
        for guest in &mut self.guests {
            guest.next = guest.home;
        }
        // Aufnahmen klingen über die Naht hinweg aus.
        let mut kept = 0;
        for i in 0..self.count {
            if self.active[i].recorded() {
                self.active[kept] = self.active[i];
                kept += 1;
            }
        }
        self.count = kept;
    }
    /// A slot for a new voice, if need be from the quietest released one.
    fn admit(&mut self, voice: Voice) {
        if self.count < VOICES {
            self.active[self.count] = voice;
            self.count += 1;
            return;
        }
        let released = self.active.iter_mut().filter_map(|v| {
            let level = v.released()?;
            Some((level, v))
        });
        if let Some((_, slot)) = released.min_by(|a, b| a.0.total_cmp(&b.0)) {
            *slot = voice;
        }
    }
    /// Exact position and its speed in ticks per frame.
    pub fn place(&self) -> (f64, f64) {
        let (at, speed) = self.line.place(self.frame);
        // Im Ausklang steht die Linie.
        if self.frame < self.line.lead {
            // Im Vorzähler liegt die Stelle entsprechend früher.
            let (_, speed) = self.line.place(self.line.lead + 1);
            return (at - (self.line.lead - self.frame) as f64 * speed, speed);
        }
        // Genau auf der Naht einer Schleife läuft sie weiter.
        let still = self.frame >= self.end && self.line.cycle.is_none();
        (at, if still { 0. } else { speed })
    }
    /// Ticks played since the beginning, over repeats, jumps and every round
    /// of a loop. Stands still while the last sounds fade.
    pub fn travelled(&self) -> f64 {
        let round = self.line.tick(self.end) - self.line.tick(self.line.lead);
        f64::from(self.round) * round + self.line.tick(self.frame.min(self.end))
    }
    pub fn slot(&self) -> usize {
        self.line.slot(self.frame)
    }
    /// Fill interleaved stereo frames. Any tail after the piece is silent.
    pub fn render(&mut self, buffer: &mut [f32]) -> usize {
        buffer.fill(0.);
        let n = (buffer.len() / 2).min(usize::try_from(self.remaining()).unwrap_or(usize::MAX));
        self.strips.load(&self.desk);
        self.light.load(self.desk.lit());
        self.listen();
        let stock = self.stock.clone();
        let pairs = buffer[..2 * n].as_chunks_mut::<2>().0;
        let mut done = 0;
        while done < n {
            if let Some(length) = self.line.cycle
                && self.frame >= self.end
            {
                self.rewind(length);
            }
            // Ein Abschnitt endet spätestens an der Naht einer Schleife.
            let mut count = (n - done).min(BLOCK);
            if self.line.cycle.is_some() {
                count = count.min((self.end - self.frame) as usize);
            }
            for guest in &mut self.guests {
                guest.render(self.frame, count, &self.light);
            }
            for i in 0..count {
                self.light.step();
                self.step(i, &stock);
                for guest in &self.guests {
                    let level = guest.level(&self.light);
                    let [left, right] = guest.out[i].map(|v| v * level);
                    self.strips.add(guest.strip, i, (left, right));
                }
                self.frame += 1;
            }
            let out = &mut pairs[done..done + count];
            self.strips.mix(out, self.frame - count as u64);
            for (i, pair) in out.iter_mut().rev().enumerate() {
                let left = self.end + self.tail + self.delay - self.frame + i as u64 + 1;
                if self.tail == 0 || left >= FADE {
                    break;
                }
                let fade = left as f32 / FADE as f32;
                *pair = pair.map(|v| v * fade);
            }
            done += count;
        }
        self.strips.store(&self.desk);
        n
    }
    /// Every own voice at the current frame, `at` in its block.
    fn step(&mut self, at: usize, stock: &Stock) {
        let mut j = 0;
        while j < self.count {
            if self.active[j].end <= self.frame {
                self.count -= 1;
                self.active[j] = self.active[self.count];
            } else {
                j += 1;
            }
        }
        while self.next < self.queue.len() && self.queue[self.next].start <= self.frame {
            let voice = self.queue[self.next];
            self.next += 1;
            if voice.end > self.frame {
                self.admit(voice);
            }
        }
        for voice in &mut self.active[..self.count] {
            let (left, right) = voice.play(self.frame, stock);
            let level = self.light.level(voice.light);
            let sample = (left * level, right * level);
            self.strips.add(voice.strip, at, sample);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use velin_playback::Note;

    fn line(cycle: Option<f64>) -> Timeline {
        let note = |start, channel| Note {
            midi: 60,
            start,
            end: start + 4000,
            velocity: 100,
            settle: 100,
            channel,
            staff: channel,
            rings: false,
            glide: 0,
            bend: None,
            color: velin_playback::Color::default(),
            bow: velin_playback::Bow::default(),
            pick: velin_playback::Pick::default(),
        };
        Timeline {
            points: vec![velin_playback::Point::default(); 2],
            notes: vec![note(700, 0), note(6000, 1)],
            end: 10_000,
            cycle,
            ..Timeline::default()
        }
    }
    /// Eine Schleife zählt über ihre Naht weiter und steht dort nicht still.
    #[test]
    fn a_loop_goes_on_counting_over_its_seam() {
        let mut plan = line(Some(10_000.));
        plan.points = [0, 1000]
            .map(|tick| velin_playback::Point {
                frame: tick as f64 * 10.,
                tick,
                slot: tick,
            })
            .to_vec();
        let mut player = Player::new(plan, Arc::new(Desk::new(&[[1.; 2]; 3])));
        let mut block = vec![0.; 2 * 2500];
        for i in 1..=10 {
            player.render(&mut block);
            assert!((player.travelled() - 250. * f64::from(i)).abs() < 1e-6);
            assert!((player.place().1 - 0.1).abs() < 1e-9);
        }
    }
    /// Eine mitgespielte Taste klingt bis zum Loslassen und klickt nicht.
    #[test]
    fn played_keys_sound_beside_the_line() {
        let desk = Arc::new(Desk::new(&[[1.; 2]; 3]));
        let mut plan = line(None);
        plan.notes.clear();
        let mut player = Player::new(plan, desk.clone());
        let mut block = vec![0.; 2 * 2000];
        player.render(&mut block);
        assert!(block.iter().all(|x| *x == 0.));
        assert!(desk.press(0, 69, 100));
        player.render(&mut block);
        let peak = |b: &[f32]| b.iter().fold(0f32, |a, x| a.max(x.abs()));
        assert!(peak(&block) > 0.05 && block[0].abs() < 1e-3);
        assert!(desk.press(0, 69, 0));
        player.render(&mut block);
        assert!(peak(&block[..200]) > 0.05 && peak(&block[2 * 1440..]) == 0.);
        let steps = block.windows(3).map(|w| (w[2] - w[0]).abs());
        assert!(steps.fold(0., f32::max) < 0.02);
        // Eine volle Schlange verwirft, statt zu warten.
        assert!((0..32).all(|_| desk.press(0, 60, 1)) && !desk.press(0, 60, 1));
    }
    /// Eine dunkle Zeile läuft lautlos mit und ist mitten im Ton wieder da.
    #[test]
    fn the_light_moves_between_staves_at_once() {
        let desk = Arc::new(Desk::new(&[[1.; 2]; 3]));
        let make = |only: Option<u16>| {
            let mut plan = line(None);
            for note in &mut plan.notes {
                (note.start, note.end) = (0, 90_000);
            }
            plan.notes[1].midi = 67;
            plan.notes.retain(|n| only.is_none_or(|s| n.staff == s));
            (plan.end, plan.clicks) = (90_000, vec![(80_000, 1000.)]);
            plan.click_channel = 2;
            Player::new(plan, desk.clone())
        };
        let alone = |only| {
            let mut sound = vec![0.; 2 * 90_000];
            make(only).render(&mut sound);
            sound
        };
        let (both, upper, lower) = (alone(None), alone(Some(0)), alone(Some(1)));
        let mut player = make(None);
        let mut sound = vec![0.; both.len()];
        let mut from = 0;
        // Alle, obere, untere, beide und eine Zeile ohne Noten.
        for (i, lit) in [0, 1, 2, 3, 4].into_iter().enumerate() {
            desk.light(lit);
            let to = 2 * 15_000 * (i + 1);
            player.render(&mut sound[from..to]);
            from = to;
        }
        player.render(&mut sound[from..]);
        let same = |own: &[f32], part: usize| {
            let part = 2 * (15_000 * part + 720)..2 * 15_000 * (part + 1);
            let pairs = sound[part.clone()].iter().zip(&own[part]);
            pairs.map(|(a, b)| (a - b).abs()).fold(0., f32::max) < 1e-6
        };
        assert!(same(&both, 0) && same(&upper, 1) && same(&lower, 2) && same(&both, 3));
        assert!(!same(&both, 1) && !same(&upper, 2));
        let still = vec![0.; both.len()];
        assert!(same(&still, 4));
        // Der Klick bleibt hörbar.
        assert!(sound[2 * 80_100..2 * 81_000].iter().any(|x| x.abs() > 0.1));
        // Kein Sprung beim Wechsel.
        let steps = sound[..2 * 75_000].windows(3).map(|w| (w[2] - w[0]).abs());
        assert!(steps.fold(0., f32::max) < 0.03);
        desk.light(1 << 127);
        assert_eq!(desk.lit(), 1 << 127);
    }
    /// Ein fremdes Klavier bekommt nur die Tasten der hellen Hand.
    #[test]
    fn a_guest_with_two_staves_drops_the_dark_keys() {
        type Log = Arc<Mutex<Vec<(u8, u8)>>>;
        struct Probe(Log);
        impl Instrument for Probe {
            fn render(&mut self, events: &[Event], out: &mut [[f32; 2]]) {
                let own = events.iter().map(|e| (e.pitch, e.velocity));
                self.0.lock().unwrap().extend(own);
                out.fill([0.5; 2]);
            }
        }
        let play = |hands: bool| {
            let mut plan = line(None);
            let first = plan.notes[0].clone();
            let long = |start, midi, staff| Note {
                start,
                end: 9000,
                midi,
                channel: 0,
                staff: if hands { staff } else { 0 },
                ..first.clone()
            };
            plan.notes = vec![long(0, 60, 0), long(0, 48, 1), long(4000, 64, 0)];
            plan.notes.push(long(4000, 50, 1));
            let log = Log::default();
            let sounds = Sounds {
                guests: vec![(0, Box::new(Probe(log.clone())))],
                ..Sounds::default()
            };
            let desk = Arc::new(Desk::new(&[[1.; 2]; 2]));
            let mut player = Player::with(plan, desk.clone(), sounds);
            let mut sound = vec![0.; 2 * 2000];
            player.render(&mut sound);
            desk.light(if hands { 1 } else { 2 });
            for _ in 0..4 {
                player.render(&mut sound);
            }
            (std::mem::take(&mut *log.lock().unwrap()), sound[0])
        };
        // Die dunkle Hand lässt los, danach spielt nur noch die helle.
        let (keys, level) = play(true);
        let hands = [(48, 100), (60, 100), (48, 0), (64, 100), (60, 0), (64, 0)];
        assert_eq!((keys.as_slice(), level), (hands.as_slice(), 0.5));
        // Eine einzelne Zeile spielt lautlos weiter.
        let (keys, level) = play(false);
        assert_eq!((keys.len(), level), (8, 0.));
    }
    /// Ein zweiter Spieler setzt mitten im Stück genau dort fort, wo der erste
    /// steht, auch in lange gehaltenen Tönen und beim zweiten Durchgang.
    #[test]
    fn a_player_takes_over_in_the_middle() {
        let point = |frame: f64, tick, slot| velin_playback::Point { frame, tick, slot };
        let make = || {
            let mut plan = line(None);
            // Dieselben 1000 Ticks erklingen zweimal.
            plan.points = vec![
                point(0., 0, 0),
                point(300_000., 1000, 0),
                point(600_000., 2000, 1000),
            ];
            plan.notes[0].end = 280_000;
            plan.notes[1].start = 400_000;
            plan.notes[1].end = 420_000;
            plan.end = 600_000;
            Player::new(plan, Arc::new(Desk::new(&[[1.; 2]; 3])))
        };
        for at in [250_000, 410_000] {
            let mut first = make();
            let mut sound = vec![0.; 2 * at];
            first.render(&mut sound);
            let mut second = make();
            let roll = second.seek(first.place().0, first.elapsed()).unwrap();
            assert!(roll > 0 && roll <= 5 * ROLL);
            second.render(&mut vec![0.; 2 * roll as usize]);
            assert_eq!(second.elapsed(), first.elapsed());
            let (mut a, mut b) = (vec![0.; 4000], vec![0.; 4000]);
            first.render(&mut a);
            second.render(&mut b);
            assert!(a.iter().any(|x| x.abs() > 1e-3));
            let apart = a.iter().zip(&b).map(|(a, b)| (a - b).abs());
            assert!(apart.fold(0., f32::max) < 1e-4);
        }
        assert!(make().seek(5000., 0).is_none());
    }
    /// Aufnahmen klingen nach dem letzten Ton aus und enden in Stille.
    #[test]
    fn recorded_sounds_ring_out_without_a_click() {
        let make = || {
            let sounds = Sounds {
                seats: Vec::new(),
                fonts: Vec::new(),
                tuning: [0.; 12],
                bank: Bank::read(&bank::sample(1000)).map(Arc::new),
                programs: vec![40, 40],
                guests: Vec::new(),
                effects: Vec::new(),
            };
            Player::with(line(None), Arc::new(Desk::new(&[[1.; 2]; 3])), sounds)
        };
        let mut whole = vec![0.; 2 * 60_000];
        assert_eq!(make().render(&mut whole), 10_000 + TAIL as usize);
        assert!(whole[..1400].iter().all(|x| *x == 0.));
        assert!(whole[20_000..21_000].iter().any(|x| x.abs() > 0.05));
        let edge = 2 * (10_000 + TAIL as usize);
        assert!(whole[edge - 200..].iter().all(|x| x.abs() < 1e-3));
        let mut blocks = vec![0.; whole.len()];
        let mut player = make();
        for b in blocks.chunks_mut(334) {
            player.render(b);
        }
        assert_eq!(blocks, whole);
    }
    /// Fremde Instrumente bekommen ihre Tasten bildgenau, auch in Schleifen.
    #[test]
    fn guests_get_exact_keys_and_their_own_strip() {
        type Log = Arc<Mutex<(u64, Vec<(u64, u8)>)>>;
        struct Probe(Log);
        impl Instrument for Probe {
            fn render(&mut self, events: &[Event], out: &mut [[f32; 2]]) {
                let mut log = self.0.lock().unwrap();
                for event in events {
                    assert!((event.offset as usize) < out.len());
                    let at = log.0 + u64::from(event.offset);
                    log.1.push((at, event.velocity));
                }
                log.0 += out.len() as u64;
                out.fill([0.25, 0.5]);
            }
        }
        let log = Log::default();
        let sounds = Sounds {
            tuning: [0.; 12],
            guests: vec![(1, Box::new(Probe(log.clone())))],
            effects: Vec::new(),
            ..Sounds::default()
        };
        // Der Zug des Gasts ist halb so laut.
        let desk = Arc::new(Desk::new(&[[1.; 2], [0.5; 2], [1.; 2]]));
        let mut player = Player::with(line(Some(10_000.)), desk, sounds);
        let mut buffer = vec![0.; 2 * 1000];
        player.render(&mut buffer);
        assert_eq!(buffer[..2], [0.125, 0.25]);
        for _ in 0..20 {
            player.render(&mut buffer);
        }
        let keys = [(6000, 100), (9999, 0), (16_000, 100), (19_999, 0)];
        assert_eq!(log.lock().unwrap().1, keys);
    }
    fn player(velocity: u8) -> Player {
        fading(velocity, velocity)
    }
    fn fading(velocity: u8, settle: u8) -> Player {
        Player::new(
            Timeline {
                points: vec![velin_playback::Point::default(); 2],
                notes: vec![Note {
                    midi: 69,
                    start: 123,
                    end: 6123,
                    velocity,
                    settle,
                    channel: 0,
                    staff: 0,
                    rings: false,
                    glide: 0,
                    bend: None,
                    color: velin_playback::Color::default(),
                    bow: velin_playback::Bow::default(),
                    pick: velin_playback::Pick::default(),
                }],
                end: 6200,
                ..Timeline::default()
            },
            Arc::new(Desk::new(&[[1.; 2]; 2])),
        )
    }
    #[test]
    fn exact_boundaries_and_block_invariance() {
        let mut whole = vec![0.; 13000];
        assert_eq!(player(96).render(&mut whole), 6200);
        let mut blocks = vec![0.; 13000];
        let mut voice = player(96);
        for b in blocks.chunks_mut(256) {
            voice.render(b);
        }
        assert_eq!(blocks, whole);
        assert!(whole[..246].iter().chain(&whole[12246..]).all(|x| *x == 0.));
        assert!(whole.iter().all(|x| x.is_finite() && x.abs() < 1.));
        assert!(whole.iter().any(|x| x.abs() > 0.05));
        player(48).render(&mut blocks);
        let energy = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>();
        assert!(energy(&blocks) < energy(&whole) * 0.4);
    }
    /// MS-196: Die Tonhöhe folgt ihrer Kurve auch im erzeugten Klang.
    #[test]
    fn a_bent_note_sounds_higher_in_its_middle() {
        let render = |text: Option<&str>| {
            let mut player = player(96);
            let voice = player.queue.first_mut().unwrap();
            voice.curve = text.map(|t| (Bend::parse(t).unwrap(), 6000.));
            let mut buffer = vec![0.; 13000];
            player.render(&mut buffer);
            let left: Vec<f32> = buffer.chunks(2).map(|c| c[0]).collect();
            let count = |range: std::ops::Range<usize>| {
                let own = left[range].windows(2);
                own.filter(|w| w[0] < 0. && w[1] >= 0.).count()
            };
            // Mitte des Verlaufs oben, Ende wieder unten.
            (count(1700..3100), count(4700..6100))
        };
        let (plain, bent) = (render(None), render(Some("return 1200")));
        assert!(bent.0 * 10 > plain.0 * 17, "{plain:?} {bent:?}");
        assert!(bent.1.abs_diff(plain.1) <= 1, "{plain:?} {bent:?}");
    }
    /// MS-134: Dem kräftigen Ansatz folgt ein leiserer Verlauf.
    #[test]
    fn forte_piano_settles_after_its_attack() {
        let energy = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>();
        let render = |mut player: Player| {
            let mut buffer = vec![0.; 13000];
            player.render(&mut buffer);
            (energy(&buffer[..2000]), energy(&buffer[11000..12000]))
        };
        let (loud, soft, both) = (
            render(player(96)),
            render(player(48)),
            render(fading(96, 48)),
        );
        assert!(both.0 > 3. * soft.0 && both.0 < loud.0);
        assert!(both.1 < 1.1 * soft.1);
    }
}
