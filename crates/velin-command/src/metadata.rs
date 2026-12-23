//! Befehlskennzeichnungen und betroffene Bereiche.

/// Fachliche Kategorie eines Befehls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandCategory {
    /// Noten, Pausen und Köpfe.
    Event,
    /// Akkorde und Stimmen.
    Chord,
    /// Rhythmische Werte und Verteilung.
    Rhythm,
    /// Takte und Satzstruktur.
    Structure,
    /// Auswahl, Zwischenablage und Verschieben.
    Clipboard,
    /// Rückgängig und Wiederholen.
    History,
    /// Ansicht und Sitzung.
    View,
}

/// Bereiche, die nach einer Änderung aktualisiert werden müssen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DirtyAreas {
    /// Musikalischer Inhalt.
    pub music: bool,
    /// Satz und Zeichnung.
    pub layout: bool,
    /// Klangplanung und Wiedergabe.
    pub sound: bool,
    /// Auswahl und Cursor.
    pub selection: bool,
    /// Sicht- und Sitzungszustand.
    pub view: bool,
}

impl DirtyAreas {
    /// Keine betroffenen Bereiche.
    pub const NONE: Self = Self {
        music: false,
        layout: false,
        sound: false,
        selection: false,
        view: false,
    };

    /// Eine rein musikalische Änderung betrifft Musik, Satz und Klang.
    pub const MUSIC: Self = Self {
        music: true,
        layout: true,
        sound: true,
        selection: false,
        view: false,
    };

    /// Eine musikalische Änderung, die zusätzlich die Auswahl verschiebt.
    pub const MUSIC_AND_SELECTION: Self = Self {
        music: true,
        layout: true,
        sound: true,
        selection: true,
        view: false,
    };

    /// Vereinigt zwei Bereichsmengen.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self {
            music: self.music || other.music,
            layout: self.layout || other.layout,
            sound: self.sound || other.sound,
            selection: self.selection || other.selection,
            view: self.view || other.view,
        }
    }
}

/// Stabile Metadaten eines Befehls.
///
/// Die Metadaten bleiben unabhängig von der konkreten Instanz und können
/// für Befehlssuche, Tastaturzuordnung und Diagnose verwendet werden. Die
/// typisierten Parameter liegen am jeweiligen Befehlstyp.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CommandMetadata {
    /// Stabile Befehls-ID.
    pub id: &'static str,
    /// Deutscher Anzeigename.
    pub name_german: &'static str,
    /// Englischer Anzeigename.
    pub name_english: &'static str,
    /// Deutsche Aliase.
    pub aliases_german: &'static [&'static str],
    /// Englische Aliase.
    pub aliases_english: &'static [&'static str],
    /// Kategorie.
    pub category: CommandCategory,
    /// Suchbegriffe.
    pub keywords: &'static [&'static str],
    /// Optionaler Standard-Kurzbefehl.
    pub default_shortcut: Option<&'static str>,
    /// Betroffene Bereiche.
    pub dirty: DirtyAreas,
}
