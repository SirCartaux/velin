//! Invariantenprüfung des Dokumentmodells.

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fmt;

use crate::content::{Event, EventKind};
use crate::error::ModelError;
use crate::mark::{MarkAnchor, MarkKind, MarkScope};
use crate::meter::measure_starts;
use crate::rhythm::{MAX_TUPLET_LEVELS, notated_duration};
use crate::structure::{Document, Score, Staff, VoiceNumber};
use crate::view::{ScoreView, ViewKind};
use crate::{NoteHead, ObjectId, TimeAnchor, Tuplet};
use velin_time::{Rational64, TimeError};

const VOICES: [VoiceNumber; 4] = [
    VoiceNumber::ONE,
    VoiceNumber::TWO,
    VoiceNumber::THREE,
    VoiceNumber::FOUR,
];

/// Kennung einer verletzten Modellinvariante.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValidationCode {
    /// Eine Identität wurde mehrfach verwendet.
    DuplicateId,
    /// Die Schemaversion wird nicht unterstützt.
    UnsupportedSchema,
    /// Das Dokument enthält keinen Satz.
    EmptyDocument,
    /// Ein Satz enthält keinen Takt.
    EmptyMeasureList,
    /// Ein Satz enthält kein Instrument.
    EmptyInstrumentList,
    /// Ein Instrument enthält keine Zeile.
    EmptyStaffList,
    /// Ein Instrument hat leere Pflichtangaben.
    InvalidInstrument,
    /// Eine Taktlänge oder ein Taktzustand ist ungültig.
    InvalidMeasure,
    /// Eine Taktartgruppe, ihre Dauer oder eine Sektion ist ungültig.
    InvalidSection,
    /// Eine Sektion ist nicht korrekt mit Takt und Nummerierung verbunden.
    InvalidSectionOrder,
    /// Ein Zeitanker liegt außerhalb seines Takts oder gehört nicht zum Satz.
    InvalidAnchor,
    /// Ein Zeitsummenlauf ist übergelaufen.
    TimeOverflow,
    /// Die Taktspur einer Zeile passt nicht zu den globalen Takten.
    InvalidStaffTrack,
    /// Der Zeileneigentümer passt nicht zum Instrument.
    StaffOwnerMismatch,
    /// Eine verknüpfte Zeile verweist auf sich selbst oder bildet einen Zyklus.
    LinkedStaffCycle,
    /// Eine verknüpfte Zeile enthält eigene Ereignisse.
    LinkedStaffHasEvents,
    /// Eine referenzierte Identität existiert nicht.
    MissingReference,
    /// Eine Teilung insgesamt ist ungültig.
    InvalidTuplet,
    /// Elternbeziehung, Tiefe oder Überlappung einer Teilung sind ungültig.
    InvalidTupletHierarchy,
    /// Die Teilungskette eines Ereignisses ist ungültig.
    InvalidTupletChain,
    /// Ein Ereignis liegt nicht vollständig in einer von ihm referenzierten Teilung.
    InvalidTupletCoverage,
    /// Der Kontext eines Ereignisses (Zeile, Takt, Stimme) ist inkonsistent.
    EventContextMismatch,
    /// Ein Ereignis begann vor dem Taktanfang.
    EventOffsetInvalid,
    /// Ein Ereignis endet hinter dem Taktende.
    EventOutsideMeasure,
    /// Die Ereignisse einer Stimme sind nicht nach Einsatz sortiert.
    EventOrder,
    /// Zwei Ereignisse derselben Stimme überlappen.
    EventOverlap,
    /// Ein Akkord hat keinen Kopf.
    EmptyChord,
    /// Ein Kopf verweist nicht auf den Akkord, in dem er liegt.
    HeadChordMismatch,
    /// Tonhöhe oder Zusatzdaten eines Kopfes sind ungültig.
    InvalidNoteHead,
    /// Vorschlagsgruppen sind unzulässig strukturiert.
    InvalidGraceGroup,
    /// Weitere Ereignisnutzdaten sind ungültig.
    InvalidEventContent,
    /// Ein Zeichen oder seine Anker sind ungültig.
    InvalidMark,
    /// Der Geltungsbereich eines Zeichens ist ungültig.
    InvalidMarkScope,
    /// Eine Halteverbindung ist unzulässig.
    InvalidTie,
    /// Eine Sicht ist ungültig.
    InvalidView,
    /// Die Masteransicht fehlt.
    MissingMasterView,
    /// Es gibt keine oder mehr als eine Masteransicht, oder sie hat die falsche Art.
    MasterViewInvalid,
}

