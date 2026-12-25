//! # velin-tuning
//!
//! **Stimmungen und Tonhöhenberechnung**
//!
//! Verantwortung: Stimmungen, eigene Tabellen, Grundtonverschiebung,
//! Centversatz und Bezugsfrequenz.
//!
//! Grenzen: keine MIDI- oder Audiogeräte. Die Anzeigeordnung darf den
//! Klangwert nicht verändern.
#![forbid(unsafe_code)]
mod board;
mod strings;
pub use board::{Board, midi, strings, usual};
use std::sync::LazyLock;
pub use strings::places;
use velin_model::{Temperament, Tuning};

/// Abweichung der zwölf Töne über dem Grundton von der gleichstufigen
/// Stimmung in Cent.
#[must_use]
pub fn cents(temperament: Temperament) -> [f64; 12] {
    let cent = |ratio: f64| 1200. * ratio.log2();
    let pythagorean = cent(531_441. / 524_288.);
    let syntonic = cent(81. / 80.);
    // Verengung der Quinten ab dem Grundton aufwärts und davor abwärts.
    let (up, down) = match temperament {
        Temperament::Equal => return [0.; 12],
        Temperament::Own(list) => return list.map(|tenths| f64::from(tenths) / 10.),
        Temperament::Pure => {
            let ratios: [(f64, f64); 12] = [
                (1., 1.),
                (16., 15.),
                (9., 8.),
                (6., 5.),
                (5., 4.),
                (4., 3.),
                (45., 32.),
                (3., 2.),
                (8., 5.),
                (5., 3.),
                (9., 5.),
                (15., 8.),
            ];
            return std::array::from_fn(|i| cent(ratios[i].0 / ratios[i].1) - 100. * i as f64);
        }
        Temperament::Pythagorean => ([0.; 8], [0.; 3]),
        Temperament::Meantone => ([syntonic / 4.; 8], [syntonic / 4.; 3]),
        Temperament::Werckmeister => {
            let q = pythagorean / 4.;
            ([q, q, q, 0., 0., q, 0., 0.], [0.; 3])
        }
        Temperament::Kirnberger => {
            let q = syntonic / 4.;
            let schisma = pythagorean - syntonic;
            ([q, q, q, q, 0., 0., schisma, 0.], [0.; 3])
        }
        Temperament::Vallotti => {
            let q = pythagorean / 6.;
            ([q, q, q, q, q, 0., 0., 0.], [q, 0., 0.])
        }
    };
    let excess = cent(1.5) - 700.;
    let mut cents = [0.; 12];
    let mut sum = 0.;
    for (i, narrow) in up.into_iter().enumerate() {
        sum += excess - narrow;
        cents[(i + 1) * 7 % 12] = sum;
    }
    sum = 0.;
    for (i, narrow) in down.into_iter().enumerate() {
        sum -= excess - narrow;
        cents[(i + 1) * 5 % 12] = sum;
    }
    cents
}

/// Abweichung aller zwölf Töne ab C in Halbtönen. Das eingestrichene A
/// trifft immer genau den Kammerton.
#[must_use]
pub fn offsets(tuning: &Tuning) -> [f64; 12] {
    let own = cents(tuning.temperament);
    let of = |pitch: usize| own[(pitch + 12 - usize::from(tuning.root)) % 12];
    let whole = 12. * (f64::from(tuning.reference) / 4400.).log2();
    let whole = whole + f64::from(tuning.shift) / 1000.;
    std::array::from_fn(|i| whole + (of(i) - of(9)) / 100.)
}

/// Eine fertige Tabelle aus dem Bestand des Bauplans.
#[derive(Debug)]
pub struct Preset {
    /// Kennung aus dem Inventar, `w` westlich und `a` arabisch.
    pub id: &'static str,
    /// Deutscher und englischer Name.
    pub names: (&'static str, &'static str),
    /// Abweichungen in Zehntelcent, ab dem Grundton in Halbtönen.
    pub steps: [i16; 12],
}
/// Die Tabelle ordnet nach Quinten, hier stehen die Töne chromatisch.
pub static PRESETS: LazyLock<Vec<Preset>> = LazyLock::new(|| {
    let rows = include_str!("../tunings.tsv").lines().skip(1);
    let read = |row: &'static str| {
        let own: [&str; 4] = row.split('\t').collect::<Vec<_>>().try_into().ok()?;
        let mut steps = [0; 12];
        let values = own[3].split(' ').map(str::parse::<i16>);
        let values: Vec<_> = values.collect::<Result<_, _>>().ok()?;
        for (i, value) in values.iter().enumerate() {
            steps[i * 7 % 12] = *value;
        }
        (values.len() == 12).then_some(Preset {
            id: own[0],
            names: (own[1], own[2]),
            steps,
        })
    };
    rows.map(|row| read(row).expect("Zeile der Stimmungen"))
        .collect()
});

