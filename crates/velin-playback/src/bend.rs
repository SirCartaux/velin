//! Tonhöhenkurven einzelner Töne: Bendings und Tremolohebel.

/// Verlauf einer Kurve.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shape {
    /// Hinauf und dort bleiben.
    Up,
    /// Hinauf und zurück.
    Return,
    /// Vorgezogen, der Ton beginnt oben und bleibt dort.
    Held,
    /// Vorgezogen und zurück.
    Fall,
    /// Mit dem Hebel hinab und zurück.
    Dive,
    /// Mit dem Hebel hinab ohne Rückkehr.
    Sink,
}
const NAMES: [(&str, Shape); 6] = [
    ("up", Shape::Up),
    ("return", Shape::Return),
    ("held", Shape::Held),
    ("fall", Shape::Fall),
    ("dive", Shape::Dive),
    ("sink", Shape::Sink),
];
/// Kurve eines Tons mit ihrem größten Abstand.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bend {
    pub shape: Shape,
    /// Abstand in Cent, immer positiv.
    pub cents: u16,
}
impl Bend {
    /// Liest die gespeicherte Form wie `return 200`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (name, cents) = text.split_once(' ')?;
        let shape = NAMES.iter().find(|n| n.0 == name)?.1;
        let cents = cents.parse().ok().filter(|c| (25..=1200).contains(c))?;
        Some(Self { shape, cents })
    }
    #[must_use]
    pub fn text(self) -> String {
        let name = NAMES.iter().find(|n| n.1 == self.shape);
        format!("{} {}", name.map_or("up", |n| n.0), self.cents)
    }
    /// Abstand vom Grundton in Cent, `part` läuft von 0 bis 1.
    #[must_use]
    pub fn at(self, part: f64) -> f64 {
        let points: [(f64, f64); 4] = match self.shape {
            Shape::Up => [(0., 0.), (0.3, 1.), (1., 1.), (1., 1.)],
            Shape::Return => [(0., 0.), (0.25, 1.), (0.5, 1.), (0.75, 0.)],
            Shape::Held => [(0., 1.), (1., 1.), (1., 1.), (1., 1.)],
            Shape::Fall => [(0., 1.), (0.4, 1.), (0.7, 0.), (1., 0.)],
            Shape::Dive => [(0., 0.), (0.35, -1.), (0.5, -1.), (0.8, 0.)],
            Shape::Sink => [(0., 0.), (0.8, -1.), (1., -1.), (1., -1.)],
        };
        let part = part.clamp(0., 1.);
        let next = points.iter().position(|p| p.0 > part);
        let level = match next {
            Some(i) => {
                let (a, b) = (points[i - 1], points[i]);
                let way = (part - a.0) / (b.0 - a.0);
                // Ohne Knick am Anfang und am Ende einer Bewegung.
                a.1 + (b.1 - a.1) * way * way * (3. - 2. * way)
            }
            None => points[3].1,
        };
        level * f64::from(self.cents)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curves_reach_their_height_and_come_back() {
        let of = |text: &str| Bend::parse(text).unwrap();
        for cents in [100., 200.] {
            let own = of(&format!("return {cents}"));
            let top = (0..=100).map(|i| own.at(f64::from(i) / 100.));
            assert_eq!(top.fold(0., f64::max), cents);
            assert_eq!((own.at(0.), own.at(1.)), (0., 0.));
        }
        let own = of("fall 200");
        assert_eq!((own.at(0.), own.at(1.)), (200., 0.));
        assert_eq!((of("held 200").at(0.), of("held 200").at(1.)), (200., 200.));
        assert_eq!((of("up 50").at(0.), of("up 50").at(1.)), (0., 50.));
        let own = of("dive 300");
        assert_eq!((own.at(0.), own.at(0.4), own.at(1.)), (0., -300., 0.));
        assert_eq!(of("sink 300").at(1.), -300.);
        assert_eq!(of("fall 150").text(), "fall 150");
        assert!(Bend::parse("up 9000").is_none() && Bend::parse("x 100").is_none());
    }
}
