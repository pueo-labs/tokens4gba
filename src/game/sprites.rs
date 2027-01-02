//! Every moving thing: ferry, ship, markers, gauges, the mate and the title.

use super::paint::{Canvas, Rgb, Tile, bayer, bgr15, hex, mix, sprite};
use super::people;

/// One named run of sprite tiles.
pub struct Cel {
    pub name: &'static str,
    pub tiles: Vec<Tile>,
    pub bank: u16,
}

pub struct Sheet {
    pub cels: Vec<Cel>,
    pub palettes: [[u16; 16]; 16],
}

const INK: Rgb = hex(0x0b1226);

const BOAT: [u32; 15] = [
    0x0b1226, 0xf4ecd8, 0xd0c4b4, 0x9a8f98, 0x5f5a78, 0x2c3a6a, 0x1c2548, 0xc8404c, 0x8a2c40,
    0xffd27a, 0xfff6d8, 0xe89a4a, 0xa86a48, 0x6e4540, 0x35a08a,
];
const SIGN: [u32; 15] = [
    0x0b1226, 0xfff6e0, 0xe8dcc8, 0x2c9a78, 0x3a68b0, 0xd88a34, 0x94603c, 0x26335c, 0x8f9cc0,
    0xffd27a, 0xffffff, 0xd84c50, 0x5f74ac, 0x3b4a78, 0x62d0a8,
];
const MATE: [u32; 15] = [
    0x141830, 0x21305a, 0x35508a, 0xc98a62, 0xa86a4c, 0x7c4a3c, 0xe8b084, 0xe0a838, 0xb07a28,
    0xffd470, 0x2a1c28, 0x4a3038, 0xfff6e8, 0xb8484c, 0x5a8fb8,
];
const LOGO: [u32; 15] = [
    0x080d20, 0x1b2450, 0xfffbe8, 0xffeeb8, 0xffd878, 0xffb848, 0xf08c38, 0xb85838, 0x6a3440,
    0xe8f4ff, 0xa8c8f0, 0x6c94d0, 0x3f60a0, 0x26396c, 0xff7058,
];
const GLOW: [u32; 15] = [
    0x14243e, 0x262c42, 0x443a44, 0x624844, 0x805440, 0x9c6846, 0xb87e4e, 0xd4965a, 0xecb06a,
    0xffca80, 0xffe0a0, 0x1c3a60, 0x2c5484, 0x4a7cb0, 0x8ab4dc,
];

/// The clock, the tide board and the signs in the panel have a bank of their own.
/// At night it is the same as `SIGN`. On the bright screen they are ink on
/// paper, like the panel.
pub const BOARD: u16 = 8;
const PAPER: [(u32, u32); 4] = [
    (0x0b1226, 0xeef2f4),
    (0xfff6e0, 0x101c48),
    (0xffffff, 0x101c48),
    (0xffd27a, 0xa83000),
];

/// The bright colors of that bank.
pub fn paper() -> [u16; 16] {
    bank(&SIGN.map(|c| PAPER.iter().find(|p| p.0 == c).map_or(c, |p| p.1)))
}

/// The colors a picture in this bank is drawn with.
fn drawn(bank: u16) -> Vec<Rgb> {
    let banks = [&BOAT, &SIGN, &MATE, &LOGO, &GLOW];
    colors(if bank == BOARD {
        &SIGN
    } else {
        banks[bank as usize]
    })
}

fn colors<const N: usize>(p: &[u32; N]) -> Vec<Rgb> {
    p.iter().map(|c| hex(*c)).collect()
}

fn bank(p: &[u32; 15]) -> [u16; 16] {
    std::array::from_fn(|i| if i == 0 { 0 } else { bgr15(hex(p[i - 1])) })
}

/// The ferry from above, bow to the east.
fn ferry_top() -> Canvas {
    let mut c = Canvas::new(32, 32);
    for y in 0..32 {
        for x in 0..32 {
            let (fx, fy) = (x as f32 - 15.5, y as f32 - 15.5);
            let half = if fx > 2.0 {
                6.0 * (1.0 - ((fx - 2.0) / 12.0).powi(2)).max(0.0).sqrt()
            } else {
                6.0 - ((-fx - 8.0) / 4.0).max(0.0).powi(2) * 2.4
            };
            if fx < -12.5 || half <= 0.0 || fy.abs() > half {
                continue;
            }
            let rim = half - fy.abs();
            let tone = if rim < 1.1 {
                0x2c3a6a
            } else if rim < 2.1 {
                0xf4ecd8
            } else if (x + 1) % 3 == 0 {
                0x6e4540
            } else {
                0xa86a48
            };
            c.set(x, y, hex(tone));
        }
    }
    c.rect(8, 12, 12, 8, hex(0xd0c4b4));
    c.rect(8, 12, 12, 1, hex(0xf4ecd8));
    c.rect(8, 19, 12, 1, hex(0x9a8f98));
    for x in [9, 12, 15] {
        c.rect(x, 13, 2, 1, hex(0xffd27a));
        c.rect(x, 18, 2, 1, hex(0xffd27a));
    }
    c.rect(18, 13, 3, 6, hex(0xffd27a));
    c.rect(18, 13, 1, 6, hex(0xf4ecd8));
    c.rect(11, 14, 4, 4, hex(0xc8404c));
    c.rect(12, 15, 2, 2, hex(0x0b1226));
    c.set(26, 15, hex(0xfff6d8));
    c.set(26, 16, hex(0xfff6d8));
    c.set(4, 15, hex(0xe89a4a));
    c.outline(INK);
    c
}

