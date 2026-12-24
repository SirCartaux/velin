//! Internal piano clipboard. The source document can be closed after capture.
//! One explicit voice, including written rests and implicit gaps. Global
//! marks, linked objects and cross-staff relationships are outside this filter.
use crate::{CommandGroup, EditCommand, InsertEventCommand};
use velin_model::*;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Debug)]
struct Entry {
    start: usize,
    ticks: usize,
    source: Event,
}

/// Immutable selection from one hand of a piano score, version 1.
#[derive(Clone, Debug)]
pub struct PianoClip {
    source_staff: usize,
    entries: Vec<Entry>,
    duration: usize,
}

fn line(score: &Score, staff: usize) -> Result<&Staff> {
    score
        .instruments
        .first()
        .and_then(|i| i.staves.get(staff))
        .filter(|s| s.measures.len() == score.measures.len())
        .ok_or_else(|| "Ungültige Klavierzeile.".into())
}
impl PianoClip {
    /// Select both boundary onsets and preserve all gaps between them.
    pub fn capture(score: &Score, staff: usize, first: usize, last: usize) -> Result<Self> {
        let grid = EighthGrid::new(score)?;
        let source = line(score, staff)?;
        let mut entries = Vec::new();
        let lo = grid.locate(first)?.0;
        let hi = grid.locate(last)?.0;
        for bar in lo..=hi {
            for event in &source.measures[bar].voices.voices[0] {
                let start = grid.bounds()[bar] + EighthGrid::ticks(event.offset)?;
                if !(first..=last).contains(&start) {
                    continue;
                }
                if !event.tuplet_ids.is_empty() || !event.grace.is_empty() {
                    return Err("Diese Gruppe kann noch nicht kopiert werden.".into());
                }
                entries.push(Entry {
                    start: start - first,
                    ticks: EighthGrid::ticks(score.event_duration(event)?)?,
                    source: event.clone(),
                });
            }
        }
        entries.sort_by_key(|e| e.start);
        let Some(end) = entries.last() else {
            return Err("Wähle eine Note oder Pause.".into());
        };
        if entries[0].start != 0 || first + end.start != last {
            return Err("Anfang und Ende müssen auf einem Einsatz liegen.".into());
        }
        Ok(Self {
            source_staff: staff,
            duration: end.start + end.ticks,
            entries,
        })
    }
    /// Index of the captured source staff.
    pub fn source_staff(&self) -> usize {
        self.source_staff
    }
    /// Number of copied events, including explicit rests.
    pub fn count(&self) -> usize {
        self.entries.len()
    }
    /// Duration in eighths, including the complete final event.
    pub fn duration(&self) -> usize {
        self.duration
    }
    /// Stage an insertion with fresh identities. A scale of -1 halves
    /// durations and offsets, +1 doubles them. Return the final onset.
    pub fn paste(
        &self,
        score: &Score,
        staff: usize,
        target: usize,
        scale: i8,
        order: u64,
    ) -> Result<(CommandGroup, usize)> {
        let scaled = |n: usize| -> Result<usize> {
            match scale {
                0 => Ok(n),
                -1 if n.is_multiple_of(2) => Ok(n / 2),
                1 => Ok(n * 2),
                _ => Err("Diese Skalierung passt nicht ins Achtelraster.".into()),
            }
        };
        let grid = EighthGrid::new(score)?;
        let dest = line(score, staff)?;
        let from = grid.locate(target)?.0;
        let stop = target + scaled(self.duration)?;
        if stop > grid.end() {
            return Err("Zu wenig Platz am Ende. Hänge zuerst Takte an.".into());
        }
        let through = grid.locate(stop - 1)?.0;
        for bar in from..=through {
            for event in &dest.measures[bar].voices.voices[0] {
                let pos = grid.bounds()[bar] + EighthGrid::ticks(event.offset)?;
                if pos < stop && target < pos + EighthGrid::ticks(score.event_duration(event)?)? {
                    return Err(format!("Takt {} ist an dieser Stelle belegt.", bar + 1).into());
                }
            }
        }
        let mut commands: Vec<Box<dyn EditCommand>> = Vec::with_capacity(self.count());
        let mut last = target;
        for (i, e) in self.entries.iter().enumerate() {
            last = target + scaled(e.start)?;
            let (bar, offset) = grid.locate(last)?;
            let power = e.source.base_value.exponent() + scale;
            if !(-3..=0).contains(&power) || (power == -3 && e.source.dots == Dots::ONE) {
                return Err("Der skalierte Notenwert liegt außerhalb des Achtelrasters.".into());
            }
            if last + scaled(e.ticks)? > grid.bounds()[bar + 1] {
                return Err(format!("Ein Notenwert reicht über Takt {} hinaus.", bar + 1).into());
            }
            let event_id = ObjectId::new_v4()?;
            let creation_order = order
                .checked_add(i as u64)
                .ok_or("Erstellungsreihenfolge zu groß")?;
            let kind = match &e.source.kind {
                EventKind::Rest(r) => EventKind::Rest(*r),
                EventKind::Chord { heads } => {
                    let mut copies = Vec::with_capacity(heads.len());
                    for h in heads {
                        let mut copy = NoteHead::new(
                            ObjectId::new_v4()?,
                            event_id,
                            h.written,
                            h.sounding,
                            creation_order,
                        );
                        copy.accidental = h.accidental;
                        copies.push(copy);
                    }
                    EventKind::Chord { heads: copies }
                }
            };
            let mut inserted = Event::new(EventSpec {
                id: event_id,
                staff_id: dest.id(),
                measure_id: dest.measures[bar].measure_id,
                offset,
                voice: VoiceNumber::ONE,
                base_value: NoteValue::new(power)?,
                dots: e.source.dots,
                kind,
                creation_order,
            })?;
            inserted.playback = e.source.playback;
            inserted.execution = e.source.execution;
            commands.push(Box::new(InsertEventCommand::new(inserted)));
        }
        let mut meta = commands[0].metadata();
        meta.id = "piano.paste";
        meta.name_german = "Noten einsetzen";
        meta.name_english = "Paste notes";
        Ok((CommandGroup::new(meta, commands)?, last))
    }
}
