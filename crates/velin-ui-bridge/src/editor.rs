//! First editable piano view. All mutations use the shared command session.
mod ahead;
mod arrange;
mod banks;
mod bars;
mod beams;
mod block;
mod braille;
mod chords;
mod clean;
mod clefs;
mod compare;
mod ensemble;
mod expression;
mod figures;
mod files;
mod fonts;
#[cfg(test)]
#[path = "editor/foreign.rs"]
mod foreign_tests;
mod form;
mod frames;
mod fret;
mod grace;
mod gradual;
mod grip;
mod guitar;
mod harp;
mod heads;
mod held;
mod key;
mod kit;
mod labels;
mod lens;
mod lily;
mod lines;
mod links;
mod loan;
mod look;
mod lyrics;
#[cfg(test)]
mod matrix;
mod mei;
mod mensural;
mod meter;
mod midi;
mod mixer;
mod muse;
mod musicxml;
mod near;
mod notes;
mod phrase;
mod pictures;
mod place;
mod practice;
mod range;
mod recording;
mod recovery;
mod repeats;
mod rests;
mod rich;
mod rules;
mod saving;
mod signs;
mod sounds;
mod spaces;
mod spans;
mod spread;
mod squeeze;
#[cfg(test)]
mod strings_tests;
mod strokes;
mod switch;
mod symbols;
mod texts;
mod time;
mod transport;
mod transpose;
mod view;
mod wedges;
use serde::Deserialize;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;
use transport::Transport;
use velin_command::DocumentSession;
use velin_model::*;
use velin_notation::Concert;
use velin_time::Rational64;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const STEPS: [PitchStep; 7] = [
    PitchStep::C,
    PitchStep::D,
    PitchStep::E,
    PitchStep::F,
    PitchStep::G,
    PitchStep::A,
    PitchStep::B,
];
fn id() -> Result<ObjectId> {
    Ok(ObjectId::new_v4()?)
}
fn written_height(pitch: WrittenPitch) -> i32 {
    (i32::from(pitch.octave()) - 4) * 7 + pitch.step() as i32
}
/// Höhe eines Kopfes, wie ihn die klingende Partitur zeigt.
fn height(concert: Concert, head: &NoteHead) -> i32 {
    written_height(shown(concert, head))
}
fn shown(concert: Concert, head: &NoteHead) -> WrittenPitch {
    concert.show(head.written).unwrap_or(head.written)
}
fn spell(height: i8, alter: i8) -> Result<WrittenPitch> {
    if !(-21..=21).contains(&height) {
        return Err("Ton außerhalb des Bereichs".into());
    }
    if !(-2..=2).contains(&alter) {
        return Err("Ungültiges Vorzeichen".into());
    }
    Ok(WrittenPitch::new(
        STEPS[height.rem_euclid(7) as usize],
        4 + height.div_euclid(7),
        Rational64::new(i64::from(alter), 1)?,
    ))
}
const MAX_BARS: usize = 1000;
#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase")]
enum Request {
    State,
    /// Die Zwischenablage als Text für andere Fenster und Programme.
    Lend,
    /// Übernimmt, was `Lend` anderswo geschrieben hat.
    Adopt {
        text: String,
    },
    Copy {
        #[serde(flatten)]
        lane: Lane,
        slot: usize,
        last: usize,
    },
    Paste {
        #[serde(flatten)]
        lane: Lane,
        slot: usize,
        #[serde(default)]
        scale: i8,
    },
    /// Vereint die Zwischenablage mit dem, was an der Stelle schon steht.
    Merge {
        #[serde(flatten)]
        lane: Lane,
        slot: usize,
    },
    Repeat {
        #[serde(flatten)]
        lane: Lane,
        slot: usize,
        last: usize,
    },
    Key(key::Params),
    Transpose(transpose::Params),
    Cut(range::Cut),
    Shift(range::Shift),
    /// Aussehen der gewählten Noten.
    Look(look::Change),
    /// Werkzeuge für die gewählte Phrase.
    Phrase(phrase::Phrase),
    /// Schneidet einen Zeitraum heraus, das Folgende rückt vor.
    Trim(time::Trim),
    /// Setzt die Zwischenablage an die Stelle einer gleich langen Phrase, die
    /// dafür in die Zwischenablage kommt.
    Trade {
        #[serde(flatten)]
        lane: Lane,
        slot: usize,
        last: usize,
    },
    Create {
        count: usize,
        meter: String,
        title: String,
        #[serde(default)]
        key: String,
        /// Kennungen der Instrumente, ohne Angabe ein Klavier.
        #[serde(default)]
        ensemble: Vec<String>,
        /// Datei einer eigenen Vorlage, sie bestimmt dann die Besetzung.
        #[serde(default)]
        template: Option<PathBuf>,
        #[serde(default)]
        author: String,
        /// Länge des Auftakts wie `1/4`, leer ohne.
        #[serde(default)]
        pickup: String,
        /// Tempo in Schlägen je Minute, leer ohne Angabe.
        #[serde(default)]
        tempo: String,
        /// Schreibweise der Akkordsymbole, wie zuletzt gewählt.
        #[serde(default)]
        chords: Option<chords::Wish>,
    },
    /// Verteilt eine Zeile oder fasst mehrere zusammen.
    Arrange(arrange::Arrange),
    /// Rahmen für Raum, Text oder ein Bild.
    Frame(frames::Change),
    /// Ein Satz mit eigenem Titel.
    Movement(frames::Movement),
    /// Ein Bild an einer Note.
    Pin(frames::Pin),
    /// Bilder des Stücks und der Palette im genannten Ordner.
    Pictures {
        path: Option<PathBuf>,
    },
    /// Legt ein Bild mit seiner Breite in die Palette.
    Palette {
        picture: String,
        width: i32,
        path: PathBuf,
    },
    /// Wechselt zwischen Partitur und Auszug, klingend und geschrieben.
    Lens(lens::Look),
    /// Ansichten, die als Nächstes kommen dürften.
    Foresee {
        views: Vec<lens::Look>,
    },
    /// Holt eine davon ab, sobald sie steht.
    Foreseen,
    /// Ändert die Besetzung.
    Ensemble(ensemble::Change),
    /// Liste der Instrumente im Stück.
    Instruments,
    /// Suche im Instrumentenkatalog.
    Catalog {
        #[serde(default)]
        text: String,
    },
    Extend {
        after: usize,
        count: usize,
        /// Setzt die Takte vor den genannten statt dahinter.
        #[serde(default)]
        before: bool,
    },
    Removebar {
        bar: usize,
        /// Letzter Takt, sonst nur der eine.
        last: Option<usize>,
        /// Nimmt auch Takte mit Noten und Zeichen weg.
        #[serde(default)]
        full: bool,
    },
    Meter {
        text: String,
        #[serde(flatten)]
        wanted: meter::Wanted,
    },
    Credits {
        title: String,
        author: String,
    },
    /// Kopiert, leert oder setzt einen Bereich über mehrere Zeilen.
    Block(block::Block),
    /// Merkt sich Zeichen nach ihren Kennungen.
    Lift {
        #[serde(default)]
        ids: Vec<String>,
        #[serde(default)]
        graces: Vec<loan::Small>,
    },
    /// Setzt die gemerkten Zeichen an eine andere Stelle.
    Stick(loan::Stick),
    /// Dieselbe Änderung an vielen Stellen, als ein Schritt.
    Each {
        list: Vec<Value>,
    },
    /// Wie `each`, aber was an einer Stelle nicht passt, bleibt dort weg.
    Spread {
        list: Vec<Value>,
    },
    /// Alle Werkangaben samt eigenen Feldern, zum Lesen und Ändern.
    About,
    Details(files::Details),
    /// Frühere Fassungen der offenen Datei, und eine davon zurückholen.
    Versions,
    Restore {
        index: usize,
    },
    /// Sichert die Besetzung ohne Noten als Vorlage.
    Template {
        path: PathBuf,
        /// Mit allen Noten.
        #[serde(default)]
        music: bool,
    },
    /// Hält den Stand für einen Export fest. Die Partitur bleibt unberührt.
    Twin {
        path: PathBuf,
    },
    /// Vorlagen eines Ordners.
    Templates {
        path: PathBuf,
    },
    /// Papier und Stil einer anderen Partitur.
    Style {
        path: PathBuf,
    },
    /// Versetzt einen Teil der Seite gegenüber seiner gesetzten Lage.
    Place(place::Place),
    /// Wünsche für Zeilen und Seiten.
    Breaks {
        list: Vec<place::Break>,
    },
    /// Hält alle Zeilen der gezeigten Ansicht fest oder gibt sie frei.
    Lock {
        on: bool,
    },
    /// Papier, Notengröße und Rand.
    Paging(Box<place::Paging>),
    /// Aussehen der gezeigten Ansicht für diese Auszüge, ohne Angabe alle.
    Outfit {
        parts: Option<Vec<usize>>,
    },
    /// Bringt die Ansicht auf weniger Seiten.
    Squeeze(squeeze::Wish),
    /// Seitenzahl der Partitur und aller Auszüge.
    Sheets,
    /// Schreibweise der Akkordsymbole.
    Chords(chords::Wish),
    /// Eigener Raum vor einer Note, in Takten oder über einem System.
    Room(spaces::Room),
    /// Zeigt ein Instrument auch in Systemen, in denen es schweigt.
    Keep(place::Keep),
    /// Bogen über Zeilen und Stimmen hinweg.
    Span(signs::Span),
    /// Tiefster und höchster Ton je Instrument.
    Ambitus {
        #[serde(default)]
        from: usize,
        to: Option<usize>,
    },
    /// Geschriebene Stelle, die nach so vielen Sekunden klingt.
    Moment {
        seconds: f64,
    },
    /// Versetzt das Ende eines Bogens.
    Bow(signs::Bow),
    /// Gabel oder Bogen umkehren.
    Turn(signs::Turn),
    /// Gemeinsamer Stil mehrerer Auszüge.
    Share(place::Shared),
    /// Zählung ab einem Takt.
    Count(place::Count),
    /// Bild oder Länge einer Gabel.
    Wedge(wedges::Change),
    Dynamic(wedges::Level),
    /// Ob Dynamik für Instrument, Zeile oder Stimme gilt.
    Reach(wedges::Reached),
    /// Worte, Zieltempo oder Länge eines Tempoverlaufs.
    Gradual(gradual::Change),
    /// Enden einer Pedal-, Oktav- oder freien Linie.
    Ends(spans::Drag),
    Volta(form::Stretch),
    /// Texte, Enden oder Länge einer freien Linie.
    Line(lines::Change),
    /// Alle benannten Zeichen der Musikschrift.
    Symbols,
    /// Löscht ein Zeichen nach seiner Kennung.
    Remove {
        id: String,
    },
    Expression {
        end: Option<usize>,
        /// Nur dieser Ton eines Akkords, wo ein Zeichen einzelne Töne betrifft.
        #[serde(default, flatten)]
        only: guitar::Only,
        #[serde(flatten)]
        lane: Lane,
        slot: usize,
        text: String,
    },
    /// Setzt oder entfernt Akkordsymbole, Texte und Probenmarken.
    Text(texts::Text),
    /// Verteilt Silben auf die Noten einer Stimme.
    Lyrics(lyrics::Lyrics),
    /// Partitur in Musikbraille als BRF-Datei.
    Brf(braille::Export),
    /// Braillezellen der gewählten Takte.
    Braille(braille::Look),
    /// Liedtext einer Stimme in der Schreibweise von LilyPond.
    Lilypond(lyrics::Export),
    /// Setzt Wiederholungen, Klammern und Sprünge.
    Form(form::Change),
    /// Folgt beim Hören der Form oder spielt jeden Takt einmal.
    Repeats {
        on: bool,
    },
    /// Fremde Instrumente je Kanalzug oder die Einstellungen eines Zugs.
    Voices {
        strip: Option<usize>,
        /// Platz in der Effektkette, ohne Angabe das Instrument.
        place: Option<usize>,
    },
    /// Klänge einer SoundFont-Datei zur Auswahl.
    Soundfont {
        path: PathBuf,
    },
    /// Setzt das Instrument eines Kanalzugs.
    Voice(mixer::Voice),
    /// Spielt mit aufgenommenen Klängen, wo es sie gibt.
    Recorded {
        on: bool,
    },
    /// Ändert eine einzelne kleine Note.
    Grace(grace::Touch),
    /// Bewegt eine Pause.
    Rest(look::Rested),
    /// Verschiebt um einen Halbton.
    Nudge(notes::Nudge),
    /// Schreibt denselben Klang mit einem anderen Tonnamen.
    Respell(notes::Nudge),
    /// Setzt Schläge eines Schlagwerksets.
    Strike(kit::Strike),
    /// Ändert Schläge und Pads eines Sets.
    Kit(kit::Change),
    /// Setzt gemeinsam gespielte MIDI-Tasten als Akkord ein.
    Enter(notes::Enter),
    /// Diese Tasten oder dieses Akkordsymbol erklingen beim nächsten Vorhören.
    Audition {
        #[serde(default)]
        midi: Vec<u8>,
        #[serde(default)]
        chord: String,
        /// Ihre Saiten ab der höchsten, für einen Griff.
        #[serde(default)]
        strings: Vec<u8>,
        /// Ein Takt des Metronoms mit diesem Klang.
        #[serde(default)]
        click: Option<String>,
    },
    /// Voreinstellungen, die der Kern kennen muss.
    Prefer {
        english: bool,
        /// Englische Namen für neue Instrumente.
        #[serde(default)]
        speak: bool,
        /// Längste Zeit bis zur Sicherung in Millisekunden.
        delay: u64,
    },
    /// Setzt oder entfernt den Auftakt.
    Pickup {
        text: String,
    },
    /// Tatsächliche Länge eines Takts, leer gilt die Taktart.
    Lasting {
        bar: usize,
        text: String,
    },
    /// Teilt einen Takt an dieser Stelle.
    Splitbar {
        slot: usize,
    },
    /// Verbindet einen Takt mit dem nächsten.
    Joinbars {
        bar: usize,
    },
    /// Schreibt das Stück als offenen Ordner.
    Folder {
        path: PathBuf,
    },
    /// Form des Strichs am Ende eines Takts.
    Barline {
        bar: usize,
        kind: String,
    },
    /// Liest MusicXML oder MXL als neue Partitur, die Antwort nennt Lücken.
    Import {
        path: PathBuf,
        /// Was außer der Musik aus MusicXML mitkommt.
        #[serde(default)]
        take: musicxml::Take,
    },
    /// Zählt Wünsche am Satzbild je Art, auf Wunsch nur in Takten.
    Wishes {
        #[serde(default)]
        first: usize,
        last: Option<usize>,
    },
    /// Setzt eine Art von Wünschen zurück.
    Clean(clean::Params),
    /// Schreibt die Wiedergabe als MIDI-Datei.
    Midi {
        path: PathBuf,
    },
    /// Schreibt die Partitur als MusicXML.
    Musicxml {
        path: PathBuf,
    },
    /// Schlüssel einer Zeile ab einem Takt.
    Clef {
        staff: usize,
        slot: usize,
        text: String,
    },
    /// Wechselt das Instrument ab einem Takt.
    Switch(switch::Wish),
    /// Linienzahl und Abstand einer Zeile, auch nur für einige Takte.
    Rule(rules::Wish),
    /// Stimmung der Saiten und Kapodaster.
    Strings(fret::Wish),
    /// Bund auf einer Saite.
    Fret(fret::Press),
    /// Schrägstrich mit Rhythmus.
    Strum(look::Strum),
    /// Griffbild an einer Stelle.
    Grip(grip::Wish),
    /// Vorschläge für ein Griffbild.
    Grips {
        #[serde(flatten)]
        lane: Lane,
        slot: usize,
    },
    /// Derselbe Ton auf einer anderen Saite.
    String(fret::Shift),
    /// Druck und Wirkung einer angesagten Spielweise.
    Voicing(expression::Voicing),
    /// Kammerton und Stimmung des Stücks.
    Tuning(mixer::Pitch),
    /// Züge des Mischers, ihre Spitzenwerte und eine Änderung.
    Mixer,
    /// Alle fertigen Stimmungen.
    Tunings,
    Meters,
    Mix(mixer::Change),
    /// Effekte eines Kanalzugs.
    Rack(mixer::Rack),
    /// Teilt die Mehrtaktpause vor einem Takt oder verbindet sie wieder.
    /// Unterschiede zu einer anderen Datei.
    Compare {
        path: PathBuf,
    },
    /// Taktwiederholung, auch Faulenzer genannt.
    Again(repeats::Again),
    RestBreak {
        staff: usize,
        slot: usize,
    },
    /// Zeigt zusammengefasste Takte vorübergehend einzeln.
    Unfold {
        #[serde(default)]
        bar: Option<usize>,
        #[serde(default)]
        all: bool,
    },
    /// Schleife, Klick, Einzähler und Bereichsende für das nächste Abspielen.
    Transport(Transport),
    /// Aufnahme für einen Musiker, gilt für die nächste Audiodatei.
    Practice(practice::Practice),
    /// Die laufende Musik spielt sofort nur noch diese Zeilen, ohne Angabe alle.
    Hear {
        #[serde(deserialize_with = "transport::bits")]
        solo: u128,
    },
    /// Setzt denselben Ton noch einmal neben einen Kopf.
    Unison {
        #[serde(flatten)]
        lane: Lane,
        slot: usize,
        pitch: i8,
    },
    /// Eine Änderung während des Ziehens. Jede ersetzt die vorige, ohne
    /// Änderung steht alles wieder wie zuvor.
    Live {
        #[serde(default)]
        change: Option<Value>,
        /// Beginnt einen neuen Griff.
        #[serde(default)]
        fresh: bool,
    },
    /// Schlägt eine Taste neben der Wiedergabe an, Stärke 0 lässt sie los.
    Press {
        staff: usize,
        key: u8,
        velocity: u8,
    },
    /// Schreibt eine Echtzeitaufnahme.
    Take(recording::Take),
    /// Lässt Akkordsymbole als Begleitung klingen.
    Listen {
        on: bool,
    },
    /// Schreibt Akkordsymbole als Noten aus.
    Realize {
        #[serde(flatten)]
        lane: Lane,
        slot: usize,
    },
    Undo,
    Redo,
    New,
    Open {
        path: PathBuf,
    },
    Save {
        path: PathBuf,
    },
    /// Speichert nebenher, `Written` sagt, ob es fertig ist.
    Writing {
        path: PathBuf,
    },
    Written,
    /// Startet die automatische Sicherung in einem lokalen Ordner.
    Recovery {
        path: PathBuf,
    },
    Recoveries,
    Recover {
        id: String,
    },
    Forget {
        id: String,
    },
    /// Verwirft die ungespeicherten Änderungen vor dem Schließen.
    Discard,
    Backup,
    /// Die Seitenzeichnung erhält ab jetzt nur noch Änderungen.
    Page,
    Insert(notes::Insert),
    Resize(notes::Resize),
    Move(notes::Repitch),
    /// Bindet den Einsatz an den nächsten oder verlängert ihn am Cursor.
    Tie(notes::Tie),
    /// Teilt den Einsatz oder fasst seine Gruppe wieder zusammen.
    Triplet(notes::Divide),
    /// Ändert Zahl oder Klammer einer Gruppe.
    Tupletnumber(notes::Number),
    Erase {
        #[serde(flatten)]
        lane: Lane,
        slot: usize,
        pitch: i8,
        /// Platz im Akkord bei gleichen Tönen.
        head: Option<usize>,
    },
    Delete(notes::Place),
    /// Tauscht zwei Stimmen einer Zeile über ganze Takte.
    Swap {
        staff: usize,
        first: usize,
        last: usize,
        voices: (usize, usize),
    },
}