/// The ferry from the side, for the title and the crossings between nights.
fn ferry_side() -> Canvas {
    let mut c = Canvas::new(64, 32);
    for y in 19..29 {
        let t = y - 19;
        let (x0, x1) = (4 + t / 3, 61 - t);
        for x in x0..x1 {
            let tone = match t {
                0 => 0xf4ecd8,
                1 | 2 => 0x2c3a6a,
                3 => 0xf4ecd8,
                7.. => 0x8a2c40,
                _ => 0x1c2548,
            };
            c.set(x, y, hex(tone));
        }
    }
    c.rect(8, 12, 40, 7, hex(0xf4ecd8));
    c.rect(8, 18, 40, 1, hex(0x9a8f98));
    c.rect(7, 11, 43, 1, hex(0xd0c4b4));
    for i in 0..9 {
        c.rect(10 + i * 4, 13, 3, 4, hex(0xffd27a));
        c.set(10 + i * 4, 13, hex(0xfff6d8));
    }
    c.rect(35, 5, 12, 6, hex(0xf4ecd8));
    c.rect(34, 4, 14, 1, hex(0xa86a48));
    c.rect(38, 6, 8, 3, hex(0xffd27a));
    c.rect(42, 6, 1, 3, hex(0x5f5a78));
    c.rect(20, 2, 7, 9, hex(0xc8404c));
    c.rect(20, 2, 7, 2, hex(0x0b1226));
    c.rect(20, 5, 7, 1, hex(0xf4ecd8));
    c.rect(25, 6, 2, 5, hex(0x8a2c40));
    c.rect(41, 0, 1, 4, hex(0x5f5a78));
    c.set(41, 0, hex(0xfff6d8));
    for x in (50..60).step_by(3) {
        c.rect(x, 16, 1, 3, hex(0xd0c4b4));
    }
    c.rect(50, 16, 10, 1, hex(0xd0c4b4));
    c.set(5, 15, hex(0xe89a4a));
    c.rect(5, 16, 1, 3, hex(0x9a8f98));
    c.outline(INK);
    c
}

/// A coaster lying at a berth.
fn coaster() -> Canvas {
    let mut c = Canvas::new(32, 16);
    for y in 4..14 {
        let t = y - 4;
        let (x0, x1) = (1 + t / 4, 30 - t / 2);
        for x in x0..x1 {
            let tone = match t {
                0 => 0xd0c4b4,
                1..=3 => 0x6e4540,
                4 => 0xa86a48,
                _ => 0x1c2548,
            };
            c.set(x, y, hex(tone));
        }
    }
    for x in [11, 17, 23] {
        c.rect(x, 5, 4, 2, hex(0xa86a48));
    }
    c.rect(2, 1, 7, 6, hex(0xd0c4b4));
    c.rect(3, 2, 5, 2, hex(0xffd27a));
    c.rect(20, 0, 1, 5, hex(0x9a8f98));
    c.outline(INK);
    c
}

const TRAIN_ICON: [&str; 8] = [
    ".bbbbbb.", ".bwwwwb.", ".bwwwwb.", ".bbbbbb.", ".bybbyb.", ".bbbbbb.", "..n..n..", ".nnnnnn.",
];
const DOCTOR_ICON: [&str; 8] = [
    "...gg...", "...gg...", ".gggggg.", ".gggggg.", "...gg...", "...gg...", "........", "........",
];
const HOME_ICON: [&str; 8] = [
    "...oo...", "..oooo..", ".oooooo.", "oooooooo", ".cccccc.", ".cnccyc.", ".cncccc.", ".cncccc.",
];
const CARGO_ICON: [&str; 8] = [
    "........", ".ooooob.", ".obbbob.", ".oboobb.", ".oboobb.", ".obbbob.", ".ooooob.", "........",
];