impl ValidationCode {
    /// Gibt eine maschinenlesbare Kennung zurück.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DuplicateId => "duplicate-id",
            Self::UnsupportedSchema => "unsupported-schema",
            Self::EmptyDocument => "empty-document",
            Self::EmptyMeasureList => "empty-measure-list",
            Self::EmptyInstrumentList => "empty-instrument-list",
            Self::EmptyStaffList => "empty-staff-list",
            Self::InvalidInstrument => "invalid-instrument",
            Self::InvalidMeasure => "invalid-measure",
            Self::InvalidSection => "invalid-section",
            Self::InvalidSectionOrder => "invalid-section-order",
            Self::InvalidAnchor => "invalid-anchor",
            Self::TimeOverflow => "time-overflow",
            Self::InvalidStaffTrack => "invalid-staff-track",
            Self::StaffOwnerMismatch => "staff-owner-mismatch",
            Self::LinkedStaffCycle => "linked-staff-cycle",
            Self::LinkedStaffHasEvents => "linked-staff-has-events",
            Self::MissingReference => "missing-reference",
            Self::InvalidTuplet => "invalid-tuplet",
            Self::InvalidTupletHierarchy => "invalid-tuplet-hierarchy",
            Self::InvalidTupletChain => "invalid-tuplet-chain",
            Self::InvalidTupletCoverage => "invalid-tuplet-coverage",
            Self::EventContextMismatch => "event-context-mismatch",
            Self::EventOffsetInvalid => "event-offset-invalid",
            Self::EventOutsideMeasure => "event-outside-measure",
            Self::EventOrder => "event-order",
            Self::EventOverlap => "event-overlap",
            Self::EmptyChord => "empty-chord",
            Self::HeadChordMismatch => "head-chord-mismatch",
            Self::InvalidNoteHead => "invalid-note-head",
            Self::InvalidGraceGroup => "invalid-grace-group",
            Self::InvalidEventContent => "invalid-event-content",
            Self::InvalidMark => "invalid-mark",
            Self::InvalidMarkScope => "invalid-mark-scope",
            Self::InvalidTie => "invalid-tie",
            Self::InvalidView => "invalid-view",
            Self::MissingMasterView => "missing-master-view",
            Self::MasterViewInvalid => "master-view-invalid",
        }
    }
}

impl fmt::Display for ValidationCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Eine Verletzung einer Modellinvariante.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ValidationError {
    code: ValidationCode,
    object: Option<ObjectId>,
}

impl ValidationError {
    /// Erzeugt einen Validierungsfehler mit Kennung und optionalem Objekt.
    #[must_use]
    pub const fn new(code: ValidationCode, object: Option<ObjectId>) -> Self {
        Self { code, object }
    }

    /// Gibt die Kennung der verletzten Invariante zurück.
    #[must_use]
    pub const fn code(self) -> ValidationCode {
        self.code
    }

    /// Gibt das betroffene Objekt zurück, sofern bekannt.
    #[must_use]
    pub const fn object(self) -> Option<ObjectId> {
        self.object
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.object {
            Some(object) => write!(formatter, "{} ({object})", self.code),
            None => write!(formatter, "{}", self.code),
        }
    }
}

impl Error for ValidationError {}

impl From<TimeError> for ValidationError {
    fn from(_value: TimeError) -> Self {
        Self::new(ValidationCode::TimeOverflow, None)
    }
}

fn invalid(code: ValidationCode) -> ValidationError {
    ValidationError::new(code, None)
}

fn invalid_at(code: ValidationCode, object: ObjectId) -> ValidationError {
    ValidationError::new(code, Some(object))
}

fn insert_id(ids: &mut HashSet<ObjectId>, id: ObjectId) -> Result<(), ValidationError> {
    if ids.insert(id) {
        Ok(())
    } else {
        Err(invalid_at(ValidationCode::DuplicateId, id))
    }
}

#[derive(Clone, Copy)]
struct EventRecord {
    start: Rational64,
    end: Rational64,
}

#[derive(Clone, Copy)]
enum HeadLocation<'a> {
    Event {
        event: &'a Event,
        head: &'a NoteHead,
    },
    Grace {
        head: &'a NoteHead,
    },
}

impl<'a> HeadLocation<'a> {
    fn head(self) -> &'a NoteHead {
        match self {
            Self::Event { head, .. } | Self::Grace { head, .. } => head,
        }
    }

    fn event(self) -> Option<&'a Event> {
        match self {
            Self::Event { event, .. } => Some(event),
            Self::Grace { .. } => None,
        }
    }
}

struct Timeline {
    starts: Vec<Rational64>,
    total: Rational64,
}

fn timeline(score: &Score) -> Result<Timeline, ValidationError> {
    let starts =
        measure_starts(&score.measures).map_err(|_| invalid(ValidationCode::TimeOverflow))?;
    let Some(last_start) = starts.last().copied() else {
        return Err(invalid(ValidationCode::EmptyMeasureList));
    };
    let Some(last_measure) = score.measures.last() else {
        return Err(invalid(ValidationCode::EmptyMeasureList));
    };
    let total = last_start
        .checked_add(last_measure.effective_duration())
        .map_err(|_| invalid(ValidationCode::TimeOverflow))?;
    Ok(Timeline { starts, total })
}

fn resolve_anchor(
    score: &Score,
    measure_indices: &HashMap<ObjectId, usize>,
    timeline: &Timeline,
    anchor: TimeAnchor,
) -> Result<Rational64, ValidationError> {
    match anchor {
        TimeAnchor::Measure {
            measure_id, offset, ..
        } => {
            let Some(&index) = measure_indices.get(&measure_id) else {
                return Err(invalid_at(ValidationCode::MissingReference, measure_id));
            };
            if offset.is_negative() || offset >= score.measures[index].effective_duration() {
                return Err(invalid(ValidationCode::InvalidAnchor));
            }
            timeline.starts[index]
                .checked_add(offset)
                .map_err(|_| invalid(ValidationCode::TimeOverflow))
        }
        TimeAnchor::ScoreEnd { score_id } => {
            if score_id != score.id() {
                return Err(invalid(ValidationCode::InvalidAnchor));
            }
            Ok(timeline.total)
        }
    }
}

