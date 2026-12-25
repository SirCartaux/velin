//! Taktarten, Taktgruppen und Taktgrenzen nach D01/D02.

use crate::ObjectId;
use crate::error::ModelError;
use velin_time::{Rational64, TimeError};

/// Eine Gruppe einer Taktart, etwa `3` in `3+2/8`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub struct MeterGroup {
    count: u16,
    denominator: u16,
    duration: Rational64,
}

impl<'de> serde::Deserialize<'de> for MeterGroup {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Raw {
            count: u16,
            denominator: u16,
            duration: Rational64,
        }
        let raw = Raw::deserialize(deserializer)?;
        let value = Self::new(raw.count, raw.denominator).map_err(serde::de::Error::custom)?;
        if raw.duration != value.duration {
            return Err(serde::de::Error::custom("Inconsistent MeterGroup.duration"));
        }
        Ok(value)
    }
}

impl MeterGroup {
    /// Erzeugt eine Taktartgruppe.
    ///
    /// Zähler und Nenner liegen nach D03 zwischen 1 und 1024.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidMeterGroup`] außerhalb dieser Grenzen.
    pub fn new(count: u16, denominator: u16) -> Result<Self, ModelError> {
        if !(1..=1024).contains(&count) || !(1..=1024).contains(&denominator) {
            return Err(ModelError::InvalidMeterGroup { count, denominator });
        }
        let duration = Rational64::new(i64::from(count), i64::from(denominator))?;
        Ok(Self {
            count,
            denominator,
            duration,
        })
    }

    /// Gibt den Zähler der Gruppe zurück.
    #[must_use]
    pub const fn count(self) -> u16 {
        self.count
    }

    /// Gibt den Nenner der Gruppe zurück.
    #[must_use]
    pub const fn denominator(self) -> u16 {
        self.denominator
    }

    /// Gibt die exakte Dauer der Gruppe in ganzen Noten zurück.
    #[must_use]
    pub const fn duration(self) -> Rational64 {
        self.duration
    }
}

/// Eine Taktart als geordnete Liste von Gruppen.
///
/// Die Summe der Gruppen ist die nominelle Dauer. Additive Taktarten wie
/// `3+2+3/8` und zusammengesetzte Taktarten wie `2/4 + 3/8` werden als
/// getrennte Gruppen gespeichert. Ungewöhnliche Nenner bleiben als exakte
/// Brüche erhalten; die interne Schriftbasis ist eine spätere Darstellungsfrage
/// und verändert den Zeitwert nicht.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct TimeSignature {
    groups: Vec<MeterGroup>,
    duration: Rational64,
    /// C für 4/4 und durchgestrichenes C für 2/2 statt der Zahlen.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    classic: bool,
    /// Gedruckter Text statt der Zahlen, etwa `3+2/8` oder `5`. Leer steht
    /// für eine Taktart, die nicht gezeigt wird.
    #[serde(skip_serializing_if = "Option::is_none")]
    face: Option<String>,
}

impl<'de> serde::Deserialize<'de> for TimeSignature {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Raw {
            groups: Vec<MeterGroup>,
            duration: Rational64,
            #[serde(default)]
            classic: bool,
            #[serde(default)]
            face: Option<String>,
        }
        let raw = Raw::deserialize(deserializer)?;
        let mut value = Self::new(raw.groups).map_err(serde::de::Error::custom)?;
        if raw.classic {
            value = value.classic().map_err(serde::de::Error::custom)?;
        }
        if let Some(face) = raw.face {
            value = value.shown_as(face).map_err(serde::de::Error::custom)?;
        }
        if raw.duration != value.duration {
            return Err(serde::de::Error::custom(
                "Inconsistent TimeSignature.duration",
            ));
        }
        Ok(value)
    }
}