fn icon(i: usize) -> Canvas {
    let mut c = Canvas::new(8, 8);
    let rows = [&DOCTOR_ICON, &TRAIN_ICON, &HOME_ICON, &CARGO_ICON][i];
    let brown = if i == 3 { 0x94603c } else { 0x3a68b0 };
    let key = [
        ('g', hex(0x2c9a78)),
        ('b', hex(brown)),
        ('w', hex(0xffffff)),
        ('y', hex(0xffd27a)),
        ('n', hex(0x26335c)),
        ('o', hex(0xd88a34)),
        ('c', hex(0x94603c)),
    ];
    c.stamp(0, 0, rows, &key);
    c
}

/// A call from a berth: a speech bubble with the reason inside.
fn bubble(i: usize, rim: u32) -> Canvas {
    let mut c = Canvas::new(16, 16);
    for y in 0..13 {
        for x in 0..16 {
            let corner = (x == 0 || x == 15) && (y == 0 || y == 12);
            if !corner {
                let edge = x == 0 || x == 15 || y == 0 || y == 12;
                c.set(x, y, hex(if edge { rim } else { 0xfff6e0 }));
            }
        }
    }
    c.rect(6, 12, 4, 1, hex(0xfff6e0));
    c.line(5, 13, 8, 15, hex(rim));
    c.line(10, 13, 8, 15, hex(rim));
    c.rect(7, 13, 3, 1, hex(0xfff6e0));
    let art = icon(i);
    for y in 0..8 {
        for x in 0..8 {
            if let Some(p) = art.get(x, y) {
                c.set(x + 4, y + 2, p);
            }
        }
    }
    c
}

/// The corner bracket that marks the chosen berth.
fn bracket() -> Canvas {
    let mut c = Canvas::new(32, 32);
    for (sx, sy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
        let (ox, oy) = (if sx > 0 { 4 } else { 27 }, if sy > 0 { 4 } else { 27 });
        for i in 0..7 {
            for (x, y) in [(ox + sx * i, oy), (ox, oy + sy * i)] {
                c.set(x, y, hex(0xffffff));
            }
            for (x, y) in [(ox + sx * i, oy + sy), (ox + sx, oy + sy * i)] {
                if c.get(x, y).is_none() {
                    c.set(x, y, hex(0xffd27a));
                }
            }
        }
    }
    c.outline(INK);
    c
}

fn flag() -> Canvas {
    let mut c = Canvas::new(16, 16);
    c.rect(4, 1, 1, 14, hex(0xfff6e0));
    for y in 2..8 {
        c.rect(
            5,
            y,
            9 - (y - 2) % 3,
            1,
            hex(if y < 5 { 0xd84c50 } else { 0xffd27a }),
        );
    }
    c.outline(INK);
    c
}

fn star(full: bool) -> Canvas {
    let mut c = Canvas::new(16, 16);
    for y in 0..16 {
        for x in 0..16 {
            let (fx, fy) = (x as f32 - 7.5, y as f32 - 8.0);
            let a = fx.atan2(-fy);
            let k = std::f32::consts::TAU / 5.0;
            let t = ((a / k + 10.0).fract() - 0.5).abs() * 2.0;
            let r = 2.9 + 3.9 * t * t;
            if fx.hypot(fy) < r {
                let tone = if !full {
                    0x26335c
                } else if fy < -1.0 || fx < -2.0 {
                    0xfff6e0
                } else {
                    0xffd27a
                };
                c.set(x, y, hex(tone));
            }
        }
    }
    c.outline(if full { hex(0xd88a34) } else { hex(0x5f74ac) });
    c
}

/// Slack water: no arrow either way.
fn slack() -> Canvas {
    let mut c = Canvas::new(8, 8);
    for y in [2, 5] {
        c.rect(0, y, 7, 1, hex(0xffffff));
    }
    c.outline(INK);
    c
}

/// Small words for the map: gold, with a dark rim.
fn word(text: &str) -> Canvas {
    let mut c = Canvas::new(32, 16);
    let mut x = 1;
    for ch in text.chars() {
        let Some((rows, w)) = super::font::glyph(ch) else {
            continue;
        };
        for (y, row) in rows.iter().enumerate() {
            for i in (0..8).filter(|i| row >> i & 1 != 0) {
                c.set(x + i, 2 + y as i32, hex(0xffd27a));
            }
        }
        x += if ch == ' ' { 2 } else { i32::from(w) + 1 };
    }
    c.outline(INK);
    c
}