/// Führt einen Befehl aus, sofern danach jede Note darstellbar bleibt. Zwischen
/// Instrumenten kann sich die geschriebene Lage um mehrere Oktaven ändern.
fn execute_visible(
    session: &mut DocumentSession,
    mut command: Box<dyn velin_command::EditCommand>,
) -> Result<()> {
    // Zum Hören zählt nicht, ob es sich gut lesen lässt.
    if session.is_draft() {
        session.execute(command)?;
        return Ok(());
    }
    let mut trial = session.document().clone();
    command.execute(&mut trial, &mut velin_command::CommandContext::default())?;
    let score = &trial.scores[0];
    for (staff, line) in score.staves().enumerate() {
        for (bar, measure) in line.measures.iter().enumerate() {
            let concert = ensemble::concert(score, staff, bar);
            for event in measure.voices.voices.iter().flatten() {
                let EventKind::Chord { heads } = &event.kind else {
                    continue;
                };
                let mut heights: Vec<_> = heads.iter().map(|h| height(concert, h)).collect();
                heights.sort_unstable();
                let string = |h: &NoteHead| h.string_fret.map(|s| s.string);
                let sign = |h: &NoteHead| h.written.alteration().numerator();
                let mut places: Vec<_> = heads
                    .iter()
                    .map(|h| (height(concert, h), string(h), sign(h)))
                    .collect();
                places.sort_unstable();
                // Genau gleiche Töne stehen nebeneinander, wie im Chorsatz.
                let double = |a: &(i32, Option<u8>, _), b: &(i32, Option<u8>, _)| {
                    (a.0, a.1) == (b.0, b.1) && (a.1.is_some() || a.2 != b.2)
                };
                if places.windows(2).any(|pair| double(&pair[0], &pair[1])) {
                    return Err(format!(
                        "In Takt {} stünden zwei Noten eines Akkords auf derselben Höhe.",
                        bar + 1
                    )
                    .into());
                }
                if heights.iter().any(|h| h.abs() > 35) {
                    return Err(format!(
                        "In Takt {} läge eine Note außerhalb des darstellbaren Bereichs.",
                        bar + 1
                    )
                    .into());
                }
            }
        }
    }
    command.undo(&mut trial)?;
    session.execute(command)?;
    Ok(())
}

