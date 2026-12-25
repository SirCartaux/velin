//! MIDI-Dateien nach X02. Der Import rastert die Töne und geht dann denselben
//! Weg wie MusicXML. Der Export folgt der hörbaren Wiedergabe.
use super::musicxml::Out;
use super::*;
use std::collections::BTreeMap;
use velin_midi::{File, Message, Song, Track};
use velin_playback::{RATE, Timeline};

/// Schritte je Viertel, je Sechzehntel und je Schritt einer Triole.
const QUARTER: usize = 960;
/// Ein Achtel.
const HALF: f64 = QUARTER as f64 / 2.;
const STEP: usize = QUARTER / 4;
const THIRD: usize = QUARTER / 6;

#[derive(Clone)]
struct Tone {
    start: f64,
    end: f64,
    pitch: u8,
}
/// Töne eines Kanals in einer Spur.
struct Take {
    name: String,
    program: u8,
    tones: Vec<Tone>,
}
impl Take {
    /// Gespielte Töne enden etwas vor ihrem notierten Schluss. Reicht ein
    /// Zehntel mehr bis zum nächsten Einsatz oder Achtel, gilt dieser Punkt.
    fn close(&mut self) {
        let mut starts: Vec<f64> = self.tones.iter().map(|t| t.start).collect();
        starts.sort_by(f64::total_cmp);
        for tone in &mut self.tones {
            let next = starts.partition_point(|s| *s < tone.end);
            let eighth = (tone.end / HALF).ceil() * HALF;
            let next = starts.get(next).map_or(eighth, |s| s.min(eighth));
            if next <= tone.start + (tone.end - tone.start) / 0.9 {
                tone.end = next;
            }
        }
    }
}
/// Akkord mit gerasterten Grenzen.
struct Chord {
    start: usize,
    end: usize,
    pitches: Vec<u8>,
    word: Option<Word>,
}
/// Silbe am Beginn eines Akkords.
struct Word {
    text: String,
    hyphen: bool,
    extend: bool,
}
struct Bar {
    start: usize,
    length: usize,
    meter: (u8, u8),
    key: (i8, bool),
}