/// Water over a pier, in the tide's own palette: index 1 is wet light, 2 is
/// foam and the rest are depths. The lamp post stays clear of it.
fn flood(place: usize, frame: i32) -> Vec<Tile> {
    let (w, h, post) = [(15, 7, Some(13)), (12, 7, Some(10)), (15, 6, Some(13))][place];
    let mut px = [[0u8; 16]; 16];
    for (y, row) in px.iter_mut().enumerate() {
        for (x, p) in row.iter_mut().enumerate() {
            let (x, y) = (x as i32, y as i32);
            let (ix, iy) = (x - 1, y - 3);
            if !(0..w).contains(&ix) || !(0..h).contains(&iy) {
                continue;
            }
            let ragged = bayer(x + frame, y) > 0.55;
            let edge = ix == 0 || iy == 0 || ix == w - 1 || iy == h - 1;
            let wave = (x + y * 3 + frame * 3) % 9;
            *p = match () {
                () if edge && ragged => 0,
                () if edge => 2,
                () if wave == 0 => 1,
                // Planks, seen through a foot of water.
                () if ix % 4 == 3 => 10,
                () => 12,
            };
            if post.is_some_and(|q| (x - q).abs() <= 1) && iy < 5 {
                *p = if y == 7 && x != post.unwrap_or(0) {
                    2
                } else {
                    0
                };
            }
        }
    }
    (0..4)
        .map(|t| std::array::from_fn(|i| px[t / 2 * 8 + i / 8][t % 2 * 8 + i % 8]))
        .collect()
}

/// The tide board: marks for each level. A float moves beside it.
fn gauge() -> Canvas {
    let mut c = Canvas::new(16, 32);
    c.rect(3, 0, 9, 32, hex(0x0b1226));
    c.rect(4, 1, 7, 30, hex(0xfff6e0));
    for y in 1..31 {
        // Five levels of six pixels. The top band is the spring tide.
        let level = 4 - (y - 1) / 6;
        let tone = [0x3b4a78, 0x3a68b0, 0x2c9a78, 0xd88a34, 0xd84c50][level as usize];
        c.rect(8, y, 3, 1, hex(tone));
        if (y - 1) % 6 == 0 {
            c.rect(4, y, 7, 1, hex(0x0b1226));
        }
    }
    c
}

/// A quiet dark ground for the clock and the tide board.
fn plate() -> Canvas {
    let mut c = Canvas::new(32, 16);
    c.rect(0, 0, 32, 16, INK);
    c
}

/// The lighthouse again, to stand in front of the fog on the bright screen.
fn tower(lit: bool) -> Canvas {
    let mut c = Canvas::new(16, 32);
    for y in 11..32 {
        let half = 3.0 + (y - 11) as f32 / 12.0;
        for x in (8.0 - half) as i32..=(8.0 + half) as i32 {
            let red = (y - 11) / 6 % 2 == 1;
            let shade = x > 9;
            c.set(
                x,
                y,
                hex(match (red, shade) {
                    (true, false) => 0xc8404c,
                    (true, true) => 0x8a2c40,
                    (false, false) => 0xf4ecd8,
                    (false, true) => 0xd0c4b4,
                }),
            );
        }
    }
    c.rect(4, 10, 9, 1, hex(0xf4ecd8));
    c.rect(5, 4, 7, 6, hex(if lit { 0xffd27a } else { 0x2c3a6a }));
    for x in [7, 10] {
        c.rect(x, 4, 1, 6, hex(0x5f5a78));
    }
    c.rect(4, 3, 9, 1, hex(0x5f5a78));
    c.rect(6, 1, 5, 2, hex(0xc8404c));
    c.outline(INK);
    c
}

fn arrow(up: bool) -> Canvas {
    let mut c = Canvas::new(8, 8);
    for i in 0..4 {
        let y = if up { 1 + i } else { 6 - i };
        c.rect(3 - i, y, 1 + i * 2, 1, hex(0xffffff));
    }
    c.outline(INK);
    c
}

fn digit(ch: char) -> Canvas {
    let mut c = Canvas::new(8, 16);
    if let Some((rows, w)) = super::font::glyph(ch) {
        for (y, row) in rows.iter().enumerate() {
            for x in 0..i32::from(w) {
                if row >> x & 1 != 0 {
                    c.rect(1 + x, 2 + y as i32, 2, 1, hex(0xfff6e0));
                }
            }
        }
    }
    c.outline(INK);
    c
}

/// "PRESS START", for the foot of the title picture.
fn press() -> Canvas {
    let mut c = Canvas::new(64, 16);
    let mut x = 1;
    for ch in "PRESS START".chars() {
        let Some((rows, w)) = super::font::glyph(ch) else {
            continue;
        };
        for (y, row) in rows.iter().enumerate() {
            for i in (0..8).filter(|i| row >> i & 1 != 0) {
                c.set(x + i, 3 + y as i32, hex(0xfff6e0));
            }
        }
        x += i32::from(w) + 1;
    }
    c.outline(INK);
    c
}

