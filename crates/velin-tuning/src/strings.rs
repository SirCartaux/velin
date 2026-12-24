//! Verteilung klingender Töne auf Saiten.

/// Saite und Bund je Ton, `None` ohne Platz. `open` nennt die leeren Saiten
/// ab Saite 1, jeder Ton darf eine Saite wünschen. Auf einer Saite klingt nur
/// ein Ton.
#[must_use]
pub fn places(open: &[u8], frets: u8, notes: &[(u8, Option<usize>)]) -> Vec<Option<(usize, u8)>> {
    let found = arranged(open, frets, notes);
    let kept = |f: &[Option<(usize, u8)>]| {
        let mut all = f.iter().zip(notes);
        all.all(|(place, (_, wish))| wish.is_none() || place.map(|p| p.0) == *wish)
    };
    if notes.len() < 2 || kept(&found) {
        return found;
    }
    // Ein Wunsch ist nicht mehr erfüllbar, etwa nach dem Umstimmen. Dann
    // zählt der bequemere Griff.
    let free: Vec<_> = notes.iter().map(|n| (n.0, None)).collect();
    let free = arranged(open, frets, &free);
    let effort = |f: &[Option<(usize, u8)>]| {
        let gone = f.iter().filter(|p| p.is_none()).count();
        (gone, span(f).max(4))
    };
    if effort(&free) < effort(&found) {
        free
    } else {
        found
    }
}
/// Abstand zwischen tiefstem und höchstem gegriffenen Bund.
fn span(places: &[Option<(usize, u8)>]) -> u8 {
    let pressed = || places.iter().flatten().map(|p| p.1).filter(|f| *f > 0);
    pressed().max().unwrap_or(0) - pressed().min().unwrap_or(0)
}
fn arranged(open: &[u8], frets: u8, notes: &[(u8, Option<usize>)]) -> Vec<Option<(usize, u8)>> {
    let fret = |string: usize, midi: u8| {
        let own = midi.checked_sub(*open.get(string)?)?;
        (own <= frets).then_some(own)
    };
    let mut found = vec![None; notes.len()];
    let mut taken = vec![false; open.len()];
    for (place, &(midi, wish)) in found.iter_mut().zip(notes) {
        if let Some(string) = wish
            && let Some(own) = fret(string, midi)
            && !taken[string]
        {
            taken[string] = true;
            *place = Some((string, own));
        }
    }
    let mut open_notes: Vec<_> = (0..notes.len()).filter(|&i| found[i].is_none()).collect();
    open_notes.sort_by_key(|&i| std::cmp::Reverse(notes[i].0));
    let mut best = (usize::MAX, vec![None; open_notes.len()]);
    let mut own = vec![None; open_notes.len()];
    let ways = |i: usize| -> Vec<(usize, u8)> {
        let all = (0..open.len()).filter(|&s| !taken[s]);
        all.filter_map(|s| Some((s, fret(s, notes[open_notes[i]].0)?)))
            .collect()
    };
    let ways: Vec<_> = (0..open_notes.len()).map(ways).collect();
    search(&ways, 0, 0, &mut own, &mut best);
    for (&i, place) in open_notes.iter().zip(best.1) {
        found[i] = place;
    }
    found
}
/// Tiefe Bünde zuerst. Ein Ton ohne Saite ist schlechter als jeder Bund.
fn search(
    ways: &[Vec<(usize, u8)>],
    at: usize,
    cost: usize,
    own: &mut Vec<Option<(usize, u8)>>,
    best: &mut (usize, Vec<Option<(usize, u8)>>),
) {
    if cost >= best.0 {
        return;
    }
    if at == ways.len() {
        // Ein Griff über mehr als vier Bünde ist kaum erreichbar.
        let cost = cost + 8 * usize::from(span(own).saturating_sub(3));
        if cost < best.0 {
            *best = (cost, own.clone());
        }
        return;
    }
    for &(string, fret) in &ways[at] {
        if own[..at].iter().flatten().any(|p| p.0 == string) {
            continue;
        }
        own[at] = Some((string, fret));
        search(ways, at + 1, cost + usize::from(fret), own, best);
    }
    own[at] = None;
    search(ways, at + 1, cost + 1000, own, best);
}

#[cfg(test)]
mod tests {
    use super::places;
    const GUITAR: [u8; 6] = [64, 59, 55, 50, 45, 40];
    #[test]
    fn chords_use_low_frets_and_own_strings() {
        let free = |notes: &[u8]| -> Vec<_> {
            let notes: Vec<_> = notes.iter().map(|n| (*n, None)).collect();
            let found = places(&GUITAR, 20, &notes);
            found.into_iter().map(|p| p.unwrap()).collect()
        };
        assert_eq!(free(&[64]), [(0, 0)]);
        // Offener C-Dur- und G-Dur-Griff.
        assert_eq!(
            free(&[48, 52, 55, 60, 64]),
            [(4, 3), (3, 2), (2, 0), (1, 1), (0, 0)]
        );
        assert_eq!(free(&[43, 47, 50, 55, 59, 67]).last(), Some(&(0, 3)));
        // Ein Wunsch hat Vorrang, solange der Ton dort liegt.
        assert_eq!(places(&GUITAR, 20, &[(64, Some(1))]), [Some((1, 5))]);
        assert_eq!(places(&GUITAR, 20, &[(41, Some(1))]), [Some((5, 1))]);
        // Ein unerfüllbarer Wunsch zieht den Griff nicht auseinander.
        let capo = GUITAR.map(|o| o + 1);
        let old = [(60, Some(1)), (55, Some(2)), (52, Some(3))];
        assert_eq!(
            places(&capo, 20, &old),
            [Some((1, 0)), Some((3, 4)), Some((4, 6))]
        );
        // Zu tief, und sieben Töne auf sechs Saiten.
        assert_eq!(places(&GUITAR, 20, &[(39, None)]), [None]);
        let many: Vec<_> = (60..67).map(|n| (n, None)).collect();
        assert_eq!(places(&GUITAR, 20, &many).iter().flatten().count(), 6);
    }
}
