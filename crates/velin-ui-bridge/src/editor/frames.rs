//! Rahmen für freien Raum, Text und Bilder sowie Sätze mit eigenem Titel.
//! Ein Rahmen gehört zum Stück und erscheint in Partitur und Auszügen.
use super::*;
use fonts::Style;
use velin_command::{EditCommand, SetFramesCommand, SetMeasuresCommand};
use velin_layout::{Bar, SPACE, Sheet, Wrap};

/// Schriftgröße eines Rahmens und eines Satztitels bei 100 %.
const TEXT: f64 = 20.;
const TITLE: f64 = 30.;
/// Luft zwischen dem Inhalt und dem Rand seines Rahmens.
const INSIDE: f64 = 0.75 * SPACE;
/// Größte Maße in Hundertsteln eines Linienabstands.
const HIGH: i32 = 10_000;
const WIDE: i32 = 8000;
const PAUSE: f64 = 3.;

#[derive(Deserialize)]
pub(super) struct Change {
    /// Ohne Kennung entsteht ein neuer Rahmen.
    id: Option<String>,
    kind: Option<FrameKind>,
    /// Takt, vor dem der Rahmen steht.
    bar: Option<usize>,
    /// Hinter dem letzten Takt.
    #[serde(default)]
    end: bool,
    size: Option<i32>,
    text: Option<String>,
    align: Option<FrameAlign>,
    scale: Option<u16>,
    /// Bild aus dem Stück, leer entfernt es.
    picture: Option<String>,
    /// Bild aus einer Datei.
    path: Option<PathBuf>,
    width: Option<i32>,
}
#[derive(Deserialize)]
pub(super) struct Movement {
    bar: usize,
    title: Option<String>,
    /// Pause davor in Sekunden.
    pause: Option<f64>,
    /// Beginnt die Taktzahlen bei 1.
    numbers: Option<bool>,
    /// Nennt die Instrumente wieder mit vollem Namen.
    names: Option<bool>,
    /// Zeigt den Titel über der ersten Zeile.
    titled: Option<bool>,
    /// Lässt den Taktstrich davor, wie er ist.
    #[serde(default)]
    plain: bool,
}
/// Bild an einer Note.
#[derive(Deserialize)]
pub(super) struct Pin {
    /// Vorhandenes Bild, sonst zählen Zeile und Stelle.
    id: Option<String>,
    #[serde(flatten)]
    lane: Option<Lane>,
    slot: Option<usize>,
    picture: Option<String>,
    path: Option<PathBuf>,
    width: Option<i32>,
}

