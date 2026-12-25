//! Invariantenprüfung des Dokumentmodells.

use crate::quick::{HashMap, HashSet};
use std::error::Error;
use std::fmt;

use crate::attributes::{Clef, KeySignature};
use crate::content::{Event, EventExecution, EventKind};
use crate::error::ModelError;
use crate::form::{FormLink, FormLinkKind, TimeTrackKind};
use crate::mark::{Mark, MarkAnchor, MarkKind, MarkScope};
use crate::meter::measure_starts;
use crate::mixer::{MixerTarget, MixerTrack};
use crate::pitch::PlayingRange;
use crate::resource::{Resource, ResourceKind, ResourceOrigin};
use crate::rhythm::{MAX_TUPLET_LEVELS, notated_duration};
use crate::structure::{Document, Instrument, Score, Staff, VoiceNumber};
use crate::style::{Style, StyleSetting};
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
    /// Ein Stil, seine Basis oder eine lokale Stilabweichung ist ungültig.
    InvalidStyle,
    /// Eine Ressource oder ein Ressourcenverweis ist ungültig.
    InvalidResource,
    /// Ein Mischerstreifen, Zielverweis oder Kanal ist ungültig.
    InvalidMixer,
    /// Ein Eintrag der Instrumentenwechselspur ist ungültig.
    InvalidInstrumentChange,
    /// Ein Notenschlüssel ist ungültig.
    InvalidClef,
    /// Eine Tonart oder Vorzeichnung ist ungültig.
    InvalidKeySignature,
    /// Eine Schlüssel-, Tonart- oder andere Zeilen-/Zeitspur ist ungültig.
    InvalidTrack,
    /// Eine globale Zeitspur ist ungültig.
    InvalidTimeTrack,
    /// Ein Formeintrag oder seine Verknüpfung ist ungültig.
    InvalidFormLink,
    /// Eine Taktlänge oder ein Taktzustand ist ungültig.
    InvalidMeasure,
    /// Eine Taktartgruppe, ihre Dauer oder eine Sektion ist ungültig.
    InvalidSection,
    /// Eine Sektion ist nicht korrekt mit Takt und Nummerierung verbunden.
    InvalidSectionOrder,
    /// Rahmen ohne Ausdehnung oder mit unzulässiger Schriftgröße.
    InvalidFrame,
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
            Self::InvalidStyle => "invalid-style",
            Self::InvalidResource => "invalid-resource",
            Self::InvalidMixer => "invalid-mixer",
            Self::InvalidInstrumentChange => "invalid-instrument-change",
            Self::InvalidClef => "invalid-clef",
            Self::InvalidKeySignature => "invalid-key-signature",
            Self::InvalidTrack => "invalid-track",
            Self::InvalidTimeTrack => "invalid-time-track",
            Self::InvalidFormLink => "invalid-form-link",
            Self::InvalidMeasure => "invalid-measure",
            Self::InvalidSection => "invalid-section",
            Self::InvalidSectionOrder => "invalid-section-order",
            Self::InvalidFrame => "invalid-frame",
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

fn execution_value_in_range(value: Rational64, minimum: i64, maximum: i64) -> bool {
    let minimum = Rational64::new(minimum, 1).expect("ganzzahlige Ausführungsgrenze");
    let maximum = Rational64::new(maximum, 1).expect("ganzzahlige Ausführungsgrenze");
    value >= minimum && value <= maximum
}

fn validate_event_execution(
    execution: EventExecution,
    object: ObjectId,
) -> Result<(), ValidationError> {
    if execution
        .absolute_velocity
        .is_some_and(|velocity| velocity > 127)
        || execution
            .velocity_offset
            .is_some_and(|offset| !(-127..=127).contains(&offset))
        || execution
            .time_offset_milliseconds
            .is_some_and(|value| !execution_value_in_range(value, -500, 500))
        || execution
            .sounding_duration_percent
            .is_some_and(|value| !execution_value_in_range(value, 1, 400))
        || execution
            .fine_tuning_cents
            .is_some_and(|value| !execution_value_in_range(value, -1200, 1200))
    {
        return Err(invalid_at(ValidationCode::InvalidEventContent, object));
    }
    Ok(())
}

fn validate_style_settings(
    settings: &[StyleSetting],
    object: ObjectId,
) -> Result<(), ValidationError> {
    let mut keys = HashSet::default();
    for setting in settings {
        if setting.key.trim().is_empty() || !keys.insert(setting.key.as_str()) {
            return Err(invalid_at(ValidationCode::InvalidStyle, object));
        }
    }
    Ok(())
}

