//! The cartridge's save, as `asm/game/save.s` writes it.

use super::layout::offset;

pub const WORDS: usize = 53;
/// Words in a log that remembered trips in two bits. Those could be wrong, and
/// are forgotten.
pub const TWO_BIT_WORDS: usize = 49;
/// Words in a log from before anybody in open water remembered a trip.
pub const PLAIN_WORDS: usize = 48;
/// Words in a log from before the screen setting and the town windows.
pub const OLD_WORDS: usize = 37;
/// Windows lit for people nobody can name: old logs and open water.
pub const EXTRA_MOST: u32 = 16;
pub const COPY: usize = 0x100;
const MARK: u32 = 0x4e46_4434;

/// Check word over the mark and the saved words.
pub fn check(words: &[u32]) -> u32 {
    words
        .iter()
        .fold(0x1931, |sum: u32, w| w.wrapping_add(sum.rotate_right(27)))
}

/// What a save holds, in the order the cartridge keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Save(pub [u32; WORDS]);

impl Default for Save {
    fn default() -> Self {
        Self([0; WORDS])
    }
}

impl Save {
    fn at(name: &str) -> usize {
        (offset(name) - offset("sv_turn")) / 4
    }

    pub fn get(&self, name: &str) -> u32 {
        self.0[Self::at(name)]
    }

    pub fn set(&mut self, name: &str, value: u32) {
        self.0[Self::at(name)] = value;
    }

    /// How the last trip went for everybody in open water.
    pub fn past(&self) -> [u32; 2] {
        [0, 1].map(|i| self.0[Self::at("sv_past") + i])
    }

    pub fn set_past(&mut self, past: [u32; 2]) {
        self.0[Self::at("sv_past")..][..2].copy_from_slice(&past);
    }

    pub fn set_word(&mut self, at: usize, value: u32) {
        self.0[at] = value;
    }

    /// A log that opens on the given night, numbered from zero.
    pub fn at_night(night: u32) -> Self {
        let mut s = Self::default();
        s.set("sv_turn", 1);
        s.set("sv_night", night);
        s.set("sv_carried", 1);
        s.set("sv_done", u32::from(night >= 8));
        s.set("sv_screen", 1);
        s
    }

    /// Cartridge RAM holding this save in the copy its turn belongs to.
    pub fn image(&self) -> Vec<u8> {
        self.written(MARK, WORDS)
    }

    /// The same log as earlier versions of the cartridge wrote it.
    pub fn old_images(&self) -> [Vec<u8>; 3] {
        [
            self.written(MARK - 1, TWO_BIT_WORDS),
            self.written(MARK - 2, PLAIN_WORDS),
            self.written(MARK - 3, OLD_WORDS),
        ]
    }

    fn written(&self, mark: u32, count: usize) -> Vec<u8> {
        let mut out = vec![0xff; 0x8000];
        let mut words = vec![mark];
        words.extend(&self.0[..count]);
        words.push(check(&words));
        let at = self.get("sv_turn") as usize % 2 * COPY;
        for (i, w) in words.iter().enumerate() {
            out[at + i * 4..at + i * 4 + 4].copy_from_slice(&w.to_le_bytes());
        }
        out
    }

    /// The newest whole copy, or none.
    pub fn read(ram: &[u8]) -> Option<Self> {
        let copy = |n: usize| {
            let words: Vec<u32> = ram[n * COPY..n * COPY + (WORDS + 2) * 4]
                .chunks(4)
                .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .collect();
            let count = match words[0] {
                MARK => WORDS,
                m if m == MARK - 1 => TWO_BIT_WORDS,
                m if m == MARK - 2 => PLAIN_WORDS,
                m if m == MARK - 3 => OLD_WORDS,
                _ => return None,
            };
            if check(&words[..=count]) != words[count + 1] {
                return None;
            }
            let mut s = Self::default();
            let kept = if count == TWO_BIT_WORDS {
                PLAIN_WORDS
            } else {
                count
            };
            s.0[..kept].copy_from_slice(&words[1..=kept]);
            if count == OLD_WORDS {
                s.set("sv_extra", s.get("sv_carried").min(EXTRA_MOST));
            }
            Some(s)
        };
        [copy(0), copy(1)]
            .into_iter()
            .flatten()
            .max_by_key(|s| s.get("sv_turn"))
    }
}
