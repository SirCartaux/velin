//! Zustand für Oberfläche und Seitenzeichnung. Nach jeder Änderung gehen nur
//! neue Takte und Ereignisse über die Schnittstelle, damit eine Eingabe auch
//! in langen, dichten Stücken sofort sichtbar ist.
use super::*;
use std::collections::HashMap;
use std::fmt::Write;
use velin_layout::Bar;

pub(super) enum Reply {
    Value(Value),
    /// Schon fertiger Text aus mehreren Zeilen.
    Text(String),
    /// Ganzer Zustand, nach einer Verschiebung mit der neuen Auswahl.
    View(Value),
}

/// Zuletzt übertragener Stand.
#[derive(Default)]
pub(super) struct Link {
    page: bool,
    seq: u64,
    bars: Vec<(Bar, Vec<String>, String)>,
    texts: Vec<String>,
    events: Vec<String>,
    frame: Value,
    systems: Vec<velin_layout::System>,
    /// Schon übertragene Bilder.
    pictures: Vec<ObjectId>,
    /// Stand des Stücks und was sonst zur gezeigten Ansicht gehört, damit sie
    /// sich zurücklegen lässt.
    revision: Option<u64>,
    marks: Value,
    end: usize,
    drawn: Option<String>,
}
impl Link {
    pub(super) const fn page(&self) -> bool {
        self.page
    }
    pub(super) const fn seq(&self) -> u64 {
        self.seq
    }
    pub(super) fn forget(&mut self) {
        self.revision = None;
    }
    /// Gibt die gezeigte Ansicht frei, sofern sie noch zu diesem Stand gehört.
    pub(super) fn release(
        &mut self,
        revision: u64,
    ) -> Option<(Value, View, Vec<String>, Option<String>)> {
        self.revision.take().filter(|r| *r == revision)?;
        let view = View {
            bars: std::mem::take(&mut self.bars),
            events: std::mem::take(&mut self.events),
            marks: self.marks.take(),
            systems: std::mem::take(&mut self.systems),
            lowest: 0.,
            short: 0.,
            end: self.end,
        };
        let texts = std::mem::take(&mut self.texts);
        Some((self.frame.take(), view, texts, self.drawn.take()))
    }
}
/// Alle geänderten Takte als Liste ohne Klammern.
pub(super) fn plans(layout: &mut [velin_layout::MeasureCache]) -> Result<String> {
    let mut text = String::new();
    for (i, cache) in layout.iter_mut().enumerate() {
        if let Some(plan) = cache.take_fresh() {
            if !text.is_empty() {
                text.push(',');
            }
            write!(text, "[{i},{}]", serde_json::to_string(plan)?)?;
        }
    }
    Ok(text)
}

/// 0 im bequemen, 1 im erweiterten und 2 außerhalb des Umfangs.
fn outside(range: PlayingRange, head: &NoteHead) -> u8 {
    let pitch = head.sounding.semitones();
    let within = |r: SoundingRange| (r.low.semitones()..=r.high.semitones()).contains(&pitch);
    if within(range.simple) {
        0
    } else if within(range.extended) {
        1
    } else {
        2
    }
}

#[derive(Default)]
pub(super) struct View {
    bars: Vec<(Bar, Vec<String>, String)>,
    events: Vec<String>,
    marks: Value,
    systems: Vec<velin_layout::System>,
    /// Tiefste Linie einer Seite und was dem höchsten System auf ihr fehlt.
    lowest: f64,
    short: f64,
    end: usize,
}

#[derive(Deserialize, Default)]
struct Since {
    since: Option<u64>,
    /// Frühere Ansichten, die das Fenster noch besitzt.
    #[serde(default)]
    held: Vec<u64>,
}

impl View {
    /// Die Takte, wie sie übertragen werden.
    pub(super) fn texts(&self) -> Result<Vec<String>> {
        self.bars.iter().map(bar_text).collect()
    }
    /// Alles für ein Fenster, das diese Ansicht noch nicht zeigt: Zustand,
    /// Takte, Ereignisse und Seite, je eine Zeile.
    pub(super) fn parcel(
        &self,
        seq: u64,
        frame: &Value,
        texts: &[String],
        places: &Value,
        drawn: &str,
    ) -> Result<String> {
        let systems = serde_json::to_string(&self.systems)?;
        let (marks, bars) = (&self.marks, texts.join(","));
        let events = self.events.join(",");
        let shared =
            format!("{{\"seq\":{seq},\"frame\":{frame},\"systems\":{systems},\"marks\":{marks}");
        Ok(format!(
            "{shared}}}\n[{bars}]\n[{events}]\n{shared},\"placements\":{places},\"bars\":[0,0,[{bars}]],\"plans\":[{drawn}]}}"
        ))
    }
}
fn bar_text((bar, names, id): &(Bar, Vec<String>, String)) -> Result<String> {
    let mut value = serde_json::to_value(bar)?;
    value["key_name"] = names.first().cloned().into();
    if names.iter().any(|n| *n != names[0]) {
        value["key_names"] = names.clone().into();
    }
    value["id"] = id.clone().into();
    value["key_glyphs"] = serde_json::to_value(bar.signature_glyphs())?;
    if !bar.staves.is_empty() {
        let own = (0..bar.staves.len()).map(|line| bar.of_staff(line).signature_glyphs());
        value["key_lines"] = serde_json::to_value(own.collect::<Vec<_>>())?;
    }
    Ok(value.to_string())
}
/// Kleinster zusammenhängender Austausch als `[Beginn, Anzahl, [neu]]`.
fn cut(old: &[String], new: &[String]) -> String {
    let most = old.len().min(new.len());
    let same = |pair: &(&String, &String)| pair.0 == pair.1;
    let start = old.iter().zip(new).take_while(same).count();
    let tail = old.iter().rev().zip(new.iter().rev()).take(most - start);
    let tail = tail.take_while(same).count();
    let items = new[start..new.len() - tail].join(",");
    format!("[{start},{},[{items}]]", old.len() - start - tail)
}

/// Abstand der Mittellinien in Tausendsteln, je Takt mit Köpfen auf der
/// Nachbarzeile, dazu die eigene und die andere Zeile.
pub(super) type Gaps = std::collections::BTreeMap<(usize, usize, usize), i32>;