impl TimeSignature {
    /// Erzeugt eine Taktart aus mindestens einer Gruppe.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::EmptyTimeSignature`] bei einer leeren Liste und
    /// [`ModelError::TimeSignatureOverflow`], wenn die Summe nicht darstellbar
    /// ist.
    pub fn new(groups: Vec<MeterGroup>) -> Result<Self, ModelError> {
        if groups.is_empty() {
            return Err(ModelError::EmptyTimeSignature);
        }
        let mut duration = Rational64::ZERO;
        for group in &groups {
            duration = duration
                .checked_add(group.duration())
                .map_err(|_| ModelError::TimeSignatureOverflow)?;
        }
        Ok(Self {
            groups,
            duration,
            classic: false,
            face: None,
        })
    }

    /// Druckt einen eigenen Text, leer bleibt die Taktart unsichtbar. Die
    /// Länge des Takts und seine Zählgruppen ändern sich nicht.
    ///
    /// # Errors
    ///
    /// Erlaubt sind Zahlen und Pluszeichen, dazu ein Nenner hinter `/`.
    pub fn shown_as(mut self, face: impl Into<String>) -> Result<Self, ModelError> {
        let face = face.into();
        let part = |text: &str| {
            let mut numbers = text.split('+');
            numbers.all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        };
        let (top, bottom) = match face.split_once('/') {
            Some((top, bottom)) => (top, Some(bottom)),
            None => (face.as_str(), None),
        };
        let known = face.is_empty()
            || Self::MENSURAL.contains(&face.as_str())
            || (part(top) && bottom.is_none_or(part));
        if !known || face.len() > 16 {
            return Err(ModelError::UnknownMeterFace);
        }
        self.classic = false;
        self.face = Some(face);
        Ok(self)
    }

    /// Mensurzeichen: Kreis und Halbkreis, mit Punkt, Strich oder umgekehrt.
    pub const MENSURAL: [&str; 10] = ["o", "o.", "o|", "o.|", "c", "c.", "c|", "c.|", "ɔ", "ɔ|"];

    /// Eigener gedruckter Text, leer für eine unsichtbare Taktart.
    #[must_use]
    pub fn face(&self) -> Option<&str> {
        self.face.as_deref()
    }

    /// Schreibt 4/4 als C und 2/2 als durchgestrichenes C.
    ///
    /// # Errors
    ///
    /// Andere Taktarten haben kein solches Zeichen.
    pub fn classic(mut self) -> Result<Self, ModelError> {
        let pair = match self.groups[..] {
            [only] => (only.count(), only.denominator()),
            _ => (0, 0),
        };
        if !matches!(pair, (4, 4) | (2, 2)) {
            return Err(ModelError::NoClassicSign);
        }
        self.classic = true;
        Ok(self)
    }

    /// Ob statt der Zahlen das alte Zeichen steht.
    #[must_use]
    pub const fn is_classic(&self) -> bool {
        self.classic
    }

    /// Erzeugt eine einfache Taktart wie `4/4`.
    ///
    /// # Errors
    ///
    /// Liefert die Fehler von [`MeterGroup::new`] und [`TimeSignature::new`].
    pub fn simple(count: u16, denominator: u16) -> Result<Self, ModelError> {
        Self::new(vec![MeterGroup::new(count, denominator)?])
    }

    /// Erzeugt eine Taktart aus Paaren von Zähler und Nenner.
    ///
    /// # Errors
    ///
    /// Liefert die Fehler von [`MeterGroup::new`] und [`TimeSignature::new`].
    pub fn from_pairs(pairs: &[(u16, u16)]) -> Result<Self, ModelError> {
        if pairs.is_empty() {
            return Err(ModelError::EmptyTimeSignature);
        }
        let groups = pairs
            .iter()
            .map(|&(count, denominator)| MeterGroup::new(count, denominator))
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(groups)
    }

    /// Gibt die Gruppen in Schreibreihenfolge zurück.
    #[must_use]
    pub fn groups(&self) -> &[MeterGroup] {
        &self.groups
    }