fn mate(face: usize) -> Canvas {
    let mut c = Canvas::new(32, 32);
    for y in 0..32 {
        for x in 0..32 {
            let warm = 1.0 - ((x as f32 - 4.0).hypot(y as f32 - 4.0) / 26.0);
            let t = warm + (bayer(x, y) - 0.5) * 0.3;
            let tone = if t > 0.55 {
                0x35508a
            } else if t > 0.2 {
                0x21305a
            } else {
                0x141830
            };
            c.set(x, y, hex(tone));
        }
    }
    let (skin, shade, deep) = (hex(0xc98a62), hex(0xa86a4c), hex(0x7c4a3c));
    // Oilskin coat and collar.
    for y in 24..32 {
        let half = 8 + (y - 24) * 2;
        for x in 16 - half..16 + half {
            let tone = if x < 12 {
                0xffd470
            } else if x < 21 {
                0xe0a838
            } else {
                0xb07a28
            };
            c.set(x, y, hex(tone));
        }
    }
    c.line(16, 27, 16, 31, hex(0xb07a28));
    // Curls.
    for (x, y, r) in [
        (8, 14, 3.0),
        (7, 18, 3.0),
        (8, 22, 2.6),
        (24, 14, 3.0),
        (25, 18, 3.0),
        (24, 22, 2.6),
    ] {
        c.disc(x as f32, y as f32, r, r, hex(0x2a1c28));
        c.set(x - 1, y - 1, hex(0x4a3038));
    }
    c.rect(13, 22, 7, 5, deep);
    c.rect(11, 25, 11, 2, hex(0x5a8fb8));
    c.rect(12, 24, 9, 1, hex(0x5a8fb8));
    c.disc(16.0, 16.0, 7.2, 8.2, skin);
    for y in 9..25 {
        for x in 19..24 {
            let inside = ((x as f32 - 16.0) / 7.2).hypot((y as f32 - 16.0) / 8.2) <= 1.0;
            if inside && (x > 20 || bayer(x, y) > 0.5) {
                c.set(x, y, shade);
            }
        }
    }
    c.rect(11, 18, 2, 1, hex(0xe8b084));
    // Knitted cap.
    c.disc(16.0, 9.0, 8.4, 7.4, hex(0xb07a28));
    c.disc(14.6, 8.2, 6.6, 6.0, hex(0xe0a838));
    for x in (9..24).step_by(3) {
        c.line(x, 3 + (x - 16).abs() / 3, x, 9, hex(0xb07a28));
    }
    c.rect(8, 9, 17, 3, hex(0xe0a838));
    for x in 8..25 {
        c.set(x, 9 + (x & 1), hex(0xffd470));
        c.set(x, 12, if x % 2 == 0 { hex(0xb07a28) } else { deep });
    }
    c.disc(16.0, 1.6, 2.0, 1.8, hex(0xffd470));
    // Face.
    let ink = hex(0x2a1c28);
    for (side, x) in [(-1, 12), (1, 18)] {
        match face {
            2 => c.rect(x, 17, 3, 1, ink),
            4 => {
                c.rect(x, 16, 3, 1, ink);
                c.set(x - 1, 17, ink);
                c.set(x + 3, 17, ink);
            }
            _ => {
                c.rect(x, 15, 3, 3, hex(0xfff6e8));
                c.rect(x + 1, 15, 2, 3, ink);
                c.set(x + 1, 15, hex(0xfff6e8));
                c.rect(x, 14, 3, 1, ink);
            }
        }
        let lift = if face == 3 { side } else { 0 };
        c.set(x, 13 + lift.max(0), ink);
        c.set(x + 1, 13 - i32::from(face == 4), ink);
        c.set(x + 2, 13 + (-lift).max(0), ink);
    }
    c.rect(16, 17, 1, 3, shade);
    c.rect(15, 19, 2, 1, shade);
    let red = hex(0xb8484c);
    match face {
        1 => {
            c.rect(14, 21, 5, 2, deep);
            c.rect(15, 21, 3, 1, hex(0xfff6e8));
            c.rect(15, 22, 3, 1, red);
        }
        3 => {
            c.rect(15, 21, 3, 1, deep);
            c.set(14, 22, deep);
            c.set(18, 22, deep);
        }
        4 => {
            c.rect(14, 21, 5, 1, hex(0xfff6e8));
            c.set(13, 20, deep);
            c.set(19, 20, deep);
            c.rect(14, 22, 5, 1, red);
        }
        _ => {
            c.rect(14, 21, 5, 1, deep);
            c.set(13, 20, shade);
        }
    }
    c
}

