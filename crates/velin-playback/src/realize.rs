//! Ausführung der geschriebenen Noten: Haltebögen, klingende Längen,
//! Akzente, Legatobögen, Verzierungen, Tremoli und Atemzeichen.
use crate::bend::Bend;
use crate::color::{Color, Colors};
use crate::level::Heard;
use crate::swing::Swing;
use crate::tremolo;
use crate::{Bow, Clock, Cut, Note, Pick, RATE, Result, Roll, Timing};
use std::collections::{BTreeMap, HashMap};
use velin_model::{
    Event, EventKind, GraceGroup, GracePlacement, Mark, MarkAnchor, MarkKind, MarkParameters,
    NoteHead, ObjectId, PlaybackMode, Score, SlashLook, StrokeHead, TickGrid,
};
use velin_notation::{key_alterations, key_at};
use velin_time::Rational64;
use velin_tuning::Board;

/// Länge eines Hörbeispiels bei der Eingabe.
pub(crate) const SAMPLE: u64 = 8640;
/// Anschläge je Sekunde bei Trillern und ungemessenen Tremoli.
const RAPID: f64 = 12.;
/// Längste Gruppe kurzer Vorschläge: 80 ms.
const CRUSH: u64 = RATE as u64 * 80 / 1000;
/// Halbtöne der Stufen C bis H.
const NATURAL: [i64; 7] = [0, 2, 4, 5, 7, 9, 11];

/// Ein klingender Einsatz mit seinen Zeichen.
struct Sound<'a> {
    event: &'a Event,
    staff: usize,
    from: usize,
    to: usize,
    signs: Signs,
    /// Swing, wenn dieser Einsatz ein Paar beginnt oder beendet.
    leads: Option<Swing>,
    trails: Option<Swing>,
}
impl Sound<'_> {
    fn group(&self, placement: GracePlacement) -> Option<&GraceGroup> {
        self.event.grace.iter().find(|g| g.placement == placement)
    }
    /// Dauer des Nachschlags am Ende.
    fn late(&self, clock: &Clock) -> u64 {
        let own = self.group(GracePlacement::After);
        own.map_or(0, |_| (self.finish(clock) - self.begin(clock)) / 4)
    }
    /// Frame des Einsatzes.
    fn begin(&self, clock: &Clock) -> u64 {
        match self.trails {
            Some(s) => middle(clock, self.from - s.unit, s),
            None => clock.start(self.from),
        }
    }
    /// Frame des geschriebenen Endes.
    fn finish(&self, clock: &Clock) -> u64 {
        match self.leads {
            Some(s) => middle(clock, self.from, s),
            None => clock.stop(self.to),
        }
    }
}
fn middle(clock: &Clock, from: usize, swing: Swing) -> u64 {
    let (a, b) = (clock.start(from), clock.stop(from + 2 * swing.unit));
    a + ((b - a) as f64 * swing.ratio).round_ties_even() as u64
}
#[derive(Default, Clone, Copy)]
struct Signs {
    /// Anteil der notierten Dauer in Hundertsteln.
    length: Option<u64>,
    /// Staccato und Tenuto treffen als Portato zusammen.
    dot: bool,
    line: bool,
    accent: u8,
    ornament: Option<Ornament>,
    /// Fester Abstand der Nebennote in Halbtönen.
    near: Option<u8>,
    /// Klingt ungedämpft aus.
    ring: bool,
    strokes: u32,
    /// Lokales Atemzeichen, das nur den Ton kürzt.
    breath: bool,
    /// Bogen zum nächsten Einsatz derselben Stimme.
    legato: bool,
}
#[derive(Clone, Copy)]
enum Ornament {
    Trill,
    /// Folge aus Hauptton (0), oberem (1) und unterem (−1) Nachbarn.
    Figure(&'static [i8]),
}
impl Signs {
    fn shorten(&mut self, percent: u64) {
        self.length = Some(self.length.map_or(percent, |old| old.min(percent)));
    }
    fn gate(&self) -> Option<u64> {
        match (self.dot, self.line, self.length) {
            (true, true, None) => Some(75),
            (true, _, None) => Some(50),
            (false, true, None) => Some(100),
            (true, _, Some(other)) => Some(other.min(50)),
            (_, _, other) => other,
        }
    }
}

pub(crate) struct Piece<'a> {
    /// Geordnet nach Zeile, Stimme und Beginn.
    sounds: Vec<Sound<'a>>,
    index: HashMap<ObjectId, usize>,
    ties: HashMap<ObjectId, ObjectId>,
    /// Kopf zu dem Kopf, der ihn gebunden hält.
    held: HashMap<ObjectId, ObjectId>,
    /// Kopf zu seinem Einsatz.
    homes: HashMap<ObjectId, usize>,
    /// Längster Einsatz je Zeile und Beginn, auch Pausen.
    spans: Vec<HashMap<usize, usize>>,
    /// Mischerzug je Zeile.
    channels: Vec<u16>,
    /// Platz eines Kopfs im gebrochenen Akkord und Anzahl der Töne.
    /// Platz im gebrochenen Akkord, Zahl der Töne und Schritt in Millisekunden.
    rolls: HashMap<ObjectId, (u64, u64, u64)>,
    /// Ziel eines Übergangs in Halbtönen und ob er stufenlos ist.
    glides: HashMap<ObjectId, (i8, bool)>,
    /// Tonhöhenkurve eines Kopfs und eines ganzen Einsatzes.
    bends: HashMap<ObjectId, Bend>,
    dives: HashMap<usize, Bend>,
    /// Halbtöne, die ein Flageolett höher klingt als gegriffen.
    lifts: HashMap<ObjectId, u8>,
    /// Von der linken Hand angeschlagen, daher leiser.
    soft: std::collections::HashSet<ObjectId>,
    /// Saite, Bund und Dämpfung jedes Kopfs auf einem Griffbrett.
    picks: HashMap<ObjectId, Pick>,
    /// Partner eines Wechseltremolos, Balken und ob er folgt.
    pairs: HashMap<usize, (usize, u32, bool)>,
    /// Aufbau und Taktgrenzen, für Bögen in eine spätere Klammer.
    form: Option<crate::form::Form>,
    bounds: Vec<usize>,
    last: usize,
    pauses: Vec<usize>,
    pub colors: Option<Colors>,
}

