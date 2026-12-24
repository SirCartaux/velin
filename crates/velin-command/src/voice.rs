//! One reversible edit of whole staff measures with their ties and tuplets.
//! Callers change plain events; broken ties and empty tuplets disappear with
//! the edit that caused them, in the same undo step.
use crate::{
    command::EditCommand,
    error::CommandError,
    metadata::{CommandCategory, CommandMetadata, DirtyAreas},
    selection::CommandContext,
};
use std::collections::{BTreeMap, HashMap, HashSet};
use velin_model::*;

type Result<T> = std::result::Result<T, &'static str>;

/// Working copy of the first voice in the touched measures of a piano score.
pub struct VoiceEdit<'a> {
    score: &'a Score,
    bars: BTreeMap<(usize, usize), Vec<Event>>,
    /// Marks of the score, including ties.
    pub marks: Vec<Mark>,
    /// Tuplets of the score.
    pub tuplets: Vec<Tuplet>,
}
impl<'a> VoiceEdit<'a> {
    /// Start from the current state of the first instrument.
    #[must_use]
    pub fn new(score: &'a Score) -> Self {
        Self {
            score,
            bars: BTreeMap::new(),
            marks: score.marks.clone(),
            tuplets: score.tuplets.clone(),
        }
    }
    /// The unchanged source score.
    #[must_use]
    pub const fn score(&self) -> &'a Score {
        self.score
    }
    /// Current events of a measure, including pending changes.
    ///
    /// # Errors
    ///
    /// Fails for an unknown staff or measure.
    pub fn events(&self, staff: usize, bar: usize) -> Result<&[Event]> {
        if let Some(events) = self.bars.get(&(staff, bar)) {
            return Ok(events);
        }
        let line = self.score.instruments.first().ok_or("Instrument fehlt")?;
        let line = line.staves.get(staff).ok_or("Ungültige Klavierzeile.")?;
        let measure = line.measures.get(bar).ok_or("Der Takt fehlt.")?;
        Ok(&measure.voices.voices[0])
    }
    /// Mutable events of a measure. Their order does not matter.
    ///
    /// # Errors
    ///
    /// Fails for an unknown staff or measure.
    pub fn events_mut(&mut self, staff: usize, bar: usize) -> Result<&mut Vec<Event>> {
        let current = match self.bars.contains_key(&(staff, bar)) {
            true => Vec::new(),
            false => self.events(staff, bar)?.to_vec(),
        };
        Ok(self.bars.entry((staff, bar)).or_insert(current))
    }
    /// Connect two heads. Invalid ties are dropped when finishing.
    ///
    /// # Errors
    ///
    /// Fails when no identity can be created.
    pub fn tie(&mut self, first: ObjectId, second: ObjectId, order: u64) -> Result<()> {
        let id = ObjectId::new_v4().map_err(|_| "Keine neue ID verfügbar")?;
        let anchor = MarkAnchor::TwoHeads { first, second };
        let mark =
            Mark::new(id, MarkKind::Tie, anchor, order).map_err(|_| "Ungültiger Haltebogen")?;
        self.marks.push(mark);
        Ok(())
    }
    /// Heads connected to this one by ties, in time order and including it.
    #[must_use]
    pub fn chain(&self, head: ObjectId) -> Vec<ObjectId> {
        let ties = || {
            self.marks.iter().filter_map(|m| match m.anchor {
                MarkAnchor::TwoHeads { first, second } if m.kind == MarkKind::Tie => {
                    Some((first, second))
                }
                _ => None,
            })
        };
        let mut chain = std::collections::VecDeque::from([head]);
        while let Some((first, _)) = ties().find(|t| t.1 == chain[0]) {
            if chain.contains(&first) {
                break;
            }
            chain.push_front(first);
        }
        while let Some((_, second)) = ties().find(|t| t.0 == chain[chain.len() - 1]) {
            if chain.contains(&second) {
                break;
            }
            chain.push_back(second);
        }
        chain.into()
    }

    /// Drop ties that no longer connect equal, adjacent heads.
    fn prune_ties(&mut self) -> Result<()> {
        if !self.marks.iter().any(|m| m.kind == MarkKind::Tie) {
            return Ok(());
        }
        // Die Teilungen dieser Bearbeitung zählen, nicht die der Quelle.
        let mut timing = Score::new(self.score.id(), "");
        timing.tuplets = self.tuplets.clone();
        let durations = TickGrid::new(&timing)?;
        let grid = TickGrid::new(self.score)?;
        let mut heads = HashMap::new();
        for staff in 0..self.score.instruments[0].staves.len() {
            for bar in 0..self.score.measures.len() {
                for event in self.events(staff, bar)? {
                    let start = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                    let end = start + durations.duration(event)?;
                    if let EventKind::Chord { heads: list } = &event.kind {
                        for head in list {
                            heads.insert(head.id(), (staff, start, end, head.sounding));
                        }
                    }
                }
            }
        }
        let (mut left, mut right) = (HashSet::new(), HashSet::new());
        self.marks.retain(|m| {
            let MarkAnchor::TwoHeads { first, second } = m.anchor else {
                return true;
            };
            if m.kind != MarkKind::Tie {
                return true;
            }
            let (Some(a), Some(b)) = (heads.get(&first), heads.get(&second)) else {
                return false;
            };
            a.0 == b.0
                && a.2 == b.1
                && a.3.same_height(b.3).unwrap_or(false)
                && left.insert(first)
                && right.insert(second)
        });
        Ok(())
    }

    /// Build the command. Untouched measures are left out.
    ///
    /// # Errors
    ///
    /// Fails when an event leaves the grid.
    pub fn finish(
        mut self,
        id: &'static str,
        german: &'static str,
        english: &'static str,
    ) -> Result<VoiceCommand> {
        for events in self.bars.values_mut() {
            events.sort_by_key(|e| e.offset);
        }
        if self.tuplets != self.score.tuplets || !self.score.tuplets.is_empty() {
            let mut used = HashSet::new();
            for staff in 0..self.score.instruments[0].staves.len() {
                for bar in 0..self.score.measures.len() {
                    let events = self.events(staff, bar)?;
                    used.extend(events.iter().flat_map(|e| e.tuplet_ids.iter().copied()));
                }
            }
            self.tuplets.retain(|t| used.contains(&t.id()));
        }
        self.prune_ties()?;
        let line = &self.score.instruments[0];
        let mut bars = Vec::new();
        for (&(staff, bar), events) in &self.bars {
            if line.staves[staff].measures[bar].voices.voices[0] != *events {
                bars.push((staff, bar, events.clone()));
            }
        }
        Ok(VoiceCommand {
            score: self.score.id(),
            names: (id, german, english),
            changed: !bars.is_empty()
                || self.marks != self.score.marks
                || self.tuplets != self.score.tuplets,
            bars,
            marks: self.marks,
            tuplets: self.tuplets,
            applied: false,
        })
    }
}

