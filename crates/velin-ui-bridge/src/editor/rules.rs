//! Linienzahl, Abstand und Art der Notenzeilen, auch erst ab einem Takt.
//! Tonhöhen und Zeitraster bleiben dabei unberührt.
use super::*;
use velin_command::SetEnsembleCommand;
use velin_layout::Rule;
use velin_model::{StaffType, StaffTypeChange};

#[derive(Deserialize)]
pub(super) struct Wish {
    staff: usize,
    slot: usize,
    /// Letzte Stelle des Bereichs, sonst gilt der Wunsch bis zum nächsten
    /// Wechsel.
    last: Option<usize>,
    lines: Option<u8>,
    /// Abstand der Linien in Prozent.
    spacing: Option<u8>,
    /// Hälse und Pausen in einer Tabulatur.
    rhythm: Option<bool>,
}

pub(super) fn rule(own: StaffType) -> Rule {
    Rule {
        lines: own.line_count(),
        gap: own.spacing(),
        tab: (own.family() == StaffFamily::Tab).then_some(own.rhythm()),
    }
}
/// Linien einer Zeile in einem Takt. Rhythmische Schrägstriche zeigen ihre
/// Werte auch in einer Tabulatur, die sonst nur Bünde nennt.
pub(super) fn here(staff: &Staff, bar: usize) -> Rule {
    let mut own = rule(staff.type_at(bar));
    if own.tab == Some(false) && staff.source.is_none() {
        let voices = staff.measures.get(bar).map(|m| m.voices.voices.iter());
        let rhythm = |e: &velin_model::Event| e.look.slash == velin_model::SlashLook::Rhythm;
        own.tab = Some(voices.is_some_and(|mut v| v.any(|v| v.iter().any(rhythm))));
    }
    own
}
/// Linien je Takt und gezeigter Zeile, leer solange alle fünf haben.
pub(super) fn read(score: &Score, shown: &[usize], bars: &mut [velin_layout::Bar]) {
    let staves = score.staves().enumerate();
    let staves: Vec<_> = staves.filter(|(i, _)| shown.contains(i)).collect();
    let usual =
        |(_, s): &(usize, &Staff)| s.type_track.is_empty() && rule(s.staff_type) == Rule::default();
    if staves.iter().all(usual) {
        return;
    }
    for (i, bar) in bars.iter_mut().enumerate() {
        bar.rules = staves.iter().map(|(_, s)| here(s, i)).collect();
    }
}
/// Setzt die Spur einer Zeile aus dem Typ jedes Takts neu zusammen.
fn rebuild(staff: &mut Staff, types: &[StaffType]) {
    staff.staff_type = types[0];
    let bars = types.windows(2).zip(staff.measures.iter().skip(1));
    let changes = bars.filter(|(pair, _)| pair[0] != pair[1]);
    let track = changes.map(|(pair, measure)| StaffTypeChange {
        measure_id: measure.measure_id,
        staff_type: pair[1],
    });
    staff.type_track = track.collect();
}
pub(super) fn apply(session: &mut DocumentSession, wish: &Wish) -> Result<()> {
    let document = session.document();
    let score = &document.scores[0];
    let grid = TickGrid::new(score)?;
    let first = grid.locate(wish.slot.min(grid.end() - 1))?.0;
    let staff = score
        .staff_at(wish.staff)
        .ok_or("Diese Notenzeile gibt es nicht.")?;
    let id = staff.id();
    let mut types: Vec<_> = (0..score.measures.len())
        .map(|bar| staff.type_at(bar))
        .collect();
    let old = types[first];
    if old.family() == StaffFamily::Tab && wish.lines.is_some() {
        return Err(
            "Eine Tabulatur hat eine Linie je Saite. Die Saiten stehen unter „Saiten“.".into(),
        );
    }
    let lines = wish.lines.unwrap_or(old.line_count());
    if !(1..=10).contains(&lines) {
        return Err("Eine Zeile hat 1 bis 10 Linien.".into());
    }
    let spacing = wish.spacing.unwrap_or(old.spacing());
    let new = StaffType::new(old.family(), lines)?
        .styled(spacing, wish.rhythm.unwrap_or(old.rhythm()))
        .map_err(|_| "Der Abstand liegt zwischen 50 und 250 Prozent.")?;
    let last = match wish.last {
        Some(slot) => grid.locate(slot.min(grid.end() - 1))?.0,
        None => {
            let same = types[first..].iter().take_while(|t| **t == old).count();
            first + same - 1
        }
    };
    if last < first {
        return Err("Der Bereich endet vor seinem Anfang.".into());
    }
    types[first..=last].fill(new);
    let mut all = SetEnsembleCommand::current(document, score.id()).ok_or("Partitur fehlt")?;
    let mut staves = all.instruments.iter_mut().flat_map(|p| &mut p.staves);
    let own = staves.find(|s| s.id() == id).ok_or("Die Zeile fehlt.")?;
    rebuild(own, &types);
    if own.type_track == staff.type_track && own.staff_type == staff.staff_type {
        return Ok(());
    }
    let command = SetEnsembleCommand::new(score.id(), "Notenlinien ändern", all);
    session.execute(Box::new(command))?;
    Ok(())
}
/// Linienzahlen einer Datei, jede gilt bis zur nächsten.
pub(super) fn adopt(staff: &mut Staff, changes: &[(usize, u8)]) -> Result<()> {
    // Die Linien einer Tabulatur folgen den Saiten.
    if changes.is_empty() || staff.staff_type.family() == StaffFamily::Tab {
        return Ok(());
    }
    let mut types = Vec::with_capacity(staff.measures.len());
    let mut now = staff.staff_type;
    for bar in 0..staff.measures.len() {
        if let Some((_, count)) = changes.iter().rfind(|c| c.0 == bar) {
            now = StaffType::new(now.family(), *count)?.styled(now.spacing(), now.rhythm())?;
        }
        types.push(now);
    }
    rebuild(staff, &types);
    Ok(())
}
/// Ob in einem Takt eine Zeile ihren Typ wechselt.
pub(super) fn begins(score: &Score, bar: usize) -> bool {
    let own = score.measures.get(bar).map(Measure::id);
    let mut tracks = score.staves().flat_map(|s| &s.type_track);
    own.is_some() && tracks.any(|c| Some(c.measure_id) == own)
}
/// Zeilen ohne einen Takt, der gleich gelöscht wird.
pub(super) fn leave(staff: &mut Staff, bar: usize) {
    if staff.type_track.is_empty() {
        return;
    }
    let count = staff.measures.len();
    let mut types: Vec<_> = (0..count).map(|i| staff.type_at(i)).collect();
    // Der gelöschte Takt nimmt den Typ davor an, der nächste nennt seinen.
    if bar > 0 {
        types[bar] = types[bar - 1];
    }
    rebuild(staff, &types);
}