/// A round of light for blending. The edge is near the night water colour.
fn glow(size: i32, squash: f32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let mid = size as f32 / 2.0 - 0.5;
    for y in 0..size {
        for x in 0..size {
            let d = (x as f32 - mid).hypot((y as f32 - mid) * squash) / (mid + 0.5);
            let t = (1.0 - d) * 10.5 + (bayer(x, y) - 0.5);
            if t > 0.5 {
                c.set(x, y, hex(GLOW[(t as usize).min(10)]));
            }
        }
    }
    c
}

/// The same light with the tower left out of it.
fn ring() -> Canvas {
    let mut c = glow(32, 1.3);
    for y in 9..32i32 {
        for x in 11..21i32 {
            let lamp = y < 19 && (x - 16).abs() < 5;
            if lamp || (x - 16).abs() < 4 + (y - 19) / 6 {
                c.clear(x, y);
            }
        }
    }
    c
}

/// A strip of lamplight on moving water, four frames.
fn streak(frame: i32) -> Canvas {
    let mut c = Canvas::new(8, 16);
    for y in 0..16 {
        let wave: i32 = [0, 1, 2, 1, 0, -1, -2, -1][((y + frame * 2) % 8) as usize];
        let half = 3 - (y + frame) % 3 - y / 8;
        for x in 0..8 {
            let d = (x - 3 - wave).abs();
            if d <= half && (y + frame) % 4 != 3 {
                c.set(x, y, hex(GLOW[(9 - y / 3 - d * 2).clamp(0, 9) as usize]));
            }
        }
    }
    c
}

fn puff(frame: i32) -> Canvas {
    let mut c = Canvas::new(8, 8);
    for y in 0..8 {
        for x in 0..8 {
            let d = (x as f32 - 3.5).hypot(y as f32 - 3.5);
            let r = 1.5 + frame as f32 * 0.75;
            // Each step is wider and darker than the last.
            if d < r {
                let tone = [0xffffff, 0x8f9cc0, 0x5f74ac, 0x3c4a78][frame as usize];
                c.set(x, y, hex(tone));
            }
        }
    }
    c
}

/// Funnel smoke: round, thinning as it rises.
fn smoke(frame: i32) -> Canvas {
    let mut c = Canvas::new(16, 16);
    let r = 3.0 + frame as f32 * 1.4;
    for y in 0..16 {
        for x in 0..16 {
            let d = (x as f32 - 7.5).hypot(y as f32 - 7.5) / r;
            let thin = 1.15 - frame as f32 * 0.24 - d * d * 0.55;
            if d < 1.0 && thin > bayer(x, y) {
                let lit = (x + y) < 13 && d > 0.35;
                c.set(x, y, hex(if lit { 0x8f9cc0 } else { 0x5f74ac }));
            }
        }
    }
    c
}

fn buoy(lit: bool) -> Canvas {
    let mut c = Canvas::new(8, 16);
    c.rect(2, 9, 4, 4, hex(0xd84c50));
    c.rect(2, 11, 4, 1, hex(0xfff6e0));
    c.rect(3, 5, 2, 4, hex(0x8f9cc0));
    c.rect(3, 3, 2, 2, hex(if lit { 0x62d0a8 } else { 0x2c9a78 }));
    c.rect(1, 13, 6, 1, hex(0x5f74ac));
    c.outline(INK);
    if lit {
        c.rect(3, 2, 2, 1, hex(0xffffff));
    }
    c
}

fn dot(bright: bool) -> Canvas {
    let mut c = Canvas::new(8, 8);
    c.rect(2, 2, 4, 4, INK);
    c.rect(3, 3, 2, 2, hex(if bright { 0xffffff } else { 0xffd27a }));
    c
}

/// Driving rain: a long bright streak, leaning with the wind.
fn sheet_rain() -> Canvas {
    let mut c = Canvas::new(16, 32);
    for y in 0..30 {
        let tone = if y > 20 { 0xffffff } else { 0x8f9cc0 };
        if y % 11 != 10 {
            c.set(13 - y * 2 / 5, y, hex(tone));
        }
    }
    c
}

fn rain() -> Canvas {
    let mut c = Canvas::new(8, 16);
    for y in 0..14 {
        if y > 2 {
            c.set(6 - y / 3, y, hex(0x8f9cc0));
        }
    }
    c
}

fn gull(frame: i32) -> Canvas {
    let mut c = Canvas::new(16, 8);
    let lift = [3, 1, -2, 1][frame as usize];
    for s in [-1, 1] {
        c.line(8, 4, 8 + s * 3, 4 - lift / 2, hex(0xfff6e0));
        c.line(
            8 + s * 3,
            4 - lift / 2,
            8 + s * 6,
            4 - lift / 2 + lift.signum(),
            hex(0x8f9cc0),
        );
    }
    c.set(8, 5, hex(0xffffff));
    c
}