fn validate_playing_range(
    range: &PlayingRange,
    object: ObjectId,
    code: ValidationCode,
) -> Result<(), ValidationError> {
    let mut bounds = Vec::with_capacity(4);
    for sound_range in [range.simple, range.extended] {
        let low = sound_range
            .low
            .total_millicents()
            .map_err(|_| invalid_at(ValidationCode::TimeOverflow, object))?;
        let high = sound_range
            .high
            .total_millicents()
            .map_err(|_| invalid_at(ValidationCode::TimeOverflow, object))?;
        if low.is_negative() || high < low {
            return Err(invalid_at(code, object));
        }
        bounds.push((low, high));
    }
    if bounds[1].0 > bounds[0].0 || bounds[1].1 < bounds[0].1 {
        return Err(invalid_at(code, object));
    }
    Ok(())
}

fn validate_clef(clef: Clef, object: ObjectId) -> Result<(), ValidationError> {
    let valid = match clef {
        Clef::G { line, octave_shift } => {
            (1..=2).contains(&line) && (-2..=2).contains(&octave_shift)
        }
        Clef::F { line, octave_shift } => {
            (3..=5).contains(&line) && (-2..=2).contains(&octave_shift)
        }
        Clef::C { line, octave_shift } => {
            (1..=5).contains(&line) && (-2..=2).contains(&octave_shift)
        }
        Clef::FrenchTenor | Clef::Percussion | Clef::TabStandard | Clef::TabSerif => true,
    };
    if valid {
        Ok(())
    } else {
        Err(invalid_at(ValidationCode::InvalidClef, object))
    }
}

fn validate_key_signature(
    signature: &KeySignature,
    object: ObjectId,
) -> Result<(), ValidationError> {
    let KeySignature::Custom { alterations } = signature else {
        return Ok(());
    };
    let mut steps = HashSet::default();
    let mut orders = HashSet::default();
    for alteration in alterations {
        if !steps.insert(alteration.step) || !orders.insert(alteration.order) {
            return Err(invalid_at(ValidationCode::InvalidKeySignature, object));
        }
    }
    Ok(())
}

fn validate_staff_tracks(
    score: &Score,
    measure_indices: &HashMap<ObjectId, usize>,
    timeline: &Timeline,
    staff: &Staff,
) -> Result<(), ValidationError> {
    let mut previous = None;
    for clef in &staff.clef_track {
        validate_clef(clef.clef, clef.id())?;
        let time = resolve_anchor(score, measure_indices, timeline, clef.anchor)?;
        if previous.is_some_and(|value| time <= value) {
            return Err(invalid_at(ValidationCode::InvalidTrack, clef.id()));
        }
        previous = Some(time);
    }

    let mut previous = None;
    for key in &staff.key_track {
        validate_key_signature(&key.signature, key.id())?;
        let time = resolve_anchor(score, measure_indices, timeline, key.anchor)?;
        if previous.is_some_and(|value| time <= value) {
            return Err(invalid_at(ValidationCode::InvalidTrack, key.id()));
        }
        previous = Some(time);
    }
    Ok(())
}

fn validate_instrument_changes(
    score: &Score,
    measure_indices: &HashMap<ObjectId, usize>,
    timeline: &Timeline,
    instrument: &Instrument,
) -> Result<(), ValidationError> {
    let mut previous_start = None;
    let mut previous_end = None;
    for change in &instrument.change_lane {
        if change.profile_id.trim().is_empty() {
            return Err(invalid_at(
                ValidationCode::InvalidInstrumentChange,
                change.id(),
            ));
        }
        let start = resolve_anchor(score, measure_indices, timeline, change.start)?;
        let end = change
            .end
            .map(|anchor| resolve_anchor(score, measure_indices, timeline, anchor))
            .transpose()?;
        if end.is_some_and(|end| end <= start) {
            return Err(invalid_at(
                ValidationCode::InvalidInstrumentChange,
                change.id(),
            ));
        }
        if previous_start.is_some_and(|previous| start <= previous)
            || previous_end.is_some_and(|previous| start < previous)
        {
            return Err(invalid_at(
                ValidationCode::InvalidInstrumentChange,
                change.id(),
            ));
        }
        if let Some(range) = &change.playing_range {
            validate_playing_range(range, change.id(), ValidationCode::InvalidInstrumentChange)?;
        }
        previous_start = Some(start);
        previous_end = end;
    }
    Ok(())
}