fn event_duration(
    event: &Event,
    tuplets: &HashMap<ObjectId, &Tuplet>,
) -> Result<Rational64, ValidationError> {
    if event.tuplet_ids.len() > MAX_TUPLET_LEVELS {
        return Err(invalid_at(ValidationCode::InvalidTupletChain, event.id()));
    }
    let mut ratios = Vec::with_capacity(event.tuplet_ids.len());
    let mut previous: Option<ObjectId> = None;
    for (index, tuplet_id) in event.tuplet_ids.iter().enumerate() {
        let Some(tuplet) = tuplets.get(tuplet_id) else {
            return Err(invalid_at(ValidationCode::InvalidTupletChain, event.id()));
        };
        if tuplet.staff_id != event.staff_id || tuplet.voice != event.voice {
            return Err(invalid_at(ValidationCode::InvalidTupletChain, event.id()));
        }
        if index == 0 {
            if tuplet.parent.is_some() {
                return Err(invalid_at(ValidationCode::InvalidTupletChain, event.id()));
            }
        } else if tuplet.parent != previous {
            return Err(invalid_at(ValidationCode::InvalidTupletChain, event.id()));
        }
        ratios.push(tuplet.ratio);
        previous = Some(*tuplet_id);
    }
    notated_duration(event.base_value, event.dots, &ratios).map_err(|error| match error {
        ModelError::Time(_) => invalid(ValidationCode::TimeOverflow),
        ModelError::TooManyTupletLevels(_) => {
            invalid_at(ValidationCode::InvalidTupletChain, event.id())
        }
        _ => invalid_at(ValidationCode::InvalidEventContent, event.id()),
    })
}

fn intervals_overlap(
    left_start: Rational64,
    left_end: Rational64,
    right_start: Rational64,
    right_end: Rational64,
) -> bool {
    left_start < right_end && right_start < left_end
}

