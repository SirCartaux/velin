//! Inhaltsressourcen und Einbettungsrechte nach D01.

use crate::ObjectId;

/// Grobe Art einer Ressource.
///
/// Die exakte Typisierung für das native Format wird mit dem Feldvertrag in
/// P0.7 beziehungsweise X01 festgelegt. Unbekannte Typen bleiben über
/// [`ResourceKind::Other`] verlustfrei speicherbar.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ResourceKind {
    /// Bilddatei.
    Image,
    /// Schriftdatei.
    Font,
    /// Audiodatei.
    Audio,
    /// SoundFont-Bank.
    SoundFont,
    /// Stildatei.
    Style,
    /// Zustandsblock eines Erweiterungsinstruments oder Effekts.
    PluginState,
    /// Anderer, bewusst benannter Ressourcentyp.
    Other(String),
}

/// Herkunft einer Ressource.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ResourceOrigin {
    /// Die Daten sind in der Datei enthalten.
    Embedded,
    /// Die Daten stammen aus einem fest eingebauten Bestand.
    BuiltIn,
    /// Die Ressource liegt extern unter dem angegebenen Pfad.
    ///
    /// Das Modell liest den Pfad nie selbst; der spätere Lader muss das
    /// Einbetten beziehungsweise die ausdrückliche Freigabe organisieren.
    External {
        /// Gespeicherter externer Pfad.
        path: String,
    },
}

/// Recht, eine Ressource in eine Ausgabe einzubetten.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum EmbeddingRight {
    /// Die Einbettung ist zulässig.
    Allowed,
    /// Die Rechtslage ist ungeklärt.
    Unknown,
    /// Die Einbettung ist unzulässig.
    Forbidden,
}

/// Eingebetteter Inhalt eines Bilds.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Content {
    /// Name zur Auswahl, ohne Ordner und Endung.
    pub name: String,
    /// Breite in der Einheit der Datei.
    pub width: u32,
    /// Höhe in derselben Einheit.
    pub height: u32,
    /// Unveränderte Bytes der Datei.
    #[serde(with = "crate::base64")]
    pub bytes: std::sync::Arc<[u8]>,
}

/// Ein Eintrag des Ressourcenverzeichnisses.
///
/// Eine Ressource beschreibt Inhalt und Herkunft; sie enthält keine zweite
/// musikalische Wahrheit. Optionale Verweise zeigen auf andere Ressourcen.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Resource {
    id: ObjectId,
    /// Inhaltsprüfsumme in der vom Format festgelegten Schreibweise.
    pub checksum: String,
    /// Art der Ressource.
    pub kind: ResourceKind,
    /// Herkunft der Ressource.
    pub origin: ResourceOrigin,
    /// Anzahl der Inhaltsbytes.
    #[serde(with = "crate::serde_u64")]
    pub byte_count: u64,
    /// Recht zur Einbettung.
    pub embedding_right: EmbeddingRight,
    /// Optionaler Ersatz durch eine andere Ressource.
    pub replacement: Option<ObjectId>,
    /// Optionale Vorschauressource.
    pub preview: Option<ObjectId>,
    /// Inhalt einer eingebetteten Ressource.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<Content>,
}

impl Resource {
    /// Erzeugt einen Ressourceneintrag ohne Ersatz und ohne Vorschau.
    #[must_use]
    pub fn new(
        id: ObjectId,
        checksum: impl Into<String>,
        kind: ResourceKind,
        origin: ResourceOrigin,
        byte_count: u64,
        embedding_right: EmbeddingRight,
    ) -> Self {
        Self {
            id,
            checksum: checksum.into(),
            kind,
            origin,
            byte_count,
            embedding_right,
            replacement: None,
            preview: None,
            content: None,
        }
    }

    /// Gibt die Identität der Ressource zurück.
    #[must_use]
    pub const fn id(&self) -> ObjectId {
        self.id
    }
}