/// Aufschlag jedes Flageoletts auf seinen gegriffenen Ton.
fn lifts(score: &Score) -> HashMap<ObjectId, u8> {
    let marks = score.marks.iter().filter(|m| m.kind == MarkKind::Harmonic);
    let marks = marks.filter(|m| m.playback != PlaybackMode::Off);
    let wanted: HashMap<_, _> = marks
        .filter_map(|m| match (m.anchor, &m.parameters) {
            (MarkAnchor::Head { head_id }, MarkParameters::Text(text)) => {
                Some((head_id, text == "natural"))
            }
            _ => None,
        })
        .collect();
    let mut all = HashMap::new();
    if wanted.is_empty() {
        return all;
    }
    for (line, staff) in score.staves().enumerate() {
        for (bar, measure) in staff.measures.iter().enumerate() {
            for event in measure.voices.voices.iter().flatten() {
                let EventKind::Chord { heads } = &event.kind else {
                    continue;
                };
                if !heads.iter().any(|h| wanted.contains_key(&h.id())) {
                    continue;
                }
                let board = velin_tuning::Board::at(score, line, bar);
                let places = board.as_ref().map(|b| b.places(heads));
                for (i, head) in heads.iter().enumerate() {
                    let own = match wanted.get(&head.id()) {
                        // Künstlich klingt es eine Oktave über dem Griff.
                        Some(false) => Some(12),
                        Some(true) => places.as_ref().and_then(|p| {
                            let fret = p.get(i).copied().flatten()?.1;
                            board.as_ref()?.natural(fret)
                        }),
                        None => None,
                    };
                    all.extend(own.map(|lift| (head.id(), lift)));
                }
            }
        }
    }
    all
}

