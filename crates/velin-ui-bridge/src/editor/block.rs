//! Bereiche über mehrere Zeilen und Stimmen, mit einem Filter für alles, was
//! nicht mitkommen soll, und viele gleiche Änderungen als ein Schritt.
use super::*;
use serde::Serialize;
use std::collections::BTreeSet;
use velin_command::{PianoClip, SetMarksCommand, remove_range};
use velin_model::{
    Mark, MarkAnchor, MarkKind, MarkParameters, MarkScope, ObjectId, Score, TimeAnchor,
};

/// Was kopiert, ersetzt oder entfernt wird.
#[derive(Deserialize)]
pub(super) struct Block {
    /// `copy`, `cut`, `clear`, `paste` oder `double`.
    action: String,
    /// Oberste Zeile, beim Einsetzen die Zielzeile.
    staff: usize,
    /// Unterste Zeile, beim Einsetzen ohne Bedeutung.
    #[serde(default)]
    to: usize,
    /// Beginn und ausgeschlossenes Ende.
    slot: usize,
    #[serde(default)]
    end: usize,
    /// Ausgelassenes: `notes`, `voice1` bis `voice4`, `lyric`, `dynamic`,
    /// `sign`, `chord` oder `text`. `words` lässt alles Geschriebene weg: Texte,
    /// Silben und Dynamik samt Gabeln.
    #[serde(default)]
    skip: BTreeSet<String>,
    /// Zielstimme beim Einsetzen, wenn nur eine kopiert ist.
    #[serde(default)]
    voice: Option<usize>,
    /// Beim Duplizieren kommt auch mit, was für alle Instrumente gilt.
    #[serde(default)]
    whole: bool,
    /// Einzeln Gewähltes als Zeile, Stimme, Einsatz und auf Wunsch Kopf. Dann
    /// gilt die Änderung nur ihm.
    #[serde(default)]
    only: Vec<Vec<usize>>,
    /// Kennungen einzeln gewählter Zeichen.
    #[serde(default)]
    ids: Vec<String>,
}
impl Block {
    fn plain(staff: usize, to: usize, (slot, end): (usize, usize)) -> Self {
        Self {
            action: String::new(),
            staff,
            to,
            slot,
            end,
            skip: BTreeSet::new(),
            voice: None,
            whole: false,
            only: Vec::new(),
            ids: Vec::new(),
        }
    }
}
#[derive(Serialize, Deserialize)]
struct Part {
    staff: usize,
    voice: usize,
    /// Leerraum vor dem ersten Einsatz.
    delay: usize,
    clip: PianoClip,
}
/// Zeichen an einem Einsatz, unabhängig von dessen Noten.
#[derive(Serialize, Deserialize)]
struct Sign {
    staff: usize,
    voice: usize,
    slot: usize,
    /// Zweiter Einsatz eines Bogens.
    last: Option<usize>,
    head: Option<usize>,
    mark: Mark,
}
/// Kopierter Bereich, Zeilen zählen ab seiner obersten.
#[derive(Serialize, Deserialize)]
pub(super) struct Clip {
    pub(super) staves: usize,
    pub(super) ticks: usize,
    pub(super) count: usize,
    pub(super) staff: usize,
    parts: Vec<Part>,
    signs: Vec<Sign>,
    /// Zeichen an einer Zeitstelle mit Beginn und Ende.
    loose: Vec<(usize, usize, usize, Mark)>,
    skip: BTreeSet<String>,
    /// Einzeln Gewähltes verdrängt nur in diesen Zeilen und Stimmen.
    pub(super) lanes: Option<BTreeSet<(usize, usize)>>,
}
impl Clip {
    pub(super) fn marks(&self) -> impl Iterator<Item = &Mark> {
        let bound = self.parts.iter().flat_map(|p| p.clip.signs());
        let signs = self.signs.iter().map(|s| &s.mark);
        bound.chain(signs).chain(self.loose.iter().map(|l| &l.3))
    }
    /// Zeichen, die nicht an den Noten einer Phrase hängen.
    pub(super) fn marks_mut(&mut self) -> impl Iterator<Item = &mut Mark> {
        let signs = self.signs.iter_mut().map(|s| &mut s.mark);
        signs.chain(self.loose.iter_mut().map(|l| &mut l.3))
    }
    /// Hält ein Ausschnitt von außen zusammen?
    pub(super) fn is_sound(&self, limit: usize) -> bool {
        let inside = |staff: usize, slot: usize| staff < self.staves && slot <= self.ticks;
        let lanes = self.lanes.iter().flatten();
        (1..=limit).contains(&self.staves)
            && (1..=limit).contains(&self.ticks)
            && self
                .parts
                .iter()
                .all(|p| inside(p.staff, p.delay) && p.voice < 4 && p.clip.is_sound(limit))
            && self
                .signs
                .iter()
                .all(|s| inside(s.staff, s.slot.max(s.last.unwrap_or(0))) && s.voice < 4)
            && self.loose.iter().all(|l| l.1 <= l.2 && inside(l.0, l.2))
            && lanes.into_iter().all(|l| l.0 < self.staves && l.1 < 4)
    }
    /// Zahl der kopierten Stimmen.
    pub(super) fn voices(&self) -> usize {
        self.parts.len()
    }
    /// Eine einzelne Stimme lässt sich auch gedehnt einsetzen.
    fn single(&self) -> Option<PianoClip> {
        match self.parts.as_slice() {
            [part] => Some(part.clip.clone()),
            _ => None,
        }
    }
    /// Eine einzelne kopierte Stimme gehört ab jetzt in eine andere.
    fn revoice(&mut self, voice: usize) -> Result<()> {
        let lanes = self.lanes.as_ref();
        let there = |v: &usize| lanes.is_none_or(|l| l.iter().any(|l| l.1 == *v));
        let mut own = (0..4).filter(|v| voice_of(&self.skip, *v)).filter(there);
        let (Some(old), None) = (own.next(), own.next()) else {
            return Ok(());
        };
        if let Some(lanes) = &mut self.lanes {
            *lanes = lanes.iter().map(|l| (l.0, voice)).collect();
        }
        let number = Lane { staff: 0, voice }.number()?;
        let move_ = |mark: &mut Mark| {
            if let MarkScope::Voice { voice, .. } = &mut mark.scope {
                *voice = number;
            }
        };
        for part in &mut self.parts {
            part.voice = voice;
        }
        for sign in &mut self.signs {
            sign.voice = voice;
            move_(&mut sign.mark);
        }
        for loose in &mut self.loose {
            move_(&mut loose.3);
        }
        self.skip.insert(format!("voice{}", old + 1));
        self.skip.remove(&format!("voice{}", voice + 1));
        Ok(())
    }
}
/// Name der Klasse im Filter.
fn class(kind: MarkKind) -> Option<&'static str> {
    Some(match kind {
        MarkKind::Lyric => "lyric",
        MarkKind::Dynamic | MarkKind::Hairpin | MarkKind::Expression => "dynamic",
        MarkKind::ChordSymbol | MarkKind::Fretboard => "chord",
        MarkKind::BarRepeat => "repeat",
        MarkKind::Text | MarkKind::Analysis | MarkKind::Figures | MarkKind::TechniqueLine => "text",
        MarkKind::Articulation
        | MarkKind::Ornament
        | MarkKind::Tremolo
        | MarkKind::Fingering
        | MarkKind::Fermata
        | MarkKind::Breath
        | MarkKind::Arpeggio
        | MarkKind::Slur
        | MarkKind::Pedal
        | MarkKind::Symbol
        | MarkKind::Enclosure
        | MarkKind::Sticking
        | MarkKind::Pluck
        | MarkKind::StringNumber
        | MarkKind::Harmonic
        | MarkKind::Bend
        | MarkKind::Dive
        | MarkKind::Picture
        | MarkKind::HarpPedal
        | MarkKind::OctaveLine => "sign",
        _ => return None,
    })
}
fn voice_of(skip: &BTreeSet<String>, voice: usize) -> bool {
    !skip.contains(&format!("voice{}", voice + 1))
}
fn wanted(skip: &BTreeSet<String>, kind: MarkKind) -> bool {
    let written = matches!(
        kind,
        MarkKind::Text
            | MarkKind::Expression
            | MarkKind::Lyric
            | MarkKind::Dynamic
            | MarkKind::Hairpin
    );
    !(written && skip.contains("words")) && class(kind).is_none_or(|name| !skip.contains(name))
}
/// Einsätze einer Stimme im Bereich, nach Zeit geordnet.
fn onsets(
    score: &Score,
    lane: Lane,
    (from, end): (usize, usize),
) -> Result<Vec<(usize, &velin_model::Event)>> {
    let grid = TickGrid::new(score)?;
    let line = score.staff_at(lane.staff);
    let line = line.ok_or("Diese Notenzeile gibt es nicht.")?;
    let mut all = Vec::new();
    for bar in grid.locate(from)?.0..=grid.locate(end - 1)?.0 {
        for event in lane.at(line, bar)? {
            let at = grid.bounds()[bar] + TickGrid::ticks(event.offset)?;
            if (from..end).contains(&at) {
                all.push((at, event));
            }
        }
    }
    all.sort_by_key(|e| e.0);
    Ok(all)
}
/// Zeile eines Zeichens. Was dem ganzen Instrument gilt, zählt zu dessen
/// oberster Zeile.
fn staff_of(score: &Score, mark: &Mark) -> Option<usize> {
    if let MarkScope::Instrument { instrument_id } = mark.scope {
        let own = score
            .staves()
            .position(|s| s.owner_instrument == instrument_id);
        return own;
    }
    let own = match mark.scope {
        MarkScope::Staff { staff_id } | MarkScope::Voice { staff_id, .. } => staff_id,
        _ => return None,
    };
    score.staves().position(|s| s.id() == own)
}
/// Beginn und Ende eines Zeichens an einer Zeitstelle.
fn span(grid: &TickGrid, anchor: MarkAnchor) -> Option<(usize, usize)> {
    match anchor {
        MarkAnchor::Position { time } => {
            let at = grid.position(time).ok()?;
            Some((at, at))
        }
        MarkAnchor::TimeSpan { start, end } => {
            Some((grid.position(start).ok()?, grid.position(end).ok()?))
        }
        _ => None,
    }
}
/// Dasselbe Zeichen mit neuer Kennung an anderer Stelle.
pub(super) fn copy(
    source: &Mark,
    anchor: MarkAnchor,
    line: &velin_model::Staff,
    order: u64,
) -> Result<Mark> {
    let mut mark = Mark::new(id()?, source.kind, anchor, order)?;
    mark.scope = match source.scope {
        MarkScope::Voice { voice, .. } => MarkScope::Voice {
            staff_id: line.id(),
            voice,
        },
        MarkScope::Instrument { .. } => MarkScope::Instrument {
            instrument_id: line.owner_instrument,
        },
        _ => MarkScope::Staff {
            staff_id: line.id(),
        },
    };
    mark.visible = source.visible;
    mark.playback = source.playback;
    mark.style_ref = source.style_ref;
    mark.style_overrides.clone_from(&source.style_overrides);
    mark.parameters = source.parameters.clone();
    mark.line.clone_from(&source.line);
    Ok(mark)
}
fn signs(
    score: &Score,
    lane: Lane,
    offset: usize,
    from: usize,
    events: &[(usize, &velin_model::Event)],
    keep: impl Fn(MarkKind) -> bool,
) -> Vec<Sign> {
    let at = |id: ObjectId| events.iter().find(|e| e.1.id() == id).map(|e| e.0 - from);
    let head_at = |wanted: ObjectId| {
        events.iter().find_map(|(slot, event)| match &event.kind {
            EventKind::Chord { heads } => {
                let head = heads.iter().position(|h| h.id() == wanted)?;
                Some((slot - from, head))
            }
            EventKind::Rest(_) => None,
        })
    };
    let marks = score.marks.iter().filter(|m| keep(m.kind));
    marks
        .filter_map(|mark| {
            let (slot, last, head) = match mark.anchor {
                MarkAnchor::Event { event_id } => (at(event_id)?, None, None),
                MarkAnchor::EventRange { first, last } => (at(first)?, Some(at(last)?), None),
                MarkAnchor::Head { head_id } => {
                    let (slot, head) = head_at(head_id)?;
                    (slot, None, Some(head))
                }
                _ => return None,
            };
            Some(Sign {
                staff: offset,
                voice: lane.voice,
                slot,
                last,
                head,
                mark: mark.clone(),
            })
        })
        .collect()
}
/// Das Stück mit nichts als dem einzeln Gewählten im Bereich. Was in einer
/// Teilung fehlt, wird dort zur Pause.
fn pruned(score: &Score, block: &Block) -> Result<Score> {
    let grid = TickGrid::new(score)?;
    let mut own = score.clone();
    let lines = own.instruments.iter_mut().flat_map(|i| &mut i.staves);
    for (staff, line) in lines.enumerate() {
        for (bar, measure) in line.measures.iter_mut().enumerate() {
            let start = grid.bounds()[bar];
            for (voice, events) in measure.voices.voices.iter_mut().enumerate() {
                let mut groups = BTreeSet::new();
                for event in events.iter_mut() {
                    let slot = start + TickGrid::ticks(event.offset)?;
                    let heads = block.heads(staff, voice, slot);
                    let Some(heads) = heads else {
                        event.kind = notes::rest();
                        event.grace.clear();
                        continue;
                    };
                    groups.extend(event.tuplet_ids.iter().copied());
                    if let (false, EventKind::Chord { heads: all }) =
                        (heads.is_empty(), &mut event.kind)
                    {
                        let mut i = 0..;
                        all.retain(|_| i.next().is_some_and(|i| heads.contains(&i)));
                    }
                }
                let mut wrong = false;
                events.retain(|event| {
                    let slot = TickGrid::ticks(event.offset).map(|t| start + t);
                    wrong |= slot.is_err();
                    slot.is_ok_and(|s| block.heads(staff, voice, s).is_some())
                        || event.tuplet_ids.iter().any(|t| groups.contains(t))
                });
                if wrong {
                    return Err("Ein Einsatz liegt außerhalb des Rasters.".into());
                }
            }
        }
    }
    let ids = grip::with_symbols(score, &block.ids);
    own.marks.retain(|m| {
        let loose = matches!(
            m.anchor,
            MarkAnchor::Position { .. } | MarkAnchor::TimeSpan { .. }
        );
        !loose || ids.contains(&m.id().to_string())
    });
    Ok(own)
}
impl Block {
    /// Gewählte Köpfe eines Einsatzes, leer steht für alle.
    fn heads(&self, staff: usize, voice: usize, slot: usize) -> Option<BTreeSet<usize>> {
        let own = self.only.iter().filter(|o| o[..] == [staff, voice, slot]);
        if own.count() > 0 {
            return Some(BTreeSet::new());
        }
        let one = |o: &&Vec<usize>| o.len() == 4 && o[..3] == [staff, voice, slot];
        let heads: BTreeSet<_> = self.only.iter().filter(one).map(|o| o[3]).collect();
        (!heads.is_empty()).then_some(heads)
    }
}
/// Bereich oder einzeln Gewähltes für die Zwischenablage.
fn take(score: &Score, block: &Block) -> Result<Clip> {
    if block.only.is_empty() {
        return capture(score, block);
    }
    let mut clip = capture(&pruned(score, block)?, block)?;
    clip.lanes = Some(clip.parts.iter().map(|p| (p.staff, p.voice)).collect());
    Ok(clip)
}
fn capture(score: &Score, block: &Block) -> Result<Clip> {
    let grid = TickGrid::new(score)?;
    let count = score.staves().count();
    if block.staff > block.to || block.to >= count || block.slot >= block.end {
        return Err("Wähle zuerst einen Bereich.".into());
    }
    let region = (block.slot, block.end.min(grid.end()));
    let mut clip = Clip {
        staves: 1 + block.to - block.staff,
        ticks: region.1 - region.0,
        count: 0,
        staff: block.staff,
        parts: Vec::new(),
        signs: Vec::new(),
        loose: Vec::new(),
        skip: block.skip.clone(),
        lanes: None,
    };
    for staff in block.staff..=block.to {
        for voice in (0..4).filter(|v| voice_of(&block.skip, *v)) {
            let lane = Lane { staff, voice };
            let events = onsets(score, lane, region)?;
            let (Some(first), Some(last)) = (events.first(), events.last()) else {
                continue;
            };
            clip.count += events.len();
            let offset = staff - block.staff;
            if block.skip.contains("notes") {
                let keep = |kind| class(kind).is_some() && wanted(&block.skip, kind);
                clip.signs
                    .extend(signs(score, lane, offset, region.0, &events, keep));
                continue;
            }
            let own = PianoClip::capture(score, lane, first.0, last.0)?;
            clip.parts.push(Part {
                staff: offset,
                voice,
                delay: first.0 - region.0,
                clip: own.with_signs(|kind| wanted(&block.skip, kind)),
            });
        }
    }
    for mark in &score.marks {
        let own = staff_of(score, mark).filter(|s| (block.staff..=block.to).contains(s));
        let (Some(staff), Some((start, end))) = (own, span(&grid, mark.anchor)) else {
            continue;
        };
        let inside = (region.0..region.1).contains(&start) && end <= region.1;
        if inside && class(mark.kind).is_some() && wanted(&block.skip, mark.kind) {
            clip.loose.push((
                staff - block.staff,
                start - region.0,
                end - region.0,
                mark.clone(),
            ));
        }
    }
    if clip.count == 0 && clip.loose.is_empty() {
        return Err("In diesem Bereich steht nichts, was der Filter zulässt.".into());
    }
    Ok(clip)
}
impl Editor {
    /// Führt alles in einem Schritt aus. Bei einem Fehler bleibt nichts davon.
    pub(super) fn at_once(
        &mut self,
        name: &'static str,
        run: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<()> {
        let start = self.session.begin();
        match run(self) {
            Ok(()) => {
                self.session.finish(start, name);
                Ok(())
            }
            Err(error) => {
                self.session.cancel(start)?;
                Err(error)
            }
        }
    }
    pub(super) fn live(&mut self, change: Option<Value>, fresh: bool) -> Result<()> {
        // Ein neuer Griff lässt den vorigen als eigenen Schritt stehen.
        if let Some((start, revision)) = self.live.take()
            && !fresh
            && revision == self.session.revision().get()
        {
            self.session.cancel(start)?;
        }
        let Some(change) = change else {
            return Ok(());
        };
        let own: Request = serde_json::from_value(self.translate_value(change)?)?;
        let drags = matches!(
            own,
            Request::Nudge(_)
                | Request::String(_)
                | Request::Grace(_)
                | Request::Rest(_)
                | Request::Each { .. }
                | Request::Wedge(_)
                | Request::Dynamic(_)
                | Request::Gradual(_)
                | Request::Ends(_)
                | Request::Volta(_)
        );
        if !drags {
            return Err("Diese Änderung lässt sich nicht ziehen.".into());
        }
        let start = self.session.begin();
        match self.edit(own) {
            Ok(()) => {
                self.live = Some((start, self.session.revision().get()));
                Ok(())
            }
            Err(error) => {
                self.session.cancel(start)?;
                Err(error)
            }
        }
    }
    pub(super) fn each(&mut self, list: Vec<Value>) -> Result<()> {
        if list.is_empty() || list.len() > 4096 {
            return Err("Wähle zuerst etwas aus.".into());
        }
        let all: Vec<Request> = list
            .into_iter()
            .map(|own| Ok(serde_json::from_value(self.translate_value(own)?)?))
            .collect::<Result<_>>()?;
        if !all.iter().all(Request::joins) {
            return Err("Das lässt sich nicht zusammenfassen.".into());
        }
        let marks = &self.session.document().scores[0].marks;
        let known: BTreeSet<_> = marks.iter().map(|m| m.id().to_string()).collect();
        self.at_once("Auswahl ändern", |editor| {
            all.into_iter().try_for_each(|own| match own {
                // Der Griff ist mit seinem Akkordsymbol schon gegangen.
                Request::Remove { id }
                    if known.contains(&id)
                        && !editor.session.document().scores[0]
                            .marks
                            .iter()
                            .any(|m| m.id().to_string() == id) =>
                {
                    Ok(())
                }
                Request::Transpose(wish) => transpose::direct(&mut editor.session, wish),
                own => editor.edit(own),
            })
        })
    }
    pub(super) fn block(&mut self, block: &Block) -> Result<()> {
        match block.action.as_str() {
            "copy" => {
                let clip = take(&self.session.document().scores[0], block)?;
                self.held = self.hold(clip.single(), Some(clip), Default::default())?;
                Ok(())
            }
            "cut" | "clear" => {
                if !block.only.is_empty() || !block.ids.is_empty() {
                    let held = match block.action.as_str() {
                        "cut" => {
                            let clip = take(&self.session.document().scores[0], block)?;
                            Some(self.hold(clip.single(), Some(clip), Default::default())?)
                        }
                        _ => None,
                    };
                    self.at_once("Auswahl entfernen", |editor| editor.drop_only(block))?;
                    if let Some(held) = held {
                        self.held = held;
                    }
                    return Ok(());
                }
                let clip = capture(&self.session.document().scores[0], block)?;
                self.at_once("Bereich entfernen", |editor| {
                    editor.empty(
                        block.staff,
                        clip.staves,
                        (block.slot, block.end),
                        &block.skip,
                    )
                })?;
                if block.action == "cut" {
                    self.held = self.hold(clip.single(), Some(clip), Default::default())?;
                }
                Ok(())
            }
            "paste" => {
                let mut clip = self
                    .held
                    .block
                    .take()
                    .ok_or("Kopiere zuerst einen Bereich.")?;
                let fits = block.voice.map_or(Ok(()), |v| clip.revoice(v));
                if let Err(error) = fits {
                    self.held.block = Some(clip);
                    return Err(error);
                }
                let done = self.at_once("Bereich einsetzen", |editor| {
                    editor.supply()?;
                    editor.grow(block.slot + clip.ticks)?;
                    editor.place(&clip, block)
                });
                self.held.block = Some(clip);
                done
            }
            "double" => {
                let clip = take(&self.session.document().scores[0], block)?;
                self.at_once("Duplizieren", |editor| {
                    editor.grow(block.end + clip.ticks)?;
                    let target = Block::plain(block.staff, block.to, (block.end, 0));
                    editor.place(&clip, &target)?;
                    if block.whole {
                        editor.common((block.slot, block.end))?;
                    }
                    Ok(())
                })
            }
            _ => Err("Diese Änderung gibt es nicht.".into()),
        }
    }
    /// Schreibt Übemarken, Tempi und Systemtexte eines Bereichs dahinter.
    fn common(&mut self, region: (usize, usize)) -> Result<()> {
        let score = &self.session.document().scores[0];
        let grid = TickGrid::new(score)?;
        let long = region.1 - region.0;
        let shared = |m: &&Mark| {
            m.scope == MarkScope::Default
                && matches!(
                    m.kind,
                    MarkKind::RehearsalMark
                        | MarkKind::Tempo
                        | MarkKind::TempoLine
                        | MarkKind::Text
                        | MarkKind::Expression
                        | MarkKind::Fermata
                )
        };
        let mut marks = score.marks.clone();
        let mut fresh = BTreeSet::new();
        for mark in score.marks.iter().filter(shared) {
            let Some((from, to)) = span(&grid, mark.anchor) else {
                continue;
            };
            let at = from + long;
            let inside = (region.0..region.1).contains(&from) && to <= region.1;
            // Eine Übemarke steht nur am Anfang eines Takts.
            let fits = mark.kind != MarkKind::RehearsalMark || grid.bounds().contains(&at);
            if !inside || !fits {
                continue;
            }
            let anchor = match mark.anchor {
                MarkAnchor::TimeSpan { .. } => MarkAnchor::TimeSpan {
                    start: grid.anchor(at)?,
                    end: grid.anchor(to + long)?,
                },
                _ => MarkAnchor::Position {
                    time: grid.anchor(at)?,
                },
            };
            let mut new = Mark::new(id()?, mark.kind, anchor, self.session.revision().get())?;
            new.scope = MarkScope::Default;
            new.visible = mark.visible;
            new.playback = mark.playback;
            new.style_ref = mark.style_ref;
            new.style_overrides.clone_from(&mark.style_overrides);
            new.parameters = mark.parameters.clone();
            new.line.clone_from(&mark.line);
            // Was dort schon steht, weicht seinem Nachfolger.
            marks.retain(|m| {
                fresh.contains(&m.id())
                    || m.kind != new.kind
                    || m.scope != new.scope
                    || span(&grid, m.anchor).map(|s| s.0) != Some(at)
            });
            fresh.insert(new.id());
            marks.push(new);
        }
        if !fresh.is_empty() {
            let command = SetMarksCommand::new(score.id(), marks);
            self.session.execute(Box::new(command))?;
        }
        Ok(())
    }
    /// Am Ende des Stücks wächst es mit dem, was dort noch Platz braucht.
    fn grow(&mut self, until: usize) -> Result<()> {
        let grid = TickGrid::new(&self.session.document().scores[0])?;
        let bounds = grid.bounds();
        let bars = bounds.len() - 1;
        let last = bounds[bars] - bounds[bars - 1];
        let missing = until.saturating_sub(grid.end());
        if missing == 0 {
            return Ok(());
        }
        self.edit(Request::Extend {
            after: bars - 1,
            count: missing.div_ceil(last),
            before: false,
        })
    }
    /// Setzt die einzelne Stimme der Zwischenablage ein. Was dort steht, weicht.
    pub(super) fn paste(&mut self, lane: Lane, slot: usize, scale: i8) -> Result<()> {
        let clip = self.held.phrase.clone();
        let clip = clip.ok_or("Kopiere zuerst Noten oder Pausen.")?;
        let long = match scale {
            0 => clip.duration(),
            1 => clip.duration() * 2,
            -1 => clip.duration() / 2,
            _ => return Err("Möglich sind einfache, halbe und doppelte Werte.".into()),
        };
        self.at_once("Noten einsetzen", |editor| {
            editor.supply()?;
            editor.grow(slot + long)?;
            notes::vacate(&mut editor.session, &[lane], (slot, slot + long))?;
            let order = editor.session.revision().get() + 1;
            let score = &editor.session.document().scores[0];
            let (command, _) = clip.paste(score, lane, slot, scale, order)?;
            execute_visible(&mut editor.session, Box::new(command))
        })
    }
    /// Vereint die Zwischenablage mit dem, was schon dasteht: Bei gleichem
    /// Rhythmus entstehen Akkorde, sonst nimmt die nächste freie Stimme sie auf.
    pub(super) fn merge(&mut self, lane: Lane, slot: usize) -> Result<Value> {
        let clip = self.held.block.take();
        let (parts, long) = match (&clip, &self.held.phrase) {
            (Some(clip), _) => {
                let only = clip.parts.len() == 1 && clip.staves == 1;
                let own = clip.parts.iter().map(|p| {
                    let voice = if only { lane.voice } else { p.voice };
                    (p.staff, voice, p.delay, p.clip.clone())
                });
                (own.collect(), clip.ticks)
            }
            (None, Some(own)) => (vec![(0, lane.voice, 0, own.clone())], own.duration()),
            _ => return Err("Kopiere zuerst Noten oder einen Bereich.".into()),
        };
        let mut place = None;
        let done = self.at_once("Noten vereinen", |editor| {
            editor.supply()?;
            editor.grow(slot + long)?;
            for (staff, voice, delay, own) in &parts {
                let (staff, at) = (lane.staff + staff, slot + delay);
                if editor.session.document().scores[0]
                    .staff_at(staff)
                    .is_none()
                {
                    return Err("Unter dieser Zeile fehlt eine weitere.".into());
                }
                let mut free = [*voice, 1, 2, 3, 0].into_iter();
                let last = loop {
                    let voice = free
                        .next()
                        .ok_or("In diesem Bereich ist keine Stimme mehr frei.")?;
                    let lane = Lane { staff, voice };
                    let order = editor.session.revision().get() + 1;
                    let score = &editor.session.document().scores[0];
                    let Some((command, last)) = own.merge(score, lane, at, order)? else {
                        continue;
                    };
                    if command.changes() {
                        execute_visible(&mut editor.session, Box::new(command))?;
                    }
                    break (voice, last);
                };
                place.get_or_insert((staff, last.0, at, last.1));
            }
            match &clip {
                Some(clip) => {
                    editor.sign_all(&clip.signs, lane.staff, (slot, slot + long), false)?;
                    editor.scatter(clip, lane.staff, slot)
                }
                None => Ok(()),
            }
        });
        self.held.block = clip;
        done?;
        let (staff, voice, at, last) = place.unwrap_or((lane.staff, lane.voice, slot, slot));
        Ok(json!({"staff": staff, "voice": voice, "slot": at, "last": last}))
    }
    /// Entfernt genau das einzeln Gewählte. In einer Teilung bleibt eine Pause,
    /// solange dort noch etwas klingt.
    fn drop_only(&mut self, block: &Block) -> Result<()> {
        let lanes = block.only.iter().filter(|o| o.len() > 2);
        let lanes: BTreeSet<_> = lanes.map(|o| (o[0], o[1])).collect();
        let names = ("range.drop", "Auswahl entfernen", "Remove selection");
        notes::run(&mut self.session, names, |work| {
            for &(staff, voice) in &lanes {
                let lane = Lane { staff, voice };
                let own = block.only.iter().filter(|o| o[..2] == [staff, voice]);
                let mut bars = BTreeSet::new();
                for o in own {
                    bars.insert(work.grid.locate(o[2])?.0);
                }
                for bar in bars {
                    let spans = work.spans(lane, bar)?;
                    let whole = |s: &(usize, usize, &velin_model::Event)| match &s.2.kind {
                        EventKind::Rest(_) => true,
                        EventKind::Chord { heads } => {
                            let own = block.heads(staff, voice, s.0);
                            own.is_some_and(|o| o.is_empty() || o.len() == heads.len())
                        }
                    };
                    let silent = |group: &ObjectId| {
                        let mut own = spans.iter().filter(|s| s.2.tuplet_ids.contains(group));
                        own.all(whole)
                    };
                    let chosen = |s: &(usize, usize, &velin_model::Event)| {
                        block.heads(staff, voice, s.0).is_some()
                    };
                    let (mut gone, mut quiet) = (Vec::new(), Vec::new());
                    for span in &spans {
                        let id = span.2.id();
                        match span.2.tuplet_ids.first() {
                            // Eine ganz gewählte Teilung geht mit ihren Pausen.
                            Some(group) if silent(group) => {
                                let mut own = spans.iter();
                                let own = own.any(|s| s.2.tuplet_ids.contains(group) && chosen(s));
                                gone.extend(own.then_some(id));
                            }
                            Some(_) if chosen(span) && whole(span) => quiet.push(id),
                            None if chosen(span) && whole(span) => gone.push(id),
                            _ => {}
                        }
                    }
                    let start = work.grid.bounds()[bar];
                    let events = work.edit.events_mut(lane, bar)?;
                    events.retain(|e| !gone.contains(&e.id()));
                    for event in events {
                        if quiet.contains(&event.id()) {
                            event.kind = notes::rest();
                            continue;
                        }
                        let slot = start + TickGrid::ticks(event.offset)?;
                        let own = block.heads(staff, voice, slot);
                        if let (Some(own), EventKind::Chord { heads }) = (own, &mut event.kind) {
                            let mut i = 0..;
                            heads.retain(|_| i.next().is_none_or(|i| !own.contains(&i)));
                        }
                    }
                }
            }
            Ok(())
        })?;
        for id in &block.ids {
            // Mit seiner Note ist ein Zeichen schon gegangen.
            let there = |m: &Mark| m.id().to_string() == *id;
            if self.session.document().scores[0].marks.iter().any(there) {
                place::discard(&mut self.session, id)?;
            }
        }
        Ok(())
    }
    /// Entfernt Noten und Zeichen, die der Filter zulässt.
    pub(super) fn empty(
        &mut self,
        staff: usize,
        staves: usize,
        region: (usize, usize),
        skip: &BTreeSet<String>,
    ) -> Result<()> {
        let lanes = (staff..staff + staves).flat_map(|staff| (0..4).map(move |v| (staff, v)));
        for (staff, voice) in lanes.filter(|l| voice_of(skip, l.1)) {
            let lane = Lane { staff, voice };
            let score = &self.session.document().scores[0];
            let events = onsets(score, lane, region)?;
            let (Some(first), Some(last)) = (events.first(), events.last()) else {
                continue;
            };
            if skip.contains("notes") {
                let keep = |kind| class(kind).is_some() && wanted(skip, kind);
                let gone: BTreeSet<_> = signs(score, lane, 0, region.0, &events, keep)
                    .iter()
                    .map(|s| s.mark.id())
                    .collect();
                let left = score.marks.iter().filter(|m| !gone.contains(&m.id()));
                let left: Vec<_> = left.cloned().collect();
                let command = SetMarksCommand::new(score.id(), left);
                self.session.execute(Box::new(command))?;
            } else {
                let command = remove_range(score, lane, first.0, last.0)?;
                self.session.execute(Box::new(command))?;
            }
        }
        let score = &self.session.document().scores[0];
        let grid = TickGrid::new(score)?;
        let gone = |mark: &Mark| {
            let own = staff_of(score, mark).is_some_and(|s| (staff..staff + staves).contains(&s));
            let inside = span(&grid, mark.anchor)
                .is_some_and(|(from, to)| (region.0..region.1).contains(&from) && to <= region.1);
            own && inside && class(mark.kind).is_some() && wanted(skip, mark.kind)
        };
        let left: Vec<_> = score.marks.iter().filter(|m| !gone(m)).cloned().collect();
        if left.len() != score.marks.len() {
            let command = SetMarksCommand::new(score.id(), left);
            self.session.execute(Box::new(command))?;
        }
        Ok(())
    }
    /// Schreibt einen Bereich an anderer Stelle derselben Zeile noch einmal.
    /// Eigene Dynamik im Ziel gilt weiter.
    pub(super) fn repeat(
        &mut self,
        staff: usize,
        source: (usize, usize),
        target: (usize, usize),
    ) -> Result<()> {
        let score = &self.session.document().scores[0];
        let grid = TickGrid::new(score)?;
        let own = |m: &Mark| {
            staff_of(score, m) == Some(staff)
                && class(m.kind) == Some("dynamic")
                && span(&grid, m.anchor).is_some_and(|s| (target.0..target.1).contains(&s.0))
        };
        let skip = score.marks.iter().any(own).then(|| "dynamic".to_owned());
        let mut block = Block::plain(staff, staff, source);
        block.skip = skip
            .into_iter()
            .chain(["text".into(), "chord".into(), "repeat".into()])
            .collect();
        // Ein leeres Vorbild bleibt auch beim zweiten Mal still.
        let Ok(clip) = capture(score, &block) else {
            return Ok(());
        };
        block.slot = target.0;
        self.place(&clip, &block)
    }
    fn place(&mut self, clip: &Clip, block: &Block) -> Result<()> {
        let score = &self.session.document().scores[0];
        let (staff, target) = (block.staff, block.slot);
        let missing = (staff + clip.staves).saturating_sub(score.staves().count());
        if missing > 0 {
            return Err(match missing {
                1 => "Unter dieser Zeile fehlt eine weitere.".into(),
                n => format!("Unter dieser Zeile fehlen {n} weitere.").into(),
            });
        }
        let end = target + clip.ticks;
        if end > TickGrid::new(score)?.end() {
            return Err("Zu wenig Platz am Ende. Hänge zuerst Takte an.".into());
        }
        let region = (target, end);
        // Ausgelassene Zeichen im Ziel überleben den Tausch ihrer Noten.
        let mut kept = Vec::new();
        if !clip.skip.contains("notes") {
            let mut lanes = Vec::new();
            for own in 0..clip.staves {
                let there = |v: &usize| match &clip.lanes {
                    Some(lanes) => lanes.contains(&(own, *v)),
                    None => voice_of(&clip.skip, *v),
                };
                for voice in (0..4).filter(there) {
                    let lane = Lane {
                        staff: staff + own,
                        voice,
                    };
                    lanes.push(lane);
                    let events = onsets(score, lane, region)?;
                    let keep = |kind| !wanted(&clip.skip, kind);
                    kept.extend(signs(score, lane, own, target, &events, keep));
                }
            }
            notes::vacate(&mut self.session, &lanes, region)?;
            if clip.lanes.is_none() {
                self.empty(staff, clip.staves, region, &clip.skip)?;
            }
            for part in &clip.parts {
                let lane = Lane {
                    staff: staff + part.staff,
                    voice: part.voice,
                };
                let score = &self.session.document().scores[0];
                let order = self.session.revision().get();
                let (command, _) =
                    part.clip
                        .paste(score, lane, target + part.delay, 0, order + 1)?;
                execute_visible(&mut self.session, Box::new(command))?;
            }
        }
        self.sign_all(&clip.signs, staff, region, false)?;
        self.sign_all(&kept, staff, region, true)?;
        self.scatter(clip, staff, target)
    }
    /// Setzt die Zeichen des Ausschnitts, die an einer Zeitstelle hängen.
    fn scatter(&mut self, clip: &Clip, staff: usize, target: usize) -> Result<()> {
        if clip.loose.is_empty() {
            return Ok(());
        }
        let score = &self.session.document().scores[0];
        let grid = TickGrid::new(score)?;
        let order = self.session.revision().get();
        let lines: Vec<_> = score.staves().collect();
        let mut marks = score.marks.clone();
        let mut fresh = BTreeSet::new();
        for (own, from, to, mark) in &clip.loose {
            // Ein Faulenzer braucht ganze Takte und ein Vorbild davor.
            if let (MarkKind::BarRepeat, MarkParameters::Numeric(bars)) =
                (mark.kind, &mark.parameters)
            {
                let bar = grid.bounds().binary_search(&(target + from));
                let bars = usize::try_from(*bars)?;
                if !bar.is_ok_and(|bar| super::repeats::fits(&grid, bar, bars).is_ok()) {
                    continue;
                }
            }
            let line = lines[staff + own];
            let at = target + from;
            if at < grid.end() && !grip::suits(score, staff + own, grid.locate(at)?.0, mark) {
                continue;
            }
            let time = |at: usize| -> Result<TimeAnchor> { Ok(grid.anchor(target + at)?) };
            let anchor = match mark.anchor {
                MarkAnchor::TimeSpan { .. } => MarkAnchor::TimeSpan {
                    start: time(*from)?,
                    end: time(*to)?,
                },
                _ => MarkAnchor::Position { time: time(*from)? },
            };
            let new = copy(mark, anchor, line, order)?;
            // An derselben Stelle steht höchstens ein Zeichen seiner Art.
            let same = |m: &Mark| {
                m.kind == new.kind
                    && m.scope == new.scope
                    && span(&grid, m.anchor).map(|s| s.0) == Some(target + from)
            };
            // Der Griff des alten Akkords geht mit ihm.
            let stale = |m: &Mark| grip::belongs(m, &new) && !fresh.contains(&m.id());
            marks.retain(|m| !stale(m) && (!same(m) || matches!(mark.kind, MarkKind::Text)));
            fresh.insert(new.id());
            marks.push(new);
        }
        let command = SetMarksCommand::new(score.id(), marks);
        self.session.execute(Box::new(command))?;
        Ok(())
    }
    /// Hängt Zeichen an die Noten, die jetzt an ihrer Stelle stehen.
    fn sign_all(
        &mut self,
        list: &[Sign],
        staff: usize,
        region: (usize, usize),
        strict: bool,
    ) -> Result<()> {
        if list.is_empty() {
            return Ok(());
        }
        let score = &self.session.document().scores[0];
        let order = self.session.revision().get();
        let mut marks = score.marks.clone();
        for sign in list {
            let lane = Lane {
                staff: staff + sign.staff,
                voice: sign.voice,
            };
            let events = onsets(score, lane, region)?;
            let find = |slot: usize| {
                let own = events.iter().find(|e| e.0 == region.0 + slot)?.1;
                matches!(own.kind, EventKind::Chord { .. }).then_some(own)
            };
            let anchor = || {
                let own = find(sign.slot)?;
                Some(match (sign.last, sign.head, &own.kind) {
                    (Some(last), ..) => MarkAnchor::EventRange {
                        first: own.id(),
                        last: find(last)?.id(),
                    },
                    (_, Some(head), EventKind::Chord { heads }) => MarkAnchor::Head {
                        head_id: heads.get(head)?.id(),
                    },
                    _ => MarkAnchor::Event { event_id: own.id() },
                })
            };
            let Some(anchor) = anchor() else {
                if strict {
                    let bar = TickGrid::new(score)?.locate(region.0 + sign.slot)?.0;
                    return Err(format!(
                        "In Takt {} stünde ein Zeichen oder eine Silbe ohne Note.",
                        bar + 1
                    )
                    .into());
                }
                continue;
            };
            let same = |m: &Mark| {
                m.kind == sign.mark.kind
                    && m.anchor == anchor
                    && m.parameters == sign.mark.parameters
            };
            if !marks.iter().any(same) {
                let line = score.staff_at(lane.staff).ok_or("Die Zeile fehlt.")?;
                marks.push(copy(&sign.mark, anchor, line, order)?);
            }
        }
        let command = SetMarksCommand::new(score.id(), marks);
        self.session.execute(Box::new(command))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const Q: usize = 2 * TickGrid::EIGHTH;

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    /// Töne einer Zeile mit Stimme, Einsatz in Vierteln und Länge in Achteln.
    fn line(state: &Value, staff: u64) -> Vec<(u64, f64, f64, Vec<i64>)> {
        let own = state["events"].as_array().unwrap().iter();
        let own = own.filter(|e| e["staff"] == staff && e["pitches"] != json!([]));
        own.map(|e| {
            let pitches = e["pitches"].as_array().unwrap().iter();
            (
                e["voice"].as_u64().unwrap(),
                e["slot"].as_f64().unwrap() / Q as f64,
                e["ticks"].as_f64().unwrap() / TickGrid::EIGHTH as f64,
                pitches.map(|p| p.as_i64().unwrap()).collect(),
            )
        })
        .collect()
    }
    fn put(e: &mut Editor, staff: usize, notes: &[(f64, i8, i8)]) {
        for (at, pitch, length) in notes {
            let slot = (at * Q as f64) as usize;
            ok(
                e,
                json!({"op":"insert","staff":staff,"slot":slot,"pitch":pitch,"length":length}),
            );
        }
    }
    #[test]
    fn pasting_overwrites_splits_and_grows() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":2,"meter":"4/4","title":"Einsetzen"}),
        );
        put(&mut e, 0, &[(0., 0, -1), (2., 2, -1), (4., 4, 0)]);
        ok(&mut e, json!({"op":"copy","staff":0,"slot":0,"last":2*Q}));
        // Mitten in die Ganze: Sie endet dort, der zweite Ton geht über das Ende.
        let state = ok(&mut e, json!({"op":"paste","staff":0,"slot":5*Q}));
        let own = line(&state, 0);
        assert_eq!(own[2], (0, 4., 2., vec![4]));
        assert_eq!(own[3], (0, 5., 4., vec![0]));
        assert_eq!(own[4], (0, 7., 2., vec![2]));
        assert_eq!(own[5], (0, 8., 2., vec![2]));
        assert_eq!(state["bars"].as_array().unwrap().len(), 3);
        // Beide Stücke des geteilten Tons sind gebunden.
        let tied = |s: &Value| {
            s["events"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|e| e["tied"] == true)
                .count()
        };
        assert_eq!(tied(&state), 1);
        let state = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(line(&state, 0).len(), 3);
        // Eine Teilung im Weg geht ganz.
        ok(
            &mut e,
            json!({"op":"insert","staff":1,"slot":0,"pitch":-7,"length":-3,"tuplet":[3,2]}),
        );
        let state = ok(
            &mut e,
            json!({"op":"paste","staff":1,"slot":TickGrid::EIGHTH}),
        );
        assert_eq!(line(&state, 1)[0], (0, 0.5, 4., vec![0]));
    }
    #[test]
    fn merging_joins_equal_rhythms_or_takes_a_free_voice() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":4,"meter":"4/4","title":"Vereinen"}),
        );
        put(&mut e, 0, &[(0., 0, -2), (1., 1, -2), (4., 0, -1)]);
        put(&mut e, 1, &[(0., 2, -2), (1., 1, -2)]);
        ok(&mut e, json!({"op":"copy","staff":1,"slot":0,"last":Q}));
        let state = ok(&mut e, json!({"op":"merge","staff":0,"slot":0}));
        // Gleicher Rhythmus wird ein Akkord, ein gleicher Ton bleibt einer.
        assert_eq!(line(&state, 0)[0], (0, 0., 2., vec![0, 2]));
        assert_eq!(line(&state, 0)[1], (0, 1., 2., vec![1]));
        let state = ok(&mut e, json!({"op":"merge","staff":0,"slot":4*Q}));
        assert_eq!(
            state["selection"],
            json!({"staff":0,"voice":1,"slot":4*Q,"last":5*Q})
        );
        let own = line(&state, 0);
        assert!(own.contains(&(0, 4., 4., vec![0])));
        assert!(own.contains(&(1, 4., 2., vec![2])) && own.contains(&(1, 5., 2., vec![1])));
        // Leerer Platz nimmt die Noten in derselben Stimme auf.
        let state = ok(&mut e, json!({"op":"merge","staff":0,"slot":8*Q}));
        assert!(line(&state, 0).contains(&(0, 8., 2., vec![2])));
        // Ein ganzer Bereich vereint jede Zeile für sich.
        ok(
            &mut e,
            json!({"op":"block","action":"copy","staff":0,"to":1,"slot":0,"end":4*Q}),
        );
        let state = ok(&mut e, json!({"op":"merge","staff":0,"slot":12*Q}));
        assert!(line(&state, 0).contains(&(0, 12., 2., vec![0, 2])));
        assert!(line(&state, 1).contains(&(0, 12., 2., vec![2])));
    }
    #[test]
    fn picked_notes_copy_double_and_vanish_alone() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":4,"meter":"4/4","title":"Einzeln"}),
        );
        put(
            &mut e,
            0,
            &[
                (0., 0, -2),
                (0., 2, -2),
                (1., 1, -2),
                (2., 3, -2),
                (4., 5, -2),
                (5., 6, -2),
            ],
        );
        put(&mut e, 1, &[(0., -7, -2), (4., -8, -2)]);
        // Der obere Ton des Akkords und die dritte Note.
        let own = json!({"op":"block","action":"double","staff":0,"to":0,"slot":0,"end":4*Q,
            "only":[[0,0,0,1],[0,0,2*Q]]});
        let state = ok(&mut e, own);
        let upper = line(&state, 0);
        assert!(upper.contains(&(0, 4., 2., vec![2])) && upper.contains(&(0, 6., 2., vec![3])));
        assert!(!upper.iter().any(|n| n.1 == 5.), "{upper:?}");
        // Die andere Zeile bleibt, wie sie war.
        assert_eq!(line(&state, 1).len(), 2);
        ok(&mut e, json!({"op":"undo"}));
        let own = json!({"op":"block","action":"cut","staff":0,"to":1,"slot":0,"end":2*Q,
            "only":[[0,0,0,0],[1,0,0],[0,0,Q]]});
        let state = ok(&mut e, own);
        assert_eq!(state["clip"]["lanes"], json!([[0, 0], [1, 0]]));
        assert_eq!(line(&state, 0)[0], (0, 0., 2., vec![2]));
        assert_eq!(line(&state, 0)[1].1, 2.);
        assert_eq!(line(&state, 1).len(), 1);
        // In einer Teilung bleibt eine Pause, ganz gewählt geht sie ganz.
        for (k, pitch) in [0, 1, 2].iter().enumerate() {
            let slot = 8 * Q + k * Q / 3;
            ok(
                &mut e,
                json!({"op":"insert","staff":0,"slot":slot,"pitch":pitch,"length":-3,"tuplet":(k == 0).then_some([3, 2])}),
            );
        }
        let clear = |only: Value| json!({"op":"block","action":"clear","staff":0,"to":0,"slot":0,"end":1,"only":only});
        let state = ok(&mut e, clear(json!([[0, 0, 8 * Q + Q / 3]])));
        let there = |s: &Value| {
            s["events"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|e| e["triplet"] == true)
                .count()
        };
        assert_eq!(there(&state), 3);
        let state = ok(
            &mut e,
            clear(json!([[0, 0, 8 * Q], [0, 0, 8 * Q + 2 * Q / 3]])),
        );
        assert_eq!(there(&state), 0);
    }
    #[test]
    fn rests_move_and_grace_notes_change_alone() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":2,"meter":"4/4","title":"Pausen","ensemble":["trumpet"]}),
        );
        put(&mut e, 0, &[(1., 0, -2), (2., 1, -2)]);
        // Eine Pause aus einer Lücke wird wirklich, sobald sie höher steht.
        let state = ok(
            &mut e,
            json!({"op":"rest","staff":0,"slot":0,"length":-2,"by":2}),
        );
        assert_eq!(state["events"][0]["look"]["raise"], 2);
        // Seitwärts tauscht sie den Platz mit den Noten dazwischen.
        let state = ok(
            &mut e,
            json!({"op":"rest","staff":0,"slot":0,"length":-2,"target":2*Q}),
        );
        assert_eq!(line(&state, 0)[0], (0, 0., 2., vec![0]));
        assert_eq!(line(&state, 0)[1], (0, 1., 2., vec![1]));
        assert_eq!(state["events"][2]["look"]["raise"], 2);
        let path = std::env::temp_dir().join(format!("{}.musicxml", id().unwrap()));
        ok(&mut e, json!({"op":"musicxml","path":path}));
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(text.contains("<note relative-y=\"20\">"));

        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":0,"text":"vorschlag e f"}),
        );
        let small = |s: &Value| s["events"][0]["grace"].clone();
        let touch = |more: Value| {
            let mut own = json!({"op":"grace","staff":0,"slot":0,"side":0,"note":1});
            own.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            own
        };
        let state = ok(&mut e, touch(json!({"steps":2})));
        assert_eq!(small(&state), json!([[0, -4, [2], [0]], [0, -4, [5], [0]]]));
        let state = ok(&mut e, touch(json!({"down":true})));
        assert_eq!(small(&state)[1], json!([0, -4, [5], [-1]]));
        let state = ok(&mut e, touch(json!({"length":-2})));
        assert_eq!(small(&state)[1][1], -2);
        let state = ok(&mut e, touch(json!({"target":Q})));
        assert_eq!(small(&state).as_array().unwrap().len(), 1);
        assert_eq!(state["events"][1]["grace"][0][1], -2);
        let state = ok(
            &mut e,
            json!({"op":"grace","staff":0,"slot":0,"side":0,"note":0,"remove":true}),
        );
        assert_eq!(small(&state), Value::Null);
    }
    /// Der Ton zum Vorhören ist in jeder Ansicht der, den die Wiedergabe spielt.
    #[test]
    fn shown_notes_know_how_they_sound() {
        for (name, by) in [
            ("trumpet", -2),
            ("alto-saxophone", -9),
            ("guitar-steel", -12),
            ("flute", 0),
        ] {
            let mut e = Editor::new().unwrap();
            ok(
                &mut e,
                json!({"op":"create","count":1,"meter":"4/4","title":"Klang","ensemble":[name]}),
            );
            put(&mut e, 0, &[(0., 3, -2)]);
            for written in [false, true] {
                let state = ok(&mut e, json!({"op":"lens","part":null,"written":written}));
                let own = &state["events"][0];
                let pitch = own["pitches"][0].as_i64().unwrap();
                let step = [0, 2, 4, 5, 7, 9, 11][pitch.rem_euclid(7) as usize];
                let shown =
                    60 + 12 * pitch.div_euclid(7) + step + own["alterations"][0].as_i64().unwrap();
                let heard = own["heard"].as_i64().unwrap_or(0);
                let score = &e.session.document().scores[0];
                let plan = velin_playback::Timeline::piano(score, 0, 1., None).unwrap();
                assert_eq!(
                    shown + heard,
                    i64::from(plan.notes[0].midi),
                    "{name} {written}"
                );
                let octaves = by == -12;
                assert_eq!(
                    heard,
                    if written || octaves { by } else { 0 },
                    "{name} {written}"
                );
            }
        }
    }
    /// Das Solo wirkt sofort auf das laufende Spiel und gilt für spätere Starts.
    #[test]
    fn solo_plays_single_staves() {
        let mut e = Editor::new().unwrap();
        let new = json!({"op":"create","count":2,"meter":"4/4","title":"Solo","ensemble":["flute","piano"]});
        assert!(e.request(new.to_string().as_bytes()).get("error").is_none());
        put(&mut e, 0, &[(0., 0, 0)]);
        put(&mut e, 1, &[(0., -7, 0)]);
        let score = e.session.document().scores[0].clone();
        let line = velin_playback::Timeline::play(&score, 0, 1., Default::default()).unwrap();
        let staves = line.notes.iter().map(|n| (n.midi, n.staff));
        assert_eq!(staves.collect::<Vec<_>>(), [(48, 1), (60, 0)]);
        let level = |player: &mut velin_audio::Player| {
            let mut sound = vec![0.; 2 * 4800];
            player.render(&mut sound);
            sound[4800..].iter().fold(0f32, |a, x| a.max(x.abs()))
        };
        let hear = |e: &mut Editor, solo: Value| {
            let reply = e.request(json!({"op":"hear","solo":solo}).to_string().as_bytes());
            assert!(reply.get("error").is_none(), "{reply}");
        };
        let start = |e: &Editor, export| e.player(0, 1., None, export, Guests::default()).unwrap();
        let mut player = start(&e, false);
        assert!(level(&mut player) > 0.05);
        // Die dritte Zeile hat nichts zu spielen.
        hear(&mut e, json!([2]));
        level(&mut player);
        assert_eq!(level(&mut player), 0.);
        assert_eq!(level(&mut start(&e, false)), 0.);
        // Eine Ausgabe spielt immer alles.
        assert!(level(&mut start(&e, true)) > 0.05);
        let mut player = start(&e, false);
        hear(&mut e, json!([1]));
        level(&mut player);
        assert!(level(&mut player) > 0.05);
        hear(&mut e, json!([]));
        assert!(level(&mut start(&e, false)) > 0.05);
    }
}