fn validate_time_tracks(
    score: &Score,
    measure_indices: &HashMap<ObjectId, usize>,
    timeline: &Timeline,
    marks: &HashMap<ObjectId, &Mark>,
) -> Result<(), ValidationError> {
    for track in &score.time_tracks {
        if track.name.trim().is_empty() {
            return Err(invalid_at(ValidationCode::InvalidTimeTrack, track.id()));
        }
        if let crate::form::TimeTrackKind::Custom(name) = &track.kind
            && name.trim().is_empty()
        {
            return Err(invalid_at(ValidationCode::InvalidTimeTrack, track.id()));
        }
        let mut seen = HashSet::default();
        let mut previous = None;
        for marker_id in &track.markers {
            if !seen.insert(*marker_id) {
                return Err(invalid_at(ValidationCode::InvalidTimeTrack, track.id()));
            }
            let Some(mark) = marks.get(marker_id) else {
                return Err(invalid_at(ValidationCode::MissingReference, *marker_id));
            };
            let kind_matches = match &track.kind {
                TimeTrackKind::Tempo => mark.kind == MarkKind::Tempo,
                TimeTrackKind::Rehearsal => mark.kind == MarkKind::RehearsalMark,
                TimeTrackKind::Custom(_) => true,
            };
            let MarkAnchor::Position { time } = mark.anchor else {
                return Err(invalid_at(ValidationCode::InvalidTimeTrack, track.id()));
            };
            if !kind_matches {
                return Err(invalid_at(ValidationCode::InvalidTimeTrack, track.id()));
            }
            let time = resolve_anchor(score, measure_indices, timeline, time)?;
            if previous.is_some_and(|value| time <= value) {
                return Err(invalid_at(ValidationCode::InvalidTimeTrack, track.id()));
            }
            previous = Some(time);
        }
    }
    Ok(())
}

fn validate_form_links(
    score: &Score,
    measure_indices: &HashMap<ObjectId, usize>,
    timeline: &Timeline,
) -> Result<(), ValidationError> {
    let links: HashMap<ObjectId, &FormLink> = score
        .form_links
        .iter()
        .map(|link| (link.id(), link))
        .collect();
    for link in &score.form_links {
        let start = resolve_anchor(score, measure_indices, timeline, link.start)?;
        let end = link
            .end
            .map(|anchor| resolve_anchor(score, measure_indices, timeline, anchor))
            .transpose()?;
        if end.is_some_and(|end| end <= start) {
            return Err(invalid_at(ValidationCode::InvalidFormLink, link.id()));
        }
        let requires_end = matches!(link.kind, FormLinkKind::Repeat | FormLinkKind::Volta);
        if requires_end != end.is_some() {
            return Err(invalid_at(ValidationCode::InvalidFormLink, link.id()));
        }
        if let Some(count) = link.repeat_count
            && (link.kind != FormLinkKind::Repeat || !(2..=99).contains(&count))
        {
            return Err(invalid_at(ValidationCode::InvalidFormLink, link.id()));
        }
        if link.kind == FormLinkKind::Volta {
            if link.volta_numbers.is_empty() {
                return Err(invalid_at(ValidationCode::InvalidFormLink, link.id()));
            }
            let mut previous = 0_u8;
            for number in &link.volta_numbers {
                if *number == 0 || *number <= previous || *number > 99 {
                    return Err(invalid_at(ValidationCode::InvalidFormLink, link.id()));
                }
                previous = *number;
            }
        } else if !link.volta_numbers.is_empty() {
            return Err(invalid_at(ValidationCode::InvalidFormLink, link.id()));
        }

        let returns = matches!(link.kind, FormLinkKind::DaCapo | FormLinkKind::DalSegno);
        if link.until.is_some() && !returns {
            return Err(invalid_at(ValidationCode::InvalidFormLink, link.id()));
        }

        let named = matches!(link.kind, FormLinkKind::Place | FormLinkKind::GoTo);
        let name = link.name.as_deref().unwrap_or("");
        // „Zur Coda“ nennt so sein Zeichen statt des Wortes.
        let may = named || link.kind == FormLinkKind::ToCoda;
        let empty = link.name.is_some() && name.trim().is_empty();
        if link.name.is_some() && !may || named && link.name.is_none() || empty {
            return Err(invalid_at(ValidationCode::InvalidFormLink, link.id()));
        }

        let target_kind = match link.target {
            Some(target_id) => {
                let Some(target) = links.get(&target_id) else {
                    return Err(invalid_at(ValidationCode::MissingReference, target_id));
                };
                Some(target.kind)
            }
            None => None,
        };
        let target_matches = match link.kind {
            FormLinkKind::Repeat
            | FormLinkKind::Segno
            | FormLinkKind::Coda
            | FormLinkKind::Fine
            | FormLinkKind::DaCapo
            | FormLinkKind::DoubleSegno
            | FormLinkKind::DoubleCoda
            | FormLinkKind::Place => target_kind.is_none(),
            FormLinkKind::GoTo => matches!(target_kind, None | Some(FormLinkKind::Place)),
            FormLinkKind::Volta => target_kind == Some(FormLinkKind::Repeat),
            // Ohne Ziel bleibt der Sprung offen, die Formanalyse meldet ihn.
            FormLinkKind::DalSegno => matches!(
                target_kind,
                None | Some(FormLinkKind::Segno | FormLinkKind::DoubleSegno)
            ),
            FormLinkKind::ToCoda => matches!(
                target_kind,
                None | Some(FormLinkKind::Coda | FormLinkKind::DoubleCoda)
            ),
        };
        if !target_matches {
            return Err(invalid_at(ValidationCode::InvalidFormLink, link.id()));
        }
    }
    Ok(())
}

