//! Ausschneiden, Entfernen und Verschieben eines Bereichs einer Stimme.
use super::{Editor, Result};
use serde::Deserialize;
use serde_json::{Value, json};
use velin_command::{
    CommandGroup, EditCommand, PianoClip, SetMarksCommand, move_range, remove_range,
};
use velin_model::{Lane, Mark, MarkAnchor, MarkKind, MarkScope, Score, TickGrid};

#[derive(Deserialize)]
pub(super) struct Cut {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    last: usize,
    /// Übernimmt den Bereich vorher in die Zwischenablage.
    #[serde(default)]
    keep: bool,
}

#[derive(Deserialize)]
pub(super) struct Shift {
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    last: usize,
    /// Zielzeile, sonst bleibt der Bereich in seiner Hand.
    to: Option<usize>,
    /// Zielstimme, sonst bleibt der Bereich in seiner Stimme.
    into: Option<usize>,
    /// Neuer Einsatz des ersten Ereignisses.
    target: Option<usize>,
    /// Alternativ zum Ziel: zur nächsten passenden Stelle vor oder zurück.
    #[serde(default)]
    step: i8,
}

impl Editor {
    pub(super) fn cut(&mut self, cut: &Cut) -> Result<()> {
        let score = &self.session.document().scores[0];
        let command = remove_range(score, cut.lane, cut.slot, cut.last)?;
        let clip = PianoClip::capture(score, cut.lane, cut.slot, cut.last);
        let held = match cut.keep {
            true => Some(self.hold(Some(clip?), None, Default::default())?),
            false => None,
        };
        self.session.execute(Box::new(command))?;
        if let Some(held) = held {
            self.held = held;
        }
        Ok(())
    }

    /// Achtelweise, bei kürzeren Werten im Bereich entsprechend feiner.
    fn step_width(&self, shift: &Shift) -> Result<usize> {
        let score = &self.session.document().scores[0];
        let grid = TickGrid::new(score)?;
        let line = score.staff_at(shift.lane.staff);
        let line = line.ok_or("Diese Notenzeile gibt es nicht.")?;
        let mut unit = TickGrid::EIGHTH;
        for bar in grid.locate(shift.slot)?.0..=grid.locate(shift.last)?.0 {
            for event in shift.lane.at(line, bar)? {
                let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                if (shift.slot..=shift.last).contains(&at) && event.tuplet_ids.is_empty() {
                    let (over, under) = grid.share(event.staff_id, event.measure_id);
                    let own = TickGrid::value(event.base_value.exponent(), 0)?;
                    unit = unit.min(own * over / under);
                }
            }
        }
        Ok(unit)
    }

    /// Verschiebt den Bereich und liefert die neue Auswahl.
    pub(super) fn shift(&mut self, shift: &Shift) -> Result<Value> {
        let score = &self.session.document().scores[0];
        let (first, last) = (shift.slot, shift.last);
        let to = Lane {
            staff: shift.to.unwrap_or(shift.lane.staff),
            voice: shift.into.unwrap_or(shift.lane.voice),
        };
        let end = TickGrid::new(score)?.end();
        let mut target = shift.target.unwrap_or(first);
        let unit = isize::try_from(self.step_width(shift)?)?;
        let command = loop {
            // Was am Ziel über den Taktstrich reicht, wird geteilt und gebunden.
            let split = shift.step == 0 && to == shift.lane;
            if shift.step != 0 {
                target = target
                    .checked_add_signed(isize::from(shift.step.signum()) * unit)
                    .filter(|&target| target < end)
                    .ok_or("In dieser Richtung ist kein Platz mehr.")?;
            }
            match move_range(score, shift.lane, first, last, to, target) {
                Ok(command) => break command,
                // Nur Taktstriche werden übersprungen, nie fremde Noten.
                Err(error) if shift.step != 0 && error.crosses_barline() => {}
                Err(error) if split && error.crosses_barline() => {
                    let end = relocate(&mut self.session, shift.lane, (first, last), target)?;
                    return Ok(
                        json!({"staff": to.staff, "voice": to.voice, "slot": target, "last": end}),
                    );
                }
                Err(error) => return Err(error.into()),
            }
        };
        if to != shift.lane || target != first {
            let mut steps: Vec<Box<dyn EditCommand>> = Vec::new();
            let metadata = command.metadata();
            let basses = basses(score, shift, to.staff, target)?;
            steps.push(Box::new(command));
            if let Some(basses) = basses {
                steps.push(Box::new(basses));
            }
            let group = CommandGroup::new(metadata, steps)?;
            super::execute_visible(&mut self.session, Box::new(group))?;
        }
        Ok(
            json!({"staff": to.staff, "voice": to.voice, "slot": target, "last": target + last - first}),
        )
    }
}