/// Neue Listen eines Schritts. Ungenutzte Bilder fallen heraus.
struct Plan {
    frames: Vec<Frame>,
    sections: Vec<Section>,
    resources: Vec<Resource>,
}
impl Plan {
    fn new(doc: &Document) -> Self {
        Self {
            frames: doc.scores[0].frames.clone(),
            sections: doc.scores[0].sections.clone(),
            resources: doc.resources.clone(),
        }
    }
    /// Sucht das genannte Bild oder bettet die Datei ein. Dazu gehört die
    /// Breite aus der Palette.
    fn picture(
        &mut self,
        picture: Option<&str>,
        path: Option<&std::path::Path>,
    ) -> Result<(ObjectId, Option<i32>)> {
        if let Some(path) = path {
            let (own, width) = pictures::load(path)?;
            let same = |r: &&Resource| r.content.is_some() && r.checksum == own.checksum;
            if let Some(known) = self.resources.iter().find(same) {
                return Ok((known.id(), width));
            }
            let id = own.id();
            self.resources.push(own);
            return Ok((id, width));
        }
        let wanted = picture.unwrap_or("");
        let own = self.resources.iter();
        let mut own = own.filter(|r| r.content.is_some() && r.id().to_string() == wanted);
        let own = own.next().ok_or("Dieses Bild fehlt im Stück.")?;
        Ok((own.id(), None))
    }
    fn of(&self, id: ObjectId) -> Result<&Resource> {
        let own = self.resources.iter().find(|r| r.id() == id);
        Ok(own.ok_or("Dieses Bild fehlt im Stück.")?)
    }
    fn finish(mut self, doc: &Document, marks: &[Mark]) -> SetFramesCommand {
        let mut used: Vec<_> = self.frames.iter().filter_map(|f| f.picture).collect();
        used.extend(marks.iter().filter_map(pinned));
        let used: Vec<_> = used.iter().map(|p| p.resource).collect();
        self.resources
            .retain(|r| r.content.is_none() || used.contains(&r.id()));
        SetFramesCommand::new(
            doc.scores[0].id(),
            self.frames,
            self.sections,
            self.resources,
        )
    }
}
/// Bilddatei und Breite eines Bilds an einer Note.
pub(super) fn pinned(mark: &Mark) -> Option<FramePicture> {
    let MarkParameters::Text(text) = &mark.parameters else {
        return None;
    };
    (mark.kind == MarkKind::Picture)
        .then(|| sizes(text).map(|s| s.0))
        .flatten()
}
/// Zerlegt „Kennung Breite Höhe“.
pub(super) fn sizes(text: &str) -> Option<(FramePicture, i32)> {
    let mut parts = text.split(' ');
    let resource = parts.next()?.parse().ok()?;
    let (width, height) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    Some((FramePicture { resource, width }, height))
}
fn tidy(text: &str, most: usize) -> Result<String> {
    let text = text.replace("\r\n", "\n");
    if text.chars().count() > most || text.chars().any(|c| c.is_control() && c != '\n') {
        return Err("Dieser Text ist zu lang oder enthält unerlaubte Zeichen.".into());
    }
    Ok(text.trim_end().to_owned())
}