impl Request {
    /// Lässt sich diese Änderung mit anderen zu einem Schritt verbinden?
    fn joins(&self) -> bool {
        !matches!(
            self,
            Self::Undo
                | Self::Redo
                | Self::Save { .. }
                | Self::Open { .. }
                | Self::Create { .. }
                | Self::Restore { .. }
                | Self::Each { .. }
                | Self::Spread { .. }
        )
    }
}

pub(crate) struct Editor {
    /// Die Zwischenablage.
    held: held::Held,
    layout: Vec<velin_layout::MeasureCache>,
    /// Die gezeigte Partitur in Musikbraille.
    book: Option<braille::Book>,
    /// Platzbedarf der Takte beim letzten Bild.
    demands: velin_layout::Demands,
    lens: lens::Lens,
    /// Fertige Ansichten für den nächsten Wechsel und die eben geholte.
    ahead: ahead::Ahead,
    ready: Option<ahead::Ready>,
    /// Wer in der offenen Einzelstimme vorn steht. Ohne Wunsch ist es ihr
    /// eigenes Instrument, ein leerer Wunsch stellt niemanden vor.
    forward: Option<Option<ObjectId>>,
    /// Hören ohne Wiederholungen und Sprünge.
    linear: bool,
    transport: Transport,
    /// Beginn und Stand einer Änderung, die noch gezogen wird.
    live: Option<(velin_command::Start, u64)>,
    /// Stand nach der letzten Fassung einer laufenden Aufnahme.
    taken: Option<u64>,
    /// Gespielte Tasten für das nächste Vorhören.
    /// Tasten mit ihrer Saite, 0 ohne.
    audition: RefCell<Vec<(u8, u8)>>,
    harmony: RefCell<String>,
    knock: RefCell<Option<velin_playback::Click>>,
    /// Wunsch für die nächste Audiodatei.
    practice: RefCell<practice::Practice>,
    unfold: rests::Unfold,
    /// Pult des zuletzt gestarteten Spielers.
    desk: RefCell<Arc<velin_audio::Desk>>,
    /// Zuletzt gesetzter Abstand der Zeilen, die ein Balken verbindet.
    gaps: view::Gaps,
    link: view::Link,
    /// Aufgenommene Klänge, sofern gewünscht und vorhanden.
    bank: Option<Arc<velin_audio::Bank>>,
    /// Klänge aus SoundFonts, die zuletzt gebraucht wurden.
    fonts: RefCell<banks::Kept>,
    /// Hall wie im fertigen Programm.
    hall: bool,
    /// Eigene Aufnahmen für Streicher und Bläser.
    recorded: bool,
    /// Streicher, die schon gelesen sind oder gerade gelesen werden.
    strings: Vec<&'static str>,
    session: DocumentSession,
    file: Option<(PathBuf, String)>,
    saving: Option<saving::Saving>,
    recovery: Option<recovery::Recovery>,
}

