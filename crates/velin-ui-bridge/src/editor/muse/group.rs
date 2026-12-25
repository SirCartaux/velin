//! Balken, wie MuseScore sie ohne eigene Angabe setzt. Gemessen an der
//! Fassung 4.7.8 mit zufälligen Rhythmen in 28 Taktarten.
const BEAT: i64 = super::QUARTER as i64;

/// Ein Einsatz einer Stimme.
#[derive(Clone, Debug)]
pub(super) struct Short {
    pub at: i64,
    pub ticks: i64,
    /// Gedruckter Wert als Teil einer Ganzen.
    pub value: f64,
    pub rest: bool,
    /// Teilung, zu der er gehört.
    pub tuplet: Option<usize>,
    /// Eigener Wunsch der Datei, sonst leer.
    pub mode: String,
}
impl Short {
    fn beams(&self) -> bool {
        self.value < 0.25
    }
}
/// Ob jeder Einsatz den Balken des vorigen Tons fortsetzt.
pub(super) fn joined((count, unit): (i64, i64), all: &[Short]) -> Vec<bool> {
    // Zählzeiten ohne kürzere Werte als Achtel dürfen zusammenhängen.
    let plain = |beat: i64| {
        let mut own = all.iter().filter(|s| s.at / BEAT == beat);
        own.all(|s| s.value >= 0.125 && s.tuplet.is_none())
    };
    let parts = |at: i64, here: &Short| {
        let on = |every: i64| at % every == 0;
        match (count, unit) {
            (3 | 6 | 9 | 12, 8) => on(3 * BEAT / 2),
            (5, 8) => at == 3 * BEAT / 2,
            (7, 8) => at == 3 * BEAT / 2 || at == 5 * BEAT / 2,
            (2 | 3, 4) => on(BEAT),
            (4..=6, 4) => {
                let half = if count == 4 { 2 * BEAT } else { 3 * BEAT };
                on(half) || on(BEAT) && !(plain(at / BEAT) && plain(at / BEAT - 1))
            }
            (2..=4, 2) => on(2 * BEAT) || on(BEAT) && here.value < 0.125,
            _ => false,
        }
    };
    let mut out = Vec::with_capacity(all.len());
    let mut before: Option<usize> = None;
    for (i, here) in all.iter().enumerate() {
        let last = before.map(|b| &all[b]);
        let near = before.is_some_and(|b| b + 1 == i);
        let whole = last.is_some_and(|l| l.at + l.ticks == here.at);
        let auto = near
            && whole
            && last.is_some_and(|l| l.tuplet == here.tuplet)
            && (here.tuplet.is_some() || !parts(here.at, here));
        let apart = last.is_none_or(|l| l.mode == "no" || l.mode == "end" || !l.beams());
        // Über Pausen führt ein Balken nur, wenn die Datei es verlangt.
        let over = before.is_some_and(|b| {
            let mut between = all[b + 1..i].iter();
            between.all(|r| r.mode == "mid" && r.beams())
        });
        out.push(
            here.beams()
                && !here.rest
                && !apart
                && match &*here.mode {
                    "begin" | "no" => false,
                    "mid" | "end" | "begin16" | "begin32" => over,
                    _ => auto || !near && over,
                },
        );
        if !here.rest {
            before = Some(i);
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    fn groups(meter: (i64, i64), values: &[i64]) -> String {
        let mut at = 0;
        let all: Vec<Short> = values
            .iter()
            .map(|v| {
                let own = Short {
                    at,
                    ticks: 4 * BEAT / v.abs(),
                    value: 1. / v.abs() as f64,
                    rest: *v < 0,
                    tuplet: None,
                    mode: String::new(),
                };
                at += own.ticks;
                own
            })
            .collect();
        let own = joined(meter, &all).into_iter();
        own.map(|j| if j { '-' } else { '|' }).collect()
    }
    /// Erwartet ist, was MuseScore 4.7.8 für dieselben Takte schreibt.
    #[test]
    fn default_beams_follow_musescore() {
        for (meter, values, wanted) in [
            ((4, 4), vec![8; 8], "|---|---"),
            ((4, 4), vec![8, 8, 8, 16, 16, 8, 8, 8, 8], "|-|--|---"),
            ((4, 4), vec![8, -8, 8, 8, 8, 8, 8, 8], "|||-|---"),
            ((3, 4), vec![8; 6], "|-|-|-"),
            ((2, 2), vec![8, 8, 16, 16, 8, 8, 8, 8, 8], "|-|--|---"),
            ((6, 8), vec![8; 6], "|--|--"),
            ((5, 8), vec![8; 5], "|--|-"),
            ((7, 8), vec![8; 7], "|--|-|-"),
            ((5, 4), vec![8; 10], "|-----|---"),
            ((4, 8), vec![8; 4], "|---"),
        ] {
            assert_eq!(groups(meter, &values), wanted, "{meter:?} {values:?}");
        }
    }
}