pub(super) fn change(session: &mut DocumentSession, wish: &Change) -> Result<()> {
    let doc = session.document();
    let score = &doc.scores[0];
    let mut plan = Plan::new(doc);
    let index = match &wish.id {
        Some(own) => {
            let at = plan.frames.iter().position(|f| f.id().to_string() == *own);
            at.ok_or("Dieser Rahmen fehlt.")?
        }
        None => {
            if plan.frames.len() >= 512 {
                return Err("Ein Stück fasst höchstens 512 Rahmen.".into());
            }
            let kind = wish.kind.unwrap_or_default();
            let size = if kind == FrameKind::Beside { 600 } else { 1000 };
            plan.frames.push(Frame::new(id()?, kind, None, size));
            plan.frames.len() - 1
        }
    };
    if wish.bar.is_some() || wish.end || wish.id.is_none() {
        let bar = wish.bar.filter(|_| !wish.end);
        let own = bar.map(|b| score.measures.get(b).ok_or("Der Takt fehlt."));
        plan.frames[index].measure = own.transpose()?.map(Measure::id);
    }
    if wish.picture.as_deref() == Some("") {
        plan.frames[index].picture = None;
    } else if wish.picture.is_some() || wish.path.is_some() {
        let (own, kept) = plan.picture(wish.picture.as_deref(), wish.path.as_deref())?;
        let old = plan.frames[index].picture.map(|p| p.width);
        plan.frames[index].picture = Some(FramePicture {
            resource: own,
            width: kept.or(old).unwrap_or(2000),
        });
    }
    let frame = &mut plan.frames[index];
    frame.kind = wish.kind.unwrap_or(frame.kind);
    let most = if frame.kind == FrameKind::Beside {
        WIDE
    } else {
        HIGH
    };
    frame.size = wish.size.unwrap_or(frame.size).clamp(100, most);
    frame.align = wish.align.unwrap_or(frame.align);
    frame.scale = wish.scale.unwrap_or(frame.scale).clamp(25, 400);
    if let Some(text) = &wish.text {
        frame.text = tidy(text, 8000)?;
    }
    if let (Some(width), Some(own)) = (wish.width, &mut frame.picture) {
        own.width = width;
    }
    if let Some(own) = &mut frame.picture {
        own.width = own.width.clamp(50, WIDE);
    }
    if frame.kind == FrameKind::Beside && frame.measure.is_none() {
        return Err("Ein waagerechter Rahmen steht vor einem Takt.".into());
    }
    if frame_count(&plan.frames) > 1 {
        return Err("Die Griffübersicht steht nur einmal im Stück.".into());
    }
    let own = &plan.frames[index];
    if own.kind != FrameKind::Beside && tall(&plan.resources, own) > f64::from(HIGH) / 100. * SPACE
    {
        return Err("Dieser Rahmen passt nicht auf eine Seite.".into());
    }
    if plan.frames == score.frames {
        return Ok(());
    }
    let command = plan.finish(doc, &score.marks);
    session.execute(Box::new(command))?;
    Ok(())
}
fn frame_count(frames: &[Frame]) -> usize {
    frames.iter().filter(|f| f.kind == FrameKind::Grips).count()
}
/// Setzt die Übersicht aller Griffbilder an den Anfang oder nimmt sie weg.
pub(super) fn overview(session: &mut DocumentSession, on: bool) -> Result<()> {
    let doc = session.document();
    let score = &doc.scores[0];
    let mut plan = Plan::new(doc);
    plan.frames.retain(|f| f.kind != FrameKind::Grips);
    let had = plan.frames.len() < score.frames.len();
    match (had, on) {
        (true, true) => return Err("Die Griffübersicht steht schon im Stück.".into()),
        (false, false) => return Err("Hier steht keine Griffübersicht.".into()),
        (true, false) => {}
        (false, true) => {
            if !score.marks.iter().any(|m| m.kind == MarkKind::Fretboard) {
                return Err("Setze zuerst ein Griffbild, etwa griff x32010.".into());
            }
            let first = score.measures.first().map(Measure::id);
            let own = Frame::new(id()?, FrameKind::Grips, first, 1000);
            plan.frames.push(own);
        }
    }
    let command = plan.finish(doc, &score.marks);
    session.execute(Box::new(command))?;
    Ok(())
}
/// Legt einen Satz an oder ändert ihn. Der Takt davor endet mit dem
/// Schlussstrich, sofern er noch einen einfachen trägt.
pub(super) fn movement(session: &mut DocumentSession, wish: &Movement) -> Result<()> {
    let doc = session.document();
    let score = &doc.scores[0];
    let start = score.measures.get(wish.bar).ok_or("Der Takt fehlt.")?.id();
    let mut plan = Plan::new(doc);
    let old = plan.sections.iter().position(|s| s.start_measure == start);
    let mut steps: Vec<Box<dyn EditCommand>> = Vec::new();
    let index = match old {
        Some(index) => index,
        None => {
            if wish.bar == 0 {
                return Err("Ein neuer Satz beginnt nach dem ersten Takt.".into());
            }
            let before = &score.measures[wish.bar - 1];
            if before.right_barline() == Barline::Single && !wish.plain {
                let mut before = before.clone();
                before.set_right_barline(Barline::End);
                steps.push(Box::new(SetMeasuresCommand::new(score.id(), vec![before])));
            }
            let place = |s: &Section| score.measure_index(s.start_measure);
            let at = plan.sections.partition_point(|s| place(s) < Some(wish.bar));
            let mut own = Section::new(id()?, format!("{}. Satz", at + 2), start);
            own.restart_measure_numbering = true;
            own.restart_staff_names = true;
            own.pause_before_seconds = seconds(PAUSE)?;
            plan.sections.insert(at, own);
            at
        }
    };
    let own = &mut plan.sections[index];
    if let Some(title) = &wish.title {
        let title = tidy(title, 128)?;
        if title.trim().is_empty() || title.contains('\n') {
            return Err("Ein Satz braucht einen einzeiligen Titel.".into());
        }
        own.name = title;
        own.untitled = false;
    }
    if let Some(pause) = wish.pause {
        own.pause_before_seconds = seconds(pause)?;
    }
    own.restart_measure_numbering = wish.numbers.unwrap_or(own.restart_measure_numbering);
    own.restart_staff_names = wish.names.unwrap_or(own.restart_staff_names);
    own.untitled = wish.titled.map_or(own.untitled, |on| !on);
    if plan.sections == score.sections {
        return Ok(());
    }
    steps.push(Box::new(plan.finish(doc, &score.marks)));
    let mut info = steps[0].metadata();
    info.name_german = "Satz ändern";
    info.name_english = "Edit movement";
    session.execute(Box::new(velin_command::CommandGroup::new(info, steps)?))?;
    Ok(())
}
fn seconds(value: f64) -> Result<Option<Rational64>> {
    if !(0. ..=60.).contains(&value) {
        return Err("Die Pause dauert 0 bis 60 Sekunden.".into());
    }
    let tenths = (value * 10.).round() as i64;
    Ok((tenths > 0)
        .then(|| Rational64::new(tenths, 10))
        .transpose()?)
}
/// Hängt ein Bild über eine Note oder ändert seine Breite.
pub(super) fn pin(session: &mut DocumentSession, wish: &Pin) -> Result<()> {
    let order = session.revision().get().saturating_add(1);
    let doc = session.document();
    let score = &doc.scores[0];
    let mut plan = Plan::new(doc);
    let mut marks = score.marks.clone();
    let old = wish.id.as_ref().map(|own| {
        let at = marks.iter().position(|m| m.id().to_string() == *own);
        at.ok_or("Dieses Bild fehlt.")
    });
    let old = old.transpose()?;
    let now = old.and_then(|i| pinned(&marks[i]));
    let (own, kept) = match (wish.picture.is_some() || wish.path.is_some(), now) {
        (false, Some(now)) => (now.resource, Some(now.width)),
        _ => plan.picture(wish.picture.as_deref(), wish.path.as_deref())?,
    };
    let width = wish.width.or(kept).or(now.map(|n| n.width));
    let width = width.unwrap_or(800).clamp(50, 6000);
    let height = pictures::height(plan.of(own)?, width);
    let text = MarkParameters::Text(format!("{own} {width} {height}"));
    if let Some(index) = old {
        marks[index].parameters = text;
    } else {
        let missing = "Wähle zuerst eine Note.";
        let (lane, slot) = wish.lane.zip(wish.slot).ok_or(missing)?;
        let grid = TickGrid::new(score)?;
        let (bar, offset) = grid.locate(slot)?;
        let staff = score.staff_at(lane.staff).ok_or(missing)?;
        let mut events = lane.at(staff, bar)?.iter();
        let event =
            events.find(|e| matches!(e.kind, EventKind::Chord { .. }) && e.offset == offset);
        let event_id = event.ok_or(missing)?.id();
        let anchor = MarkAnchor::Event { event_id };
        let mut mark = Mark::new(id()?, MarkKind::Picture, anchor, order)?;
        mark.scope = MarkScope::Staff {
            staff_id: staff.id(),
        };
        mark.parameters = text;
        marks.push(mark);
    }
    if marks == score.marks {
        return Ok(());
    }
    attach(session, plan, marks)
}
/// Zeichen und Bilddateien in einem Schritt.
fn attach(session: &mut DocumentSession, plan: Plan, marks: Vec<Mark>) -> Result<()> {
    let doc = session.document();
    let first = plan.finish(doc, &marks);
    let steps: Vec<Box<dyn EditCommand>> = vec![
        Box::new(first),
        Box::new(velin_command::SetMarksCommand::new(
            doc.scores[0].id(),
            marks,
        )),
    ];
    let mut info = steps[1].metadata();
    info.name_german = "Bild ändern";
    info.name_english = "Edit picture";
    session.execute(Box::new(velin_command::CommandGroup::new(info, steps)?))?;
    Ok(())
}
/// Entfernt einen Rahmen, ein Bild oder einen Satz, sofern die Kennung einen nennt.
pub(super) fn discard(session: &mut DocumentSession, id: &str) -> Result<bool> {
    let doc = session.document();
    let mut plan = Plan::new(doc);
    let mut marks = doc.scores[0].marks.clone();
    marks.retain(|m| m.kind != MarkKind::Picture || m.id().to_string() != id);
    if marks.len() < doc.scores[0].marks.len() {
        attach(session, plan, marks)?;
        return Ok(true);
    }
    plan.frames.retain(|f| f.id().to_string() != id);
    plan.sections.retain(|s| s.id().to_string() != id);
    let score = &doc.scores[0];
    if (plan.frames.len(), plan.sections.len()) == (score.frames.len(), score.sections.len()) {
        return Ok(false);
    }
    let command = plan.finish(doc, &score.marks);
    session.execute(Box::new(command))?;
    Ok(true)
}
/// Verlegt Rahmen und Satzanfänge entfernter Takte auf den nächsten, der
/// bleibt, oder ans Ende. Ein Satz ohne eigenen Takt entfällt.
pub(super) fn moved(doc: &Document, gone: &[ObjectId]) -> Option<SetFramesCommand> {
    let score = &doc.scores[0];
    let next = |own: ObjectId| {
        let from = score.measure_index(own)?;
        let mut rest = score.measures[from..].iter().map(Measure::id);
        rest.find(|m| !gone.contains(m))
    };
    let mut plan = Plan::new(doc);
    for frame in &mut plan.frames {
        if let Some(own) = frame.measure.filter(|m| gone.contains(m)) {
            frame.measure = next(own);
        }
    }
    plan.frames
        .retain(|f| f.measure.is_some() || f.kind != FrameKind::Beside);
    let known: Vec<_> = score.sections.iter().map(|s| s.start_measure).collect();
    plan.sections.retain_mut(|section| {
        if !gone.contains(&section.start_measure) {
            return true;
        }
        let new = next(section.start_measure).filter(|m| !known.contains(m));
        new.is_some_and(|m| {
            section.start_measure = m;
            true
        })
    });
    plan.sections.dedup_by_key(|section| section.start_measure);
    let same = plan.frames == score.frames && plan.sections == score.sections;
    (!same).then(|| SetFramesCommand::new(score.id(), plan.frames, plan.sections, plan.resources))
}

