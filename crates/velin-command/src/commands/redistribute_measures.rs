//! „Zeiten erhalten“-Umverteilung für einen zusammenhängenden Taktbereich.

use std::collections::{HashMap, HashSet};

use velin_model::{
    Barline, Document, Dots, Event, EventKind, EventSpec, Mark, MarkAnchor, MarkKind, Measure,
    MeasureNumberRule, NoteHead, NoteValue, ObjectId, RestKind, Score, ScoreView, StaffMeasure,
    TimeAnchor, TimeSignature, notated_duration,
};
use velin_time::Rational64;

use crate::command::{CommandPreview, EditCommand};
use crate::error::CommandError;
use crate::metadata::{CommandCategory, CommandMetadata, DirtyAreas};
use crate::selection::CommandContext;

const MAX_REDISTRIBUTED_MEASURES: usize = 100_000;

struct PreviousState {
    score: Score,
    views: Vec<ScoreView>,
}

#[derive(Default, Clone)]
struct FragmentPlan {
    replacements: HashMap<ObjectId, Vec<Event>>,
    new_ties: Vec<Mark>,
    tie_redirects: HashMap<ObjectId, ObjectId>,
}

struct Plan {
    first_index: usize,
    last_index: usize,
    old_starts: HashMap<ObjectId, Rational64>,
    old_to_new_id: HashMap<ObjectId, ObjectId>,
    new_starts: Vec<Rational64>,
    new_ids: Vec<ObjectId>,
    new_measures: Vec<Measure>,
    fragments: FragmentPlan,
}

fn fragment_value(remaining: Rational64) -> Result<(NoteValue, Dots, Rational64), CommandError> {
    for exp in (-10..=3).rev() {
        let base = NoteValue::new(exp).expect("gültiger Grundwert");
        for count in (0..=velin_model::TickGrid::DOTS).rev() {
            let dots = Dots::new(count).expect("gültige Punktierung");
            let length = notated_duration(base, dots, &[]).expect("binärer Wert");
            if length <= remaining {
                return Ok((base, dots, length));
            }
        }
    }
    Err(CommandError::InvalidArgument(
        "Restdauer benötigt eine explizite Hilfsteilung".into(),
    ))
}

impl Plan {
    fn split_event(
        &mut self,
        source: &Event,
        mut start: Rational64,
        end: Rational64,
    ) -> Result<(), CommandError> {
        let mut parts = Vec::new();
        let mut previous_heads = match &source.kind {
            EventKind::Chord { heads } => heads.iter().map(NoteHead::id).collect::<Vec<_>>(),
            EventKind::Rest(_) => vec![],
        };
        let fresh =
            || ObjectId::new_v4().map_err(|_| CommandError::internal("Keine neue ID verfügbar"));
        let overflow = |_| CommandError::internal("Zeitüberlauf bei der Teilung");
        while start < end {
            let index = self
                .index_for_time(start)
                .ok_or_else(|| CommandError::internal("Fragment vor Taktbeginn"))?;
            let limit = self
                .new_starts
                .get(index + 1)
                .copied()
                .unwrap_or(end)
                .min(end);
            let remaining = limit.checked_sub(start).map_err(overflow)?;
            let (base, dots, length) = fragment_value(remaining)?;
            let offset = start
                .checked_sub(self.new_starts[index])
                .map_err(overflow)?;
            let mut part = if parts.is_empty() {
                source.clone()
            } else {
                let id = fresh()?;
                let kind = match &source.kind {
                    EventKind::Rest(rest) => EventKind::Rest(*rest),
                    EventKind::Chord { heads } => {
                        let mut result = Vec::with_capacity(heads.len());
                        for (head, prior) in heads.iter().zip(&mut previous_heads) {
                            let next = fresh()?;
                            let mut copy = NoteHead::new(
                                next,
                                id,
                                head.written,
                                head.sounding,
                                head.creation_order,
                            );
                            copy.string_fret = head.string_fret;
                            copy.look = head.look;
                            copy.percussion_id = head.percussion_id;
                            result.push(copy);
                            self.fragments.new_ties.push(
                                Mark::new(
                                    fresh()?,
                                    MarkKind::Tie,
                                    MarkAnchor::TwoHeads {
                                        first: *prior,
                                        second: next,
                                    },
                                    source.creation_order,
                                )
                                .map_err(|_| CommandError::internal("Haltebogen ungültig"))?,
                            );
                            *prior = next;
                            self.fragments.tie_redirects.insert(head.id(), next);
                        }
                        EventKind::Chord { heads: result }
                    }
                };
                let mut next = Event::new(EventSpec {
                    id,
                    staff_id: source.staff_id,
                    measure_id: self.new_ids[index],
                    offset,
                    voice: source.voice,
                    base_value: base,
                    dots,
                    kind,
                    creation_order: source.creation_order,
                })
                .map_err(|_| CommandError::internal("Fragment ungültig"))?;
                next.playback = source.playback;
                next.look = source.look;
                next
            };
            part.measure_id = self.new_ids[index];
            part.offset = offset;
            part.base_value = base;
            part.dots = dots;
            if let EventKind::Rest(rest) = &mut part.kind
                && rest.kind == RestKind::WholeMeasure
            {
                rest.kind = RestKind::Normal;
            }
            start = start.checked_add(length).map_err(overflow)?;
            part.grace = source
                .grace
                .iter()
                .filter(|group| match group.placement {
                    velin_model::GracePlacement::Before => parts.is_empty(),
                    velin_model::GracePlacement::After => start == end,
                })
                .cloned()
                .collect();
            parts.push(part);
        }
        self.fragments.replacements.insert(source.id(), parts);
        Ok(())
    }