/// Baut aus einer MIDI-Datei eine neue Partitur und den Bericht.
pub(super) fn import(file: &File, name: &str) -> Result<(Editor, Vec<String>)> {
    let scale = QUARTER as f64 / f64::from(file.division);
    let at = |time: u64| time as f64 * scale;
    let mut report: BTreeMap<&str, usize> = BTreeMap::new();
    let mut takes: BTreeMap<(usize, u8), Take> = BTreeMap::new();
    let (mut meters, mut keys) = (BTreeMap::new(), BTreeMap::new());
    let mut tempi: BTreeMap<usize, i64> = BTreeMap::new();
    let mut title = name.to_owned();
    for (t, track) in file.tracks.iter().enumerate() {
        let mut open: Vec<(u8, u8, f64)> = Vec::new();
        let mut programs = [0; 16];
        let named = track.iter().find_map(|e| match &e.1 {
            Message::Name(name) => Some(name.trim().to_owned()),
            _ => None,
        });
        let silent = !track.iter().any(|e| matches!(e.1, Message::Note(..)));
        if let (true, 0, Some(own)) = (silent, t, named.clone().filter(|n| !n.is_empty())) {
            title = own;
        }
        let last = track.last().map_or(0, |e| e.0);
        // Ein Ton ohne Ende klingt bis zum Schluss der Spur.
        let rest: Vec<_> = (0..16)
            .flat_map(|c| (0..128).map(move |p| (last, Message::Note(c, p, 0))))
            .collect();
        for (time, message) in track.iter().chain(&rest) {
            match *message {
                Message::Note(channel, pitch, velocity) => {
                    let known = open.iter().position(|o| (o.0, o.1) == (channel, pitch));
                    if let Some(known) = known {
                        let start = open.remove(known).2;
                        let take = takes.entry((t, channel)).or_insert_with(|| Take {
                            name: named.clone().unwrap_or_default(),
                            program: if channel == 9 {
                                velin_instruments::DRUM_PROGRAM
                            } else {
                                programs[usize::from(channel)]
                            },
                            tones: Vec::new(),
                        });
                        take.tones.push(Tone {
                            start,
                            end: at(*time),
                            pitch,
                        });
                    }
                    if velocity > 0 {
                        open.push((channel, pitch, at(*time)));
                    }
                }
                Message::Program(channel, program) => programs[usize::from(channel)] = program,
                Message::Control(_, 64, value) if value >= 64 => {
                    *report.entry("Haltepedal").or_default() += 1;
                }
                Message::Tempo(tempo) if tempo > 0 => {
                    let bpm = (60e6 / f64::from(tempo)).round() as i64;
                    tempi.insert(at(*time).round() as usize, bpm.clamp(1, 1000));
                }
                Message::Meter(count, unit) => {
                    meters.insert(at(*time).round() as usize, (count, unit));
                }
                Message::Key(fifths, minor) if fifths.abs() <= 7 => {
                    keys.insert(at(*time).round() as usize, (fifths, minor));
                }
                _ => {}
            }
        }
    }
    takes.values_mut().for_each(Take::close);
    let end = takes.values().flat_map(|t| &t.tones);
    let end = end.map(|t| t.end).fold(0., f64::max);
    if takes.is_empty() {
        return Err("Die MIDI-Datei enthält keine Töne mit Tonhöhe.".into());
    }
    let song = Song::of(file);
    if let Some(own) = &song.title {
        title.clone_from(own);
    }
    let bars = bars(&meters, &keys, (end - 0.5).ceil().max(1.) as usize)?;
    let mut out = Out::new();
    out.within("score-partwise version=\"4.0\"", |out| {
        out.within("work", |out| {
            out.leaf("work-title", title);
            Ok(())
        })?;
        if let Some(author) = &song.author {
            out.within("identification", |out| {
                out.leaf("creator type=\"composer\"", author);
                Ok(())
            })?;
        }
        let mut parts: Vec<Part> = Vec::new();
        out.within("part-list", |out| {
            for (i, take) in takes.values().enumerate() {
                let part = Part::new(take, &bars, &mut report);
                out.within(&format!("score-part id=\"P{i}\""), |out| {
                    out.leaf("part-name", part.label(take));
                    if part.drums() {
                        return part.kit(out);
                    }
                    out.within(&format!("score-instrument id=\"I{i}\""), |out| {
                        out.leaf("instrument-name", part.profile.name);
                        Ok(())
                    })
                })?;
                parts.push(part);
            }
            Ok(())
        })?;
        let tracks: Vec<_> = takes.keys().map(|k| k.0).collect();
        sing(&mut parts, &tracks, &song, scale, &mut report);
        for (i, part) in parts.iter().enumerate() {
            let tempi = if i == 0 {
                tempi.clone()
            } else {
                BTreeMap::new()
            };
            out.within(&format!("part id=\"P{i}\""), |out| {
                part.write(out, &bars, &tempi)
            })?;
        }
        Ok(())
    })?;
    let root = velin_format::xml::parse(&out.text())?;
    let (editor, mut lines) = musicxml::import(&root)?;
    lines.extend(report.iter().map(|(what, n)| format!("{what}: {n}")));
    Ok((editor, lines))
}
/// Gibt den Gesangstext der Stimme, deren Einsätze am besten zu ihm passen.
fn sing(
    parts: &mut [Part],
    tracks: &[usize],
    song: &Song,
    scale: f64,
    report: &mut BTreeMap<&str, usize>,
) {
    let times: Vec<_> = song.words.iter().map(|w| w.time as f64 * scale).collect();
    // Der nächste Einsatz, höchstens eine Sechzehntel entfernt.
    let near = |line: &[Chord], time: f64| {
        let after = line.partition_point(|c| (c.start as f64) < time);
        let own = after.saturating_sub(1)..(after + 1).min(line.len());
        let away = |i: &usize| (line[*i].start as f64 - time).abs();
        own.min_by(|a, b| away(a).total_cmp(&away(b)))
            .filter(|i| away(i) <= STEP as f64)
    };
    // Steht der Text in der Spur eines Instruments, gehört er dorthin.
    let home = tracks.contains(&song.track);
    let mut best: Option<(f64, [usize; 3])> = None;
    for (p, part) in parts.iter().enumerate() {
        if part.drums() || home && tracks[p] != song.track {
            continue;
        }
        for (s, voices) in part.voices.iter().enumerate() {
            for (v, line) in voices.iter().enumerate() {
                let mut hits: Vec<_> = times.iter().filter_map(|t| near(line, *t)).collect();
                hits.dedup();
                let fit = 2. * hits.len() as f64 / (times.len() + line.len()).max(1) as f64;
                if fit > best.map_or(0., |b| b.0) {
                    best = Some((fit, [p, s, v]));
                }
            }
        }
    }
    let mut lost = song.words.len();
    if let Some((_, [p, s, v])) = best {
        let line = &mut parts[p].voices[s][v];
        for (word, time) in song.words.iter().zip(&times) {
            let Some(at) = near(line, *time) else {
                continue;
            };
            lost -= 1;
            match &mut line[at].word {
                // Zwei Silben auf einem Ton stehen zusammen darunter.
                Some(own) => {
                    if !own.hyphen {
                        own.text.push('\u{a0}');
                    }
                    own.text.push_str(&word.text);
                    own.hyphen = word.hyphen;
                }
                own => {
                    *own = Some(Word {
                        text: word.text.clone(),
                        hyphen: word.hyphen,
                        extend: false,
                    });
                }
            }
        }
        // Folgen ohne Lücke Töne ohne Silbe, wird die letzte gehalten.
        for i in 1..line.len() {
            let held = line[i].word.is_none() && line[i].start == line[i - 1].end;
            if let Some(word) = line[i - 1].word.as_mut().filter(|w| held && !w.hyphen) {
                word.extend = true;
            }
        }
    }
    if lost > 0 {
        *report.entry("Silben ohne passenden Ton").or_default() += lost;
    }
}
fn bars(
    meters: &BTreeMap<usize, (u8, u8)>,
    keys: &BTreeMap<usize, (i8, bool)>,
    end: usize,
) -> Result<Vec<Bar>> {
    let mut bars: Vec<Bar> = Vec::new();
    let mut start = 0;
    while start < end {
        if bars.len() == MAX_BARS {
            return Err(format!("Die Datei hat mehr als {MAX_BARS} Takte.").into());
        }
        // Kleine Rundungen dürfen eine Angabe nicht in den nächsten Takt legen.
        let own = |time: usize| time <= start + 1;
        let meter = meters.iter().rev().find(|m| own(*m.0));
        let key = keys.iter().rev().find(|k| own(*k.0));
        let meter = meter.map_or((4, 4), |m| *m.1);
        let length = 4 * QUARTER * usize::from(meter.0) / usize::from(meter.1);
        bars.push(Bar {
            start,
            length,
            meter,
            key: key.map_or((0, false), |k| *k.1),
        });
        start += length.max(1);
    }
    Ok(bars)
}
/// Abstand zum nächsten Rasterpunkt, bei Gleichstand zum früheren.
fn round(time: f64, step: usize) -> usize {
    let step = step as f64;
    ((time / step - 0.5).ceil() * step).max(0.) as usize
}
/// Grundschlag zu einer Taste, auch über einen verwandten Klang.
fn beat_of(key: u8) -> Option<&'static velin_instruments::Beat> {
    let find = |key: u8| {
        let all = velin_instruments::beats("drumset").iter();
        let mut all = all.chain(velin_instruments::beats("percussion"));
        all.find(|b| b.key == key)
    };
    find(key).or_else(|| find(velin_instruments::kin(key)))
}
struct Part {
    profile: &'static velin_instruments::Profile,
    /// Stimmen je Zeile.
    voices: Vec<Vec<Vec<Chord>>>,
    /// Beginn aller Viertel mit Triolen.
    thirds: Vec<usize>,
}
impl Part {
    fn new(take: &Take, bars: &[Bar], report: &mut BTreeMap<&'static str, usize>) -> Self {
        let edges = take.tones.iter().flat_map(|t| [t.start, t.end]);
        let mut beats: BTreeMap<usize, [f64; 2]> = BTreeMap::new();
        for time in edges {
            let Some(bar) = bars.iter().rfind(|b| b.start as f64 <= time) else {
                continue;
            };
            if bar.meter.1 > 4 {
                continue;
            }
            let beat = (time as usize - bar.start) / QUARTER * QUARTER + bar.start;
            let costs = beats.entry(beat).or_insert([0., 0.1]);
            for (cost, step) in costs.iter_mut().zip([STEP, THIRD]) {
                let error = (time - round(time, step) as f64) / STEP as f64;
                *cost += error * error;
            }
        }
        let better = beats.iter().filter(|(_, c)| c[1] < c[0]);
        let thirds: Vec<_> = better.map(|b| *b.0).collect();
        let snap = |time: f64| {
            let near = thirds.partition_point(|t| *t as f64 <= time);
            let third = near > 0 && time < (thirds[near - 1] + QUARTER) as f64;
            let step = if third { THIRD } else { STEP };
            (round(time, step), step)
        };
        let wide = take.tones.iter().any(|t| t.pitch < 57);
        let wide = wide && take.tones.iter().any(|t| t.pitch > 64);
        let profile = velin_instruments::general_midi(take.program, wide);
        if take.program == velin_instruments::DRUM_PROGRAM {
            return Self {
                profile,
                voices: vec![Self::beats(take, bars, snap)],
                thirds,
            };
        }
        let mut lines: Vec<BTreeMap<(usize, usize), Vec<u8>>> =
            vec![BTreeMap::new(); profile.staves.len()];
        for tone in &take.tones {
            let (start, _) = snap(tone.start);
            let (end, step) = snap(tone.end);
            let line = usize::from(lines.len() > 1 && tone.pitch < 60);
            let end = end.max(start + step);
            lines[line]
                .entry((start, end))
                .or_default()
                .push(tone.pitch);
        }
        let voices = lines.into_iter().map(|line| {
            let mut voices: Vec<Vec<Chord>> = Vec::new();
            for ((start, end), mut pitches) in line {
                pitches.sort_unstable();
                pitches.dedup();
                let free = |v: &(usize, &Vec<Chord>)| v.1.last().is_none_or(|c| c.end <= start);
                let near = |v: &(usize, &Vec<Chord>)| {
                    let last = v.1.last().and_then(|c| c.pitches.last());
                    (
                        last.map_or(0, |l| l.abs_diff(pitches[pitches.len() - 1])),
                        v.0,
                    )
                };
                let voice = voices.iter().enumerate().filter(free).min_by_key(near);
                let voice = match voice.map(|v| v.0) {
                    Some(voice) => voice,
                    None if voices.len() < Lane::VOICES => {
                        voices.push(Vec::new());
                        voices.len() - 1
                    }
                    None => {
                        *report.entry("Töne ab der fünften Stimme").or_default() += pitches.len();
                        continue;
                    }
                };
                voices[voice].push(Chord {
                    start,
                    end,
                    pitches,
                    word: None,
                });
            }
            voices
        });
        let voices = voices.collect();
        Self {
            profile,
            voices,
            thirds,
        }
    }
    fn drums(&self) -> bool {
        !velin_instruments::beats(self.profile.id).is_empty()
    }
    /// Namen und Klänge aller vorkommenden Schläge.
    fn kit(&self, out: &mut Out) -> Result<()> {
        let all = self.voices.iter().flatten().flatten();
        let keys: std::collections::BTreeSet<u8> =
            all.flat_map(|c| c.pitches.iter().copied()).collect();
        for key in &keys {
            out.within(&format!("score-instrument id=\"S{key}\""), |out| {
                out.leaf("instrument-name", velin_instruments::drum_name(*key));
                Ok(())
            })?;
        }
        for key in &keys {
            out.within(&format!("midi-instrument id=\"S{key}\""), |out| {
                out.leaf("midi-channel", 10);
                out.leaf("midi-unpitched", u32::from(*key) + 1);
                Ok(())
            })?;
        }
        Ok(())
    }
    /// Schläge dauern bis zum nächsten ihrer Stimme, höchstens bis zum Ende
    /// ihres Viertels.
    fn beats(take: &Take, bars: &[Bar], snap: impl Fn(f64) -> (usize, usize)) -> Vec<Vec<Chord>> {
        let mut lines: [BTreeMap<usize, Vec<u8>>; 2] = Default::default();
        for tone in &take.tones {
            let voice = beat_of(tone.pitch).map_or(1, |b| b.voice);
            let line = &mut lines[usize::from(voice == 2)];
            line.entry(snap(tone.start).0).or_default().push(tone.pitch);
        }
        let voices = lines.into_iter().map(|line| {
            let starts: Vec<_> = line.keys().copied().collect();
            let chords = line
                .into_iter()
                .enumerate()
                .map(|(i, (start, mut pitches))| {
                    pitches.sort_unstable();
                    pitches.dedup();
                    let bar = bars.iter().rfind(|b| b.start <= start);
                    let bar = bar.map_or(0, |b| b.start);
                    let beat = bar + ((start - bar) / QUARTER + 1) * QUARTER;
                    let end = starts.get(i + 1).map_or(beat, |next| beat.min(*next));
                    Chord {
                        start,
                        end,
                        pitches,
                        word: None,
                    }
                });
            chords.collect()
        });
        voices.collect()
    }
    fn label(&self, take: &Take) -> String {
        if take.name.is_empty() {
            self.profile.name.into()
        } else {
            take.name.chars().take(64).collect()
        }
    }
    fn write(&self, out: &mut Out, bars: &[Bar], tempi: &BTreeMap<usize, i64>) -> Result<()> {
        let (steps, semitones) = self.profile.transposition;
        // Die geschriebene Tonart eines transponierenden Instruments.
        let shift = i32::from(12 * steps - 7 * semitones);
        for (i, bar) in bars.iter().enumerate() {
            let fifths = (i32::from(bar.key.0) + shift + 6).rem_euclid(12) - 6;
            out.within(&format!("measure number=\"{}\"", i + 1), |out| {
                out.within("attributes", |out| {
                    if i == 0 {
                        out.leaf("divisions", QUARTER);
                    }
                    if i == 0 || bar.key != bars[i - 1].key {
                        out.within("key", |out| {
                            out.leaf("fifths", fifths);
                            out.leaf("mode", if bar.key.1 { "minor" } else { "major" });
                            Ok(())
                        })?;
                    }
                    if i == 0 || bar.meter != bars[i - 1].meter {
                        out.within("time", |out| {
                            out.leaf("beats", bar.meter.0);
                            out.leaf("beat-type", bar.meter.1);
                            Ok(())
                        })?;
                    }
                    if i == 0 {
                        out.leaf("staves", self.voices.len());
                        out.within("transpose", |out| {
                            out.leaf("diatonic", steps);
                            out.leaf("chromatic", semitones);
                            Ok(())
                        })?;
                    }
                    Ok(())
                })?;
                let mut before = tempi.range(..bar.start).next_back().map(|t| *t.1);
                for (time, tempo) in tempi.range(bar.start..bar.start + bar.length) {
                    if before.replace(*tempo) == Some(*tempo) {
                        continue;
                    }
                    out.within("direction", |out| {
                        out.leaf("offset", time - bar.start);
                        out.line(&format!("<sound tempo=\"{tempo}\"/>"));
                        Ok(())
                    })?;
                }
                for (staff, voices) in self.voices.iter().enumerate() {
                    for (voice, chords) in voices.iter().enumerate() {
                        let first = chords.partition_point(|c| c.end <= bar.start);
                        let own = &chords[first..];
                        let inside = own.iter().take_while(|c| c.start < bar.start + bar.length);
                        self.line(out, bar, inside, (staff, voice), fifths)?;
                        out.within("backup", |out| {
                            out.leaf("duration", bar.length);
                            Ok(())
                        })?;
                    }
                }
                Ok(())
            })?;
        }
        Ok(())
    }
    /// Schreibt eine Stimme eines Takts ohne Lücken.
    fn line<'a>(
        &self,
        out: &mut Out,
        bar: &Bar,
        chords: impl Iterator<Item = &'a Chord>,
        lane: (usize, usize),
        fifths: i32,
    ) -> Result<()> {
        let stop = bar.start + bar.length;
        let mut pieces: Vec<(usize, usize, Option<&Chord>)> = Vec::new();
        let mut now = bar.start;
        for chord in chords {
            let (from, to) = (chord.start.max(now), chord.end.min(stop));
            if from > now {
                pieces.push((now, from, None));
            }
            pieces.push((from, to, Some(chord)));
            now = to;
        }
        if now < stop {
            pieces.push((now, stop, None));
        }
        // An einem Viertel mit Triolen endet jeder Wert, der es nicht füllt.
        for third in &self.thirds {
            let edges = [*third, third + QUARTER];
            let mixed = pieces.iter().any(|p| {
                let inner = |t: usize| t > edges[0] && t < edges[1];
                inner(p.0) || inner(p.1)
            });
            for edge in edges.into_iter().filter(|_| mixed) {
                if let Some(i) = pieces.iter().position(|p| p.0 < edge && edge < p.1) {
                    let old = pieces[i];
                    pieces[i].1 = edge;
                    pieces.insert(i + 1, (edge, old.1, old.2));
                }
            }
        }
        for &(from, to, chord) in &pieces {
            let near = self
                .thirds
                .iter()
                .find(|t| (**t..**t + QUARTER).contains(&from));
            let triplet = near.is_some_and(|third| {
                let half = third + QUARTER / 2;
                let split = pieces.iter().any(|p| p.0 == half);
                let whole = |a, b| from == a && to == b;
                let plain = whole(*third, third + QUARTER)
                    || split && (whole(*third, half) || whole(half, third + QUARTER));
                !plain && to <= third + QUARTER
            });
            let mut parts = vec![(from, to)];
            if triplet && to - from == 5 * THIRD {
                parts = vec![(from, from + 4 * THIRD), (from + 4 * THIRD, to)];
            }
            for (from, to) in parts {
                self.note(out, (from, to), chord, triplet, lane, fifths)?;
            }
        }
        Ok(())
    }
    fn note(
        &self,
        out: &mut Out,
        (from, to): (usize, usize),
        chord: Option<&Chord>,
        triplet: bool,
        (staff, voice): (usize, usize),
        fifths: i32,
    ) -> Result<()> {
        let Some(chord) = chord else {
            if !triplet {
                return out.within("forward", |out| {
                    out.leaf("duration", to - from);
                    Ok(())
                });
            }
            return out.within("note", |out| {
                out.line("<rest/>");
                self.tail(out, to - from, triplet, (staff, voice), &[], None)
            });
        };
        for (i, pitch) in chord.pitches.iter().enumerate() {
            out.within("note", |out| {
                if i > 0 {
                    out.line("<chord/>");
                }
                let beat = beat_of(*pitch).filter(|_| self.drums());
                if self.drums() {
                    let place = beat.map_or(4, |b| b.position);
                    strokes::write_place(out, place)?;
                } else {
                    let written = i32::from(*pitch) - i32::from(self.profile.transposition.1);
                    let (step, alter, octave) = spelled(written, fifths);
                    out.within("pitch", |out| {
                        out.leaf("step", step);
                        out.leaf("alter", alter);
                        out.leaf("octave", octave);
                        Ok(())
                    })?;
                }
                let ties: Vec<_> = [(chord.start < from, "stop"), (chord.end > to, "start")]
                    .into_iter()
                    .filter(|t| t.0)
                    .map(|t| t.1)
                    .collect();
                let link = self.drums().then_some(*pitch);
                self.tail(out, to - from, triplet, (staff, voice), &ties, link)?;
                let word = chord.word.as_ref();
                let Some(word) = word.filter(|_| i == 0 && from == chord.start) else {
                    return Ok(());
                };
                out.within("lyric", |out| {
                    out.leaf("syllabic", if word.hyphen { "begin" } else { "single" });
                    out.leaf("text", &word.text);
                    if word.extend {
                        out.line("<extend/>");
                    }
                    Ok(())
                })
            })?;
        }
        Ok(())
    }
    fn tail(
        &self,
        out: &mut Out,
        ticks: usize,
        triplet: bool,
        (staff, voice): (usize, usize),
        ties: &[&str],
        drum: Option<u8>,
    ) -> Result<()> {
        out.leaf("duration", ticks);
        for kind in ties {
            out.line(&format!("<tie type=\"{kind}\"/>"));
        }
        if let Some(key) = drum {
            out.line(&format!("<instrument id=\"S{key}\"/>"));
        }
        out.leaf("voice", 4 * staff + voice + 1);
        if triplet {
            out.within("time-modification", |out| {
                out.leaf("actual-notes", 3);
                out.leaf("normal-notes", 2);
                Ok(())
            })?;
        }
        out.leaf("staff", staff + 1);
        Ok(())
    }
}
/// Schreibweise eines Tons, die am besten zur Tonart passt.
fn spelled(pitch: i32, fifths: i32) -> (&'static str, i32, i32) {
    // Lage im Quintenzirkel ab C, von der kleinen Terz bis zur übermäßigen Quinte.
    let low = fifths - 3;
    let place = low + (7 * pitch - low).rem_euclid(12);
    let step = (place + 1).rem_euclid(7) as usize;
    let alter = (place + 1).div_euclid(7);
    let octave = (pitch - alter).div_euclid(12) - 1;
    (["F", "C", "G", "D", "A", "E", "B"][step], alter, octave)
}

