//! Notenköpfe nach Stufe oder Name und der Umfang einer Stimme.
use super::lens::Lens;
use super::*;
use velin_layout::Face;

/// Drei Zeichen ab dem ersten Kopf mit Buchstaben, in der Reihenfolge der
/// Schrift: As, A, Ais, B, H als B, …, zuletzt H und His.
fn letter(step: usize, alter: i64) -> Option<Face> {
    // Im Deutschen heißt die siebte Stufe H und erniedrigt B.
    let index = match (step, alter) {
        (6, -1) => 4,
        (6, 0) => 21,
        (6, 1) => 22,
        (_, -1..=1) => {
            let first = [6, 9, 12, 15, 18, 0][step.min(5)];
            u32::try_from(first + alter + 1).ok()?
        }
        _ => return None,
    };
    let own = |base: u32| char::from_u32(base + index);
    Some(Face::Printed([own(0xe168)?, own(0xe17f)?, own(0xe196)?]))
}
/// Form nach der Stufe über Do: Dreieck, Mond, Raute, halbes Dreieck, rund,
/// Quadrat und Fächer.
fn shape(degree: usize, up: bool) -> Option<Face> {
    let white = match (degree, up) {
        (0, _) => 0xe1ba,
        (1, _) => 0xe1bc,
        (2, _) => 0xe1b8,
        (3, true) => 0xe1b4,
        (3, false) => 0xe1b6,
        (4, _) => 0xe1b0,
        (5, _) => 0xe1b2,
        _ => 0xe1be,
    };
    let [white, black] = [white, white + 1].map(char::from_u32);
    Some(Face::Printed([white?, white?, black?]))
}
/// Kopf eines gezeigten Tons. `kind` ist 1 für Formen, 2 für
/// Buchstaben und 3 für mensurale Köpfe,
/// `fifths` die gezeigte Vorzeichnung.
pub(super) fn face(kind: i64, pitch: WrittenPitch, fifths: i8, up: bool) -> Option<Face> {
    let step = pitch.step() as usize;
    match kind {
        // Jede Quinte rückt Do um vier Stufen weiter.
        1 => shape(
            (step + 7 - (4 * i32::from(fifths)).rem_euclid(7) as usize) % 7,
            up,
        ),
        2 => letter(step, pitch.alteration().numerator()),
        3 => Some(Face::Mensural),
        _ => None,
    }
}
/// Tiefster und höchster Ton je gezeigtem Instrument, auf Wunsch nur in
/// einem Zeitraum.
pub(super) fn ambitus(
    doc: &Document,
    lens: &Lens,
    from: usize,
    to: Option<usize>,
) -> Result<Value> {
    let score = &doc.scores[0];
    let grid = TickGrid::new(score)?;
    let to = to.unwrap_or(grid.end());
    let shown = lens.staves(score);
    let mut found = Vec::new();
    for (index, part) in score.instruments.iter().enumerate() {
        let mut edges: Option<[(Rational64, WrittenPitch); 2]> = None;
        for &staff in &shown {
            if score.instrument_at(staff).map(Instrument::id) != Some(part.id())
                || part.kit.is_some()
            {
                continue;
            }
            let line = score
                .staff_at(staff)
                .ok_or("Diese Notenzeile gibt es nicht.")?;
            for (bar, measure) in line.measures.iter().enumerate() {
                let concert = ensemble::concert(score, staff, bar);
                for event in measure.voices.voices.iter().flatten() {
                    let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                    let EventKind::Chord { heads } = &event.kind else {
                        continue;
                    };
                    for head in heads.iter().filter(|_| (from..to).contains(&at)) {
                        let pitch = match lens.written {
                            true => head.written,
                            false => concert.show(head.written)?,
                        };
                        let own = (head.sounding.semitones(), pitch);
                        let [low, high] = edges.get_or_insert([own, own]);
                        if own.0 < low.0 {
                            *low = own;
                        }
                        if own.0 > high.0 {
                            *high = own;
                        }
                    }
                }
            }
        }
        if let Some([low, high]) = edges {
            let whole = |n: Rational64| n.numerator().div_euclid(n.denominator());
            found.push(json!({
                "index": index, "name": part.long_name,
                "low": velin_notation::pitch_name(low.1), "high": velin_notation::pitch_name(high.1),
                "from": whole(low.0), "to": whole(high.0)
            }));
        }
    }
    Ok(json!({"ambitus": found}))
}