#[cfg(test)]
mod tests {
    use super::*;
    /// Alle 71 Kennungen des Inventars, gleich geordnet. Wo eine Stimmung
    /// berechnet wird, treffen sich Rechnung und Tabelle.
    #[test]
    fn every_reference_tuning_is_offered() {
        let inventory = include_str!("../../../Inventar.tsv").lines();
        let listed = inventory.filter_map(|line| line.strip_prefix("Stimmung\t"));
        let own: Vec<_> = PRESETS.iter().map(|p| p.id).collect();
        assert_eq!(own, listed.collect::<Vec<_>>());
        assert_eq!(own.len(), 71);
        for preset in PRESETS.iter() {
            let tuning = Tuning {
                temperament: Temperament::Own(preset.steps),
                root: 7,
                ..Tuning::default()
            };
            assert!(tuning.is_valid(), "{}", preset.id);
            // Ein anderer Grundton verschiebt nur die Zuordnung.
            let (own, moved) = (cents(tuning.temperament), offsets(&tuning));
            for i in 0..12 {
                let wanted = (own[(i + 5) % 12] - own[2]) / 100.;
                assert!((moved[i] - wanted).abs() < 1e-9, "{}", preset.id);
            }
        }
        for (id, known) in [
            ("w01", Temperament::Equal),
            ("w08", Temperament::Kirnberger),
            ("w09", Temperament::Vallotti),
            ("w10", Temperament::Werckmeister),
        ] {
            let own = PRESETS.iter().find(|p| p.id == id).unwrap();
            for (a, b) in cents(known).into_iter().zip(own.steps) {
                assert!((a - f64::from(b) / 10.).abs() < 0.11, "{id}: {a} {b}");
            }
        }
    }
    #[test]
    fn temperaments_match_their_published_cents() {
        let near = |t: Temperament, wanted: [f64; 12]| {
            for (i, (a, b)) in cents(t).into_iter().zip(wanted).enumerate() {
                let b = b - 100. * i as f64;
                assert!((a - b).abs() < 0.02, "{t:?} {i}: {a} statt {b}");
            }
        };
        near(
            Temperament::Werckmeister,
            [
                0., 90.225, 192.18, 294.135, 390.225, 498.045, 588.27, 696.09, 792.18, 888.27,
                996.09, 1092.18,
            ],
        );
        near(
            Temperament::Meantone,
            [
                0., 76.049, 193.157, 310.265, 386.314, 503.422, 579.471, 696.578, 772.627, 889.735,
                1006.843, 1082.892,
            ],
        );
        near(
            Temperament::Kirnberger,
            [
                0., 90.225, 193.157, 294.135, 386.314, 498.045, 590.224, 696.578, 792.18, 889.735,
                996.09, 1088.269,
            ],
        );
        near(
            Temperament::Vallotti,
            [
                0., 94.135, 196.09, 298.045, 392.18, 501.955, 592.18, 698.045, 796.09, 894.135,
                1000., 1090.225,
            ],
        );
    }
    #[test]
    fn the_reference_stays_exact() {
        let mut own = Tuning {
            reference: 4420,
            temperament: Temperament::Werckmeister,
            root: 2,
            shift: 0,
        };
        assert!(own.is_valid());
        assert!((440. * 2f64.powf(offsets(&own)[9] / 12.) - 442.).abs() < 1e-9);
        // Der Versatz kommt nach dem Abgleich hinzu.
        own.shift = 100;
        assert!(
            (1200. * (440. * 2f64.powf(offsets(&own)[9] / 12.) / 442.).log2() - 10.).abs() < 1e-9
        );
        own.shift = 0;
        own.reference = 5000;
        assert!(!own.is_valid());
    }
}