/// Versetzt Einsätze ihrer Stimme in der Zeit und teilt sie an Taktstrichen.
/// Zurück kommt der Einsatz des letzten.
fn relocate(
    session: &mut velin_command::DocumentSession,
    lane: Lane,
    (first, last): (usize, usize),
    target: usize,
) -> Result<usize> {
    let names = ("range.move", "Auswahl verschieben", "Move selection");
    super::notes::run(session, names, |work| {
        let mut items = super::phrase::chosen(work, lane, first, last)?;
        if items.iter().any(|i| !i.event.tuplet_ids.is_empty()) {
            return Err("Eine Teilung passt nur ganz in einen Takt.".into());
        }
        super::phrase::take(work, lane, &items)?;
        work.gone.extend(items.iter().map(|i| i.event.id()));
        for item in &mut items {
            let long = item.end - item.start;
            item.start = target + item.start - first;
            item.end = item.start + long;
        }
        let end = items.last().map_or(target, |i| i.end);
        work.yield_rests(lane, target, end)?;
        if !work.is_free(lane, target, end, &[])? {
            return Err("Das Ziel ist bereits belegt.".into());
        }
        for item in items {
            super::phrase::lay(work, lane, item, true)?;
        }
        Ok(())
    })?;
    Ok(target + last - first)
}

