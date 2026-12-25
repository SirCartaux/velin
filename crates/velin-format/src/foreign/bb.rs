//! Band-in-a-Box: Akkorde, Form und Melodie.
use super::bytes::Bytes;
use super::song::{Bar, Beat, Lane, Note, Part, Song, Value, place};

/// Schritte je Viertel in den Noten der Datei.
const QUARTER: f64 = 120.;
const ROOTS: [&str; 17] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B", "C#", "D#", "F#", "G#", "A#",
];
const MAJOR: [i8; 17] = [0, -5, 2, -3, 4, -1, -6, 1, -4, 3, -2, 5, 7, -3, 6, -4, -2];
const MINOR: [i8; 17] = [-3, 4, -1, -6, 1, -4, 3, -2, 5, 0, -5, 2, 4, 6, 3, 5, 7];
/// Farbe eines Akkords, sonst nichts.
fn color(code: u8) -> Option<&'static str> {
    Some(match code {
        1 | 2 => "",
        3 => "(b5)",
        4 => "+",
        5 => "6",
        6 => "maj7",
        7 => "maj9",
        8 => "maj9#11",
        9 => "maj13#11",
        10 => "maj13",
        13 => "maj7#5",
        14 => "69",
        15 => "2",
        16 => "m",
        17 => "m+",
        18 => "mMaj7",
        19 => "m7",
        20 => "m9",
        21 => "m11",
        22 => "m13",
        23 => "m6",
        24 => "m#5",
        25 => "m7#5",
        26 => "m69",
        28 => "maj7Lyd",
        29 => "maj7b5",
        32 => "m7b5",
        33 => "dim",
        34 => "m9b5",
        40 => "5",
        56 => "7+",
        57 => "9+",
        58 => "13+",
        64 => "7",
        65 => "13",
        66 => "7b13",
        67 => "7#11",
        70 => "9",
        72 => "9b13",
        74 => "13#11",
        75 => "9#11b13",
        76 => "7b9",
        77 => "13b9",
        78 => "7b9b13",
        79 => "7b9#11",
        80 => "13b9#11",
        85 => "9#11",
        128 => "7sus",
        129 => "9sus",
        130 => "13sus",
        _ => return None,
    })
}
/// Halbton eines Grundtons ab c, ohne Namen mit Kreuz.
fn semitone(root: usize) -> usize {
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 1, 3, 6, 8, 10][root % 17]
}
pub(super) fn is(data: &[u8], path: &std::path::Path) -> bool {
    let named = path.extension().is_some_and(|e| {
        let own = e.to_ascii_lowercase();
        let own = own.to_string_lossy();
        // Auch spätere Fassungen heißen so, mit Nummern statt U.
        matches!(own.as_bytes(), [b's' | b'm', b'g', b'u' | b'0'..=b'9'])
    });
    named && data.first().is_some_and(|v| *v >= 0x43)
}
type Read<T> = Result<T, String>;
/// Folge von Werten, in der eine Null viele leere Plätze zusammenfasst.
fn sparse(data: &mut Bytes<'_>, from: usize, end: usize) -> Read<Vec<(usize, u8)>> {
    let mut all = Vec::new();
    let mut at = from;
    while at < end {
        match data.u8()? {
            0 => at += usize::from(data.u8()?).max(1),
            own => {
                all.push((at, own));
                at += 1;
            }
        }
    }
    Ok(all)
}
pub(super) fn read(bytes: &[u8]) -> Read<Song> {
    let mut data = Bytes::new(bytes);
    let version = data.u8()?;
    if !(0x43..=0x49).contains(&version) {
        return Err("Diese Fassung von Band-in-a-Box kennt Vélin nicht.".into());
    }
    let mut song = Song {
        title: data.short()?.trim().to_owned(),
        ..Song::default()
    };
    data.skip(2)?;
    let style = data.u8()?;
    let meter = match style {
        2 | 22 | 23 => (12, 8),
        8 | 17 => (3, 4),
        _ => (4, 4),
    };
    let key = usize::from(data.u8()?);
    let minor = (18..=34).contains(&key);
    let fifths = match key {
        1..=17 => MAJOR[key - 1],
        18..=34 => MINOR[key - 18],
        _ => 0,
    };
    let tempo = f64::from(data.u16()?);
    let start = usize::from(data.u8()?);
    let kinds = sparse(&mut data, start, 255)?;
    // Je Takt stehen vier Plätze für Akkorde, auch im Walzer.
    let colors = sparse(&mut data, 0, 4 * 255)?;
    let roots = sparse(&mut data, 0, 4 * 255)?;
    if colors.len() != roots.len() || colors.iter().zip(&roots).any(|(a, b)| a.0 != b.0) {
        return Err("Die Akkorde der Datei sind beschädigt.".into());
    }
    let mut form = [data.u8()?, data.u8()?, data.u8()?];
    if form[0] == 1 && form[1] <= 1 {
        form = [form[1], form[2], data.u8()?];
    }
    let tracks = melody(bytes, &mut song)?;
    let bar = f64::from(meter.0) * 4. / f64::from(meter.1);
    let sung = tracks.iter().flat_map(|t| &t.1).map(|n| n.0 + n.1);
    let sung = (sung.fold(0., f64::max) / bar).ceil() as usize;
    let [first, last, times] = form.map(usize::from);
    let chorus = first > 0 && first < last && last <= 255;
    let far = roots.last().map_or(1, |r| r.0 / 4 + 1);
    let count = far.max(sung).max(if chorus { last } else { 1 }).min(255);
    song.bars = vec![
        Bar {
            meter,
            key: fifths,
            minor,
            ..Bar::default()
        };
        count
    ];
    if tempo > 0. {
        // Im 12/8-Takt zählt die punktierte Viertel.
        let tempo = if meter.1 == 8 { tempo * 1.5 } else { tempo };
        song.bars[0].tempo.push((0., tempo, String::new()));
    }
    for (at, kind) in kinds {
        let own = at.checked_sub(1).and_then(|b| song.bars.get_mut(b));
        if let Some(own) = own.filter(|_| kind < 3) {
            own.section = if kind == 1 { "A" } else { "B" }.into();
        }
    }
    if chorus {
        song.bars[first - 1].open = true;
        song.bars[last - 1].close = times.clamp(2, 99) as u8;
    }
    for ((at, code), (_, own)) in colors.into_iter().zip(roots) {
        let root = usize::from(own % 18);
        if root == 0 || at / 4 >= count {
            song.lost.add("Unbekannte Akkorde");
            continue;
        }
        let name = ROOTS[root - 1];
        let kind = color(code).unwrap_or_else(|| {
            song.lost.add("Unbekannte Akkorde");
            ""
        });
        let low = (semitone(root - 1) + usize::from(own / 18)) % 12;
        let bass = if low == semitone(root - 1) {
            String::new()
        } else {
            format!("/{}", ROOTS[low])
        };
        let place = (at % 4) as f64 * if meter.1 == 8 { 1.5 } else { 1. };
        let place = place.min(bar - 0.5);
        song.bars[at / 4]
            .chords
            .push((place, format!("{name}{kind}{bass}")));
    }
    if tracks.is_empty() {
        song.parts.push(Part {
            program: Some(0),
            ..Part::default()
        });
    }
    for (channel, notes) in tracks {
        let low = notes.iter().filter(|n| n.2 < 55).count() * 2 > notes.len();
        song.parts.push(Part {
            name: "Melodie".into(),
            program: Some(0),
            drums: channel == 9,
            clefs: vec![if low { ('F', 4, 0) } else { ('G', 2, 0) }],
            bars: lay(&notes, count, meter),
            ..Part::default()
        });
    }
    Ok(song)
}
/// Beginn, Länge in Vierteln und Taste.
type Sound = (f64, f64, u8);
/// Noten am Ende der Datei, je Kanal eine Spur.
fn melody(bytes: &[u8], song: &mut Song) -> Read<Vec<(u8, Vec<Sound>)>> {
    let mut tracks: Vec<(u8, Vec<Sound>)> = Vec::new();
    let Some(end) = bytes.len().checked_sub(4) else {
        return Ok(tracks);
    };
    let mut tail = Bytes::new(&bytes[end..]);
    let (start, count) = (usize::from(tail.u16()?), usize::from(tail.u16()?));
    let mut last = 0;
    for event in 0..count {
        let from = start + 12 * event;
        let Some(own) = bytes[..end].get(from..from + 12) else {
            song.lost.add("Noten der Melodie");
            break;
        };
        match own[4] & 0xf0 {
            0x90 => {}
            0xb0 | 0xc0 | 0xe0 => continue,
            _ => break,
        }
        let mut own = Bytes::new(own);
        let at = own.i32()?;
        own.skip(1)?;
        let (key, _, channel) = (own.u8()?, own.u8()?, own.u8()?);
        let long = own.i32()?;
        let long = if long == 0 { last } else { long };
        // Vor dem Stück zählt das Programm einen Takt ein.
        let at = f64::from(at) / QUARTER - 4.;
        if !(-0.2..1020.).contains(&at) || !(1..=1_000_000).contains(&long) || key > 127 {
            song.lost.add("Noten der Melodie");
            continue;
        }
        last = long;
        let sound = (at.max(0.), f64::from(long) / QUARTER, key);
        match tracks.iter_mut().find(|t| t.0 == channel) {
            Some(own) => own.1.push(sound),
            None => tracks.push((channel, vec![sound])),
        }
    }
    Ok(tracks)
}
/// Rückt gespielte Noten auf ein Raster aus Sechzehnteln oder Triolen und
/// verteilt sie auf Takte. Gleichzeitige Noten werden ein Akkord.
fn lay(notes: &[Sound], count: usize, meter: (u8, u8)) -> Vec<Vec<Lane>> {
    let bar = f64::from(meter.0) * 4. / f64::from(meter.1);
    let compound = meter.1 == 8;
    // Triolen nur auf Schlägen, die ihnen deutlich näher liegen.
    let triple = |beat: f64| {
        let own = notes
            .iter()
            .map(|n| n.0)
            .filter(|at| (at - beat + 0.1).floor() == 0.);
        let far = |grid: f64| {
            let own = own.clone();
            own.map(|at| ((at * grid).round() / grid - at).abs())
                .sum::<f64>()
        };
        !compound && far(3.) + 0.02 < far(4.)
    };
    let snap = |at: f64| {
        let beat = (at + 0.1).floor();
        let grid = if triple(beat) { 3. } else { 4. };
        (at * grid).round() / grid
    };
    let mut all: Vec<(f64, Vec<(u8, f64)>)> = Vec::new();
    let mut sorted = notes.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
    for (at, long, key) in sorted {
        let own = snap(at);
        let end = snap(at + long).max(own + 0.25);
        match all.last_mut().filter(|l| (l.0 - own).abs() < 1e-6) {
            Some(last) if last.1.iter().all(|n| n.0 != key) => last.1.push((key, end)),
            Some(_) => {}
            None => all.push((own, vec![(key, end)])),
        }
    }
    let mut bars: Vec<Vec<Lane>> = vec![Vec::new(); count];
    for i in 0..all.len() {
        let (at, keys) = &all[i];
        let next = all.get(i + 1).map_or(f64::MAX, |n| n.0);
        // Ein kleiner Rest bis zur nächsten Note gehört noch zum Ton.
        let end = keys.iter().map(|k| k.1).fold(0., f64::max);
        let end = if next - end < 0.3 { next } else { end };
        let (mut at, mut tied) = (*at, false);
        while end - at > 1e-6 {
            let index = (at / bar + 1e-6) as usize;
            if index >= count {
                break;
            }
            let from = at - index as f64 * bar;
            let beat = (at + 1e-6).floor();
            let odd = |own: f64| (own * 4. - (own * 4.).round()).abs() > 1e-6;
            let stop = end.min((index + 1) as f64 * bar);
            let value = if odd(at) || odd(stop.min(beat + 1.)) {
                // In einer Triole reicht jede Note höchstens bis zum Schlag.
                let own = (stop.min(beat + 1.) - at) * 3.;
                Value {
                    ratio: (3, 2),
                    ..Value::new(if own > 1.5 { 2 } else { 3 })
                }
            } else {
                let stop = if (at - beat).abs() > 1e-6 && !compound {
                    stop.min(beat + 2.)
                } else if odd(stop) {
                    stop.floor()
                } else {
                    stop
                };
                Value::of(stop - at)
                    .first()
                    .copied()
                    .unwrap_or(Value::new(4))
            };
            let notes = keys.iter().map(|k| Note {
                key: k.0,
                tied,
                ..Note::default()
            });
            let own = Beat {
                notes: notes.collect(),
                ..Beat::rest(value)
            };
            at += own.quarters();
            place(&mut bars[index], 0, from, own, Some(0));
            tied = true;
        }
    }
    // Sichtbare Pausen statt Lücken.
    for (_, lane) in bars
        .iter_mut()
        .enumerate()
        .filter_map(|b| Some((b.0, b.1.first_mut()?)))
    {
        fill(lane, bar);
    }
    bars
}
/// Ersetzt Lücken durch Pausen und füllt den Takt.
pub(super) fn fill(lane: &mut Lane, bar: f64) {
    let rest = bar - lane.quarters();
    if rest > 1e-4 {
        lane.beats.push(Beat::space(rest));
    }
    let mut at = 0.;
    let beats = std::mem::take(&mut lane.beats);
    for beat in beats {
        let end = at + beat.quarters();
        if !beat.blank {
            lane.beats.push(beat);
            at = end;
            continue;
        }
        while end - at > 1e-4 {
            let beat = (at + 1e-6).floor();
            let odd = |own: f64| (own * 4. - (own * 4.).round()).abs() > 1e-6;
            let near = end.min(beat + 1.);
            let value = if odd(at) || odd(near) {
                Value {
                    ratio: (3, 2),
                    ..Value::new(if (near - at) * 3. > 1.5 { 2 } else { 3 })
                }
            } else if at - beat > 1e-6 {
                Value::of(near - at)[0]
            } else {
                Value::of(end.floor().max(near) - at)[0]
            };
            lane.beats.push(Beat::rest(value));
            at += value.quarters();
        }
        at = end;
    }
}