impl<'a> Piece<'a> {
    pub fn read(score: &'a Score, grid: &TickGrid<'_>) -> Result<Self> {
        let mut sounds = Vec::new();
        let mut spans = Vec::new();
        let mut last = 0;
        for (staff, line) in score.staves().enumerate() {
            if line.measures.len() != score.measures.len() {
                return Err("Unvollständige Taktfolge");
            }
            let mut starts: HashMap<usize, usize> = HashMap::new();
            for (bar, measure) in line.measures.iter().enumerate() {
                for event in measure.voices.voices.iter().flatten() {
                    let from = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                    let to = from.saturating_add(grid.duration(event)?);
                    if to > grid.bounds()[bar + 1] {
                        return Err("Überhang");
                    }
                    let longest = starts.entry(from).or_default();
                    *longest = (*longest).max(to - from);
                    last = last.max(to);
                    if event.playback != PlaybackMode::Off
                        && matches!(event.kind, EventKind::Chord { .. })
                    {
                        sounds.push(Sound {
                            event,
                            staff,
                            from,
                            to,
                            signs: Signs::default(),
                            leads: None,
                            trails: None,
                        });
                    }
                }
            }
            spans.push(starts);
        }
        sounds.sort_by_key(|s| (s.staff, s.event.voice, s.from));
        let index = sounds.iter().enumerate();
        let ties = score
            .marks
            .iter()
            .filter(|m| m.kind == MarkKind::Tie && m.playback != PlaybackMode::Off);
        let ties: HashMap<_, _> = ties
            .filter_map(|m| match m.anchor {
                MarkAnchor::TwoHeads { first, second } => Some((first, second)),
                _ => None,
            })
            .collect();
        let mut homes = HashMap::new();
        for (i, sound) in sounds.iter().enumerate() {
            for item in pitches(sound.event) {
                homes.insert(item?.0, i);
            }
        }
        Ok(Self {
            index: index.map(|(i, s)| (s.event.id(), i)).collect(),
            held: ties.iter().map(|(a, b)| (*b, *a)).collect(),
            ties,
            homes,
            sounds,
            form: crate::form::Form::read(score, grid).ok(),
            bounds: grid.bounds().to_vec(),
            spans,
            channels: score
                .instruments
                .iter()
                .enumerate()
                .flat_map(|(i, part)| part.staves.iter().map(move |_| crate::channel(i)))
                .collect(),
            rolls: HashMap::new(),
            glides: HashMap::new(),
            bends: HashMap::new(),
            dives: HashMap::new(),
            lifts: lifts(score),
            soft: std::collections::HashSet::new(),
            picks: HashMap::new(),
            pairs: HashMap::new(),
            last,
            pauses: Vec::new(),
            colors: None,
        })
    }
    /// Die Hand streicht über gegriffene Schrägstriche: auf dem Schlag ab,
    /// dazwischen auf, dort klingen die tiefen Saiten schwächer.
    pub fn strum(&mut self) -> Result<()> {
        for sound in &self.sounds {
            let EventKind::Chord { heads } = &sound.event.kind else {
                continue;
            };
            let own = heads.iter().filter_map(|h| Some((h.string_fret?, h.id())));
            let mut own: Vec<_> = own.map(|(s, id)| (s.string, id)).collect();
            if sound.event.look.slash == SlashLook::None || own.len() < 2 {
                continue;
            }
            own.sort_unstable_by_key(|s| std::cmp::Reverse(s.0));
            if between(sound.event)? {
                self.soft
                    .extend(own.iter().take(own.len() / 2).map(|s| s.1));
                own.reverse();
            }
            let count = own.len() as u64;
            let own = (0..).zip(own).map(|(k, (_, id))| (id, (k, count, 9)));
            self.rolls.extend(own);
        }
        Ok(())
    }
    /// Saiten und Bünde gezupfter Instrumente, ein Kreuz als Notenkopf dämpft.
    pub fn finger(&mut self, score: &Score) -> Result<()> {
        let mut boards: HashMap<(usize, usize), Option<Board>> = HashMap::new();
        for sound in &self.sounds {
            let EventKind::Chord { heads } = &sound.event.kind else {
                continue;
            };
            let bar = self.bounds.partition_point(|b| *b <= sound.from);
            let bar = bar.checked_sub(1).ok_or("Takt")?;
            let own = || {
                let part = score.instrument_at(sound.staff)?;
                let id = score
                    .change_at(part, bar)
                    .map_or(&part.profile_id, |c| &c.profile_id);
                let family = velin_instruments::profile(id)?.family;
                (family == velin_instruments::Family::Plucked)
                    .then(|| Board::at(score, sound.staff, bar))?
            };
            let board = boards.entry((sound.staff, bar)).or_insert_with(own);
            let Some(board) = board else { continue };
            for (head, place) in heads.iter().zip(board.places(heads)) {
                let (string, fret) = place.map_or((0, 0), |(s, f)| (s + 1, f));
                let pick = Pick {
                    string: string.try_into().unwrap_or(0),
                    fret,
                    dead: head.look.shape == Some(StrokeHead::Cross),
                };
                self.picks.insert(head.id(), pick);
            }
            // Ausgeschriebene Akkorde streicht das Plektrum zwischen den
            // Schlägen ebenso zurück. Auf Nylon zupfen die Finger zugleich.
            let mut own: Vec<_> = heads
                .iter()
                .filter_map(|h| Some((self.picks.get(&h.id())?.string, h.id())))
                .filter(|h| h.0 > 0)
                .collect();
            let free = own.iter().all(|h| !self.rolls.contains_key(&h.1));
            let part = score.instrument_at(sound.staff);
            let nylon = part.is_some_and(|p| p.profile_id.contains("nylon"));
            if own.len() > 2 && free && !nylon && between(sound.event)? {
                own.sort_unstable();
                let count = own.len() as u64;
                self.soft
                    .extend(own.iter().skip(own.len().div_ceil(2)).map(|h| h.1));
                let own = (0..).zip(own).map(|(k, (_, id))| (id, (k, count, 7)));
                self.rolls.extend(own);
            }
        }
        Ok(())
    }
    /// Wie das Instrument an dieser Stelle ein freies Tremolo spielt, und die
    /// Unruhe dieser Stelle.
    fn hand(&self, score: &Score, sound: &Sound<'_>) -> (tremolo::Hand, u64) {
        let bar = self.bounds.partition_point(|b| *b <= sound.from);
        let part = score.instrument_at(sound.staff);
        let id = part.map(|p| {
            let change = score.change_at(p, bar.saturating_sub(1));
            change.map_or(&p.profile_id, |c| &c.profile_id)
        });
        let family = id.and_then(|id| velin_instruments::profile(id));
        let kit = part.is_some_and(|p| p.kit.is_some());
        let place = sound.from as u64
            + ((sound.staff as u64) << 32)
            + ((sound.event.voice.index() as u64) << 48);
        let seed = place.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        (tremolo::Hand::of(family.map(|p| p.family), kit), seed)
    }
    /// Stärke nach jedem Viertel der Zeit zwischen zwei Stellen.
    fn course(&self, heard: &Heard, sound: &Sound<'_>, to: usize) -> [u8; 4] {
        [1, 2, 3, 4].map(|k| {
            let slot = sound.from + (to - sound.from) * k / 4;
            let slot = slot.min(to.saturating_sub(1));
            let voice = sound.event.voice.index();
            heard.at(sound.staff, voice, slot, 0).0
        })
    }
    /// Klangfarbe einer Zeile an einer Stelle.
    fn color(&self, staff: usize, slot: usize) -> Color {
        let own = self.colors.as_ref();
        own.map_or(Color::default(), |c| c.at(self.channels[staff], slot))
    }
    /// Ende des letzten Einsatzes.
    pub const fn last(&self) -> usize {
        self.last
    }
    /// Kanal und Tonhöhe aller Köpfe, deren Einsatz mit Beginn und Ende
    /// `at` erfüllt, auf Wunsch nur unter den genannten.
    pub fn edge(
        &self,
        at: impl Fn((usize, usize)) -> bool,
        among: Option<&std::collections::HashSet<ObjectId>>,
    ) -> Vec<(u16, u8)> {
        let sounds = self.sounds.iter().filter(|s| at((s.from, s.to)));
        let heads = sounds.flat_map(|s| {
            let own = pitches(s.event).flatten();
            own.map(|(head, midi)| (head, (self.channels[s.staff], midi)))
        });
        let heads = heads.filter(|h| among.is_none_or(|a| a.contains(&h.0)));
        heads.map(|h| h.1).collect()
    }
    pub fn longest(&self, staff: usize, slot: usize) -> usize {
        self.spans[staff].get(&slot).copied().unwrap_or(0)
    }

    /// Verschiebt die Grenze zwischen zwei benachbarten Einsätzen.
    pub fn swing(&mut self, first: ObjectId, second: ObjectId, swing: Swing) {
        if let Some(&i) = self.index.get(&first) {
            self.sounds[i].leads = Some(swing);
        }
        if let Some(&i) = self.index.get(&second) {
            self.sounds[i].trails = Some(swing);
        }
    }

