//! Dokument, Satz, Instrument, Zeile, Takt und Stimmen nach D01.

use crate::ObjectId;
use crate::TimeSignature;
use crate::anchor::TimeAnchor;
use crate::attributes::{ClefChange, KeyChange};
use crate::content::Event;
use crate::error::ModelError;
use crate::form::{FormLink, TimeTrack};
use crate::frame::Frame;
use crate::kit::Kit;
use crate::mark::Mark;
use crate::meter::Measure;
use crate::mixer::Mixer;
use crate::pitch::{PlayingRange, Transposition};
use crate::resource::Resource;
use crate::rhythm::Tuplet;
use crate::style::Style;
use crate::view::ScoreView;
use velin_time::Rational64;

/// Version des Dokumentmodells.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SchemaVersion {
    major: u16,
    minor: u16,
}

impl SchemaVersion {
    /// Die aktuelle Schemaversion 1.0.
    pub const CURRENT: Self = Self { major: 1, minor: 0 };

    /// Erzeugt eine Schemaversion.
    #[must_use]
    pub const fn new(major: u16, minor: u16) -> Self {
        Self { major, minor }
    }

    /// Gibt die Hauptversion zurück.
    #[must_use]
    pub const fn major(self) -> u16 {
        self.major
    }

    /// Gibt die Nebenversion zurück.
    #[must_use]
    pub const fn minor(self) -> u16 {
        self.minor
    }
}

/// Ein frei benanntes Feld der Werkangaben, etwa „Werkverzeichnis“.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetadataField {
    /// Name des Felds.
    pub name: String,
    /// Wert des Felds.
    pub value: String,
}

/// Dokumentmetadaten nach D01.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Metadata {
    /// Titel des Dokuments.
    pub title: String,
    /// Optionaler Untertitel.
    pub subtitle: Option<String>,
    /// Autor oder Komponist.
    pub author: String,
    /// Rechtehinweis.
    pub rights: String,
    /// Sprache des Dokuments.
    pub language: String,
    /// Textdichter.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lyricist: String,
    /// Eigene Felder in ihrer Reihenfolge.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<MetadataField>,
}

impl Metadata {
    /// Erzeugt Metadaten mit Titel, Autor, Rechte und Sprache.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        author: impl Into<String>,
        rights: impl Into<String>,
        language: impl Into<String>,
    ) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            author: author.into(),
            rights: rights.into(),
            language: language.into(),
            lyricist: String::new(),
            fields: Vec::new(),
        }
    }
}

/// Ein Dokument mit geordneten Sätzen und verknüpften Ansichten.
///
/// Die Ansichten enthalten keine zweite Kopie der Musik; sie referenzieren
/// Sätze, Zeilen und Stimmmasken. Die Masteransicht wird über
/// [`Document::master_view`] festgelegt.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Document {
    id: ObjectId,
    /// Schemaversion der Dokumentdaten.
    pub schema: SchemaVersion,
    /// Metadaten des Dokuments.
    pub metadata: Metadata,
    /// Verzeichnis der verfügbaren Stile.
    pub styles: Vec<Style>,
    /// Der Stil des Dokuments.
    pub style: Option<ObjectId>,
    /// Die Masteransicht, sofern das Dokument vollständig aufgebaut ist.
    pub master_view: Option<ObjectId>,
    /// Geordnete Sätze; jeder Satz besitzt mindestens einen Takt und ein
    /// Instrument.
    pub scores: Vec<Score>,
    /// Master- und Auszugsansichten.
    pub views: Vec<ScoreView>,
    /// Mixer des Dokuments.
    pub mixer: Mixer,
    /// Ressourcenverzeichnis des Dokuments.
    pub resources: Vec<Resource>,
}

impl Document {
    /// Erzeugt ein Dokument mit leerer Satz- und Ansichtsliste.
    ///
    /// Das Dokument ist erst nach dem Befüllen und Prüfen durch die
    /// Modellvalidierung vollständig.
    #[must_use]
    pub fn new(id: ObjectId, metadata: Metadata) -> Self {
        Self {
            id,
            schema: SchemaVersion::CURRENT,
            metadata,
            styles: Vec::new(),
            style: None,
            master_view: None,
            scores: Vec::new(),
            views: Vec::new(),
            mixer: Mixer::default(),
            resources: Vec::new(),
        }
    }

