//! Layoutangaben aus MuseScore: Abschnitte, gesperrte Zeilen, Abstandhalter,
//! Rahmen, Taktbreiten und Wechsel des Zeilentyps, in beide Richtungen.
use super::*;
use fonts::Style;
use velin_model::StaffFamily;

/// Was nach dem Lesen der Noten noch zu setzen ist. Jeder Wunsch nennt
/// seinen Takt, ein Rahmen vielleicht den Namen seines Bilds.
pub(super) type Wishes = Vec<Value>;

const BOXES: [&str; 4] = ["VBox", "HBox", "TBox", "FBox"];
/// Schriftgrad eines Rahmentexts bei 100 %.
const POINTS: f64 = 10.;
/// Übliche Mittellinien zweier Systeme abzüglich ihrer Linien, in Abständen.
const USUAL: i32 = 1020;

fn hundredths(value: f64) -> i64 {
    (value * 100.).round() as i64
}
fn on(node: &Node, name: &str) -> bool {
    node.value(name) != Some("0")
}
/// Text eines Rahmens mit den Auszeichnungen von Vélin.
fn rich_text(text: &str) -> String {
    let mut out = String::new();
    for piece in pieces(text) {
        match piece {
            Piece::Text(text, bold, italic, lined) => {
                // Leerraum am Rand bleibt außerhalb der Auszeichnung.
                let inner = text.trim();
                if inner.is_empty() {
                    out += &text;
                    continue;
                }
                let at = text.find(inner).unwrap_or(0);
                let mut own = inner.to_owned();
                for (set, mark) in [(italic, "*"), (bold, "**"), (lined, "__")] {
                    if set {
                        own = own
                            .split('\n')
                            .map(|line| match line.trim() {
                                "" => String::new(),
                                line => format!("{mark}{line}{mark}"),
                            })
                            .collect::<Vec<_>>()
                            .join("\n");
                    }
                }
                out += &text[..at];
                out += &own;
                out += &text[at + inner.len()..];
            }
            Piece::Sign(name) => {
                if let Some(own) = rich::from_smufl(&name) {
                    out += &format!("{{{}}}", own.name);
                }
            }
        }
    }
    out.trim().to_owned()
}
/// Text eines Rahmens in der Schreibweise von MuseScore.
fn styled_text(text: &str) -> String {
    let mut out = String::new();
    for piece in rich::pieces(text, Style::Roman) {
        let (mut own, look) = match piece {
            rich::Piece::Text(text, look) => (escape(text), look),
            rich::Piece::Symbol(own, _, look) => {
                (format!("<sym>{}</sym>", escape(&rich::smufl(own))), look)
            }
        };
        for (set, tag) in [(look.lined, "u"), (look.italic, "i"), (look.bold, "b")] {
            if set {
                own = format!("<{tag}>{own}</{tag}>");
            }
        }
        out += &own;
    }
    out
}

