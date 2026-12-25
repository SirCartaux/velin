//! Bereiche über mehrere Zeilen und Stimmen, mit einem Filter für alles, was
//! nicht mitkommen soll, und viele gleiche Änderungen als ein Schritt.
use super::*;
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
    /// `sign`, `chord` oder `text`.
    #[serde(default)]
    skip: BTreeSet<String>,
    /// Zielstimme beim Einsetzen, wenn nur eine kopiert ist.
    #[serde(default)]
    voice: Option<usize>,
}
impl Block {
    /// Füllt diese Änderung die Zwischenablage?
    pub(super) fn keeps(&self) -> bool {
        matches!(self.action.as_str(), "copy" | "cut")
    }
}
struct Part {
    staff: usize,
    voice: usize,
    /// Leerraum vor dem ersten Einsatz.
    delay: usize,
    clip: PianoClip,
}
/// Zeichen an einem Einsatz, unabhängig von dessen Noten.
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
}
impl Clip {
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
        let mut own = (0..4).filter(|v| voice_of(&self.skip, *v));
        let (Some(old), None) = (own.next(), own.next()) else {
            return Ok(());
        };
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
        MarkKind::ChordSymbol => "chord",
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
        | MarkKind::Fretboard
        | MarkKind::OctaveLine => "sign",
        _ => return None,
    })
}
fn voice_of(skip: &BTreeSet<String>, voice: usize) -> bool {
    !skip.contains(&format!("voice{}", voice + 1))
}
fn wanted(skip: &BTreeSet<String>, kind: MarkKind) -> bool {
    class(kind).is_none_or(|name| !skip.contains(name))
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
                | Request::Each { .. }
                | Request::Wedge(_)
                | Request::Dynamic(_)
                | Request::Gradual(_)
                | Request::Ends(_)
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
        let plain = |r: &Request| {
            !matches!(
                r,
                Request::Undo
                    | Request::Redo
                    | Request::Save { .. }
                    | Request::Open { .. }
                    | Request::Create { .. }
                    | Request::Restore { .. }
                    | Request::Each { .. }
            )
        };
        if !all.iter().all(plain) {
            return Err("Das lässt sich nicht zusammenfassen.".into());
        }
        self.at_once("Auswahl ändern", |editor| {
            all.into_iter().try_for_each(|own| match own {
                Request::Transpose(wish) => transpose::direct(&mut editor.session, wish),
                own => editor.edit(own),
            })
        })
    }
    pub(super) fn block(&mut self, block: &Block) -> Result<()> {
        match block.action.as_str() {
            "copy" => {
                let clip = capture(&self.session.document().scores[0], block)?;
                self.clipboard = clip.single();
                self.block = Some(clip);
                Ok(())
            }
            "cut" | "clear" => {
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
                    self.clipboard = clip.single();
                    self.block = Some(clip);
                }
                Ok(())
            }
            "paste" => {
                let mut clip = self.block.take().ok_or("Kopiere zuerst einen Bereich.")?;
                let fits = block.voice.map_or(Ok(()), |v| clip.revoice(v));
                if let Err(error) = fits {
                    self.block = Some(clip);
                    return Err(error);
                }
                let done = self.at_once("Bereich einsetzen", |editor| editor.place(&clip, block));
                self.block = Some(clip);
                done
            }
            "double" => {
                let score = &self.session.document().scores[0];
                let clip = capture(score, block)?;
                let grid = TickGrid::new(score)?;
                let bounds = grid.bounds();
                let bars = bounds.len() - 1;
                let (last, end) = (bounds[bars] - bounds[bars - 1], grid.end());
                let missing = (block.end + clip.ticks).saturating_sub(end);
                self.at_once("Duplizieren", |editor| {
                    if missing > 0 {
                        // Am Ende des Stücks wächst es mit.
                        editor.edit(Request::Extend {
                            after: bars - 1,
                            count: missing.div_ceil(last),
                            before: false,
                        })?;
                    }
                    let target = Block {
                        action: String::new(),
                        staff: block.staff,
                        to: block.to,
                        slot: block.end,
                        end: 0,
                        skip: BTreeSet::new(),
                        voice: None,
                    };
                    editor.place(&clip, &target)
                })
            }
            _ => Err("Diese Änderung gibt es nicht.".into()),
        }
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
        let mut block = Block {
            action: String::new(),
            staff,
            to: staff,
            slot: source.0,
            end: source.1,
            skip: skip
                .into_iter()
                .chain(["text".into(), "chord".into(), "repeat".into()])
                .collect(),
            voice: None,
        };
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
            for own in 0..clip.staves {
                for voice in (0..4).filter(|v| voice_of(&clip.skip, *v)) {
                    let lane = Lane {
                        staff: staff + own,
                        voice,
                    };
                    let events = onsets(score, lane, region)?;
                    let keep = |kind| !wanted(&clip.skip, kind);
                    kept.extend(signs(score, lane, own, target, &events, keep));
                }
            }
            self.empty(staff, clip.staves, region, &clip.skip)?;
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
        if clip.loose.is_empty() {
            return Ok(());
        }
        let score = &self.session.document().scores[0];
        let grid = TickGrid::new(score)?;
        let order = self.session.revision().get();
        let lines: Vec<_> = score.staves().collect();
        let mut marks = score.marks.clone();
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
            marks.retain(|m| !same(m) || matches!(mark.kind, MarkKind::Text));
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