fn validate_styles(styles: &HashMap<ObjectId, &Style>) -> Result<(), ValidationError> {
    for style in styles.values() {
        if style.name.trim().is_empty() {
            return Err(invalid_at(ValidationCode::InvalidStyle, style.id()));
        }
        validate_style_settings(&style.settings, style.id())?;
        let Some(base_id) = style.base else {
            continue;
        };
        let mut current = base_id;
        let mut seen = HashSet::default();
        loop {
            if current == style.id() || !seen.insert(current) {
                return Err(invalid_at(ValidationCode::InvalidStyle, style.id()));
            }
            let Some(base_style) = styles.get(&current) else {
                return Err(invalid_at(ValidationCode::MissingReference, current));
            };
            match base_style.base {
                Some(next) => current = next,
                None => break,
            }
        }
    }
    Ok(())
}

fn validate_resource(
    resource: &Resource,
    resources: &HashMap<ObjectId, &Resource>,
) -> Result<(), ValidationError> {
    if resource.checksum.trim().is_empty()
        || matches!(
            &resource.kind,
            ResourceKind::Other(kind) if kind.trim().is_empty()
        )
        || matches!(
            &resource.origin,
            ResourceOrigin::External { path } if path.trim().is_empty()
        )
        || resource.content.as_ref().is_some_and(|c| {
            c.width == 0
                || c.height == 0
                || u64::try_from(c.bytes.len()).ok() != Some(resource.byte_count)
        })
        || resource.replacement == Some(resource.id())
        || resource.preview == Some(resource.id())
    {
        return Err(invalid_at(ValidationCode::InvalidResource, resource.id()));
    }
    if let Some(replacement) = resource.replacement
        && !resources.contains_key(&replacement)
    {
        return Err(invalid_at(ValidationCode::MissingReference, replacement));
    }
    if let Some(preview) = resource.preview
        && !resources.contains_key(&preview)
    {
        return Err(invalid_at(ValidationCode::MissingReference, preview));
    }
    Ok(())
}