/// Bricht Zeilen an Leerzeichen um. Offene Auszeichnungen gehen mit in die
/// nächste Zeile.
fn wrapped(text: &str, size: f64, room: f64) -> Vec<String> {
    let mut lines = Vec::new();
    for own in text.split('\n') {
        let mut line = String::new();
        for word in own.split(' ') {
            let longer = if line.is_empty() {
                word.to_owned()
            } else {
                format!("{line} {word}")
            };
            if line.is_empty() || rich::width(&longer, size, Style::Roman) <= room {
                line = longer;
                continue;
            }
            let mut open = String::new();
            let strong = line.matches("**").count();
            if strong % 2 == 1 {
                open.push_str("**");
            }
            if (line.matches('*').count() - 2 * strong) % 2 == 1 {
                open.insert(0, '*');
            }
            line.extend(open.chars().rev());
            lines.push(std::mem::replace(&mut line, format!("{open}{word}")));
        }
        lines.push(line);
    }
    lines
}
fn number_of(value: &Value) -> usize {
    value.as_u64().unwrap_or(0) as usize
}
const fn units(hundredths: i32) -> f64 {
    hundredths as f64 / 100. * SPACE
}
/// Größe des Bilds eines Rahmens.
pub(super) fn picture(resources: &[Resource], frame: &Frame) -> Option<(ObjectId, f64, f64)> {
    let own = frame.picture?;
    let resource = resources.iter().find(|r| r.id() == own.resource)?;
    let height = pictures::height(resource, own.width);
    Some((own.resource, units(own.width), units(height)))
}
/// Schriftgröße, Zeilen und Höhe des Inhalts.
fn content(resources: &[Resource], frame: &Frame, room: f64) -> (f64, Vec<String>, f64) {
    let size = TEXT * f64::from(frame.scale) / 100.;
    let lines = match frame.text.is_empty() {
        true => Vec::new(),
        false => wrapped(&frame.text, size, room),
    };
    let mut high = lines.len() as f64 * rich::LEADING * size;
    if let Some((_, _, own)) = picture(resources, frame) {
        high += own + if lines.is_empty() { 0. } else { INSIDE };
    }
    (size, lines, high)
}
/// Höhe eines Rahmens über einem System, bei Text und Bild ohne Umbruch.
fn tall(resources: &[Resource], frame: &Frame) -> f64 {
    match frame.kind {
        FrameKind::Text => content(resources, frame, f64::MAX).2 + 2. * INSIDE,
        _ => units(frame.size),
    }
}

