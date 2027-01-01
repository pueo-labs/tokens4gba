//! The harbor seen from the water: sky, moon, town and lighthouse. Also fog.

use super::paint::{Canvas, Rgb, bayer, bgr15, hex, mix, noise, speck};

pub const HORIZON: i32 = 84;
pub const LAMP_X: i32 = 204;
pub const LAMP_Y: i32 = 30;

/// Stars, moon and far hills, or a lid of cloud over the hills.
pub fn far(overcast: bool) -> Canvas {
    let mut c = Canvas::new(256, 88);
    if overcast {
        clouds(&mut c);
    } else {
        heavens(&mut c);
    }
    hills(&mut c);
    c
}

fn clouds(c: &mut Canvas) {
    for y in 0..74 {
        for x in 0..256 {
            let (fx, fy) = (x as f32, y as f32);
            let n = noise(fx / 32.0, fy / 9.0, (8, 0), 76) * 0.6
                + noise(fx / 16.0, fy / 5.0, (16, 0), 77) * 0.3
                + noise(fx / 8.0, fy / 3.0, (32, 0), 78) * 0.1;
            // Heavier toward the top, and torn into rags lower down.
            let t = n * 1.5 - fy / 74.0 * 0.62 + (bayer(x, y) - 0.5) * 0.09;
            let tone = match t {
                v if v > 0.62 => 0x1a2444,
                v if v > 0.5 => 0x243154,
                v if v > 0.4 => 0x314066,
                v if v > 0.34 => 0x435379,
                _ => continue,
            };
            c.set(x, y, hex(tone));
        }
    }
}

fn heavens(c: &mut Canvas) {
    for y in 0..70 {
        for x in 0..256 {
            let s = speck(x, y, 70);
            let deep = 1.0 - y as f32 / 78.0;
            if s < 0.011 * deep {
                let tone = [0xe8f0ff, 0x93a8d8, 0x93a8d8, 0x5f74ac][(s * 90000.0) as usize % 4];
                c.set(x, y, hex(tone));
            }
        }
    }
    let (mx, my) = (174.0, 54.0);
    for y in 36..72 {
        for x in 158..190 {
            let d = (x as f32 - mx).hypot(y as f32 - my);
            if d <= 11.5 {
                let crater = noise(x as f32 / 4.0, y as f32 / 4.0, (0, 0), 71);
                let edge = ((x as f32 - mx) + (y as f32 - my)) / 26.0;
                let t = crater * 0.55 + edge * 0.5 + (bayer(x, y) - 0.5) * 0.16;
                let tones = [0xfffbe8, 0xf2ead0, 0xd9d2c4, 0xb4b4b8];
                c.set(x, y, hex(tones[((t * 4.0) as i32).clamp(0, 3) as usize]));
            }
        }
    }
    // Thin cloud across the sky.
    for y in 18..60 {
        for x in 0..256 {
            let n = noise(x as f32 / 32.0, y as f32 / 3.5, (8, 0), 74) * 0.7
                + noise(x as f32 / 16.0, y as f32 / 2.0, (16, 0), 75) * 0.3;
            if n > 0.64 + bayer(x, y) * 0.2 {
                let near = 1.0 - ((x as f32 - mx).hypot(y as f32 - my) / 70.0).min(1.0);
                let tones = [0x2b3f70, 0x42598e, 0x7488b4];
                c.set(x, y, hex(tones[(near * 2.9) as usize]));
            }
        }
    }
}

fn hills(c: &mut Canvas) {
    for x in 0..256 {
        let ridge = |k: f32, seed: u32, wrap: i32| noise(x as f32 / k, 0.5, (wrap, 0), seed);
        let a = 72.0 - ridge(32.0, 72, 8) * 16.0 - ridge(8.0, 73, 32) * 4.0;
        for y in a as i32..88 {
            let t = (y as f32 - a) / 14.0 + (bayer(x, y) - 0.5) * 0.4;
            let tone = if t < 0.1 {
                0x35508a
            } else if t < 0.6 {
                0x26396c
            } else {
                0x1d2d5a
            };
            c.set(x, y, hex(tone));
        }
    }
}

/// A window pane: where it is and how it looks when somebody is home.
pub struct Pane(pub i32, pub i32, pub Rgb);

fn building(c: &mut Canvas, at: [i32; 4], seed: u32) -> Vec<Pane> {
    let [x, w, h, roof] = at;
    let mut panes = Vec::new();
    let base = HORIZON + 4;
    let top = HORIZON - h;
    let wall = [0x141d3c, 0x1a2547, 0x111935][seed as usize % 3];
    for y in top..base {
        for i in 0..w {
            let edge = if i == 0 { hex(0x47598c) } else { hex(wall) };
            c.set(x + i, y, edge);
        }
    }
    for i in 0..w {
        let rise = match roof {
            0 => 0,
            1 => (i.min(w - 1 - i)).min(7),
            _ => i.min(6),
        };
        for y in top - rise..top {
            c.set(x + i, y, hex(0x1e2646));
        }
        let lit = if roof == 1 && i * 2 > w {
            0x2d3a66
        } else {
            0x586ca2
        };
        c.set(x + i, top - rise, hex(lit));
    }
    for (row, y) in (top + 4..HORIZON - 4).step_by(5).enumerate() {
        for (col, i) in (2..w - 2).step_by(4).enumerate() {
            let s = speck(col as i32, row as i32, seed + 80);
            let tone = [0xffd27a, 0xffe9b8, 0xffc060][(s * 9.0) as usize % 3];
            panes.push(Pane(x + i, y, hex(tone)));
            c.rect(x + i, y, 2, 3, hex(0x0c1228));
        }
    }
    panes
}