fn validate_mixer(
    document: &Document,
    tracks: &HashMap<ObjectId, &MixerTrack>,
) -> Result<(), ValidationError> {
    let mut instrument_ids = HashSet::default();
    let mut change_owners: HashMap<ObjectId, ObjectId> = HashMap::default();
    for score in &document.scores {
        for instrument in &score.instruments {
            instrument_ids.insert(instrument.id());
            for change in &instrument.change_lane {
                change_owners.insert(change.id(), instrument.id());
            }
        }
    }

    let min_volume = Rational64::new(-60, 1).map_err(|_| invalid(ValidationCode::TimeOverflow))?;
    let max_volume = Rational64::new(12, 1).map_err(|_| invalid(ValidationCode::TimeOverflow))?;
    let min_pan = Rational64::new(-100, 1).map_err(|_| invalid(ValidationCode::TimeOverflow))?;
    let max_pan = Rational64::new(100, 1).map_err(|_| invalid(ValidationCode::TimeOverflow))?;

    let mut targets = HashSet::default();
    for track in tracks.values() {
        if track.volume_decibels < min_volume
            || track.volume_decibels > max_volume
            || track.pan < min_pan
            || track.pan > max_pan
        {
            return Err(invalid_at(ValidationCode::InvalidMixer, track.id()));
        }
        let target_valid = match track.target {
            MixerTarget::Instrument { instrument_id } => {
                if !instrument_ids.contains(&instrument_id) {
                    return Err(invalid_at(ValidationCode::MissingReference, instrument_id));
                }
                true
            }
            MixerTarget::InstrumentChange {
                instrument_id,
                change_id,
            } => {
                if !instrument_ids.contains(&instrument_id) {
                    return Err(invalid_at(ValidationCode::MissingReference, instrument_id));
                }
                let Some(owner) = change_owners.get(&change_id) else {
                    return Err(invalid_at(ValidationCode::MissingReference, change_id));
                };
                if *owner != instrument_id {
                    return Err(invalid_at(ValidationCode::InvalidMixer, track.id()));
                }
                true
            }
            MixerTarget::ChordSymbols | MixerTarget::Metronome | MixerTarget::Master => true,
            MixerTarget::Aux { index } => (1..=2).contains(&index),
        };
        if !target_valid {
            return Err(invalid_at(ValidationCode::InvalidMixer, track.id()));
        }
        if !targets.insert(track.target) {
            return Err(invalid_at(ValidationCode::InvalidMixer, track.id()));
        }
    }

    for score in &document.scores {
        for instrument in &score.instruments {
            let Some(channel_id) = instrument.sound_channel else {
                return Err(invalid_at(
                    ValidationCode::InvalidInstrument,
                    instrument.id(),
                ));
            };
            let Some(track) = tracks.get(&channel_id) else {
                return Err(invalid_at(ValidationCode::MissingReference, channel_id));
            };
            if track.target
                != (MixerTarget::Instrument {
                    instrument_id: instrument.id(),
                })
            {
                return Err(invalid_at(ValidationCode::InvalidMixer, track.id()));
            }
        }
    }
    Ok(())
}

