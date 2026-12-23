//! Gemeinsame Umverankerung für Taktteilung und Taktverbindung.

use std::collections::HashSet;

use velin_model::{MarkAnchor, ObjectId, Score, ScoreView, TimeAnchor};
use velin_time::Rational64;

use crate::error::CommandError;
use crate::selection::{CommandContext, Selection};

/// Bildet Zeitanker von einem Takt auf einen anderen ab.
#[derive(Clone, Copy)]
pub(crate) enum AnchorMapping {
    /// Trennt einen Takt an einer inneren Grenze.
    Split {
        /// Bisheriger Takt.
        from: ObjectId,
        /// Neuer rechter Takt.
        to: ObjectId,
        /// Grenze relativ zum linken Taktanfang.
        boundary: Rational64,
    },
    /// Führt einen Folgetakt in den vorherigen Takt zurück.
    Join {
        /// Aufgehender Takt.
        from: ObjectId,
        /// Beibehaltener Takt.
        to: ObjectId,
        /// Dauer des beibehaltenden Takts.
        shift: Rational64,
    },
}

impl AnchorMapping {
    /// Bildet einen Takt und einen Offset ab.
    fn map_point(
        &self,
        measure_id: &mut ObjectId,
        offset: &mut Rational64,
    ) -> Result<(), CommandError> {
        match self {
            Self::Split { from, to, boundary } if *measure_id == *from && *offset >= *boundary => {
                *measure_id = *to;
                *offset = offset
                    .checked_sub(*boundary)
                    .map_err(|_| CommandError::internal("Zeitüberlauf bei der Taktteilung"))?;
            }
            Self::Join { from, to, shift } if *measure_id == *from => {
                *measure_id = *to;
                *offset = offset
                    .checked_add(*shift)
                    .map_err(|_| CommandError::internal("Zeitüberlauf bei der Taktverbindung"))?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Bildet einen Zeitanker ab.
    fn map_anchor(&self, anchor: &mut TimeAnchor) -> Result<(), CommandError> {
        if let TimeAnchor::Measure {
            measure_id, offset, ..
        } = anchor
        {
            self.map_point(measure_id, offset)?;
        }
        Ok(())
    }

    /// Gibt die bei einer Verbindung entfernte Takt-ID zurück.
    const fn removed_measure(self) -> Option<ObjectId> {
        match self {
            Self::Join { from, .. } => Some(from),
            Self::Split { .. } => None,
        }
    }

    /// Gibt den Takt zurück, der bei einer Verbindung aufnehmende Takt ist.
    const fn target_measure(self) -> Option<ObjectId> {
        match self {
            Self::Join { to, .. } => Some(to),
            Self::Split { .. } => None,
        }
    }
}

fn remap_mark_anchor(anchor: &mut MarkAnchor, mapping: &AnchorMapping) -> Result<(), CommandError> {
    match anchor {
        MarkAnchor::Position { time } => mapping.map_anchor(time)?,
        MarkAnchor::TimeSpan { start, end } => {
            mapping.map_anchor(start)?;
            mapping.map_anchor(end)?;
        }
        _ => {}
    }
    Ok(())
}

/// Verankert alle Zeitbezüge eines Satzes auf den Ziel-Takt um.
pub(crate) fn remap_score_anchors(
    score: &mut Score,
    mapping: &AnchorMapping,
) -> Result<(), CommandError> {
    for mark in &mut score.marks {
        remap_mark_anchor(&mut mark.anchor, mapping)?;
    }
    for tuplet in &mut score.tuplets {
        mapping.map_anchor(&mut tuplet.start)?;
        mapping.map_anchor(&mut tuplet.end)?;
    }
    for link in &mut score.form_links {
        mapping.map_anchor(&mut link.start)?;
        if let Some(end) = &mut link.end {
            mapping.map_anchor(end)?;
        }
    }
    for instrument in &mut score.instruments {
        for change in &mut instrument.change_lane {
            mapping.map_anchor(&mut change.start)?;
            if let Some(end) = &mut change.end {
                mapping.map_anchor(end)?;
            }
        }
        for staff in &mut instrument.staves {
            for clef in &mut staff.clef_track {
                mapping.map_anchor(&mut clef.anchor)?;
            }
            for key in &mut staff.key_track {
                mapping.map_anchor(&mut key.anchor)?;
            }
        }
    }
    Ok(())
}

/// Verankert lokale Sichtumbrüche um und entfernt Bezüge auf einen
/// aufgehenden Takt.
pub(crate) fn remap_document_views(
    views: &mut [ScoreView],
    mapping: &AnchorMapping,
) -> Result<(), CommandError> {
    for view in views {
        for view_break in &mut view.local_breaks {
            mapping.map_anchor(&mut view_break.anchor)?;
        }
        if let Some(removed) = mapping.removed_measure() {
            view.excluded.retain(|id| *id != removed);
            view.position_overrides
                .retain(|position| position.object_id != removed);
        }
    }
    Ok(())
}

fn deduplicate(ids: &mut Vec<ObjectId>) {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.retain(|id| seen.insert(*id));
}

/// Passt Auswahl und Cursor an die neue Taktstruktur an.
pub(crate) fn remap_context(
    context: &mut CommandContext,
    mapping: &AnchorMapping,
) -> Result<(), CommandError> {
    remap_selection(&mut context.selection, mapping)?;
    if let Some(cursor) = &mut context.cursor {
        mapping.map_point(&mut cursor.measure_id, &mut cursor.offset)?;
    }
    Ok(())
}

fn remap_selection(selection: &mut Selection, mapping: &AnchorMapping) -> Result<(), CommandError> {
    if let Some(range) = &mut selection.range {
        mapping.map_anchor(&mut range.start)?;
        mapping.map_anchor(&mut range.end)?;
    }
    if let (Some(removed), Some(target)) = (mapping.removed_measure(), mapping.target_measure()) {
        for id in &mut selection.object_ids {
            if *id == removed {
                *id = target;
            }
        }
        deduplicate(&mut selection.object_ids);
        for id in &mut selection.measure_ids {
            if *id == removed {
                *id = target;
            }
        }
        deduplicate(&mut selection.measure_ids);
    }
    Ok(())
}