    fn index_for_time(&self, absolute: Rational64) -> Option<usize> {
        index_for_starts(&self.new_starts, absolute)
    }

    fn position(
        &self,
        measure_id: ObjectId,
        offset: Rational64,
    ) -> Result<Option<(ObjectId, Rational64)>, CommandError> {
        let Some(old_start) = self.old_starts.get(&measure_id).copied() else {
            return Ok(None);
        };
        let absolute = old_start
            .checked_add(offset)
            .map_err(|_| CommandError::internal("Zeitüberlauf bei der Umverteilung"))?;
        let index = self
            .index_for_time(absolute)
            .ok_or_else(|| CommandError::internal("Zeitpunkt liegt vor der neuen Taktfolge"))?;
        let new_offset = absolute
            .checked_sub(self.new_starts[index])
            .map_err(|_| CommandError::internal("Zeitüberlauf bei der Umverteilung"))?;
        Ok(Some((self.new_ids[index], new_offset)))
    }

    fn is_boundary(&self, absolute: Rational64) -> bool {
        self.new_starts.binary_search(&absolute).is_ok()
    }

    fn map_anchor(&self, anchor: &mut TimeAnchor) -> Result<(), CommandError> {
        if let TimeAnchor::Measure {
            measure_id, offset, ..
        } = anchor
            && let Some((new_id, new_offset)) = self.position(*measure_id, *offset)?
        {
            *measure_id = new_id;
            *offset = new_offset;
        }
        Ok(())
    }

    fn crosses_inner_boundary(&self, start: Rational64, end: Rational64) -> bool {
        let boundaries = &self.new_starts[1..];
        let index = boundaries.partition_point(|boundary| *boundary <= start);
        boundaries
            .get(index)
            .is_some_and(|boundary| *boundary < end)
    }
}

fn index_for_starts(starts: &[Rational64], absolute: Rational64) -> Option<usize> {
    let count = starts.partition_point(|start| *start <= absolute);
    count.checked_sub(1)
}

fn build_new_durations(
    total: Rational64,
    new_duration: Rational64,
) -> Result<(Vec<Rational64>, bool), CommandError> {
    if !new_duration.is_positive() {
        return Err(CommandError::InvalidArgument(
            "Neue Taktlänge muss positiv sein".to_owned(),
        ));
    }
    let mut durations = Vec::new();
    let mut remaining = total;
    while remaining >= new_duration {
        if durations.len() >= MAX_REDISTRIBUTED_MEASURES {
            return Err(CommandError::InvalidArgument(format!(
                "Umverteilung würde mehr als {MAX_REDISTRIBUTED_MEASURES} Takte erzeugen"
            )));
        }
        durations.push(new_duration);
        remaining = remaining
            .checked_sub(new_duration)
            .map_err(|_| CommandError::internal("Zeitüberlauf bei der Umverteilung"))?;
    }
    let has_remainder = remaining.is_positive();
    if has_remainder {
        if durations.len() >= MAX_REDISTRIBUTED_MEASURES {
            return Err(CommandError::InvalidArgument(format!(
                "Umverteilung würde mehr als {MAX_REDISTRIBUTED_MEASURES} Takte erzeugen"
            )));
        }
        durations.push(remaining);
    }
    Ok((durations, has_remainder))
}