fn pointer() -> Canvas {
    let mut c = Canvas::new(8, 8);
    for i in 0..4 {
        c.rect(2 + i, 1 + i, 1, 7 - i * 2, hex(0xffd27a));
    }
    c
}

/// The A button, shown when the mate waits for an answer.
fn button() -> Canvas {
    let mut c = Canvas::new(16, 16);
    c.disc(8.5, 9.5, 6.0, 6.0, hex(0xd84c50));
    c.disc(8.5, 9.5, 5.0, 5.0, hex(0xfff6e0));
    c.stamp(
        7,
        6,
        &[".nn.", "n..n", "n..n", "nnnn", "n..n", "n..n", "n..n"],
        &[('n', hex(0x26335c))],
    );
    c
}

type Stroke = &'static [(i32, i32)];

/// Sign letters as strokes on a grid ten wide and sixteen high.
fn strokes(ch: char) -> (i32, &'static [Stroke]) {
    match ch {
        'N' => (9, &[&[(0, 16), (0, 0), (9, 16), (9, 0)]]),
        'I' => (0, &[&[(0, 0), (0, 16)]]),
        'G' => (
            9,
            &[&[
                (9, 3),
                (7, 0),
                (3, 0),
                (0, 4),
                (0, 12),
                (3, 16),
                (7, 16),
                (9, 13),
                (9, 8),
                (5, 8),
            ]],
        ),
        'H' => (
            8,
            &[&[(0, 0), (0, 16)], &[(8, 0), (8, 16)], &[(0, 8), (8, 8)]],
        ),
        'T' => (10, &[&[(0, 0), (10, 0)], &[(5, 0), (5, 16)]]),
        'F' => (7, &[&[(7, 0), (0, 0), (0, 16)], &[(0, 8), (6, 8)]]),
        'E' => (7, &[&[(7, 0), (0, 0), (0, 16), (7, 16)], &[(0, 8), (6, 8)]]),
        'R' => (
            8,
            &[
                &[(0, 16), (0, 0), (5, 0), (8, 2), (8, 6), (5, 8), (0, 8)],
                &[(4, 8), (8, 16)],
            ],
        ),
        'Y' => (10, &[&[(0, 0), (5, 8), (10, 0)], &[(5, 8), (5, 16)]]),
        'D' => (
            8,
            &[&[(0, 0), (0, 16), (5, 16), (8, 12), (8, 4), (5, 0), (0, 0)]],
        ),
        'S' => (
            8,
            &[&[
                (8, 2),
                (6, 0),
                (2, 0),
                (0, 2),
                (0, 6),
                (2, 8),
                (6, 8),
                (8, 10),
                (8, 14),
                (6, 16),
                (2, 16),
                (0, 14),
            ]],
        ),
        'P' => (
            8,
            &[&[(0, 16), (0, 0), (5, 0), (8, 2), (8, 6), (5, 8), (0, 8)]],
        ),
        'A' => (10, &[&[(0, 16), (5, 0), (10, 16)], &[(2, 11), (8, 11)]]),
        'C' => (
            8,
            &[&[
                (8, 3),
                (6, 0),
                (3, 0),
                (0, 4),
                (0, 12),
                (3, 16),
                (6, 16),
                (8, 13),
            ]],
        ),
        _ => (4, &[]),
    }
}

fn sign(text: &str, w: i32, h: i32, scale: f32, gap: i32, warm: bool) -> Canvas {
    let mut c = Canvas::new(w, h);
    let brush = if warm { 0..3 } else { 0..2 };
    let mut pen = 4.0;
    let top = if warm { 5.0 } else { 3.0 };
    for ch in text.chars() {
        let (adv, lines) = strokes(ch);
        for s in lines {
            for p in s.windows(2) {
                let n = 40;
                for i in 0..=n {
                    let t = i as f32 / n as f32;
                    let x = pen + (p[0].0 as f32 + (p[1].0 - p[0].0) as f32 * t) * scale;
                    let y = top + (p[0].1 as f32 + (p[1].1 - p[0].1) as f32 * t) * scale;
                    for dy in brush.clone() {
                        for dx in brush.clone() {
                            let (px, py) = (x.round() as i32 + dx, y.round() as i32 + dy);
                            let k = (py - 4) as f32 / (18.0 * scale) * 5.4
                                + (bayer(px, py) - 0.5) * 0.9;
                            let ramp: &[u32] = if warm { &LOGO[2..8] } else { &LOGO[9..12] };
                            let k = (k.max(0.0) as usize).min(ramp.len() - 1);
                            c.set(px, py, hex(ramp[k]));
                        }
                    }
                }
            }
        }
        pen += adv as f32 * scale + gap as f32;
    }
    c.outline(hex(if warm { 0x6a3440 } else { 0x26396c }));
    c.outline(hex(0x080d20));
    c
}

