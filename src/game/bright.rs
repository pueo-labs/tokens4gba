//! The second set of colors, for a screen with no light behind it.
//!
//! Only palettes change. The sea gets its own colors, because its depths have
//! to stay apart, and everything else is lifted by a curve.

use super::paint::{Rgb, bgr15, hex, mix};

/// Lift one color: each five-bit channel `v` becomes `lo + (31 - lo) * (v / 31) ^ p`.
pub fn lift(c: u16, p: f32, lo: f32) -> u16 {
    let up = |s: u16| {
        let v = f32::from(c >> s & 31) / 31.0;
        (lo + (31.0 - lo) * v.powf(p)).round() as u16
    };
    up(0) | up(5) << 5 | up(10) << 10
}

/// A list of colors followed by the same list for the bright screen.
pub fn both(colors: impl IntoIterator<Item = u16>, p: f32, lo: f32) -> Vec<u16> {
    let mut out: Vec<u16> = colors.into_iter().collect();
    out.extend(out.clone().into_iter().map(|c| lift(c, p, lo)));
    out
}

/// Land and houses. Walls are blue-gray at night, which is too near the lifted
/// sea, so gray tones lean to cream.
pub fn land(c: u16) -> u16 {
    let c = lift(c, 0.5, 2.0);
    let v = [c & 31, c >> 5 & 31, c >> 10 & 31];
    let (low, high) = (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]));
    if v[2] < v[0] || v[2] < v[1] || high - low > 9 || high < 15 {
        return c;
    }
    let cream = [31u16, 29, 23];
    let m = |i: usize| (v[i] * 5 + cream[i] * 3 + 4) / 8;
    m(0) | m(1) << 5 | m(2) << 10
}

/// Colors of the sea floor by depth, for one screen.
pub struct Sea {
    pub deep: Rgb,
    pub middle: Rgb,
    pub shallow: Rgb,
    /// The thin line of wet light on each side of the shore.
    pub edge: [Rgb; 2],
    pub mud: [Rgb; 2],
    pub sand: [Rgb; 2],
    pub land: Rgb,
    pub crest: Rgb,
}

pub const NIGHT: Sea = Sea {
    deep: hex(0x0d2547),
    middle: hex(0x1d5072),
    shallow: hex(0x347a92),
    edge: [hex(0x6aa6b8), hex(0x7fb0bc)],
    mud: [hex(0x2c3a4c), hex(0x4d5560)],
    sand: [hex(0x46525f), hex(0x767a74)],
    land: hex(0x1d3a40),
    crest: hex(0x3b719a),
};

pub const BRIGHT: Sea = Sea {
    deep: hex(0x2f5590),
    middle: hex(0x4a8cb4),
    shallow: hex(0x74c4d2),
    edge: [hex(0xd0f0f0), hex(0xd0f0f0)],
    mud: [hex(0x8a7c78), hex(0xb09c84)],
    sand: [hex(0xb8a888), hex(0xe8d8a8)],
    land: hex(0x5c9a60),
    crest: hex(0x7cb4dc),
};

/// Sixteen even steps, from the thin edge of a bank to its heart.
pub fn fog(ends: [u32; 2]) -> [u16; 16] {
    std::array::from_fn(|i| bgr15(mix(hex(ends[0]), hex(ends[1]), i as f32 / 15.0)))
}

pub const FOG: [[u32; 2]; 2] = [[0x2c3a5c, 0xb4c2dc], [0x8494b4, 0xf0f4fc]];
