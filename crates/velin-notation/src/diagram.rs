//! Griffbilder für Saiteninstrumente: Text, Vorschläge und Versetzen. Alle
//! Saiten zählen hier von der tiefsten zur höchsten, wie im Bild von links.

use crate::shapes::{SHAPES, TUNED};

/// Meiste Bünde, die ein Bild zeigt.
const TALL: u8 = 6;

/// Ein Griff, wie ihn ein Bild zeigt.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Grip {
    /// Bund je Saite, 0 für die leere, `None` für die gedämpfte.
    pub strings: Vec<Option<u8>>,
    /// Oberster gezeigter Bund, sofern er nicht aus dem Griff folgt.
    pub from: Option<u8>,
    /// Bünde, über die ein Finger quer liegt.
    pub barres: Vec<u8>,
    /// Finger 1 bis 4 je Saite, 5 für den Daumen, 0 ohne Angabe.
    pub fingers: Vec<u8>,
}
/// Bund einer Saite als Text.
fn name(fret: Option<u8>) -> String {
    fret.map_or_else(|| "x".to_owned(), |f| f.to_string())
}
impl Grip {
    /// Liest etwa `x32010` oder `x-10-12-12-11-x ab 10 barré 10 finger 013421`.
    ///
    /// # Errors
    ///
    /// Liefert eine Beschreibung bei unlesbaren Angaben.
    pub fn parse(text: &str) -> Result<Self, &'static str> {
        const FORM: &str = "Ein Griff nennt je Saite von tief nach hoch den Bund, 0 oder x, etwa x32010 oder x-10-12-12-11-x.";
        let lower = text.to_lowercase();
        let mut words = lower.split_whitespace();
        let own = words.next().ok_or(FORM)?;
        let one = |part: &str| match part {
            "x" => Ok(None),
            "o" => Ok(Some(0)),
            _ => part.parse().map(Some).map_err(|_| FORM),
        };
        let strings = if own.contains('-') {
            own.split('-').map(one).collect::<Result<Vec<_>, _>>()?
        } else {
            let mut buffer = [0; 4];
            own.chars()
                .map(|c| one(c.encode_utf8(&mut buffer)))
                .collect::<Result<Vec<_>, _>>()?
        };
        if !(3..=12).contains(&strings.len()) || strings.iter().flatten().any(|f| *f > 36) {
            return Err(FORM);
        }
        let mut grip = Self {
            fingers: vec![0; strings.len()],
            strings,
            from: None,
            barres: Vec::new(),
        };
        while let Some(word) = words.next() {
            let value = words
                .next()
                .ok_or("Hinter ab, barré und finger fehlt die Angabe.")?;
            match word {
                "ab" => {
                    let fret = value.parse().ok().filter(|f| (1..=36).contains(f));
                    grip.from = Some(fret.ok_or("Der Startbund ist eine Zahl ab 1.")?);
                }
                "barré" | "barre" => {
                    for part in value.split('+') {
                        let fret: Option<u8> = part.parse().ok();
                        let fret = fret.filter(|f| *f > 0 && grip.strings.contains(&Some(*f)));
                        let fret = fret.ok_or("Der Barré liegt an einem gegriffenen Bund.")?;
                        if !grip.barres.contains(&fret) {
                            grip.barres.push(fret);
                        }
                    }
                    grip.barres.sort_unstable();
                }
                "finger" => {
                    let own = value.chars().map(|c| match c {
                        '0' | 'x' | '-' => Some(0),
                        't' => Some(5),
                        '1'..='4' => c.to_digit(10).map(|d| d as u8),
                        _ => None,
                    });
                    let own: Option<Vec<u8>> = own.collect();
                    let own = own.filter(|o| o.len() == grip.strings.len());
                    grip.fingers = own.ok_or(
                        "Die Finger stehen je Saite als 1 bis 4, T oder 0, etwa finger 032010.",
                    )?;
                }
                _ => return Err("Möglich sind ab, barré und finger."),
            }
        }
        let highest = grip.strings.iter().flatten().max().copied().unwrap_or(0);
        if grip
            .from
            .is_some_and(|f| grip.strings.iter().flatten().any(|&own| own > 0 && own < f))
        {
            return Err("Der Startbund liegt über einem gegriffenen Bund.");
        }
        if highest >= grip.start() + TALL {
            return Err("Dieser Griff spannt mehr als sechs Bünde.");
        }
        Ok(grip)
    }
    /// Schreibweise, aus der derselbe Griff wieder entsteht.
    #[must_use]
    pub fn text(&self) -> String {
        let wide = self.strings.iter().flatten().any(|f| *f > 9);
        let own: Vec<_> = self.strings.iter().map(|f| name(*f)).collect();
        let mut text = own.join(if wide { "-" } else { "" });
        if let Some(from) = self.from {
            text += &format!(" ab {from}");
        }
        if !self.barres.is_empty() {
            let own: Vec<_> = self.barres.iter().map(u8::to_string).collect();
            text += &format!(" barré {}", own.join("+"));
        }
        if self.fingers.iter().any(|f| *f > 0) {
            let own = self.fingers.iter();
            let own = own.map(|f| if *f == 5 { 'T' } else { (b'0' + f) as char });
            text += &format!(" finger {}", own.collect::<String>());
        }
        text
    }
    /// Oberster gezeigter Bund.
    #[must_use]
    pub fn start(&self) -> u8 {
        let own = || self.strings.iter().flatten().filter(|f| **f > 0);
        let highest = own().max().copied().unwrap_or(0);
        self.from.unwrap_or_else(|| match highest {
            0..=4 => 1,
            _ => own().min().copied().unwrap_or(1),
        })
    }
    /// Anzahl der gezeigten Bünde.
    #[must_use]
    pub fn rows(&self) -> u8 {
        let highest = self.strings.iter().flatten().max().copied().unwrap_or(0);
        (highest + 1).saturating_sub(self.start()).max(4)
    }
    /// Erste und letzte Saite eines Barrés.
    #[must_use]
    pub fn reach(&self, barre: u8) -> Option<(usize, usize)> {
        let first = self.strings.iter().position(|f| *f == Some(barre))?;
        let last = self.strings.iter().rposition(|f| *f == Some(barre))?;
        if last > first {
            return Some((first, last));
        }
        let over = |f: &Option<u8>| f.is_some_and(|f| f >= barre);
        Some((first, self.strings.iter().rposition(over)?))
    }
    /// Klingende Töne auf Saiten mit diesen leeren Tönen.
    #[must_use]
    pub fn keys(&self, open: &[u8]) -> Vec<u8> {
        let own = self.strings.iter().zip(open);
        own.filter_map(|(f, o)| Some(o + (*f)?)).collect()
    }
    /// Derselbe Griff um Halbtöne versetzt. Leere Saiten werden zum Barré.
    #[must_use]
    pub fn moved(&self, by: i8, frets: u8) -> Option<Self> {
        let shifted = |by: i8| -> Option<Self> {
            let mut own = self.clone();
            for fret in own.strings.iter_mut().flatten() {
                *fret = fret.checked_add_signed(by).filter(|f| *f <= frets)?;
            }
            own.from = None;
            own.barres.retain_mut(|b| {
                *b = b.saturating_add_signed(by);
                *b > 0
            });
            let numbered = self.fingers.iter().any(|f| *f > 0);
            let open = |g: &Self| g.strings.contains(&Some(0));
            if open(self) != open(&own) {
                // Mit den leeren Saiten ändert sich, was die Hand greift.
                own.settle();
                if !numbered {
                    own.fingers.fill(0);
                }
            }
            Some(own)
        };
        [by, by - 12, by + 12].into_iter().find_map(shifted)
    }
    /// Bestimmt Barré und Finger aus den Bünden.
    pub fn settle(&mut self) {
        self.hold();
    }
    /// Legt die Finger auf und nennt, wie viele es braucht.
    fn hold(&mut self) -> usize {
        self.barres.clear();
        let pressed = |f: &Option<u8>| f.filter(|f| *f > 0);
        let count = self.strings.iter().filter_map(pressed).count();
        if let Some(lowest) = self.strings.iter().filter_map(pressed).min()
            && self.can_lie(lowest)
            && (count > 4 || count == 4 && !self.strings.contains(&Some(0)))
        {
            self.barres.push(lowest);
        }
        let barre = self.barres.first().copied();
        let own = self.strings.iter().enumerate();
        let own = own.filter_map(|(i, f)| Some((pressed(f)?, i..=i)));
        let mut groups: Vec<_> = own.filter(|g| Some(g.0) != barre).collect();
        groups.sort_by_key(|g| (g.0, *g.1.start()));
        let first = usize::from(barre.is_some());
        // Reichen vier Finger nicht, deckt einer der oberen Nachbarsaiten mit.
        while first + groups.len() > 4 {
            let beside = |k: &usize| {
                let (a, b) = (&groups[k - 1], &groups[*k]);
                a.0 == b.0 && a.1.end() + 1 == *b.1.start()
            };
            let Some(k) = (1..groups.len()).rev().find(beside) else {
                break;
            };
            let more = groups.remove(k);
            groups[k - 1].1 = *groups[k - 1].1.start()..=*more.1.end();
        }
        self.fingers = vec![0; self.strings.len()];
        for (rank, (fret, strings)) in (first + 1..).zip(&groups) {
            for i in strings.clone() {
                self.fingers[i] = rank.min(4) as u8;
            }
            let whole = self.strings.iter().filter(|f| **f == Some(*fret)).count();
            if strings.end() > strings.start() && whole == strings.clone().count() {
                self.barres.push(*fret);
            }
        }
        self.barres.sort_unstable();
        for (own, fret) in self.fingers.iter_mut().zip(&self.strings) {
            if barre.is_some() && *fret == barre {
                *own = 1;
            }
        }
        first + groups.len()
    }
    /// Ob ein Finger diesen Bund über mehrere Saiten drücken kann.
    fn can_lie(&self, fret: u8) -> bool {
        let first = self.strings.iter().position(|f| *f == Some(fret));
        let last = self.strings.iter().rposition(|f| *f == Some(fret));
        let (Some(first), Some(last)) = (first, last) else {
            return false;
        };
        let own = &self.strings[first..=last];
        last > first && own.iter().all(|f| f.is_some_and(|f| f >= fret))
    }
    /// Bewertung als Vorschlag, kleiner ist besser. `None` ist nicht greifbar.
    fn cost(&mut self, lost: usize) -> Option<u32> {
        let fingers = self.hold();
        let held: Vec<u8> = self.strings.iter().flatten().copied().collect();
        let held: Vec<u8> = held.into_iter().filter(|f| *f > 0).collect();
        let lowest = held.iter().min().copied().unwrap_or(1);
        let span = held.iter().max().map_or(0, |h| h - lowest);
        if fingers > 4 {
            return None;
        }
        // Saiten unter dem Zeigefinger und solche, die ein anderer mitdeckt.
        let flat = match self.barres.first() {
            Some(b) if *b == lowest && self.can_lie(lowest) => {
                held.iter().filter(|f| *f == b).count() - 1
            }
            _ => 0,
        };
        let half = held.len() - flat - fingers;
        let low = self.strings.iter().take_while(|f| f.is_none()).count();
        let mute = self.strings.iter().filter(|f| f.is_none()).count() - low;
        // Leere Saiten gehören in die ersten drei Bünde.
        let far = held.iter().any(|f| *f > 3);
        let open = self.strings.iter().filter(|f| **f == Some(0)).count();
        Some(
            10 * u32::from(lowest - 1)
                + 30 * (usize::from(flat > 0) + half) as u32
                + 10 * low as u32
                + 40 * mute as u32
                + 7 * u32::from(span)
                + 4 * fingers as u32
                + if far { 35 * open as u32 } else { 0 }
                + 20 * lost as u32,
        )
    }
}