impl Editor {
    pub(crate) fn new() -> Result<Self> {
        Self::create(16, "4/4", "Ohne Titel", &["piano".to_owned()])
    }
    fn create(count: usize, meter: &str, title: &str, ensemble: &[String]) -> Result<Self> {
        let title = title.trim();
        if title.chars().count() > 128 || title.chars().any(char::is_control) {
            return Err("Ungültiger Titel".into());
        }
        let meter = meter::parse(meter)?;
        let mut document = ensemble::compose(
            count,
            &meter,
            if title.is_empty() {
                "Ohne Titel"
            } else {
                title
            },
            ensemble,
        )?;
        // Freie Musik hat weder Taktart noch Taktstriche.
        if meter.face().is_some_and(str::is_empty) {
            for bar in &mut document.scores[0].measures {
                bar.set_right_barline(Barline::None);
            }
        }
        let mut session = DocumentSession::new(document)?;
        let tabs = ensemble.iter().map(|s| velin_instruments::Seat::read(s));
        let tabs = tabs.enumerate().filter(|(_, s)| s.tab).map(|s| s.0);
        let tabs: Vec<_> = tabs.collect();
        session.mark_saved();
        let mut own = Self::around(session, None);
        for index in tabs {
            let step = json!({"op":"ensemble","action":"couple","index":index,"tab":true});
            own.edit(serde_json::from_value(step)?)?;
        }
        Ok(own)
    }
    fn replace(&mut self, mut other: Self) {
        other.held = std::mem::take(&mut self.held);
        other.recovery = self.recovery.take();
        other.bank = self.bank.take();
        other.fonts = self.fonts.take().into();
        other.hall = self.hall;
        other.recorded = self.recorded;
        other.lens.endless = self.lens.endless;
        other.link = std::mem::take(&mut self.link);
        other.link.forget();
        *self = other;
    }
    fn edit(&mut self, req: Request) -> Result<()> {
        match req {
            Request::State | Request::Discard => {}
            Request::Recovery { .. }
            | Request::Grips { .. }
            | Request::Recoveries
            | Request::Recover { .. }
            | Request::Forget { .. }
            | Request::Backup
            | Request::About
            | Request::Prefer { .. }
            | Request::Compare { .. }
            | Request::Versions
            | Request::Template { .. }
            | Request::Twin { .. }
            | Request::Templates { .. }
            | Request::Transport(_)
            | Request::Practice(_)
            | Request::Hear { .. }
            | Request::Audition { .. }
            | Request::Writing { .. }
            | Request::Written
            | Request::Press { .. }
            | Request::Import { .. }
            | Request::Wishes { .. }
            | Request::Ambitus { .. }
            | Request::Moment { .. }
            | Request::Lilypond(_)
            | Request::Brf(_)
            | Request::Braille(_)
            | Request::Musicxml { .. }
            | Request::Midi { .. }
            | Request::Folder { .. }
            | Request::Mixer
            | Request::Tunings
            | Request::Voices { .. }
            | Request::Soundfont { .. }
            | Request::Recorded { .. }
            | Request::Meters
            | Request::Instruments
            | Request::Symbols
            | Request::Pictures { .. }
            | Request::Palette { .. }
            | Request::Catalog { .. }
            | Request::Lens(_)
            | Request::Foresee { .. }
            | Request::Foreseen
            | Request::Lend
            | Request::Adopt { .. }
            | Request::Sheets
            | Request::Page => return Err("Nur über die Sicherung verfügbar.".into()),
            Request::Arrange(wanted) => arrange::run(&mut self.session, &wanted)?,
            Request::Ensemble(change) => ensemble::change(&mut self.session, change)?,
            Request::Cut(cut) => self.cut(&cut)?,
            Request::Shift(shift) => {
                self.shift(&shift)?;
            }
            Request::Look(change) => {
                let ups = change
                    .turns()
                    .map(|(lane, from, to)| self.stems(lane, from, to));
                let change = change.standing(ups.transpose()?.unwrap_or_default());
                look::apply(&mut self.session, &change)?;
            }
            Request::Turn(wish) => {
                let above = self.bulge(&wish)?;
                signs::turn(&mut self.session, &wish, above)?;
            }
            Request::Phrase(phrase) => {
                phrase::apply(&mut self.session, &phrase)?;
            }
            Request::Trim(wanted) => time::trim(&mut self.session, &wanted)?,
            Request::Trade { lane, slot, last } => self.trade(lane, slot, last)?,
            Request::Lift { ids, graces } => {
                let own = loan::Loan::take(&self.session.document().scores[0], &ids, &graces)?;
                self.held = self.hold(None, None, own)?;
            }
            Request::Stick(wish) => self.stick(&wish)?,
            Request::Copy { lane, slot, last } => {
                let score = &self.session.document().scores[0];
                let own = velin_command::PianoClip::capture(score, lane, slot, last)?;
                self.held = self.hold(Some(own), None, Default::default())?;
            }
            Request::Paste { lane, slot, scale } => self.paste(lane, slot, scale)?,
            Request::Merge { lane, slot } => {
                self.merge(lane, slot)?;
            }
            Request::Repeat { lane, slot, last } => {
                let score = &self.session.document().scores[0];
                let order = self
                    .session
                    .revision()
                    .get()
                    .checked_add(1)
                    .ok_or("Revision zu groß")?;
                let clip = velin_command::PianoClip::capture(score, lane, slot, last)?;
                let (command, _) = clip.paste(score, lane, slot + clip.duration(), 0, order)?;
                execute_visible(&mut self.session, Box::new(command))?;
            }
            Request::Take(take) => self.record(&take)?,
            Request::Live { change, fresh } => self.live(change, fresh)?,
            Request::Key(params) => {
                key::change(&mut self.session, &params)?;
            }
            Request::Transpose(params) => {
                transpose::run(&mut self.session, &params)?;
            }
            Request::Create {
                count,
                meter,
                title,
                key,
                mut ensemble,
                template,
                author,
                pickup,
                tempo,
                chords,
            } => {
                if ensemble.is_empty() {
                    ensemble.push("piano".to_owned());
                }
                let mut created = Self::create(count, &meter, &title, &ensemble)?;
                if let Some(path) = &template {
                    created.session = files::from_template(path, created.session.document())?;
                }
                // Mit Musik gelten Tonart, Takte und Tempo der Vorlage.
                let music = template.as_deref().map(files::brings_music).transpose()?;
                let music = music.unwrap_or(false);
                if !key.trim().is_empty() && !music {
                    let signatures = vec![key::parse(&key)?; count];
                    let score = &created.session.document().scores[0];
                    let command = velin_command::SetKeyCommand::plan(score, 0, &signatures)?;
                    let mut document = created.session.document().clone();
                    velin_command::EditCommand::execute(
                        &mut { command },
                        &mut document,
                        &mut Default::default(),
                    )?;
                    created.session = DocumentSession::new(document)?;
                }
                let mut steps = Vec::new();
                if !author.trim().is_empty() {
                    let title = &created.session.document().metadata.title;
                    steps.push(json!({"op":"credits","title":title,"author":author}));
                }
                if !tempo.trim().is_empty() && !music {
                    let bpm = tempo.trim().replace(',', ".");
                    if bpm.parse::<f64>().is_err() {
                        return Err("Das Tempo ist eine Zahl, etwa 96.".into());
                    }
                    let text = format!("tempo {bpm}");
                    steps.push(json!({"op":"expression","staff":0,"slot":0,"text":text}));
                }
                if !pickup.trim().is_empty() && !music {
                    steps.push(json!({"op":"pickup","text":pickup}));
                }
                if let Some(own) = chords.filter(|_| template.is_none()) {
                    own.apply(&mut created.session)?;
                }
                for step in steps {
                    created.edit(serde_json::from_value(step)?)?;
                }
                // Ein neues Stück beginnt ohne Schritte zum Widerrufen.
                let document = created.session.document().clone();
                created.session = DocumentSession::new(document)?;
                created.session.mark_saved();
                self.replace(created);
            }
            Request::Extend {
                after,
                count,
                before,
            } => {
                use velin_command::{CommandGroup, EditCommand, InsertMeasureCommand};
                let score = &self.session.document().scores[0];
                if count == 0 || count > MAX_BARS - score.measures.len() {
                    return Err(format!(
                        "Wähle eine positive Anzahl bis insgesamt {MAX_BARS} Takte."
                    )
                    .into());
                }
                let template = score.measures.get(after).ok_or("Der Takt fehlt.")?;
                let mut commands: Vec<Box<dyn EditCommand>> = Vec::with_capacity(count);
                for i in 0..count {
                    let m = Measure::from_signature(
                        id()?,
                        template.nominal().clone(),
                        Barline::Single,
                        Barline::Single,
                    )?;
                    commands.push(Box::new(InsertMeasureCommand::new(
                        score.id(),
                        after + usize::from(!before) + i,
                        m,
                    )));
                }
                let mut info = commands[0].metadata();
                info.id = "measure.insert_many";
                info.name_german = "Takte einfügen";
                info.name_english = "Insert measures";
                if let Some((ties, _)) =
                    notes::release_ties(score, |bar| bar + usize::from(before) == after)
                {
                    commands.insert(0, Box::new(ties));
                }
                let command = CommandGroup::new(info, commands)?;
                if before && after == 0 {
                    // Schlüssel, Tonart und Rahmen vom Anfang gelten ab dem neuen Takt.
                    self.at_once("Takte einfügen", |e| {
                        let old = e.session.document().scores[0].measures[0].id();
                        e.session.execute(Box::new(command))?;
                        bars::lead(&mut e.session, old)
                    })?;
                } else {
                    self.session.execute(Box::new(command))?;
                }
            }
            Request::Removebar { bar: 0, .. }
                if self.session.document().scores[0].measures[0].is_pickup() =>
            {
                bars::pickup(&mut self.session, "")?;
            }
            Request::Removebar { bar, last, full } => {
                bars::remove_range(&mut self.session, bar, last.unwrap_or(bar), full)?;
            }
            Request::Meter { text, wanted } => {
                meter::change(&mut self.session, &wanted, &text)?;
            }
            Request::Credits { title, author } => {
                let (title, author) = (title.trim(), author.trim());
                let metadata = &self.session.document().metadata;
                if title != metadata.title || author != metadata.author {
                    self.session
                        .execute(Box::new(velin_command::SetCreditsCommand::new(
                            title.into(),
                            author.into(),
                        )))?;
                }
            }
            Request::Block(wish) => self.block(&wish)?,
            Request::Each { list } => self.each(list)?,
            Request::Spread { list } => drop(self.spread(list)?),
            Request::Details(wish) => files::describe(&mut self.session, &wish)?,
            Request::Restore { index } => self.restore(index)?,
            Request::Style { path } => {
                let other = velin_format::read_velin(&path)?.document;
                place::adopt(&mut self.session, &self.lens, &other)?;
            }
            Request::Breaks { list } => place::breaks(&mut self.session, &self.lens, &list)?,
            Request::Lock { on } => {
                let mut list = Vec::new();
                for (bar, own) in self.rows()?.into_iter().enumerate() {
                    let kind = match own {
                        _ if !on => "free",
                        (_, velin_layout::Wrap::Page) => "page",
                        (true, _) => "line",
                        (false, _) => "keep",
                    };
                    let kind = kind.to_owned();
                    list.push(place::Break { bar, kind });
                }
                place::breaks(&mut self.session, &self.lens, &list)?;
            }
            Request::Room(wish) => spaces::change(&mut self.session, &self.lens, &wish)?,
            Request::Chords(wish) => wish.apply(&mut self.session)?,
            Request::Paging(wish) => place::paging(&mut self.session, &self.lens, &wish)?,
            Request::Outfit { parts } => {
                place::outfit(&mut self.session, &self.lens, parts.as_deref())?;
            }
            Request::Squeeze(wish) => self.squeeze(&wish)?,
            Request::Place(place) => place::set(&mut self.session, &self.lens, &place)?,
            Request::Frame(change) => frames::change(&mut self.session, &change)?,
            Request::Movement(change) => frames::movement(&mut self.session, &change)?,
            Request::Pin(change) => frames::pin(&mut self.session, &change)?,
            Request::Clean(params) => clean::run(self, params)?,
            Request::Remove { id } => place::discard(&mut self.session, &id)?,
            Request::Wedge(change) => wedges::change(&mut self.session, &change)?,
            Request::Dynamic(wish) => wedges::level(&mut self.session, &wish)?,
            Request::Reach(wish) => wedges::reach(&mut self.session, &wish)?,
            Request::Gradual(change) => gradual::change(&mut self.session, &change)?,
            Request::Ends(wish) => spans::drag(&mut self.session, &wish)?,
            Request::Volta(wish) => form::stretch(&mut self.session, &wish)?,
            Request::Line(change) => lines::change(&mut self.session, &change)?,
            Request::Expression {
                lane,
                slot,
                text,
                end,
                only,
            } => {
                let input = text.trim().to_lowercase();
                if !guitar::command(&mut self.session, lane, slot, end, &input, only)? {
                    let score = &self.session.document().scores[0];
                    let own = signs::relative(score, &self.lens, (lane, slot, end), &text)?;
                    let text = own.unwrap_or(text);
                    expression::command(&mut self.session, lane, slot, end, &text)?;
                }
            }
            Request::Span(wish) => signs::span(&mut self.session, &wish)?,
            Request::Bow(wish) => signs::bow(&mut self.session, &wish)?,
            Request::Keep(wish) => place::keep(&mut self.session, &wish)?,
            Request::Share(wish) => place::share(&mut self.session, &self.lens, &wish)?,
            Request::Count(change) => place::recount(&mut self.session, &change)?,
            Request::Text(text) => {
                texts::set(&mut self.session, &text, self.lens.written)?;
            }
            Request::Lyrics(text) => {
                lyrics::write(&mut self.session, &text)?;
            }
            Request::Form(change) => form::change(&mut self.session, &change)?,
            Request::Repeats { on } => self.linear = !on,
            Request::Mix(change) => self.mix(&change)?,
            Request::Switch(wish) => switch::apply(&mut self.session, &wish)?,
            Request::Rule(wish) => rules::apply(&mut self.session, &wish)?,
            Request::Strings(wish) => fret::tune(&mut self.session, &wish)?,
            Request::Fret(wish) => fret::press(&mut self.session, &wish)?,
            Request::Strum(wish) => look::strum(&mut self.session, &wish)?,
            Request::Grip(wish) => grip::apply(&mut self.session, &wish)?,
            Request::String(wish) => fret::shift(&mut self.session, &wish)?,
            Request::Voicing(wish) => expression::voicing(&mut self.session, &wish)?,
            Request::Tuning(wish) => mixer::tune(&mut self.session, &wish)?,
            Request::Rack(change) => self.rack(change)?,
            Request::Clef { staff, slot, text } => {
                clefs::change(&mut self.session, staff, slot, &text)?;
            }
            Request::Again(wish) => self.again(&wish)?,
            Request::RestBreak { staff, slot } => rests::toggle(&mut self.session, staff, slot)?,
            Request::Unfold { bar, all } => {
                self.unfold = match (all, bar) {
                    (true, _) => rests::Unfold::All,
                    (false, Some(bar)) => rests::Unfold::Around(bar),
                    (false, None) => rests::Unfold::Nothing,
                };
            }
            Request::Listen { on } => texts::listen(&mut self.session, on)?,
            Request::Realize { lane, slot } => texts::realize(&mut self.session, lane, slot)?,
            Request::Undo => {
                self.session.undo()?;
            }
            Request::Redo => {
                self.session.redo()?;
            }
            Request::New => {
                self.replace(Self::new()?);
            }
            Request::Save { path } => self.save(path)?,
            Request::Open { path } => {
                let hash = velin_format::file_sha256(&path)?;
                let loaded = velin_format::read_velin(&path)?;
                if hash != velin_format::file_sha256(&path)? {
                    return Err("Datei wurde während des Lesens geändert".into());
                }
                let session = DocumentSession::from_saved(loaded.document, loaded.revision)?;
                let mut candidate = Self::around(session, Some((path, hash)));
                candidate.snapshot()?;
                self.replace(candidate);
            }
            Request::Voice(voice) => self.voice(voice)?,
            Request::Unison { lane, slot, pitch } => {
                notes::unison(&mut self.session, notes::Place { lane, slot }, pitch)?;
            }
            Request::Grace(wish) => grace::touch(&mut self.session, &wish)?,
            Request::Rest(wish) => look::rested(&mut self.session, &wish)?,
            Request::Nudge(nudge) => notes::nudge(&mut self.session, &nudge, false)?,
            Request::Respell(nudge) => notes::nudge(&mut self.session, &nudge, true)?,
            Request::Strike(strike) => notes::strike(&mut self.session, &strike)?,
            Request::Kit(change) => kit::change(&mut self.session, change)?,
            Request::Enter(enter) => notes::enter(&mut self.session, &enter)?,
            Request::Pickup { text } => bars::pickup(&mut self.session, &text)?,
            Request::Lasting { bar, text } => self.lasting(bar, &text)?,
            Request::Splitbar { slot } => self.split_bar(slot)?,
            Request::Joinbars { bar } => self.join_bar(bar)?,
            Request::Barline { bar, kind } => bars::barline(&mut self.session, bar, &kind)?,
            Request::Insert(insert) => notes::insert(&mut self.session, &insert)?,
            Request::Resize(resize) => notes::resize(&mut self.session, &resize)?,
            Request::Move(shift) => notes::repitch(&mut self.session, &shift)?,
            Request::Tie(tie) => notes::tie(&mut self.session, &tie)?,
            Request::Triplet(wanted) => notes::divide(&mut self.session, wanted)?,
            Request::Tupletnumber(wanted) => notes::number(&mut self.session, &wanted)?,
            Request::Erase {
                lane,
                slot,
                pitch,
                head,
            } => {
                notes::erase(
                    &mut self.session,
                    notes::Place { lane, slot },
                    Some((pitch, head)),
                )?;
            }
            Request::Swap {
                staff,
                first,
                last,
                voices,
            } => {
                let score = &self.session.document().scores[0];
                let command = velin_command::swap_voices(score, staff, voices, first, last)?;
                if !command.changes() {
                    return Err("In diesem Bereich sind beide Stimmen leer.".into());
                }
                self.session.execute(Box::new(command))?;
            }
            Request::Delete(place) => notes::erase(&mut self.session, place, None)?,
        }
        Ok(())
    }