/// Schreibt eine ganze Zahl ohne den Umweg über Formate.
fn number(text: &mut String, value: i64) {
    let mut digits = [0; 20];
    let mut at = digits.len();
    let mut left = value.unsigned_abs();
    loop {
        at -= 1;
        digits[at] = b'0' + (left % 10) as u8;
        left /= 10;
        if left == 0 {
            break;
        }
    }
    if value < 0 {
        text.push('-');
    }
    text.extend(digits[at..].iter().map(|&d| char::from(d)));
}
fn list(text: &mut String, values: impl Iterator<Item = i64>) {
    text.push('[');
    for (i, value) in values.enumerate() {
        if i > 0 {
            text.push(',');
        }
        number(text, value);
    }
    text.push(']');
}
impl Editor {
    /// Vollständiger Zustand, für Prüfungen und die Annahme fremder Dateien.
    pub(super) fn snapshot(&mut self) -> Result<Value> {
        let view = self.collect()?;
        let bars = view.bars.iter().map(bar_text).collect::<Result<Vec<_>>>()?;
        let mut state = self.head(&view, true);
        state["frame"] = ensemble::frame(self.session.document(), &self.lens)?;
        state["systems"] = serde_json::to_value(&view.systems)?;
        state["bars"] = serde_json::from_str(&format!("[{}]", bars.join(",")))?;
        state["events"] = serde_json::from_str(&format!("[{}]", view.events.join(",")))?;
        let plans = self.layout.iter().map(|cache| cache.plan());
        state["plans"] = serde_json::to_value(plans.collect::<Vec<_>>())?;
        Ok(state)
    }
    fn head(&self, view: &View, marks: bool) -> Value {
        let metadata = &self.session.document().metadata;
        json!({
            "clip": self.held.summary(),
            "end": view.end,
            "form": form::problem(&self.session.document().scores[0]),
            "repeats": !self.linear,
            // Eine Aufnahme lässt sich noch anders rastern.
            "taken": self.taken == Some(self.session.revision().get()),
            "marks": if marks { view.marks.clone() } else { Value::Null },
            "placements": place::read(self.session.document(), &self.lens),
            "unlinked": place::unlinked(self.session.document(), &self.lens),
            "undo": self.session.can_undo(),
            "redo": self.session.can_redo(),
            "dirty": self.session.is_dirty(),
            "path": self.file.as_ref().map(|f| &f.0),
            "title": metadata.title,
            "author": metadata.author
        })
    }
    /// Gezeigte Takte einer Zeile mit ihrem Beginn, einer davor und dahinter.
    fn engraved(
        &self,
        staff: usize,
        from: usize,
        to: usize,
    ) -> Result<Vec<(usize, &velin_layout::Plan)>> {
        let score = &self.session.document().scores[0];
        let grid = TickGrid::new(score)?;
        let count = score.measures.len();
        let shown = self.lens.staves(score);
        let Some(row) = shown.iter().position(|s| *s == staff) else {
            return Ok(Vec::new());
        };
        let first = grid.locate(from)?.0.saturating_sub(1);
        let last = (grid.locate(to)?.0 + 1).min(count - 1);
        let plan = |bar: usize| {
            let own = self.layout.get(row * count + bar)?.plan()?;
            Some((grid.bounds()[bar], own))
        };
        Ok((first..=last).filter_map(plan).collect())
    }
    /// Gezeigte Halsrichtung je Einsatz, oben ist wahr.
    pub(super) fn stems(&self, lane: Lane, from: usize, to: usize) -> Result<HashMap<usize, bool>> {
        let mut found = HashMap::new();
        for (start, plan) in self.engraved(lane.staff, from, to)? {
            let own = plan.stems().filter(|s| usize::from(s.1) == lane.voice);
            found.extend(own.map(|s| (start + s.0 as usize, s.2)));
        }
        Ok(found)
    }
    /// Ob ein Haltebogen gerade nach oben gewölbt ist.
    pub(super) fn bulge(&self, wish: &signs::Turn) -> Result<Option<bool>> {
        let (Some(lane), Some(key)) = (wish.lane(), wish.key) else {
            return Ok(None);
        };
        let plans = self.engraved(lane.staff, wish.slot, wish.slot)?;
        Ok(plans.into_iter().find_map(|(start, plan)| {
            let mut own = plan.bows.iter();
            let own = own.find(|b| {
                start + b.0 as usize == wish.slot && usize::from(b.1) == lane.voice && b.2 == key
            })?;
            Some(plan.curves[own.3].3 < 0.)
        }))
    }
    pub(super) fn attach_page(&mut self) -> Value {
        self.layout.clear();
        self.link = Link {
            page: true,
            seq: self.link.seq + 1,
            ..Link::default()
        };
        Value::Null
    }

