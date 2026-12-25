//! Tabellen nach Kennung mit einer kurzen Streufunktion. Kennungen sind schon
//! gleichmäßig verteilt, jede Eingabe prüft Zehntausende davon.
use std::hash::{BuildHasherDefault, Hasher};

pub(crate) type HashMap<K, V> = std::collections::HashMap<K, V, BuildHasherDefault<Quick>>;
pub(crate) type HashSet<K> = std::collections::HashSet<K, BuildHasherDefault<Quick>>;

#[derive(Default)]
pub(crate) struct Quick(u64);
impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut own = [0; 8];
            own[..part.len()].copy_from_slice(part);
            self.write_u64(u64::from_le_bytes(own));
        }
    }
    fn write_u64(&mut self, value: u64) {
        let wide = u128::from(self.0 ^ value) * 0x9e37_79b9_7f4a_7c15;
        self.0 = (wide ^ (wide >> 64)) as u64 ^ self.0.rotate_left(23);
    }
    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}
