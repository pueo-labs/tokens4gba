//! Authored Night Ferry reference and static GBA ROM inspector.
//! The handheld never calls this code.

pub mod emu;
pub mod game;
pub mod lowwater;
pub mod rom;
pub mod survey;
pub mod vignette;

#[derive(Debug, Default, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Signal {
    #[default]
    Idle,
    Preview,
    Refused,
}

#[derive(Debug, Default, PartialEq, Eq, Hash, Clone, Copy)]
pub struct Harbor {
    pub east: bool,
    pub flood: bool,
    pub signal: Signal,
    pub boat_east: bool,
}

impl Harbor {
    pub fn press(&mut self, edges: u8) {
        if edges & 4 != 0 {
            self.flood = !self.flood;
        } else if edges & 2 != 0 {
            // Cancel wins over any new route.
        } else if edges & 48 != 0 {
            self.east = edges & 32 == 0;
        } else if edges & 1 != 0 {
            if self.east != self.flood {
                self.signal = Signal::Refused;
                return;
            }
            if self.signal != Signal::Preview {
                self.signal = Signal::Preview;
                return;
            }
            self.boat_east = self.east;
        } else {
            return;
        }
        self.signal = Signal::Idle;
    }
}