fn check_protected_anchor(
    score: &Score,
    plan: &Plan,
    anchor: TimeAnchor,
    description: &str,
) -> Result<(), CommandError> {
    if anchor
        .measure_id()
        .is_some_and(|measure_id| plan.old_starts.contains_key(&measure_id))
    {
        let time = score.time_of_anchor(anchor)?;
        if !plan.is_boundary(time) {
            return Err(CommandError::InvalidArgument(format!(
                "{description} liegt innerhalb eines neuen Takts und würde eine zusätzliche Grenze erzwingen"
            )));
        }
    }
    Ok(())
}

/// Verteilt einen zusammenhängenden Taktbereich mit erhaltener Gesamtzeit neu.
///
/// Der Befehl implementiert die konservative Kernform von „Zeiten erhalten“:
/// Die Gesamtdauer bleibt exakt erhalten, neue Taktgrenzen werden mit der
/// nominellen Taktart gebildet und ein verbleibendes Teilstück wird als
/// verkürzter Ausgleichstakt gekennzeichnet. Takt-IDs werden an identischen
/// Startzeiten wiederverwendet; für neue Startzeiten stellt der Aufrufer die
/// IDs in aufsteigender Reihenfolge bereit.
///
/// Überhängende Akkorde und Pausen werden exakt geteilt. Nicht darstellbare
/// Teilstücke und geschnittene N-tolen werden vorab abgelehnt. Abschnitte, Formeinträge und Sichtumbrüche werden
/// entweder an neue Grenzen verschoben oder als Konflikt abgelehnt; Abschnitte
/// im Bereich werden nicht stillschweigend umgedeutet.
pub struct RedistributeMeasuresCommand {
    score_id: ObjectId,
    first_measure_id: ObjectId,
    last_measure_id: ObjectId,
    nominal: TimeSignature,
    new_measure_ids: Vec<ObjectId>,
    previous: Option<PreviousState>,
    saved_fragments: Option<FragmentPlan>,
}

impl RedistributeMeasuresCommand {
    /// Erzeugt einen Umverteilungsbefehl für einen geschlossenen Taktbereich.
    #[must_use]
    pub fn new(
        score_id: ObjectId,
        first_measure_id: ObjectId,
        last_measure_id: ObjectId,
        nominal: TimeSignature,
        new_measure_ids: Vec<ObjectId>,
    ) -> Self {
        Self {
            score_id,
            first_measure_id,
            last_measure_id,
            nominal,
            new_measure_ids,
            previous: None,
            saved_fragments: None,
        }
    }

    /// Gibt die Identität des Satzes zurück.
    #[must_use]
    pub const fn score_id(&self) -> ObjectId {
        self.score_id
    }

    /// Gibt die Identität des ersten Takts zurück.
    #[must_use]
    pub const fn first_measure_id(&self) -> ObjectId {
        self.first_measure_id
    }

    /// Gibt die Identität des letzten Takts zurück.
    #[must_use]
    pub const fn last_measure_id(&self) -> ObjectId {
        self.last_measure_id
    }

    /// Gibt die neue nominelle Taktart zurück.
    #[must_use]
    pub const fn nominal(&self) -> &TimeSignature {
        &self.nominal
    }

    /// Gibt die für neue Startzeiten bereitgestellten Takt-IDs zurück.
    #[must_use]
    pub fn new_measure_ids(&self) -> &[ObjectId] {
        &self.new_measure_ids
    }

