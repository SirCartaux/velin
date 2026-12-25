//! Freie Tremolos ab Zweiunddreißigsteln: so schnell, wie die Hand kann, und
//! nie ganz gleichmäßig.
use crate::{Note, RATE};
use velin_instruments::Family;

/// Ob Notenwert und Striche zusammen Zweiunddreißigstel oder kürzer ergeben.
/// Dann zählt niemand mehr mit.
pub const fn free(exponent: i8, strokes: u32) -> bool {
    let flags = if exponent < -2 {
        exponent.unsigned_abs() as u32 - 2
    } else {
        0
    };
    strokes > 0 && flags + strokes >= 3
}

/// Wie ein Instrument die Töne eines Akkords wiederholt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    /// Anschläge in der Sekunde, wenn alle Töne zugleich wiederkehren.
    alone: f64,
    /// Anschläge in der Sekunde im Wechsel zweier Gruppen, sonst keiner.
    shaken: Option<f64>,
}
impl Hand {
    pub fn of(family: Option<Family>, kit: bool) -> Self {
        let (alone, shaken) = match family {
            _ if kit => (18., None),
            // Ein Ton mit wechselnden Fingern, Akkorde aus dem Handgelenk.
            Some(Family::Keyboard) => (12.5, Some(15.)),
            // Zwei Schlägel wechseln sich immer ab.
            Some(Family::Percussion) => (14., Some(15.)),
            Some(Family::Strings) => (13., None),
            Some(Family::Plucked) => (12.5, None),
            _ => (11., None),
        };
        Self { alone, shaken }
    }
}
/// Zufall zwischen -1 und 1, für dieselbe Stelle immer derselbe.
fn sway(seed: u64) -> f64 {
    let mut x = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((x ^ (x >> 31)) >> 11) as f64 / (1_u64 << 52) as f64 - 1.
}
/// Beginn jedes Anschlags zwischen `from` und `to`, am Ende steht `to`.
fn times(from: u64, to: u64, rate: f64, seed: u64) -> Vec<u64> {
    let length = to - from;
    let count = (length as f64 / f64::from(RATE) * rate).round();
    let count = (count.max(2.) as u64).min(length.max(1));
    // Die Hand kommt in Gang, wird mal schneller, mal langsamer.
    let mut drift = 0.;
    let steps = (0..count).map(|k| {
        drift = 0.8 * drift + 0.045 * sway(seed ^ (k << 8) ^ 1);
        let first = if k == 0 { 0.14 } else { 0. };
        1. + first + drift + 0.09 * sway(seed ^ (k << 8) ^ 2)
    });
    let steps: Vec<f64> = steps.collect();
    let whole: f64 = steps.iter().sum();
    let mut all = vec![from];
    let mut at = 0.;
    for step in steps {
        at += step;
        all.push(from + (length as f64 * at / whole).round() as u64);
    }
    all
}
/// Trennt einen Griff in untere und obere Töne, jede Gruppe so eng wie möglich.
/// Gibt den tiefsten Ton der oberen Gruppe zurück.
fn parting(keys: &[u8]) -> Option<u8> {
    let mut keys = keys.to_vec();
    keys.sort_unstable();
    keys.dedup();
    let wide = |k: usize| (keys[k - 1] - keys[0]).max(keys[keys.len() - 1] - keys[k]);
    let middle = |k: usize| (2 * k).abs_diff(keys.len());
    (1..keys.len())
        .min_by_key(|&k| (wide(k), middle(k)))
        .map(|k| keys[k])
}
/// Stärke im Verlauf der Note, mit Gabel und eigener Unruhe.
fn force(note: &Note, course: [u8; 4], part: f64, seed: u64, first: bool) -> u8 {
    let points = [note.velocity, course[0], course[1], course[2], course[3]];
    let at = (part * 4.).clamp(0., 3.999);
    let i = at as usize;
    let level =
        f64::from(points[i]) + (f64::from(points[i + 1]) - f64::from(points[i])) * at.fract();
    let own = if first { 1. } else { 0.88 + 0.08 * sway(seed) };
    (level * own).round().clamp(1., 127.) as u8
}
/// Wiederholt einen Ton des Griffs `keys`. Alle Töne einer Stelle bekommen
/// dieselbe Saat und damit dieselbe Hand.
pub fn shake(
    notes: &mut Vec<Note>,
    note: &Note,
    keys: &[u8],
    hand: Hand,
    course: [u8; 4],
    seed: u64,
) {
    let split = hand.shaken.and_then(|rate| Some((rate, parting(keys)?)));
    // Oben beginnt, unten antwortet.
    let (rate, own, every) = match split {
        Some((rate, upper)) => (rate, usize::from(note.midi < upper), 2),
        None => (hand.alone, 0, 1),
    };
    let times = times(note.start, note.end, rate, seed);
    let count = times.len() - 1;
    let length = (note.end - note.start).max(1) as f64;
    for k in (own..count).step_by(every) {
        let mine = seed ^ ((k as u64) << 16) ^ (u64::from(note.midi) << 40);
        // Die Finger einer Gruppe treffen fast zugleich.
        let gap = times[k + 1] - times[k];
        let late = (sway(mine ^ 3).abs() * 0.004 * f64::from(RATE)) as u64;
        let start = if k == 0 {
            times[k]
        } else {
            times[k] + late.min(gap / 4)
        };
        // Die Taste muss vor dem nächsten Anschlag wieder oben sein.
        let next = times.get(k + every).filter(|_| k + every < count);
        let end = next.map_or(note.end, |&n| n - gap.min(n - times[k]) / 6);
        let part = (start - note.start) as f64 / length;
        let velocity = force(note, course, part, mine, k < every);
        notes.push(Note {
            start,
            end: end.max(start + 1),
            velocity,
            settle: velocity,
            ..note.clone()
        });
    }
}
/// Anschläge eines freien Wechseltremolos, abwechselnd erste und zweite Note.
pub fn swap(whole: &Note, hand: Hand, course: [u8; 4], seed: u64) -> Vec<Note> {
    let times = times(
        whole.start,
        whole.end,
        hand.shaken.unwrap_or(hand.alone),
        seed,
    );
    let count = times.len() - 1;
    (0..count)
        .map(|k| {
            let part = k as f64 / count as f64;
            let velocity = force(whole, course, part, seed ^ ((k as u64) << 16), k < 2);
            Note {
                start: times[k],
                end: times[k + 1].max(times[k] + 1),
                velocity,
                settle: velocity,
                ..whole.clone()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Bow, Color, Pick};

    fn note(midi: u8) -> Note {
        Note {
            start: 1_000,
            end: 1_000 + 2 * u64::from(RATE),
            midi,
            velocity: 80,
            settle: 80,
            channel: 0,
            staff: 0,
            rings: false,
            glide: 0,
            bend: None,
            color: Color::default(),
            bow: Bow::default(),
            pick: Pick::default(),
        }
    }
    fn played(keys: &[u8], family: Family, course: [u8; 4]) -> Vec<Vec<Note>> {
        let hand = Hand::of(Some(family), false);
        let own = |&key: &u8| {
            let mut all = Vec::new();
            shake(&mut all, &note(key), keys, hand, course, 7);
            all
        };
        keys.iter().map(own).collect()
    }
    #[test]
    fn thirty_seconds_are_free() {
        // Halbe, Viertel, Achtel und Sechzehntel mit ihren Strichen.
        assert!(free(-1, 3) && free(-2, 3) && free(-3, 2) && free(-4, 1));
        assert!(!free(-1, 2) && !free(-2, 2) && !free(-3, 1) && !free(-5, 0));
    }
    #[test]
    fn one_key_repeats_unevenly_and_fast() {
        let own = &played(&[60], Family::Keyboard, [80; 4])[0];
        assert!((23..=27).contains(&own.len()));
        let gaps: Vec<_> = own.windows(2).map(|n| n[1].start - n[0].start).collect();
        let (low, high) = (gaps.iter().min().unwrap(), gaps.iter().max().unwrap());
        assert!(high * 10 > low * 12 && high < &(low * 2));
        assert!(own.windows(2).all(|n| n[0].end < n[1].start));
        assert!(own.windows(2).any(|n| n[0].velocity != n[1].velocity));
        assert_eq!((own[0].start, own.last().unwrap().end), (1_000, 97_000));
        // Dieselbe Stelle klingt beim nächsten Mal genauso.
        let again = &played(&[60], Family::Keyboard, [80; 4])[0];
        let plan =
            |all: &[Note]| -> Vec<_> { all.iter().map(|n| (n.start, n.end, n.velocity)).collect() };
        assert_eq!(plan(own), plan(again));
    }
    #[test]
    fn a_hand_shakes_between_upper_and_lower_notes() {
        let own = played(&[48, 52, 55, 60], Family::Keyboard, [80; 4]);
        let start = |k: usize, i: usize| own[k][i].start;
        // E und C unten antworten auf G und C oben.
        for i in 0..8 {
            assert!(start(0, i).abs_diff(start(1, i)) < 400);
            assert!(start(2, i).abs_diff(start(3, i)) < 400);
            assert!(start(2, i) + 1_500 < start(0, i));
            assert!(start(0, i) + 1_500 < start(2, i + 1));
        }
        assert_eq!(parting(&[60, 64, 67]), Some(64));
        assert_eq!(parting(&[60, 72]), Some(72));
        assert_eq!(parting(&[60, 60]), None);
        // Streicher streichen einen Doppelgriff zusammen.
        let own = played(&[55, 62], Family::Strings, [80; 4]);
        assert_eq!(own[0].len(), own[1].len());
        assert!(own[0][3].start.abs_diff(own[1][3].start) < 400);
    }
    #[test]
    fn a_hairpin_carries_the_strokes() {
        let own = &played(&[60], Family::Keyboard, [90, 100, 110, 120])[0];
        let part = |r: std::ops::Range<usize>| -> u32 {
            own[r].iter().map(|n| u32::from(n.velocity)).sum()
        };
        assert!(part(18..23) > part(2..7) + 80);
    }
}
