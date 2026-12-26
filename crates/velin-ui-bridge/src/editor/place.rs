//! Ansichten: Papier, Notengröße, Umbrüche und frei verschobene Teile.
use super::lens::Lens;
use super::{Result, grip, id};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use velin_command::{
    CommandGroup, DocumentSession, EditCommand, SetFormCommand, SetMarksCommand, SetViewsCommand,
};
use velin_layout::Wrap;
use velin_model::{
    Document, FormLinkKind, ObjectId, Paper, PitchDisplay, Placement, Score, ScoreView, Style,
    StyleSetting, StyleValue, TimeAnchor, ViewBreak, ViewBreakKind, ViewKind, ViewSource,
    ViewStaff, VoiceMask,
};
use velin_time::Rational64;

#[derive(Deserialize)]
pub(super) struct Place {
    part: String,
    /// Versatz in Hundertsteln eines Linienabstands, null setzt zurück.
    x: Option<i32>,
    y: Option<i32>,
    /// Größe in Prozent. Allein genannt bleibt die Lage.
    size: Option<u16>,
    /// Im Auszug: `true` folgt wieder der Partitur, `false` behält die Lage.
    link: Option<bool>,
}
/// Gemeinsamer Stil mehrerer Ansichten. Ohne Namen gilt wieder ein eigener.
#[derive(Deserialize)]
pub(super) struct Shared {
    name: Option<String>,
    /// Auszug dieses Instruments, sonst die gezeigte Ansicht.
    part: Option<usize>,
}
/// Wunsch vor einem Takt: `line`, `page`, `keep` oder `free`.
#[derive(Deserialize)]
pub(super) struct Break {
    pub(super) bar: usize,
    pub(super) kind: String,
}
#[derive(Deserialize)]
pub(super) struct Paging {
    /// Name aus `PAPERS`.
    paper: Option<String>,
    /// Eigenes Format in Millimetern.
    mm: Option<[f64; 2]>,
    /// Notengröße in Prozent.
    size: Option<f64>,
    /// Seitenrand in Millimetern.
    margin: Option<f64>,
    /// Taktzahlen: 0 am Zeilenanfang, −1 nie, sonst alle so viele Takte.
    every: Option<i64>,
    /// 1 zeigt bei einem Tonartwechsel nur die neue Vorzeichnung.
    bare: Option<i64>,
    /// 0 verzichtet auf Warnzeichen an Sprüngen und Zeilenenden.
    ahead: Option<i64>,
    /// 1 blendet schweigende Instrumente je System aus.
    sparing: Option<i64>,
    /// 1 setzt alle Texte in Grotesk statt mit Serifen.
    face: Option<i64>,
    /// Stärke der Linien in Prozent.
    weight: Option<f64>,
    /// Äußerer Rand in Millimetern, sonst wie `margin`.
    outer: Option<f64>,
    /// 1 spiegelt die Ränder auf geraden Seiten.
    mirror: Option<i64>,
    /// Verteilung auf der Seite und ihre Obergrenze je Lücke.
    spread: Option<i64>,
    most: Option<f64>,
    /// Trenner zwischen Akkoladen: keiner, links oder beidseitig.
    divider: Option<i64>,
    #[serde(rename = "dividerSize")]
    divider_size: Option<f64>,
    /// 1 druckt je Zeilengruppe eine große Taktart.
    large: Option<i64>,
    /// Notenköpfe: rund, Formnoten oder Buchstaben.
    heads: Option<i64>,
    /// 1 zieht Taktstriche nur zwischen den Zeilen.
    walls: Option<i64>,
    /// 1 zeigt den Kolumnentitel auch auf der ersten Seite.
    #[serde(rename = "headFirst")]
    head_first: Option<i64>,
    /// Kolumnentitel ungerader und gerader Seiten: links, Mitte, rechts.
    odd: Option<[String; 3]>,
    even: Option<[String; 3]>,
    /// Abstand der Noten und die Luft zwischen den engsten in Prozent.
    density: Option<f64>,
    air: Option<f64>,
    /// Höchstzahl der Takte je Zeile, 0 nach Platz. `exact` macht daraus die
    /// genaue Zahl.
    bars: Option<i64>,
    exact: Option<i64>,
    /// 1 füllt alle Zeilen gleichmäßig.
    balance: Option<i64>,
    /// 1 lässt eine kurze letzte Zeile kurz.
    last: Option<i64>,
    /// Einzug der ersten Zeile in Millimetern.
    indent: Option<f64>,
    /// Abstände in Prozent: Systeme, Instrumente, Zeilen eines Instruments.
    #[serde(rename = "rowGap")]
    row_gap: Option<f64>,
    #[serde(rename = "staffGap")]
    staff_gap: Option<f64>,
    #[serde(rename = "handGap")]
    hand_gap: Option<f64>,
    /// Höchstzahl der Systeme je Seite, 0 nach Platz.
    rows: Option<i64>,
    /// Unterer Rand in Millimetern, sonst wie `margin`.
    foot: Option<f64>,
    /// Kopfraum der ersten und aller weiteren Seiten in Prozent.
    #[serde(rename = "firstGap")]
    first_gap: Option<f64>,
    #[serde(rename = "topGap")]
    top_gap: Option<f64>,
    /// Raum für Zeichen unter der letzten Zeile in Prozent.
    #[serde(rename = "tailGap")]
    tail_gap: Option<f64>,
    /// Alles, was Seiten füllt, beginnt mit den üblichen Werten.
    #[serde(default)]
    reset: bool,
    /// Gilt für die Auszüge aller Instrumente statt für die gezeigte Ansicht.
    #[serde(default)]
    all: bool,
}
/// Schreibweise der Akkordsymbole, sie gilt für Partitur und Auszüge.
pub(super) fn chords(doc: &Document) -> super::chords::Look {
    let own = master(doc).map(|i| resolved(doc, &doc.views[i]));
    let own = own.iter().flat_map(|v| &v.style_overrides);
    own.filter(|s| s.key == CHORDS)
        .find_map(|s| match &s.value {
            StyleValue::Text(text) => Some(super::chords::Look::read(text)),
            _ => None,
        })
        .unwrap_or_default()
}
pub(super) fn spell(session: &mut DocumentSession, look: super::chords::Look) -> Result<()> {
    let name = "Schreibweise der Akkorde";
    let value = StyleValue::Text(serde_json::to_string(&look)?);
    edit_styled(session, &Lens::default(), name, |view, styles| {
        let list = settings(view, styles);
        list.retain(|s| s.key != CHORDS);
        list.push(StyleSetting::new(CHORDS, value));
        Ok(())
    })
}
/// Ob ein Instrument auch schweigend sichtbar bleibt.
#[derive(Deserialize)]
pub(super) struct Keep {
    index: usize,
    on: bool,
    /// Stattdessen: ob Tempo und Systemtexte auch darüber stehen.
    #[serde(default)]
    above: bool,
    /// Stattdessen: ob seine Taktart ausgeblendet ist.
    #[serde(default)]
    meterless: bool,
}
/// Zählung ab einem Takt.
#[derive(Deserialize)]
pub(super) struct Count {
    bar: usize,
    /// Zählt dieser Takt mit?
    counted: Option<bool>,
    /// Neue Zahl dieses Takts, 0 setzt die Zählung wieder fort.
    from: Option<u32>,
}
/// Größte Notengröße, mit der ein System nichts mehr vermisst. `size` gilt
/// jetzt, `lowest` ist seine tiefste Linie und `short`, was ihm fehlt. Grobe
/// Stufen halten das Bild beim Schreiben ruhig.
pub(super) fn fitting(page: &Value, lowest: f64, short: f64) -> i64 {
    let number = |v: &Value| v.as_f64().unwrap_or(0.);
    let size = number(&page["size"]);
    let below = 84. * number(&page["tailGap"]) / 100.;
    let own = (lowest + below) * size / (lowest + short + below).max(1.);
    let step = if own < 40. { 2. } else { 5. };
    ((own / step).floor() * step).clamp(16., 400.) as i64
}
/// Papier mit diesen Maßen in Millimetern, auf zwei genau.
pub(super) fn paper(wide: f64, high: f64) -> Option<&'static str> {
    let near = |own: i64, mm: f64| (own as f64 / 10. - mm).abs() <= 2.;
    let own = PAPERS.iter().find(|p| near(p.1, wide) && near(p.2, high));
    own.map(|p| p.0)
}
/// Name, Breite und Höhe in Zehntelmillimetern.
const PAPERS: [(&str, i64, i64); 8] = [
    ("A4", 2100, 2970),
    ("A4 quer", 2970, 2100),
    ("A3", 2970, 4200),
    ("A3 quer", 4200, 2970),
    ("A5", 1480, 2100),
    ("Letter", 2159, 2794),
    ("Letter quer", 2794, 2159),
    ("B4", 2500, 3530),
];
/// So viele Zeilen stehen in voller Größe auf einer Seite.
const ROOMY: usize = 16;
pub(super) const SIZE: &str = "staff.size";
const MARGIN: &str = "page.margin";
const EVERY: &str = "number.every";
const BARE: &str = "key.bare";
const AHEAD: &str = "signs.ahead";
const SPARING: &str = "staves.sparing";
const FACE: &str = "text.face";
const WEIGHT: &str = "line.weight";
const OUTER: &str = "page.outer";
const MIRROR: &str = "page.mirror";
const SPREAD: &str = "page.spread";
const MOST: &str = "page.spread.most";
const DIVIDER: &str = "system.divider";
const DIVIDER_SIZE: &str = "system.divider.size";
const LARGE: &str = "meter.large";
const HEADS: &str = "note.heads";
const WALLS: &str = "bar.between";
/// Davor steht die Kennung eines Instruments ohne sichtbare Taktart.
const METERLESS: &str = "meter.hide/";
const CHORDS: &str = "chord.style";
const HEAD_FIRST: &str = "head.first";
const ODD: &str = "head.odd";
const EVEN: &str = "head.even";
pub(super) const DENSITY: &str = "note.density";
const AIR: &str = "note.air";
const BARS: &str = "row.bars";
const EXACT: &str = "row.bars.exact";
pub(super) const BALANCE: &str = "row.balance";
const LAST: &str = "row.last.short";
const INDENT: &str = "row.indent";
pub(super) const ROW_GAP: &str = "row.gap";
pub(super) const STAFF_GAP: &str = "staff.gap";
pub(super) const HAND_GAP: &str = "staff.gap.hands";
const ROWS: &str = "page.rows";
const FOOT: &str = "page.foot";
const FIRST_GAP: &str = "page.first";
pub(super) const TOP_GAP: &str = "page.top";
const TAIL_GAP: &str = "page.tail";
/// Was darüber entscheidet, wie viel auf eine Seite passt.
const FILLING: [&str; 18] = [
    SIZE, DENSITY, AIR, BARS, EXACT, BALANCE, LAST, INDENT, ROW_GAP, STAFF_GAP, HAND_GAP, ROWS,
    FOOT, FIRST_GAP, TOP_GAP, TAIL_GAP, SPREAD, MOST,
];
/// Davor steht die Kennung eines Instruments, das immer sichtbar bleibt.
const KEEP: &str = "staves.keep/";
/// Davor steht die Kennung eines Instruments mit eigenem Tempo darüber.
const ABOVE: &str = "marks.above/";
/// Was zur Besetzung gehört und nie in einen gemeinsamen Stil wandert.
fn personal(s: &StyleSetting) -> bool {
    s.key == SPARING
        || s.key.starts_with(KEEP)
        || s.key.starts_with(ABOVE)
        || s.key.starts_with(METERLESS)
}