fn validate_score(score: &Score, ids: &mut HashSet<ObjectId>) -> Result<(), ValidationError> {
    insert_id(ids, score.id())?;
    if score.measures.is_empty() {
        return Err(invalid(ValidationCode::EmptyMeasureList));
    }
    if score.instruments.is_empty() {
        return Err(invalid(ValidationCode::EmptyInstrumentList));
    }

    let mut measure_indices = HashMap::with_capacity(score.measures.len());
    for (index, measure) in score.measures.iter().enumerate() {
        insert_id(ids, measure.id())?;
        if !measure.effective_duration().is_positive() {
            return Err(invalid_at(ValidationCode::InvalidMeasure, measure.id()));
        }
        if measure_indices.insert(measure.id(), index).is_some() {
            return Err(invalid_at(ValidationCode::DuplicateId, measure.id()));
        }
    }

    let mut instrument_ids = HashSet::new();
    let mut staff_map: HashMap<ObjectId, &Staff> = HashMap::new();
    for instrument in &score.instruments {
        insert_id(ids, instrument.id())?;
        instrument_ids.insert(instrument.id());
        if instrument.profile_id.trim().is_empty() || instrument.long_name.trim().is_empty() {
            return Err(invalid_at(
                ValidationCode::InvalidInstrument,
                instrument.id(),
            ));
        }
        if instrument.staves.is_empty() {
            return Err(invalid_at(ValidationCode::EmptyStaffList, instrument.id()));
        }
        for staff in &instrument.staves {
            insert_id(ids, staff.id())?;
            if staff.owner_instrument != instrument.id() {
                return Err(invalid_at(ValidationCode::StaffOwnerMismatch, staff.id()));
            }
            if staff_map.insert(staff.id(), staff).is_some() {
                return Err(invalid_at(ValidationCode::DuplicateId, staff.id()));
            }
        }
    }

    let mut section_map = HashMap::new();
    for section in &score.sections {
        insert_id(ids, section.id())?;
        if section
            .pause_before_seconds
            .is_some_and(|pause| pause.is_negative())
        {
            return Err(invalid_at(ValidationCode::InvalidSection, section.id()));
        }
        if section.name.trim().is_empty() {
            return Err(invalid_at(ValidationCode::InvalidSection, section.id()));
        }
        section_map.insert(section.id(), section);
    }

    let mut previous_section_start = None;
    for section in &score.sections {
        let Some(&measure_index) = measure_indices.get(&section.start_measure) else {
            return Err(invalid_at(
                ValidationCode::MissingReference,
                section.start_measure,
            ));
        };
        if previous_section_start.is_some_and(|previous| measure_index <= previous) {
            return Err(invalid_at(
                ValidationCode::InvalidSectionOrder,
                section.id(),
            ));
        }
        previous_section_start = Some(measure_index);
    }

    for measure in &score.measures {
        if let Some(section_id) = measure.section() {
            let Some(section) = section_map.get(&section_id) else {
                return Err(invalid_at(ValidationCode::MissingReference, section_id));
            };
            if section.start_measure != measure.id() {
                return Err(invalid_at(
                    ValidationCode::InvalidSectionOrder,
                    section.id(),
                ));
            }
        }
    }

    let mut tuplets = HashMap::with_capacity(score.tuplets.len());
    for tuplet in &score.tuplets {
        insert_id(ids, tuplet.id())?;
        tuplets.insert(tuplet.id(), tuplet);
    }
    for mark in &score.marks {
        insert_id(ids, mark.id())?;
    }

    for instrument in &score.instruments {
        for staff in &instrument.staves {
            if staff.measures.len() != score.measures.len() {
                return Err(invalid_at(ValidationCode::InvalidStaffTrack, staff.id()));
            }
            for (index, staff_measure) in staff.measures.iter().enumerate() {
                if staff_measure.measure_id != score.measures[index].id() {
                    return Err(invalid_at(ValidationCode::InvalidStaffTrack, staff.id()));
                }
            }
            if let Some(source) = staff.source {
                if source == staff.id() {
                    return Err(invalid_at(ValidationCode::LinkedStaffCycle, staff.id()));
                }
                if !staff_map.contains_key(&source) {
                    return Err(invalid_at(ValidationCode::MissingReference, source));
                }
                if staff
                    .measures
                    .iter()
                    .flat_map(|staff_measure| staff_measure.voices.voices.iter())
                    .any(|events| !events.is_empty())
                {
                    return Err(invalid_at(ValidationCode::LinkedStaffHasEvents, staff.id()));
                }
            }
        }
    }

    for staff in staff_map.values() {
        let mut seen = HashSet::new();
        let mut current = Some(*staff);
        while let Some(current_staff) = current {
            if !seen.insert(current_staff.id()) {
                return Err(invalid_at(
                    ValidationCode::LinkedStaffCycle,
                    current_staff.id(),
                ));
            }
            current = current_staff
                .source
                .and_then(|source_id| staff_map.get(&source_id).copied());
        }
    }

    let mut events = HashMap::new();
    let mut event_records = HashMap::new();
    let mut heads: HashMap<ObjectId, HeadLocation<'_>> = HashMap::new();

    for instrument in &score.instruments {
        for staff in &instrument.staves {
            for staff_measure in &staff.measures {
                for (voice_index, voice_events) in staff_measure.voices.voices.iter().enumerate() {
                    let expected_voice = VOICES[voice_index];
                    for event in voice_events {
                        insert_id(ids, event.id())?;
                        if events.insert(event.id(), event).is_some() {
                            return Err(invalid_at(ValidationCode::DuplicateId, event.id()));
                        }
                        if event.staff_id != staff.id()
                            || event.measure_id != staff_measure.measure_id
                            || event.voice != expected_voice
                        {
                            return Err(invalid_at(
                                ValidationCode::EventContextMismatch,
                                event.id(),
                            ));
                        }
                        if event
                            .execution
                            .absolute_velocity
                            .is_some_and(|velocity| velocity > 127)
                        {
                            return Err(invalid_at(
                                ValidationCode::InvalidEventContent,
                                event.id(),
                            ));
                        }

                        match &event.kind {
                            EventKind::Chord { heads: chord_heads } => {
                                if chord_heads.is_empty() {
                                    return Err(invalid_at(ValidationCode::EmptyChord, event.id()));
                                }
                                for head in chord_heads {
                                    insert_id(ids, head.id())?;
                                    if head.chord_id != event.id() {
                                        return Err(invalid_at(
                                            ValidationCode::HeadChordMismatch,
                                            head.id(),
                                        ));
                                    }
                                    validate_head(head)?;
                                    if heads
                                        .insert(head.id(), HeadLocation::Event { event, head })
                                        .is_some()
                                    {
                                        return Err(invalid_at(
                                            ValidationCode::DuplicateId,
                                            head.id(),
                                        ));
                                    }
                                }
                            }
                            EventKind::Rest(_) => {
                                if !event.grace.is_empty() {
                                    return Err(invalid_at(
                                        ValidationCode::InvalidGraceGroup,
                                        event.id(),
                                    ));
                                }
                            }
                        }

                        let mut before = false;
                        let mut after = false;
                        for group in &event.grace {
                            insert_id(ids, group.id())?;
                            if group.notes.is_empty() {
                                return Err(invalid_at(
                                    ValidationCode::InvalidGraceGroup,
                                    group.id(),
                                ));
                            }
                            match group.placement {
                                crate::GracePlacement::Before => {
                                    if before {
                                        return Err(invalid_at(
                                            ValidationCode::InvalidGraceGroup,
                                            group.id(),
                                        ));
                                    }
                                    before = true;
                                }
                                crate::GracePlacement::After => {
                                    if after {
                                        return Err(invalid_at(
                                            ValidationCode::InvalidGraceGroup,
                                            group.id(),
                                        ));
                                    }
                                    after = true;
                                }
                            }
                            if !matches!(event.kind, EventKind::Chord { .. }) {
                                return Err(invalid_at(
                                    ValidationCode::InvalidGraceGroup,
                                    group.id(),
                                ));
                            }
                            for note in &group.notes {
                                insert_id(ids, note.id())?;
                                if note.heads.is_empty() {
                                    return Err(invalid_at(ValidationCode::EmptyChord, note.id()));
                                }
                                for head in &note.heads {
                                    insert_id(ids, head.id())?;
                                    if head.chord_id != note.id() {
                                        return Err(invalid_at(
                                            ValidationCode::HeadChordMismatch,
                                            head.id(),
                                        ));
                                    }
                                    validate_head(head)?;
                                    if heads
                                        .insert(head.id(), HeadLocation::Grace { head })
                                        .is_some()
                                    {
                                        return Err(invalid_at(
                                            ValidationCode::DuplicateId,
                                            head.id(),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let timeline = timeline(score)?;

    let mut tuplet_intervals: HashMap<ObjectId, (Rational64, Rational64)> =
        HashMap::with_capacity(score.tuplets.len());
    for tuplet in &score.tuplets {
        if !staff_map.contains_key(&tuplet.staff_id) {
            return Err(invalid_at(
                ValidationCode::MissingReference,
                tuplet.staff_id,
            ));
        }
        let start = resolve_anchor(score, &measure_indices, &timeline, tuplet.start)?;
        let end = resolve_anchor(score, &measure_indices, &timeline, tuplet.end)?;
        if start >= end {
            return Err(invalid_at(ValidationCode::InvalidTuplet, tuplet.id()));
        }
        tuplet_intervals.insert(tuplet.id(), (start, end));
    }

    for tuplet in &score.tuplets {
        if let Some(parent_id) = tuplet.parent {
            let Some(parent) = tuplets.get(&parent_id) else {
                return Err(invalid_at(
                    ValidationCode::InvalidTupletHierarchy,
                    tuplet.id(),
                ));
            };
            if parent.staff_id != tuplet.staff_id || parent.voice != tuplet.voice {
                return Err(invalid_at(
                    ValidationCode::InvalidTupletHierarchy,
                    tuplet.id(),
                ));
            }
            let (parent_start, parent_end) = tuplet_intervals[&parent_id];
            let (start, end) = tuplet_intervals[&tuplet.id()];
            if start < parent_start || end > parent_end {
                return Err(invalid_at(
                    ValidationCode::InvalidTupletHierarchy,
                    tuplet.id(),
                ));
            }
        }
        let mut depth = 0_usize;
        let mut current = Some(tuplet);
        let mut seen = HashSet::new();
        while let Some(current_tuplet) = current {
            if !seen.insert(current_tuplet.id()) {
                return Err(invalid_at(
                    ValidationCode::InvalidTupletHierarchy,
                    tuplet.id(),
                ));
            }
            depth += 1;
            if depth > MAX_TUPLET_LEVELS {
                return Err(invalid_at(
                    ValidationCode::InvalidTupletHierarchy,
                    tuplet.id(),
                ));
            }
            current = current_tuplet
                .parent
                .and_then(|parent_id| tuplets.get(&parent_id).copied());
        }
    }

    for left_index in 0..score.tuplets.len() {
        for right_index in (left_index + 1)..score.tuplets.len() {
            let left = &score.tuplets[left_index];
            let right = &score.tuplets[right_index];
            if left.staff_id != right.staff_id || left.voice != right.voice {
                continue;
            }
            let left_is_ancestor = is_ancestor(left.id(), right, &tuplets);
            let right_is_ancestor = is_ancestor(right.id(), left, &tuplets);
            if left_is_ancestor || right_is_ancestor {
                continue;
            }
            let (left_start, left_end) = tuplet_intervals[&left.id()];
            let (right_start, right_end) = tuplet_intervals[&right.id()];
            if intervals_overlap(left_start, left_end, right_start, right_end) {
                return Err(invalid_at(
                    ValidationCode::InvalidTupletHierarchy,
                    left.id(),
                ));
            }
        }
    }

    for instrument in &score.instruments {
        for staff in &instrument.staves {
            for staff_measure in &staff.measures {
                let Some(&measure_index) = measure_indices.get(&staff_measure.measure_id) else {
                    return Err(invalid_at(
                        ValidationCode::MissingReference,
                        staff_measure.measure_id,
                    ));
                };
                let measure = &score.measures[measure_index];
                for (voice_index, voice_events) in staff_measure.voices.voices.iter().enumerate() {
                    let _voice = VOICES[voice_index];
                    let mut previous_start: Option<Rational64> = None;
                    let mut previous_end: Option<Rational64> = None;
                    for event in voice_events {
                        if event.offset.is_negative() {
                            return Err(invalid_at(ValidationCode::EventOffsetInvalid, event.id()));
                        }
                        let duration = event_duration(event, &tuplets)?;
                        let local_end = event
                            .offset
                            .checked_add(duration)
                            .map_err(|_| invalid_at(ValidationCode::TimeOverflow, event.id()))?;
                        if local_end > measure.effective_duration() {
                            return Err(invalid_at(
                                ValidationCode::EventOutsideMeasure,
                                event.id(),
                            ));
                        }
                        let start = timeline.starts[measure_index]
                            .checked_add(event.offset)
                            .map_err(|_| invalid_at(ValidationCode::TimeOverflow, event.id()))?;
                        let end = start
                            .checked_add(duration)
                            .map_err(|_| invalid_at(ValidationCode::TimeOverflow, event.id()))?;
                        if previous_start.is_some_and(|previous| start < previous) {
                            return Err(invalid_at(ValidationCode::EventOrder, event.id()));
                        }
                        if previous_end.is_some_and(|previous| start < previous) {
                            return Err(invalid_at(ValidationCode::EventOverlap, event.id()));
                        }
                        for tuplet_id in &event.tuplet_ids {
                            let Some((tuplet_start, tuplet_end)) = tuplet_intervals.get(tuplet_id)
                            else {
                                return Err(invalid_at(
                                    ValidationCode::InvalidTupletChain,
                                    event.id(),
                                ));
                            };
                            if start < *tuplet_start || end > *tuplet_end {
                                return Err(invalid_at(
                                    ValidationCode::InvalidTupletCoverage,
                                    event.id(),
                                ));
                            }
                        }
                        for tuplet in &score.tuplets {
                            if tuplet.staff_id != event.staff_id || tuplet.voice != event.voice {
                                continue;
                            }
                            let (tuplet_start, tuplet_end) = tuplet_intervals[&tuplet.id()];
                            let overlaps = intervals_overlap(start, end, tuplet_start, tuplet_end);
                            if overlaps && (start < tuplet_start || end > tuplet_end) {
                                return Err(invalid_at(
                                    ValidationCode::InvalidTupletCoverage,
                                    event.id(),
                                ));
                            }
                            if start >= tuplet_start
                                && end <= tuplet_end
                                && !event.tuplet_ids.contains(&tuplet.id())
                            {
                                return Err(invalid_at(
                                    ValidationCode::InvalidTupletChain,
                                    event.id(),
                                ));
                            }
                        }
                        previous_start = Some(start);
                        previous_end = Some(end);
                        if event_records
                            .insert(event.id(), EventRecord { start, end })
                            .is_some()
                        {
                            return Err(invalid_at(ValidationCode::DuplicateId, event.id()));
                        }
                    }
                }
            }
        }
    }

    let mut outgoing_ties: HashMap<ObjectId, ObjectId> = HashMap::new();
    let mut incoming_ties: HashMap<ObjectId, ObjectId> = HashMap::new();
    for mark in &score.marks {
        if mark.kind.anchor_kind() != mark.anchor.kind() {
            return Err(invalid_at(ValidationCode::InvalidMark, mark.id()));
        }
        if mark.kind.is_line() && mark.line.is_none() {
            return Err(invalid_at(ValidationCode::InvalidMark, mark.id()));
        }
        validate_scope(mark.scope, mark.id(), &instrument_ids, &staff_map)?;
        match mark.anchor {
            MarkAnchor::Head { head_id } => {
                if !heads.contains_key(&head_id) {
                    return Err(invalid_at(ValidationCode::MissingReference, head_id));
                }
            }
            MarkAnchor::Event { event_id } => {
                if !events.contains_key(&event_id) {
                    return Err(invalid_at(ValidationCode::MissingReference, event_id));
                }
            }
            MarkAnchor::TwoHeads { first, second } => {
                if first == second {
                    return Err(invalid_at(ValidationCode::InvalidMark, mark.id()));
                }
                let Some(first_location) = heads.get(&first) else {
                    return Err(invalid_at(ValidationCode::MissingReference, first));
                };
                let Some(second_location) = heads.get(&second) else {
                    return Err(invalid_at(ValidationCode::MissingReference, second));
                };
                if mark.kind == MarkKind::Tie {
                    validate_tie(
                        mark.id(),
                        *first_location,
                        *second_location,
                        &event_records,
                        &mut outgoing_ties,
                        &mut incoming_ties,
                    )?;
                }
            }
            MarkAnchor::EventRange { first, last } => {
                let Some(first_event) = events.get(&first) else {
                    return Err(invalid_at(ValidationCode::MissingReference, first));
                };
                let Some(last_event) = events.get(&last) else {
                    return Err(invalid_at(ValidationCode::MissingReference, last));
                };
                let first_record = event_records.get(&first_event.id());
                let last_record = event_records.get(&last_event.id());
                if let (Some(first_record), Some(last_record)) = (first_record, last_record)
                    && first_record.start > last_record.start
                {
                    return Err(invalid_at(ValidationCode::InvalidMark, mark.id()));
                }
            }
            MarkAnchor::Position { time } => {
                resolve_anchor(score, &measure_indices, &timeline, time)?;
            }
            MarkAnchor::TimeSpan { start, end } => {
                let start_time = resolve_anchor(score, &measure_indices, &timeline, start)?;
                let end_time = resolve_anchor(score, &measure_indices, &timeline, end)?;
                if start_time >= end_time {
                    return Err(invalid_at(ValidationCode::InvalidMark, mark.id()));
                }
            }
        }
    }

    Ok(())
}

fn is_ancestor(
    candidate_ancestor: ObjectId,
    descendant: &Tuplet,
    tuplets: &HashMap<ObjectId, &Tuplet>,
) -> bool {
    let mut current = descendant.parent;
    while let Some(parent_id) = current {
        if parent_id == candidate_ancestor {
            return true;
        }
        current = tuplets.get(&parent_id).and_then(|tuplet| tuplet.parent);
    }
    false
}

fn validate_head(head: &NoteHead) -> Result<(), ValidationError> {
    if head.sounding.semitones().is_negative() {
        return Err(invalid_at(ValidationCode::InvalidNoteHead, head.id()));
    }
    if let Some(string_fret) = head.string_fret
        && !(1..=16).contains(&string_fret.string)
    {
        return Err(invalid_at(ValidationCode::InvalidNoteHead, head.id()));
    }
    if let Some(_accidental) = head.accidental {
        // Das Versetzungszeichen ist ein Darstellungsfeld; die Tonhöhe bleibt
        // unabhängig davon in written/sounding gespeichert.
    }
    Ok(())
}

fn validate_scope(
    scope: MarkScope,
    mark_id: ObjectId,
    instruments: &HashSet<ObjectId>,
    staffs: &HashMap<ObjectId, &Staff>,
) -> Result<(), ValidationError> {
    match scope {
        MarkScope::Default => Ok(()),
        MarkScope::Instrument { instrument_id } => {
            if instruments.contains(&instrument_id) {
                Ok(())
            } else {
                Err(invalid_at(ValidationCode::InvalidMarkScope, mark_id))
            }
        }
        MarkScope::Staff { staff_id } => {
            if staffs.contains_key(&staff_id) {
                Ok(())
            } else {
                Err(invalid_at(ValidationCode::InvalidMarkScope, mark_id))
            }
        }
        MarkScope::Voice { staff_id, .. } => {
            if staffs.contains_key(&staff_id) {
                Ok(())
            } else {
                Err(invalid_at(ValidationCode::InvalidMarkScope, mark_id))
            }
        }
    }
}

fn validate_tie(
    mark_id: ObjectId,
    first: HeadLocation<'_>,
    second: HeadLocation<'_>,
    event_records: &HashMap<ObjectId, EventRecord>,
    outgoing: &mut HashMap<ObjectId, ObjectId>,
    incoming: &mut HashMap<ObjectId, ObjectId>,
) -> Result<(), ValidationError> {
    let Some(first_event) = first.event() else {
        return Err(invalid_at(ValidationCode::InvalidTie, mark_id));
    };
    let Some(second_event) = second.event() else {
        return Err(invalid_at(ValidationCode::InvalidTie, mark_id));
    };
    if first_event.staff_id != second_event.staff_id || first_event.voice != second_event.voice {
        return Err(invalid_at(ValidationCode::InvalidTie, mark_id));
    }
    let Some(first_record) = event_records.get(&first_event.id()) else {
        return Err(invalid_at(ValidationCode::InvalidTie, mark_id));
    };
    let Some(second_record) = event_records.get(&second_event.id()) else {
        return Err(invalid_at(ValidationCode::InvalidTie, mark_id));
    };
    if first_record.end != second_record.start {
        return Err(invalid_at(ValidationCode::InvalidTie, mark_id));
    }
    let same_height = first
        .head()
        .sounding
        .same_height(second.head().sounding)
        .map_err(|_| invalid_at(ValidationCode::TimeOverflow, mark_id))?;
    if !same_height {
        return Err(invalid_at(ValidationCode::InvalidTie, mark_id));
    }
    let first_id = first.head().id();
    let second_id = second.head().id();
    if outgoing.contains_key(&first_id) || incoming.contains_key(&second_id) {
        return Err(invalid_at(ValidationCode::InvalidTie, mark_id));
    }
    outgoing.insert(first_id, second_id);
    incoming.insert(second_id, first_id);
    Ok(())
}

impl Score {
    /// Prüft alle Invarianten dieses Satzes.
    ///
    /// # Errors
    ///
    /// Liefert die erste verletzte [`ValidationCode`] mit dem betroffenen
    /// Objekt.
    pub fn validate(&self) -> Result<(), ValidationError> {
        let mut ids = HashSet::new();
        validate_score(self, &mut ids)
    }

    /// Gibt die Startzeiten aller Takte in ganzen Noten zurück.
    ///
    /// # Errors
    ///
    /// Liefert [`ValidationCode::TimeOverflow`] bei Überlauf.
    pub fn measure_starts(&self) -> Result<Vec<Rational64>, ValidationError> {
        measure_starts(&self.measures).map_err(|_| invalid(ValidationCode::TimeOverflow))
    }

    /// Löst einen Zeitanker gegen diese Takte auf.
    ///
    /// # Errors
    ///
    /// Liefert [`ValidationCode::InvalidAnchor`],
    /// [`ValidationCode::MissingReference`] oder
    /// [`ValidationCode::TimeOverflow`].
    pub fn time_of_anchor(&self, anchor: TimeAnchor) -> Result<Rational64, ValidationError> {
        let mut measure_indices = HashMap::with_capacity(self.measures.len());
        for (index, measure) in self.measures.iter().enumerate() {
            measure_indices.insert(measure.id(), index);
        }
        let timeline = timeline(self)?;
        resolve_anchor(self, &measure_indices, &timeline, anchor)
    }

    /// Berechnet die notierte Dauer eines Ereignisses dieses Satzes.
    ///
    /// Die Teilungskette wird geprüft; die räumliche Takteinschränkung prüft
    /// [`Score::validate`].
    ///
    /// # Errors
    ///
    /// Liefert die Fehler von [`notated_duration`] als [`ValidationError`].
    pub fn event_duration(&self, event: &Event) -> Result<Rational64, ValidationError> {
        let tuplets: HashMap<ObjectId, &Tuplet> = self
            .tuplets
            .iter()
            .map(|tuplet| (tuplet.id(), tuplet))
            .collect();
        event_duration(event, &tuplets)
    }

    /// Gibt die Haltebogenkette ab einem Kopf zurück.
    ///
    /// Die Methode prüft zunächst den Satz. Die Kette beginnt beim angegebenen
    /// Kopf und folgt den Haltebögen in Zeitrichtung.
    ///
    /// # Errors
    ///
    /// Liefert einen Validierungsfehler oder
    /// [`ValidationCode::MissingReference`] für einen unbekannten Kopf.
    pub fn tie_chain(&self, head_id: ObjectId) -> Result<Vec<ObjectId>, ValidationError> {
        self.validate()?;
        let mut starts = HashSet::new();
        for instrument in &self.instruments {
            for staff in &instrument.staves {
                for staff_measure in &staff.measures {
                    for events in &staff_measure.voices.voices {
                        for event in events {
                            if let EventKind::Chord { heads } = &event.kind {
                                for head in heads {
                                    starts.insert(head.id());
                                }
                            }
                        }
                    }
                }
            }
        }
        if !starts.contains(&head_id) {
            return Err(invalid_at(ValidationCode::MissingReference, head_id));
        }
        let mut outgoing = HashMap::new();
        for mark in &self.marks {
            if mark.kind == MarkKind::Tie
                && let MarkAnchor::TwoHeads { first, second } = mark.anchor
            {
                outgoing.insert(first, second);
            }
        }
        let mut chain = vec![head_id];
        let mut current = head_id;
        let mut seen = HashSet::new();
        seen.insert(head_id);
        while let Some(&next) = outgoing.get(&current) {
            if !seen.insert(next) {
                return Err(invalid_at(ValidationCode::InvalidTie, head_id));
            }
            chain.push(next);
            current = next;
        }
        Ok(chain)
    }
}

impl Document {
    /// Prüft alle Invarianten des Dokuments einschließlich der Sichten.
    ///
    /// # Errors
    ///
    /// Liefert die erste verletzte [`ValidationCode`] mit dem betroffenen
    /// Objekt.
    pub fn validate(&self) -> Result<(), ValidationError> {
        let mut ids = HashSet::new();
        insert_id(&mut ids, self.id())?;
        if self.schema != crate::SchemaVersion::CURRENT {
            return Err(invalid(ValidationCode::UnsupportedSchema));
        }
        if self.scores.is_empty() {
            return Err(invalid(ValidationCode::EmptyDocument));
        }
        for score in &self.scores {
            validate_score(score, &mut ids)?;
        }
        for view in &self.views {
            insert_id(&mut ids, view.id())?;
        }
        let mut master_count = 0_usize;
        for view in &self.views {
            if view.kind == ViewKind::Master {
                master_count += 1;
            }
            validate_view(view, &self.scores, &ids)?;
        }
        let Some(master_id) = self.master_view else {
            return Err(invalid(ValidationCode::MissingMasterView));
        };
        let Some(master_view) = self.views.iter().find(|view| view.id() == master_id) else {
            return Err(invalid(ValidationCode::MissingMasterView));
        };
        if master_view.kind != ViewKind::Master || master_count != 1 {
            return Err(invalid_at(
                ValidationCode::MasterViewInvalid,
                master_view.id(),
            ));
        }
        Ok(())
    }
}

fn validate_view(
    view: &ScoreView,
    scores: &[Score],
    ids: &HashSet<ObjectId>,
) -> Result<(), ValidationError> {
    if view.sources.is_empty() {
        return Err(invalid_at(ValidationCode::InvalidView, view.id()));
    }
    let mut seen_scores = HashSet::new();
    for source in &view.sources {
        if !seen_scores.insert(source.score_id) {
            return Err(invalid_at(ValidationCode::InvalidView, view.id()));
        }
        let Some(score) = scores.iter().find(|score| score.id() == source.score_id) else {
            return Err(invalid_at(
                ValidationCode::MissingReference,
                source.score_id,
            ));
        };
        if source.staves.is_empty() {
            return Err(invalid_at(ValidationCode::InvalidView, view.id()));
        }
        let mut seen_staves = HashSet::new();
        for view_staff in &source.staves {
            if !seen_staves.insert(view_staff.staff_id) {
                return Err(invalid_at(ValidationCode::InvalidView, view.id()));
            }
            if score.staff(view_staff.staff_id).is_none() {
                return Err(invalid_at(
                    ValidationCode::MissingReference,
                    view_staff.staff_id,
                ));
            }
        }
    }
    for excluded in &view.excluded {
        if !ids.contains(excluded) {
            return Err(invalid_at(ValidationCode::MissingReference, *excluded));
        }
    }
    Ok(())
}