    /// Antwort als Text. Mit Seitenzeichnung folgt nach einem Zeilenumbruch
    /// deren eigener Teil. `since` nennt den Stand, den der Aufrufer besitzt.
    pub(crate) fn respond(&mut self, bytes: &[u8]) -> String {
        let client: Since = serde_json::from_slice(bytes).unwrap_or_default();
        let reply = self.handle(bytes);
        self.warm();
        reply
            .and_then(|reply| match reply {
                Reply::Value(value) => Ok(value.to_string()),
                Reply::Text(text) => Ok(text),
                Reply::View(selection) => self.deliver(&client, &selection),
            })
            .unwrap_or_else(|e| json!({"error":e.to_string()}).to_string())
    }
    fn deliver(&mut self, client: &Since, selection: &Value) -> Result<String> {
        let mut reframed = false;
        let revision = self.session.revision().get();
        let mut ready = self.ready.take();
        // Nur für diese Ansicht geholt, nach einem Fehler gilt sie nicht mehr.
        ready = ready.filter(|r| r.revision == revision && r.lens.shows(&self.lens));
        let mut drawn = None;
        let (frame, view) = if let Some(own) = &mut ready {
            reframed = true;
            self.link.bars.clear();
            self.link.texts.clear();
            self.link.events.clear();
            self.lens = own.lens.clone();
            self.gaps = std::mem::take(&mut own.gaps);
            self.demands = std::mem::take(&mut own.demands);
            self.layout = std::mem::take(&mut own.layout);
            drawn = own.drawn.take();
            for cache in &mut self.layout {
                cache.refresh();
            }
            (own.frame.take(), std::mem::take(&mut own.view))
        } else {
            self.fitted(|e, frame| {
                if *frame != e.link.frame || reframed {
                    reframed = true;
                    e.layout.clear();
                    e.link.bars.clear();
                    e.link.texts.clear();
                    e.link.events.clear();
                }
            })?
        };
        let reframed = reframed || frame != self.link.frame;
        let moved = reframed || view.systems != self.link.systems;
        // Was das Fenster noch hat, braucht es nicht noch einmal.
        let again = ready.as_ref().and_then(|r| r.seq);
        let again = again.filter(|seq| client.held.contains(seq));
        let mut state = self.head(&view, again.is_none());
        if !selection.is_null() {
            state["selection"] = selection.clone();
        }
        let texts = match ready {
            Some(own) => own.texts,
            None => {
                let mut texts = Vec::with_capacity(view.bars.len());
                for (i, bar) in view.bars.iter().enumerate() {
                    texts.push(match self.link.bars.get(i) {
                        Some(old) if old == bar => self.link.texts[i].clone(),
                        _ => bar_text(bar)?,
                    });
                }
                texts
            }
        };
        let bars = if again.is_none() {
            cut(&self.link.texts, &texts)
        } else {
            String::new()
        };
        let known = client.since == Some(self.link.seq) && !reframed;
        self.link.seq += 1;
        state["seq"] = self.link.seq.into();
        // Solange er bleibt, gelten auch früher gezeigte Ansichten.
        state["stand"] = revision.into();
        if let Some(seq) = again {
            state["again"] = seq.into();
        } else if !known {
            state["frame"] = frame.clone();
        }
        if again.is_none() && (!known || moved) {
            state["systems"] = serde_json::to_value(&view.systems)?;
        }
        let mut text = state.to_string();
        text.pop();
        if again.is_some() {
            text.push('}');
        } else if known {
            let events = cut(&self.link.events, &view.events);
            write!(text, r#","bars_cut":{bars},"events_cut":{events}}}"#)?;
        } else {
            let (bars, events) = (texts.join(","), view.events.join(","));
            write!(text, r#","bars":[{bars}],"events":[{events}]}}"#)?;
        }
        if let (true, Some(old)) = (self.link.page, again) {
            write!(
                text,
                "\n{{\"seq\":{},\"stand\":{revision},\"again\":{old}}}",
                self.link.seq
            )?;
            for cache in &mut self.layout {
                cache.take_fresh();
            }
            self.link.drawn = drawn;
        } else if self.link.page {
            let marks = &view.marks;
            write!(text, "\n{{\"seq\":{},\"stand\":{revision},", self.link.seq)?;
            if reframed {
                write!(text, "\"frame\":{frame},")?;
            }
            if moved {
                let systems = serde_json::to_string(&view.systems)?;
                write!(text, "\"systems\":{systems},")?;
            }
            let places = place::read(self.session.document(), &self.lens);
            write!(text, "\"placements\":{places},")?;
            // Der Inhalt eines Bilds geht nur einmal über die Schnittstelle.
            let all = self.session.document().resources.iter();
            let fresh: Vec<_> = all
                .filter(|r| !self.link.pictures.contains(&r.id()))
                .filter_map(|r| Some((r.id(), pictures::show(r)?)))
                .collect();
            if !fresh.is_empty() {
                let list: Vec<_> = fresh.iter().map(|f| &f.1).collect();
                write!(text, "\"pictures\":{},", serde_json::to_string(&list)?)?;
                self.link.pictures.extend(fresh.iter().map(|f| f.0));
            }
            write!(text, "\"bars\":{bars},\"marks\":{marks},\"plans\":[")?;
            let list = match drawn {
                Some(list) => {
                    for cache in &mut self.layout {
                        cache.take_fresh();
                    }
                    list
                }
                None => plans(&mut self.layout)?,
            };
            text.push_str(&list);
            text.push_str("]}");
            // Ganz übertragen gilt der Text weiter, bis sich ein Takt ändert.
            if reframed {
                self.link.drawn = Some(list);
            } else if !list.is_empty() {
                self.link.drawn = None;
            }
        }
        self.link.revision = Some(self.session.revision().get());
        self.link.marks = view.marks;
        self.link.end = view.end;
        self.link.bars = view.bars;
        self.link.texts = texts;
        self.link.events = view.events;
        self.link.frame = frame;
        self.link.systems = view.systems;
        Ok(text)
    }
    #[cfg(test)]
    pub(crate) fn request(&mut self, bytes: &[u8]) -> Value {
        let reply = self.handle(bytes);
        self.warm();
        reply
            .and_then(|reply| match reply {
                Reply::Value(value) => Ok(value),
                Reply::Text(text) => Ok(text.into()),
                Reply::View(selection) => {
                    let mut state = self.snapshot()?;
                    if !selection.is_null() {
                        state["selection"] = selection;
                    }
                    Ok(state)
                }
            })
            .unwrap_or_else(|e| json!({"error":e.to_string()}))
    }

    /// Liest neue Streicher schon vor der Wiedergabe.
    fn warm(&mut self) {
        if self.recorded
            && let Some(score) = self.session.document().scores.first()
            && sounds::warm(score, &mut self.strings)
        {
            repeats::warm(self.session.snapshot().shared_document());
        }
    }
    /// Je Takt, ob er eine Zeile beginnt, und sein Wunsch.
    pub(super) fn rows(&mut self) -> Result<Vec<(bool, velin_layout::Wrap)>> {
        let endless = std::mem::replace(&mut self.lens.endless, false);
        let (flow, fit) = (self.lens.flow.take(), self.lens.fit);
        let view = self.collect();
        self.lens.endless = endless;
        (self.lens.flow, self.lens.fit) = (flow, fit);
        self.layout.clear();
        self.link.frame = Value::Null;
        Ok(view?.bars.iter().map(|b| (b.0.first, b.0.wrap)).collect())
    }
    /// Setzt eine andere Ansicht und liefert Seitenzahl und Seitenwerte. Die
    /// gezeigte bleibt danach, wie sie war.
    pub(super) fn measure(&mut self, lens: lens::Lens) -> Result<(usize, Value)> {
        let shown = std::mem::replace(&mut self.lens, lens);
        let gaps = std::mem::take(&mut self.gaps);
        let unfold = std::mem::take(&mut self.unfold);
        self.layout.clear();
        let found = self.fitted(|_, _| {});
        (self.lens, self.gaps, self.unfold) = (shown, gaps, unfold);
        self.layout.clear();
        self.link.frame = Value::Null;
        let (frame, view) = found?;
        let last = view.systems.last().map_or(0, |s| s.0);
        Ok((last + 1, frame["page"].clone()))
    }
    /// Ändert sich das Zeilenbild, beginnt die Übertragung von vorn.
    fn collect(&mut self) -> Result<View> {
        Ok(self.fitted(|_, _| {})?.1)
    }
    /// Setzt das Stück so groß wie gewünscht, aber höchstens so, dass jedes
    /// System mit allen Zeichen auf seine Seite passt. `prepare` läuft vor
    /// jedem Versuch.
    pub(super) fn fitted(
        &mut self,
        mut prepare: impl FnMut(&mut Self, &Value),
    ) -> Result<(Value, View)> {
        let mut most = i64::MAX;
        for _ in 0..6 {
            let frame = ensemble::frame(self.session.document(), &self.lens)?;
            prepare(self, &frame);
            let view = self.collect_in(&frame)?;
            let page = &frame["page"];
            let now = page["size"].as_f64().unwrap_or(100.);
            let wished = page["wish"].as_f64().unwrap_or(now);
            if self.lens.flow.is_some() {
                self.lens.fit = None;
                return Ok((frame, view));
            }
            // Was einmal nicht passte, wird nicht wieder versucht.
            if view.short > 0. {
                most = most.min(now.ceil() as i64 - 1);
            } else if now >= wished {
                return Ok((frame, view));
            }
            let own = place::fitting(page, view.lowest, view.short).min(most);
            #[allow(clippy::cast_precision_loss)]
            let size = own as f64;
            if size == now {
                return Ok((frame, view));
            }
            self.lens.fit = (size < wished).then_some(own);
        }
        let frame = ensemble::frame(self.session.document(), &self.lens)?;
        prepare(self, &frame);
        let view = self.collect_in(&frame)?;
        Ok((frame, view))
    }
    fn collect_in(&mut self, frame: &Value) -> Result<View> {
        // Köpfe auf der Nachbarzeile hängen vom Abstand der Zeilen ab, und
        // der steht erst nach dem Verteilen fest.
        // Das Ergebnis steht nach wenigen Durchgängen, sonst gilt das letzte.
        for _ in 0..5 {
            let (view, gaps) = self.collect_with(frame)?;
            if gaps == self.gaps {
                return Ok(view);
            }
            self.gaps = gaps;
        }
        Ok(self.collect_with(frame)?.0)
    }
    fn collect_with(&mut self, frame: &Value) -> Result<(View, Gaps)> {
        let doc = &*self.lens.filter(self.session.document())?;
        let msg = "Diese Vorschau öffnet nur einfache Vélin-Stücke mit 1 bis 256 Takten und Werten bis zur Vierundsechzigstel.";
        let score = doc.scores.first().ok_or(msg)?;
        let grid = TickGrid::new(score)?;
        if doc.scores.len() != 1
            || score.instruments.is_empty()
            || !(1..=MAX_BARS).contains(&score.measures.len())
            || !score.time_tracks.is_empty()
            || score.measures.iter().enumerate().any(|(i, m)| {
                (m.is_pickup() && i > 0)
                    || m.is_unmeasured()
                    || m.is_hidden_duration()
                    || m.left_barline() != Barline::Single
                    || bars::line_name(m.right_barline()).is_none()
                    || (m.is_pickup() && m.effective_duration() >= m.nominal().duration())
            })
        {
            return Err(msg.into());
        }
        let mut bars = score
            .measures
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let mut bar = meter::bar(m.nominal(), grid.bounds()[i])?;
                if m.is_pickup() {
                    let ticks = TickGrid::ticks(m.effective_duration())?;
                    bar = bar.into_pickup(u32::try_from(ticks)?);
                } else if m.effective_duration() != m.nominal().duration() {
                    let beats = TickGrid::beats_of(score, i)?.into_iter();
                    let beats = beats.map(u32::try_from);
                    bar = bar.lasting(beats.collect::<std::result::Result<_, _>>()?);
                }
                bar.line = bars::line_name(m.right_barline()).unwrap_or("");
                Ok(bar)
            })
            .collect::<Result<Vec<_>>>()?;
        let shown = self.lens.staves(score);
        let key_names = key::apply_to_bars(score, &shown, self.lens.written, &mut bars)?;
        let count = shown.len();
        if self.layout.len() != count * bars.len() {
            self.layout.clear();
            self.layout
                .resize_with(count * bars.len(), Default::default);
        }
        clefs::read(score, &shown, &mut bars)?;
        rules::read(score, &shown, &mut bars);
        let sources = shown
            .iter()
            .map(|&line| score.staff_at(ensemble::source(score, line)));
        let sources = sources.collect::<Option<Vec<_>>>().ok_or(msg)?;
        if sources
            .iter()
            .any(|s| s.measures.iter().any(|m| m.local.is_some()))
        {
            for (i, bar) in bars.iter_mut().enumerate() {
                for staff in &sources {
                    let own = meter::local(&grid, staff, i)?;
                    bar.meters.push(own.unwrap_or_else(|| bar.meter()));
                }
            }
        }
        let mut events = Vec::new();
        let mut lines = Vec::with_capacity(count);
        let ties = notes::Ties::new(score);
        let entering = velin_playback::entering(score);
        let later = form::later(score, &grid);
        let mut signs = signs::Signs::read(score)?;
        let mut links = links::Links::read(score)?;
        let mut near = near::Near::read(score);
        let mut guitar = guitar::Guitar::read(score);
        let form = place::format(doc, &self.lens);
        fonts::choose(form.plain);
        chords::choose(place::chords(doc));
        let texts = lyrics::Texts::read(score);
        let octaves = spans::Octaves::read(score, &grid)?;
        let spaces = spaces::Spaces::read(doc, &self.lens);
        for (bar, m) in bars.iter_mut().zip(&score.measures) {
            bar.stretch = spaces.stretch(m.id());
        }
        let mut usuals = Vec::new();
        for (line, staff) in score.staves().enumerate() {
            let first = staff.clef_track.first().ok_or(msg)?;
            let sound = fret::pure(score, line, 0);
            usuals.push(clefs::look(first.clef, sound).ok_or(msg)?.middle);
        }
        let heights = frame["staves"].as_array().ok_or(msg)?.iter();
        let heights: Vec<_> = heights.filter_map(|s| s["y"].as_f64()).collect();
        let mut gaps = Gaps::new();
        for (line, staff) in score.staves().enumerate() {
            let Some(row) = shown.iter().position(|&s| s == line) else {
                continue;
            };
            let usual = usuals[line];
            let player = score.instrument_at(line).filter(|i| i.kit.is_none());
            if staff.measures.len() != bars.len()
                || staff.staff_type.family() == StaffFamily::Mensural
            {
                return Err(msg.into());
            }
            // Eine gekoppelte Zeile zeigt die Noten ihrer Quelle.
            let content = score.staff_at(ensemble::source(score, line)).ok_or(msg)?;
            let coupled = staff.source.is_some();
            let mut bars_of_line = Vec::with_capacity(bars.len());
            for (bar, measure) in content.measures.iter().enumerate() {
                let mut entries = Vec::new();
                let range = player.and_then(|i| match score.change_at(i, bar) {
                    Some(change) => change.playing_range,
                    None => i.playing_range,
                });
                let middle = bars[bar].middle(row, usual);
                let usual_concert = ensemble::concert(score, line, bar);
                for e in measure.voices.voices.iter().flatten() {
                    let tick = TickGrid::ticks(e.offset)?;
                    let ticks = grid.duration(e)?;
                    if e.tuplet_ids.len() > 2
                        || matches!(&e.kind,EventKind::Rest(r) if r.kind!=RestKind::Normal)
                    {
                        return Err(msg.into());
                    }
                    let over = line.checked_add_signed(e.look.staff.into());
                    let over = over.filter(|&o| {
                        let part = |s| score.instrument_at(s).map(Instrument::id);
                        o != line && part(o) == part(line) && !coupled
                    });
                    let over = over.and_then(|o| Some((o, shown.iter().position(|&s| s == o)?)));
                    let cross = over.map(|(o, target)| {
                        let usual = (heights[target] - heights[row]) / velin_layout::SPACE;
                        let usual = (usual * 1000.).round() as i32;
                        let key = (bar, row, target);
                        let down = self.gaps.get(&key).copied().unwrap_or(usual);
                        gaps.insert(key, down);
                        let middle = bars[bar].middle(target, usuals[o]);
                        velin_layout::Cross { down, middle }
                    });
                    let middle = cross.map_or(middle, |c| c.middle);
                    let mut heights = Vec::new();
                    let mut alterations = Vec::new();
                    let (mut tied, mut held) = (Vec::new(), Vec::new());
                    let mut joined = Vec::new();
                    let (mut bows, mut bound) = (Vec::new(), Vec::new());
                    let mut beyond = 0;
                    let kit = score.instrument_at(line).and_then(|i| i.kit.as_ref());
                    let (mut faces, mut stem, mut strokes) = (Vec::new(), None, Vec::new());
                    let by = octaves.at(line, bars[bar].start + tick);
                    let concert = usual_concert.lifted(by);
                    let raised = Concert::new(Transposition::IDENTITY).lifted(by);
                    let step = match self.lens.written {
                        true => key::written(score, line, bar)?.1,
                        false => 0,
                    };
                    let show = |written: WrittenPitch| -> Result<WrittenPitch> {
                        Ok(if self.lens.written {
                            raised.show(lens::written(written, step)?)?
                        } else {
                            concert.show(written)?
                        })
                    };
                    let small = grace::read(e, middle, show)?;
                    let mut top_sound = None;
                    if let EventKind::Chord { heads } = &e.kind {
                        for h in heads {
                            beyond = beyond.max(range.map_or(0, |r| outside(r, h)));
                            let pitch = show(h.written)?;
                            let height = written_height(pitch);
                            let alter = pitch.alteration();
                            if alter.denominator() != 1
                                || !(-2..=2).contains(&alter.numerator())
                                || (h.string_fret.is_none()
                                    && heights
                                        .iter()
                                        .zip(&alterations)
                                        .any(|(&h, &a)| h == height && a != alter.numerator()))
                                || !(-35..=35).contains(&height)
                            {
                                return Err(msg.into());
                            }
                            top_sound.get_or_insert_with(|| {
                                let semitone = [0, 2, 4, 5, 7, 9, 11];
                                let own = 12 * height.div_euclid(7) + alter.numerator() as i32;
                                i64::from(60 + own + semitone[height.rem_euclid(7) as usize])
                            });
                            let step = middle - height as i8;
                            if ties.leaves(h.id()) {
                                tied.push(step);
                            }
                            for leaving in [true, false] {
                                let Some((id, above)) = ties.at(h.id(), leaving) else {
                                    continue;
                                };
                                bows.push(velin_layout::Bow {
                                    step,
                                    key: step,
                                    leaving,
                                    above,
                                });
                                if leaving {
                                    bound.push((format!("tie{step}"), id.to_string()));
                                }
                            }
                            if ties.reaches(h.id()) {
                                held.push(step);
                            }
                            if entering.contains(&h.id()) && later.contains(&bar) {
                                held.push(step);
                                joined.push(step);
                            }
                            if form.heads > 0 && kit.is_none() {
                                let fifths = match self.lens.written {
                                    true => key::written(score, line, bar)?.0.fifths,
                                    false => key::fifths(score, line, bar)?,
                                };
                                let up = (middle - height as i8) > 0;
                                let own = heads::face(form.heads, pitch, fifths, up);
                                faces.extend(own.map(|f| (step, f)));
                            }
                            if let Some(stroke) = kit.and_then(|k| k.matching(h)) {
                                faces.push((step, kit::face(stroke)));
                                stem = match stroke.stem {
                                    StrokeStem::Auto => stem,
                                    side => stem.or(Some(side == StrokeStem::Up)),
                                };
                                strokes.push(stroke.name.as_str());
                            }
                            heights.push(height);
                            alterations.push(alter.numerator());
                        }
                    }
                    let look_of = |id: &ObjectId| -> Result<_> {
                        let own = score.tuplets.iter();
                        let mut own = own
                            .filter(|t| t.staff_id == content.id() && t.voice == e.voice)
                            .filter(|t| t.start.measure_id() == Some(measure.measure_id));
                        let place = own.clone().position(|t| t.id() == *id).ok_or(msg)?;
                        let group = own.nth(place).ok_or(msg)?;
                        let ratio = (group.ratio.actual(), group.ratio.normal());
                        Ok(velin_layout::Inner {
                            tuplet: u8::try_from(place + 1)?,
                            share: match group.number_format {
                                TupletNumberFormat::Ratio => ratio,
                                TupletNumberFormat::None => (0, 0),
                                _ => (ratio.0, 0),
                            },
                            open: group.bracket == TupletBracket::Hide,
                            side: group.above,
                        })
                    };
                    let group = e.tuplet_ids.first().map(look_of).transpose()?;
                    let inner = e.tuplet_ids.get(1).map(look_of).transpose()?;
                    // Bedient wird die innerste Gruppe.
                    let ratio = e
                        .tuplet_ids
                        .last()
                        .and_then(|id| notes::shape_of(score, *id));
                    let tops = heights.iter().zip(&alterations);
                    let top = tops.max_by_key(|t| *t.0);
                    let top = top.map(|t| (i64::from(*t.0), *t.1));
                    // Halbtöne, um die es anders klingt als auf dem Blatt.
                    let heard = match &e.kind {
                        EventKind::Chord { heads } if kit.is_none() => heads.first().zip(top_sound),
                        _ => None,
                    };
                    let heard = heard.map_or(0, |(h, shown)| {
                        let sounds = h.sounding.semitones();
                        sounds.numerator().div_euclid(sounds.denominator()) - shown
                    });
                    let mut own = signs.of(e.id());
                    own.names
                        .extend(small.names.iter().map(|n| (*n).to_owned()));
                    let voice = e.voice.get() - 1;
                    own.names.extend(links.names(e));
                    let slot = grid.bounds()[bar] + tick;
                    if !coupled {
                        signs.visit(e.id(), row, slot, voice);
                    }
                    let lower = cross.map_or(0, |c| (f64::from(c.down) / 500.).round() as i8);
                    let steps = heights.iter().map(|&h| middle - h as i8 + lower);
                    let steps: Vec<i8> = steps.collect();
                    if !coupled {
                        links.visit(e, &steps, row, velin_layout::End { slot, voice });
                        near.visit(e, &steps, row, velin_layout::End { slot, voice });
                    }
                    own.names.extend(near.names(e.id()));
                    own.names.extend(guitar.names(e));
                    let fingers = match &e.kind {
                        EventKind::Chord { heads } => signs.fingers(heads),
                        EventKind::Rest(_) => Default::default(),
                    };
                    // Kennungen der Zeichen, die der Notensatz selbst zeichnet.
                    let tokens: Vec<_> = own.ids.iter().chain(&fingers.1).collect();
                    let tokens = (!tokens.is_empty()).then(|| json!(tokens));
                    let fingers = fingers.0;
                    let mut text = String::with_capacity(160);
                    // Tausende dieser Texte entstehen je Eingabe, `write!`
                    // kostete dafür ein Siebtel der ganzen Zeit.
                    text.push('{');
                    for (key, value) in [
                        ("\"staff\":", row as i64),
                        (",\"voice\":", e.voice.index() as i64),
                        (",\"slot\":", (grid.bounds()[bar] + tick) as i64),
                        (",\"length\":", e.base_value.exponent().into()),
                        (",\"ticks\":", ticks as i64),
                        (",\"dotted\":", e.dots.count().into()),
                    ] {
                        text.push_str(key);
                        number(&mut text, value);
                    }
                    text.push_str(",\"pitches\":");
                    list(&mut text, heights.iter().map(|&h| i64::from(h)));
                    text.push_str(",\"alterations\":");
                    list(&mut text, alterations.iter().copied());
                    for (key, on) in [
                        (",\"tied\":", !tied.is_empty()),
                        (",\"held\":", !held.is_empty()),
                        (",\"triplet\":", group.is_some()),
                    ] {
                        text.push_str(key);
                        text.push_str(if on { "true" } else { "false" });
                    }
                    text.push_str(",\"beyond\":");
                    number(&mut text, beyond.into());
                    if heard != 0 {
                        text.push_str(",\"heard\":");
                        number(&mut text, heard);
                    }
                    text.push('}');
                    if !small.list.is_empty() {
                        text.pop();
                        write!(text, r#","grace":{}}}"#, json!(small.list))?;
                    }
                    if let Some(own) = look::describe(e) {
                        text.pop();
                        write!(text, r#","look":{own}}}"#)?;
                    }
                    if let room @ 1.. = spaces.before(e.id()) {
                        text.pop();
                        write!(text, r#","room":{room}}}"#)?;
                    }
                    if let Some(ratio) = ratio {
                        text.pop();
                        write!(text, r#","ratio":[{},{}]}}"#, ratio.0, ratio.1)?;
                    }
                    let tab = rules::here(staff, bar).tab;
                    let strung = match (tab, &e.kind) {
                        (Some(rhythm), EventKind::Chord { heads }) => {
                            let own = fret::places(score, line, bar, heads);
                            text.pop();
                            write!(text, r#","strings":{}}}"#, serde_json::to_string(&own)?)?;
                            Some((rhythm, own))
                        }
                        (Some(rhythm), EventKind::Rest(_)) => Some((rhythm, Vec::new())),
                        (None, _) => None,
                    };
                    let mut harmonics = Vec::new();
                    if let EventKind::Chord { heads } = &e.kind {
                        let rule = rules::here(staff, bar);
                        let place = |i: usize, step: i8| {
                            let own = strung.as_ref().and_then(|s| s.1.get(i).copied().flatten());
                            let step = own.map_or(step, |p| rule.first() + 2 * (p.0 as i8 - 1));
                            rule.y(step) * velin_layout::SPACE
                        };
                        let own = steps.iter().enumerate();
                        let own: Vec<_> = own.map(|(i, &s)| place(i, s)).collect();
                        let end = velin_layout::End { slot, voice };
                        guitar.visit(e, &own, row, end, tab.is_some());
                        for (h, &step) in heads.iter().zip(&steps) {
                            let own = guitar.harmonic(h.id());
                            harmonics.push(own.is_some());
                            if own == Some(true) && tab.is_none() {
                                faces.push((step, velin_layout::Face::Diamond));
                            }
                        }
                    }
                    for (key, list) in [
                        ("signs", (!own.names.is_empty()).then(|| json!(own.names))),
                        ("fingers", (!fingers.is_empty()).then(|| json!(fingers))),
                        ("tokens", tokens),
                        ("bows", (!bound.is_empty()).then(|| json!(bound))),
                        ("strokes", (!strokes.is_empty()).then(|| json!(strokes))),
                    ] {
                        if let Some(list) = list {
                            text.pop();
                            write!(text, r#","{key}":{list}}}"#)?;
                        }
                    }
                    events.push(text);
                    let mut entry = velin_layout::Entry {
                        start: u32::try_from(tick)?,
                        ticks: u32::try_from(ticks)?,
                        base: e.base_value.exponent(),
                        dotted: e.dots.count(),
                        heads: heights
                            .iter()
                            .zip(&alterations)
                            .map(|(&h, &sign)| (middle - h as i8, sign as i8))
                            .collect(),
                        ties: tied,
                        bows,
                        held,
                        entering: joined,
                        tuplet: group.map_or(0, |g| g.tuplet),
                        share: group.map_or((0, 0), |g| g.share),
                        open: group.is_some_and(|g| g.open),
                        side: group.and_then(|g| g.side),
                        inner,
                        faces,
                        stem,
                        voice,
                        signs: own.drawn(top),
                        strokes: own.strokes,
                        fingers,
                        text: texts.width(e.id()),
                        room: spaces.before(e.id()),
                        before: small.before,
                        after: small.after,
                        cross,
                        ..Default::default()
                    };
                    match strung {
                        Some((rhythm, places)) => {
                            entry.rule = rules::here(staff, bar);
                            let dead = look::crossed(e);
                            fret::dress(&mut entry, &places, rhythm, &harmonics, &dead, coupled);
                            look::strike(e, &mut entry);
                        }
                        None => {
                            look::dress(e, &mut entry);
                            links.dress(e.id(), &mut entry);
                            near.dress(e.id(), &mut entry);
                        }
                    }
                    entries.push(entry);
                }
                entries.sort_by_key(|e| (e.voice, e.start));
                bars_of_line.push(entries);
            }
            lines.push((usual, bars_of_line));
        }
        // Auch ein Bogen in eine andere Zeile braucht deren Abstand.
        for (slot, row, target) in signs.crossings() {
            let usual = (heights[target] - heights[row]) / velin_layout::SPACE;
            let usual = (usual * 1000.).round() as i32;
            let key = (grid.locate(slot)?.0, row, target);
            let down = self.gaps.get(&key).copied().unwrap_or(usual);
            gaps.insert(key, down);
        }
        let views: Vec<velin_layout::Line> = lines.iter().map(|l| (l.0, &l.1[..])).collect();
        let labels = expression::read(score, self.lens.written)?;
        let mut labels = expression::within(labels, &shown);
        labels.extend(expression::within(repeats::labels(score, &grid)?, &shown));
        repeats::blank(&labels, &mut bars);
        labels.extend(form::labels(score, &grid));
        labels.extend(expression::within(switch::labels(score, &grid)?, &shown));
        form::barlines(score, &grid, &mut bars);
        form::goals(score, &grid, &mut bars);
        let ways = form::Ways::read(score, &grid);
        for (mark, width) in labels.iter().filter_map(|m| Some((m, labels::needed(m)?))) {
            let place = |key: &str| mark[key].as_u64().unwrap_or(0) as usize;
            let bar = grid.locate(place("slot"))?.0;
            let tick = place("slot") - grid.bounds()[bar];
            let width = width.ceil() as u16;
            let label = (place("staff"), u32::try_from(tick)?, width);
            bars[bar].labels.push(label);
        }
        place::wrap(doc, &self.lens, &mut bars);
        let format = place::format(doc, &self.lens);
        let frames = frames::Frames::read(doc, format.page, format.shift, &labels);
        frames.wrap(&mut bars);
        let part = self.lens.part(score).filter(|_| !self.lens.single);
        if let Some(part) = part {
            let part = score.instruments[part].id();
            rests::gather(score, &grid, part, &lines, &labels, self.unfold, &mut bars)?;
        }
        let mut inset = ensemble::inset(score, &self.lens).map(|i| i + format.shift);
        inset[0] += format.indent;
        place::count(score, &mut bars);
        velin_layout::layout_again(&mut bars, &views, inset, format.page, &mut self.demands);
        if format.between {
            let frame = ensemble::frame(doc, &self.lens)?;
            mensural::carry(&frame, &bars, &mut lines);
        }
        place::numbers(score, format.every, &mut bars);
        for (line, (middle, all)) in lines.iter().enumerate() {
            for (bar, entries) in all.iter().enumerate() {
                // Ein Balken reicht nur innerhalb des Systems über den Strich.
                let beside = |own: Option<usize>| {
                    let own = own.filter(|&i| bars[i].block == 1 && bars[bar].block == 1)?;
                    let entries = all.get(own)?;
                    Some((
                        entries,
                        bars[own].of_staff(line),
                        bars[own].middle(line, *middle),
                    ))
                };
                let prior = velin_layout::reaches_back(entries) && !bars[bar].first;
                let prior = beside(bar.checked_sub(1).filter(|_| prior));
                let next = all
                    .get(bar + 1)
                    .is_some_and(|n| velin_layout::reaches_back(n));
                let next = beside(Some(bar + 1).filter(|&i| next && !bars[i].first));
                let sides = [prior, next];
                let sides = [0, 1].map(|i| {
                    sides[i]
                        .as_ref()
                        .map(|(entries, bar, middle)| velin_layout::Side {
                            entries,
                            bar,
                            middle: *middle,
                        })
                });
                self.layout[bars.len() * line + bar].update_joined(
                    entries,
                    &bars[bar].of_staff(line),
                    bars[bar].middle(line, *middle),
                    sides,
                )?;
            }
        }
        let plans = self.layout.chunks(bars.len());
        let plans = plans.map(|line| line.iter().filter_map(|c| c.plan()).collect());
        let mut sheet = velin_layout::Sheet::new(&bars, plans.collect());
        let mut silent = ensemble::silent(doc, &self.lens, &bars, &lines, &labels);
        for &(bar, _, target) in gaps.keys() {
            // Eine Zeile mit Köpfen der Nachbarin bleibt stehen.
            if let Some(own) = silent.get_mut(bars[bar].row) {
                own[target] = false;
            }
        }
        let compact = !silent.is_empty();
        // Tempo und Systemtexte stehen auf Wunsch auch über weiteren Gruppen.
        // Es bleibt dasselbe Zeichen, nur noch einmal gezeichnet.
        let owners = place::above(doc);
        let mut heads = Vec::new();
        for (row, &staff) in shown.iter().enumerate().skip(1) {
            let part = |s: usize| score.instrument_at(s).map(Instrument::id);
            let own = part(staff);
            if own != part(shown[row - 1]) && own.is_some_and(|p| owners.contains(&p)) {
                heads.push(row);
            }
        }
        let system = |m: &&Value| {
            let kind = m["kind"].as_str().unwrap_or("");
            m["all"] == true && ["tempo", "gradual", "score", "mark", "line"].contains(&kind)
        };
        let mut echoes = Vec::new();
        for mark in labels.iter().filter(system) {
            let slot = mark["slot"].as_u64().unwrap_or(0) as usize;
            let row = bars[grid.locate(slot)?.0].row;
            for &staff in &heads {
                if silent.get(row).is_none_or(|own| !own[staff]) {
                    let mut echo = mark.clone();
                    echo["staff"] = staff.into();
                    echo["echo"] = true.into();
                    echoes.push(echo);
                }
            }
        }
        labels.extend(echoes);
        sheet.hide(silent);
        sheet.reserve_counts();
        let lower = |slot: usize, row: usize, target: usize| {
            let bar = grid.locate(slot).map_or(0, |l| l.0);
            let down = gaps.get(&(bar, row, target)).copied().unwrap_or(0);
            f64::from(down) / 1000. * velin_layout::SPACE
        };
        let mut marks = signs.slurs(&mut sheet, &ways, lower);
        marks.extend(links.draw(&sheet));
        marks.extend(guitar.draw(&mut sheet));
        marks.extend(near.draw(&mut sheet));
        marks.extend(lyrics::arrange(score, &texts, &ways, &mut sheet, &shown)?);
        marks.extend(labels);
        let below: Vec<_> = score
            .instruments
            .iter()
            .flat_map(|part| {
                let count = part.staves.len();
                (0..count).map(move |i| count > 1 && i + 1 == count)
            })
            .enumerate()
            .filter(|(line, _)| shown.contains(line))
            .map(|(_, below)| below)
            .collect();
        labels::arrange(&mut marks, &mut sheet, &below);
        repeats::draw(&mut marks, &bars);
        let usual = frame["staves"].as_array().ok_or(msg)?.iter();
        let usual: Vec<_> = usual.filter_map(|s| s["y"].as_f64()).collect();
        // Mit ausgeblendeten Zeilen entscheidet allein der Platz.
        let most = match compact {
            _ if self.lens.flow.is_some() => usize::MAX,
            true => format.rows.unwrap_or(8),
            false => frame["rows"].as_u64().unwrap_or(1) as usize,
        };
        let ids: Vec<_> = score.measures.iter().map(|m| m.id()).collect();
        let rows = spaces.rows(&bars, &ids);
        let (above, tail) = frames.rows(&bars);
        let own: Vec<_> = score.staves().map(Staff::id).collect();
        let own: Vec<_> = shown.iter().map(|&line| own[line]).collect();
        let rooms = spaces.rooms(&bars, &ids, &own);
        let room = velin_layout::Frames {
            above: &above,
            tail,
            rooms: &rooms,
        };
        let (systems, short) = sheet.stack(&usual, most, format.page, &rows, room);
        marks.extend(frames.draw(&bars, &sheet, &systems));
        for (&(bar, row, target), down) in &mut gaps {
            let lines = &systems[bars[bar].row].1;
            let own = (lines[target] - lines[row]) / velin_layout::SPACE;
            *down = (own * 1000.).round() as i32;
        }
        let view = View {
            bars: bars
                .into_iter()
                .zip(key_names)
                .zip(score.measures.iter().map(|m| m.id().to_string()))
                .map(|((bar, name), id)| (bar, name, id))
                .collect(),
            events,
            marks: marks.into(),
            systems,
            lowest: format.page.lowest,
            short,
            end: grid.end(),
        };
        Ok((view, gaps))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Ein Hundertzweiundneunzigstel als Maß der Beispiele.
    const U: usize = TickGrid::WHOLE / 192;

    /// Baut aus Änderungen den vollen Zustand nach, wie die Oberfläche.
    fn merge(old: &mut Vec<Value>, cut: &Value) {
        let at = |i: usize| cut[i].as_u64().unwrap() as usize;
        let new = cut[2].as_array().unwrap().iter().cloned();
        old.splice(at(0)..at(0) + at(1), new);
    }
    #[test]
    fn changes_rebuild_the_complete_state() {
        let mut e = Editor::new().unwrap();
        e.respond(br#"{"op":"page"}"#);
        let (mut bars, mut events) = (Vec::new(), Vec::new());
        let (mut page, mut plans): (Vec<Value>, Vec<Value>) = Default::default();
        let mut seq = None::<u64>;
        let insert = |slot: usize, length: i8| json!({"op":"insert","staff":0,"slot":slot,"pitch":3,"length":length});
        let commands = [
            json!({"op":"state"}),
            insert(0, -2),
            insert(96 * U, -4),
            insert(108 * U, -5),
            json!({"op":"insert","staff":1,"slot":120 * U,"pitch":-7,"length":-1}),
            insert(100 * U, 0),
            json!({"op":"key","first":2,"last":4,"text":"es-moll","notes":"keep"}),
            json!({"op":"key","first":2,"last":4,"text":"ges-dur","notes":"keep"}),
            json!({"op":"extend","after":0,"count":3}),
            json!({"op":"shift","staff":0,"slot":0,"last":0,"target":192 * U}),
            json!({"op":"undo"}),
            json!({"op":"undo"}),
            json!({"op":"expression","staff":0,"slot":0,"text":"mf"}),
            json!({"op":"create","count":16,"meter":"6/8","title":"Neu"}),
            insert(12 * U, -4),
            json!({"op":"undo"}),
        ];
        for (step, mut command) in commands.into_iter().enumerate() {
            command["since"] = seq.into();
            let text = e.respond(command.to_string().as_bytes());
            if step == 5 {
                assert!(text.contains("error"), "{text}");
                continue;
            }
            let (state, own) = text.split_once('\n').ok_or(&text).unwrap();
            let state: Value = serde_json::from_str(state).unwrap();
            let own: Value = serde_json::from_str(own).unwrap();
            // Eine neue Partitur hat andere Zeilen und beginnt von vorn.
            let whole = step == 0 || command["op"] == "create";
            assert_eq!(state["bars_cut"].is_null(), whole, "{step}");
            if whole {
                page.clear();
                bars = state["bars"].as_array().unwrap().clone();
                events = state["events"].as_array().unwrap().clone();
            } else {
                merge(&mut bars, &state["bars_cut"]);
                merge(&mut events, &state["events_cut"]);
            }
            seq = state["seq"].as_u64();
            let count = page.len();
            merge(&mut page, &own["bars"]);
            if page.len() != count {
                plans = vec![Value::Null; 2 * page.len()];
            }
            for change in own["plans"].as_array().unwrap() {
                plans[change[0].as_u64().unwrap() as usize] = change[1].clone();
            }
            let full = e.snapshot().unwrap();
            assert_eq!(full["bars"], json!(bars), "{step}");
            assert_eq!(full["bars"], json!(page), "{step}");
            assert_eq!(full["events"], json!(events), "{step}");
            assert_eq!(full["plans"], json!(plans), "{step}");
            assert_eq!(full["marks"], own["marks"], "{step}");
            assert_eq!(full["placements"], own["placements"], "{step}");
        }
        // Ein fremder Stand erhält immer alles.
        let text = e.respond(br#"{"op":"state","since":1}"#);
        assert!(text.contains(r#""events":["#));
    }
}
