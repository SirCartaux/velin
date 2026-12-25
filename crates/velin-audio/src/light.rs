//! Welche Zeilen gerade zu hören sind. Alle Töne laufen immer mit, die
//! dunklen nur lautlos. So ist jede Zeile sofort da, auch mitten im Ton.
use velin_playback::Note;

/// Frames, über die eine Zeile auf- oder abblendet: 15 ms.
const GLIDE: u32 = 720;
/// Zeilen mit eigenem Bit. Davor stehen die immer hellen Klänge und die, die
/// zu keiner Zeile gehören.
const LINES: usize = 128;
const OTHERS: u8 = 1;
const FIRST: u8 = 2;

pub(crate) struct Light {
    levels: Box<[f32]>,
    /// Ohne ein Bit ist alles hell.
    lit: u128,
    left: u32,
}
/// Platz einer Note im Licht. Platz 0 bleibt immer hell, etwa für den Klick
/// und mitgespielte Tasten.
pub(crate) fn place(note: &Note) -> u8 {
    let own = u8::try_from(note.staff).ok();
    let own = own.filter(|s| usize::from(*s) < LINES);
    own.map_or(OTHERS, |s| s + FIRST)
}
impl Light {
    pub fn new(lit: u128) -> Self {
        let mut own = Self {
            levels: vec![1.; LINES + usize::from(FIRST)].into(),
            lit,
            left: 0,
        };
        for i in 0..own.levels.len() {
            own.levels[i] = own.goal(i);
        }
        own
    }
    pub fn load(&mut self, lit: u128) {
        if lit != self.lit {
            self.lit = lit;
            self.left = GLIDE;
        }
    }
    /// Ob ein Platz hell ist oder es gerade wird.
    pub fn shines(&self, place: u8) -> bool {
        place == 0 || self.lit == 0 || place >= FIRST && self.lit >> (place - FIRST) & 1 == 1
    }
    fn goal(&self, place: usize) -> f32 {
        let bright = u8::try_from(place).is_ok_and(|p| self.shines(p));
        f32::from(u8::from(bright))
    }
    pub fn level(&self, place: u8) -> f32 {
        self.levels[usize::from(place)]
    }
    /// Ein Frame weiter.
    pub fn step(&mut self) {
        if self.left == 0 {
            return;
        }
        for i in 0..self.levels.len() {
            let goal = self.goal(i);
            self.levels[i] = if self.left == 1 {
                goal
            } else {
                self.levels[i] + (goal - self.levels[i]) / self.left as f32
            };
        }
        self.left -= 1;
    }
}