    /// Gibt die nominelle Dauer in ganzen Noten zurück.
    #[must_use]
    pub const fn duration(&self) -> Rational64 {
        self.duration
    }
}

/// Strichtyp am linken oder rechten Rand eines Takts.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Barline {
    /// Einfacher Taktstrich.
    Single,
    /// Doppelter Taktstrich.
    Double,
    /// Gestrichelter Taktstrich.
    Dashed,
    /// Gepunkteter Taktstrich.
    Dotted,
    /// Abschlussstrich.
    End,
    /// Dicker Strich vor dünnem.
    Reverse,
    /// Ein dicker Strich.
    Heavy,
    /// Zwei dicke Striche.
    DoubleHeavy,
    /// Anfang einer Wiederholung.
    RepeatStart,
    /// Ende einer Wiederholung.
    RepeatEnd,
    /// Kombiniertes Ende/Anfang.
    RepeatBoth,
    /// Kein sichtbarer Strich.
    None,
}

/// Regeln für die Taktnummerierung eines Takts.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MeasureNumberRule {
    /// Der Takt zählt in der Nummerierung mit.
    pub counted: bool,
    /// Die Nummer des Takts wird angezeigt.
    pub displayed: bool,
    /// Ab diesem Takt beginnt die Zählung neu mit dieser Zahl.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restart: Option<u32>,
}

impl Default for MeasureNumberRule {
    fn default() -> Self {
        Self {
            counted: true,
            displayed: true,
            restart: None,
        }
    }
}

/// Ein Takt mit globaler Zeitlänge und globalen Randdaten.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Measure {
    id: ObjectId,
    nominal: TimeSignature,
    effective_duration: Rational64,
    left_barline: Barline,
    right_barline: Barline,
    numbering: MeasureNumberRule,
    pickup: bool,
    unmeasured: bool,
    hidden_duration: bool,
    /// Kennzeichnet einen verkürzten Ausgleichstakt nach einer Umverteilung.
    compensation: bool,
    section: Option<ObjectId>,
}

impl Measure {
    /// Erzeugt einen Takt mit positiver wirksamer Länge.
    ///
    /// Die wirksame Länge darf von der nominellen Signatur abweichen, etwa bei
    /// einem Auftakt. Sie muss positiv sein.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidMeasureDuration`] bei einer nicht positiven
    /// Länge.
    pub fn new(
        id: ObjectId,
        nominal: TimeSignature,
        effective_duration: Rational64,
        left_barline: Barline,
        right_barline: Barline,
    ) -> Result<Self, ModelError> {
        if !effective_duration.is_positive() {
            return Err(ModelError::InvalidMeasureDuration);
        }
        Ok(Self {
            id,
            nominal,
            effective_duration,
            left_barline,
            right_barline,
            numbering: MeasureNumberRule::default(),
            pickup: false,
            unmeasured: false,
            hidden_duration: false,
            compensation: false,
            section: None,
        })
    }

    /// Erzeugt einen Takt, dessen wirksame Länge der Signatur entspricht.
    ///
    /// # Errors
    ///
    /// Liefert die Fehler von [`Measure::new`].
    pub fn from_signature(
        id: ObjectId,
        nominal: TimeSignature,
        left_barline: Barline,
        right_barline: Barline,
    ) -> Result<Self, ModelError> {
        let duration = nominal.duration();
        Self::new(id, nominal, duration, left_barline, right_barline)
    }

    /// Gibt die Identität des Takts zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }

    /// Gibt die nominelle Taktart zurück.
    #[must_use]
    pub const fn nominal(&self) -> &TimeSignature {
        &self.nominal
    }

    /// Gibt die wirksame Länge in ganzen Noten zurück.
    #[must_use]
    pub const fn effective_duration(&self) -> Rational64 {
        self.effective_duration
    }

