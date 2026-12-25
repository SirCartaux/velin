//! Mensurstriche: Taktstriche nur zwischen den Zeilen, gehaltene Werte
//! reichen als eine Note darüber.
use super::*;
use velin_layout::{Bar, Entry};

/// Notenwert und Punkte einer Dauer, die eine einzige Note schreibt.
fn value(ticks: u32) -> Option<(i8, u8)> {
    let of = |base, dots| Entry::plain(0, base, dots, Vec::new()).ticks;
    (TickGrid::SHORTEST..=TickGrid::LONGEST)
        .flat_map(|base| [(base, 0), (base, 1)])
        .find(|&(base, dots)| of(base, dots) == ticks)
}
/// Ob jeder Ton in dieser Richtung gehalten ist.
fn whole(entry: &Entry, ties: &[i8]) -> bool {
    !entry.heads.is_empty()
        && entry.heads.iter().all(|h| ties.contains(&h.0))
        && (entry.tuplet, entry.cross, entry.hidden) == (0, None, false)
}
/// Zieht Halteketten innerhalb eines Systems zu ihrem ersten Einsatz zusammen,
/// sofern ein einziger Wert sie schreibt. Gespeichert bleibt jeder Teil.
pub(super) fn carry(frame: &Value, bars: &[Bar], lines: &mut [(i8, Vec<Vec<Entry>>)]) {
    let own = |row: usize| {
        let of = |v: &Value| Some((v[0].as_u64()?, v[1].as_u64()?));
        let all = frame["between"].as_array().into_iter().flatten();
        all.filter_map(|i| of(&frame["lines"][usize::try_from(i.as_u64()?).ok()?]))
            .any(|(from, to)| (from..=to).contains(&(row as u64)))
    };
    for (row, (_, line)) in lines.iter_mut().enumerate().filter(|l| own(l.0)) {
        for bar in 0..line.len() {
            // Zählt eine Zeile anders als der Takt, bleibt der Haltebogen.
            let ends = |e: &Entry, bar: usize| {
                let own = bars[bar].of_staff(row);
                own.block == 1 && own.share == (1, 1) && e.start + e.ticks == own.ticks
            };
            for i in 0..line[bar].len() {
                let first = &line[bar][i];
                if first.carried
                    || !first.held.is_empty()
                    || !whole(first, &first.ties)
                    || !ends(first, bar)
                {
                    continue;
                }
                let (mut total, mut parts) = (first.ticks, Vec::new());
                let (heads, voice) = (&first.heads, first.voice);
                let mut at = bar + 1;
                let closed = loop {
                    let Some(entries) = line
                        .get(at)
                        .filter(|_| !bars[at].first && bars[at].block == 1)
                    else {
                        break false;
                    };
                    let next = entries
                        .iter()
                        .position(|e| (e.voice, e.start) == (voice, 0));
                    let Some(next) = next.filter(|&k| {
                        let e = &entries[k];
                        whole(e, &e.held) && e.heads == *heads
                    }) else {
                        break false;
                    };
                    let e = &entries[next];
                    total += e.ticks;
                    parts.push((at, next));
                    if e.ties.is_empty() {
                        break true;
                    }
                    if !whole(e, &e.ties) || !ends(e, at) {
                        break false;
                    }
                    at += 1;
                };
                let Some((base, dotted)) = value(total).filter(|_| closed) else {
                    continue;
                };
                let first = &mut line[bar][i];
                (first.base, first.dotted, first.over) = (base, dotted, true);
                first.ties.clear();
                for (at, i) in parts {
                    let part = &mut line[at][i];
                    part.carried = true;
                    part.held.clear();
                    part.ties.clear();
                }
            }
        }
    }
}
