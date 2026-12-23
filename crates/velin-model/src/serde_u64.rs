//! Serde-Helfer für ganze Zahlen oberhalb der sicheren 53-Bit-Grenze.
//!
//! JSON-Konsumenten mit IEEE-754-Zahlen können ganze Zahlen nur bis
//! `2^53 - 1` sicher unterscheiden. Dieser Helfer schreibt größere Werte als
//! Dezimalzeichenketten und akzeptiert beim Lesen beide Darstellungen.

use std::fmt;

use serde::de::{self, Visitor};
use serde::{Deserializer, Serializer};

/// Größter ganzzahliger Wert, der in einer IEEE-754-Zahl sicher dargestellt
/// werden kann.
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// Serialisiert kleine Werte als Zahl und größere als Zeichenkette.
///
/// # Errors
///
/// Liefert den Serialisierungsfehler des Zielformats.
pub fn serialize<S>(value: &u64, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    if *value <= MAX_SAFE_INTEGER {
        serializer.serialize_u64(*value)
    } else {
        serializer.serialize_str(&value.to_string())
    }
}

/// Deserialisiert eine Zahl oder eine Dezimalzeichenkette als `u64`.
///
/// # Errors
///
/// Liefert einen Deserialisierungsfehler für negative, zu große oder nicht
/// numerische Werte.
pub fn deserialize<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    deserializer.deserialize_any(IntegerVisitor)
}

struct IntegerVisitor;

impl Visitor<'_> for IntegerVisitor {
    type Value = u64;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("eine nichtnegative ganze Zahl oder Dezimalzeichenkette")
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(value)
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        u64::try_from(value).map_err(|_| E::invalid_value(de::Unexpected::Signed(value), &self))
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        value
            .parse::<u64>()
            .map_err(|_| E::invalid_value(de::Unexpected::Str(value), &self))
    }
}

#[cfg(test)]
mod tests {
    use super::MAX_SAFE_INTEGER;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct Value {
        #[serde(with = "crate::serde_u64")]
        number: u64,
    }

    #[test]
    fn large_values_use_strings_and_small_values_use_numbers() {
        let small = serde_json::to_value(Value {
            number: MAX_SAFE_INTEGER,
        })
        .expect("kleine Zahl");
        assert_eq!(small["number"], MAX_SAFE_INTEGER);

        let large_value = MAX_SAFE_INTEGER + 1;
        let large = serde_json::to_value(Value {
            number: large_value,
        })
        .expect("große Zahl");
        assert_eq!(large["number"], large_value.to_string());

        let parsed: Value = serde_json::from_value(large).expect("große Zahl wieder lesen");
        assert_eq!(
            parsed,
            Value {
                number: large_value
            }
        );

        let numeric: Value = serde_json::from_str(&format!("{{\"number\":{}}}", MAX_SAFE_INTEGER))
            .expect("numerische Zahl lesen");
        assert_eq!(
            numeric,
            Value {
                number: MAX_SAFE_INTEGER
            }
        );
    }
}