    /// Gibt die Identität des Dokuments zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Stimme 1 bis 4 innerhalb einer Notenzeile.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "u8")]
pub struct VoiceNumber(u8);

impl TryFrom<u8> for VoiceNumber {
    type Error = ModelError;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl VoiceNumber {
    /// Stimme 1.
    pub const ONE: Self = Self(1);
    /// Stimme 2.
    pub const TWO: Self = Self(2);
    /// Stimme 3.
    pub const THREE: Self = Self(3);
    /// Stimme 4.
    pub const FOUR: Self = Self(4);

    /// Erzeugt eine Stimme 1 bis 4.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidVoice`] außerhalb von 1 bis 4.
    pub fn new(value: u8) -> Result<Self, ModelError> {
        if (1..=4).contains(&value) {
            Ok(Self(value))
        } else {
            Err(ModelError::InvalidVoice(value))
        }
    }

    /// Gibt die Stimme als Zahl 1 bis 4 zurück.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }

    /// Gibt den nullbasierten Index 0 bis 3 zurück.
    #[must_use]
    pub const fn index(self) -> usize {
        (self.0 - 1) as usize
    }
}

/// Die vier festen Stimmen einer Notenzeile eines Takts.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Voices {
    /// Die vier Stimmen in der Reihenfolge 1 bis 4.
    pub voices: [Vec<Event>; 4],
}

impl Default for Voices {
    fn default() -> Self {
        Self {
            voices: std::array::from_fn(|_| Vec::new()),
        }
    }
}

impl Voices {
    /// Erzeugt vier leere Stimmen.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Gibt die Ereignisse einer Stimme zurück.
    #[must_use]
    pub fn events(&self, voice: VoiceNumber) -> &[Event] {
        &self.voices[voice.index()]
    }

    /// Gibt die Ereignisse einer Stimme veränderlich zurück.
    #[must_use]
    pub fn events_mut(&mut self, voice: VoiceNumber) -> &mut Vec<Event> {
        &mut self.voices[voice.index()]
    }
}

/// Art einer Notenzeile.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum StaffFamily {
    /// Gewöhnliche Notenschrift.
    Standard,
    /// Tabulatur.
    Tab,
    /// Schlagwerk.
    Percussion,
    /// Mensuralnotation.
    Mensural,
}

/// Zeilentyp mit fester Linienzahl.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StaffType {
    family: StaffFamily,
    line_count: u8,
    /// Abstand der Linien in Prozent des üblichen.
    #[serde(default = "usual_spacing", skip_serializing_if = "is_usual_spacing")]
    spacing: u8,
    /// Tabulatur mit Hälsen, Balken und Pausen statt reiner Bundzahlen.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    rhythm: bool,
}
const fn usual_spacing() -> u8 {
    100
}
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_usual_spacing(spacing: &u8) -> bool {
    *spacing == 100
}
/// Anderer Zeilentyp ab einem Takt.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StaffTypeChange {
    /// Takt, an dessen Anfang der Typ beginnt.
    pub measure_id: ObjectId,
    /// Neuer Typ.
    pub staff_type: StaffType,
}

impl StaffType {
    /// Erzeugt einen Zeilentyp.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidStaffLineCount`] außerhalb von 1 bis 16.
    pub fn new(family: StaffFamily, line_count: u8) -> Result<Self, ModelError> {
        if (1..=16).contains(&line_count) {
            Ok(Self {
                family,
                line_count,
                spacing: 100,
                rhythm: false,
            })
        } else {
            Err(ModelError::InvalidStaffLineCount(line_count))
        }
    }

    /// Gibt die Zeilenart zurück.
    #[must_use]
    pub const fn family(self) -> StaffFamily {
        self.family
    }

