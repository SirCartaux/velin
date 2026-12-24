//! Angaben einer Gabel, wie das Zeichen sie als Text speichert.
//!
//! Der Text beginnt mit der Richtung, danach folgen nur abweichende Angaben,
//! etwa `< niente open=18` oder `> words`. Ohne Zusatz bleibt es `<` oder `>`.

/// Richtung und Bild einer Gabel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wedge {
    /// Lauter werdend.
    pub up: bool,
    /// Beginnt oder endet an der leisen Seite in der Stille.
    pub niente: bool,
    /// Steht als „cresc.“ oder „dim.“ mit Verlängerungslinie.
    pub words: bool,
    /// Weite der offenen Seite in Zehnteln eines Linienabstands.
    pub open: u8,
    /// Höhe des Endes gegenüber dem Anfang in Zehnteln, positiv nach unten.
    pub tilt: i8,
}
impl Wedge {
    /// Übliche Weite.
    pub const OPEN: u8 = 12;
    /// Größte Neigung nach beiden Seiten.
    pub const TILT: i8 = 40;
    /// Gabel im üblichen Bild.
    #[must_use]
    pub const fn new(up: bool) -> Self {
        Self {
            up,
            niente: false,
            words: false,
            open: Self::OPEN,
            tilt: 0,
        }
    }
    /// Liest den gespeicherten Text, nur in seiner eindeutigen Form.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split(' ');
        let mut own = match parts.next()? {
            "<" => Self::new(true),
            ">" => Self::new(false),
            _ => return None,
        };
        for part in parts {
            match part.split_once('=') {
                None if part == "niente" => own.niente = true,
                None if part == "words" => own.words = true,
                Some(("open", n)) => own.open = n.parse().ok()?,
                Some(("tilt", n)) => own.tilt = n.parse().ok()?,
                _ => return None,
            }
        }
        (own.sound() && own.text() == text).then_some(own)
    }
    /// Ob Weite und Neigung im erlaubten Bereich liegen.
    #[must_use]
    pub fn sound(self) -> bool {
        (4..=40).contains(&self.open) && (-Self::TILT..=Self::TILT).contains(&self.tilt)
    }
    /// Gespeicherter Text.
    #[must_use]
    pub fn text(self) -> String {
        let mut text = String::from(if self.up { "<" } else { ">" });
        if self.niente {
            text.push_str(" niente");
        }
        if self.words {
            text.push_str(" words");
        }
        if self.open != Self::OPEN {
            text.push_str(&format!(" open={}", self.open));
        }
        if self.tilt != 0 {
            text.push_str(&format!(" tilt={}", self.tilt));
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::Wedge;
    #[test]
    fn only_the_canonical_text_is_a_wedge() {
        for text in ["<", ">", "< niente", "> words", "> niente open=18 tilt=-7"] {
            assert_eq!(Wedge::parse(text).unwrap().text(), text);
        }
        for text in [
            "",
            "x",
            "< open=12",
            "< open=99",
            "< tilt=0",
            "< words niente",
            "<  niente",
        ] {
            assert_eq!(Wedge::parse(text), None, "{text}");
        }
    }
}