impl Reader<'_> {
    /// Rahmen vor einem Takt. Den Titel eines Satzes trägt der Satz selbst.
    fn boxed(
        &mut self,
        frame: &Node,
        bar: usize,
        count: usize,
        opening: bool,
        title: Option<&mut Value>,
    ) -> Option<Value> {
        let end = bar >= count;
        let mut wish = json!({"op": "frame", "bar": bar});
        if end {
            wish = json!({"op": "frame", "end": true});
        }
        if frame.name == "FBox" {
            wish["kind"] = "grips".into();
            return Some(wish);
        }
        let mut titled = false;
        let (mut texts, mut align, mut size) = (Vec::new(), None, None);
        let mut title = title;
        for own in &frame.children {
            let style = own.value("style").unwrap_or("").to_lowercase();
            match &*own.name {
                "Text" => {
                    let head = [
                        "title",
                        "subtitle",
                        "composer",
                        "lyricist",
                        "poet",
                        "translator",
                    ];
                    if opening && head.contains(&&*style) {
                        continue;
                    }
                    let text = own.child("text").map(Node::text).unwrap_or_default();
                    let text = own.value("text").unwrap_or(text);
                    if style == "title"
                        && let Some(section) = title.take()
                    {
                        section["title"] = plain(text).chars().take(128).collect::<String>().into();
                        section["titled"] = true.into();
                        titled = true;
                        continue;
                    }
                    let text = rich_text(text);
                    if text.is_empty() {
                        continue;
                    }
                    let side = own.value("align").unwrap_or("");
                    let usual = match &*style {
                        "title" | "subtitle" => "center",
                        "composer" => "right",
                        _ => "left",
                    };
                    let side = ["left", "center", "right"]
                        .into_iter()
                        .find(|s| side.split(',').next() == Some(*s));
                    align.get_or_insert(side.unwrap_or(usual));
                    let points = own.number::<f64>("size").unwrap_or(match &*style {
                        "title" => 22.,
                        "subtitle" => 14.,
                        _ => POINTS,
                    });
                    size.get_or_insert((points / POINTS * 100.).clamp(25., 400.).round() as i64);
                    texts.push(text);
                }
                "Image" => {
                    let name = own.value("linkPath").filter(|n| !n.is_empty());
                    let name = name.or(own.value("path")).unwrap_or("").to_owned();
                    if !name.is_empty() && wish["image"].is_null() {
                        wish["image"] = name.into();
                        let wide = own.child("size").and_then(|s| s.attribute("w"));
                        let wide = wide.and_then(|w| w.parse::<f64>().ok());
                        let spaces = own.value("sizeIsSpatium").is_none_or(|v| v == "1");
                        let unit = if spaces { 1. } else { 1. / self.spatium };
                        if let Some(wide) = wide {
                            wish["width"] = hundredths(wide * unit).clamp(50, 8000).into();
                        }
                    } else {
                        self.note("Bilder in Rahmen");
                    }
                }
                _ => {}
            }
        }
        let bare = texts.is_empty() && wish["image"].is_null();
        // Der Kopf der ersten Seite und ein Satztitel haben eigenen Platz.
        if bare && (opening || titled) {
            return None;
        }
        if !texts.is_empty() {
            wish["text"] = texts.join("\n").into();
            wish["align"] = align.unwrap_or("left").into();
            wish["scale"] = size.unwrap_or(100).into();
        }
        let own = |name: &str| frame.number::<f64>(name).unwrap_or(0.).max(0.);
        match &*frame.name {
            "HBox" if end => {
                self.note("Waagerechte Rahmen am Ende");
                return None;
            }
            "HBox" => {
                let wide = frame.number::<f64>("width").unwrap_or(5.);
                wish["kind"] = "beside".into();
                wish["size"] = hundredths(wide + own("leftGap") + own("rightGap")).into();
            }
            "TBox" => wish["kind"] = "text".into(),
            _ if opening => wish["kind"] = "text".into(),
            _ => {
                let high = frame.number::<f64>("height").unwrap_or(10.);
                wish["kind"] = "above".into();
                wish["size"] = hundredths(high + own("topGap") + own("bottomGap")).into();
            }
        }
        Some(wish)
    }
    /// Sammelt alle Layoutangaben eines Stücks.
    pub(super) fn layout(&mut self, score: &Node, staves: &[&Node], count: usize) -> Wishes {
        let (mut rules, mut frames, mut breaks, mut rooms) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut sections: BTreeMap<usize, Value> = BTreeMap::new();
        let mut names: HashMap<&str, usize> = HashMap::new();
        let mut broken: HashSet<usize> = HashSet::new();
        let section = |own: &Node, bar: usize| {
            let pause = own.number::<f64>("pause").unwrap_or(3.).clamp(0., 60.);
            json!({"op": "movement", "bar": bar, "plain": true, "titled": false, "pause": pause,
                "names": on(own, "startWithLongNames"), "numbers": on(own, "startWithMeasureOne")})
        };
        let mut bar = 0;
        let first = staves.first().map_or(&[][..], |s| &s.children);
        for (at, node) in first.iter().enumerate() {
            let measure = node.name == "Measure";
            if !measure && !BOXES.contains(&&*node.name) {
                self.unknown(node);
                continue;
            }
            if measure {
                if let Some(own) = node.value("eid") {
                    names.insert(own, bar);
                }
                if let Some(wide) = node.number::<f64>("stretch") {
                    let by = ((wide - 1.) * 100.).round().clamp(-40., 300.) as i64;
                    if by != 0 {
                        rooms.push(json!({"op": "room", "kind": "bar", "bar": bar, "to": by}));
                    }
                }
                bar += 1;
            }
            for own in node.all("LayoutBreak").filter(|_| bar > 0 && bar < count) {
                match own.value("subtype") {
                    Some("section") => {
                        sections.insert(bar, section(own, bar));
                    }
                    Some("nobreak") => breaks.push(json!({"bar": bar, "kind": "keep"})),
                    Some(kind @ ("line" | "page")) => {
                        broken.insert(bar);
                        if !measure {
                            breaks.push(json!({"bar": bar, "kind": kind}));
                        }
                    }
                    _ => {}
                }
            }
            if !measure {
                let title = sections.get_mut(&bar);
                frames.extend(self.boxed(node, bar, count, at == 0, title));
            }
        }
        let locks = score.child("SystemLocks");
        for lock in locks.into_iter().flat_map(|l| l.all("systemLock")) {
            let own = |name: &str| names.get(lock.value(name)?).copied();
            let (Some(from), Some(to)) = (own("startMeasure"), own("endMeasure")) else {
                self.note("Zeilensperren");
                continue;
            };
            for bar in from..=to + 1 {
                if bar > from && bar <= to {
                    breaks.push(json!({"bar": bar, "kind": "keep"}));
                } else if bar > 0 && bar < count && broken.insert(bar) {
                    breaks.push(json!({"bar": bar, "kind": "line"}));
                }
            }
        }
        let kinds = score.all("Part").flat_map(|p| p.all("Staff"));
        let kinds: Vec<_> = kinds.map(|s| s.child("StaffType")).collect();
        for (staff, line) in staves.iter().enumerate() {
            let kind = kinds.get(staff).copied().flatten();
            let tab = |k: &Node| k.attribute("group") == Some("tablature");
            let was_tab = kind.is_some_and(tab);
            let apart = |k: &Node| hundredths(k.number::<f64>("lineDistance").unwrap_or(1.));
            if let Some(apart) = kind.map(apart).filter(|a| *a != 100 && !was_tab) {
                rules.push(json!({"op": "rule", "staff": staff, "bar": 0, "spacing": apart}));
            }
            for (bar, measure) in line.all("Measure").enumerate() {
                for (name, kind) in [
                    ("vspacerDown", "under"),
                    ("vspacerFixed", "exact"),
                    ("vspacerUp", "over"),
                ] {
                    if let Some(size) = measure.number::<f64>(name) {
                        let size = hundredths(size).clamp(1, 6000);
                        rooms.push(json!({"op": "room", "kind": kind, "staff": staff,
                            "bar": bar, "to": size}));
                    }
                }
                let changes = measure.all("StaffTypeChange");
                for own in changes.filter_map(|c| c.child("StaffType")) {
                    if tab(own) || was_tab {
                        self.note("Wechsel zwischen Noten und Tabulatur");
                        continue;
                    }
                    let lines = own.number::<u8>("lines").unwrap_or(5).clamp(1, 10);
                    rules.push(
                        json!({"op": "rule", "staff": staff, "bar": bar, "lines": lines,
                        "spacing": apart(own).clamp(50, 250)}),
                    );
                }
            }
        }
        let mut all = rules;
        all.extend(sections.into_values());
        all.extend(frames);
        if !breaks.is_empty() {
            all.push(json!({"op": "breaks", "list": breaks}));
        }
        all.extend(rooms);
        all
    }
}
impl Editor {
    /// Setzt gelesene Layoutangaben und nennt, wie viele keinen Platz fanden.
    pub(super) fn arrange_layout(
        &mut self,
        wishes: Wishes,
        pictures: &[(String, Vec<u8>)],
        folder: &std::path::Path,
        lines: &mut Vec<String>,
    ) -> Result<()> {
        let starts = TickGrid::new(&self.session.document().scores[0])?
            .bounds()
            .to_vec();
        let mut lost = 0;
        for (index, mut wish) in wishes.into_iter().enumerate() {
            let kind = wish["op"].as_str().unwrap_or("").to_owned();
            if kind == "room" || kind == "rule" {
                let bar = wish["bar"].as_u64().unwrap_or(0) as usize;
                let Some(start) = starts.get(bar) else {
                    lost += 1;
                    continue;
                };
                wish["slot"] = (*start).into();
                for own in ["staff", "voice"] {
                    if wish[own].is_null() {
                        wish[own] = 0.into();
                    }
                }
            }
            if wish["kind"] == "grips" {
                let marks = &self.session.document().scores[0].marks;
                if !marks.iter().any(|m| m.kind == MarkKind::Fretboard) {
                    lines.push("Griffübersicht ohne Griffbilder".into());
                    continue;
                }
            }
            if let Some(name) = wish["image"].as_str().map(str::to_owned) {
                let name = std::path::Path::new(&name).file_name().unwrap_or_default();
                let known = pictures.iter().find(|p| *p.0 == *name.to_string_lossy());
                let own = folder.join(format!("rahmen-{index}"));
                let done = known.is_some_and(|(_, bytes)| {
                    std::fs::create_dir_all(&own).is_ok()
                        && std::fs::write(own.join(name), bytes).is_ok()
                });
                if done {
                    wish["path"] = own.join(name).to_string_lossy().into_owned().into();
                } else {
                    lost += 1;
                }
            }
            let answer = self.handle(wish.to_string().as_bytes());
            lost += usize::from(answer.is_err());
        }
        if lost > 0 {
            lines.push(format!("Layoutangaben ohne Entsprechung: {lost}"));
        }
        Ok(())
    }
}