    /// Gibt die Linienzahl zurück.
    #[must_use]
    pub const fn line_count(self) -> u8 {
        self.line_count
    }
    /// Abstand der Linien in Prozent des üblichen.
    #[must_use]
    pub const fn spacing(self) -> u8 {
        self.spacing
    }
    /// Ob eine Tabulatur Hälse, Balken und Pausen zeigt.
    #[must_use]
    pub const fn rhythm(self) -> bool {
        self.rhythm
    }
    /// Derselbe Typ mit anderem Abstand und Rhythmusbild.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidStaffLineCount`] außerhalb von 50 bis 250
    /// Prozent.
    pub fn styled(self, spacing: u8, rhythm: bool) -> Result<Self, ModelError> {
        if (50..=250).contains(&spacing) {
            Ok(Self {
                spacing,
                rhythm,
                ..self
            })
        } else {
            Err(ModelError::InvalidStaffLineCount(spacing))
        }
    }
}

/// Inhalt einer Notenzeile in einem Takt.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StaffMeasure {
    /// Die Identität des globalen Takts.
    pub measure_id: ObjectId,
    /// Die vier Stimmen dieses Takts.
    pub voices: Voices,
    /// Eigene Taktart dieser Zeile. Sie füllt genau die Dauer der gemeinsamen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local: Option<TimeSignature>,
}

impl StaffMeasure {
    /// Erzeugt einen leeren Taktinhalt für eine Zeile.
    #[must_use]
    pub fn empty(measure_id: ObjectId) -> Self {
        Self {
            measure_id,
            voices: Voices::empty(),
            local: None,
        }
    }

    /// Klingende Dauer eines geschriebenen Werts gegenüber der gewöhnlichen.
    ///
    /// # Errors
    ///
    /// Liefert einen Zeitfehler, wenn das Verhältnis nicht darstellbar ist.
    pub fn share(&self, nominal: &TimeSignature) -> Result<Rational64, velin_time::TimeError> {
        match &self.local {
            Some(own) => nominal.duration().checked_div(own.duration()),
            None => Rational64::new(1, 1),
        }
    }
}

/// Eine Notenzeile eines Instruments.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Staff {
    id: ObjectId,
    /// Eigentümer der Zeile.
    pub owner_instrument: ObjectId,
    /// Zeilentyp und Linienzahl.
    pub staff_type: StaffType,
    /// Lokale Taktspur; sie muss dieselbe Reihenfolge wie die Takte des Satzes
    /// besitzen.
    pub measures: Vec<StaffMeasure>,
    /// Notenschlüsselspur der Zeile.
    pub clef_track: Vec<ClefChange>,
    /// Tonartspur der Zeile.
    pub key_track: Vec<KeyChange>,
    /// Optionale gemeinsame musikalische Quelle einer verknüpften Zeile.
    ///
    /// Eine verknüpfte Zeile enthält keine eigenen Ereignisse. Ihre lokalen
    /// Zeilenattribute bleiben gespeichert; die Ereignisse werden aus der
    /// Quelle aufgelöst.
    pub source: Option<ObjectId>,
    /// Weitere Zeilentypen ab späteren Takten, nach Takten geordnet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub type_track: Vec<StaffTypeChange>,
}

impl Staff {
    /// Erzeugt eine leere Notenzeile.
    #[must_use]
    pub fn new(id: ObjectId, owner_instrument: ObjectId, staff_type: StaffType) -> Self {
        Self {
            id,
            owner_instrument,
            staff_type,
            measures: Vec::new(),
            clef_track: Vec::new(),
            key_track: Vec::new(),
            source: None,
            type_track: Vec::new(),
        }
    }
    /// Zeilentyp in einem Takt, gezählt ab 0.
    #[must_use]
    pub fn type_at(&self, bar: usize) -> StaffType {
        if self.type_track.is_empty() {
            return self.staff_type;
        }
        let bars = self.measures.iter().take(bar + 1).rev();
        let mut own = bars.filter_map(|m| {
            let mut track = self.type_track.iter();
            track.find(|c| c.measure_id == m.measure_id)
        });
        own.next().map_or(self.staff_type, |c| c.staff_type)
    }

    /// Gibt die Identität der Zeile zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }

    /// Gibt zurück, ob die Zeile mit einer anderen Zeile verknüpft ist.
    #[must_use]
    pub const fn is_linked(&self) -> bool {
        self.source.is_some()
    }
}