/// Ziffern eines Generalbasses bleiben an ihrem Basston. Am Ziel ersetzen sie
/// vorhandene.
fn basses(
    score: &Score,
    shift: &Shift,
    staff: usize,
    target: usize,
) -> Result<Option<SetMarksCommand>> {
    if !score.marks.iter().any(|m| m.kind == MarkKind::Figures) {
        return Ok(None);
    }
    let grid = TickGrid::new(score)?;
    let missing = "Diese Notenzeile gibt es nicht.";
    let line = score.staff_at(shift.lane.staff).ok_or(missing)?;
    let (bar, offset) = grid.locate(shift.last)?;
    let own = shift.lane.at(line, bar)?.iter();
    let last = own.into_iter().find(|e| e.offset == offset);
    let end = shift.last + last.map_or(Ok(1), |e| grid.duration(e))?;
    let scope = |id| MarkScope::Staff { staff_id: id };
    let (from, to) = (
        scope(line.id()),
        scope(score.staff_at(staff).ok_or(missing)?.id()),
    );
    let mut list = score.marks.clone();
    let mut moved = Vec::new();
    for mark in &mut list {
        let (MarkKind::Figures, MarkAnchor::Position { time }) = (mark.kind, mark.anchor) else {
            continue;
        };
        let at = grid.position(time)?;
        if mark.scope == from && (shift.slot..end).contains(&at) {
            mark.scope = to;
            let time = grid.anchor(target + at - shift.slot)?;
            mark.anchor = MarkAnchor::Position { time };
            moved.push((mark.id(), mark.anchor));
        }
    }
    let covered = |m: &Mark| {
        let own = moved.iter().any(|(id, _)| *id == m.id());
        !own && m.scope == to && moved.iter().any(|(_, at)| *at == m.anchor)
    };
    list.retain(|m| m.kind != MarkKind::Figures || !covered(m));
    Ok((!moved.is_empty()).then(|| SetMarksCommand::new(score.id(), list)))
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = TickGrid::EIGHTH;

    fn ask(editor: &mut Editor, request: Value) -> Value {
        editor.request(request.to_string().as_bytes())
    }
    fn fill(editor: &mut Editor, notes: &[(usize, i64, i8)]) -> Value {
        let mut reply = Value::Null;
        for &(slot, pitch, length) in notes {
            reply = ask(
                editor,
                json!({"op":"insert","staff":0,"slot":slot,"pitch":pitch,"length":length}),
            );
            assert!(reply.get("error").is_none(), "{reply}");
        }
        reply
    }
    fn ids(editor: &Editor) -> Vec<String> {
        let staves = &editor.session.document().scores[0].instruments[0].staves;
        let bars = staves.iter().flat_map(|s| &s.measures);
        let mut ids: Vec<_> = bars
            .flat_map(|m| &m.voices.voices[0])
            .map(|e| e.id().to_string())
            .collect();
        ids.sort();
        ids
    }

    #[test]
    fn moving_keeps_identities_and_is_one_undo_step() -> Result<()> {
        let mut editor = Editor::new()?;
        let start = fill(&mut editor, &[(0, 0, -2), (2 * E, 2, -2), (4 * E, 4, -3)]);
        let before = ids(&editor);
        // Ziel und Quelle dürfen sich überlappen.
        let moved = ask(
            &mut editor,
            json!({"op":"shift","staff":0,"slot":0,"last":4 * E,"step":1}),
        );
        assert_eq!(
            moved["selection"],
            json!({"staff":0,"voice":0,"slot":E,"last":5 * E})
        );
        assert_eq!(ids(&editor), before);
        assert_eq!(
            ask(&mut editor, json!({"op":"undo"}))["events"],
            start["events"]
        );

        let moved = ask(
            &mut editor,
            json!({"op":"shift","staff":0,"slot":0,"last":4 * E,"to":1,"target":32 * E}),
        );
        assert_eq!(moved["events"][0]["staff"], 1);
        assert_eq!(moved["events"][2]["slot"], 36 * E);
        assert_eq!(ids(&editor), before);
        assert_eq!(
            ask(&mut editor, json!({"op":"undo"}))["events"],
            start["events"]
        );
        Ok(())
    }

    #[test]
    fn steps_skip_barlines_but_never_other_notes() -> Result<()> {
        let mut editor = Editor::new()?;
        let start = fill(&mut editor, &[(6 * E, 0, -2), (12 * E, 1, -2)]);
        let step = |editor: &mut Editor, slot: usize, step: i32| {
            ask(
                editor,
                json!({"op":"shift","staff":0,"slot":slot,"last":slot,"step":step}),
            )
        };
        assert_eq!(step(&mut editor, 6 * E, 1)["selection"]["slot"], 8 * E);
        assert_eq!(step(&mut editor, 8 * E, -1)["selection"]["slot"], 6 * E);
        for slot in [6, 8, 9].map(|slot| slot * E) {
            step(&mut editor, slot, 1);
        }
        let blocked = step(&mut editor, 10 * E, 1);
        assert_eq!(blocked["error"], "Takt 2 ist an dieser Stelle belegt.");
        for _ in 0..5 {
            ask(&mut editor, json!({"op":"undo"}));
        }
        assert_eq!(
            ask(&mut editor, json!({"op":"state"}))["events"],
            start["events"]
        );
        assert!(step(&mut editor, 0, -1)["error"].is_string());
        Ok(())
    }

    #[test]
    fn cutting_fills_the_clipboard_and_removing_does_not() -> Result<()> {
        let mut editor = Editor::new()?;
        let start = fill(&mut editor, &[(0, 0, -2), (2 * E, 2, -2), (4 * E, 4, -2)]);
        let removed = ask(
            &mut editor,
            json!({"op":"cut","staff":0,"slot":0,"last":2 * E}),
        );
        assert_eq!(removed["events"].as_array().map(Vec::len), Some(1));
        assert_eq!(removed["clip"], Value::Null);
        assert_eq!(
            ask(&mut editor, json!({"op":"undo"}))["events"],
            start["events"]
        );
        let cut = ask(
            &mut editor,
            json!({"op":"cut","staff":0,"slot":0,"last":2 * E,"keep":true}),
        );
        assert_eq!(cut["clip"]["count"], 2);
        let pasted = ask(&mut editor, json!({"op":"paste","staff":1,"slot":8 * E}));
        assert_eq!(pasted["events"].as_array().map(Vec::len), Some(3));
        let failed = ask(
            &mut editor,
            json!({"op":"cut","staff":0,"slot":0,"last":3 * E,"keep":true}),
        );
        assert!(failed["error"].is_string());
        assert_eq!(ask(&mut editor, json!({"op":"state"}))["clip"]["count"], 2);
        Ok(())
    }
}