    /// Ordnet ein an Einsätze gebundenes Zeichen zu.
    pub fn mark(&mut self, mark: &Mark, timing: &mut Timing) -> Result<()> {
        let unknown = "Noch nicht unterstütztes Zeichen";
        if let MarkAnchor::EventRange { first, last } = mark.anchor {
            let ends = (self.index.get(&first), self.index.get(&last));
            match (mark.kind, ends) {
                (MarkKind::Slur, _) => {}
                (MarkKind::Arpeggio, (Some(&a), Some(&b))) => {
                    let down = mark.parameters == MarkParameters::Text("down".into());
                    self.roll(a, b, down)?;
                    return Ok(());
                }
                (MarkKind::TwoNoteTremolo, (Some(&a), Some(&b))) => {
                    let MarkParameters::Numeric(n @ 1..=4) = mark.parameters else {
                        return Err(unknown);
                    };
                    // Nach dem Kürzen einer Note ruht das Zeichen.
                    let (one, two) = (&self.sounds[a], &self.sounds[b]);
                    if self.lane(a) == self.lane(b)
                        && one.to == two.from
                        && one.event.base_value == two.event.base_value
                        && one.event.dots == two.event.dots
                    {
                        self.pairs.insert(a, (b, n as u32, true));
                        self.pairs.insert(b, (a, n as u32, false));
                    }
                    return Ok(());
                }
                (MarkKind::Arpeggio | MarkKind::TwoNoteTremolo, _) => return Ok(()),
                _ => return Err(unknown),
            }
            if let (Some(&a), Some(&b)) = (self.index.get(&first), self.index.get(&last))
                && a < b
                && self.lane(a) == self.lane(b)
            {
                let bar = |i: usize| self.bounds.partition_point(|b| *b <= self.sounds[i].from) - 1;
                let leap = self.form.as_ref().and_then(|f| f.leap(bar(a), bar(b)));
                let gap = leap.map_or(0..0, |(from, to)| self.bounds[from]..self.bounds[to]);
                for sound in &mut self.sounds[a..b] {
                    // Dazwischen liegende Klammern klingen ohne diesen Bogen.
                    sound.signs.legato |= !gap.contains(&sound.from);
                }
            }
            return Ok(());
        }
        if let (MarkKind::HammerOn, MarkAnchor::TwoHeads { first, second }) =
            (mark.kind, mark.anchor)
        {
            if let Some(&home) = self.homes.get(&first) {
                self.sounds[home].signs.legato = true;
                self.soft.insert(second);
            }
            return Ok(());
        }
        let curve = || match &mark.parameters {
            MarkParameters::Text(text) => Bend::parse(text).ok_or(unknown),
            _ => Err(unknown),
        };
        match (mark.kind, mark.anchor) {
            (MarkKind::Bend, MarkAnchor::Head { head_id }) => {
                self.bends.insert(head_id, curve()?);
                return Ok(());
            }
            (MarkKind::Dive, MarkAnchor::Event { event_id }) => {
                if let Some(&at) = self.index.get(&event_id) {
                    self.dives.insert(at, curve()?);
                }
                return Ok(());
            }
            _ => {}
        }
        if let MarkAnchor::TwoHeads { first, second } = mark.anchor
            && mark.kind == MarkKind::Glissando
        {
            let find = |head| {
                let own = self.sounds.get(*self.homes.get(&head)?)?;
                let mut all = pitches(own.event).flatten();
                all.find(|p| p.0 == head).map(|p| i16::from(p.1))
            };
            if let (Some(a), Some(b)) = (find(first), find(second)) {
                let smooth = mark.parameters != MarkParameters::Text("glissando".into());
                let by = i8::try_from(b - a).unwrap_or(0);
                self.glides.insert(first, (by, smooth));
                self.sounds[self.homes[&first]].signs.legato = true;
            }
            return Ok(());
        }
        let MarkAnchor::Event { event_id } = mark.anchor else {
            // Fingersätze an Köpfen klingen nicht.
            return Ok(());
        };
        let Some(&at) = self.index.get(&event_id) else {
            return Ok(());
        };
        let end = self.sounds[at].to;
        let signs = &mut self.sounds[at].signs;
        match (mark.kind, &mark.parameters) {
            (MarkKind::Articulation, MarkParameters::Text(name)) => match name.as_str() {
                "staccato" => signs.dot = true,
                "tenuto" => signs.line = true,
                "staccatissimo" | "staccatissimo-drop" | "staccatissimo-stroke" => {
                    signs.shorten(25);
                }
                "marcato" => {
                    signs.shorten(65);
                    signs.accent = signs.accent.max(18);
                }
                "accent" => signs.accent = signs.accent.max(12),
                "soft-accent" => signs.accent = signs.accent.max(6),
                "stress" => signs.accent = signs.accent.max(9),
                "laissez-vibrer" => signs.ring = true,
                _ => {}
            },
            (MarkKind::Ornament, MarkParameters::Text(name)) => {
                let (name, by) = name.split_once(' ').unwrap_or((name, ""));
                signs.near = match by {
                    "" => None,
                    n => Some(n.parse().map_err(|_| unknown)?),
                };
                signs.ornament = Some(match name {
                    "trill" => Ornament::Trill,
                    "short-trill" => Ornament::Figure(&[0, 1, 0]),
                    "mordent" => Ornament::Figure(&[0, -1, 0]),
                    "turn" => Ornament::Figure(&[1, 0, -1, 0]),
                    "turn-inverted" => Ornament::Figure(&[-1, 0, 1, 0]),
                    _ => return Err(unknown),
                });
            }
            // Ein ungemessener Wirbel klingt so dicht wie vier Striche.
            (MarkKind::Tremolo, MarkParameters::Numeric(n)) if (1..=5).contains(n) => {
                signs.strokes = (*n as u32).min(4);
            }
            (MarkKind::Breath, MarkParameters::Text(text)) => {
                let (name, time) = text.split_once(' ').unwrap_or((text, ""));
                let time = match time {
                    "" => None,
                    n => Some(n.parse::<u32>().map_err(|_| unknown)?),
                };
                let seconds = match (name, time) {
                    ("breath", None) => {
                        signs.breath = true;
                        return Ok(());
                    }
                    ("caesura", None) => 0.35,
                    ("breath" | "caesura", Some(n)) if n <= 10_000 => f64::from(n) / 1000.,
                    _ => return Err(unknown),
                };
                timing.pause(end, seconds);
                if seconds > 0. {
                    self.pauses.push(end);
                }
            }
            (MarkKind::Lyric, _) => {}
            _ => return Err(unknown),
        }
        Ok(())
    }
    /// Ordnet alle Töne zwischen zwei Akkorden nach ihrer Höhe.
    fn roll(&mut self, a: usize, b: usize, down: bool) -> Result<()> {
        let (first, last) = (&self.sounds[a], &self.sounds[b]);
        if first.from != last.from {
            return Ok(());
        }
        let lines = first.staff..=last.staff;
        let alone = a == b;
        let mut keys = Vec::new();
        for (i, sound) in self.sounds.iter().enumerate() {
            let within = lines.contains(&sound.staff) && sound.from == first.from;
            if (alone && i == a) || (!alone && within) {
                for item in pitches(sound.event) {
                    let (head, midi) = item?;
                    if !self.held.contains_key(&head) {
                        keys.push((midi, head));
                    }
                }
            }
        }
        keys.sort_unstable();
        if down {
            keys.reverse();
        }
        let count = keys.len() as u64;
        self.rolls
            .extend((0..).zip(keys).map(|(k, (_, head))| (head, (k, count, 45))));
        Ok(())
    }
    fn lane(&self, i: usize) -> (usize, usize) {
        (self.sounds[i].staff, self.sounds[i].event.voice.index())
    }
    /// Unmittelbar folgender Klang derselben Stimme.
    fn following(&self, i: usize) -> Option<&Sound<'a>> {
        let next = self.sounds.get(i + 1)?;
        (self.lane(i) == self.lane(i + 1) && next.from == self.sounds[i].to).then_some(next)
    }

    /// Kurzes Hörbeispiel eines Einsatzes.
    pub fn sample(&self, staff: usize, slot: usize, heard: &Heard) -> Vec<Note> {
        let here = |s: &&Sound| s.staff == staff && s.from == slot;
        let sounds = self.sounds.iter().filter(here);
        sounds
            .flat_map(|sound| {
                let voice = sound.event.voice.index();
                let (velocity, settle) = heard.at(staff, voice, slot, sound.signs.accent);
                let i = self.index.get(&sound.event.id());
                let dive = i.and_then(|i| self.dives.get(i));
                pitches(sound.event)
                    .flatten()
                    .map(move |(head, midi)| Note {
                        start: self.rolls.get(&head).map_or(0, |&(k, _, step)| {
                            // Auch zur Probe streicht die Hand über die Saiten.
                            k * u64::from(RATE) * step / 1000
                        }),
                        end: SAMPLE,
                        midi: (midi + self.lifts.get(&head).copied().unwrap_or(0)).min(127),
                        velocity,
                        settle,
                        channel: self.channels[staff],
                        rings: false,
                        glide: 0,
                        bend: self.bends.get(&head).or(dive).copied(),
                        color: self.color(staff, slot),
                        bow: Bow::default(),
                        pick: self.picks.get(&head).copied().unwrap_or_default(),
                    })
            })
            .collect()
    }

    /// Ordnet gemeinsame Unterbrechungen, sobald alle Zeichen gelesen sind.
    pub fn settle(&mut self) {
        self.pauses.sort_unstable();
        self.pauses.dedup();
    }
    /// Alle Noten eines Abschnitts, Frames zählen ab dessen Beginn.
    /// Mit `solo` klingen nur die Zeilen, deren Bit gesetzt ist.
    pub fn play(
        &self,
        score: &Score,
        clock: &Clock,
        heard: &Heard,
        cut: Cut,
        solo: u128,
    ) -> Result<Vec<Note>> {
        let keys = Keys::new(score);
        let origin = clock.start(cut.from);
        let mut notes = Vec::new();
        for (i, sound) in self.sounds.iter().enumerate() {
            if sound.from >= cut.to || (cut.fresh && sound.from < cut.from) {
                continue;
            }
            if solo != 0 && solo & crate::Options::bit(sound.staff) == 0 {
                continue;
            }
            let voice = sound.event.voice.index();
            let level = heard.at(sound.staff, voice, sound.from, sound.signs.accent);
            let top = pitches(sound.event).flatten().map(|p| p.1).max();
            let color = self.color(sound.staff, sound.from);
            let mut emit = |note: Note| {
                let end = if cut.closed {
                    note.end.min(clock.stop(cut.to))
                } else {
                    note.end
                };
                if end > origin.max(note.start) {
                    notes.push(Note {
                        start: note.start.saturating_sub(origin),
                        end: end - origin,
                        color,
                        ..note
                    });
                }
            };
            let begin = sound.begin(clock);
            let (take, early) = self.lead(clock, i, sound.from <= cut.from);
            let small = |from: u64, to: u64, group: &GraceGroup, emit: &mut dyn FnMut(Note)| {
                grace(from, to, group, &mut |start, end, midi| {
                    emit(Note {
                        start,
                        end,
                        midi,
                        velocity: level.0,
                        settle: level.0,
                        channel: self.channels[sound.staff],
                        rings: false,
                        glide: 0,
                        bend: None,
                        color,
                        bow: Bow::default(),
                        pick: Pick::default(),
                    });
                })
            };
            if let Some(group) = sound.group(GracePlacement::Before) {
                let from = if early { begin - take } else { begin };
                small(from, from + take, group, &mut emit)?;
            }
            if let Some(group) = sound.group(GracePlacement::After) {
                let end = sound.finish(clock);
                small(end - sound.late(clock), end, group, &mut emit)?;
            }
            let begin = if early { begin } else { begin + take };
            if let Some(&(partner, count, leads)) = self.pairs.get(&i) {
                // Der erste Einsatz spielt beide im Wechsel.
                if leads {
                    let whole = Note {
                        start: begin,
                        end: self.release(clock, partner, 0).max(begin + 1),
                        midi: 0,
                        velocity: level.0,
                        settle: level.0,
                        channel: self.channels[sound.staff],
                        rings: false,
                        glide: 0,
                        bend: None,
                        color,
                        bow: Bow::default(),
                        pick: Pick::default(),
                    };
                    let base = sound.event.base_value.exponent().saturating_add(1).min(-2);
                    let unit = TickGrid::WHOLE as f64 / 2f64.powi(i32::from(-base) + count as i32);
                    let ticks = self.sounds[partner].to - sound.from;
                    let mut beats = Vec::new();
                    if tremolo::free(base, count) {
                        let (hand, seed) = self.hand(score, sound);
                        let course = self.course(heard, sound, self.sounds[partner].to);
                        beats = tremolo::swap(&whole, hand, course, seed);
                    } else {
                        let count = 2 * ((ticks as f64 / unit / 2.).round() as u64).max(1);
                        split(&mut beats, &whole, count, |_| 0);
                    }
                    let sides = [sound.event, self.sounds[partner].event];
                    for (k, beat) in beats.iter().enumerate() {
                        for item in pitches(sides[k % 2]) {
                            emit(Note {
                                midi: item?.1,
                                ..beat.clone()
                            });
                        }
                    }
                }
                continue;
            }
            for item in pitches(sound.event) {
                let (head, midi) = item?;
                // Nach einem Sprung fehlt der haltende Ton, dann erklingt
                // der gebundene Kopf neu.
                let source = self.held.get(&head).and_then(|h| self.homes.get(h));
                if source.is_some_and(|&s| !cut.fresh || self.sounds[s].from >= cut.from) {
                    continue;
                }
                // Gebundene Köpfe erklingen als ein Anschlag, der letzte
                // Wert bestimmt die Freigabe.
                let (mut end, mut link) = (i, head);
                while let Some((&next, &home)) = self
                    .ties
                    .get(&link)
                    .and_then(|next| Some((next, self.homes.get(next)?)))
                {
                    if home <= end || self.sounds[home].from >= cut.to {
                        break;
                    }
                    (end, link) = (home, next);
                }
                let tail = &self.sounds[end];
                if tail.to <= cut.from {
                    continue;
                }
                let free = tremolo::free(sound.event.base_value.exponent(), sound.signs.strokes);
                // Im freien Tremolo endet der ganze Griff gemeinsam.
                let mut release = self.release(clock, end, if free { 0 } else { midi });
                if tail.signs.ring {
                    release = self.ringing(clock, tail, midi, release);
                }
                // Gebrochene Akkorde setzen in kleinen Schritten ein.
                let begin = match self.rolls.get(&head).filter(|_| !free) {
                    Some(&(k, count, step)) => {
                        let room = release.saturating_sub(begin) / (2 * count.max(1));
                        begin + k * room.min(u64::from(RATE) * step / 1000)
                    }
                    None => begin,
                };
                let lift = self.lifts.get(&head).copied().unwrap_or(0);
                let quiet = |v: u8| match self.soft.contains(&head) {
                    true => (v / 5 * 4).max(1),
                    false => v,
                };
                let note = Note {
                    start: begin,
                    end: release.max(begin + 1),
                    midi: midi.saturating_add(lift).min(127),
                    velocity: quiet(level.0),
                    settle: quiet(level.1),
                    channel: self.channels[sound.staff],
                    rings: false,
                    glide: 0,
                    bend: None,
                    color,
                    bow: Bow::default(),
                    pick: self.picks.get(&head).copied().unwrap_or_default(),
                };
                let mut own = Vec::new();
                let signs = sound.signs;
                let course = self.course(heard, sound, tail.to).map(quiet);
                if free {
                    let (hand, seed) = self.hand(score, sound);
                    let keys: Vec<_> = pitches(sound.event).flatten().map(|p| p.1).collect();
                    let keys: Vec<_> = keys
                        .iter()
                        .map(|k| k.saturating_add(lift).min(127))
                        .collect();
                    tremolo::shake(&mut own, &note, &keys, hand, course, seed);
                } else if signs.strokes > 0 {
                    repeat(&mut own, &note, strokes(sound, tail, signs.strokes));
                } else if let Some(ornament) = signs.ornament.filter(|_| Some(midi) == top) {
                    let near = |by: i8| match signs.near.filter(|_| by != 0) {
                        Some(n) if by > 0 => midi.saturating_add(n).min(127),
                        Some(n) => midi.saturating_sub(n),
                        None => keys.neighbour(score, sound, head, midi, by),
                    };
                    decorate(&mut own, &note, ornament, near);
                } else {
                    self.sustain(&mut own, &note, clock, sound.from, tail.to, heard, sound);
                }
                if let (Some(&(by, smooth)), Some(note)) = (self.glides.get(&link), own.last_mut())
                {
                    note.glide = by;
                    if !smooth {
                        let steps = note.steps();
                        own.pop();
                        own.extend(steps);
                    }
                }
                let bend = self.bends.get(&head).or_else(|| self.dives.get(&i));
                if let Some(first) = own.first_mut() {
                    first.bend = bend.copied();
                }
                let bow = Bow {
                    from: i > 0 && self.joins(i - 1, i, midi),
                    to: self.joins(end, end + 1, midi),
                    short: signs.gate().is_some_and(|g| g <= 50),
                    accent: signs.accent >= 12,
                    course,
                    roll: Roll::None,
                };
                let count = own.len();
                for (k, note) in own.iter_mut().enumerate() {
                    note.bow = Bow {
                        from: bow.from && k == 0,
                        to: bow.to && k + 1 == count,
                        ..bow
                    };
                }
                // Ein ungemessenes Tremolo ist für Streicher ein Klang.
                if free && let Some(stop) = own.last().map(|n| n.end) {
                    let stop = if cut.closed {
                        stop.min(clock.stop(cut.to))
                    } else {
                        stop
                    };
                    let mut fresh = true;
                    for note in own.iter_mut().filter(|n| n.end > origin.max(n.start)) {
                        note.bow.roll = match std::mem::take(&mut fresh) {
                            true => Roll::First(stop.saturating_sub(note.start.max(origin)).max(1)),
                            false => Roll::Rest,
                        };
                    }
                }
                own.into_iter().for_each(&mut emit);
            }
        }
        Ok(notes)
    }
    /// Ob ein Bogen einen Ton ohne neuen Strich mit dem Einsatz `next`
    /// verbindet. Dieselbe Höhe setzt neu an.
    fn joins(&self, i: usize, next: usize, midi: u8) -> bool {
        let (Some(own), Some(then)) = (self.sounds.get(i), self.sounds.get(next)) else {
            return false;
        };
        let signs = own.signs;
        let bowed = signs.legato && !signs.breath && signs.gate().is_none();
        // Ein Vorschlag steht dazwischen.
        let near = self.lane(i) == self.lane(next) && own.to == then.from;
        let plain = then.group(GracePlacement::Before).is_none();
        let holds = |sound: &Sound<'_>| pitches(sound.event).flatten().any(|p| p.1 == midi);
        bowed && near && plain && !(holds(own) && holds(then))
    }
    /// Dauer eines Vorschlags und ob er vor dem Schlag erklingt. Ohne
    /// Vorgänger geht auch ein kurzer von der Hauptnote ab.
    fn lead(&self, clock: &Clock, i: usize, alone: bool) -> (u64, bool) {
        let sound = &self.sounds[i];
        let Some(group) = sound.group(GracePlacement::Before) else {
            return (0, false);
        };
        let full = sound.finish(clock) - sound.begin(clock);
        if !group.slashed {
            // Eine punktierte Note gibt die Zeit ohne ihre Punkte ab.
            let part = match sound.event.dots.count() {
                0 => full / 2,
                dots => (full << dots) / ((2 << dots) - 1),
            };
            return (part, false);
        }
        let prior = i
            .checked_sub(1)
            .filter(|&p| !alone && self.lane(p) == self.lane(i));
        let prior = prior
            .map(|p| &self.sounds[p])
            .filter(|p| p.to == sound.from);
        match prior {
            Some(p) => (
                (p.finish(clock) - p.begin(clock)).div_euclid(4).min(CRUSH),
                true,
            ),
            None => ((full / 4).min(CRUSH), false),
        }
    }
    /// Klingendes Ende eines Tons im Einsatz `i`.
    fn release(&self, clock: &Clock, i: usize, midi: u8) -> u64 {
        let sound = &self.sounds[i];
        let (begin, stop) = (sound.begin(clock), sound.finish(clock));
        // Ein langer Vorschlag und ein Nachschlag verkürzen die Hauptnote.
        let (take, early) = self.lead(clock, i, false);
        let from = if early { begin } else { begin + take };
        let stop = stop - sound.late(clock);
        let full = stop - from;
        let signs = sound.signs;
        let end = match signs.gate() {
            Some(percent) => from + share(full, percent),
            None if signs.legato && clock.start(sound.to) == clock.stop(sound.to) => {
                match self.following(i) {
                    Some(next) => {
                        let length = next.finish(clock) - next.begin(clock);
                        let again = pitches(next.event).flatten().any(|p| p.1 == midi);
                        let over = share(length, 5).min(u64::from(RATE) / 50);
                        stop + if again { 0 } else { over }
                    }
                    None => from + share(full, 92),
                }
            }
            None => from + share(full, 92),
        };
        let cut = if signs.breath {
            (u64::from(RATE) * 80 / 1000).min(share(end - from, 25))
        } else {
            0
        };
        // Ein kurzer Vorschlag der nächsten Note beginnt vor deren Schlag.
        let next = self.following(i).map(|_| self.lead(clock, i + 1, false));
        let next = next
            .filter(|n| n.1)
            .map_or(u64::MAX, |n| stop - n.0.min(stop));
        (end - cut).min(next).max(from + 1)
    }
    /// Ende eines Tons, der ausklingt: zwei Sekunden länger, höchstens bis
    /// dieselbe Höhe in der Zeile wieder angeschlagen wird.
    fn ringing(&self, clock: &Clock, sound: &Sound<'_>, midi: u8, release: u64) -> u64 {
        let later = self.sounds.iter().filter(|s| {
            s.staff == sound.staff
                && s.from >= sound.to
                && pitches(s.event).flatten().any(|p| p.1 == midi)
        });
        let next = later.map(|s| s.begin(clock)).min().unwrap_or(u64::MAX);
        (release + 2 * u64::from(RATE)).min(next).max(release)
    }
    /// Gewöhnlicher Ton. Eine gemeinsame Unterbrechung lässt ihn los, danach
    /// setzt er mit dem dort gültigen Pegel wieder ein.
    #[allow(clippy::too_many_arguments)]
    fn sustain(
        &self,
        notes: &mut Vec<Note>,
        note: &Note,
        clock: &Clock,
        from: usize,
        to: usize,
        heard: &Heard,
        sound: &Sound<'_>,
    ) {
        let mut open = note.clone();
        for &pause in self.pauses.iter().filter(|p| (from + 1..to).contains(p)) {
            open.end = clock.stop(pause);
            let voice = sound.event.voice.index();
            let level = heard.at(sound.staff, voice, pause, 0);
            notes.push(open);
            open = Note {
                start: clock.start(pause),
                velocity: level.0,
                settle: level.1,
                ..note.clone()
            };
        }
        if open.end > open.start {
            notes.push(open);
        }
    }
}

