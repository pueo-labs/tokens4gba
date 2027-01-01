//! Builds the cartridge once for each test program.
#![allow(dead_code)]

use ferry::game::build;
use std::sync::OnceLock;

pub struct Cart {
    pub rom: Vec<u8>,
    pub symbols: String,
}

impl Cart {
    pub fn at(&self, name: &str) -> u32 {
        build::symbol(&self.symbols, name).unwrap_or_else(|| panic!("no symbol {name}"))
    }
}

pub fn cart() -> &'static Cart {
    static CART: OnceLock<Cart> = OnceLock::new();
    CART.get_or_init(|| {
        build::build().expect("the cartridge builds");
        Cart {
            rom: std::fs::read(build::IMAGE).expect("an image"),
            symbols: std::fs::read_to_string(format!("{}/symbols.txt", build::DIR))
                .expect("a symbol listing"),
        }
    })
}

/// A small repeatable random source.
pub struct Dice(pub u32);

impl Dice {
    pub fn roll(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 % n
    }

    pub fn byte(&mut self, n: usize) -> u8 {
        self.roll(n as u32) as u8
    }
}
