//! Setzt von Hand oder aus einer Datei stammende Wünsche am Satzbild je Art
//! zurück. Noten, Klang und alle anderen Arten bleiben unberührt.
use super::lens::Lens;
use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(super) enum Class {
    /// Richtung und Länge der Hälse.
    Stems,
    /// Verschobene Zeichen und Texte.
    Texts,
    /// Raum vor Noten.
    Spaces,
    /// Zeilen- und Seitenumbrüche.
    Breaks,
}
/// Eine Art in den Takten von `first` bis `last`, sonst im ganzen Stück.
#[derive(Clone, Copy, Deserialize)]
pub(super) struct Params {
    class: Class,
    #[serde(default)]
    first: usize,
    last: Option<usize>,
}
impl Params {
    fn span(self, score: &Score) -> std::ops::RangeInclusive<usize> {
        let end = score.measures.len().saturating_sub(1);
        self.first..=self.last.unwrap_or(end).min(end)
    }
}
/// Alle gewünschten Hälse als Zeile, Stimme und Position.
fn stems(score: &Score, grid: &TickGrid<'_>, params: Params) -> Result<Vec<(Lane, usize)>> {
    let mut found = Vec::new();
    for (staff, line) in score.staves().enumerate() {
        for bar in params.span(score) {
            for (voice, events) in line.measures[bar].voices.voices.iter().enumerate() {
                for event in events {
                    let set = !matches!(event.look.stem, StemLook::Auto | StemLook::None);
                    if set || event.look.longer != 0 {
                        let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                        found.push((Lane { staff, voice }, at));
                    }
                }
            }
        }
    }
    Ok(found)
}
/// Kennungen der Einsätze oder Zeichen, deren Lage zu diesen Takten gehört.
fn owners(score: &Score, grid: &TickGrid<'_>, params: Params) -> Result<Vec<String>> {
    let span = params.span(score);
    let ids: Vec<_> = score.measures[span.clone()]
        .iter()
        .map(Measure::id)
        .collect();
    let events = || {
        let bars = score.staves().flat_map(|s| &s.measures[span.clone()]);
        bars.flat_map(|m| m.voices.voices.iter().flatten())
    };
    if params.class == Class::Spaces {
        let staves: Vec<_> = score.staves().map(Staff::id).collect();
        let mut names: Vec<_> = events().map(|e| format!("space/{}", e.id())).collect();
        for name in ids.iter().flat_map(|bar| super::spaces::names(*bar)) {
            names.extend(staves.iter().map(|staff| format!("{name}/{staff}")));
            names.push(name);
        }
        return Ok(names);
    }
    let mut heads = std::collections::HashSet::new();
    for event in events() {
        heads.insert(event.id());
        if let EventKind::Chord { heads: own } = &event.kind {
            heads.extend(own.iter().map(NoteHead::id));
        }
    }
    let within = |time: TimeAnchor| -> Result<bool> {
        let at = grid.position(time)?;
        let bar = grid.bounds().partition_point(|b| *b <= at).max(1) - 1;
        Ok(ids.contains(&score.measures[bar.min(score.measures.len() - 1)].id()))
    };
    let mut names = Vec::new();
    for mark in &score.marks {
        let own = match mark.anchor {
            MarkAnchor::Head { head_id } => heads.contains(&head_id),
            MarkAnchor::Event { event_id } => heads.contains(&event_id),
            MarkAnchor::TwoHeads { first, .. } | MarkAnchor::EventRange { first, .. } => {
                heads.contains(&first)
            }
            MarkAnchor::Position { time } | MarkAnchor::TimeSpan { start: time, .. } => {
                within(time)?
            }
        };
        if own {
            names.push(format!("mark/{}", mark.id()));
        }
    }
    Ok(names)
}
/// Wie viele Wünsche jeder Art es im Bereich gibt.
pub(super) fn count(
    doc: &Document,
    lens: &Lens,
    first: usize,
    last: Option<usize>,
) -> Result<Value> {
    let score = &doc.scores[0];
    let grid = TickGrid::new(score)?;
    let params = |class| Params { class, first, last };
    let placed = |class| -> Result<usize> {
        let own = owners(score, &grid, params(class))?;
        let own: std::collections::HashSet<_> = own.into_iter().collect();
        let all = place::placements(doc, lens).iter();
        Ok(all.filter(|p| own.contains(&p.part)).count())
    };
    let span = params(Class::Breaks).span(score);
    Ok(json!({"wishes": {
        "stems": stems(score, &grid, params(Class::Stems))?.len(),
        "texts": placed(Class::Texts)?,
        "spaces": placed(Class::Spaces)?,
        "breaks": place::broken(doc, lens).into_iter().filter(|b| span.contains(b)).count(),
    }}))
}
pub(super) fn run(e: &mut Editor, params: Params) -> Result<()> {
    let doc = e.session.document();
    let score = &doc.scores[0];
    let grid = TickGrid::new(score)?;
    match params.class {
        Class::Stems => {
            let all = stems(score, &grid, params)?;
            e.at_once("Hälse zurücksetzen", |e| {
                for (lane, slot) in all {
                    for step in [
                        json!({"action":"stem","stem":"auto"}),
                        json!({"action":"length","by":0}),
                    ] {
                        let mut wish =
                            json!({"staff":lane.staff,"voice":lane.voice,"slot":slot,"last":slot});
                        for (key, value) in step.as_object().into_iter().flatten() {
                            wish[key] = value.clone();
                        }
                        look::apply(&mut e.session, &serde_json::from_value(wish)?)?;
                    }
                }
                Ok(())
            })
        }
        Class::Texts | Class::Spaces => {
            let own = owners(score, &grid, params)?;
            let own: std::collections::HashSet<_> = own.into_iter().collect();
            let name = if params.class == Class::Texts {
                "Lagen zurücksetzen"
            } else {
                "Abstände zurücksetzen"
            };
            place::edit(&mut e.session, &e.lens, name, |view| {
                view.placements.retain(|p| !own.contains(&p.part));
                Ok(())
            })
        }
        Class::Breaks => {
            let span = params.span(score);
            let ids: Vec<_> = score.measures[span].iter().map(Measure::id).collect();
            place::edit(&mut e.session, &e.lens, "Umbrüche entfernen", |view| {
                view.local_breaks
                    .retain(|b| b.anchor.measure_id().is_none_or(|m| !ids.contains(&m)));
                Ok(())
            })
        }
    }
}