/// Ein Eintrag in der Wechselspur eines Instruments.
///
/// Ein Wechsel gilt ab dem Ereignisgrenzanker bis zum nächsten Wechsel oder
/// bis zu seinem optionalen Ende. Klangprofil, Transposition und Spielbereich
/// werden mitgeführt; die klingende Umdeutung folgt in der Instrumenten- und
/// Wiedergabeetappe.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InstrumentChange {
    id: ObjectId,
    /// Beginn des Wechsels.
    pub start: TimeAnchor,
    /// Optionales Ende; bei Fehlen gilt der Wechsel bis zum nächsten Wechsel.
    pub end: Option<TimeAnchor>,
    /// Neues Klangprofil.
    pub profile_id: String,
    /// Transposition des neuen Instruments.
    pub transposition: Transposition,
    /// Optionaler neuer Spielbereich.
    pub playing_range: Option<PlayingRange>,
    /// Klang des vorangehenden Instruments beim Ende erhalten.
    pub preserve_sound: bool,
    /// Eigene Beschriftung wie „Solo“, sonst der Name des Instruments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

impl InstrumentChange {
    /// Erzeugt einen Instrumentenwechsel.
    #[must_use]
    pub fn new(id: ObjectId, start: TimeAnchor, profile_id: impl Into<String>) -> Self {
        Self {
            id,
            start,
            end: None,
            profile_id: profile_id.into(),
            transposition: Transposition::IDENTITY,
            playing_range: None,
            preserve_sound: true,
            label: None,
        }
    }

    /// Gibt die Identität des Wechsels zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Ein Instrument mit geordneten Notenzeilen.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Instrument {
    id: ObjectId,
    /// Stabile Kennung des Instrumentprofils.
    pub profile_id: String,
    /// Langer Name.
    pub long_name: String,
    /// Kurzer Name.
    pub short_name: String,
    /// Geordnete Zeilen des Instruments.
    pub staves: Vec<Staff>,
    /// Transposition des Instruments.
    pub transposition: Transposition,
    /// Einfacher und erweiterter Spielbereich.
    pub playing_range: Option<PlayingRange>,
    /// Geordnete Wechselspur.
    pub change_lane: Vec<InstrumentChange>,
    /// Klangkanal im Mixer des Dokuments.
    pub sound_channel: Option<ObjectId>,
    /// Solistisches Hervorhebungsflag.
    pub solo: bool,
    /// Schläge eines Schlagwerksets, sonst nichts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kit: Option<Kit>,
    /// Eigene Saiten und Kapodaster, sonst gelten die des Profils.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strings: Option<crate::Strings>,
}

impl Instrument {
    /// Erzeugt ein Instrument ohne Zeilen.
    #[must_use]
    pub fn new(
        id: ObjectId,
        profile_id: impl Into<String>,
        long_name: impl Into<String>,
        short_name: impl Into<String>,
        transposition: Transposition,
    ) -> Self {
        Self {
            id,
            profile_id: profile_id.into(),
            long_name: long_name.into(),
            short_name: short_name.into(),
            staves: Vec::new(),
            transposition,
            playing_range: None,
            change_lane: Vec::new(),
            sound_channel: None,
            solo: false,
            kit: None,
            strings: None,
        }
    }

    /// Gibt die Identität des Instruments zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Ein Abschnitt innerhalb eines Satzes.
///
/// Ein Abschnitt beginnt an einem Takt und kann Nummerierung, Langnamen und
/// eine Pause vor dem Abschnitt neu starten.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Section {
    id: ObjectId,
    /// Name des Abschnitts.
    pub name: String,
    /// Erster Takt des Abschnitts.
    pub start_measure: ObjectId,
    /// Nummerierung am Abschnittsbeginn neu starten.
    pub restart_measure_numbering: bool,
    /// Langnamen am Abschnittsbeginn neu starten.
    pub restart_staff_names: bool,
    /// Optionale Pause vor dem Abschnitt in Sekunden.
    pub pause_before_seconds: Option<Rational64>,
    /// Der Name dient nur der Übersicht und steht nicht in den Noten.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub untitled: bool,
}

