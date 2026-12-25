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
    /// Mindestens so viel Raum unter einer Notenzeile.
    Under,
    /// Mindestens so viel Raum über einer Notenzeile.
    Over,
    /// Genau so viel Raum unter einer Notenzeile.
    Exact,
}
impl Kind {
    const fn name(self) -> &'static str {
        match self {
            Self::Note => "space",
            Self::Bar => "stretch",
            Self::Row => "spacer",
            Self::Under => "under",
            Self::Over => "over",
            Self::Exact => "exact",
        }
    }
    const fn range(self) -> (i32, i32) {
        match self {
            Self::Note => (0, 2000),
            Self::Bar => (-40, 300),
            Self::Row | Self::Under | Self::Over | Self::Exact => (0, 6000),
        }
    }
    /// Gehört zu einer Zeile, nicht zum ganzen System.
    const fn of_staff(self) -> bool {
        matches!(self, Self::Under | Self::Over | Self::Exact)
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
            ["space", "stretch", "spacer", "under", "over", "exact"].contains(&kind)
        };
        // Jede Art wirkt nur waagerecht oder nur senkrecht.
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
    /// Eigener Raum an den gezeigten Zeilen.
    pub(super) fn rooms(
        &self,
        bars: &[velin_layout::Bar],
        ids: &[ObjectId],
        staves: &[ObjectId],
    ) -> Vec<velin_layout::Room> {
        let mut all: Vec<_> = self.0.iter().collect();
        all.sort();
        let read = |(name, size): (&String, &i32)| {
            let mut parts = name.split('/');
            let kind = parts.next()?;
            if !["under", "over", "exact"].contains(&kind) {
                return None;
            }
            let (bar, staff) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
            let bar = ids.iter().position(|id| *id == bar)?;
            Some(velin_layout::Room {
                row: bars.get(bar)?.row,
                staff: staves.iter().position(|id| *id == staff)?,
                above: kind == "over",
                exact: kind == "exact",
                size: f64::from(*size) / 100. * velin_layout::SPACE,
            })
        };
        all.into_iter().filter_map(read).collect()
    }
}
/// Beginn der Namen, unter denen ein Takt seinen Raum an Zeilen merkt.
pub(super) fn names(bar: ObjectId) -> [String; 5] {
    ["stretch", "spacer", "under", "over", "exact"].map(|kind| format!("{kind}/{bar}"))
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
        let single = wish.kind == Kind::Row || wish.kind.of_staff();
        let to = if single { from } else { to };
        score.measures[from..=to].iter().map(|m| m.id()).collect()
    };
    if ids.is_empty() {
        return Err("Wähle zuerst eine Note.".into());
    }
    let staff = match wish.kind.of_staff() {
        true => {
            let missing = "Diese Notenzeile gibt es nicht.";
            format!("/{}", score.staff_at(wish.lane.staff).ok_or(missing)?.id())
        }
        false => String::new(),
    };
    let now = Spaces::read(session.document(), lens);
    let (low, high) = wish.kind.range();
    let list: Vec<_> = ids
        .into_iter()
        .map(|id| {
            let own = format!("{}/{id}{staff}", wish.kind.name());
            let old = now.0.get(&own).copied().unwrap_or(0);
            let new = wish.to.unwrap_or(old.saturating_add(wish.by.unwrap_or(0)));
            (own, new.clamp(low, high))
        })
        .collect();
    place::edit(session, lens, "Abstand ändern", |view| {
        // Unter einer Zeile gilt entweder ein Mindestraum oder ein genauer.
        let other = |name: &str| match name.split_once('/') {
            Some(("under", rest)) => format!("exact/{rest}"),
            Some(("exact", rest)) => format!("under/{rest}"),
            _ => String::new(),
        };
        let gone = |part: &str| {
            let mut own = list.iter();
            own.any(|(name, value)| part == name || *value != 0 && part == other(name))
        };
        view.placements.retain(|p| !gone(&p.part));
        let new = list.into_iter().filter(|(_, value)| *value != 0);
        view.placements.extend(new.map(|(part, value)| {
            let down = wish.kind == Kind::Row || wish.kind.of_staff();
            let (x, y) = if down { (0, value) } else { (value, 0) };
            Placement::new(part, x, y)
        }));
        Ok(())
    })
}
