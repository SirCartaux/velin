//! Kanonische JSON-Darstellung für native Vélin-Dateien.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use unicode_normalization::UnicodeNormalization;

use crate::error::FormatError;

/// Serialisiert einen Wert als kanonisches JSON mit abschließendem LF.
///
/// Objektfelder werden nach ihren UTF-8-Bytes sortiert, Texte in NFC
/// normalisiert und die Ausgabe kompakt gehalten. Die Funktion ist die
/// einzige Schreibstelle für Nutzdateien und Manifeste.
pub(crate) fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, FormatError> {
    let value = serde_json::to_value(value)?;
    let normalized = normalize_value(value);
    let mut bytes = serde_json::to_vec(&normalized)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Deserialisiert eine UTF-8-JSON-Datei.
pub(crate) fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, FormatError> {
    Ok(serde_json::from_slice(bytes)?)
}

/// Normalisiert einen JSON-Baum für die kanonische Ausgabe.
fn normalize_value(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries = map
                .into_iter()
                .map(|(key, value)| (normalize_string(&key), normalize_value(value)))
                .collect::<Vec<_>>();
            entries.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
            let mut object = Map::new();
            for (key, value) in entries {
                object.insert(key, value);
            }
            Value::Object(object)
        }
        Value::Array(values) => Value::Array(values.into_iter().map(normalize_value).collect()),
        Value::String(text) => Value::String(normalize_string(&text)),
        other => other,
    }
}

fn normalize_string(text: &str) -> String {
    text.nfc().collect()
}

/// Gibt die kleingeschriebene SHA-256-Prüfsumme zurück.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digest = Sha256::digest(bytes);
    let mut result = String::with_capacity(64);
    for byte in digest {
        result.push(char::from(HEX[usize::from(byte >> 4)]));
        result.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::encode;

    #[test]
    fn canonical_json_sorts_fields_and_normalizes_text() {
        let value = serde_json::json!({
            "z": "Cafe\u{301}",
            "a": { "b": 2, "a": 1 },
        });
        let bytes = encode(&value).expect("kanonisches JSON");
        let text = String::from_utf8(bytes).expect("UTF-8");
        assert_eq!(text, "{\"a\":{\"a\":1,\"b\":2},\"z\":\"Café\"}\n");
    }
}