impl Section {
    /// Erzeugt einen Abschnitt.
    #[must_use]
    pub fn new(id: ObjectId, name: impl Into<String>, start_measure: ObjectId) -> Self {
        Self {
            id,
            name: name.into(),
            start_measure,
            restart_measure_numbering: false,
            restart_staff_names: false,
            pause_before_seconds: None,
            untitled: false,
        }
    }

    /// Gibt die Identität des Abschnitts zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}

/// Ein Satz mit globalen Takten und geordneten Instrumenten.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Score {
    id: ObjectId,
    /// Name des Satzes.
    pub name: String,
    /// Globale Takte mit synchronisierten Zeitgrenzen.
    pub measures: Vec<Measure>,
    /// Geordnete Instrumente mit ihren Notenzeilen.
    pub instruments: Vec<Instrument>,
    /// Geordnete Abschnitte.
    pub sections: Vec<Section>,
    /// Teilungen im Satz.
    pub tuplets: Vec<Tuplet>,
    /// Zeichen und Linien im Satz.
    pub marks: Vec<Mark>,
    /// Globale Zeitspuren.
    pub time_tracks: Vec<TimeTrack>,
    /// Formeinträge und Formverbindungen.
    pub form_links: Vec<FormLink>,
    /// Rahmen vor Takten und nach dem Ende, in ihrer Reihenfolge.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frames: Vec<Frame>,
}

impl Score {
    /// Erzeugt einen leeren Satz.
    #[must_use]
    pub fn new(id: ObjectId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            measures: Vec::new(),
            instruments: Vec::new(),
            sections: Vec::new(),
            tuplets: Vec::new(),
            marks: Vec::new(),
            time_tracks: Vec::new(),
            form_links: Vec::new(),
            frames: Vec::new(),
        }
    }

    /// Gibt die Identität des Satzes zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }

    /// Gibt den Index eines Takts zurück.
    #[must_use]
    pub fn measure_index(&self, measure_id: ObjectId) -> Option<usize> {
        self.measures
            .iter()
            .position(|measure| measure.id() == measure_id)
    }

    /// Alle Notenzeilen von oben nach unten über alle Instrumente.
    pub fn staves(&self) -> impl Iterator<Item = &Staff> {
        self.instruments.iter().flat_map(|i| &i.staves)
    }

    /// Notenzeile nach ihrer Nummer von oben.
    #[must_use]
    pub fn staff_at(&self, index: usize) -> Option<&Staff> {
        self.staves().nth(index)
    }

    /// Instrument, zu dem eine Notenzeile gehört.
    #[must_use]
    pub fn instrument_at(&self, index: usize) -> Option<&Instrument> {
        let mut lines = self
            .instruments
            .iter()
            .flat_map(|i| i.staves.iter().map(move |_| i));
        lines.nth(index)
    }

    /// Instrumentenwechsel, der in einem Takt gilt. Wechsel beginnen am
    /// Taktanfang.
    #[must_use]
    pub fn change_at<'a>(
        &self,
        instrument: &'a Instrument,
        bar: usize,
    ) -> Option<&'a InstrumentChange> {
        let place = |time: TimeAnchor| self.measure_index(time.measure_id()?);
        let mut own = instrument.change_lane.iter().rev();
        let last = own.find(|c| place(c.start).is_some_and(|b| b <= bar))?;
        let over = last.end.and_then(place).is_some_and(|b| b <= bar);
        (!over).then_some(last)
    }
    /// Transposition einer Zeile in einem Takt.
    #[must_use]
    pub fn transposition_at(&self, staff: usize, bar: usize) -> Transposition {
        let Some(own) = self.instrument_at(staff) else {
            return Transposition::IDENTITY;
        };
        self.change_at(own, bar)
            .map_or(own.transposition, |c| c.transposition)
    }
    /// Sucht eine Zeile im Satz.
    #[must_use]
    pub fn staff(&self, staff_id: ObjectId) -> Option<&Staff> {
        self.instruments
            .iter()
            .flat_map(|instrument| instrument.staves.iter())
            .find(|staff| staff.id() == staff_id)
    }

    /// Sucht ein Instrument im Satz.
    #[must_use]
    pub fn instrument(&self, instrument_id: ObjectId) -> Option<&Instrument> {
        self.instruments
            .iter()
            .find(|instrument| instrument.id() == instrument_id)
    }
}