    fn plan(&self, document: &Document) -> Result<Plan, CommandError> {
        let score = document
            .scores
            .iter()
            .find(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        let first_index = score
            .measure_index(self.first_measure_id)
            .ok_or(CommandError::InvalidTarget(self.first_measure_id))?;
        let last_index = score
            .measure_index(self.last_measure_id)
            .ok_or(CommandError::InvalidTarget(self.last_measure_id))?;
        if first_index > last_index {
            return Err(CommandError::InvalidArgument(
                "Erster Takt liegt nach dem letzten Takt".to_owned(),
            ));
        }
        for index in first_index..=last_index {
            let measure = &score.measures[index];
            if measure.is_pickup()
                || measure.is_unmeasured()
                || measure.is_hidden_duration()
                || measure.section().is_some()
                || measure.numbering() != MeasureNumberRule::default()
            {
                return Err(CommandError::InvalidArgument(format!(
                    "Takt {} trägt Randdaten, die nicht stillschweigend umgedeutet werden",
                    measure.id()
                )));
            }
            if index != first_index && measure.left_barline() != Barline::Single {
                return Err(CommandError::InvalidArgument(format!(
                    "Takt {} hat an einer inneren Grenze keinen einfachen linken Taktstrich",
                    measure.id()
                )));
            }
            if index != last_index && measure.right_barline() != Barline::Single {
                return Err(CommandError::InvalidArgument(format!(
                    "Takt {} hat an einer inneren Grenze keinen einfachen rechten Taktstrich",
                    measure.id()
                )));
            }
        }

        let starts = score.measure_starts()?;
        let range_start = starts[first_index];
        let mut total = Rational64::ZERO;
        for measure in &score.measures[first_index..=last_index] {
            total = total
                .checked_add(measure.effective_duration())
                .map_err(|_| CommandError::internal("Zeitüberlauf bei der Umverteilung"))?;
        }
        let new_duration = self.nominal.duration();
        let (new_durations, has_remainder) = build_new_durations(total, new_duration)?;
        if new_durations.is_empty() {
            return Err(CommandError::InvalidArgument(
                "Der Bereich hat keine positive Gesamtzeit".to_owned(),
            ));
        }

        let mut new_starts = Vec::with_capacity(new_durations.len());
        let mut current = range_start;
        for duration in &new_durations {
            new_starts.push(current);
            current = current
                .checked_add(*duration)
                .map_err(|_| CommandError::internal("Zeitüberlauf bei der Umverteilung"))?;
        }

        let mut old_starts = HashMap::new();
        let mut old_by_start = HashMap::new();
        for (measure, start) in score.measures[first_index..=last_index]
            .iter()
            .zip(starts[first_index..=last_index].iter())
        {
            let measure_id = measure.id();
            old_starts.insert(measure_id, *start);
            old_by_start.insert(*start, measure_id);
        }

        let existing_ids: HashSet<ObjectId> = score.measures.iter().map(Measure::id).collect();
        let mut supplied_ids = HashSet::new();
        for measure_id in &self.new_measure_ids {
            if existing_ids.contains(measure_id) || !supplied_ids.insert(*measure_id) {
                return Err(CommandError::DuplicateIdentity(*measure_id));
            }
        }
        let needed = new_starts
            .iter()
            .filter(|start| !old_by_start.contains_key(*start))
            .count();
        if needed != self.new_measure_ids.len() {
            return Err(CommandError::InvalidArgument(format!(
                "Für die neue Taktfolge werden {needed} neue Takt-IDs benötigt, {} wurden übergeben",
                self.new_measure_ids.len()
            )));
        }
        let mut next_new_id = self.new_measure_ids.iter().copied();
        let mut new_ids = Vec::with_capacity(new_starts.len());
        for start in &new_starts {
            if let Some(measure_id) = old_by_start.get(start) {
                new_ids.push(*measure_id);
            } else {
                new_ids.push(next_new_id.next().ok_or_else(|| {
                    CommandError::internal("Takt-ID-Zuteilung während der Umverteilung erschöpft")
                })?);
            }
        }

        let mut old_to_new_id = HashMap::new();
        for (measure, old_start) in score.measures[first_index..=last_index]
            .iter()
            .zip(starts[first_index..=last_index].iter())
        {
            let new_index = index_for_starts(&new_starts, *old_start).ok_or_else(|| {
                CommandError::internal("Alter Taktbeginn liegt vor der neuen Taktfolge")
            })?;
            old_to_new_id.insert(measure.id(), new_ids[new_index]);
        }

        let first_left = score.measures[first_index].left_barline();
        let last_right = score.measures[last_index].right_barline();
        let mut new_measures = Vec::with_capacity(new_ids.len());
        for (index, (measure_id, duration)) in new_ids.iter().zip(new_durations.iter()).enumerate()
        {
            let left = if index == 0 {
                first_left
            } else {
                Barline::Single
            };
            let right = if index + 1 == new_ids.len() {
                last_right
            } else {
                Barline::Single
            };
            let mut measure =
                Measure::new(*measure_id, self.nominal.clone(), *duration, left, right)
                    .map_err(|error| CommandError::internal(error.to_string()))?;
            if index + 1 == new_ids.len() && has_remainder {
                measure.set_compensation(true);
            }
            new_measures.push(measure);
        }

        let mut plan = Plan {
            first_index,
            last_index,
            old_starts,
            old_to_new_id,
            new_starts,
            new_ids,
            new_measures,
            fragments: FragmentPlan::default(),
        };

        if score
            .sections
            .iter()
            .any(|section| plan.old_starts.contains_key(&section.start_measure))
        {
            return Err(CommandError::InvalidArgument(
                "Im Bereich beginnt ein Abschnitt; Abschnittsgrenzen werden von dieser konservativen Umverteilung noch nicht umgesetzt".to_owned(),
            ));
        }
        for link in &score.form_links {
            check_protected_anchor(score, &plan, link.start, "Formeintrag")?;
            if let Some(end) = link.end {
                check_protected_anchor(score, &plan, end, "Formeintrag")?;
            }
        }
        for view in &document.views {
            for view_break in &view.local_breaks {
                check_protected_anchor(score, &plan, view_break.anchor, "Sichtumbruch")?;
            }
        }
        for tuplet in &score.tuplets {
            let start = score.time_of_anchor(tuplet.start)?;
            let end = score.time_of_anchor(tuplet.end)?;
            if plan.crosses_inner_boundary(start, end) {
                return Err(CommandError::InvalidArgument(format!(
                    "Teilung {} würde von einer neuen Taktgrenze geschnitten",
                    tuplet.id()
                )));
            }
        }
        if let Some(saved) = &self.saved_fragments {
            plan.fragments = saved.clone();
            return Ok(plan);
        }
        for instrument in &score.instruments {
            for staff in &instrument.staves {
                for staff_measure in &staff.measures {
                    let Some(old_start) = plan.old_starts.get(&staff_measure.measure_id).copied()
                    else {
                        continue;
                    };
                    for events in &staff_measure.voices.voices {
                        for event in events {
                            let start = old_start.checked_add(event.offset).map_err(|_| {
                                CommandError::internal("Zeitüberlauf bei der Umverteilung")
                            })?;
                            let end =
                                start
                                    .checked_add(score.event_duration(event)?)
                                    .map_err(|_| {
                                        CommandError::internal("Zeitüberlauf bei der Umverteilung")
                                    })?;
                            if plan.crosses_inner_boundary(start, end) {
                                plan.split_event(event, start, end)?;
                            }
                        }
                    }
                }
            }
        }
        for mark in &score.marks {
            if let MarkAnchor::EventRange { first, last } = mark.anchor
                && mark.kind == MarkKind::TwoNoteTremolo
                && [first, last]
                    .iter()
                    .any(|id| plan.fragments.replacements.contains_key(id))
            {
                return Err(CommandError::InvalidArgument(
                    "Zweinotentremolo vor der Teilung auflösen".into(),
                ));
            }
        }
        Ok(plan)
    }

    fn apply_plan(
        &self,
        document: &mut Document,
        plan: &Plan,
    ) -> Result<PreviousState, CommandError> {
        let score_index = document
            .scores
            .iter()
            .position(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        let previous_score = document.scores[score_index].clone();
        let previous_views = document.views.clone();
        let result = (|| -> Result<(), CommandError> {
            {
                let score = &mut document.scores[score_index];
                remap_score_anchors(score, plan)?;
                apply_staff_measures(score, plan)?;
                score.measures.splice(
                    plan.first_index..=plan.last_index,
                    plan.new_measures.clone(),
                );
            }
            remap_document_views(&mut document.views, plan)?;
            Ok(())
        })();
        if let Err(error) = result {
            document.scores[score_index] = previous_score;
            document.views = previous_views;
            return Err(error);
        }
        Ok(PreviousState {
            score: previous_score,
            views: previous_views,
        })
    }
}

fn remap_score_anchors(score: &mut Score, plan: &Plan) -> Result<(), CommandError> {
    for mark in &mut score.marks {
        match &mut mark.anchor {
            MarkAnchor::Position { time } => plan.map_anchor(time)?,
            MarkAnchor::TimeSpan { start, end } => {
                plan.map_anchor(start)?;
                plan.map_anchor(end)?;
            }
            MarkAnchor::TwoHeads { first, .. } if mark.kind == MarkKind::Tie => {
                if let Some(id) = plan.fragments.tie_redirects.get(first) {
                    *first = *id;
                }
            }
            MarkAnchor::EventRange { last, .. } | MarkAnchor::Event { event_id: last }
                if matches!(mark.kind, MarkKind::Slur | MarkKind::Breath) =>
            {
                if let Some(end) = plan
                    .fragments
                    .replacements
                    .get(last)
                    .and_then(|parts| parts.last())
                {
                    *last = end.id();
                }
            }
            _ => {}
        }
    }
    score.marks.extend_from_slice(&plan.fragments.new_ties);
    for tuplet in &mut score.tuplets {
        plan.map_anchor(&mut tuplet.start)?;
        plan.map_anchor(&mut tuplet.end)?;
    }
    for link in &mut score.form_links {
        plan.map_anchor(&mut link.start)?;
        if let Some(end) = &mut link.end {
            plan.map_anchor(end)?;
        }
    }
    for instrument in &mut score.instruments {
        for change in &mut instrument.change_lane {
            plan.map_anchor(&mut change.start)?;
            if let Some(end) = &mut change.end {
                plan.map_anchor(end)?;
            }
        }
        for staff in &mut instrument.staves {
            for clef in &mut staff.clef_track {
                plan.map_anchor(&mut clef.anchor)?;
            }
            for key in &mut staff.key_track {
                plan.map_anchor(&mut key.anchor)?;
            }
        }
    }
    Ok(())
}

fn apply_staff_measures(score: &mut Score, plan: &Plan) -> Result<(), CommandError> {
    let score_id = score.id();
    for instrument in &mut score.instruments {
        for staff in &mut instrument.staves {
            if staff.measures.len() <= plan.last_index {
                return Err(CommandError::InvalidTarget(score_id));
            }
            let old_range = staff
                .measures
                .drain(plan.first_index..=plan.last_index)
                .collect::<Vec<_>>();
            let mut new_staff_measures = plan
                .new_ids
                .iter()
                .map(|measure_id| StaffMeasure::empty(*measure_id))
                .collect::<Vec<_>>();
            for mut old_measure in old_range {
                let Some(old_start) = plan.old_starts.get(&old_measure.measure_id).copied() else {
                    return Err(CommandError::InvalidArgument(
                        "Zeilentaktspur und Satztakte sind nicht ausgerichtet".to_owned(),
                    ));
                };
                for voice_index in 0..4 {
                    for mut event in std::mem::take(&mut old_measure.voices.voices[voice_index]) {
                        if let Some(parts) = plan.fragments.replacements.get(&event.id()) {
                            for part in parts {
                                let target = plan
                                    .new_ids
                                    .iter()
                                    .position(|id| *id == part.measure_id)
                                    .ok_or_else(|| {
                                        CommandError::internal("Fragment ohne Zieltakt")
                                    })?;
                                new_staff_measures[target].voices.voices[voice_index]
                                    .push(part.clone());
                            }
                            continue;
                        }
                        let absolute = old_start.checked_add(event.offset).map_err(|_| {
                            CommandError::internal("Zeitüberlauf bei der Umverteilung")
                        })?;
                        let new_index = plan.index_for_time(absolute).ok_or_else(|| {
                            CommandError::internal("Ereignis liegt vor der neuen Taktfolge")
                        })?;
                        event.measure_id = plan.new_ids[new_index];
                        event.offset =
                            absolute
                                .checked_sub(plan.new_starts[new_index])
                                .map_err(|_| {
                                    CommandError::internal("Zeitüberlauf bei der Umverteilung")
                                })?;
                        new_staff_measures[new_index].voices.voices[voice_index].push(event);
                    }
                }
            }
            staff
                .measures
                .splice(plan.first_index..plan.first_index, new_staff_measures);
        }
    }
    Ok(())
}

fn remap_document_views(views: &mut [ScoreView], plan: &Plan) -> Result<(), CommandError> {
    for view in views {
        for view_break in &mut view.local_breaks {
            plan.map_anchor(&mut view_break.anchor)?;
        }
        for object_id in &mut view.excluded {
            if let Some(new_id) = plan.old_to_new_id.get(object_id) {
                *object_id = *new_id;
            }
        }
        deduplicate(&mut view.excluded);
        for position in &mut view.position_overrides {
            if let Some(new_id) = plan.old_to_new_id.get(&position.object_id) {
                position.object_id = *new_id;
            }
        }
        let mut seen = HashSet::with_capacity(view.position_overrides.len());
        view.position_overrides
            .retain(|position| seen.insert(position.object_id));
    }
    Ok(())
}

fn deduplicate(ids: &mut Vec<ObjectId>) {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.retain(|id| seen.insert(*id));
}

fn remap_context(context: &mut CommandContext, plan: &Plan) -> Result<(), CommandError> {
    if let Some(range) = &mut context.selection.range {
        plan.map_anchor(&mut range.start)?;
        plan.map_anchor(&mut range.end)?;
    }
    for object_id in &mut context.selection.object_ids {
        if let Some(new_id) = plan.old_to_new_id.get(object_id) {
            *object_id = *new_id;
        }
    }
    deduplicate(&mut context.selection.object_ids);
    for measure_id in &mut context.selection.measure_ids {
        if let Some(new_id) = plan.old_to_new_id.get(measure_id) {
            *measure_id = *new_id;
        }
    }
    deduplicate(&mut context.selection.measure_ids);
    if let Some(cursor) = &mut context.cursor
        && let Some((measure_id, offset)) = plan.position(cursor.measure_id, cursor.offset)?
    {
        cursor.measure_id = measure_id;
        cursor.offset = offset;
    }
    Ok(())
}

impl EditCommand for RedistributeMeasuresCommand {
    fn metadata(&self) -> CommandMetadata {
        CommandMetadata {
            id: "measure.redistribute_preserve_time",
            name_german: "Taktfolge mit Zeiterhalt umverteilen",
            name_english: "Redistribute measures preserving time",
            aliases_german: &[
                "Taktart ändern (Zeiten erhalten)",
                "Takte umverteilen",
                "Taktlänge ändern",
            ],
            aliases_english: &[
                "change time signature preserving time",
                "redistribute measures",
            ],
            category: CommandCategory::Rhythm,
            keywords: &[
                "takt",
                "taktart",
                "umverteilen",
                "zeiten",
                "measure",
                "redistribute",
            ],
            default_shortcut: None,
            dirty: DirtyAreas::MUSIC_AND_SELECTION,
        }
    }

    fn preview(&self, document: &Document) -> Result<CommandPreview, CommandError> {
        let plan = self.plan(document)?;
        let mut affected_objects = vec![self.first_measure_id, self.last_measure_id];
        let mut split: Vec<_> = plan.fragments.replacements.keys().copied().collect();
        split.sort_by_key(|id| id.to_string());
        affected_objects.extend(split);
        affected_objects.extend(plan.new_ids);
        Ok(CommandPreview {
            summary: "Taktfolge mit Zeiterhalt umverteilen".to_owned(),
            confirmation_required: !plan.fragments.replacements.is_empty(),
            affected_objects,
        })
    }

    fn execute(
        &mut self,
        document: &mut Document,
        context: &mut CommandContext,
    ) -> Result<(), CommandError> {
        if self.previous.is_some() {
            return Err(CommandError::internal(
                "Taktfolge wurde bereits in dieser Sitzung umverteilt",
            ));
        }
        let plan = self.plan(document)?;
        let mut context_after = context.clone();
        remap_context(&mut context_after, &plan)?;
        let previous = self.apply_plan(document, &plan)?;
        *context = context_after;
        self.saved_fragments = Some(plan.fragments);
        self.previous = Some(previous);
        Ok(())
    }

    fn undo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        let previous = self
            .previous
            .as_ref()
            .ok_or_else(|| CommandError::internal("Taktfolge wurde nicht umverteilt"))?;
        let index = document
            .scores
            .iter()
            .position(|score| score.id() == self.score_id)
            .ok_or(CommandError::InvalidTarget(self.score_id))?;
        document.scores[index] = previous.score.clone();
        document.views = previous.views.clone();
        Ok(())
    }

    fn redo(&mut self, document: &mut Document) -> Result<(), CommandError> {
        if self.previous.is_none() {
            return Err(CommandError::internal("Taktfolge wurde nicht umverteilt"));
        }
        let plan = self.plan(document)?;
        let _ = self.apply_plan(document, &plan)?;
        Ok(())
    }
}