/// Town roofs, quay lamps and the lighthouse, with every window dark. Also the
/// panes that can be seen, in the order they light up.
pub fn near() -> (Canvas, Vec<Pane>) {
    let mut c = Canvas::new(256, 88);
    let mut panes = Vec::new();
    let town: [(i32, i32, i32, i32); 15] = [
        (-4, 20, 24, 1),
        (14, 15, 34, 0),
        (29, 17, 21, 1),
        (45, 13, 30, 2),
        (58, 21, 19, 1),
        (78, 14, 26, 0),
        (91, 18, 17, 1),
        (108, 13, 23, 2),
        (120, 16, 15, 1),
        (135, 13, 18, 1),
        (147, 11, 11, 0),
        (230, 14, 12, 1),
        (243, 17, 17, 1),
        (158, 10, 7, 1),
        (20, 9, 18, 0),
    ];
    for (i, (x, w, h, roof)) in town.iter().enumerate() {
        panes.extend(building(&mut c, [*x, *w, *h, *roof], i as u32));
    }
    // Clock tower.
    const T: i32 = 5;
    c.rect(T, 34, 11, 50, hex(0x1a2547));
    c.rect(T, 34, 1, 50, hex(0x586ca2));
    for i in 0..14 {
        let inset = i * 6 / 14;
        c.rect(T + inset, 33 - i, 11 - inset * 2, 1, hex(0x26335c));
        c.set(T + inset, 33 - i, hex(0x6f84b8));
    }
    c.disc(T as f32 + 5.5, 42.0, 3.6, 3.6, hex(0xffe9b8));
    c.line(T + 5, 42, T + 5, 40, hex(0x141d3c));
    c.line(T + 5, 42, T + 7, 43, hex(0x141d3c));
    for y in [54, 62, 70] {
        c.rect(T + 4, y, 3, 4, hex(0xffb454));
    }
    // A crane on the working quay.
    c.rect(139, 44, 2, 40, hex(0x26335c));
    c.line(128, 50, 162, 42, hex(0x586ca2));
    c.line(139, 42, 128, 50, hex(0x26335c));
    c.line(158, 43, 158, 58, hex(0x26335c));
    c.set(140, 42, hex(0xff7058));
    // Quay wall with lamps on the waterline.
    for x in 0..176 {
        c.rect(x, 81, 1, 7, hex(0x0c1228));
        if x % 2 == 0 {
            c.set(x, 81, hex(0x35508a));
        }
    }
    for x in (8..172).step_by(18) {
        c.rect(x, 74, 1, 8, hex(0x35426e));
        c.rect(x - 1, 72, 3, 3, hex(0xfff3c8));
        for (dx, dy) in [(-2, 73), (2, 73), (0, 71), (0, 75)] {
            c.set(x + dx, dy, hex(0xffb454));
        }
    }
    // Lighthouse on its rock.
    for x in 184..228 {
        let h = 7.0 * (1.0 - ((x as f32 - 205.0) / 22.0).powi(2)).max(0.0).sqrt()
            + speck(x / 3, 0, 90) * 2.6;
        for y in HORIZON - h as i32..88 {
            let t = speck(x / 2, y / 2, 91);
            c.set(x, y, hex(if t < 0.3 { 0x26335c } else { 0x141d3c }));
        }
        c.set(x, HORIZON - h as i32, hex(0x586ca2));
    }
    for y in LAMP_Y + 5..80 {
        let half = 4.0 + (y - LAMP_Y) as f32 / 17.0;
        for x in (LAMP_X as f32 - half) as i32..=(LAMP_X as f32 + half) as i32 {
            let t = (x - LAMP_X) as f32 / half;
            let stripe = (y - LAMP_Y - 5) / 11 % 2 == 1;
            let tones: [u32; 4] = if stripe {
                [0xc8566a, 0xa03c56, 0x742c48, 0x4a2040]
            } else {
                [0xe8eefc, 0xb4c2e0, 0x7f90bc, 0x4a5c90]
            };
            let i = ((t + 1.0) * 2.0 + (bayer(x, y) - 0.5) * 0.7).clamp(0.0, 3.0);
            c.set(x, y, hex(tones[i as usize]));
        }
    }
    for y in [47, 62] {
        c.rect(LAMP_X - 1, y, 2, 4, hex(0xffd27a));
    }
    c.rect(LAMP_X - 7, LAMP_Y + 4, 15, 1, hex(0xe8eefc));
    c.rect(LAMP_X - 6, LAMP_Y + 5, 13, 1, hex(0x26335c));
    c.rect(LAMP_X - 4, LAMP_Y - 4, 9, 8, hex(0xfff3c8));
    for x in [-4, 0, 4] {
        c.rect(LAMP_X + x, LAMP_Y - 4, 1, 8, hex(0x35426e));
    }
    for i in 0..5 {
        c.rect(LAMP_X - 5 + i, LAMP_Y - 5 - i, 11 - i * 2, 1, hex(0xa03c56));
    }
    c.rect(LAMP_X, LAMP_Y - 13, 1, 4, hex(0xb4c2e0));
    // A house or a lamp in front hides what is behind it.
    panes.retain(|p| {
        let shown = (0..6).filter(|i| c.get(p.0 + i % 2, p.1 + i / 2) == Some(hex(0x0c1228)));
        (0..239).contains(&p.0) && p.1 < 76 && shown.count() == 6
    });
    panes.sort_by_key(|p| (speck(p.0, p.1, 93) * 1e6) as u32);
    (c, panes)
}

