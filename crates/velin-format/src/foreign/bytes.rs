//! Lesen von Zahlen und Texten aus alten Binärformaten.

/// Text in Windows-1252, der üblichen Zeichentafel dieser Programme.
pub(super) fn latin(bytes: &[u8]) -> String {
    const HIGH: [char; 32] = [
        '€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘',
        '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', ' ', 'ž', 'Ÿ',
    ];
    bytes
        .iter()
        .map(|b| match b {
            0x80..=0x9f => HIGH[usize::from(b - 0x80)],
            own => char::from(*own),
        })
        .collect()
}
type Read<T> = Result<T, String>;
pub(super) struct Bytes<'a> {
    data: &'a [u8],
    pub at: usize,
}
impl<'a> Bytes<'a> {
    pub const fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }
    pub fn take(&mut self, count: usize) -> Read<&'a [u8]> {
        let end = self.at.checked_add(count);
        let own = end.and_then(|end| self.data.get(self.at..end));
        let own = own.ok_or("Die Datei endet mitten in den Noten.")?;
        self.at += count;
        Ok(own)
    }
    pub fn skip(&mut self, count: usize) -> Read<()> {
        self.take(count).map(|_| ())
    }
    pub fn left(&self) -> usize {
        self.data.len().saturating_sub(self.at)
    }
    pub fn u8(&mut self) -> Read<u8> {
        Ok(self.take(1)?[0])
    }
    pub fn i8(&mut self) -> Read<i8> {
        Ok(self.u8()?.cast_signed())
    }
    pub fn u16(&mut self) -> Read<u16> {
        let own = self.take(2)?;
        Ok(u16::from_le_bytes([own[0], own[1]]))
    }
    pub fn i32(&mut self) -> Read<i32> {
        let own = self.take(4)?;
        Ok(i32::from_le_bytes([own[0], own[1], own[2], own[3]]))
    }
    /// Anzahl, die zur Restlänge der Datei passen muss.
    pub fn count(&mut self, most: usize) -> Read<usize> {
        let own = self.i32()?;
        usize::try_from(own)
            .ok()
            .filter(|n| *n <= most)
            .ok_or_else(|| "Die Datei ist beschädigt.".into())
    }
    /// Länge in einem Byte, danach ein Feld fester Breite.
    pub fn field(&mut self, width: usize) -> Read<String> {
        let long = usize::from(self.u8()?);
        let own = self.take(width)?;
        Ok(latin(&own[..long.min(width)]))
    }
    /// Länge in einem Byte, danach so viele Zeichen.
    pub fn short(&mut self) -> Read<String> {
        let long = usize::from(self.u8()?);
        Ok(latin(self.take(long)?))
    }
}