    /// Setzt die nominelle Taktart, ohne die wirksame Länge zu verändern.
    ///
    /// Diese Trennung erlaubt eine reine Anzeige-/Taktartänderung
    /// („Nur Aussehen“) und lokale Anzeigen, ohne Ereignisse umzuverteilen.
    pub fn set_nominal(&mut self, nominal: TimeSignature) {
        self.nominal = nominal;
    }

    /// Setzt die wirksame Länge in ganzen Noten.
    ///
    /// # Errors
    ///
    /// Liefert [`ModelError::InvalidMeasureDuration`], wenn die Länge nicht
    /// positiv ist.
    pub fn set_effective_duration(&mut self, duration: Rational64) -> Result<(), ModelError> {
        if !duration.is_positive() {
            return Err(ModelError::InvalidMeasureDuration);
        }
        self.effective_duration = duration;
        Ok(())
    }

    /// Gibt den linken Strichtyp zurück.
    #[must_use]
    pub const fn left_barline(&self) -> Barline {
        self.left_barline
    }

    /// Gibt den rechten Strichtyp zurück.
    #[must_use]
    pub const fn right_barline(&self) -> Barline {
        self.right_barline
    }

    /// Setzt den rechten Strichtyp.
    pub fn set_right_barline(&mut self, right_barline: Barline) {
        self.right_barline = right_barline;
    }

    /// Gibt die Nummernregel zurück.
    #[must_use]
    pub const fn numbering(&self) -> MeasureNumberRule {
        self.numbering
    }

    /// Setzt die Nummernregel.
    pub fn set_numbering(&mut self, numbering: MeasureNumberRule) {
        self.numbering = numbering;
    }

    /// Gibt zurück, ob der Takt ein Auftakt ist.
    #[must_use]
    pub const fn is_pickup(&self) -> bool {
        self.pickup
    }

    /// Setzt das Auftaktkennzeichen.
    pub fn set_pickup(&mut self, pickup: bool) {
        self.pickup = pickup;
    }

    /// Gibt zurück, ob der Takt ungemessen ist.
    #[must_use]
    pub const fn is_unmeasured(&self) -> bool {
        self.unmeasured
    }

    /// Setzt das Ungemessen-Kennzeichen.
    pub fn set_unmeasured(&mut self, unmeasured: bool) {
        self.unmeasured = unmeasured;
    }

    /// Gibt zurück, ob die Dauer verborgen ist.
    #[must_use]
    pub const fn is_hidden_duration(&self) -> bool {
        self.hidden_duration
    }

    /// Gibt zurück, ob der Takt ein verkürzter Ausgleichstakt ist.
    #[must_use]
    pub const fn is_compensation(&self) -> bool {
        self.compensation
    }

    /// Setzt das Ausgleichstakt-Kennzeichen.
    pub fn set_compensation(&mut self, compensation: bool) {
        self.compensation = compensation;
    }

    /// Setzt das Kennzeichen für verborgene Dauer.
    pub fn set_hidden_duration(&mut self, hidden_duration: bool) {
        self.hidden_duration = hidden_duration;
    }

    /// Gibt die optionale Abschnittsreferenz zurück.
    #[must_use]
    pub const fn section(&self) -> Option<ObjectId> {
        self.section
    }

    /// Setzt die optionale Abschnittsreferenz.
    pub fn set_section(&mut self, section: Option<ObjectId>) {
        self.section = section;
    }
}

/// Addiert die Dauern einer Taktfolge und liefert die Startzeit jedes Takts.
///
/// # Errors
///
/// Liefert [`TimeError::Overflow`], wenn die Summe nicht in `Rational64`
/// darstellbar ist.
pub fn measure_starts(measures: &[Measure]) -> Result<Vec<Rational64>, TimeError> {
    let mut starts = Vec::with_capacity(measures.len());
    let mut elapsed = Rational64::ZERO;
    for measure in measures {
        starts.push(elapsed);
        elapsed = elapsed.checked_add(measure.effective_duration())?;
    }
    Ok(starts)
}
