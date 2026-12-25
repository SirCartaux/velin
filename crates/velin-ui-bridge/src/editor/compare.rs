//! Vergleich zweier Fassungen. Kennungen und Zeitstempel zählen nicht, nur was
//! auf dem Papier steht oder klingt.
use super::*;
use std::collections::BTreeMap;
use velin_model::{Document, MarkAnchor, MarkKind, MarkParameters, MarkScope};
use velin_notation::pitch_name;

/// Noten und Zeichen je Zeile und Zeitpunkt als lesbarer Text.
type Found = BTreeMap<(usize, usize, usize), Vec<String>>;

fn notes(score: &Score) -> Result<Found> {
    let grid = TickGrid::new(score)?;
    let mut all = Found::new();
    for (staff, line) in score.staves().enumerate() {
        for (bar, measure) in line.measures.iter().enumerate() {
            for (voice, own) in measure.voices.voices.iter().enumerate() {
                for event in own {
                    let slot = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
                    let heads = match &event.kind {
                        EventKind::Chord { heads } => {
                            let mut all: Vec<_> = heads.iter().map(|h| h.written).collect();
                            all.sort_by_key(|p| written_height(*p));
                            all.into_iter()
                                .map(pitch_name)
                                .collect::<Vec<_>>()
                                .join(" ")
                        }
                        EventKind::Rest(_) => "Pause".into(),
                    };
                    let length = grid.duration(event)?;
                    let own = format!("{heads}, {}", value_of(length));
                    all.entry((slot, staff, voice)).or_default().push(own);
                }
            }
        }
    }
    Ok(all)
}
/// Dauer als Bruch einer Ganzen.
fn value_of(ticks: usize) -> String {
    let mut parts = (ticks, TickGrid::WHOLE);
    while parts.1 > 0 {
        parts = (parts.1, parts.0 % parts.1);
    }
    format!("{}/{}", ticks / parts.0, TickGrid::WHOLE / parts.0)
}
/// Name eines Zeichens im Bericht.
fn name(kind: MarkKind) -> &'static str {
    match kind {
        MarkKind::Tie | MarkKind::TieIn => "Haltebogen",
        MarkKind::Slur => "Bogen",
        MarkKind::Glissando => "Übergang",
        MarkKind::HammerOn => "Bindung",
        MarkKind::TwoNoteTremolo | MarkKind::Tremolo => "Tremolo",
        MarkKind::Arpeggio => "Arpeggio",
        MarkKind::Articulation => "Artikulation",
        MarkKind::Ornament => "Verzierung",
        MarkKind::Lyric => "Silbe",
        MarkKind::Fingering => "Fingersatz",
        MarkKind::Dynamic => "Dynamik",
        MarkKind::Tempo => "Tempo",
        MarkKind::Text => "Text",
        MarkKind::Expression => "Ausdruck",
        MarkKind::RehearsalMark => "Probenmarke",
        MarkKind::ChordSymbol => "Akkord",
        MarkKind::HarpPedal => "Harfenpedal",
        MarkKind::Fretboard => "Griffbild",
        MarkKind::Fermata => "Fermate",
        MarkKind::Breath => "Atemzeichen",
        MarkKind::Pedal => "Pedal",
        MarkKind::OctaveLine => "Oktavlinie",
        MarkKind::TechniqueLine => "Techniklinie",
        MarkKind::Hairpin => "Gabel",
        MarkKind::TempoLine => "Tempoverlauf",
        MarkKind::RestBreak => "Pausengrenze",
        MarkKind::BarRepeat => "Taktwiederholung",
        MarkKind::Symbol => "Symbol",
        MarkKind::Enclosure => "Akkordklammer",
        MarkKind::Sticking => "Handsatz",
        MarkKind::Pluck => "Zupfhand",
        MarkKind::StringNumber => "Saitennummer",
        MarkKind::Picture => "Bild",
        MarkKind::Harmonic => "Flageolett",
        MarkKind::Bend => "Bending",
        MarkKind::Dive => "Tremolohebel",
        MarkKind::Analysis => "Analyse",
        MarkKind::Figures => "Generalbass",
    }
}
/// Alle Zeichen an ihrer Stelle. Ein Bogen nennt auch sein Ende.
fn signs(score: &Score) -> Result<Found> {
    let grid = TickGrid::new(score)?;
    let mut homes = std::collections::HashMap::new();
    let mut tops = std::collections::HashMap::new();
    for (staff, line) in score.staves().enumerate() {
        tops.entry(line.owner_instrument).or_insert(staff);
        tops.insert(line.id(), staff);
        for (bar, measure) in line.measures.iter().enumerate() {
            for (voice, own) in measure.voices.voices.iter().enumerate() {
                for event in own {
                    let place = (
                        grid.bounds()[bar] + TickGrid::ticks(event.offset)?,
                        staff,
                        voice,
                    );
                    homes.insert(event.id(), (place, String::new()));
                    if let EventKind::Chord { heads } = &event.kind {
                        for head in heads {
                            homes.insert(head.id(), (place, pitch_name(head.written)));
                        }
                    }
                }
            }
        }
    }
    let mut all = Found::new();
    for mark in &score.marks {
        let staff = match mark.scope {
            MarkScope::Instrument { instrument_id } => tops.get(&instrument_id),
            MarkScope::Staff { staff_id } | MarkScope::Voice { staff_id, .. } => {
                tops.get(&staff_id)
            }
            _ => None,
        };
        let staff = staff.copied().unwrap_or(0);
        let ends = match mark.anchor {
            MarkAnchor::Head { head_id } => (homes.get(&head_id).cloned(), None),
            MarkAnchor::Event { event_id } => (homes.get(&event_id).cloned(), None),
            MarkAnchor::TwoHeads { first, second } => {
                (homes.get(&first).cloned(), homes.get(&second).cloned())
            }
            MarkAnchor::EventRange { first, last } => {
                (homes.get(&first).cloned(), homes.get(&last).cloned())
            }
            MarkAnchor::Position { time } => (
                Some(((grid.position(time)?, staff, 0), String::new())),
                None,
            ),
            MarkAnchor::TimeSpan { start, end } => {
                let at =
                    |time| -> Result<_> { Ok(((grid.position(time)?, staff, 0), String::new())) };
                (Some(at(start)?), Some(at(end)?))
            }
        };
        let (Some((place, head)), end) = ends else {
            continue;
        };
        let value = match &mark.parameters {
            MarkParameters::None => String::new(),
            MarkParameters::Text(text) => format!(" „{text}“"),
            MarkParameters::Numeric(n) => format!(" {n}"),
            MarkParameters::Lyric(own) => {
                let after = match (own.hyphen, own.extend) {
                    (true, _) => "-",
                    (_, true) => "_",
                    _ => "",
                };
                format!(" {}. „{}{after}“", own.verse, own.text)
            }
        };
        let head = if head.is_empty() {
            head
        } else {
            format!(" an {head}")
        };
        let end = end.map(|((slot, ..), _)| -> Result<String> {
            let bar = grid.locate(slot.min(grid.end() - 1))?.0;
            let beat = value_of(slot - grid.bounds()[bar]);
            Ok(format!(" bis Takt {} nach {beat}", bar + 1))
        });
        let end = end.transpose()?.unwrap_or_default();
        let text = format!("{}{value}{head}{end}", name(mark.kind));
        all.entry(place).or_default().push(text);
    }
    for mark in form::labels(score, &grid) {
        let slot = mark["slot"].as_u64().unwrap_or(0) as usize;
        let text = mark["value"].as_str().unwrap_or("");
        all.entry((slot, 0, 0))
            .or_default()
            .push(format!("Form „{text}“"));
    }
    all.values_mut().for_each(|own| own.sort());
    Ok(all)
}
pub(super) fn run(one: &Document, two: &Document) -> Result<Value> {
    let mut list = Vec::new();
    let mut add = |kind: &str, bar: Option<usize>, staff: Option<String>, old: &str, new: &str| {
        list.push(json!({"kind":kind,"bar":bar.map(|b| b + 1),"staff":staff,"old":old,"new":new}));
    };
    let (a, b) = (files::details(&one.metadata), files::details(&two.metadata));
    for key in ["title", "subtitle", "author", "lyricist", "rights"] {
        if a[key] != b[key] {
            let text = |v: &Value| v[key].as_str().unwrap_or("").to_owned();
            add(key, None, None, &text(&a), &text(&b));
        }
    }
    if a["fields"] != b["fields"] {
        add(
            "fields",
            None,
            None,
            &a["fields"].to_string(),
            &b["fields"].to_string(),
        );
    }
    let (one, two) = (&one.scores[0], &two.scores[0]);
    let names = |score: &Score| -> Vec<String> {
        let parts = score.instruments.iter();
        parts
            .flat_map(|p| p.staves.iter().map(|_| p.long_name.clone()))
            .collect()
    };
    let (left, right) = (names(one), names(two));
    if left != right {
        add("parts", None, None, &left.join(", "), &right.join(", "));
    }
    let meters = |score: &Score| -> Result<Vec<String>> {
        let bars = score.measures.iter().enumerate();
        bars.map(|(bar, m)| {
            let groups = m.nominal().groups().iter();
            let groups: Vec<_> = groups
                .map(|g| format!("{}/{}", g.count(), g.denominator()))
                .collect();
            let lines = 0..score.staves().count();
            let mut keys = lines.map(|s| key::name(score, s, bar)).collect::<Vec<_>>();
            keys.dedup();
            Ok(format!("{}, {}", groups.join("+"), keys.join(" / ")))
        })
        .collect()
    };
    let (bars, others) = (meters(one)?, meters(two)?);
    for (bar, (old, new)) in bars.iter().zip(&others).enumerate() {
        let before = bar.checked_sub(1).map(|p| (&bars[p], &others[p]));
        // Nur wo der Unterschied beginnt.
        if old != new && before != Some((old, new)) {
            add("meter", Some(bar), None, old, new);
        }
    }
    if bars.len() != others.len() {
        let count = |n: usize| format!("{n} Takte");
        add("bars", None, None, &count(bars.len()), &count(others.len()));
    }
    let grid = TickGrid::new(if bars.len() >= others.len() { one } else { two })?;
    let names = if left.len() >= right.len() {
        left
    } else {
        right
    };
    for (kind, old, new) in [
        ("notes", notes(one)?, notes(two)?),
        ("signs", signs(one)?, signs(two)?),
    ] {
        let places: std::collections::BTreeSet<_> = old.keys().chain(new.keys()).collect();
        for place in places {
            let own = |all: &Found| all.get(place).map(|t| t.join("; ")).unwrap_or_default();
            let (old, new) = (own(&old), own(&new));
            if old != new {
                let bar = grid.locate(place.0.min(grid.end() - 1))?.0;
                add(kind, Some(bar), names.get(place.1).cloned(), &old, &new);
            }
        }
    }
    Ok(json!({"changes": list}))
}