/// Layoutangaben eines Stücks in der Schreibweise von MuseScore.
#[derive(Default)]
pub(super) struct Written {
    /// Rahmen vor jedem Takt, zuletzt die nach dem Ende.
    boxes: HashMap<usize, String>,
    /// Angaben in einem Takt einer Zeile.
    inside: HashMap<(usize, usize), String>,
    pub(super) locks: String,
    /// Bilder in Rahmen.
    pub(super) files: Vec<(String, Vec<u8>)>,
}
impl Written {
    pub(super) fn before(&self, bar: usize) -> &str {
        self.boxes.get(&bar).map_or("", String::as_str)
    }
    pub(super) fn within(&self, staff: usize, bar: usize) -> &str {
        self.inside.get(&(staff, bar)).map_or("", String::as_str)
    }
    fn add(&mut self, staff: usize, bar: usize, text: &str) {
        *self.inside.entry((staff, bar)).or_default() += text;
    }
    pub(super) fn new(document: &Document) -> Result<Self> {
        let score = &document.scores[0];
        let count = score.measures.len();
        let mut out = Self::default();
        let mut opened: HashSet<usize> = HashSet::from([0, count]);
        for section in &score.sections {
            let Some(bar) = score.measure_index(section.start_measure) else {
                continue;
            };
            let Some(before) = bar.checked_sub(1) else {
                continue;
            };
            opened.insert(bar);
            let pause = section.pause_before_seconds;
            let pause = pause.map_or(0., |p| p.numerator() as f64 / p.denominator() as f64);
            let text = format!(
                "<LayoutBreak><subtype>section</subtype><pause>{pause}</pause>\
                <startWithLongNames>{}</startWithLongNames>\
                <startWithMeasureOne>{}</startWithMeasureOne></LayoutBreak>",
                u8::from(section.restart_staff_names),
                u8::from(section.restart_measure_numbering)
            );
            out.add(0, before, &text);
            if !section.untitled {
                let name = escape(&section.name);
                *out.boxes.entry(bar).or_default() += &format!(
                    "<VBox><height>6</height><Text><style>title</style><text>{name}</text></Text>\
                    </VBox>"
                );
            }
        }
        for frame in &score.frames {
            let own = frame.measure.and_then(|m| score.measure_index(m));
            let text = out.framed(document, frame);
            *out.boxes.entry(own.unwrap_or(count)).or_default() += &text;
        }
        out.rows(document, opened);
        for (staff, line) in score.staves().enumerate() {
            for (bar, pair) in (1..count).map(|b| (b, (line.type_at(b - 1), line.type_at(b)))) {
                let own = pair.1;
                if pair.0 == own || own.family() == StaffFamily::Tab {
                    continue;
                }
                let (group, name) = match own.family() {
                    StaffFamily::Percussion => ("percussion", "perc5Line"),
                    _ => ("pitched", "stdNormal"),
                };
                let text = format!(
                    "<StaffTypeChange><StaffType group=\"{group}\"><name>{name}</name>\
                    <lines>{}</lines><lineDistance>{:.2}</lineDistance></StaffType>\
                    </StaffTypeChange>",
                    own.line_count(),
                    f64::from(own.spacing()) / 100.
                );
                out.add(staff, bar, &text);
            }
        }
        out.spaces(document);
        Ok(out)
    }
    /// Zusammengehaltene Takte als Sperre einer Zeile oder als einzelnes
    /// Umbruchverbot.
    fn rows(&mut self, document: &Document, mut opened: HashSet<usize>) {
        let count = document.scores[0].measures.len();
        opened.extend(place::wishes(document).into_keys());
        let kept: HashSet<usize> = place::kept(document).into_iter().collect();
        let mut from = 0;
        while from < count {
            let to = (from + 1..count)
                .take_while(|b| kept.contains(b))
                .last()
                .unwrap_or(from);
            if to > from && opened.contains(&from) && opened.contains(&(to + 1)) {
                let name = |bar: usize| format!("{0}_{0}", bar + 1);
                self.locks += &format!(
                    "<systemLock><startMeasure>{}</startMeasure><endMeasure>{}</endMeasure>\
                    </systemLock>",
                    name(from),
                    name(to)
                );
                for bar in [from, to] {
                    self.add(0, bar, &format!("<eid>{}</eid>", name(bar)));
                }
            } else {
                for bar in from..to {
                    self.add(
                        0,
                        bar,
                        "<LayoutBreak><subtype>nobreak</subtype></LayoutBreak>",
                    );
                }
            }
            from = to + 1;
        }
        if !self.locks.is_empty() {
            self.locks = format!("<SystemLocks>{}</SystemLocks>", self.locks);
        }
    }
    fn spaces(&mut self, document: &Document) {
        let score = &document.scores[0];
        let staves: Vec<_> = score.staves().map(Staff::id).collect();
        let mut upper: HashMap<usize, i32> = HashMap::new();
        for own in place::placements(document, &lens::Lens::default()) {
            let mut parts = own.part.split('/');
            let kind = parts.next().unwrap_or("");
            let bar = parts.next().and_then(|p| p.parse().ok());
            let Some(bar) = bar.and_then(|id| score.measure_index(id)) else {
                continue;
            };
            let staff = parts.next().and_then(|p| p.parse::<ObjectId>().ok());
            let staff = staff.and_then(|id| staves.iter().position(|s| *s == id));
            let name = match (kind, staff) {
                ("stretch", _) => {
                    let wide = 1. + f64::from(own.x) / 100.;
                    self.add(0, bar, &format!("<stretch>{wide}</stretch>"));
                    continue;
                }
                // Mehr Raum über dem System heißt dort Mindestraum darüber.
                ("spacer", _) => {
                    let size = upper.entry(bar).or_default();
                    *size = (*size).max(own.y + USUAL);
                    continue;
                }
                ("over", Some(0)) => {
                    let size = upper.entry(bar).or_default();
                    *size = (*size).max(own.y);
                    continue;
                }
                ("under", Some(_)) => "vspacerDown",
                ("exact", Some(_)) => "vspacerFixed",
                ("over", Some(_)) => "vspacerUp",
                _ => continue,
            };
            let size = f64::from(own.y) / 100.;
            let text = format!("<{name}>{size}</{name}>");
            self.add(staff.unwrap_or(0), bar, &text);
        }
        for (bar, size) in upper {
            let size = f64::from(size) / 100.;
            self.add(0, bar, &format!("<vspacerUp>{size}</vspacerUp>"));
        }
    }
    fn framed(&mut self, document: &Document, frame: &Frame) -> String {
        let size = f64::from(frame.size) / 100.;
        let mut inner = String::new();
        if !frame.text.is_empty() {
            let align = match frame.align {
                FrameAlign::Left => "left",
                FrameAlign::Right => "right",
                _ => "center",
            };
            inner += &format!(
                "<Text><style>frame</style><size>{}</size><align>{align},top</align>\
                <text>{}</text></Text>",
                f64::from(frame.scale) / 100. * POINTS,
                styled_text(&frame.text)
            );
        }
        let picture = frame.picture.and_then(|own| {
            let all = document.resources.iter();
            let resource = all.clone().find(|r| r.id() == own.resource)?;
            let content = resource.content.as_ref()?;
            let kind = std::path::Path::new(&content.name).extension();
            let kind = kind.map_or("png".into(), |k| k.to_string_lossy().to_lowercase());
            let name = format!("{}.{kind}", own.resource);
            let (_, wide, high) = frames::picture(&document.resources, frame)?;
            self.files.push((name.clone(), content.bytes.to_vec()));
            Some(format!(
                "<Image><path>{name}</path><linkPath></linkPath><size w=\"{:.3}\" h=\"{:.3}\"/>\
                </Image>",
                wide / velin_layout::SPACE,
                high / velin_layout::SPACE
            ))
        });
        let has_picture = picture.is_some();
        inner += &picture.unwrap_or_default();
        match frame.kind {
            FrameKind::Beside => format!("<HBox><width>{size}</width>{inner}</HBox>"),
            FrameKind::Grips => "<FBox><height>10</height></FBox>".into(),
            FrameKind::Text if !has_picture && !inner.is_empty() => {
                format!("<TBox>{inner}</TBox>")
            }
            _ => format!("<VBox><height>{size}</height>{inner}</VBox>"),
        }
    }
}