fn share(frames: u64, percent: u64) -> u64 {
    // Rundung zur nächsten Zahl, Gleichstand zur geraden.
    (frames as f64 * percent as f64 / 100.).round_ties_even() as u64
}
fn pitches(event: &Event) -> impl Iterator<Item = Result<(ObjectId, u8)>> {
    let heads = match &event.kind {
        EventKind::Chord { heads } => &heads[..],
        EventKind::Rest(_) => &[],
    };
    heads.iter().map(|head| Ok((head.id(), key(head)?)))
}
fn key(head: &NoteHead) -> Result<u8> {
    let pitch = head.sounding.semitones();
    match u8::try_from(pitch.numerator()) {
        Ok(midi) if pitch.denominator() == 1 && midi < 128 => Ok(midi),
        _ => Err("Ungültiger Klavierton"),
    }
}
/// Verteilt eine Gruppe nach ihren geschriebenen Werten auf eine Zeitspanne.
fn grace(from: u64, to: u64, group: &GraceGroup, emit: &mut dyn FnMut(u64, u64, u8)) -> Result<()> {
    let weight = |note: &velin_model::GraceNote| {
        let own = 2f64.powi(note.base_value.exponent().into());
        own * (2. - 0.5f64.powi(note.dots.count().into()))
    };
    let whole: f64 = group.notes.iter().map(weight).sum();
    let mut done = 0.;
    let at = |part: f64| from + ((to - from) as f64 * part / whole).round_ties_even() as u64;
    for note in &group.notes {
        let start = at(done);
        done += weight(note);
        for head in &note.heads {
            emit(start, at(done).max(start + 1), key(head)?);
        }
    }
    Ok(())
}
/// Anzahl der Anschläge eines gemessenen Tremolos.
fn strokes(sound: &Sound<'_>, tail: &Sound<'_>, strokes: u32) -> u64 {
    let base = u32::from(sound.event.base_value.exponent().min(-2).unsigned_abs());
    let unit = TickGrid::WHOLE as f64 / 2f64.powi((base + strokes) as i32);
    let count = (tail.to - sound.from) as f64 / unit;
    (count.round() as u64).max(2)
}
/// Gleichmäßige Anschläge derselben Höhe.
fn repeat(notes: &mut Vec<Note>, note: &Note, count: u64) {
    split(notes, note, count, |_| note.midi);
}
fn split(notes: &mut Vec<Note>, note: &Note, count: u64, pitch: impl Fn(u64) -> u8) {
    let length = note.end - note.start;
    let count = count.min(length.max(1));
    let at = |k: u64| note.start + length * k / count;
    for k in 0..count {
        notes.push(Note {
            start: at(k),
            end: at(k + 1).max(at(k) + 1),
            midi: pitch(k),
            ..note.clone()
        });
    }
}
fn decorate(notes: &mut Vec<Note>, note: &Note, ornament: Ornament, near: impl Fn(i8) -> u8) {
    let length = note.end - note.start;
    match ornament {
        Ornament::Trill => {
            let hits = length as f64 / f64::from(RATE) * RAPID;
            // Eine gerade Anzahl endet auf der Nebennote.
            let count = 2 * (hits / 2.).round().max(1.) as u64;
            let upper = near(1);
            split(notes, note, count, |k| {
                if k.is_multiple_of(2) {
                    note.midi
                } else {
                    upper
                }
            });
        }
        Ornament::Figure(steps) => {
            // Die Figur belegt die erste Hälfte, ihr letzter Ton klingt aus.
            let count = steps.len() as u64;
            let at = |k: u64| note.start + length * k / (2 * count);
            for (k, &step) in (0..).zip(steps) {
                notes.push(Note {
                    start: at(k),
                    end: if k + 1 == count { note.end } else { at(k + 1) }.max(at(k) + 1),
                    midi: near(step),
                    ..note.clone()
                });
            }
        }
    }
}

