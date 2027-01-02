//! Builds the cartridge once for each test program.
#![allow(dead_code)]

use ferry::game::build;
use ferry::game::echo::ECHOES;
use ferry::game::nights::usual;
use ferry::game::rules::*;
use ferry::game::says::Speech;
use ferry::game::text::{fill, line_at};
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

/// A speech as the reference says it, in full and on one line. `name` gives the
/// name of a passenger.
pub fn words(s: &Speech, name: &dyn Fn(u32) -> String) -> String {
    // The third blank is what somebody travels for, or what is said of them.
    let blank = |slot: usize, v: u32| match slot {
        2 => line_at(v as usize).to_string(),
        _ => name(v),
    };
    let lines: Vec<String> = s
        .lines
        .iter()
        .map(|l| fill(l.text, &s.args, &blank))
        .collect();
    lines.join(" ").replace('\n', " ")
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

/// Weather and traffic nobody would write by hand.
pub fn wild_night(d: &mut Dice) -> Night {
    let mut n = Night {
        tide: [0; TABLE],
        fog: [NO_FOG; TABLE],
        taken: [0; TABLE],
        flags: [LAMP; TABLE],
        requests: Vec::new(),
        open: d.roll(3) == 0,
        spare: if d.roll(4) == 0 { KINDLY } else { 0 },
    };
    let (mut tide, mut fog, mut taken, mut lamp) = (d.roll(150) as i32, 255i32, 0, LAMP);
    let (mut up, mut roll_in) = (1, 0);
    for t in 0..TABLE {
        if d.roll(40) == 0 {
            up = d.roll(5) as i32 - 2;
            roll_in = d.roll(9) as i32 - 4;
        }
        if d.roll(30) == 0 {
            taken = d.byte(128) & d.byte(128);
        }
        if d.roll(50) == 0 {
            lamp = d.byte(2);
        }
        tide = (tide + up).clamp(0, 159);
        fog = (fog + roll_in).clamp(40, 255);
        (n.tide[t], n.fog[t], n.taken[t], n.flags[t]) = (tide as u8, fog as u8, taken, lamp);
    }
    // Now and then nobody calls for the first hour or so.
    let lull = if d.roll(4) == 0 { 70 } else { 0 };
    for i in 0..1 + d.roll(10) as u16 {
        let from = d.byte(PLACES);
        let appears = lull + i * d.roll(30) as u16;
        let (known, other) = (d.byte(20), d.byte(4));
        // Three in four of the people of open water are about their usual
        // business.
        let need = usual(known).filter(|_| d.roll(4) != 0).unwrap_or(other);
        n.requests.push(Request {
            from,
            to: (from + 1 + d.byte(PLACES - 1)) % PLACES as u8,
            need,
            strict: d.roll(3) == 0,
            keeper: d.roll(6) == 0,
            appears,
            due: appears + 20 + d.roll(150) as u16,
            known,
            odd: usual(known).is_some_and(|u| u != need),
            // Any words at all, if there are some for every way it can go.
            echo: Some(d.byte(ECHOES.len()))
                .filter(|e| !ECHOES[usize::from(*e)].words[1].is_empty())
                .unwrap_or(NOBODY),
        });
    }
    n
}
