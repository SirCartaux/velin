//! Kammerton und Stimmung des ganzen Stücks.

/// Verteilung der zwölf Töne in der Oktave.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Temperament {
    /// Zwölf gleiche Halbtöne.
    #[default]
    Equal,
    /// Reine Quinten von Es bis Gis.
    Pythagorean,
    /// Reine Terzen und Quinten über dem Grundton.
    Pure,
    /// Viertelkomma-mitteltönig von Es bis Gis.
    Meantone,
    /// Werckmeister III.
    Werckmeister,
    /// Kirnberger III.
    Kirnberger,
    /// Vallotti.
    Vallotti,
    /// Eigene Abweichungen von der gleichstufigen Stimmung in Zehntelcent.
    Own([i16; 12]),
}
/// Stimmung eines Stücks.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Tuning {
    /// Frequenz des eingestrichenen A in Zehntelhertz.
    pub reference: u16,
    /// Verteilung der Töne.
    #[serde(default)]
    pub temperament: Temperament,
    /// Grundton der Stimmung als Halbton über C.
    #[serde(default)]
    pub root: u8,
    /// Versatz aller Töne in Zehntelcent, nach dem Abgleich auf das A.
    #[serde(default, skip_serializing_if = "level")]
    pub shift: i16,
}
#[allow(clippy::trivially_copy_pass_by_ref)]
const fn level(shift: &i16) -> bool {
    *shift == 0
}
impl Default for Tuning {
    fn default() -> Self {
        Self {
            reference: 4400,
            temperament: Temperament::Equal,
            root: 0,
            shift: 0,
        }
    }
}
impl Tuning {
    /// Tiefster und höchster zulässiger Kammerton.
    pub const RANGE: (u16, u16) = (3800, 4800);
    /// Prüft Kammerton und Grundton.
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        self.reference >= Self::RANGE.0
            && self.reference <= Self::RANGE.1
            && self.root < 12
            && self.shift.unsigned_abs() <= 1000
            && !matches!(self.temperament, Temperament::Own(list) if !small(list))
    }
}

const fn small(list: [i16; 12]) -> bool {
    let mut i = 0;
    while i < 12 {
        if list[i].unsigned_abs() > 1000 {
            return false;
        }
        i += 1;
    }
    true
}