/// Rahmen und Sätze mit ihrem Takt, bereit für den Umbruch.
pub(super) struct Frames<'a> {
    doc: &'a Document,
    /// Takt eines Rahmens, sonst das Ende des Stücks.
    bars: Vec<Option<usize>>,
    /// Beginn jedes Satzes.
    starts: Vec<usize>,
    /// Satzspiegel links und rechts.
    sides: (f64, f64),
    endless: bool,
    /// Verschiedene Griffe mit ihrem Symbol für die Übersicht.
    grips: Vec<(String, velin_notation::Grip)>,
}
/// Schriftgröße der Symbole und Abstand der Bilder in der Übersicht.
const NAME: f64 = 15.;
const APART: f64 = 26.;
impl<'a> Frames<'a> {
    pub(super) fn read(
        doc: &'a Document,
        page: velin_layout::Page,
        shift: f64,
        labels: &[Value],
    ) -> Self {
        let score = &doc.scores[0];
        let at = |f: &Frame| f.measure.and_then(|m| score.measure_index(m));
        let starts = score.sections.iter();
        Self {
            doc,
            bars: score.frames.iter().map(at).collect(),
            starts: starts
                .filter_map(|s| score.measure_index(s.start_measure))
                .collect(),
            sides: (80. + shift, page.right),
            endless: page.endless,
            grips: match frame_count(&score.frames) {
                0 => Vec::new(),
                _ => grip::distinct(labels),
            },
        }
    }
    fn score(&self) -> &'a Score {
        &self.doc.scores[0]
    }
    /// Umbrüche, Lücken und Satzanfänge vor dem Verteilen der Takte.
    pub(super) fn wrap(&self, bars: &mut [Bar]) {
        for (frame, at) in self.score().frames.iter().zip(&self.bars) {
            let Some(bar) = at.and_then(|i| bars.get_mut(i)) else {
                continue;
            };
            if frame.kind == FrameKind::Beside {
                bar.gap += units(frame.size);
            } else if !self.endless && bar.wrap != Wrap::Page {
                bar.wrap = Wrap::Line;
            }
        }
        for (section, &start) in self.score().sections.iter().zip(&self.starts) {
            bars[start].opens = true;
            bars[start].fresh = section.restart_staff_names;
            if bars[start].wrap != Wrap::Page {
                bars[start].wrap = Wrap::Line;
            }
        }
        // Mehrere Lücken nebeneinander lassen stets Platz für den Takt.
        let most = 0.7 * (self.sides.1 - self.sides.0 - 89.);
        for bar in bars.iter_mut().filter(|_| !self.endless) {
            bar.gap = bar.gap.min(most);
        }
    }
    fn width(&self) -> f64 {
        self.sides.1 - self.sides.0 - 2. * INSIDE
    }
    fn high(&self, frame: &Frame) -> f64 {
        match frame.kind {
            FrameKind::Text => content(&self.doc.resources, frame, self.width()).2 + 2. * INSIDE,
            FrameKind::Grips => {
                let rows = self.grip_rows();
                rows.iter().map(|r| r.2).sum::<f64>() + 2. * INSIDE
            }
            _ => units(frame.size),
        }
    }
    /// Bilder der Übersicht je Zeile, deren Breite und Höhe.
    fn grip_rows(&self) -> Vec<(std::ops::Range<usize>, f64, f64)> {
        let mut rows: Vec<(std::ops::Range<usize>, f64, f64)> = Vec::new();
        for (i, (name, own)) in self.grips.iter().enumerate() {
            let (_, wide, high) = grip::size(own);
            let wide = wide.max(rich::width(name, NAME, Style::Roman)) + APART;
            let high = high + 1.5 * NAME;
            match rows.last_mut() {
                Some(row) if row.1 + wide <= self.width() => {
                    row.0.end = i + 1;
                    row.1 += wide;
                    row.2 = row.2.max(high);
                }
                _ => rows.push((i..i + 1, wide, high)),
            }
        }
        rows
    }
    fn draw_grips(
        &self,
        frame: &Frame,
        (left, top, wide, _): (f64, f64, f64, f64),
        mark: &mut Value,
    ) {
        let row = number_of(&mark["row"]);
        let (mut runs, mut fills) = (Vec::new(), Vec::new());
        let mut y = top + INSIDE;
        for (range, own, high) in self.grip_rows() {
            let mut x = match frame.align {
                FrameAlign::Left => left + INSIDE,
                FrameAlign::Right => left + wide - INSIDE - own + APART,
                _ => left + (wide - own + APART) / 2.,
            };
            for (name, own) in &self.grips[range] {
                let (grid, whole, _) = grip::size(own);
                let text = rich::width(name, NAME, Style::Roman);
                let cell = whole.max(text);
                let from = x + (cell - whole) / 2.;
                let mut line = fonts::Runs::default();
                let at = (from + (grid - text) / 2., y + NAME);
                rich::line(&mut line, name, at, NAME, Style::Roman);
                runs.extend(line.0);
                grip::draw(own, (from, y + 1.3 * NAME), row, &mut runs, &mut fills);
                x += cell + APART;
            }
            y += high;
        }
        mark["runs"] = runs.into();
        mark["fills"] = fills.into();
    }
    const TITLE_ROOM: f64 = 1.25 * TITLE + 2. * INSIDE;
    /// Höhe über jedem System und unter dem letzten.
    pub(super) fn rows(&self, bars: &[Bar]) -> (Vec<f64>, f64) {
        let mut rows = vec![0.; bars.last().map_or(0, |b| b.row + 1)];
        let mut tail = 0.;
        let named = self.score().sections.iter().zip(&self.starts);
        let named = named.filter(|(s, start)| !s.untitled && bars[**start].first);
        for (_, &start) in named {
            rows[bars[start].row] += Self::TITLE_ROOM;
        }
        for (frame, at) in self.score().frames.iter().zip(&self.bars) {
            if frame.kind == FrameKind::Beside {
                continue;
            }
            match at {
                Some(at) if bars[*at].first => rows[bars[*at].row] += self.high(frame),
                None if !self.endless => tail += self.high(frame),
                _ => {}
            }
        }
        (rows, tail)
    }
    /// Setzt Titel, Texte und Bilder an ihre Stelle.
    pub(super) fn draw(
        &self,
        bars: &[Bar],
        sheet: &Sheet<'_>,
        systems: &[velin_layout::System],
    ) -> Vec<Value> {
        let (rows, _) = self.rows(bars);
        let mut result = Vec::new();
        // Nächste freie Höhe über jedem System, gezählt von dessen Zeile.
        let mut next: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(row, high)| -sheet.clear(row, true).1 - high)
            .collect();
        let middle = f64::midpoint(self.sides.0, self.sides.1);
        for (section, &start) in self.score().sections.iter().zip(&self.starts) {
            let bar = &bars[start];
            let pause = section.pause_before_seconds;
            let pause = pause.map_or(0., |p| p.numerator() as f64 / p.denominator() as f64);
            let mut mark = json!({"id":section.id().to_string(),"kind":"movement","slot":bar.start,
                "bar":start,"value":section.name,"row":bar.row,"staff":sheet.clear(bar.row, true).0,
                "pause":pause,"numbers":section.restart_measure_numbering,
                "names":section.restart_staff_names,"titled":!section.untitled});
            if bar.first && !section.untitled {
                let y = next[bar.row] + INSIDE + 0.95 * TITLE;
                next[bar.row] += Self::TITLE_ROOM;
                let width = rich::width(&section.name, TITLE, Style::Bold);
                let mut runs = fonts::Runs::default();
                let at = (middle - width / 2., y);
                rich::line(&mut runs, &section.name, at, TITLE, Style::Bold);
                mark["runs"] = runs.0.into();
            }
            result.push(mark);
        }
        let last = bars.last().map_or(0, |b| b.row);
        let (foot, below) = sheet.clear(last, false);
        let mut under = below;
        for (frame, at) in self.score().frames.iter().zip(&self.bars) {
            let mut mark = json!({"id":frame.id().to_string(),"kind":"frame","frame":frame.kind,
                "bar":at,"value":frame.text,"align":frame.align,"scale":frame.scale,
                "size":frame.size});
            if let Some(own) = frame.picture {
                mark["picture"] = json!({"id":own.resource.to_string(),"width":own.width});
            }
            let place = at.map(|i| &bars[i]);
            let row = place.map_or(last, |b| b.row);
            mark["row"] = row.into();
            mark["slot"] = place.unwrap_or_else(|| &bars[bars.len() - 1]).start.into();
            mark["staff"] = if at.is_some() {
                sheet.clear(row, true).0
            } else {
                foot
            }
            .into();
            let area = match (frame.kind, place) {
                (FrameKind::Beside, Some(bar)) => {
                    let wide = units(frame.size);
                    let before = self.score().frames.iter().zip(&self.bars);
                    let before = before.take_while(|(f, _)| f.id() != frame.id());
                    let before = before.filter(|(f, b)| f.kind == frame.kind && *b == at);
                    let before: f64 = before.map(|(f, _)| units(f.size)).sum();
                    let from = if bar.first {
                        bar.key_x - 39. - bar.gap
                    } else {
                        bar.left - bar.gap
                    };
                    let from = from + before.min(bar.gap);
                    let wide = wide.min((bar.gap - before).max(0.));
                    let lines = &systems[row].1;
                    let shown = lines[lines.len() - 1] - lines[sheet.clear(row, true).0];
                    (from, -2. * SPACE, wide, shown + 4. * SPACE)
                }
                (_, Some(bar)) if !bar.first => continue,
                (_, None) if self.endless => continue,
                (_, place) => {
                    let high = self.high(frame);
                    let next = if place.is_some() {
                        &mut next[row]
                    } else {
                        &mut under
                    };
                    let from = *next;
                    *next += high;
                    (self.sides.0, from, self.sides.1 - self.sides.0, high)
                }
            };
            mark["area"] = json!([area.0, area.1, area.2, area.3]);
            if frame.kind == FrameKind::Grips {
                self.draw_grips(frame, area, &mut mark);
            } else {
                self.fill(frame, area, &mut mark);
            }
            result.push(mark);
        }
        result
    }
    fn fill(&self, frame: &Frame, area: (f64, f64, f64, f64), mark: &mut Value) {
        let row = mark["row"].clone();
        let (left, top, wide, high) = area;
        let room = wide - 2. * INSIDE;
        let (size, lines, own) = content(&self.doc.resources, frame, room.max(1.));
        // Bilder schrumpfen, bis sie in ihren Rahmen passen.
        let widths = lines.iter().map(|l| rich::width(l, size, Style::Roman));
        let widths: Vec<_> = widths.collect();
        let column = widths.iter().copied().fold(0., f64::max);
        let place = |width: f64| match frame.align {
            FrameAlign::Left => left + INSIDE,
            FrameAlign::Center => left + (wide - width) / 2.,
            FrameAlign::Right => left + wide - INSIDE - width,
            FrameAlign::Column => left + (wide - column) / 2.,
        };
        let mut y = top + ((high - own) / 2.).max(INSIDE.min(high / 2.));
        let mut runs = fonts::Runs::default();
        for (line, width) in lines.iter().zip(&widths) {
            let at = (place(*width), y + 0.95 * size);
            rich::line(&mut runs, line, at, size, Style::Roman);
            y += rich::LEADING * size;
        }
        mark["runs"] = runs.0.into();
        if let Some((id, wide_own, high_own)) = picture(&self.doc.resources, frame) {
            y += if lines.is_empty() { 0. } else { INSIDE };
            let free = (top + high - y).max(1.);
            let fit = 1_f64.min(room.max(1.) / wide_own).min(free / high_own);
            let (w, h) = (wide_own * fit, high_own * fit);
            let x = match frame.align {
                FrameAlign::Column => left + (wide - w) / 2.,
                _ => place(w),
            };
            mark["pictures"] = json!([[row, x, y, w, h, id.to_string()]]);
        }
    }
}