/// Exchange of voice contents, marks and tuplets. Swapping keeps all
/// identities across both history directions.
#[derive(Debug)]
pub struct VoiceCommand {
    score: ObjectId,
    names: (&'static str, &'static str, &'static str),
    changed: bool,
    bars: Vec<(usize, usize, Vec<Event>)>,
    marks: Vec<Mark>,
    tuplets: Vec<Tuplet>,
    applied: bool,
}
impl VoiceCommand {
    /// Whether executing changes the score at all.
    #[must_use]
    pub const fn changes(&self) -> bool {
        self.changed
    }
    fn swap(&mut self, doc: &mut Document, apply: bool) -> std::result::Result<(), CommandError> {
        if self.applied == apply {
            return Err(CommandError::internal("Ungültige Reihenfolge der Stimme"));
        }
        let score = doc
            .scores
            .iter_mut()
            .find(|s| s.id() == self.score)
            .ok_or(CommandError::InvalidTarget(self.score))?;
        let known = |(staff, bar): (usize, usize)| {
            let line = score.instruments.first().and_then(|i| i.staves.get(staff));
            line.is_some_and(|s| bar < s.measures.len())
        };
        if !self.bars.iter().all(|b| known((b.0, b.1))) {
            return Err(CommandError::InvalidTarget(self.score));
        }
        for (staff, bar, events) in &mut self.bars {
            let measure = &mut score.instruments[0].staves[*staff].measures[*bar];
            std::mem::swap(&mut measure.voices.voices[0], events);
        }
        std::mem::swap(&mut score.marks, &mut self.marks);
        std::mem::swap(&mut score.tuplets, &mut self.tuplets);
        self.applied = apply;
        Ok(())
    }
}
impl EditCommand for VoiceCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: self.names.0,
            name_german: self.names.1,
            name_english: self.names.2,
            aliases_german: &[],
            aliases_english: &[],
            category: CommandCategory::Event,
            keywords: &["Note", "Pause", "Haltebogen", "Triole"],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }
    fn execute(
        &mut self,
        doc: &mut Document,
        _: &mut CommandContext,
    ) -> std::result::Result<(), CommandError> {
        self.swap(doc, true)
    }
    fn undo(&mut self, doc: &mut Document) -> std::result::Result<(), CommandError> {
        self.swap(doc, false)
    }
    fn redo(&mut self, doc: &mut Document) -> std::result::Result<(), CommandError> {
        self.swap(doc, true)
    }
}
