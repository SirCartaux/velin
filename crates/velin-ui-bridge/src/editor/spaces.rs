//! Eigener Raum vor Noten, in Takten und zwischen Systemen.
use super::Result;
use super::lens::Lens;
use super::place;
use serde::Deserialize;
use std::collections::HashMap;
use velin_command::DocumentSession;
use velin_model::{Document, Lane, ObjectId, Placement, TickGrid};

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    /// Hundertstel eines Linienabstands vor einem Einsatz.
    Note,
    /// Mehr oder weniger Breite eines Takts in Prozent.
    Bar,
    /// Hundertstel eines Linienabstands über einem System.
    Row,
}
impl Kind {
    const fn name(self) -> &'static str {
        match self {
            Self::Note => "space",
            Self::Bar => "stretch",
            Self::Row => "spacer",
        }
    }
    const fn range(self) -> (i32, i32) {
        match self {
            Self::Note => (0, 2000),
            Self::Bar => (-40, 300),
            Self::Row => (0, 6000),
        }
    }
}
#[derive(Deserialize)]
pub(super) struct Room {
    kind: Kind,
    #[serde(flatten)]
    lane: Lane,
    slot: usize,
    last: Option<usize>,
    /// Neuer Wert oder Änderung. Null setzt zurück.
    to: Option<i32>,
    by: Option<i32>,
}

/// Alle Abstände der gezeigten Ansicht nach Namen.
pub(super) struct Spaces(HashMap<String, i32>);
impl Spaces {
    pub(super) fn read(doc: &Document, lens: &Lens) -> Self {
        let all = place::placements(doc, lens).iter();
        let known = |p: &&Placement| {
            let kind = p.part.split('/').next().unwrap_or("");
            ["space", "stretch", "spacer"].contains(&kind)
        };
        // Zwei der drei Arten wirken waagerecht, eine senkrecht.
        Self(
            all.filter(known)
                .map(|p| (p.part.clone(), p.x + p.y))
                .collect(),
        )
    }
    fn get(&self, kind: Kind, id: ObjectId) -> i32 {
        if self.0.is_empty() {
            return 0;
        }
        let own = self.0.get(&format!("{}/{id}", kind.name()));
        let (low, high) = kind.range();
        own.map_or(0, |v| (*v).clamp(low, high))
    }
    /// Raum vor einem Einsatz in Hundertsteln eines Linienabstands.
    pub(super) fn before(&self, event: ObjectId) -> u16 {
        u16::try_from(self.get(Kind::Note, event)).unwrap_or(0)
    }
    /// Breite eines Takts gegenüber der üblichen.
    pub(super) fn stretch(&self, measure: ObjectId) -> f64 {
        1. + f64::from(self.get(Kind::Bar, measure)) / 100.
    }
    /// Raum über jedem System in Einheiten der Seite.
    pub(super) fn rows(&self, bars: &[velin_layout::Bar], ids: &[ObjectId]) -> Vec<f64> {
        let mut rows = vec![0_f64; bars.last().map_or(0, |b| b.row + 1)];
        for (bar, id) in bars.iter().zip(ids) {
            let own = f64::from(self.get(Kind::Row, *id)) / 100. * velin_layout::SPACE;
            rows[bar.row] = rows[bar.row].max(own);
        }
        rows
    }
}
pub(super) fn change(session: &mut DocumentSession, lens: &Lens, wish: &Room) -> Result<()> {
    let score = &session.document().scores[0];
    let grid = TickGrid::new(score)?;
    let last = wish.last.unwrap_or(wish.slot).max(wish.slot);
    let (from, to) = (grid.locate(wish.slot)?.0, grid.locate(last)?.0);
    let ids: Vec<_> = if wish.kind == Kind::Note {
        let missing = "Diese Notenzeile gibt es nicht.";
        let line = score.staff_at(wish.lane.staff).ok_or(missing)?;
        let mut own = Vec::new();
        for bar in from..=to {
            for event in wish.lane.at(line, bar)? {
                let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                if (wish.slot..=last).contains(&at) {
                    own.push(event.id());
                }
            }
        }
        own
    } else {
        // Der Raum über einem System hängt an einem einzigen Takt.
        let to = if wish.kind == Kind::Row { from } else { to };
        score.measures[from..=to].iter().map(|m| m.id()).collect()
    };
    if ids.is_empty() {
        return Err("Wähle zuerst eine Note.".into());
    }
    let now = Spaces::read(session.document(), lens);
    let (low, high) = wish.kind.range();
    let list: Vec<_> = ids
        .into_iter()
        .map(|id| {
            let old = now.get(wish.kind, id);
            let new = wish.to.unwrap_or(old.saturating_add(wish.by.unwrap_or(0)));
            (format!("{}/{id}", wish.kind.name()), new.clamp(low, high))
        })
        .collect();
    place::edit(session, lens, "Abstand ändern", |view| {
        view.placements
            .retain(|p| list.iter().all(|(name, _)| *name != p.part));
        let new = list.into_iter().filter(|(_, value)| *value != 0);
        view.placements.extend(new.map(|(part, value)| {
            let down = wish.kind == Kind::Row;
            let (x, y) = if down { (0, value) } else { (value, 0) };
            Placement::new(part, x, y)
        }));
        Ok(())
    })
}