/// Greifbare Griffe für Tonklassen, die üblichsten zuerst. `tones` nennt zu
/// jeder, ob sie unverzichtbar ist, `bass` die des tiefsten Tons.
#[must_use]
pub fn grips(open: &[u8], frets: u8, tones: &[(u8, bool)], bass: u8) -> Vec<Grip> {
    const MOST: usize = 48;
    // Eine Ukulele hat ihre tiefste Saite nicht außen, dort zählt kein Bass.
    let rising = open.windows(2).all(|w| w[0] < w[1]);
    let few = if open.len() > 4 { 4 } else { open.len() };
    let mut found: Vec<(u32, Grip)> = Vec::new();
    for from in 1..=frets.min(12) {
        let choices: Vec<Vec<Option<u8>>> = open
            .iter()
            .map(|own| {
                let fits = |f: &u8| tones.iter().any(|t| t.0 == (own + f) % 12);
                let held = (from..from + 4).filter(|f| *f <= frets);
                let all = std::iter::once(0).chain(held).filter(fits);
                all.map(Some).chain([None]).collect()
            })
            .collect();
        let mut at = vec![0; open.len()];
        loop {
            let own: Vec<_> = at.iter().zip(&choices).map(|(i, c)| c[*i]).collect();
            if let Some(entry) = judge(own, open, tones, (bass, rising, few, from)) {
                found.push(entry);
            }
            let Some(next) = (0..at.len()).find(|&i| at[i] + 1 < choices[i].len()) else {
                break;
            };
            at[next] += 1;
            at[..next].fill(0);
        }
    }
    found.extend(shaped(open, frets, tones, bass));
    found.sort_by_cached_key(|f| (f.0, f.1.text()));
    let mut known = std::collections::HashSet::new();
    found.retain(|f| known.insert(f.1.strings.clone()));
    found.truncate(MOST);
    found.into_iter().map(|f| f.1).collect()
}
/// Gebräuchliche Formen, die in einer Lage genau diese Töne greifen.
fn shaped(open: &[u8], frets: u8, tones: &[(u8, bool)], bass: u8) -> Vec<(u32, Grip)> {
    /// So viel besser als ein gleich schwerer errechneter Griff.
    const KNOWN: u32 = 12;
    const SMALL: u32 = 80;
    if !open.windows(2).map(|w| w[1].wrapping_sub(w[0])).eq(TUNED) {
        return Vec::new();
    }
    // Nur ohne eigenen Basston darf ein anderer unten liegen.
    let free = tones.first().is_some_and(|t| t.0 == bass);
    let mut found = Vec::new();
    for shape in SHAPES {
        let strings = shape
            .bytes()
            .map(|c| c.checked_sub(b'0').filter(|f| *f < 10));
        let shape: Vec<Option<u8>> = strings.collect();
        for by in 0..=12 {
            let own: Vec<_> = shape.iter().map(|f| f.map(|f| f + by)).collect();
            if own.iter().flatten().any(|f| *f > frets) {
                break;
            }
            let keys = own
                .iter()
                .zip(open)
                .filter_map(|(f, o)| Some((o + (*f)?) % 12));
            let keys: Vec<_> = keys.collect();
            let fits = keys.iter().all(|k| tones.iter().any(|t| t.0 == *k));
            let lost: Vec<_> = tones.iter().filter(|t| !keys.contains(&t.0)).collect();
            let turned = keys.first() != Some(&bass);
            if !fits || lost.iter().any(|t| t.1) || turned && !free {
                continue;
            }
            let mut grip = Grip {
                strings: own,
                ..Grip::default()
            };
            if let Some(cost) = grip.cost(lost.len()) {
                // Ein Powerchord lässt die hohen Saiten mit Absicht aus.
                let after = grip.strings.iter().rev().take_while(|f| f.is_none());
                let spare = if tones.len() == 2 {
                    35 * after.count() as u32
                } else {
                    0
                };
                let cost = cost - spare;
                let turned = if turned { TURNED } else { 0 };
                // Kleine Dreiklänge begleiten nur, wenn man sie sucht.
                let small = if keys.len() < 4 && tones.len() > 2 {
                    SMALL
                } else {
                    0
                };
                found.push(((cost + turned + small).saturating_sub(KNOWN), grip));
            }
        }
    }
    found
}
/// Aufschlag für einen anderen Akkordton im Bass.
const TURNED: u32 = 90;
fn judge(
    strings: Vec<Option<u8>>,
    open: &[u8],
    tones: &[(u8, bool)],
    (bass, rising, few, from): (u8, bool, usize, u8),
) -> Option<(u32, Grip)> {
    let first = strings.iter().position(Option::is_some)?;
    let last = strings.iter().rposition(Option::is_some)?;
    let count = strings.iter().flatten().count();
    if count < few || count != last - first + 1 {
        return None;
    }
    // Jeder Griff zählt nur in dem Fenster, in dem er beginnt.
    let lowest = strings.iter().flatten().filter(|f| **f > 0).min();
    if lowest.copied().unwrap_or(1) != from {
        return None;
    }
    let pitch = |i: usize| (open[i] + strings[i].unwrap_or(0)) % 12;
    let turned = rising && pitch(first) != bass;
    // Ein eigener Basston gehört wirklich nach unten.
    if turned && tones.first().is_none_or(|t| t.0 != bass) {
        return None;
    }
    let there = |tone: u8| (first..=last).any(|i| pitch(i) == tone);
    let lost: Vec<_> = tones.iter().filter(|t| !there(t.0)).collect();
    if lost.iter().any(|t| t.1) {
        return None;
    }
    let mut grip = Grip {
        strings,
        ..Grip::default()
    };
    let turned = if turned { TURNED } else { 0 };
    Some((grip.cost(lost.len())? + turned, grip))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ChordSymbol;
    const GUITAR: [u8; 6] = [40, 45, 50, 55, 59, 64];

    fn best(text: &str, open: &[u8]) -> String {
        let (tones, bass) = ChordSymbol::parse(text).classes().unwrap();
        let own = grips(open, 20, &tones, bass);
        own[0].text().split(' ').next().unwrap().to_owned()
    }
    #[test]
    fn familiar_chords_get_their_familiar_grips() {
        for (chord, grip) in [
            ("C", "x32010"),
            ("D", "xx0232"),
            ("E", "022100"),
            ("F", "133211"),
            ("G", "320003"),
            ("A", "x02220"),
            ("Am", "x02210"),
            ("Dm", "xx0231"),
            ("Em", "022000"),
            ("Bm", "x13321"),
            ("Hm", "x24432"),
            ("F#m", "244222"),
            ("E7", "020100"),
            ("G7", "320001"),
            ("D7", "xx0212"),
            ("C7", "x32310"),
        ] {
            assert_eq!(best(chord, &GUITAR), grip, "{chord}");
        }
        assert_eq!(best("C", &[67, 60, 64, 69]), "0003");
        assert_eq!(best("G", &[67, 60, 64, 69]), "0232");
    }
    #[test]
    fn text_keeps_every_detail() {
        for text in [
            "x32010",
            "x32010 finger 032010",
            "133211 barré 1 finger 134211",
            "x-10-12-12-12-10 ab 9 barré 10+12 finger 013331",
            "xx0232 ab 2",
        ] {
            assert_eq!(Grip::parse(text).unwrap().text(), text);
        }
        for text in [
            "",
            "x3",
            "x3201y",
            "x32010 barré 5",
            "1-2-3-9-0-0",
            "x32010 ab 3",
        ] {
            assert!(Grip::parse(text).is_err(), "{text}");
        }
        let own = Grip::parse("x-10-12-12-12-10").unwrap();
        assert_eq!((own.start(), own.rows()), (10, 4));
    }
    #[test]
    fn moved_grips_sound_the_same_distance_apart() {
        let grip = Grip::parse("x32010 finger 032010").unwrap();
        for by in [-2, 1, 2, 5] {
            let own = grip.moved(by, 20).unwrap();
            let way = |g: &Grip| g.keys(&GUITAR);
            let far = i16::from(way(&own)[0]) - i16::from(way(&grip)[0]);
            assert_eq!(far.rem_euclid(12), i16::from(by).rem_euclid(12));
            assert!(!own.barres.is_empty());
        }
        let own = grip.moved(2, 20).unwrap();
        assert_eq!(own.text(), "x54232 barré 2 finger 043121");
    }
    /// Akkordarten, zu denen es Griffe geben muss.
    const KINDS: &[&str] = &[
        "", "m", "5", "6", "m6", "7", "maj7", "m7", "m(maj7)", "sus4", "sus2", "7sus4", "9", "m9",
        "maj9", "add9", "7b9", "7#9", "7#5", "7b5", "13", "m11", "6/9", "dim", "dim7", "m7b5",
        "aug",
    ];

    /// Jeder übliche Akkord hat auf jedem Grundton viele verschiedene Griffe,
    /// und jeder davon klingt nach genau diesem Akkord.
    #[test]
    fn every_chord_has_many_true_grips() {
        let mut few = Vec::new();
        for root in [
            "C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "B", "H",
        ] {
            for kind in KINDS {
                let name = format!("{root}{kind}");
                let Some((tones, bass)) = ChordSymbol::parse(&name).classes() else {
                    few.push(format!("{name}: nicht lesbar"));
                    continue;
                };
                let all = grips(&GUITAR, 20, &tones, bass);
                let least = if *kind == "5" { 5 } else { 12 };
                if all.len() < least {
                    few.push(format!("{name}: {}", all.len()));
                }
                for grip in &all {
                    let keys = grip.keys(&GUITAR);
                    assert!(
                        keys.iter().all(|k| tones.iter().any(|t| t.0 == k % 12)),
                        "{name}: {}",
                        grip.text()
                    );
                    assert!(Grip::parse(&grip.text()).is_ok(), "{name}: {}", grip.text());
                }
            }
        }
        assert!(few.is_empty(), "{few:#?}");
    }
    /// Die Formen der Sammlung sind richtig geschrieben und greifbar.
    #[test]
    fn every_known_shape_can_be_held() {
        let mut seen = std::collections::HashSet::new();
        let mut hard = Vec::new();
        for shape in SHAPES {
            let mut grip = Grip::parse(shape).unwrap();
            assert_eq!(grip.strings.len(), 6, "{shape}");
            assert!(grip.strings.iter().flatten().count() > 1, "{shape}");
            // Weiter oben ersetzt der Zeigefinger den Sattel.
            let mut higher = grip.moved(3, 20).unwrap();
            if grip.cost(0).is_none() && higher.cost(0).is_none() {
                hard.push(shape);
            }
            assert!(seen.insert(shape), "{shape} steht doppelt da");
        }
        assert!(hard.is_empty(), "{hard:?}");
    }
    #[test]
    fn usual_grips_come_first() {
        for (name, first) in [
            ("C", "x32010"),
            ("G", "320003"),
            ("D", "xx0232"),
            ("Am", "x02210"),
            ("Em", "022000"),
            ("F", "133211"),
            ("Hm", "x24432"),
            ("E7", "020100"),
            ("Dm7", "xx0211"),
            ("D/F#", "200232"),
            ("G/H", "x20003"),
            ("E5", "022xxx"),
        ] {
            assert_eq!(best(name, &GUITAR), first, "{name}");
        }
    }
}
