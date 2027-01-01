//! The cartridge's save, as `asm/game/save.s` writes it.

use super::layout::offset;

pub const WORDS: usize = 37;
pub const COPY: usize = 0x100;
const MARK: u32 = 0x4e46_4431;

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

    /// A log that opens on the given night, numbered from zero.
    pub fn at_night(night: u32) -> Self {
        let mut s = Self::default();
        s.set("sv_turn", 1);
        s.set("sv_night", night);
        s.set("sv_carried", 1);
        s.set("sv_done", u32::from(night >= 8));
        s
    }

    /// Cartridge RAM holding this save in the copy its turn belongs to.
    pub fn image(&self) -> Vec<u8> {
        let mut out = vec![0xff; 0x8000];
        let mut words = vec![MARK];
        words.extend(self.0);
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
            let whole = words[0] == MARK && check(&words[..WORDS + 1]) == words[WORDS + 1];
            whole.then(|| Self(std::array::from_fn(|i| words[i + 1])))
        };
        [copy(0), copy(1)]
            .into_iter()
            .flatten()
            .max_by_key(|s| s.get("sv_turn"))
    }
}