/// Gezeigte Zeilen und Stimmen eines Auszugs.
fn staves(score: &Score, lens: &Lens) -> Vec<ViewStaff> {
    let voices = lens.voice(score).map(|v| VoiceMask::new(1 << v));
    let voices = voices.and_then(std::result::Result::ok);
    let voices = voices.unwrap_or(VoiceMask::ALL);
    let parts = lens.parts(score).into_iter();
    let own = parts.flat_map(|p| &score.instruments[p].staves);
    own.map(|s| ViewStaff {
        staff_id: s.id(),
        voices,
    })
    .collect()
}
fn master(doc: &Document) -> Option<usize> {
    let own = |v: &ScoreView| Some(v.id()) == doc.master_view;
    doc.views.iter().position(own)
}
/// Eigene Ansicht eines Auszugs oder die der Partitur.
fn find(doc: &Document, lens: &Lens) -> Option<usize> {
    let wanted = staves(&doc.scores[0], lens);
    if wanted.is_empty() {
        return master(doc);
    }
    doc.views.iter().position(|v| {
        v.kind == ViewKind::Excerpt && v.sources.len() == 1 && v.sources[0].staves == wanted
    })
}
/// Ohne eigene Ansicht gelten Papier und Größe der Partitur.
fn view<'a>(doc: &'a Document, lens: &Lens) -> Option<&'a ScoreView> {
    find(doc, lens).map(|i| &doc.views[i])
}
/// Neue Ansicht eines Auszugs. Sie beginnt mit dem Aussehen der Partitur.
fn excerpt(doc: &Document, lens: &Lens) -> Result<ScoreView> {
    let score = &doc.scores[0];
    let title = lens.title(score);
    if title.is_empty() {
        return Err("Diese Partitur hat keine Ansicht.".into());
    }
    let mut own = ScoreView::new(id()?, title, ViewKind::Excerpt, PitchDisplay::Written);
    let mut source = ViewSource::new(score.id());
    source.staves = staves(score, lens);
    own.sources.push(source);
    if let Some(base) = master(doc).map(|i| &doc.views[i]) {
        own.paper = base.paper.clone();
        own.style_base = base.style_base;
        own.style_overrides.clone_from(&base.style_overrides);
        // Die kleinen Noten einer großen Partitur galten hier bisher nicht.
        if shrunk(doc, lens) {
            own.style_overrides.retain(|s| s.key != SIZE);
        }
    }
    Ok(own)
}
/// Ob die Partitur viele Zeilen hat, dieser Auszug aber nicht.
fn shrunk(doc: &Document, lens: &Lens) -> bool {
    let shown = lens.staves(&doc.scores[0]).len();
    doc.scores[0].staves().count() > ROOMY && shown <= ROOMY
}
/// Die Auszüge aller Instrumente.
pub(super) fn every_part(score: &Score) -> Result<Vec<Lens>> {
    let all = 0..score.instruments.len();
    all.map(|part| Lens::of_part(score, part)).collect()
}
pub(super) fn edit(
    session: &mut DocumentSession,
    lens: &Lens,
    name: &'static str,
    change: impl FnOnce(&mut ScoreView) -> Result<()>,
) -> Result<()> {
    edit_styled(session, lens, name, |view, _| change(view))
}
/// Wie `edit`, dazu die gemeinsamen Stile des Stücks.
fn edit_styled(
    session: &mut DocumentSession,
    lens: &Lens,
    name: &'static str,
    change: impl FnOnce(&mut ScoreView, &mut Vec<Style>) -> Result<()>,
) -> Result<()> {
    let mut change = Some(change);
    edit_all(
        session,
        std::slice::from_ref(lens),
        name,
        |_, view, styles| change.take().map_or(Ok(()), |c| c(view, styles)),
    )
}
/// Dasselbe für mehrere Ansichten als ein Schritt.
fn edit_all(
    session: &mut DocumentSession,
    lenses: &[Lens],
    name: &'static str,
    mut change: impl FnMut(usize, &mut ScoreView, &mut Vec<Style>) -> Result<()>,
) -> Result<()> {
    let doc = session.document();
    let mut views = doc.views.clone();
    let mut styles = doc.styles.clone();
    for (i, lens) in lenses.iter().enumerate() {
        let at = if let Some(at) = find(doc, lens) {
            at
        } else {
            views.push(excerpt(doc, lens)?);
            views.len() - 1
        };
        change(i, &mut views[at], &mut styles)?;
    }
    if styles != doc.styles {
        let command = SetViewsCommand::new(name, views).with_styles(styles);
        session.execute(Box::new(command))?;
    } else if views != doc.views {
        session.execute(Box::new(SetViewsCommand::new(name, views)))?;
    }
    Ok(())
}
/// Vorgaben dort, wo sie für diese Ansicht gelten: im gemeinsamen Stil oder
/// in ihr selbst.
fn settings<'a>(view: &'a mut ScoreView, styles: &'a mut [Style]) -> &'a mut Vec<StyleSetting> {
    let base = view.style_base;
    match styles.iter_mut().find(|s| Some(s.id()) == base) {
        Some(style) => &mut style.settings,
        None => &mut view.style_overrides,
    }
}
/// Die Ansicht samt allem, was sie aus ihrem gemeinsamen Stil erbt.
fn resolved(doc: &Document, view: &ScoreView) -> ScoreView {
    let mut own = view.clone();
    let style = doc.styles.iter().find(|s| Some(s.id()) == view.style_base);
    for setting in style.into_iter().flat_map(|s| &s.settings) {
        if !own.style_overrides.iter().any(|s| s.key == setting.key) {
            own.style_overrides.push(setting.clone());
        }
    }
    own
}
/// Gibt einer Ansicht einen gemeinsamen Stil dieses Namens. Den ersten füllt
/// ihr eigener, danach gilt jede Änderung für alle, die ihn teilen.
pub(super) fn share(session: &mut DocumentSession, lens: &Lens, wish: &Shared) -> Result<()> {
    let of_part = wish
        .part
        .map(|part| Lens::of_part(&session.document().scores[0], part));
    let of_part = of_part.transpose()?;
    let lens = of_part.as_ref().unwrap_or(lens);
    let name = wish.name.as_deref().map(str::trim);
    if name.is_some_and(|n| n.is_empty() || n.chars().count() > 60) {
        return Err("Der Name eines Stils hat 1 bis 60 Zeichen.".into());
    }
    let fresh = id()?;
    edit_styled(session, lens, "Stil zuweisen", |view, styles| {
        let old = styles.iter().find(|s| Some(s.id()) == view.style_base);
        if old.map(|s| s.name.as_str()) == name {
            return Ok(());
        }
        // Zuerst wird der Stil zum eigenen, damit nichts springt.
        for setting in old.into_iter().flat_map(|s| s.settings.clone()) {
            if !view.style_overrides.iter().any(|s| s.key == setting.key) {
                view.style_overrides.push(setting);
            }
        }
        view.style_base = None;
        let Some(name) = name else { return Ok(()) };
        let known = styles.iter().find(|s| s.name == name).map(Style::id);
        if known.is_none() {
            let mut style = Style::new(fresh, name);
            let own = view.style_overrides.iter().filter(|s| !personal(s));
            style.settings.extend(own.cloned());
            styles.push(style);
        }
        view.style_overrides.retain(personal);
        view.style_base = Some(known.unwrap_or(fresh));
        Ok(())
    })
}
/// Lage eines Zeichens in der Partitur, der Auszüge folgen.
fn inherited<'a>(doc: &'a Document, lens: &Lens) -> &'a [Placement] {
    let base = master(doc).filter(|&i| find(doc, lens) != Some(i));
    base.map_or(&[], |i| &doc.views[i].placements)
}
/// Eigene Lagen und Abstände der gezeigten Ansicht.
pub(super) fn placements<'a>(doc: &'a Document, lens: &Lens) -> &'a [Placement] {
    view(doc, lens).map_or(&[], |v| &v.placements)
}
/// Alle Lagen der gezeigten Ansicht nach Namen.
pub(super) fn read(doc: &Document, lens: &Lens) -> Value {
    // Zeichen folgen im Auszug der Partitur, bis sie dort eine eigene haben.
    let base = inherited(doc, lens).iter();
    let base = base.filter(|p| p.part.starts_with("mark/"));
    let all = base.chain(placements(doc, lens));
    let place = |p: &Placement| match p.size {
        Some(size) => json!([p.x, p.y, size]),
        None => json!([p.x, p.y]),
    };
    all.map(|p| (p.part.clone(), place(p)))
        .collect::<Map<_, _>>()
        .into()
}
/// Zeichen, die in diesem Auszug nicht der Partitur folgen.
pub(super) fn unlinked(doc: &Document, lens: &Lens) -> Vec<String> {
    if master(doc) == find(doc, lens) {
        return Vec::new();
    }
    let own = placements(doc, lens).iter().map(|p| &p.part);
    own.filter(|p| p.starts_with("mark/")).cloned().collect()
}
pub(super) fn set(session: &mut DocumentSession, lens: &Lens, place: &Place) -> Result<()> {
    let far = |v: i32| v.unsigned_abs() > 100_000;
    if place.part.is_empty() || place.part.len() > 200 {
        return Err("Dieses Element lässt sich nicht verschieben.".into());
    }
    if place.x.is_some_and(far) || place.y.is_some_and(far) {
        return Err("Diese Lage ist zu weit entfernt.".into());
    }
    if place.size.is_some_and(|s| !(25..=400).contains(&s)) {
        return Err("Eine Größe liegt zwischen 25 und 400 %.".into());
    }
    let doc = session.document();
    let follows = place.part.starts_with("mark/") && master(doc) != find(doc, lens);
    let mut base = placements(doc, lens).iter().chain(
        inherited(doc, lens)
            .iter()
            .filter(|_| place.part.starts_with("mark/")),
    );
    let now = base.find(|p| p.part == place.part);
    let (mut x, mut y) = (place.x.unwrap_or(0), place.y.unwrap_or(0));
    let mut size = now.and_then(|p| p.size);
    if let Some(new) = place.size {
        size = Some(new).filter(|s| *s != 100);
        if place.x.is_none() && place.y.is_none() {
            (x, y) = now.map_or((0, 0), |p| (p.x, p.y));
        }
    }
    let name = match place.link.filter(|_| follows) {
        Some(true) => "Lage an die Partitur koppeln",
        Some(false) => {
            // Entkoppelt bleibt das Zeichen zunächst, wo es steht.
            (x, y) = now.map_or((0, 0), |p| (p.x, p.y));
            "Lage von der Partitur lösen"
        }
        None if place.size.is_some() => "Größe ändern",
        None => "Element verschieben",
    };
    if place.link.is_some() && !follows {
        return Err("Nur Zeichen eines Auszugs folgen der Partitur.".into());
    }
    edit(session, lens, name, |view| {
        let all = &mut view.placements;
        let new = Placement {
            size,
            ..Placement::new(place.part.clone(), x, y)
        };
        if follows {
            all.retain(|p| p.part != place.part);
            if place.link != Some(true) {
                all.push(new);
            }
            return Ok(());
        }
        let plain = (x, y, size) == (0, 0, None);
        match all.iter().position(|p| p.part == place.part) {
            Some(i) if plain => {
                all.remove(i);
            }
            Some(i) => all[i] = new,
            None if !plain => all.push(new),
            None => {}
        }
        Ok(())
    })
}
fn number(view: Option<&ScoreView>, key: &str, usual: i64) -> i64 {
    let own = view.and_then(|v| v.style_overrides.iter().find(|s| s.key == key));
    match own.map(|s| &s.value) {
        Some(StyleValue::Number(n)) if n.denominator() == 1 => n.numerator(),
        _ => usual,
    }
}
/// Dasselbe mit Nachkommastellen.
#[allow(clippy::cast_precision_loss)]
fn decimal(view: Option<&ScoreView>, key: &str, usual: f64) -> f64 {
    let own = view.and_then(|v| v.style_overrides.iter().find(|s| s.key == key));
    match own.map(|s| &s.value) {
        Some(StyleValue::Number(n)) => n.numerator() as f64 / n.denominator() as f64,
        _ => usual,
    }
}
/// Gespeichert werden Hundertstel.
fn hundredths(value: f64) -> Result<StyleValue> {
    let value = Rational64::new((value * 100.).round() as i64, 100)?;
    Ok(StyleValue::Number(value))
}
/// Ganze Zahlen gehen ohne Komma an das Fenster.
fn brief(value: f64) -> Value {
    if value.fract() == 0. {
        json!(value as i64)
    } else {
        json!(value)
    }
}
/// Eigener Kolumnentitel oder der übliche mit Titel und Seitenzahl.
fn heads(view: Option<&ScoreView>, key: &str, mirrored: bool) -> [String; 3] {
    let own = view.and_then(|v| v.style_overrides.iter().find(|s| s.key == key));
    let own = own.and_then(|s| match &s.value {
        StyleValue::Text(text) => serde_json::from_str(text).ok(),
        _ => None,
    });
    let usual = if key == EVEN && mirrored {
        ["{seite}", "{titel}", ""]
    } else {
        ["", "{titel}", "{seite}"]
    };
    own.unwrap_or_else(|| usual.map(String::from))
}
/// Maße der Seite in Einheiten der Zeichnung.
pub(super) struct Format {
    pub(super) page: velin_layout::Page,
    /// Rand gegenüber den üblichen 80 Einheiten.
    pub(super) shift: f64,
    /// Abstand der Taktzahlen, siehe `Paging`.
    pub(super) every: i64,
    /// Texte in Grotesk statt mit Serifen.
    pub(super) plain: bool,
    /// Art der Notenköpfe, siehe `heads::face`.
    pub(super) heads: i64,
    /// Taktstriche nur zwischen den Zeilen.
    pub(super) between: bool,
    /// Einzug der ersten Zeile.
    pub(super) indent: f64,
    /// Abstand zur nächsten Zeile desselben und eines anderen Instruments.
    pub(super) gaps: [f64; 2],
    /// Gewünschte Höchstzahl der Systeme je Seite.
    pub(super) rows: Option<usize>,
    pub(super) state: Value,
}
#[allow(clippy::cast_precision_loss)]
pub(super) fn format(doc: &Document, lens: &Lens) -> Format {
    let own = view(doc, lens).or(master(doc).map(|i| &doc.views[i]));
    let mut own = own.map(|v| resolved(doc, v));
    for &(key, value) in &lens.trial {
        let Some(view) = &mut own else { break };
        view.style_overrides.retain(|s| s.key != key);
        if let Ok(value) = hundredths(value) {
            view.style_overrides.push(StyleSetting::new(key, value));
        }
    }
    let own = own.as_ref();
    let base = own.and_then(|v| v.style_base);
    let used = |s: &&Style| doc.views.iter().any(|v| v.style_base == Some(s.id()));
    let styles = doc.styles.iter().filter(used);
    let paper = own.map_or_else(Paper::default, |v| v.paper.clone());
    // Viele Zeilen passen nur kleiner auf eine Seite. Auszüge daraus
    // bleiben in gewöhnlicher Größe, solange sie keine eigene haben.
    let shown = lens.staves(&doc.scores[0]).len();
    let usual = if shown > ROOMY {
        (100 * ROOMY / shown).max(50) as f64
    } else {
        100.
    };
    let tried = lens.trial.iter().any(|t| t.0 == SIZE);
    let size = match shrunk(doc, lens) && view(doc, lens).is_none() && !tried {
        true => usual,
        false => decimal(own, SIZE, usual).clamp(20., 400.),
    };
    let wished = size;
    let size = lens.fit.map_or(size, |fit| size.min(fit as f64));
    let margin = decimal(own, MARGIN, 15.).clamp(0., 80.);
    let every = number(own, EVERY, 0).clamp(-1, 100);
    let bare = number(own, BARE, 0) == 1;
    let face = number(own, FACE, 0).clamp(0, 1);
    let about = &doc.metadata;
    let subtitle = about.subtitle.as_deref().unwrap_or("");
    let score = &doc.scores[0];
    let single = lens.part(score).is_some() || score.instruments.len() == 1;
    let mm = |r: Rational64| r.numerator() as f64 / r.denominator() as f64;
    let (wide, high) = (mm(paper.width_mm), mm(paper.height_mm));
    // Die Größe der Noten bleibt in Einheiten gleich, die Seite ändert sich.
    let units = |mm: f64| mm * 1120. / 210. * 100. / size;
    let edge = units(margin);
    let width = lens.flow.map_or(units(wide), f64::from);
    let outer = decimal(own, OUTER, margin).clamp(0., 80.);
    let free = lens.flow.is_some() || lens.endless;
    let mirrored = number(own, MIRROR, 0) == 1;
    let far = units(outer);
    let foot = decimal(own, FOOT, margin).clamp(0., 100.);
    let part = |key, from, to| decimal(own, key, 100.).clamp(from, to) / 100.;
    let first = part(FIRST_GAP, 10., 1000.);
    let below = 84. * part(TAIL_GAP, 25., 1000.);
    let indent = decimal(own, INDENT, 0.).clamp(0., 150.);
    // Neben Rand und Namen bleibt immer Platz für etwas Musik.
    let names = super::ensemble::inset(score, lens)[0];
    let least = edge + names + 89. + 160.;
    let right = (width - far).max(480.).max(least);
    let page = velin_layout::Page {
        right,
        lowest: match lens.flow {
            Some(_) => 1e7,
            None => (units(high) - below - units(foot)).max(200.),
        },
        endless: lens.endless,
        bare,
        quiet: number(own, AHEAD, 1) == 0,
        large: number(own, LARGE, 0) == 1,
        // Neben dem Untertitel braucht der Name des Instruments eine eigene Zeile.
        head: if single && !subtitle.is_empty() {
            26.
        } else {
            0.
        } + (first - 1.) * velin_layout::FIRST,
        spread: if free {
            0
        } else {
            number(own, SPREAD, 1).clamp(0, 2) as u8
        },
        nearly: decimal(own, SPREAD, -1.) < 0.,
        most: decimal(own, MOST, 8.).clamp(0., 200.) * velin_layout::SPACE,
        density: part(DENSITY, 20., 1000.),
        air: part(AIR, 0., 1000.),
        bars: number(own, BARS, 0).clamp(0, 100) as usize,
        exact: number(own, EXACT, 0) == 1 && number(own, BARS, 0) > 0,
        balance: number(own, BALANCE, 0) == 1,
        ragged: number(own, LAST, 0) == 1,
        between: part(ROW_GAP, 5., 1000.),
        top: velin_layout::FIRST * part(TOP_GAP, 0., 1000.),
        below,
    };
    let rows = number(own, ROWS, 0).clamp(0, 100);
    let percent = |key| brief(decimal(own, key, 100.));
    let filling = json!({
        "density": percent(DENSITY), "air": percent(AIR), "bars": page.bars, "exact": u8::from(number(own, EXACT, 0) == 1),
        "balance": u8::from(page.balance), "last": u8::from(page.ragged), "indent": brief(indent),
        "rowGap": percent(ROW_GAP), "staffGap": percent(STAFF_GAP), "handGap": percent(HAND_GAP),
        "rows": rows, "foot": brief(foot), "firstGap": percent(FIRST_GAP), "topGap": percent(TOP_GAP), "tailGap": percent(TAIL_GAP),
    });
    let mut state = json!({
        "width": width, "height": units(high), "right": page.right, "mm": [wide, high],
        "paper": paper.name, "size": brief(size), "wish": brief(wished), "margin": brief(margin), "every": every, "bare": u8::from(bare),
        "ahead": number(own, AHEAD, 1).clamp(0, 1),
        "sparing": number(own, SPARING, 0), "face": face,
        "weight": brief(decimal(own, WEIGHT, 100.).clamp(10., 500.)),
        "left": edge, "outer": brief(outer), "mirror": u8::from(mirrored),
        // So weit rückt der Satzspiegel auf geraden Seiten nach rechts.
        "turn": if mirrored && !free { far - edge } else { 0. },
        "spread": number(own, SPREAD, 1).clamp(0, 2), "most": brief(decimal(own, MOST, 8.).clamp(0., 200.)),
        "divider": number(own, DIVIDER, 0).clamp(0, 2),
        "dividerSize": brief(decimal(own, DIVIDER_SIZE, 100.).clamp(10., 1000.)),
        "large": number(own, LARGE, 0).clamp(0, 1), "heads": number(own, HEADS, 0).clamp(0, 3),
        "chords": chords(doc),
        "walls": number(own, WALLS, 0).clamp(0, 1),
        "headFirst": number(own, HEAD_FIRST, 0).clamp(0, 1),
        "odd": heads(own, ODD, mirrored), "even": heads(own, EVEN, mirrored),
        "texts": [subtitle, about.lyricist, about.rights],
        "style": styles.clone().find(|s| Some(s.id()) == base).map(|s| &s.name),
        "styles": styles.map(|s| &s.name).collect::<Vec<_>>()
    });
    if let (Some(all), Value::Object(own)) = (state.as_object_mut(), filling) {
        all.extend(own);
    }
    Format {
        page,
        shift: edge - 80.,
        every,
        plain: face == 1,
        heads: number(own, HEADS, 0).clamp(0, 3),
        between: number(own, WALLS, 0) == 1,
        indent: units(indent).min(right - least),
        gaps: [
            104. * part(HAND_GAP, 10., 1000.),
            112. * part(STAFF_GAP, 10., 1000.),
        ],
        rows: usize::try_from(rows).ok().filter(|r| *r > 0),
        state,
    }
}
pub(super) fn paging(session: &mut DocumentSession, lens: &Lens, wish: &Paging) -> Result<()> {
    let lenses = match wish.all {
        true => every_part(&session.document().scores[0])?,
        false => vec![lens.clone()],
    };
    let name = match wish.all {
        true => "Layout aller Stimmen",
        false => "Seite einrichten",
    };
    edit_all(session, &lenses, name, |_, view, styles| {
        if wish.reset {
            settings(view, styles).retain(|s| !FILLING.contains(&s.key.as_str()));
        }
        if let Some(name) = &wish.paper {
            let known = PAPERS.iter().find(|p| p.0 == name);
            let (name, wide, high) = known.ok_or("Dieses Papierformat gibt es nicht.")?;
            let mm = |tenths| Rational64::new(tenths, 10);
            view.paper = Paper::new(*name, mm(*wide)?, mm(*high)?);
        }
        if let Some([wide, high]) = wish.mm {
            if ![wide, high].iter().all(|mm| (90. ..=1200.).contains(mm)) {
                return Err("Eine Seite misst 90 bis 1200 Millimeter.".into());
            }
            let mm = |mm: f64| Rational64::new((mm * 10.).round() as i64, 10);
            view.paper = Paper::new("Eigenes Format", mm(wide)?, mm(high)?);
        }
        #[allow(clippy::cast_precision_loss)]
        let whole = |n: i64| n as f64;
        let ranges = [
            (SIZE, wish.size, 20.0..=400.0),
            (MARGIN, wish.margin, 0.0..=80.0),
            (EVERY, wish.every.map(whole), -1.0..=100.0),
            (BARE, wish.bare.map(whole), 0.0..=1.0),
            (AHEAD, wish.ahead.map(whole), 0.0..=1.0),
            (SPARING, wish.sparing.map(whole), 0.0..=1.0),
            (FACE, wish.face.map(whole), 0.0..=1.0),
            (WEIGHT, wish.weight, 10.0..=500.0),
            (OUTER, wish.outer, 0.0..=80.0),
            (MIRROR, wish.mirror.map(whole), 0.0..=1.0),
            (SPREAD, wish.spread.map(whole), 0.0..=2.0),
            (MOST, wish.most, 0.0..=200.0),
            (DIVIDER, wish.divider.map(whole), 0.0..=2.0),
            (DIVIDER_SIZE, wish.divider_size, 10.0..=1000.0),
            (HEAD_FIRST, wish.head_first.map(whole), 0.0..=1.0),
            (LARGE, wish.large.map(whole), 0.0..=1.0),
            (HEADS, wish.heads.map(whole), 0.0..=3.0),
            (WALLS, wish.walls.map(whole), 0.0..=1.0),
            (DENSITY, wish.density, 20.0..=1000.0),
            (AIR, wish.air, 0.0..=1000.0),
            (BARS, wish.bars.map(whole), 0.0..=100.0),
            (EXACT, wish.exact.map(whole), 0.0..=1.0),
            (BALANCE, wish.balance.map(whole), 0.0..=1.0),
            (LAST, wish.last.map(whole), 0.0..=1.0),
            (INDENT, wish.indent, 0.0..=150.0),
            (ROW_GAP, wish.row_gap, 5.0..=1000.0),
            (STAFF_GAP, wish.staff_gap, 10.0..=1000.0),
            (HAND_GAP, wish.hand_gap, 10.0..=1000.0),
            (ROWS, wish.rows.map(whole), 0.0..=100.0),
            (FOOT, wish.foot, 0.0..=100.0),
            (FIRST_GAP, wish.first_gap, 10.0..=1000.0),
            (TOP_GAP, wish.top_gap, 0.0..=1000.0),
            (TAIL_GAP, wish.tail_gap, 25.0..=1000.0),
        ];
        for (key, texts) in [(ODD, &wish.odd), (EVEN, &wish.even)] {
            let Some(texts) = texts else { continue };
            if texts.iter().any(|t| t.chars().count() > 200) {
                return Err("Ein Kolumnentitel hat höchstens 200 Zeichen.".into());
            }
            let list = settings(view, styles);
            list.retain(|s| s.key != key);
            let one = Rational64::new(1, 1)?;
            let mirrored = list
                .iter()
                .any(|s| s.key == MIRROR && s.value == StyleValue::Number(one));
            if *texts != heads(None, key, mirrored) {
                let value = StyleValue::Text(serde_json::to_string(texts)?);
                list.push(StyleSetting::new(key, value));
            }
        }
        for (key, value, range) in ranges {
            let Some(value) = value else { continue };
            if !range.contains(&value) {
                let (from, to) = (range.start(), range.end());
                return Err(format!("Der Wert liegt zwischen {from} und {to}.").into());
            }
            let list = match key {
                SPARING => &mut view.style_overrides,
                _ => settings(view, styles),
            };
            list.retain(|s| s.key != key);
            list.push(StyleSetting::new(key, hundredths(value)?));
        }
        Ok(())
    })
}
/// Schreibt Werte in mehrere Ansichten, als ein Schritt.
pub(super) fn store(
    session: &mut DocumentSession,
    name: &'static str,
    all: &[(Lens, Vec<(&'static str, f64)>)],
) -> Result<()> {
    let lenses: Vec<_> = all.iter().map(|a| a.0.clone()).collect();
    edit_all(session, &lenses, name, |i, view, styles| {
        let list = settings(view, styles);
        for &(key, value) in &all[i].1 {
            list.retain(|s| s.key != key);
            list.push(StyleSetting::new(key, hundredths(value)?));
        }
        Ok(())
    })
}
/// Gibt den Auszügen dieser Instrumente das Aussehen der gezeigten Ansicht,
/// ohne Angabe allen. Umbrüche, Lagen und eigene Kolumnentitel bleiben.
pub(super) fn outfit(
    session: &mut DocumentSession,
    lens: &Lens,
    parts: Option<&[usize]>,
) -> Result<()> {
    let doc = session.document();
    let score = &doc.scores[0];
    let source = view(doc, lens).or(master(doc).map(|i| &doc.views[i]));
    let source = resolved(doc, source.ok_or("Diese Partitur hat keine Ansicht.")?);
    let lenses = match parts {
        None => every_part(score)?,
        Some(parts) => {
            let own = parts.iter().map(|&part| Lens::of_part(score, part));
            own.collect::<Result<_>>()?
        }
    };
    let from = source.id();
    edit_all(
        session,
        &lenses,
        "Layout für Stimmen",
        |_, view, styles| {
            if view.id() == from {
                return Ok(());
            }
            view.paper = source.paper.clone();
            let list = settings(view, styles);
            // Eigene Kolumnentitel sind Text dieser Stimme und bleiben.
            list.retain(|s| personal(s) || s.key == ODD || s.key == EVEN);
            let new = source.style_overrides.iter().filter(|s| !personal(s));
            let new: Vec<_> = new
                .filter(|s| list.iter().all(|own| own.key != s.key))
                .cloned()
                .collect();
            list.extend(new);
            Ok(())
        },
    )
}
/// Übernimmt Papier und Stil der Partitur einer anderen Datei. Umbrüche,
/// Lagen und sichtbare Instrumente gehören zur Musik und bleiben.
pub(super) fn adopt(session: &mut DocumentSession, lens: &Lens, other: &Document) -> Result<()> {
    let source = master(other).ok_or("Diese Datei hat keine Partituransicht.")?;
    let source = resolved(other, &other.views[source]);
    edit_styled(session, lens, "Stil übernehmen", |view, styles| {
        view.paper = source.paper.clone();
        let list = settings(view, styles);
        list.retain(personal);
        let new = source.style_overrides.iter().filter(|s| !personal(s));
        list.extend(new.cloned());
        Ok(())
    })
}
/// Ob schweigende Instrumente weichen, und welche immer bleiben.
pub(super) fn sparing(doc: &Document, lens: &Lens) -> (bool, Vec<ObjectId>) {
    let own = view(doc, lens);
    let keys = own.into_iter().flat_map(|v| &v.style_overrides);
    let kept: Vec<_> = keys.filter_map(|s| s.key.strip_prefix(KEEP)).collect();
    let parts = doc.scores[0].instruments.iter().map(|i| i.id());
    let kept = parts.filter(|id| kept.contains(&id.to_string().as_str()));
    (number(own, SPARING, 0) == 1, kept.collect())
}
/// Gemeinsamer Stil im Auszug eines Instruments.
pub(super) fn style<'a>(doc: &'a Document, part: &ObjectId) -> Option<&'a str> {
    let index = doc.scores[0]
        .instruments
        .iter()
        .position(|i| i.id() == *part)?;
    let lens = Lens::of_part(&doc.scores[0], index).ok()?;
    let base = view(doc, &lens)?.style_base?;
    let style = doc.styles.iter().find(|s| s.id() == base)?;
    Some(&style.name)
}
/// Instrumente, über denen Tempo und Systemtexte noch einmal stehen.
pub(super) fn above(doc: &Document) -> Vec<ObjectId> {
    listed(doc, ABOVE)
}
/// Instrumente, deren Taktart nicht gedruckt wird.
pub(super) fn meterless(doc: &Document) -> Vec<ObjectId> {
    listed(doc, METERLESS)
}
fn listed(doc: &Document, key: &str) -> Vec<ObjectId> {
    let own = master(doc).map(|i| &doc.views[i]);
    let keys = own.into_iter().flat_map(|v| &v.style_overrides);
    let kept: Vec<_> = keys.filter_map(|s| s.key.strip_prefix(key)).collect();
    let parts = doc.scores[0].instruments.iter().map(|i| i.id());
    parts
        .filter(|id| kept.contains(&id.to_string().as_str()))
        .collect()
}
pub(super) fn keep(session: &mut DocumentSession, wish: &Keep) -> Result<()> {
    let parts = &session.document().scores[0].instruments;
    let part = parts.get(wish.index);
    let id = part.ok_or("Dieses Instrument gibt es nicht.")?.id();
    let (key, name) = match (wish.above, wish.meterless) {
        (true, _) => (ABOVE, "Tempo über Instrument"),
        (_, true) => (METERLESS, "Taktart eines Instruments"),
        _ => (KEEP, "Instrument immer zeigen"),
    };
    let key = format!("{key}{id}");
    edit(session, &Lens::default(), name, |view| {
        view.style_overrides.retain(|s| s.key != key);
        if wish.on {
            let value = StyleValue::Number(Rational64::new(1, 1)?);
            view.style_overrides.push(StyleSetting::new(key, value));
        }
        Ok(())
    })
}
/// Zählt die Takte. Auftakte und ausgenommene Takte erhalten keine Zahl.
pub(super) fn count(score: &Score, bars: &mut [velin_layout::Bar]) {
    let mut next = 1;
    for (bar, measure) in bars.iter_mut().zip(&score.measures) {
        let rule = measure.numbering();
        let mut starts = score.sections.iter();
        if starts.any(|s| s.start_measure == measure.id() && s.restart_measure_numbering) {
            next = 1;
        }
        next = rule.restart.unwrap_or(next);
        bar.number = 0;
        if rule.counted && !measure.is_pickup() {
            bar.number = next;
            next += 1;
        }
    }
}
/// Wählt nach dem Umbruch, über welchen Takten ihre Zahl steht.
pub(super) fn numbers(score: &Score, every: i64, bars: &mut [velin_layout::Bar]) {
    for (bar, measure) in bars.iter_mut().zip(&score.measures) {
        let due = match every {
            0 => bar.first,
            n if n > 0 => i64::from(bar.number) % n == 0,
            _ => false,
        };
        let open = bar.number > 0 && bar.block != 0;
        bar.numbered = due && open && measure.numbering().displayed;
    }
}
/// Nimmt einen Takt von der Zählung aus oder beginnt sie neu.
pub(super) fn recount(session: &mut DocumentSession, wish: &Count) -> Result<()> {
    let score = &session.document().scores[0];
    let mut measure = score
        .measures
        .get(wish.bar)
        .ok_or("Der Takt fehlt.")?
        .clone();
    let mut rule = measure.numbering();
    rule.counted = wish.counted.unwrap_or(rule.counted);
    if let Some(from) = wish.from {
        if from > 9999 {
            return Err("Die Zählung beginnt bei 1 bis 9999.".into());
        }
        rule.restart = (from > 0).then_some(from);
    }
    if rule != measure.numbering() {
        measure.set_numbering(rule);
        let command = velin_command::SetMeasuresCommand::new(score.id(), vec![measure]);
        session.execute(Box::new(command))?;
    }
    Ok(())
}
/// Trägt die Wünsche der Ansicht in die Takte ein.
pub(super) fn wrap(doc: &Document, lens: &Lens, bars: &mut [velin_layout::Bar]) {
    // Fließend zählt nur die Breite des Fensters.
    if lens.flow.is_some() {
        return;
    }
    for wish in view(doc, lens).into_iter().flat_map(|v| &v.local_breaks) {
        let TimeAnchor::Measure { measure_id, .. } = wish.anchor else {
            continue;
        };
        if let Some(bar) = doc.scores[0].measure_index(measure_id) {
            bars[bar].wrap = match wish.kind {
                ViewBreakKind::Line => Wrap::Line,
                ViewBreakKind::Page => Wrap::Page,
                ViewBreakKind::Keep => Wrap::Keep,
            };
        }
    }
}
/// Umbrüche der Partitur nach ihrem Takt, ohne gesperrte Zeilen.
pub(super) fn wishes(doc: &Document) -> std::collections::HashMap<usize, ViewBreakKind> {
    let view = master(doc).map(|i| &doc.views[i]);
    let all = view.into_iter().flat_map(|v| &v.local_breaks);
    let bars = all
        .filter(|b| b.kind != ViewBreakKind::Keep)
        .filter_map(|b| {
            let bar = doc.scores[0].measure_index(b.anchor.measure_id()?)?;
            Some((bar, b.kind))
        });
    bars.collect()
}
/// Takte, die in der Partitur bei ihrem Vorgänger bleiben.
pub(super) fn kept(doc: &Document) -> Vec<usize> {
    let view = master(doc).map(|i| &doc.views[i]);
    let all = view.into_iter().flat_map(|v| &v.local_breaks);
    let all = all.filter(|b| b.kind == ViewBreakKind::Keep);
    all.filter_map(|b| doc.scores[0].measure_index(b.anchor.measure_id()?))
        .collect()
}
/// Takte, vor denen die Ansicht einen Umbruch wünscht.
pub(super) fn broken(doc: &Document, lens: &Lens) -> Vec<usize> {
    let all = view(doc, lens).into_iter().flat_map(|v| &v.local_breaks);
    let bars = all.filter_map(|b| doc.scores[0].measure_index(b.anchor.measure_id()?));
    bars.collect()
}
/// Setzt Wünsche vor Takten. Der erste Takt beginnt immer eine Zeile.
pub(super) fn breaks(session: &mut DocumentSession, lens: &Lens, wishes: &[Break]) -> Result<()> {
    let measures = &session.document().scores[0].measures;
    let mut list = Vec::new();
    for wish in wishes.iter().filter(|w| w.bar > 0) {
        let measure = measures.get(wish.bar).ok_or("Der Takt fehlt.")?.id();
        let kind = match wish.kind.as_str() {
            "line" => Some(ViewBreakKind::Line),
            "page" => Some(ViewBreakKind::Page),
            "keep" => Some(ViewBreakKind::Keep),
            "free" => None,
            _ => return Err("Diesen Umbruch gibt es nicht.".into()),
        };
        list.push((
            id()?,
            TimeAnchor::measure_offset(measure, Rational64::ZERO),
            kind,
        ));
    }
    edit(session, lens, "Umbruch ändern", |view| {
        for (id, anchor, kind) in list {
            let old = view.local_breaks.iter().position(|b| b.anchor == anchor);
            match (old, kind) {
                (Some(i), Some(kind)) => view.local_breaks[i].kind = kind,
                (Some(i), None) => {
                    view.local_breaks.remove(i);
                }
                (None, Some(kind)) => view.local_breaks.push(ViewBreak::new(id, anchor, kind)),
                (None, None) => {}
            }
        }
        Ok(())
    })
}
/// Ergänzt einen Befehl, damit keine Ansicht auf Entferntes verweist.
pub(super) fn cleaned(
    doc: &Document,
    command: Box<dyn EditCommand>,
    gone: &[ObjectId],
) -> Result<Box<dyn EditCommand>> {
    let mut views = doc.views.clone();
    for view in &mut views {
        let lost = |b: &ViewBreak| b.anchor.measure_id().is_some_and(|m| gone.contains(&m));
        view.local_breaks.retain(|b| !lost(b));
    }
    views.retain(|v| {
        let mut staves = v.sources.iter().flat_map(|s| &s.staves);
        v.kind == ViewKind::Master || !staves.any(|s| gone.contains(&s.staff_id))
    });
    let info = command.metadata();
    let mut steps: Vec<Box<dyn EditCommand>> = Vec::new();
    if views != doc.views {
        steps.push(Box::new(SetViewsCommand::new("Ansichten anpassen", views)));
    }
    if let Some(moved) = super::frames::moved(doc, gone) {
        steps.push(Box::new(moved));
    }
    if steps.is_empty() {
        return Ok(command);
    }
    steps.push(command);
    Ok(Box::new(CommandGroup::new(info, steps)?))
}
/// Entfernt ein Zeichen, einen Text, eine Klammer oder einen Sprung.
pub(super) fn discard(session: &mut DocumentSession, id: &str) -> Result<()> {
    if super::frames::discard(session, id)? || super::switch::discard(session, id)? {
        return Ok(());
    }
    let score = &session.document().scores[0];
    let mut marks = score.marks.clone();
    let own = score.marks.iter().find(|m| m.id().to_string() == id);
    marks.retain(|m| m.id().to_string() != id && !own.is_some_and(|o| grip::belongs(m, o)));
    if marks.len() < score.marks.len() {
        let command = SetMarksCommand::new(score.id(), marks);
        session.execute(Box::new(command))?;
        return Ok(());
    }
    let mut links = score.form_links.clone();
    links.retain(|l| l.kind == FormLinkKind::Repeat || l.id().to_string() != id);
    if links.len() == score.form_links.len() {
        return Err("Dieses Element lässt sich verschieben, aber nicht löschen.".into());
    }
    let command = SetFormCommand::new(score.id(), links);
    session.execute(Box::new(command))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::editor::Editor;
    use serde_json::{Value, json};

    fn ok(e: &mut Editor, command: Value) -> Value {
        let reply = e.request(command.to_string().as_bytes());
        assert!(reply.get("error").is_none(), "{command}: {reply}");
        reply
    }
    #[test]
    fn parts_move_return_and_survive_saving() {
        let mut e = Editor::new().unwrap();
        let ensemble = ["flute", "violoncello"];
        ok(
            &mut e,
            json!({"op":"create","count":4,"meter":"4/4","title":"Lage","ensemble":ensemble}),
        );
        let place = |part: &str, x: i32, y: i32| json!({"op":"place","part":part,"x":x,"y":y});
        assert_eq!(ok(&mut e, json!({"op":"state"}))["placements"], json!({}));
        let state = ok(&mut e, place("title", -250, 40));
        assert_eq!(state["placements"], json!({"title":[-250,40]}));
        // Ein Auszug beginnt mit eigenen Lagen.
        let own = ok(&mut e, json!({"op":"lens","part":1}));
        assert_eq!(own["placements"], json!({}));
        ok(&mut e, place("title", 7, 0));
        let whole = ok(&mut e, json!({"op":"lens","part":null}));
        assert_eq!(whole["placements"], json!({"title":[-250,40]}));
        ok(&mut e, json!({"op":"undo"}));
        ok(&mut e, place("clef/a/b", 3, 3));

        let name = format!("velin-lage-{}.velin", std::process::id());
        let path = std::env::temp_dir().join(name);
        ok(&mut e, json!({"op":"save","path":path}));
        let mut other = Editor::new().unwrap();
        let opened = ok(&mut other, json!({"op":"open","path":path}));
        std::fs::remove_file(&path).unwrap();
        let expected = json!({"title":[-250,40],"clef/a/b":[3,3]});
        assert_eq!(opened["placements"], expected);

        // Null führt zurück und hinterlässt keinen Eintrag.
        let home = ok(&mut e, place("title", 0, 0));
        assert_eq!(home["placements"], json!({"clef/a/b":[3,3]}));
        let revision = home["undo"].clone();
        assert_eq!(ok(&mut e, place("title", 0, 0))["undo"], revision);
        for bad in [place("", 1, 1), place("title", 200_000, 0)] {
            assert!(e.request(bad.to_string().as_bytes())["error"].is_string());
        }
    }
    fn rows(state: &Value) -> Vec<u64> {
        let bars = state["bars"].as_array().unwrap().iter();
        bars.map(|b| b["row"].as_u64().unwrap()).collect()
    }
    #[test]
    fn breaks_hold_rows_and_follow_their_bar() {
        let mut e = Editor::new().unwrap();
        let ensemble = ["flute", "violoncello"];
        let state = ok(
            &mut e,
            json!({"op":"create","count":12,"meter":"4/4","title":"Lage","ensemble":ensemble}),
        );
        // Leere Takte stehen zu sechst.
        assert_eq!(rows(&state), [0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1]);
        ok(&mut e, json!({"op":"lens","part":0,"single":true}));
        ok(&mut e, json!({"op":"paging","bars":4}));
        ok(&mut e, json!({"op":"lens","part":null}));
        let state = ok(&mut e, json!({"op":"paging","bars":4}));
        assert_eq!(rows(&state), [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2]);
        let wish = |bar: usize, kind: &str| json!({"op":"breaks","list":[{"bar":bar,"kind":kind}]});
        let state = ok(&mut e, wish(2, "line"));
        assert_eq!(rows(&state), [0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3]);
        assert_eq!(state["bars"][2]["wrap"], "line");
        let state = ok(&mut e, wish(6, "keep"));
        assert_eq!(rows(&state)[..7], [0, 0, 1, 1, 1, 1, 1]);
        let state = ok(&mut e, wish(7, "page"));
        assert_eq!(state["systems"][2][0], 1);
        // Der Auszug bricht unabhängig um.
        let part = ok(&mut e, json!({"op":"lens","part":0,"single":true}));
        assert_eq!(rows(&part)[..5], [0, 0, 0, 0, 1]);
        ok(&mut e, wish(3, "line"));
        let whole = ok(&mut e, json!({"op":"lens","part":null}));
        assert_eq!(rows(&whole)[..4], [0, 0, 1, 1]);
        // Ein eingefügter Takt schiebt den Umbruch mit, ein entfernter löscht ihn.
        let more = ok(&mut e, json!({"op":"extend","after":0,"count":1}));
        assert_eq!(more["bars"][3]["wrap"], "line");
        let less = ok(&mut e, json!({"op":"removebar","bar":3}));
        assert!(
            less["bars"]
                .as_array()
                .unwrap()
                .iter()
                .all(|b| b["wrap"] != "line")
        );
        ok(&mut e, json!({"op":"ensemble","action":"remove","index":0}));
        let back = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(back["frame"]["staves"].as_array().unwrap().len(), 2);
        let part = ok(&mut e, json!({"op":"lens","part":0,"single":true}));
        assert_eq!(part["bars"][3]["wrap"], "line");
    }
    #[test]
    fn paper_and_size_change_the_room() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"create","count":48,"meter":"4/4","title":"Blatt"}),
        );
        let state = ok(&mut e, json!({"op":"state"}));
        assert_eq!(state["frame"]["page"]["right"], 1040.0);
        assert_eq!(state["bars"][5]["right"], 1040.0);
        let pages = |s: &Value| s["systems"].as_array().unwrap().last().unwrap()[0].clone();
        assert_eq!(pages(&state), 1);
        let small = ok(&mut e, json!({"op":"paging","size":80}));
        assert_eq!(rows(&small)[7..9], [0, 1]);
        let right = small["bars"][7]["right"].as_f64().unwrap();
        assert!((right - 1300.).abs() < 0.01, "{right}");
        let wide = ok(&mut e, json!({"op":"paging","paper":"A4 quer","size":100}));
        assert_eq!(rows(&wide)[9..11], [0, 1]);
        let right = wide["bars"][9]["right"].as_f64().unwrap();
        assert!(
            (right - (297. * 1120. / 210. - 80.)).abs() < 0.01,
            "{right}"
        );
        assert_eq!(pages(&wide), 1);
        for bad in [
            json!({"op":"paging","size":10}),
            json!({"op":"paging","paper":"A9"}),
        ] {
            assert!(e.request(bad.to_string().as_bytes())["error"].is_string());
        }
        let back = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(back["frame"]["page"]["size"], 80);
    }
    #[test]
    fn marks_disappear_by_their_id() {
        let mut e = Editor::new().unwrap();
        ok(
            &mut e,
            json!({"op":"expression","staff":0,"slot":0,"text":"mf"}),
        );
        let state = ok(
            &mut e,
            json!({"op":"text","kind":"text","staff":0,"slot":0,"text":"dolce"}),
        );
        let marks = state["marks"].as_array().unwrap();
        assert_eq!(marks.len(), 2);
        let id = |m: &Value| m["id"].as_str().unwrap().to_owned();
        assert_ne!(id(&marks[0]), id(&marks[1]));
        let gone = marks.iter().find(|m| m["value"] == "mf").unwrap();
        let left = ok(&mut e, json!({"op":"remove","id":id(gone)}));
        assert_eq!(left["marks"].as_array().unwrap().len(), 1);
        assert_eq!(left["marks"][0]["value"], "dolce");
        assert!(e.request(br#"{"op":"remove","id":"x"}"#)["error"].is_string());
        let back = ok(&mut e, json!({"op":"undo"}));
        assert_eq!(back["marks"].as_array().unwrap().len(), 2);
    }
}