fn validate_score(score: &Score, ids: &mut HashSet<ObjectId>) -> Result<(), ValidationError> {
    insert_id(ids, score.id())?;
    if score.measures.is_empty() {
        return Err(invalid(ValidationCode::EmptyMeasureList));
    }
    if score.instruments.is_empty() {
        return Err(invalid(ValidationCode::EmptyInstrumentList));
    }

    let mut measure_indices =
        HashMap::with_capacity_and_hasher(score.measures.len(), Default::default());
    for (index, measure) in score.measures.iter().enumerate() {
        insert_id(ids, measure.id())?;
        if !measure.effective_duration().is_positive() {
            return Err(invalid_at(ValidationCode::InvalidMeasure, measure.id()));
        }
        if measure_indices.insert(measure.id(), index).is_some() {
            return Err(invalid_at(ValidationCode::DuplicateId, measure.id()));
        }
    }

    let mut instrument_ids = HashSet::default();
    let mut staff_map: HashMap<ObjectId, &Staff> = HashMap::default();
    for instrument in &score.instruments {
        insert_id(ids, instrument.id())?;
        instrument_ids.insert(instrument.id());
        if instrument.profile_id.trim().is_empty()
            || instrument.long_name.trim().is_empty()
            || instrument.kit.as_ref().is_some_and(|k| k.check().is_err())
            || instrument.strings.as_ref().is_some_and(|s| !s.is_valid())
        {
            return Err(invalid_at(
                ValidationCode::InvalidInstrument,
                instrument.id(),
            ));
        }
        if instrument.staves.is_empty() {
            return Err(invalid_at(ValidationCode::EmptyStaffList, instrument.id()));
        }
        let Some(playing_range) = instrument.playing_range.as_ref() else {
            return Err(invalid_at(
                ValidationCode::InvalidInstrument,
                instrument.id(),
            ));
        };
        validate_playing_range(
            playing_range,
            instrument.id(),
            ValidationCode::InvalidInstrument,
        )?;
        for change in &instrument.change_lane {
            insert_id(ids, change.id())?;
        }
        for staff in &instrument.staves {
            insert_id(ids, staff.id())?;
            if staff.owner_instrument != instrument.id() {
                return Err(invalid_at(ValidationCode::StaffOwnerMismatch, staff.id()));
            }
            for clef in &staff.clef_track {
                insert_id(ids, clef.id())?;
            }
            for key in &staff.key_track {
                insert_id(ids, key.id())?;
            }
            if staff_map.insert(staff.id(), staff).is_some() {
                return Err(invalid_at(ValidationCode::DuplicateId, staff.id()));
            }
        }
    }

    let mut section_map = HashMap::default();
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

    for frame in &score.frames {
        insert_id(ids, frame.id())?;
        if let Some(measure) = frame.measure
            && !measure_indices.contains_key(&measure)
        {
            return Err(invalid_at(ValidationCode::MissingReference, measure));
        }
        let wide = frame.picture.is_none_or(|p| p.width > 0);
        if frame.size <= 0 || !(10..=1000).contains(&frame.scale) || !wide {
            return Err(invalid_at(ValidationCode::InvalidFrame, frame.id()));
        }
    }

    let mut tuplets = HashMap::with_capacity_and_hasher(score.tuplets.len(), Default::default());
    for tuplet in &score.tuplets {
        insert_id(ids, tuplet.id())?;
        tuplets.insert(tuplet.id(), tuplet);
    }
    let mut marks_by_id = HashMap::with_capacity_and_hasher(score.marks.len(), Default::default());
    for mark in &score.marks {
        insert_id(ids, mark.id())?;
        marks_by_id.insert(mark.id(), mark);
    }
    for track in &score.time_tracks {
        insert_id(ids, track.id())?;
    }
    for link in &score.form_links {
        insert_id(ids, link.id())?;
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
            let place = |c: &crate::StaffTypeChange| score.measure_index(c.measure_id);
            let places: Vec<_> = staff.type_track.iter().map(place).collect();
            let ordered = places.windows(2).all(|p| p[0] < p[1]);
            let types = staff.type_track.iter().map(|c| c.staff_type);
            let mut types = types.chain([staff.staff_type]);
            if !ordered
                || places.iter().any(|p| p.is_none_or(|bar| bar == 0))
                || types.any(|t| {
                    !(1..=16).contains(&t.line_count()) || !(50..=250).contains(&t.spacing())
                })
            {
                return Err(invalid_at(ValidationCode::InvalidStaffTrack, staff.id()));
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
        let mut seen = HashSet::default();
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

    let mut events = HashMap::default();
    let mut event_records = HashMap::default();
    let mut heads: HashMap<ObjectId, HeadLocation<'_>> = HashMap::default();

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
                        validate_event_execution(event.execution, event.id())?;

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
                                    validate_stroke(instrument, head)?;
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
                                    validate_stroke(instrument, head)?;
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
        HashMap::with_capacity_and_hasher(score.tuplets.len(), Default::default());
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
        let mut seen = HashSet::default();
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

    // Parents already contain their children. Any illegal overlap therefore
    // occurs between siblings at some level, including the root level.
    let mut siblings = HashMap::default();
    for tuplet in &score.tuplets {
        let key = (tuplet.staff_id, tuplet.voice, tuplet.parent);
        let (start, end) = tuplet_intervals[&tuplet.id()];
        siblings
            .entry(key)
            .or_insert_with(Vec::new)
            .push((start, end, tuplet.id()));
    }
    let mut conflicts = HashSet::default();
    for spans in siblings.values_mut() {
        spans.sort_by_key(|span| span.0);
        for pair in spans.windows(2) {
            if pair[0].1 > pair[1].0 {
                conflicts.insert(pair[0].2);
                conflicts.insert(pair[1].2);
            }
        }
    }
    // Report the first conflict in score order, independent of hash ordering.
    if let Some(t) = score.tuplets.iter().find(|t| conflicts.contains(&t.id())) {
        return Err(invalid_at(ValidationCode::InvalidTupletHierarchy, t.id()));
    }

    for instrument in &score.instruments {
        validate_instrument_changes(score, &measure_indices, &timeline, instrument)?;
        for staff in &instrument.staves {
            validate_staff_tracks(score, &measure_indices, &timeline, staff)?;
        }
    }
    validate_time_tracks(score, &measure_indices, &timeline, &marks_by_id)?;
    validate_form_links(score, &measure_indices, &timeline)?;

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
                let share = staff_measure
                    .share(measure.nominal())
                    .map_err(|_| invalid_at(ValidationCode::TimeOverflow, staff.id()))?;
                for (voice_index, voice_events) in staff_measure.voices.voices.iter().enumerate() {
                    let _voice = VOICES[voice_index];
                    let mut previous_start: Option<Rational64> = None;
                    let mut previous_end: Option<Rational64> = None;
                    for event in voice_events {
                        if event.offset.is_negative() {
                            return Err(invalid_at(ValidationCode::EventOffsetInvalid, event.id()));
                        }
                        let duration = event_duration(event, &tuplets)?
                            .checked_mul(share)
                            .map_err(|_| invalid_at(ValidationCode::TimeOverflow, event.id()))?;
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
                        // The declared ancestors have already been checked. Only an
                        // undeclared child of the innermost level can overlap.
                        let key = (
                            event.staff_id,
                            event.voice,
                            event.tuplet_ids.last().copied(),
                        );
                        if let Some(spans) = siblings.get(&key) {
                            let i = spans.partition_point(|span| span.1 <= start);
                            if let Some(&(left, right, _)) = spans.get(i)
                                && left < end
                            {
                                let code = if left <= start && end <= right {
                                    ValidationCode::InvalidTupletChain
                                } else {
                                    ValidationCode::InvalidTupletCoverage
                                };
                                return Err(invalid_at(code, event.id()));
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

    let mut outgoing_ties: HashMap<ObjectId, ObjectId> = HashMap::default();
    let mut incoming_ties: HashMap<ObjectId, ObjectId> = HashMap::default();
    for mark in &score.marks {
        if mark.kind.anchor_kind() != mark.anchor.kind() {
            return Err(invalid_at(ValidationCode::InvalidMark, mark.id()));
        }
        if mark.kind.is_line() && mark.line.is_none() {
            return Err(invalid_at(ValidationCode::InvalidMark, mark.id()));
        }
        validate_style_settings(&mark.style_overrides, mark.id())?;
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

/// Schläge gehören zu ihrem Set, andere Töne kennen keines.
fn validate_stroke(instrument: &Instrument, head: &NoteHead) -> Result<(), ValidationError> {
    let known = match (&instrument.kit, head.percussion_id) {
        (None, None) => true,
        (Some(kit), Some(id)) => kit.stroke(id).is_some(),
        _ => false,
    };
    if known {
        Ok(())
    } else {
        Err(invalid_at(ValidationCode::InvalidNoteHead, head.id()))
    }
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
        let mut ids = HashSet::default();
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
        let mut measure_indices =
            HashMap::with_capacity_and_hasher(self.measures.len(), Default::default());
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
        let duration = event_duration(event, &tuplets)?;
        let bar = self.measure_index(event.measure_id);
        let line = self.staves().find(|s| s.id() == event.staff_id);
        let own = bar.zip(line).and_then(|(bar, line)| {
            let own = line.measures.get(bar)?;
            Some((own, self.measures[bar].nominal()))
        });
        let Some((own, nominal)) = own.filter(|o| o.0.local.is_some()) else {
            return Ok(duration);
        };
        let share = own.share(nominal);
        share
            .and_then(|share| duration.checked_mul(share))
            .map_err(|_| invalid_at(ValidationCode::TimeOverflow, event.id()))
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
        let mut starts = HashSet::default();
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
        let mut outgoing = HashMap::default();
        for mark in &self.marks {
            if mark.kind == MarkKind::Tie
                && let MarkAnchor::TwoHeads { first, second } = mark.anchor
            {
                outgoing.insert(first, second);
            }
        }
        let mut chain = vec![head_id];
        let mut current = head_id;
        let mut seen = HashSet::default();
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
        let mut ids = HashSet::default();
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

        let mut styles: HashMap<ObjectId, &Style> =
            HashMap::with_capacity_and_hasher(self.styles.len(), Default::default());
        for style in &self.styles {
            insert_id(&mut ids, style.id())?;
            styles.insert(style.id(), style);
        }
        validate_styles(&styles)?;
        let Some(style_id) = self.style else {
            return Err(invalid_at(ValidationCode::InvalidStyle, self.id()));
        };
        if !styles.contains_key(&style_id) {
            return Err(invalid_at(ValidationCode::MissingReference, style_id));
        }

        let mut resources: HashMap<ObjectId, &Resource> =
            HashMap::with_capacity_and_hasher(self.resources.len(), Default::default());
        for resource in &self.resources {
            insert_id(&mut ids, resource.id())?;
            resources.insert(resource.id(), resource);
        }
        for resource in &self.resources {
            validate_resource(resource, &resources)?;
        }

        let mut mixer_tracks: HashMap<ObjectId, &MixerTrack> =
            HashMap::with_capacity_and_hasher(self.mixer.tracks.len(), Default::default());
        for track in &self.mixer.tracks {
            insert_id(&mut ids, track.id())?;
            if track.inserts.len() > crate::Insert::MOST {
                return Err(invalid_at(ValidationCode::InvalidMixer, track.id()));
            }
            for insert in &track.inserts {
                insert_id(&mut ids, insert.id())?;
            }
            mixer_tracks.insert(track.id(), track);
        }
        if self.mixer.tuning.is_some_and(|t| !t.is_valid()) {
            return Err(invalid(ValidationCode::InvalidMixer));
        }
        validate_mixer(self, &mixer_tracks)?;

        for score in &self.scores {
            for picture in score.frames.iter().filter_map(|f| f.picture) {
                if !resources.contains_key(&picture.resource) {
                    return Err(invalid_at(
                        ValidationCode::MissingReference,
                        picture.resource,
                    ));
                }
            }
            for mark in &score.marks {
                if let Some(style_ref) = mark.style_ref
                    && !styles.contains_key(&style_ref)
                {
                    return Err(invalid_at(ValidationCode::MissingReference, style_ref));
                }
            }
        }

        for view in &self.views {
            insert_id(&mut ids, view.id())?;
            for view_break in &view.local_breaks {
                insert_id(&mut ids, view_break.id())?;
            }
        }
        let mut master_count = 0_usize;
        for view in &self.views {
            if view.kind == ViewKind::Master {
                master_count += 1;
            }
            validate_view(view, &self.scores, &ids, &styles)?;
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
    styles: &HashMap<ObjectId, &Style>,
) -> Result<(), ValidationError> {
    if view.sources.is_empty() {
        return Err(invalid_at(ValidationCode::InvalidView, view.id()));
    }
    let mut seen_scores = HashSet::default();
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
        let mut seen_staves = HashSet::default();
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

    if view.paper.name.trim().is_empty()
        || !view.paper.width_mm.is_positive()
        || !view.paper.height_mm.is_positive()
    {
        return Err(invalid_at(ValidationCode::InvalidView, view.id()));
    }
    if let Some(style_base) = view.style_base
        && !styles.contains_key(&style_base)
    {
        return Err(invalid_at(ValidationCode::MissingReference, style_base));
    }
    validate_style_settings(&view.style_overrides, view.id())?;

    let mut seen_breaks = HashSet::default();
    for view_break in &view.local_breaks {
        if !seen_breaks.insert(view_break.anchor) {
            return Err(invalid_at(ValidationCode::InvalidView, view_break.id()));
        }
        let source = view.sources.iter().find_map(|source| {
            let score = scores.iter().find(|score| score.id() == source.score_id)?;
            let anchor_matches = match view_break.anchor {
                TimeAnchor::Measure { measure_id, .. } => score.measure_index(measure_id).is_some(),
                TimeAnchor::ScoreEnd { score_id } => score_id == score.id(),
            };
            anchor_matches.then_some(score)
        });
        let Some(score) = source else {
            return Err(invalid_at(ValidationCode::InvalidView, view_break.id()));
        };
        score.time_of_anchor(view_break.anchor)?;
    }

    let mut seen_positions = HashSet::default();
    for position in &view.position_overrides {
        if !seen_positions.insert(position.object_id) || !ids.contains(&position.object_id) {
            return Err(invalid_at(ValidationCode::InvalidView, view.id()));
        }
    }

    let mut seen_parts = HashSet::default();
    for placement in &view.placements {
        let far = |v: i32| v.unsigned_abs() > 100_000;
        if placement.part.is_empty()
            || placement.part.len() > 200
            || far(placement.x)
            || far(placement.y)
            || !seen_parts.insert(&placement.part)
        {
            return Err(invalid_at(ValidationCode::InvalidView, view.id()));
        }
    }

    for excluded in &view.excluded {
        if !ids.contains(excluded) {
            return Err(invalid_at(ValidationCode::MissingReference, *excluded));
        }
    }
    Ok(())
}