    /// Tauscht eine Phrase gegen die Zwischenablage, in einem Schritt.
    fn trade(&mut self, lane: Lane, slot: usize, last: usize) -> Result<()> {
        use velin_command::{CommandGroup, CommandMetadata, EditCommand, PianoClip};
        let missing = "Kopiere zuerst Noten oder Pausen.";
        let clip = self.held.phrase.as_ref().ok_or(missing)?;
        let doc = self.session.document();
        let taken = PianoClip::capture(&doc.scores[0], lane, slot, last)?;
        if taken.duration() != clip.duration() {
            return Err("Zum Tauschen müssen beide Phrasen gleich lang sein.".into());
        }
        let clear = || velin_command::remove_range(&doc.scores[0], lane, slot, last);
        let mut scratch = doc.clone();
        clear()?.execute(&mut scratch, &mut Default::default())?;
        let order = self.session.revision().get().checked_add(1);
        let order = order.ok_or("Revision zu groß")?;
        let (paste, _) = clip.paste(&scratch.scores[0], lane, slot, 0, order)?;
        let info = CommandMetadata {
            id: "piano.swap",
            name_german: "Mit der Zwischenablage tauschen",
            name_english: "Swap with clipboard",
            ..paste.metadata()
        };
        let steps: Vec<Box<dyn EditCommand>> = vec![Box::new(clear()?), Box::new(paste)];
        let group = CommandGroup::new(info, steps)?;
        let held = self.hold(Some(taken), None, Default::default())?;
        self.at_once(info.name_german, |editor| {
            editor.supply()?;
            execute_visible(&mut editor.session, Box::new(group))
        })?;
        self.held = held;
        Ok(())
    }