/// Cut a wide canvas into sprites of one size, left to right.
fn strips(c: &Canvas, w: i32, palette: &[Rgb]) -> Vec<Tile> {
    let mut out = Vec::new();
    for x0 in (0..c.w).step_by(w as usize) {
        let mut part = Canvas::new(w, c.h);
        for y in 0..c.h {
            for x in 0..w {
                if let Some(p) = c.get(x0 + x, y) {
                    part.set(x, y, p);
                }
            }
        }
        out.extend(sprite(&part, palette));
    }
    out
}

pub fn title_signs() -> (Canvas, Canvas) {
    (
        sign("NIGHT FERRY", 192, 32, 1.25, 6, true),
        sign("DISPATCH", 128, 16, 0.5, 8, false),
    )
}

pub fn pictures() -> Vec<(&'static str, u16, Vec<Canvas>)> {
    let many = |n: usize, f: &dyn Fn(usize) -> Canvas| (0..n).map(f).collect::<Vec<_>>();
    vec![
        ("ferry", 0, vec![ferry_top()]),
        ("side", 0, vec![ferry_side()]),
        ("coaster", 0, vec![coaster()]),
        ("bubble", 1, many(4, &|i| bubble(i, 0x0b1226))),
        ("urgent", 1, many(4, &|i| bubble(i, 0xd84c50))),
        ("bracket", 1, vec![bracket()]),
        ("flag", 1, vec![flag()]),
        ("star", 1, vec![star(false), star(true)]),
        ("gauge", 1, vec![gauge()]),
        ("arrow", BOARD, vec![arrow(true), arrow(false)]),
        ("puff", 1, many(4, &|i| puff(i as i32))),
        ("buoy", 1, vec![buoy(false), buoy(true)]),
        ("dot", 1, vec![dot(false), dot(true)]),
        ("slack", BOARD, vec![slack()]),
        ("tide", BOARD, vec![word("tide")]),
        ("rain", 1, vec![rain()]),
        ("sheet", 1, vec![sheet_rain()]),
        ("gull", 1, many(4, &|i| gull(i as i32))),
        ("pointer", BOARD, vec![pointer()]),
        ("button", 1, vec![button()]),
        (
            "digit",
            BOARD,
            many(11, &|i| digit(b"0123456789:"[i] as char)),
        ),
        ("until", BOARD, vec![word("to 1:00")]),
        ("holdr", BOARD, vec![word("hold R")]),
        ("plate", BOARD, vec![plate()]),
        ("tower", 0, vec![tower(true), tower(false)]),
        ("mate", 2, many(5, &mate)),
        ("face", 2, many(people::LOOKS, &people::portrait)),
        (
            "figure",
            2,
            many(people::LOOKS * people::POSES, &|i| {
                people::figure(i / people::POSES, i % people::POSES)
            }),
        ),
        ("smoke", 1, many(4, &|i| smoke(i as i32))),
        ("glow", 4, vec![glow(32, 1.3)]),
        ("ring", 4, vec![ring()]),
        ("halo", 4, vec![glow(16, 1.0)]),
        ("streak", 4, many(4, &|i| streak(i as i32))),
    ]
}

pub fn sheet() -> Sheet {
    let banks = [&BOAT, &SIGN, &MATE, &LOGO, &GLOW];
    let mut palettes = [[0; 16]; 16];
    for (p, b) in palettes.iter_mut().zip(banks) {
        *p = bank(b);
    }
    // Bank 5 is the ferry's own reflection, dimmed toward the water.
    for i in 1..16 {
        palettes[5][i] = bgr15(mix(hex(BOAT[i - 1]), hex(0x12234e), 0.55));
    }
    palettes[BOARD as usize] = bank(&SIGN);
    let mut cels: Vec<Cel> = pictures()
        .into_iter()
        .map(|(name, bank, frames)| Cel {
            name,
            bank,
            tiles: frames
                .iter()
                .flat_map(|c| sprite(c, &drawn(bank)))
                .collect(),
        })
        .collect();
    let (big, small) = title_signs();
    for (name, bank, c, w) in [
        ("title", 3, big, 64),
        ("subtitle", 3, small, 32),
        ("press", 1, press(), 32),
    ] {
        cels.push(Cel {
            name,
            bank,
            tiles: strips(&c, w, &drawn(bank)),
        });
    }
    cels.push(Cel {
        name: "flood",
        bank: 7,
        tiles: (0..6).flat_map(|i| flood(i / 2, i as i32 % 2)).collect(),
    });
    Sheet { cels, palettes }
}