/// The lamp room with nobody to light it.
pub fn dark_lamp(c: &mut Canvas) {
    for y in LAMP_Y - 4..LAMP_Y + 4 {
        for x in LAMP_X - 4..=LAMP_X + 4 {
            if c.get(x, y) == Some(hex(0xfff3c8)) {
                c.set(x, y, hex(0x141d3c));
            }
        }
    }
}

/// Fog over the town, or a wet night: what the air does to the colors.
pub fn air(c: Rgb, weather: usize, far: bool) -> Rgb {
    match (weather, far) {
        (1, true) => mix(c, hex(0x5a6a90), 0.78),
        (1, false) => mix(c, hex(0x5a6a90), 0.42),
        (2, false) => mix(c, hex(0x1a2444), 0.22),
        _ => c,
    }
}

/// Sky and sea colour for each of 160 lines. `hour` 0 is a clear night, 1 is
/// fog, 2 is rain and 3 is dawn.
pub fn sky(hour: usize) -> Vec<u16> {
    let (sky, sea): ([u32; 4], [u32; 2]) = match hour {
        0 => (
            [0x070b24, 0x101b48, 0x1e3470, 0x3a5a98],
            [0x1b3264, 0x070d26],
        ),
        1 => (
            [0x1a2444, 0x35446c, 0x566790, 0x7486a8],
            [0x40527c, 0x141c38],
        ),
        2 => (
            [0x0c1228, 0x18223f, 0x283556, 0x3c4c70],
            [0x1c2a4c, 0x070c1e],
        ),
        _ => (
            [0x2a3a78, 0x7a5f98, 0xe08a80, 0xffd08c],
            [0xb87a80, 0x2a3568],
        ),
    };
    (0..160)
        .map(|y| {
            let c: Rgb = if y < HORIZON {
                let t = y as f32 / HORIZON as f32 * 2.999;
                mix(hex(sky[t as usize]), hex(sky[t as usize + 1]), t.fract())
            } else {
                let t = (y - HORIZON) as f32 / (160 - HORIZON) as f32;
                mix(hex(sea[0]), hex(sea[1]), t)
            };
            bgr15(c)
        })
        .collect()
}

/// Water laid over the reflection: thin bright crests on a dark tint.
pub fn water() -> Vec<u8> {
    let mut out = Vec::new();
    for y in 0..64 {
        for x in 0..128 {
            let n = noise(x as f32 / 16.0, y as f32 / 1.6, (8, 40), 95);
            let m = noise(x as f32 / 8.0, y as f32 / 1.0, (16, 64), 96);
            out.push(match (n * 0.65 + m * 0.35) * 10.0 {
                v if v > 7.1 => 4,
                v if v > 6.2 => 3,
                v if v > 4.4 => 2,
                _ => 1,
            });
        }
    }
    out
}

pub const WATER: [u32; 4] = [0x0a1638, 0x12234e, 0x2c4a86, 0x7d9cd0];

pub const FOG_W: usize = 512;
pub const FOG_H: usize = 128;

/// Where the bank begins. There is a full screen of clear air before it, so that
/// a bank just off the map does not show its far side.
const FOG_EDGE: f32 = 276.0;

/// A fog bank. The left side thins out to nothing, the right side is solid.
pub fn fog() -> Vec<u8> {
    let mut out = Vec::new();
    for y in 0..FOG_H as i32 {
        for x in 0..FOG_W as i32 {
            let (fx, fy) = (x as f32, y as f32);
            let n = noise(fx / 32.0, fy / 16.0, (4, 8), 100) * 0.55
                + noise(fx / 16.0, fy / 8.0, (8, 16), 101) * 0.3
                + noise(fx / 8.0, fy / 4.0, (16, 32), 102) * 0.15;
            let d = bayer(x, y) - 0.5;
            if x < 360 {
                let t = (fx - FOG_EDGE) / 52.0 + (n - 0.5) * 1.3;
                if t < 0.25 + (d + 0.5) * 0.55 {
                    out.push(0);
                    continue;
                }
            }
            out.push((1.0 + n * 13.5 + d * 1.6).clamp(1.0, 15.0) as u8);
        }
    }
    out
}
