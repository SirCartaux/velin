//! Saiten eines Griffbretts.
/// Stimmung und Kapodaster eines Instruments mit Bünden.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Strings {
    /// Klingende Höhen der leeren Saiten als MIDI-Nummern, ab Saite 1.
    pub open: Vec<u8>,
    /// Zahl der Bünde.
    pub frets: u8,
    /// Bund des Kapodasters, 0 ohne.
    #[serde(default, skip_serializing_if = "none")]
    pub capo: u8,
    /// Die Tabulatur zählt weiter ab dem Sattel statt ab dem Kapodaster.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fixed: bool,
}
#[allow(clippy::trivially_copy_pass_by_ref)]
fn none(capo: &u8) -> bool {
    *capo == 0
}
impl Strings {
    /// Ob Saiten, Bünde und Kapodaster spielbar sind.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        (1..=12).contains(&self.open.len())
            && (1..=36).contains(&self.frets)
            && self.capo <= 12
            && self.capo < self.frets
            && self.open.iter().all(|o| *o < 100)
    }
}
