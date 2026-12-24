//! P03-Belastungsszenarien S, M und L.
//!
//! Die Profile und ihr Notenmuster sind direkt aus P03 abgeleitet. Die
//! Ausgabe ist deterministisch und enthält keine Zeitstempel oder Zufall.
//!
//! Für Etappe 1 ist dies ein Testkit-Format. Es ist noch nicht das native
//! `.velin`-Produktformat; dessen Writer folgt zusammen mit dem Feldvertrag
//! nach X01.

use std::fmt;

use velin_time::Rational64;

/// Die Achtelnote-Folge eines 4/4-Takts in Stimme 1 laut P03.
///
/// Die Schreibweise ist deutsch: `H3` ist die natürliche siebte Stufe
/// (B natural, MIDI 59).
pub const P03_MELODY: [(&str, u8); 8] = [
    ("C4", 60),
    ("E4", 64),
    ("G4", 67),
    ("A4", 69),
    ("G4", 67),
    ("E4", 64),
    ("D4", 62),
    ("H3", 59),
];

/// Ein einzelnes Tonereignis eines P03-Szenarios.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NoteEvent {
    /// Fortlaufende Nummer in der Erzeugungsreihenfolge, beginnend bei null.
    pub ordinal: u64,
    /// 1-basierte Zeilennummer.
    pub staff: u32,
    /// 1-basierte Taktnummer.
    pub measure: u32,
    /// Stimme 1 oder 2.
    pub voice: u8,
    /// Offset in ganzen Noten relativ zum Taktbeginn.
    pub offset: Rational64,
    /// Notierter Dauerwert in ganzen Noten.
    pub duration: Rational64,
    /// Geschriebene Tonhöhe in deutscher Schreibweise.
    pub written_de: &'static str,
    /// Abschließende MIDI-Nummer (C4 = 60).
    pub midi: u8,
}

/// Die drei P03-Belastungsszenarien.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum P03Profile {
    /// Zwei Zeilen mit 32 Takten.
    S,
    /// Sechzehn Zeilen mit 256 Takten.
    M,
    /// Achtundvierzig Zeilen mit 1024 Takten.
    L,
}

/// Kennzahlen eines P03-Profils.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct P03Spec {
    /// Anzahl der Instrumente/Zeilen.
    pub staff_count: u32,
    /// Anzahl der Takte.
    pub measure_count: u32,
    /// Anzahl der verknüpften Auszüge, einer je Zeile.
    pub part_view_count: u32,
}

impl P03Profile {
    /// Alle Profile in der Reihenfolge S, M, L.
    pub const ALL: [Self; 3] = [Self::S, Self::M, Self::L];

    /// Kurzbezeichnung des Profils.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::S => "S",
            Self::M => "M",
            Self::L => "L",
        }
    }

    /// Dateistamm für erzeugte Dateien, zum Beispiel `p03-s`.
    #[must_use]
    pub const fn file_stem(self) -> &'static str {
        match self {
            Self::S => "p03-s",
            Self::M => "p03-m",
            Self::L => "p03-l",
        }
    }

    /// Die S/M/L-Kennzahlen aus P03.
    #[must_use]
    pub const fn spec(self) -> P03Spec {
        match self {
            Self::S => P03Spec {
                staff_count: 2,
                measure_count: 32,
                part_view_count: 2,
            },
            Self::M => P03Spec {
                staff_count: 16,
                measure_count: 256,
                part_view_count: 16,
            },
            Self::L => P03Spec {
                staff_count: 48,
                measure_count: 1024,
                part_view_count: 48,
            },
        }
    }

    /// Anzahl aller Tonereignisse beider Stimmen und aller Zeilen.
    #[must_use]
    pub fn note_event_count(self) -> u64 {
        let spec = self.spec();
        let per_staff = u64::from(spec.measure_count) * 8 + u64::from(spec.measure_count / 4) * 4;
        per_staff * u64::from(spec.staff_count)
    }

    /// Anzahl der Gabeln (eine je Zeile in jedem achten Takt).
    #[must_use]
    pub fn hairpin_count(self) -> u64 {
        let spec = self.spec();
        u64::from(spec.staff_count) * u64::from(spec.measure_count / 8)
    }

    /// Anzahl der Bindebögen (einer je Zeile in jedem achten Takt).
    #[must_use]
    pub fn slur_count(self) -> u64 {
        self.hairpin_count()
    }

    /// Anzahl der globalen Probenzeichen (eines je acht Takte).
    #[must_use]
    pub fn rehearsal_mark_count(self) -> u64 {
        u64::from(self.spec().measure_count / 8)
    }

    /// Ruft den Besucher für jedes Tonereignis in kanonischer Reihenfolge auf.
    ///
    /// Die Reihenfolge ist: Zeile aufsteigend, Takt aufsteigend, Stimme 1
    /// (acht Achtel), danach – sofern der Takt durch vier teilbar ist –
    /// Stimme 2 (vier Viertel C3).
    pub fn for_each_note_event(self, mut visitor: impl FnMut(NoteEvent)) {
        let result = self.try_for_each_note_event::<std::convert::Infallible>(|event| {
            visitor(event);
            Ok(())
        });
        let Ok(()) = result;
    }

    /// Ruft den Besucher für jedes Tonereignis auf und bricht bei dessen
    /// Fehler ab.
    ///
    /// # Errors
    ///
    /// Liefert den ersten Fehler des Besuchers.
    pub fn try_for_each_note_event<E>(
        self,
        mut visitor: impl FnMut(NoteEvent) -> Result<(), E>,
    ) -> Result<(), E> {
        let spec = self.spec();
        debug_assert!(spec.staff_count > 0);
        debug_assert!(spec.measure_count > 0 && spec.measure_count.is_multiple_of(8));

        let eighth = Rational64::new(1, 8).expect("1/8 ist ein gültiger Bruch");
        let quarter = Rational64::new(1, 4).expect("1/4 ist ein gültiger Bruch");
        let mut ordinal = 0_u64;

        for staff in 1..=spec.staff_count {
            for measure in 1..=spec.measure_count {
                for (index, (written, midi)) in P03_MELODY.iter().enumerate() {
                    let index = u32::try_from(index).expect("maximal acht Achtel");
                    let offset = Rational64::new(i64::from(index), 8)
                        .expect("Achteloffset ist ein gültiger Bruch");
                    visitor(NoteEvent {
                        ordinal,
                        staff,
                        measure,
                        voice: 1,
                        offset,
                        duration: eighth,
                        written_de: written,
                        midi: *midi,
                    })?;
                    ordinal += 1;
                }

                if measure % 4 == 0 {
                    for index in 0..4_u32 {
                        let offset = Rational64::new(i64::from(index), 4)
                            .expect("Vierteloffset ist ein gültiger Bruch");
                        visitor(NoteEvent {
                            ordinal,
                            staff,
                            measure,
                            voice: 2,
                            offset,
                            duration: quarter,
                            written_de: "C3",
                            midi: 48,
                        })?;
                        ordinal += 1;
                    }
                }
            }
        }
        Ok(())
    }
}

