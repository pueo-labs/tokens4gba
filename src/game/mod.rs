//! Night Ferry Dispatch: everything the host makes for the cartridge.
//!
//! The cartridge program is ARM assembly in `asm/game`. This module holds the
//! Rust reference for its rules, and it draws, composes and packs the content.
//! None of this code runs on the handheld.

pub mod art;
pub mod bright;
pub mod build;
pub mod echo;
pub mod font;
pub mod habits;
pub mod layout;
pub mod music;
pub mod nights;
pub mod paint;
pub mod people;
pub mod robot;
pub mod rules;
pub mod save;
pub mod says;
pub mod scene;
pub mod sprites;
pub mod text;