/// Schreibt die hörbare Fassung als MIDI-Datei vom Typ 1. Zurück kommt der
/// größte Zeitfehler eines Einsatzes in Millisekunden.
pub(super) fn export(score: &Score, line: &Timeline) -> Result<(File, f64)> {
    // Die Datei kennt nur feste Tonhöhen, ein Portamento steht in Halbtönen.
    let tones: Vec<_> = line
        .notes
        .iter()
        .flat_map(velin_playback::Note::steps)
        .collect();
    let grid = TickGrid::new(score)?;
    // Gespielte Schritte zu 1/960 Viertel. Ein Einsatz auf diesem Raster
    // legt den Verlauf fest, dazwischen darf er gerade sein.
    let fine = |tick: f64| tick * QUARTER as f64 / (TickGrid::WHOLE / 4) as f64;
    let step = |frame: u64| {
        let exact = fine(line.tick(frame));
        let next = fine(line.tick(frame + 1)) - exact;
        let near = (exact - exact.round()).abs() <= 0.7 * next.max(1e-6);
        (exact, near.then_some(exact.round() as usize))
    };
    let (first, last) = (line.points[0], line.points[line.points.len() - 1]);
    let mut nodes = BTreeMap::from([
        (0, first.frame),
        (fine(last.tick as f64).round() as usize, last.frame),
    ]);
    for note in &tones {
        if let (_, Some(at)) = step(note.start) {
            nodes.entry(at).or_insert(note.start as f64);
        }
    }
    let nodes: Vec<(usize, f64)> = nodes.into_iter().collect();
    let millisecond = f64::from(RATE) / 1000.;
    // Tempowechsel als Tick, Mikrosekunden je Viertel und exakter Beginn.
    let mut tempi: Vec<(usize, u32, f64)> = Vec::new();
    let (mut from, mut time) = (0, first.frame);
    while from < nodes.len() - 1 {
        let (mut low, mut high) = (0., f64::MAX);
        let mut to = from;
        let mut slope = 0.;
        while to + 1 < nodes.len() {
            let ticks = (nodes[to + 1].0 - nodes[from].0) as f64;
            let frames = nodes[to + 1].1 - time;
            let next = frames / ticks;
            if to > from && !(low..=high).contains(&next) {
                break;
            }
            low = f64::max(low, (frames - 0.4 * millisecond) / ticks);
            high = f64::min(high, (frames + 0.4 * millisecond) / ticks);
            slope = next;
            to += 1;
        }
        let micros = slope * QUARTER as f64 * 1e6 / f64::from(RATE);
        if micros > 16_777_215. {
            return Err("Das Tempo ist für eine MIDI-Datei zu langsam.".into());
        }
        let micros = micros.round().max(1.) as u32;
        tempi.push((nodes[from].0, micros, time));
        time += rate(micros) * (nodes[to].0 - nodes[from].0) as f64;
        from = to;
    }
    // Das Raster ist fein genug, wenn ein Schritt höchstens 1 ms dauert.
    let slowest = tempi.iter().map(|t| t.1).max().unwrap_or(500_000);
    let mut factor = 1_u16;
    while f64::from(slowest) / 1000. > 960. * f64::from(factor) && factor < 32 {
        factor *= 2;
    }
    let division = 960 * factor;
    let steps = f64::from(division) / QUARTER as f64;
    let place = |frame: u64| -> (u64, f64) {
        // Ein Einsatz auf dem Raster der Partitur bleibt genau dort.
        if let (_, Some(tick)) = step(frame) {
            let own = tempi.partition_point(|t| t.0 <= tick).max(1) - 1;
            let (from, micros, begin) = tempi[own];
            let time = begin + rate(micros) * (tick - from) as f64;
            let error = (time - frame as f64).abs() / millisecond;
            return ((tick as f64 * steps) as u64, error);
        }
        let own = tempi.partition_point(|t| t.2 <= frame as f64).max(1) - 1;
        let (tick, micros, begin) = tempi[own];
        let exact = (tick as f64 + (frame as f64 - begin) / rate(micros)) * steps;
        let step = exact.round().max(0.);
        let error = (exact - step).abs() / steps * rate(micros) / millisecond;
        (step as u64, error)
    };
    let mut master: Track = vec![(0, Message::Name(String::new()))];
    let tempo = |t: &(usize, u32, f64)| ((t.0 as f64 * steps) as u64, Message::Tempo(t.1));
    master.extend(tempi.iter().map(tempo));
    let position = |tick: usize| (fine(tick as f64) * steps).round() as u64;
    let bounds = grid.bounds();
    let mut known = (None, None);
    for (played, slot, length) in line.runs() {
        for (bar, &begin) in bounds.iter().enumerate().take(bounds.len() - 1) {
            if begin < slot || begin >= slot + length {
                continue;
            }
            let time = position(played + begin - slot);
            let measure = &score.measures[bar];
            let meter = measure.nominal();
            let count: u16 = meter.groups().iter().map(|g| g.count()).sum();
            let own = measure.effective_duration();
            let meter = if own != meter.duration() {
                // Ein gekürzter Takt heißt 2/4, nicht 1/2.
                let unit = i64::from(meter.groups()[0].denominator()).max(own.denominator());
                let count = own.numerator() * unit / own.denominator();
                (u8::try_from(count)?, u8::try_from(unit)?)
            } else {
                (
                    u8::try_from(count)?,
                    u8::try_from(meter.groups()[0].denominator())?,
                )
            };
            if known.0.replace(meter) != Some(meter) {
                master.push((time, Message::Meter(meter.0, meter.1)));
            }
            let key = key::fifths(score, 0, bar)?;
            if known.1.replace(key) != Some(key) {
                master.push((time, Message::Key(key, false)));
            }
        }
    }
    master.sort_by_key(|e| e.0);
    let mut tracks = vec![master];
    let mut worst: f64 = 0.;
    for owner in 0..=score.instruments.len() {
        let own = tones.iter().filter(|n| usize::from(n.channel) == owner);
        let part = score.instruments.get(owner);
        if part.is_none() && own.clone().next().is_none() {
            continue;
        }
        // Kanal 10 gehört dem Schlagzeug.
        let drums = part.is_some_and(|p| p.kit.is_some());
        let channel = u8::try_from(owner % 15)?;
        let channel = match channel {
            _ if drums => 9,
            9.. => channel + 1,
            _ => channel,
        };
        let program = part.filter(|_| !drums);
        let program = program.map_or(0, |p| velin_instruments::program(&p.profile_id));
        let name = part.map_or("Akkorde", |p| &p.long_name);
        let mut track: Track = vec![
            (0, Message::Name(name.to_owned())),
            (0, Message::Program(channel, program)),
        ];
        let mut notes: Vec<(u64, u8, u8)> = Vec::new();
        let mut playing = program;
        // Bendings brauchen mehr als die üblichen zwei Halbtöne Umfang.
        if own.clone().any(|n| n.bend.is_some()) {
            let range = [(101, 0), (100, 0), (6, 12), (38, 0)];
            track.extend(range.map(|(c, v)| (0, Message::Control(channel, c, v))));
        }
        for note in own {
            if let Some(bend) = note.bend {
                let length = note.end - note.start;
                let mut last = i16::MIN;
                for k in 0..=64 {
                    let value = bend.at(k as f64 / 64.) / 1200. * 8192.;
                    let value = (value.round() as i16).min(8191);
                    if std::mem::replace(&mut last, value) != value {
                        let at = place(note.start + length * k / 64).0;
                        track.push((at, Message::Bend(channel, value)));
                    }
                }
                if last != 0 {
                    track.push((place(note.end).0, Message::Bend(channel, 0)));
                }
            }
            let (start, error) = place(note.start);
            let now = note.color.program.filter(|_| !drums).unwrap_or(program);
            if std::mem::replace(&mut playing, now) != now {
                track.push((start, Message::Program(channel, now)));
            }
            worst = worst.max(error);
            let end = place(note.end).0.max(start + 1);
            notes.push((start, note.midi, note.velocity.max(1)));
            notes.push((end, note.midi, 0));
        }
        // Ein Ende steht vor einem neuen Beginn zur selben Zeit.
        notes.sort_unstable_by_key(|n| (n.0, n.2, n.1));
        let events = notes.into_iter();
        track.extend(events.map(|n| (n.0, Message::Note(channel, n.1, n.2))));
        // Zur selben Zeit enden erst Töne, dann wechselt der Klang.
        track.sort_by_key(|e| {
            let place = match e.1 {
                Message::Note(_, _, 0) => 0,
                Message::Note(..) => 2,
                _ => 1,
            };
            (e.0, place)
        });
        // Das Pedal hebt sich vor dem Anschlag und senkt sich danach.
        for &(_, down, up) in line.pedals.iter().filter(|p| usize::from(p.0) == owner) {
            for (frame, value) in [(up, 0), (down, 127)] {
                let time = place(frame).0;
                let at = track.partition_point(|e| {
                    let first =
                        e.0 <= time && matches!(e.1, Message::Name(_) | Message::Program(..));
                    first || e.0 < time || value > 0 && e.0 == time
                });
                track.insert(at, (time, Message::Control(channel, 64, value)));
            }
        }
        tracks.push(track);
    }
    Ok((File { division, tracks }, worst))
}
/// Länge eines Ticks in Samples.
fn rate(micros: u32) -> f64 {
    f64::from(micros) * f64::from(RATE) / 1e6 / QUARTER as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;
    use velin_model::PitchStep;

    fn ask(e: &mut Editor, command: Value) {
        e.edit(serde_json::from_value(command.clone()).unwrap())
            .unwrap_or_else(|error| panic!("{command}: {error}"));
    }
    fn tone(from: u64, to: u64, channel: u8, pitch: u8) -> [(u64, Message); 2] {
        [
            (from, Message::Note(channel, pitch, 80)),
            (to, Message::Note(channel, pitch, 0)),
        ]
    }
    fn sorted(notes: impl IntoIterator<Item = [(u64, Message); 2]>, head: &[Message]) -> Track {
        let mut track: Track = notes.into_iter().flatten().collect();
        track.sort_by_key(|e| (e.0, !matches!(e.1, Message::Note(_, _, 0))));
        let head = head.iter().map(|m| (0, m.clone()));
        head.chain(track).collect()
    }
    /// Lage, Länge und Höhen einer Stimme.
    fn line(e: &Editor, staff: usize, voice: usize) -> Vec<(usize, usize, Vec<i64>)> {
        let score = &e.session.document().scores[0];
        let grid = TickGrid::new(score).unwrap();
        let mut found = Vec::new();
        for (bar, measure) in score.staff_at(staff).unwrap().measures.iter().enumerate() {
            for event in &measure.voices.voices[voice] {
                let EventKind::Chord { heads } = &event.kind else {
                    continue;
                };
                let at = grid.bounds()[bar] + TickGrid::ticks(event.offset).unwrap();
                let mut own: Vec<_> = heads
                    .iter()
                    .map(|h| h.sounding.semitones().numerator())
                    .collect();
                own.sort_unstable();
                found.push((at, grid.duration(event).unwrap(), own));
            }
        }
        found
    }

    /// Ungenau gespielte Viertel, Achtel und Triolen landen auf dem Raster.
    #[test]
    fn played_notes_land_on_the_grid() {
        let q = 480;
        let mut notes = vec![
            tone(12, q - 30, 0, 72),
            tone(q + 9, q + 230, 0, 74),
            tone(q + 246, 2 * q - 20, 0, 76),
        ];
        // Eine Achteltriole auf der dritten Zählzeit.
        for (i, pitch) in [77, 76, 74].into_iter().enumerate() {
            let at = 2 * q + 160 * i as u64;
            notes.push(tone(at + 4, at + 150, 0, pitch));
        }
        notes.push(tone(3 * q, 5 * q, 0, 72));
        let track = sorted(notes, &[Message::Program(0, 40), Message::Key(-3, true)]);
        let file = File {
            division: 480,
            tracks: vec![track],
        };
        let (e, report) = import(&file, "Probe").unwrap();
        assert_eq!(report, Vec::<String>::new());
        let expected = [
            (0, 48 * U, 72),
            (48 * U, 24 * U, 74),
            (72 * U, 24 * U, 76),
            (96 * U, 16 * U, 77),
            (112 * U, 16 * U, 76),
            (128 * U, 16 * U, 74),
            (144 * U, 48 * U, 72),
            (192 * U, 48 * U, 72),
        ];
        assert_eq!(line(&e, 0, 0), expected.map(|n| (n.0, n.1, vec![n.2])));
        let score = &e.session.document().scores[0];
        assert_eq!(key::fifths(score, 0, 0).unwrap(), -3);
        assert_eq!(score.instruments[0].profile_id, "violin");
        assert_eq!(e.session.document().metadata.title, "Probe");
        e.session.document().validate().unwrap();
    }
    /// Zwei Kanäle einer Spur, zwei Hände, Tempowechsel und Schlagzeug.
    #[test]
    fn channels_hands_and_tempo_are_separated() {
        let notes = [
            tone(0, 96, 0, 71),
            tone(0, 177, 1, 48),
            tone(0, 192, 1, 72),
            tone(96, 184, 1, 76),
            tone(0, 20, 9, 36),
        ];
        let head = [Message::Program(0, 71), Message::Tempo(500_000)];
        let mut track = sorted(notes, &head);
        track.push((192, Message::Tempo(1_000_000)));
        let file = File {
            division: 96,
            tracks: vec![track],
        };
        let (mut e, report) = import(&file, "").unwrap();
        assert_eq!(report, Vec::<String>::new());
        let score = &e.session.document().scores[0];
        let ids: Vec<_> = score.instruments.iter().map(|p| &*p.profile_id).collect();
        assert_eq!(ids, ["bb-clarinet", "piano", "drumset"]);
        assert_eq!(line(&e, 3, 1), [(0, 48 * U, vec![36])]);
        assert_eq!(line(&e, 0, 0), [(0, 48 * U, vec![71])]);
        let staff = score.staff_at(0).unwrap();
        let EventKind::Chord { heads } = &staff.measures[0].voices.voices[0][0].kind else {
            panic!("Kein Ton")
        };
        assert_eq!(heads[0].written.step(), PitchStep::C);
        assert_eq!(line(&e, 1, 0), [(0, 96 * U, vec![72])]);
        assert_eq!(line(&e, 1, 1), [(48 * U, 48 * U, vec![76])]);
        assert_eq!(line(&e, 2, 0), [(0, 96 * U, vec![48])]);
        let tempi = score.marks.iter().filter(|m| m.kind == MarkKind::Tempo);
        assert_eq!(tempi.count(), 2);
        assert!(e.player(0, 1., None, false, Guests::default()).is_some());
        ask(&mut e, json!({"op":"undo"}));
    }
    /// Wiederholung, Tempoverlauf und zwei Instrumente in Spielreihenfolge.
    #[test]
    fn export_follows_playback_within_a_millisecond() {
        let ensemble = ["flute".to_owned(), "violoncello".to_owned()];
        let mut e = Editor::create(4, "4/4", "", &ensemble).unwrap();
        for bar in 0..4 {
            for beat in 0..4 {
                for (staff, pitch) in [(0, 7 + beat as i32), (1, -7)] {
                    ask(
                        &mut e,
                        json!({"op":"insert","staff":staff,"slot":(bar*192+beat*48) * U,"pitch":pitch,
                            "length":-2,"dotted":false,"alter":0}),
                    );
                }
            }
        }
        for command in [
            json!({"op":"form","kind":"repeat","first":0,"last":1,"count":2}),
            json!({"op":"expression","staff":0,"slot":0,"text":"tempo 97"}),
            json!({"op":"expression","staff":0,"slot":384 * U,"end":720 * U,"text":"rit 60"}),
            json!({"op":"expression","staff":0,"slot":720 * U,"text":"fermate"}),
        ] {
            ask(&mut e, command);
        }
        let score = &e.session.document().scores[0];
        let played = Timeline::play(score, 0, 1., Default::default()).unwrap();
        let (file, worst) = export(score, &played).unwrap();
        assert!(worst <= 1., "{worst} ms");
        if let Some(path) = std::env::var_os("VELIN_MIDI") {
            std::fs::write(path, file.write()).unwrap();
        }
        let file = File::read(&file.write()).unwrap();
        assert_eq!(file.tracks.len(), 3);
        // Eigene Zeitrechnung aus der Tempospur.
        let seconds = |time: u64| {
            let mut tempo = 500_000.;
            let (mut last, mut sum) = (0, 0.);
            for (at, message) in &file.tracks[0] {
                if let Message::Tempo(next) = message {
                    let now = (*at).min(time);
                    sum += (now - last) as f64 * tempo;
                    last = now;
                    tempo = f64::from(*next);
                }
            }
            (sum + (time - last) as f64 * tempo) / f64::from(file.division) / 1e6
        };
        for (i, track) in file.tracks[1..].iter().enumerate() {
            let onsets = track.iter().filter_map(|e| match e.1 {
                Message::Note(_, pitch, 1..) => Some((e.0, pitch)),
                _ => None,
            });
            let onsets: Vec<_> = onsets.collect();
            let own = played.notes.iter().filter(|n| usize::from(n.channel) == i);
            let own: Vec<_> = own.collect();
            // Zwei Takte zweimal und zwei Takte einmal.
            assert_eq!((onsets.len(), own.len()), (24, 24));
            for (onset, note) in onsets.iter().zip(own) {
                assert_eq!(onset.1, note.midi);
                let error = seconds(onset.0) - note.start as f64 / f64::from(RATE);
                assert!(error.abs() <= 0.001, "{error}");
            }
        }
    }
    #[test]
    fn spelling_follows_the_key() {
        assert_eq!(spelled(61, 2), ("C", 1, 4));
        assert_eq!(spelled(61, -4), ("D", -1, 4));
        assert_eq!(spelled(60, 7), ("B", 1, 3));
        assert_eq!(spelled(59, -7), ("C", -1, 4));
        assert_eq!(spelled(68, 0), ("G", 1, 4));
        assert_eq!(spelled(63, 0), ("E", -1, 4));
    }
}