impl fmt::Display for P03Profile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::{P03_MELODY, P03Profile};
    use std::collections::BTreeMap;

    #[test]
    fn p03_profiles_have_the_specified_dimensions_and_counts() {
        let s = P03Profile::S;
        let m = P03Profile::M;
        let l = P03Profile::L;

        assert_eq!(s.spec().staff_count, 2);
        assert_eq!(s.spec().measure_count, 32);
        assert_eq!(m.spec().staff_count, 16);
        assert_eq!(m.spec().measure_count, 256);
        assert_eq!(l.spec().staff_count, 48);
        assert_eq!(l.spec().measure_count, 1024);

        assert_eq!(s.note_event_count(), 576);
        assert_eq!(m.note_event_count(), 36_864);
        assert_eq!(l.note_event_count(), 442_368);
        assert_eq!(s.hairpin_count(), 8);
        assert_eq!(m.hairpin_count(), 512);
        assert_eq!(l.hairpin_count(), 6_144);
        assert_eq!(s.rehearsal_mark_count(), 4);
        assert_eq!(m.rehearsal_mark_count(), 32);
        assert_eq!(l.rehearsal_mark_count(), 128);
    }

    #[test]
    fn melody_matches_p03() {
        let labels: Vec<&str> = P03_MELODY.iter().map(|(label, _)| *label).collect();
        let midi: Vec<u8> = P03_MELODY.iter().map(|(_, midi)| *midi).collect();
        assert_eq!(labels, ["C4", "E4", "G4", "A4", "G4", "E4", "D4", "H3"]);
        assert_eq!(midi, [60, 64, 67, 69, 67, 64, 62, 59]);
    }

    #[test]
    fn generated_events_have_expected_order_and_voice_distribution() {
        for profile in P03Profile::ALL {
            let mut count = 0_u64;
            let mut by_voice = BTreeMap::<u8, u64>::new();
            let mut last_ordinal = None;

            profile.for_each_note_event(|event| {
                assert_eq!(
                    Some(event.ordinal),
                    last_ordinal.map_or(Some(0), |value| Some(value + 1))
                );
                last_ordinal = Some(event.ordinal);
                count += 1;
                *by_voice.entry(event.voice).or_default() += 1;
                assert!(event.measure >= 1);
                assert!(event.offset.numerator() >= 0);
            });

            assert_eq!(count, profile.note_event_count());
            assert_eq!(last_ordinal, Some(count - 1));
            let spec = profile.spec();
            assert_eq!(
                by_voice.get(&1).copied(),
                Some(u64::from(spec.staff_count) * u64::from(spec.measure_count) * 8)
            );
            assert_eq!(
                by_voice.get(&2).copied(),
                Some(u64::from(spec.staff_count) * u64::from(spec.measure_count / 4) * 4)
            );
        }
    }
}