/// Leitereigene Nachbarn in der klingenden Tonart.
struct Keys {
    bars: BTreeMap<ObjectId, [i8; 7]>,
}
impl Keys {
    fn new(score: &Score) -> Self {
        let line = score.staves().next();
        let alterations = |bar| {
            let key = key_at(score, line?, bar, Rational64::ZERO)?;
            key_alterations(key)
        };
        let bars = score.measures.iter().enumerate();
        Self {
            bars: bars
                .map(|(i, m)| (m.id(), alterations(i).unwrap_or_default().values()))
                .collect(),
        }
    }
    fn neighbour(&self, score: &Score, sound: &Sound<'_>, head: ObjectId, midi: u8, by: i8) -> u8 {
        let EventKind::Chord { heads } = &sound.event.kind else {
            return midi;
        };
        let (Some(head), Some(_)) = (
            heads.iter().find(|h| h.id() == head),
            score.staff_at(sound.staff),
        ) else {
            return midi;
        };
        if by == 0 {
            return midi;
        }
        // Stufe in der klingenden Partitur, danach ihr Vorzeichen.
        let written = i64::from(head.written.octave()) * 7 + head.written.step() as i64;
        let bar = score.measure_index(sound.event.measure_id).unwrap_or(0);
        let sounds = score.transposition_at(sound.staff, bar);
        let own = written + i64::from(sounds.diatonic_steps());
        let key = self.bars.get(&sound.event.measure_id);
        let height = |step: i64| {
            let letter = step.rem_euclid(7) as usize;
            let sign = key.map_or(0, |k| i64::from(k[letter]));
            12 * (step.div_euclid(7) + 1) + NATURAL[letter] + sign
        };
        let near = height(own + i64::from(by));
        // Oktavierende Schlüssel verschieben nur um ganze Oktaven.
        let shift = (i64::from(midi) - near + 6).div_euclid(12) * 12;
        u8::try_from(near + shift).unwrap_or(midi).min(127)
    }
}
/// Ob ein kurzer Schlag zwischen den Schlägen liegt, dort geht die Hand zurück.
fn between(event: &Event) -> Result<bool> {
    let base = event.base_value.exponent();
    let unit = TickGrid::WHOLE / if base < -3 { 16 } else { 8 };
    Ok(base < -2 && !(TickGrid::ticks(event.offset)? / unit).is_multiple_of(2))
}
