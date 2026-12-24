//! Bytes als Base64 in Textformaten.
use serde::{Deserialize, Deserializer, Serializer, de::Error};
use std::sync::Arc;

const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Schreibt Bytes als Base64 mit Füllzeichen.
#[must_use]
pub fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for part in bytes.chunks(3) {
        let byte = |i: usize| u32::from(part.get(i).copied().unwrap_or(0));
        let word = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            let index = word >> (18 - 6 * i) & 63;
            out.push(if i <= part.len() {
                char::from(TABLE[index as usize])
            } else {
                '='
            });
        }
    }
    out
}
/// Liest Base64 mit Füllzeichen. Andere Zeichen ergeben keinen Inhalt.
#[must_use]
pub fn decode(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let fill = text.iter().rev().take_while(|c| **c == b'=').count();
    if fill > 2 {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut word, mut bits) = (0_u32, 0);
    for c in &text[..text.len() - fill] {
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        word = (word << 6 | u32::from(value)) & 0xff_ffff;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((word >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}
pub(crate) fn serialize<S: Serializer>(bytes: &Arc<[u8]>, to: S) -> Result<S::Ok, S::Error> {
    to.serialize_str(&encode(bytes))
}
pub(crate) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Arc<[u8]>, D::Error> {
    let text = String::deserialize(from)?;
    let bytes = decode(&text).ok_or_else(|| D::Error::custom("ungültiges Base64"))?;
    Ok(bytes.into())
}

#[cfg(test)]
mod tests {
    use super::{decode, encode};
    #[test]
    fn known_words_go_both_ways() {
        for (plain, coded) in [
            ("", ""),
            ("Vel", "VmVs"),
            ("Veli", "VmVsaQ=="),
            ("Velin", "VmVsaW4="),
        ] {
            assert_eq!(encode(plain.as_bytes()), coded);
            assert_eq!(decode(coded).unwrap(), plain.as_bytes());
        }
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(decode(&encode(&all)).unwrap(), all);
        assert!(decode("abc").is_none() && decode("ab?=").is_none());
    }
}