    fn handle(&mut self, bytes: &[u8]) -> Result<view::Reply> {
        let reply = match serde_json::from_value(self.translate(bytes)?)? {
            Request::Meter { text, wanted } if wanted.preview => {
                meter::change(&mut self.session, &wanted, &text)?
            }
            Request::Key(params) if params.preview => key::change(&mut self.session, &params)?,
            Request::Grips { lane, slot } => {
                grip::describe(&self.session.document().scores[0], lane, slot)?
            }
            Request::Transpose(params) if params.preview => {
                transpose::run(&mut self.session, &params)?
            }
            Request::Recovery { path } => self.start_recovery(path)?,
            Request::Recoveries => self.recoveries()?,
            Request::Recover { id } => {
                self.recover(&id)?;
                return Ok(view::Reply::View(Value::Null));
            }
            Request::Forget { id } => self.forget(&id)?,
            Request::Lend => json!({"text": self.held.write()?}),
            Request::Adopt { text } => {
                self.held = held::Held::read(&text)?;
                json!({"clip": self.held.summary()})
            }
            Request::Backup => self.backup_state(),
            Request::Prefer {
                english,
                speak,
                delay,
            } => {
                velin_notation::use_english_names(english);
                self.ahead.clear();
                velin_instruments::speak_english(speak);
                self.save_within(delay);
                json!({})
            }
            Request::Compare { path } => {
                let other = self.sibling(&path)?;
                compare::run(self.session.document(), &other)?
            }
            Request::About => files::details(&self.session.document().metadata),
            Request::Versions => files::versions(self.file.as_ref().map(|f| f.0.as_path())),
            Request::Template { path, music } => {
                self.template(&path, music)?;
                Value::Null
            }
            Request::Twin { path } => {
                self.twin(&path)?;
                Value::Null
            }
            Request::Templates { path } => files::templates(&path),
            Request::Voices { strip, place } => self.voices(strip, place)?,
            Request::Soundfont { path } => banks::list(&path)?,
            Request::Recorded { on } => {
                self.bank = if on { sounds::bank() } else { None };
                self.hall = on;
                self.recorded = on;
                json!({"recorded": self.bank.is_some()})
            }
            Request::Ambitus { from, to } => {
                heads::ambitus(self.session.document(), &self.lens, from, to)?
            }
            Request::Moment { seconds } => self.moment(seconds)?,
            Request::Sheets => self.sheets()?,
            Request::Wishes { first, last } => {
                clean::count(self.session.document(), &self.lens, first, last)?
            }
            Request::Import { path, take } => {
                let before = self.session.revision().get();
                let (editor, report) = foreign(&path, take)?;
                self.replace(editor);
                self.track(recovery::Effect::Settled, before);
                return Ok(view::Reply::View(json!({"report": report})));
            }
            Request::Folder { path } => {
                let session = &self.session;
                velin_format::write_folder(session.document(), session.revision(), &path)?;
                Value::Null
            }
            Request::Midi { path } => {
                let sounding = repeats::resolve(self.session.document())?;
                let score = &sounding.scores[0];
                let mut options = self.transport.options(self.linear, true);
                options.keys = true;
                let line = velin_playback::Timeline::play(score, 0, 1., options)?;
                let (file, _) = midi::export(score, &line)?;
                velin_format::replace_file(&path, &file.write())?;
                Value::Null
            }
            Request::Musicxml { path } => {
                if velin_format::muse::is_muse(&path) {
                    let (text, pictures) = muse::export(self.session.document())?;
                    velin_format::muse::write_muse(&path, &text, &pictures)?;
                    return Ok(view::Reply::Value(Value::Null));
                }
                let kind = path.extension().unwrap_or_default();
                if kind.eq_ignore_ascii_case("mei") {
                    let (text, lost) = mei::export(self.session.document())?;
                    velin_format::xml::write_music_xml(&path, &text)?;
                    return Ok(view::Reply::Value(json!({"lost": lost})));
                }
                let text = musicxml::export(self.session.document())?;
                velin_format::xml::write_music_xml(&path, &text)?;
                Value::Null
            }
            Request::Mixer => self.mixer()?,
            Request::Tunings => mixer::tunings(),
            Request::Meters => self.meters(),
            Request::Mix(change) if change.live => {
                self.mix(&change)?;
                Value::Null
            }
            Request::Rack(change) if change.live() => {
                self.rack(change)?;
                Value::Null
            }
            Request::Press {
                staff,
                key,
                velocity,
            } => {
                self.press(staff, key, velocity)?;
                Value::Null
            }
            Request::Transport(transport) => {
                self.transport = transport;
                Value::Null
            }
            Request::Practice(wish) => {
                self.practice.replace(wish);
                Value::Null
            }
            Request::Hear { solo } => {
                self.transport.solo = solo;
                self.desk.borrow().light(solo);
                Value::Null
            }
            // Vorhören ändert nichts, die Antwort bleibt klein.
            Request::Audition {
                midi,
                chord,
                strings,
                click,
            } => {
                self.harmony.replace(chord);
                self.knock
                    .replace(click.map(|id| velin_playback::Click::named(&id)));
                let strings = strings.into_iter().chain(std::iter::repeat(0));
                self.audition
                    .replace(midi.into_iter().zip(strings).collect());
                json!({"quiet": true})
            }
            Request::Writing { path } => {
                self.begin_saving(path)?;
                json!({"busy": true})
            }
            Request::Written => self.written()?,
            Request::Instruments => ensemble::list(self.session.document(), &self.lens),
            Request::Symbols => symbols::list(),
            Request::Brf(wish) => self.brf(&wish)?,
            Request::Braille(wish) => self.dots(&wish)?,
            Request::Lilypond(wish) => lyrics::export(&self.session.document().scores[0], &wish)?,
            Request::Pictures { path } => pictures::list(self.session.document(), path.as_deref()),
            Request::Palette {
                picture,
                width,
                path,
            } => {
                let mut own = self.session.document().resources.iter();
                let own = own.find(|r| r.id().to_string() == picture);
                pictures::keep(&path, own.ok_or("Dieses Bild fehlt im Stück.")?, width)?;
                pictures::list(self.session.document(), Some(&path))
            }
            Request::Catalog { text } => ensemble::catalog(&text),
            Request::Page => self.attach_page(),
            Request::Lens(look) => {
                let lens = lens::Lens::new(&self.session.document().scores[0], &look)?;
                if lens.parts != self.lens.parts {
                    self.forward = None;
                }
                self.put_by();
                self.ready = self.ahead.take(&lens, self.session.revision().get());
                self.lens = lens;
                self.hear()?;
                self.unfold = rests::Unfold::Nothing;
                self.layout.clear();
                self.book = None;
                return Ok(view::Reply::View(Value::Null));
            }
            Request::Foresee { views } => {
                self.foresee(&views)?;
                json!({})
            }
            Request::Foreseen => {
                let revision = self.session.revision().get();
                return Ok(view::Reply::Text(self.ahead.hand_over(revision)));
            }
            Request::Spread { list } => {
                let before = self.session.revision().get();
                let told = self.spread(list)?;
                self.track(recovery::Effect::Edit, before);
                return Ok(view::Reply::View(told));
            }
            Request::Lyrics(text) => {
                let before = self.session.revision().get();
                let place = lyrics::write(&mut self.session, &text)?;
                self.track(recovery::Effect::Edit, before);
                return Ok(view::Reply::View(place));
            }
            request @ (Request::Shift(_) | Request::Phrase(_) | Request::Merge { .. }) => {
                let before = self.session.revision().get();
                let mut selection = match request {
                    Request::Shift(shift) => self.shift(&shift)?,
                    Request::Phrase(phrase) => phrase::apply(&mut self.session, &phrase)?,
                    Request::Merge { lane, slot } => self.merge(lane, slot)?,
                    _ => Value::Null,
                };
                self.track(recovery::Effect::Edit, before);
                let score = &self.session.document().scores[0];
                let staff = selection["staff"].as_u64().unwrap_or(0) as usize;
                let shown = self.lens.staves(score);
                let row = shown.iter().position(|&s| s == staff).unwrap_or(0);
                selection["staff"] = row.into();
                if self.lens.voice(score).is_some() && selection["voice"].is_u64() {
                    selection["voice"] = 0.into();
                }
                return Ok(view::Reply::View(selection));
            }
            request => {
                let effect = match request {
                    Request::New
                    | Request::Create { .. }
                    | Request::Open { .. }
                    | Request::Restore { .. }
                    | Request::Save { .. }
                    | Request::Discard => recovery::Effect::Settled,
                    _ => recovery::Effect::Edit,
                };
                let before = self.session.revision().get();
                self.edit(request)?;
                self.track(effect, before);
                return Ok(view::Reply::View(Value::Null));
            }
        };
        Ok(view::Reply::Value(reply))
    }
}

