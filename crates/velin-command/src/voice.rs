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

/// Working copy of the touched voices and measures of a piano score.
pub struct VoiceEdit<'a> {
    score: &'a Score,
    bars: BTreeMap<(Lane, usize), Vec<Event>>,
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
    pub fn events(&self, lane: Lane, bar: usize) -> Result<&[Event]> {
        if let Some(events) = self.bars.get(&(lane, bar)) {
            return Ok(events);
        }
        let line = self.score.staff_at(lane.staff);
        let line = line.ok_or("Diese Notenzeile gibt es nicht.")?;
        Ok(lane.at(line, bar)?)
    }
    /// Mutable events of a measure. Their order does not matter.
    ///
    /// # Errors
    ///
    /// Fails for an unknown staff or measure.
    pub fn events_mut(&mut self, lane: Lane, bar: usize) -> Result<&mut Vec<Event>> {
        let current = match self.bars.contains_key(&(lane, bar)) {
            true => Vec::new(),
            false => self.events(lane, bar)?.to_vec(),
        };
        Ok(self.bars.entry((lane, bar)).or_insert(current))
    }
    /// All voices of all staves.
    pub fn lanes(&self) -> impl Iterator<Item = Lane> + use<> {
        let staves = self.score.staves().count();
        (0..staves).flat_map(|staff| (0..Lane::VOICES).map(move |voice| Lane { staff, voice }))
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
    /// Repeat a sign at another anchor of the same kind. Equal signs at one
    /// place stay single.
    ///
    /// # Errors
    ///
    /// Fails when no identity can be created.
    pub fn sign(
        &mut self,
        source: &Mark,
        anchor: MarkAnchor,
        staff_id: ObjectId,
        order: u64,
    ) -> Result<()> {
        let known = |m: &Mark| {
            m.kind == source.kind && m.anchor == anchor && m.parameters == source.parameters
        };
        if self.marks.iter().any(known) {
            return Ok(());
        }
        let id = ObjectId::new_v4().map_err(|_| "Keine neue ID verfügbar")?;
        let copy = Mark::new(id, source.kind, anchor, order);
        let mut copy = copy.map_err(|_| "Ungültiger Zeichenanker")?;
        copy.scope = MarkScope::Staff { staff_id };
        copy.visible = source.visible;
        copy.playback = source.playback;
        copy.parameters = source.parameters.clone();
        self.marks.push(copy);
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

    /// Drop signs whose note is gone and slurs that lost an end.
    fn prune_signs(&mut self) -> Result<()> {
        let anchored = |m: &Mark| {
            m.kind != MarkKind::Tie
                && !matches!(
                    m.anchor,
                    MarkAnchor::Position { .. } | MarkAnchor::TimeSpan { .. }
                )
        };
        if !self.marks.iter().any(anchored) {
            return Ok(());
        }
        let mut chords = HashMap::new();
        let mut heads = HashSet::new();
        for lane in self.lanes() {
            for bar in 0..self.score.measures.len() {
                for event in self.events(lane, bar)? {
                    if let EventKind::Chord { heads: list } = &event.kind {
                        chords.insert(event.id(), (lane, bar, event.offset));
                        heads.extend(list.iter().map(NoteHead::id));
                    }
                }
            }
        }
        self.marks.retain(|m| {
            !anchored(m)
                || match m.anchor {
                    MarkAnchor::Event { event_id } => chords.contains_key(&event_id),
                    MarkAnchor::Head { head_id } => heads.contains(&head_id),
                    MarkAnchor::TwoHeads { first, second } => {
                        heads.contains(&first) && heads.contains(&second)
                    }
                    MarkAnchor::EventRange { first, last } => {
                        match (chords.get(&first), chords.get(&last)) {
                            // Ein Arpeggio verbindet Gleichzeitiges, auch über Zeilen.
                            (Some(a), Some(b)) if m.kind == MarkKind::Arpeggio => {
                                (a.1, a.2) == (b.1, b.2)
                            }
                            // Ein Bogen darf in eine andere Zeile oder Stimme reichen.
                            (Some(a), Some(b)) => {
                                (a.0 == b.0 || m.kind == MarkKind::Slur) && (a.1, a.2) < (b.1, b.2)
                            }
                            _ => false,
                        }
                    }
                    _ => true,
                }
        });
        Ok(())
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
        for lane in self.lanes() {
            for bar in 0..self.score.measures.len() {
                for event in self.events(lane, bar)? {
                    let start = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                    let end = start + durations.duration(event)?;
                    if let EventKind::Chord { heads: list } = &event.kind {
                        for head in list {
                            heads.insert(head.id(), (lane, start, end, head.sounding));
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
            // Vorschläge gehören zu einer Note, eine Pause trägt keine.
            for event in events {
                if matches!(event.kind, EventKind::Rest(_)) {
                    event.grace.clear();
                }
            }
        }
        if self.tuplets != self.score.tuplets || !self.score.tuplets.is_empty() {
            let mut used = HashSet::new();
            for lane in self.lanes() {
                for bar in 0..self.score.measures.len() {
                    let events = self.events(lane, bar)?;
                    used.extend(events.iter().flat_map(|e| e.tuplet_ids.iter().copied()));
                }
            }
            self.tuplets.retain(|t| used.contains(&t.id()));
        }
        self.prune_ties()?;
        self.prune_signs()?;
        let lines: Vec<_> = self.score.staves().collect();
        let mut bars = Vec::new();
        for (&(lane, bar), events) in &self.bars {
            if lane.at(lines[lane.staff], bar)? != events {
                bars.push((lane, bar, events.clone()));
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

/// Exchange two voices of one staff over whole measures. Ties across the
/// borders of the range end there.
///
/// # Errors
///
/// Fails for equal or unknown voices and an invalid range.
pub fn swap_voices(
    score: &Score,
    staff: usize,
    voices: (usize, usize),
    first: usize,
    last: usize,
) -> Result<VoiceCommand> {
    let lanes = [voices.0, voices.1].map(|voice| Lane { staff, voice });
    let numbers = [lanes[0].number()?, lanes[1].number()?];
    if lanes[0] == lanes[1] {
        return Err("Wähle zwei verschiedene Stimmen.");
    }
    if first > last || last >= score.measures.len() {
        return Err("Ungültiger Taktbereich");
    }
    let mut edit = VoiceEdit::new(score);
    let mut moved = HashMap::new();
    for bar in first..=last {
        let [a, b] = [edit.events(lanes[0], bar)?, edit.events(lanes[1], bar)?];
        let mut taken = [b.to_vec(), a.to_vec()];
        for (events, number) in taken.iter_mut().zip(numbers) {
            for event in events {
                event.voice = number;
                moved.extend(event.tuplet_ids.iter().map(|id| (*id, number)));
            }
        }
        let [a, b] = taken;
        *edit.events_mut(lanes[0], bar)? = a;
        *edit.events_mut(lanes[1], bar)? = b;
    }
    for tuplet in &mut edit.tuplets {
        if let Some(number) = moved.get(&tuplet.id()) {
            tuplet.voice = *number;
        }
    }
    edit.finish("voice.swap", "Stimmen tauschen", "Swap voices")
}

/// Exchange of voice contents, marks and tuplets. Swapping keeps all
/// identities across both history directions.
#[derive(Debug)]
pub struct VoiceCommand {
    score: ObjectId,
    names: (&'static str, &'static str, &'static str),
    changed: bool,
    bars: Vec<(Lane, usize, Vec<Event>)>,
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
        let known = |(lane, bar): (Lane, usize)| {
            let line = score.staff_at(lane.staff);
            line.is_some_and(|s| lane.at(s, bar).is_ok())
        };
        if !self.bars.iter().all(|b| known((b.0, b.1))) {
            return Err(CommandError::InvalidTarget(self.score));
        }
        let lines = score.instruments.iter_mut().flat_map(|i| &mut i.staves);
        let mut lines: Vec<_> = lines.collect();
        for (lane, bar, events) in &mut self.bars {
            let measure = &mut lines[lane.staff].measures[*bar];
            std::mem::swap(&mut measure.voices.voices[lane.voice], events);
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

type Failure = Box<dyn std::error::Error>;
/// Kopiert Vorschläge mit neuen Kennungen und passender Schreibweise.
pub(crate) fn copy_grace(
    groups: &[GraceGroup],
    order: u64,
    kit: Option<&Kit>,
    written: impl Fn(&NoteHead) -> std::result::Result<WrittenPitch, Failure>,
) -> std::result::Result<Vec<GraceGroup>, Failure> {
    let mut all = Vec::with_capacity(groups.len());
    for group in groups {
        let mut copy = GraceGroup::new(ObjectId::new_v4()?, group.placement);
        copy.slashed = group.slashed;
        for note in &group.notes {
            let id = ObjectId::new_v4()?;
            let mut heads = Vec::with_capacity(note.heads.len());
            for head in &note.heads {
                let own = ObjectId::new_v4()?;
                let mut new = NoteHead::new(own, id, written(head)?, head.sounding, order);
                new.accidental = head.accidental;
                new.look = head.look;
                new.string_fret = head.string_fret;
                rebind(&mut new, head, kit)?;
                heads.push(new);
            }
            let note = GraceNote::new(id, note.base_value, note.dots, heads, order)?;
            copy.notes.push(note);
        }
        all.push(copy);
    }
    Ok(all)
}