/// Liest eine MIDI- oder MusicXML-Datei oder einen Projektordner als neues Stück mit Bericht.
fn foreign(path: &std::path::Path, take: musicxml::Take) -> Result<(Editor, Vec<String>)> {
    let unpacked = velin_format::muse::unpacked(path);
    let own = unpacked.as_deref().unwrap_or(path);
    if velin_format::muse::is_muse(own) {
        return muse::import(&velin_format::muse::read_muse(own)?, take);
    }
    if path.is_dir() {
        let loaded = velin_format::read_folder(path)?;
        let mut editor = Editor::around(DocumentSession::new(loaded.document)?, None);
        editor.snapshot()?;
        return Ok((editor, Vec::new()));
    }
    if let Some(own) = velin_format::foreign::read(path) {
        let own = own?;
        let (editor, mut lines) = musicxml::import_with(&own.root, take)?;
        // Die Tabulatur gehört hier dazu und ist kein Verlust.
        lines.retain(|l| !l.starts_with("Tabulatur neu"));
        lines.extend(own.lost);
        return Ok((editor, lines));
    }
    let mut start = [0; 4];
    let read = std::io::Read::read(&mut std::fs::File::open(path)?, &mut start)?;
    if start[..read] == *b"MThd" {
        let file = velin_midi::File::read(&std::fs::read(path)?)?;
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        midi::import(&file, &name)
    } else {
        let root = velin_format::xml::read_music_xml(path)?;
        match root.name.as_str() {
            "mei" => mei::import(&root, take),
            _ => musicxml::import_with(&root, take),
        }
    }
}
impl Editor {
    /// Eine andere Fassung nur zum Lesen.
    fn sibling(&self, path: &std::path::Path) -> Result<velin_model::Document> {
        let own = path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("velin"));
        match own {
            true => Ok(velin_format::read_velin(path)?.document),
            false => Ok(foreign(path, musicxml::Take::default())?
                .0
                .session
                .document()
                .clone()),
        }
    }
}
/// Was fremde Klangerzeuger und Effekte zu einer Wiedergabe beitragen.
#[derive(Default)]
pub(crate) struct Guests {
    pub instruments: Vec<(u16, Box<dyn velin_audio::Instrument>)>,
    pub effects: Vec<velin_audio::Placed>,
}
/// Alles, was ein Spieler braucht, unabhängig vom weiteren Schreiben. Den
/// Auftrag zu stellen kostet fast nichts, `player` darf auf einem anderen
/// Thread laufen und dort auch auf Klänge warten.
pub(crate) struct Order {
    document: velin_document::DocumentSnapshot,
    start: usize,
    speed: f64,
    /// Zeile, aus der nur ein Einsatz klingt.
    preview: Option<usize>,
    keys: Vec<(u8, u8)>,
    chord: String,
    knock: Option<velin_playback::Click>,
    transport: Transport,
    linear: bool,
    export: bool,
    desk: Arc<velin_audio::Desk>,
    practice: practice::Practice,
    bank: Option<Arc<velin_audio::Bank>>,
    fonts: Vec<(u16, Arc<velin_audio::Bank>)>,
    recorded: bool,
}
impl Order {
    /// Zum Vorhören genügt ein Instrument: das der Zeile oder das, zu dem das
    /// angeklickte Akkordsymbol gehört.
    pub(crate) fn only(&self, score: &velin_model::Score) -> Option<usize> {
        let staff = self.preview?;
        let mut parts = score.instruments.iter();
        let own = score
            .marks
            .iter()
            .find(|m| m.id().to_string() == self.chord);
        if let Some(velin_model::MarkScope::Instrument { instrument_id }) = own.map(|m| m.scope) {
            return parts.position(|part| part.id() == instrument_id);
        }
        let ends = parts.scan(0, |end, part| {
            *end += part.staves.len();
            Some(*end)
        });
        Some(ends.take_while(|end| *end <= staff).count())
    }
    pub(crate) fn player(self, guests: Guests) -> Option<velin_audio::Player> {
        // Zum Vorhören zählt nur, was an dieser Stelle klingt.
        let only = self.only(self.document.document().scores.first()?);
        let only = only.map(|part| (part, self.start));
        let sounding = repeats::kept(&self.document.shared_document(), only).ok()?;
        let score = sounding.scores.first()?;
        let (start, speed) = (self.start, self.speed);
        let recorded = self.transport.recorded();
        let timeline = if let Some(click) = self.knock.filter(|_| self.preview.is_some()) {
            Ok(velin_playback::Timeline::sample_click(score, click))
        } else if self.preview.is_some() && !self.chord.is_empty() {
            let mut marks = score.marks.iter().map(velin_model::Mark::id);
            let own = marks.find(|id| id.to_string() == self.chord)?;
            velin_playback::Timeline::chord(score, own)
        } else if let Some(staff) = self.preview.filter(|_| !self.keys.is_empty()) {
            velin_playback::Timeline::strike(score, staff, start, &self.keys)
        } else if self.preview.is_some() {
            velin_playback::Timeline::piano(score, start, speed, self.preview)
        } else if recorded.is_some() && !self.export {
            self.transport.along(score, start, speed)
        } else {
            let mut options = self.transport.options(self.linear, self.export);
            if self.practice.cues {
                (options.click, options.count) = (true, 1);
            }
            let line = velin_playback::Timeline::play(score, start, speed, options);
            line.map(|mut line| {
                if self.practice.cues {
                    let part = self.practice.part.unwrap_or(usize::MAX);
                    practice::announce(&mut line, part);
                }
                line
            })
        };
        let mut timeline = timeline.ok()?;
        if self.knock.is_none() {
            timeline.click = self.transport.sound;
        }
        let programs = score.instruments.iter().map(banks::program).collect();
        let mut seats = Vec::new();
        if self.recorded {
            seats = sounds::seats(score, self.only(score));
            seats.retain(|s| self.fonts.iter().all(|f| f.0 != s.channel));
        }
        let sounds = velin_audio::Sounds {
            bank: self.bank,
            fonts: self.fonts,
            seats,
            programs,
            guests: guests.instruments,
            effects: guests.effects,
            tuning: mixer::offsets(sounding.mixer.tuning),
        };
        let mut player = velin_audio::Player::with(timeline, self.desk, sounds);
        if self.export {
            player.align_export();
        }
        Some(player)
    }
}
impl Editor {
    pub(crate) fn order(
        &self,
        start: usize,
        speed: f64,
        preview: Option<usize>,
        export: bool,
    ) -> Option<Order> {
        let recorded = self.transport.recorded();
        let mut document = self.session.snapshot();
        if let Some(lane) = recorded.filter(|_| preview.is_none() && !export) {
            let own = self.backing(lane).ok()?;
            document =
                velin_document::DocumentSnapshot::from_document(self.session.revision(), own);
        }
        let shown = self.lens.staves(document.document().scores.first()?);
        // Eine Ausgabe behält ihre Werte, das Hören folgt den Reglern.
        let practice = if export {
            self.practice.take()
        } else {
            practice::Practice::default()
        };
        let desk = Arc::new(self.desk(practice, export).ok()?);
        if !export {
            if preview.is_none() {
                desk.light(self.transport.solo);
            }
            self.desk.replace(desk.clone());
        }
        Some(Order {
            start,
            speed,
            preview: preview.and_then(|staff| shown.get(staff).copied()),
            keys: self.audition.take(),
            chord: self.harmony.take(),
            knock: self.knock.take(),
            transport: self.transport,
            linear: self.linear,
            export,
            desk,
            practice,
            bank: self.bank.clone(),
            fonts: self.banks(document.document()).0,
            recorded: self.recorded,
            document,
        })
    }
    #[cfg(test)]
    pub(crate) fn player(
        &self,
        start: usize,
        speed: f64,
        preview: Option<usize>,
        export: bool,
        guests: Guests,
    ) -> Option<velin_audio::Player> {
        self.order(start, speed, preview, export)?.player(guests)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const E: usize = TickGrid::EIGHTH;
    #[test]
    fn edit_selection_and_reject_invalid_commands() -> Result<()> {
        let mut editor = Editor::new()?;
        let send = |editor: &mut Editor, cmd: Value| editor.request(cmd.to_string().as_bytes());
        for slot in [0, 2].map(|slot| slot * E) {
            editor.edit(Request::Insert(notes::Insert {
                stroke: None,
                push: false,
                triplet: false,
                tuplet: None,
                dotted: 0,
                lane: 0.into(),
                slot,
                alter: None,
                pitch: Some(0),
                length: -2,
            }))?;
        }
        let before = editor.snapshot()?;
        for cmd in [
            json!({"op":"resize","staff":0,"slot":E,"length":0}),
            json!({"op":"move","staff":0,"slot":0,"pitch":0,"delta":64}),
            json!({"op":"delete","staff":2,"slot":0}),
        ] {
            assert!(send(&mut editor, cmd)["error"].is_string());
            assert_eq!(editor.snapshot()?, before);
        }
        editor.edit(Request::Resize(notes::Resize {
            rest: false,
            dotted: 0,
            lane: 0.into(),
            slot: 0,
            length: -3,
        }))?;
        editor.edit(Request::Move(notes::Repitch {
            lane: 0.into(),
            slot: 0,
            pitch: 0,
            alter: None,
            delta: 1,
        }))?;
        assert_eq!(editor.snapshot()?["events"][0]["pitches"], json!([1]));
        editor.edit(Request::Undo)?;
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["events"], before["events"]);
        Ok(())
    }
    #[test]
    fn scaled_clipboard_and_repeat_are_atomic() -> Result<()> {
        let mut e = Editor::new()?;
        for slot in [0, 2, 4, 6].map(|slot| slot * E) {
            e.edit(Request::Insert(notes::Insert {
                stroke: None,
                push: false,
                triplet: false,
                tuplet: None,
                lane: 0.into(),
                slot,
                dotted: 0,
                pitch: Some(0),
                alter: Some(-1),
                length: -2,
            }))?;
        }
        let rev = e.session.revision();
        e.edit(Request::Copy {
            lane: 0.into(),
            slot: 0,
            last: 6 * E,
        })?;
        assert_eq!(e.session.revision(), rev);
        // Einen vierfachen Wert gibt es nicht.
        let wrong = Request::Paste {
            lane: 0.into(),
            slot: 8 * E,
            scale: 2,
        };
        assert!(e.edit(wrong).is_err());
        assert_eq!(e.session.revision(), rev);
        e.edit(Request::Paste {
            lane: 1.into(),
            slot: 0,
            scale: -1,
        })?;
        let source = &e.session.document().scores[0].instruments[0].staves;
        let old = &source[0].measures[0].voices.voices[0][0];
        let new = &source[1].measures[0].voices.voices[0][0];
        assert_ne!(old.id(), new.id());
        let (EventKind::Chord { heads: a }, EventKind::Chord { heads: b }) = (&old.kind, &new.kind)
        else {
            panic!()
        };
        assert_eq!(a[0].sounding, b[0].sounding);
        assert_ne!(a[0].id(), b[0].id());
        assert_eq!(new.id(), b[0].chord_id);
        let pasted = new.id();
        assert_eq!(e.snapshot()?["events"][7]["slot"], 3 * E);
        e.edit(Request::Undo)?;
        assert_eq!(e.snapshot()?["events"].as_array().unwrap().len(), 4);
        e.edit(Request::Redo)?;
        assert_eq!(
            e.session.document().scores[0].instruments[0].staves[1].measures[0]
                .voices
                .voices[0][0]
                .id(),
            pasted
        );
        e.edit(Request::Repeat {
            lane: 1.into(),
            slot: 0,
            last: E,
        })
        .expect_err("occupied");
        e.edit(Request::Repeat {
            lane: 1.into(),
            slot: 0,
            last: 3 * E,
        })?;
        e.edit(Request::New)?;
        e.edit(Request::Paste {
            lane: 0.into(),
            slot: 0,
            scale: 1,
        })?;
        let snap = e.snapshot()?;
        assert_eq!(snap["events"][3]["slot"], 12 * E);
        assert_eq!(snap["events"][3]["ticks"], 4 * E);
        assert_eq!(snap["events"][3]["alterations"][0], -1);
        Ok(())
    }
    #[test]
    fn clipboard_protects_gaps_and_preserves_chords_and_rests() -> Result<()> {
        let mut e = Editor::new()?;
        for (slot, pitch) in [(0, Some(0)), (0, Some(2)), (4 * E, None), (10 * E, Some(1))] {
            e.edit(Request::Insert(notes::Insert {
                stroke: None,
                push: false,
                triplet: false,
                tuplet: None,
                lane: 0.into(),
                slot,
                dotted: 0,
                pitch,
                alter: None,
                length: -2,
            }))?;
        }
        e.edit(Request::Copy {
            lane: 0.into(),
            slot: 0,
            last: 4 * E,
        })?;
        // Was im Weg steht, weicht: die Note auf Achtel zehn.
        let before = e.snapshot()?;
        e.edit(Request::Paste {
            lane: 0.into(),
            slot: 8 * E,
            scale: 0,
        })?;
        let after = e.snapshot()?;
        let slots = after["events"].as_array().unwrap().iter();
        let slots: Vec<_> = slots
            .map(|e| e["slot"].as_u64().unwrap() as usize)
            .collect();
        assert_eq!(slots, [0, 4 * E, 8 * E, 12 * E]);
        e.edit(Request::Undo)?;
        assert_eq!(e.snapshot()?["events"], before["events"]);
        e.edit(Request::Repeat {
            lane: 0.into(),
            slot: 0,
            last: 4 * E,
        })
        .expect_err("end occupied");
        e.edit(Request::Paste {
            lane: 1.into(),
            slot: 8 * E,
            scale: 0,
        })?;
        let result = e.snapshot()?;
        assert_eq!(result["events"][3]["pitches"], json!([0, 2]));
        assert_eq!(result["events"][4]["pitches"], json!([]));
        assert_eq!(result["events"][4]["slot"], 12 * E);
        Ok(())
    }
    #[test]
    fn accidental_memory_and_erase() -> Result<()> {
        let mut editor = Editor::new()?;
        for slot in [0, 2, 8].map(|slot| slot * E) {
            editor.edit(Request::Insert(notes::Insert {
                stroke: None,
                push: false,
                triplet: false,
                tuplet: None,
                dotted: 0,
                lane: 0.into(),
                slot,
                pitch: Some(3),
                length: -2,
                alter: (slot == 0).then_some(1),
            }))?;
        }
        let notes = editor.snapshot()?["events"].clone();
        for (i, expected) in [1, 1, 0].into_iter().enumerate() {
            assert_eq!(notes[i]["alterations"], json!([expected]));
        }
        editor.edit(Request::Erase {
            lane: 0.into(),
            slot: 0,
            pitch: 3,
            head: None,
        })?;
        assert_eq!(editor.snapshot()?["events"][0]["pitches"], json!([]));
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["events"], notes);
        editor.edit(Request::Redo)?;
        editor.edit(Request::Insert(notes::Insert {
            stroke: None,
            push: false,
            triplet: false,
            tuplet: None,
            dotted: 0,
            lane: 0.into(),
            slot: 0,
            pitch: Some(6),
            alter: Some(-1),
            length: -2,
        }))?;
        assert_eq!(editor.snapshot()?["events"][0]["alterations"], json!([-1]));
        Ok(())
    }
    #[test]
    fn grow_and_shrink_preserves_the_next_measure_and_its_anchors() -> Result<()> {
        let mut e = Editor::create(2, "6/8", "Ballade", &["piano".into()])?;
        e.edit(Request::Insert(notes::Insert {
            stroke: None,
            push: false,
            triplet: false,
            tuplet: None,
            slot: 6 * E,
            pitch: Some(0),
            lane: 1.into(),
            length: -2,
            dotted: 1,
            alter: None,
        }))?;
        expression::command(&mut e.session, 1, 6 * E, None, "mf")?;
        let initial = e.snapshot()?;
        e.edit(Request::Extend {
            after: 0,
            count: 31,
            before: false,
        })?;
        let grown = e.snapshot()?;
        assert_eq!(grown["events"][0]["slot"], 192 * E);
        assert_eq!(grown["marks"][0]["slot"], 192 * E);
        let id = e.session.document().scores[0].measures[16].id();
        e.edit(Request::Undo)?;
        assert_eq!(e.snapshot()?["bars"], initial["bars"]);
        e.edit(Request::Redo)?;
        assert_eq!(e.session.document().scores[0].measures[16].id(), id);
        assert!(
            e.edit(Request::Removebar {
                bar: 32,
                last: None,
                full: false
            })
            .is_err()
        );
        assert!(
            e.edit(Request::Extend {
                after: 0,
                count: usize::MAX,
                before: false
            })
            .is_err()
        );
        assert_eq!(e.snapshot()?, grown);
        e.edit(Request::Removebar {
            bar: 31,
            last: None,
            full: false,
        })?;
        assert_eq!(e.snapshot()?["events"][0]["slot"], 186 * E);
        e.edit(Request::Undo)?;
        assert_eq!(e.snapshot()?["events"], grown["events"]);
        Ok(())
    }
    #[test]
    fn dotted_values_survive_editing_and_playback() -> Result<()> {
        let mut editor = Editor::new()?;
        let here = meter::Wanted {
            alone: None,
            first: 0,
            last: 0,
            preview: false,
            flow: false,
        };
        meter::change(&mut editor.session, &here, "6/8")?;
        for slot in [0, 3].map(|slot| slot * E) {
            editor.edit(Request::Insert(notes::Insert {
                stroke: None,
                push: false,
                triplet: false,
                tuplet: None,
                lane: 0.into(),
                slot,
                dotted: 1,
                pitch: Some(0),
                alter: None,
                length: -2,
            }))?;
        }
        let snapshot = editor.snapshot()?;
        assert_eq!(snapshot["events"][0]["ticks"], 3 * E);
        // Ein längerer Wert verdrängt die zweite Note.
        editor.edit(Request::Resize(notes::Resize {
            rest: false,
            lane: 0.into(),
            slot: 0,
            length: -1,
            dotted: 1,
        }))?;
        let longer = editor.snapshot()?;
        assert_eq!(longer["events"][0]["ticks"], 6 * E);
        assert_eq!(longer["events"].as_array().unwrap().len(), 1);
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["events"], snapshot["events"]);
        let plan =
            velin_playback::Timeline::piano(&editor.session.document().scores[0], 0, 1., None)?;
        assert_eq!(
            (plan.notes[0].end, plan.notes[1].start, plan.end),
            (33120, 36000, 72000)
        );
        Ok(())
    }
    #[test]
    fn piano_edits_and_file_round_trip() -> Result<()> {
        let mut editor = Editor::new()?;
        editor.edit(Request::Credits {
            title: "Morgenlicht".into(),
            author: "A. Bach".into(),
        })?;
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["title"], "Ohne Titel");
        editor.edit(Request::Redo)?;
        for pitch in [0, 2, 4] {
            editor.edit(Request::Insert(notes::Insert {
                stroke: None,
                push: false,
                triplet: false,
                tuplet: None,
                dotted: 0,
                lane: 0.into(),
                slot: 0,
                alter: None,
                pitch: Some(pitch),
                length: -2,
            }))?;
        }
        editor.edit(Request::Insert(notes::Insert {
            stroke: None,
            push: false,
            triplet: false,
            tuplet: None,
            dotted: 0,
            lane: 1.into(),
            slot: 127 * E,
            alter: None,
            pitch: None,
            length: -3,
        }))?;
        let path = std::env::temp_dir().join(format!("{}.velin", id()?));
        editor.edit(Request::Save { path: path.clone() })?;
        let saved = editor.snapshot()?["events"].clone();
        assert_eq!(saved[0]["pitches"], json!([0, 2, 4]));
        editor.edit(Request::Delete(notes::Place {
            lane: 0.into(),
            slot: 0,
        }))?;
        editor.edit(Request::Undo)?;
        assert_eq!(editor.snapshot()?["events"], saved);
        editor.edit(Request::Redo)?;
        editor.edit(Request::Open { path: path.clone() })?;
        assert_eq!(editor.snapshot()?["events"], saved);
        assert_eq!(editor.snapshot()?["title"], "Morgenlicht");
        assert_eq!(editor.snapshot()?["author"], "A. Bach");
        std::fs::remove_file(path)?;
        Ok(())
    }
}
