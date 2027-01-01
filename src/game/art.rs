//! Original Night Ferry art, drawn by code.
//!
//! Sea level is a palette. The harbor floor is stored once as height bands,
//! and each tide height has its own sixteen colours, so the shoreline creeps
//! without touching a tile.

use super::paint::{Canvas, Rgb, add, bayer, bgr15, hex, mix, noise, speck};
use super::rules::{AT, CHANNELS};

pub const MAP_W: i32 = 240;
pub const MAP_H: i32 = 208;

const INK: Rgb = hex(0x0b1226);
const WARM: Rgb = hex(0xffb050);

type Pts = &'static [(f32, f32)];

const WEST: Pts = &[
    (-20.0, -20.0),
    (74.0, -20.0),
    (76.0, 14.0),
    (80.0, 34.0),
    (88.0, 50.0),
    (90.0, 62.0),
    (78.0, 76.0),
    (58.0, 84.0),
    (52.0, 92.0),
    (54.0, 102.0),
    (46.0, 116.0),
    (30.0, 128.0),
    (22.0, 142.0),
    (28.0, 158.0),
    (42.0, 166.0),
    (44.0, 176.0),
    (62.0, 190.0),
    (96.0, 200.0),
    (122.0, 192.0),
    (150.0, 192.0),
    (172.0, 196.0),
    (196.0, 206.0),
    (210.0, 230.0),
    (-20.0, 230.0),
];
const NORTH: Pts = &[
    (100.0, -20.0),
    (100.0, 12.0),
    (106.0, 36.0),
    (116.0, 50.0),
    (132.0, 56.0),
    (152.0, 54.0),
    (172.0, 44.0),
    (188.0, 46.0),
    (202.0, 42.0),
    (214.0, 28.0),
    (222.0, 12.0),
    (226.0, -20.0),
];

/// Signed distance to a polygon, positive inside.
fn polygon(pts: Pts, x: f32, y: f32) -> f32 {
    let mut inside = false;
    let mut best = f32::MAX;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
            inside = !inside;
        }
        best = best.min(segment(a, b, x, y));
    }
    if inside { best } else { -best }
}

fn segment(a: (f32, f32), b: (f32, f32), x: f32, y: f32) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - a.0 - dx * t).hypot(y - a.1 - dy * t)
}

fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, x: f32, y: f32) -> f32 {
    let d = ((x - cx) / rx).hypot((y - cy) / ry);
    (1.0 - d) * rx.min(ry)
}

const ISLE: (f32, f32, f32, f32) = (149.0, 108.0, 17.0, 12.0);
const ROCK: (f32, f32, f32, f32) = (216.0, 121.0, 11.0, 8.0);

/// Signed distance to dry land.
fn land(x: f32, y: f32) -> f32 {
    let wobble = (noise(x / 9.0, y / 9.0, (0, 0), 3) - 0.5) * 7.0;
    polygon(WEST, x, y)
        .max(polygon(NORTH, x, y))
        .max(ellipse(ISLE.0, ISLE.1, ISLE.2, ISLE.3, x, y))
        .max(ellipse(ROCK.0, ROCK.1, ROCK.2, ROCK.3, x, y))
        + wobble
}

/// Height of the ground in tide units. Level zero starts at 0, level four at 256.
fn height(x: f32, y: f32) -> f32 {
    let sd = land(x, y);
    if sd > 2.0 {
        return 330.0;
    }
    let rough = (noise(x / 5.0, y / 5.0, (0, 0), 9) - 0.5) * 34.0;
    let steep = if x > 124.0 && y > 84.0 && y < 150.0 {
        30.0
    } else {
        17.0
    };
    let mut e = 215.0 + sd * steep + rough;
    // The flats between the quay and the south pool, and the marsh.
    let flats = 96.0 + ellipse(66.0, 128.0, 34.0, 26.0, x, y) * 3.0 + rough;
    if ellipse(66.0, 128.0, 34.0, 26.0, x, y) > -6.0 {
        e = e.max(flats.min(140.0));
    }
    let marsh = ellipse(62.0, 166.0, 34.0, 20.0, x, y);
    if marsh > -6.0 {
        e = e.max((128.0 + marsh * 5.0 + rough).min(190.0));
    }
    e = e.max(-40.0);
    // Dredged channels keep the water their rule promises.
    for c in &CHANNELS {
        let p = |n: u8| {
            let q = AT[n as usize];
            (f32::from(q.0), f32::from(q.1))
        };
        let d = segment(p(c.a), p(c.b), x, y);
        let floor = match c.min {
            0 => -40.0,
            1 => 52.0,
            _ => 116.0,
        };
        let cut = floor + (d - 5.0).max(0.0) * 20.0;
        if c.min > 0 && d < 5.0 {
            e = if e > floor {
                floor
            } else {
                e.max(floor - 30.0)
            };
        }
        e = e.min(cut.max(floor));
    }
    e
}

/// The deepest band is painted as if it were deeper still, so that the fairways
/// keep one colour for the ripples to match.
const DEEPEST: f32 = -170.0;
const BANDS: [f32; 12] = [
    -40.0, 15.0, 45.0, 70.0, 95.0, 120.0, 145.0, 172.0, 200.0, 232.0, 268.0, 320.0,
];

/// Harbor floor: palette indexes 4 to 15 are heights, 1 to 3 are ripples.
pub fn terrain() -> Vec<u8> {
    let mut out = Vec::new();
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            let e = height(x as f32, y as f32);
            let mut band = 0;
            for i in 0..11 {
                let t = (e - BANDS[i]) / (BANDS[i + 1] - BANDS[i]);
                if t > bayer(x, y) {
                    band = i + 1;
                }
            }
            let mut v = band as u8 + 4;
            if band == 0 {
                // Short dashes whose colours take turns.
                let len = 3 + (speck(x / 9, y, 5) * 5.0) as i32;
                let off = (speck(y, x / 9, 6) * 5.0) as i32;
                let here = speck(x / 9, y, 7) < 0.2 && y % 2 == 0;
                if here && (off..off + len).contains(&(x % 9)) {
                    v = 1 + (speck(x / 9, y, 8) * 3.0) as u8;
                }
            }
            out.push(v);
        }
    }
    out
}

const DEEP: Rgb = hex(0x0d2547);

fn floor_color(e: f32, tide: f32) -> Rgb {
    let d = tide - e;
    if d >= 0.0 {
        let shallow = hex(0x347a92);
        let middle = hex(0x1d5072);
        let water = if d < 60.0 {
            mix(shallow, middle, d / 60.0)
        } else {
            mix(middle, DEEP, (d - 60.0) / 110.0)
        };
        return mix(hex(0x6aa6b8), water, d / 11.0);
    }
    if e > 300.0 {
        return hex(0x1d3a40);
    }
    let dry = (-d / 110.0).min(1.0);
    let mud = mix(hex(0x2c3a4c), hex(0x4d5560), dry);
    let sand = mix(hex(0x46525f), hex(0x767a74), dry);
    let c = mix(mud, sand, (e - 130.0) / 80.0);
    mix(hex(0x7fb0bc), c, -d / 9.0)
}

/// Sixteen colours for each of 160 tide heights.
pub fn tide_palettes() -> Vec<[u16; 16]> {
    (0..160)
        .map(|h| {
            std::array::from_fn(|i| match i {
                0..=3 => bgr15(DEEP),
                4 => bgr15(floor_color(DEEPEST, h as f32 * 2.0)),
                _ => bgr15(floor_color(BANDS[i - 4], h as f32 * 2.0)),
            })
        })
        .collect()
}

/// Ripple colours over eight steps for indexes 1 to 3.
pub fn ripples() -> Vec<[u16; 4]> {
    let steps = [0.0, 0.25, 0.6, 1.0, 0.7, 0.35, 0.1, 0.0];
    (0..8)
        .map(|s| std::array::from_fn(|i| bgr15(mix(DEEP, hex(0x3b719a), steps[(s + i * 3) % 8]))))
        .collect()
}

struct Lamp {
    x: f32,
    y: f32,
    r: f32,
}

struct Scene {
    c: Canvas,
    lamps: Vec<Lamp>,
}

impl Scene {
    /// A house seen from the south: roof, wall, lit windows.
    fn house(&mut self, (x, y): (i32, i32), (w, d, h): (i32, i32, i32), roof: u32, seed: i32) {
        let c = &mut self.c;
        let roof = hex(roof);
        let top = y - h - d;
        for j in 0..d {
            let t = if j * 2 < d { 0.16 } else { -0.22 };
            for i in 0..w {
                let tone = if t > 0.0 {
                    mix(roof, hex(0xb8d0f0), t)
                } else {
                    mix(roof, INK, -t)
                };
                let tone = if (i + j * 3) % 4 == 0 {
                    mix(tone, INK, 0.16)
                } else {
                    tone
                };
                c.set(x + i, top + j, tone);
            }
        }
        for i in 0..w {
            c.set(x + i, top, mix(roof, hex(0xd8e8ff), 0.45));
        }
        for j in 0..h {
            for i in 0..w {
                let side = if i == 0 || i == w - 1 { 0.35 } else { 0.0 };
                let wall = mix(hex(0x4a5470), INK, side + if j == 0 { 0.4 } else { 0.0 });
                c.set(x + i, y - h + j, wall);
            }
        }
        let mut i = 2;
        while i + 2 < w {
            let lit = speck(x + i, y, seed as u32);
            let pane = if lit < 0.62 {
                mix(hex(0xffc864), hex(0xffe9b0), lit)
            } else {
                hex(0x232c48)
            };
            let rows = if h > 8 { 2 } else { 1 };
            for r in 0..rows {
                c.rect(x + i, y - h + 2 + r * 5, 2, 3, pane);
            }
            i += 4;
        }
        c.rect(x + w - 4, top - 2, 2, 4, hex(0x5a4658));
    }

    fn tree(&mut self, x: i32, y: i32, r: f32) {
        let (fx, fy) = (x as f32, y as f32);
        let c = &mut self.c;
        c.disc(fx + 1.0, fy + 1.0, r + 0.6, r * 0.8, hex(0x0f2230));
        c.disc(fx, fy - r * 0.5, r, r, hex(0x1e4a46));
        c.disc(
            fx - 0.8,
            fy - r * 0.5 - 1.0,
            r * 0.65,
            r * 0.6,
            hex(0x2f6a58),
        );
        c.disc(
            fx - 1.2,
            fy - r * 0.5 - 1.6,
            r * 0.3,
            r * 0.3,
            hex(0x55977a),
        );
    }

    /// A plank pier with posts, lit at its seaward end.
    fn pier(&mut self, x: i32, y: i32, w: i32, h: i32, lamp: (i32, i32)) {
        let c = &mut self.c;
        c.rect(x + 1, y + h, w, 2, hex(0x0a1a30));
        for j in 0..h {
            for i in 0..w {
                let along = if w > h { i } else { j };
                let across = if w > h { j } else { i };
                let edge = across == 0;
                let tone = if edge {
                    hex(0xb58d6c)
                } else if along % 4 == 3 {
                    hex(0x4b3a44)
                } else {
                    hex(0x856455)
                };
                c.set(x + i, y + j, tone);
            }
        }
        let n = if w > h { w } else { h };
        for k in (0..n).step_by(7) {
            if w > h {
                c.rect(x + k, y + h, 1, 3, hex(0x33283a));
            } else {
                c.rect(x + w, y + k, 1, 3, hex(0x33283a));
            }
        }
        self.post(lamp.0, lamp.1);
    }

    fn post(&mut self, x: i32, y: i32) {
        let c = &mut self.c;
        c.rect(x, y - 7, 1, 8, hex(0x2b3350));
        c.rect(x - 1, y - 9, 3, 3, hex(0xfff0c0));
        c.set(x, y - 10, hex(0x6a5a50));
        self.lamps.push(Lamp {
            x: x as f32,
            y: y as f32 - 2.0,
            r: 20.0,
        });
    }
}

/// Everything that stands on the harbor: ground, piers, houses, bridge, fort.
pub fn structures() -> Canvas {
    let mut s = Scene {
        c: Canvas::new(MAP_W, MAP_H),
        lamps: Vec::new(),
    };
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            let (fx, fy) = (x as f32, y as f32);
            let sd = land(fx, fy);
            if sd <= 2.0 {
                continue;
            }
            let n = noise(fx / 6.0, fy / 5.0, (0, 0), 21) * 0.7
                + noise(fx / 17.0, fy / 15.0, (0, 0), 22) * 0.5
                - 0.1;
            let tones = [0x1b353d, 0x224343, 0x2b524b, 0x37655a];
            let i = ((n * 4.0 + (bayer(x, y) - 0.5) * 0.9) as i32).clamp(0, 3);
            let mut c = hex(tones[i as usize]);
            if speck(x, y, 30) < 0.035 {
                c = hex(0x4a7d68);
            }
            if sd < 3.4 {
                // Moonlight on the shore facing up and left.
                let up = land(fx - 1.5, fy - 1.5) < sd;
                c = if up { hex(0x6d98a0) } else { hex(0x16283a) };
            }
            s.c.set(x, y, c);
        }
    }
    let paved = hex(0x3b4866);
    // Town streets and quay front.
    for (x, y, w, h) in [
        (0, 92, 52, 5),
        (40, 60, 5, 34),
        (0, 60, 44, 4),
        (18, 30, 4, 64),
        (18, 30, 60, 4),
        (112, 20, 4, 26),
        (112, 20, 60, 4),
        (168, 20, 4, 24),
        (110, 198, 70, 3),
    ] {
        for j in y..y + h {
            for i in x..x + w {
                if land(i as f32, j as f32) > 3.0 {
                    let t = if speck(i / 2, j, 40) < 0.3 { 0.25 } else { 0.0 };
                    s.c.set(i, j, mix(paved, hex(0x6f80a4), t));
                }
            }
        }
    }
    // Bridge over the river, above the infirmary reach.
    let (bx, by) = (78, 42);
    for i in 0..36 {
        let lift = (4.0 - ((i as f32 - 18.0) / 9.0).powi(2)).max(0.0) as i32;
        s.c.rect(bx + i, by - lift, 1, 2, hex(0xb9c8e0));
        s.c.rect(bx + i, by - lift + 2, 1, 4, hex(0x59698c));
        s.c.rect(bx + i, by - lift + 6, 1, 2, hex(0x26304c));
        if i % 5 == 2 {
            s.c.rect(bx + i, by - lift - 2, 1, 2, hex(0xb9c8e0));
        }
    }
    s.post(bx + 1, by - 1);
    s.post(bx + 34, by - 1);
    // Trees behind, then houses from north to south.
    for (x, y, r) in [
        (8, 12, 4.0),
        (30, 10, 4.5),
        (40, 16, 3.5),
        (54, 8, 4.0),
        (10, 52, 4.0),
        (30, 48, 3.5),
        (126, 10, 4.5),
        (140, 14, 3.6),
        (154, 9, 4.2),
        (186, 12, 4.4),
        (198, 22, 3.6),
        (206, 10, 4.0),
        (146, 34, 3.6),
        (136, 42, 4.0),
        (158, 40, 3.4),
        (8, 124, 4.2),
        (18, 134, 3.6),
        (6, 144, 4.4),
        (14, 158, 3.8),
        (8, 172, 4.2),
        (26, 178, 3.6),
        (14, 190, 4.4),
        (40, 196, 4.0),
        (70, 200, 3.4),
        (196, 34, 3.4),
    ] {
        s.tree(x, y, r);
    }
    for (x, y, w, d, h, roof) in [
        (2, 30, 14, 7, 7, 0x5b3b58),
        (24, 28, 13, 7, 7, 0x3f4f74),
        (46, 28, 12, 6, 7, 0x6b4055),
        (0, 58, 15, 7, 8, 0x3f4f74),
        (24, 57, 14, 7, 9, 0x74455a),
        (48, 56, 13, 7, 8, 0x4b5b80),
        (64, 46, 11, 6, 7, 0x5b3b58),
        (0, 88, 16, 8, 12, 0x6b4055),
        (24, 88, 14, 8, 13, 0x4b5b80),
        (47, 82, 10, 6, 8, 0x74455a),
        (2, 116, 15, 7, 8, 0x3f4f74),
        (20, 112, 15, 7, 8, 0x5b3b58),
        (118, 38, 13, 7, 7, 0x4b5b80),
        (122, 20, 14, 6, 7, 0x6b4055),
        (176, 36, 14, 7, 7, 0x74455a),
    ] {
        s.house((x, y), (w, d, h), roof, x * 3 + y);
    }
    // Clock tower at the quay.
    let c = &mut s.c;
    c.rect(40, 70, 7, 20, hex(0x6a7898));
    c.rect(40, 70, 1, 20, hex(0xb6c6e2));
    c.rect(46, 70, 1, 20, hex(0x35405e));
    for i in 0..5 {
        c.rect(
            40 + (i + 1) / 2,
            69 - i,
            7 - (i + 1) / 2 * 2,
            1,
            hex(0x7c4a62),
        );
    }
    c.disc(43.0, 75.0, 2.2, 2.2, hex(0xfff0c0));
    c.set(43, 74, INK);
    c.set(44, 75, INK);
    // Infirmary: a long white hall with a green cross.
    c.rect(54, 2, 24, 7, hex(0x5f7f8f));
    c.rect(54, 2, 24, 1, hex(0xb8d8e0));
    c.rect(54, 9, 24, 12, hex(0xa9bccf));
    c.rect(54, 20, 24, 1, hex(0x56688a));
    for i in 0..6 {
        for j in 0..2 {
            if i != 2 && i != 3 {
                c.rect(56 + i * 4, 11 + j * 5, 2, 3, hex(0xffd88a));
            }
        }
    }
    c.rect(65, 11, 2, 6, hex(0x36b08a));
    c.rect(63, 13, 6, 2, hex(0x36b08a));
    c.rect(65, 18, 2, 3, hex(0x33405f));
    // East pier sheds and crane.
    s.house((192, 46), (14, 6, 6), 0x3f6070, 9);
    let c = &mut s.c;
    c.line(180, 46, 180, 30, hex(0xc98a4a));
    c.line(181, 46, 181, 30, hex(0x8a5a3a));
    c.line(174, 33, 194, 29, hex(0xd9a05a));
    c.line(192, 30, 192, 38, hex(0x7c8aa8));
    // Fort on its island: a ring wall, two towers, a flag.
    c.disc(150.0, 108.0, 12.0, 8.0, hex(0x26304c));
    c.disc(150.0, 105.0, 12.0, 8.0, hex(0x8193b0));
    c.disc(150.0, 105.0, 10.0, 6.4, hex(0x33405f));
    c.disc(150.0, 106.0, 9.0, 5.2, hex(0x2b524b));
    for y in 106..114 {
        for x in 138..163 {
            let (dx, dy) = ((x as f32 - 150.0) / 12.0, (y as f32 - 106.0) / 8.0);
            if dx * dx + dy * dy <= 1.0 && dy > 0.55 * (1.0 - dx * dx).max(0.0).sqrt() {
                let brick = (x + y / 2 * 3) % 5 == 0;
                c.set(x, y, hex(if brick { 0x4a5a7c } else { 0x66789c }));
            }
        }
    }
    for x in [141, 157] {
        c.rect(x - 3, 96, 7, 12, hex(0x7588a8));
        c.rect(x - 3, 96, 2, 12, hex(0xa9bccf));
        c.rect(x + 3, 97, 1, 11, hex(0x3b4866));
        for i in [-3, -1, 1, 3] {
            c.set(x + i, 95, hex(0xa9bccf));
        }
        c.rect(x, 100, 1, 3, hex(0xffd88a));
    }
    c.rect(150, 90, 1, 15, hex(0xa9bccf));
    // Light rock: boulders and the tower. Its lamp is at (216, 92).
    for (x, y, r, t) in [
        (210, 124, 5.0, 0x3b4866),
        (221, 125, 6.0, 0x33405f),
        (215, 127, 5.0, 0x4a5a7c),
        (224, 119, 4.0, 0x4a5a7c),
    ] {
        c.disc(x as f32, y as f32, r, r * 0.7, hex(t));
        c.disc(
            x as f32 - 1.0,
            y as f32 - 1.6,
            r * 0.6,
            r * 0.3,
            hex(0x8193b0),
        );
    }
    for y in 96..122 {
        let half = 3.0 + (y - 96) as f32 / 12.0;
        let stripe = (y - 96) / 6 % 2 == 0;
        for x in (216.0 - half) as i32..=(216.0 + half) as i32 {
            let t = (x as f32 - 216.0) / half;
            let base = hex(if stripe { 0xd8e0ee } else { 0xa83f4c });
            c.set(x, y, mix(base, INK, (t * 0.45 + 0.2).max(0.0)));
        }
    }
    c.rect(212, 95, 9, 1, hex(0xd8e0ee));
    c.rect(213, 89, 7, 6, hex(0xffe9a8));
    c.rect(215, 89, 1, 6, hex(0x56688a));
    c.rect(218, 89, 1, 6, hex(0x56688a));
    c.rect(212, 88, 9, 1, hex(0x56688a));
    c.rect(214, 86, 5, 2, hex(0xa83f4c));
    c.set(216, 85, hex(0xd8e0ee));
    // Halt: a platform, a little station and rails.
    c.rect(96, 203, 100, 1, hex(0x8a95aa));
    c.rect(96, 206, 100, 1, hex(0x8a95aa));
    for i in 0..25 {
        c.rect(97 + i * 4, 204, 1, 4, hex(0x4b3a44));
    }
    s.house((128, 200), (16, 5, 7), 0x6b4055, 2);
    s.house((158, 201), (10, 5, 6), 0x3f4f74, 5);
    // Reeds on the marsh.
    for i in 0..120 {
        let x = 20 + (speck(i, 1, 50) * 60.0) as i32;
        let y = 140 + (speck(i, 2, 50) * 52.0) as i32;
        let (fx, fy) = (x as f32, y as f32);
        let near = CHANNELS.iter().any(|c| {
            let p = |n: u8| (f32::from(AT[n as usize].0), f32::from(AT[n as usize].1));
            segment(p(c.a), p(c.b), fx, fy) < 9.0
        });
        if (-16.0..1.0).contains(&land(fx, fy)) && !near {
            s.c.rect(x, y - 3, 1, 4, hex(0x3f7060));
            s.c.set(x + 1, y - 2, hex(0x5a8f74));
            s.c.set(x, y - 4, hex(0xb09a72));
        }
    }
    // Piers, one for each berth.
    s.pier(46, 96, 13, 4, (57, 97));
    s.pier(46, 88, 10, 4, (54, 89));
    s.pier(76, 24, 9, 4, (83, 25));
    s.pier(186, 46, 4, 8, (190, 52));
    s.pier(132, 112, 8, 4, (134, 113));
    s.pier(38, 168, 13, 3, (49, 169));
    s.pier(207, 127, 6, 3, (211, 128));
    s.pier(148, 188, 4, 10, (152, 190));
    light(&s.c, &s.lamps)
}

/// Pour warm light from the lamps over whatever they stand on.
fn light(c: &Canvas, lamps: &[Lamp]) -> Canvas {
    let mut out = c.clone();
    for y in 0..c.h {
        for x in 0..c.w {
            let Some(base) = c.get(x, y) else { continue };
            let mut l = 0.0f32;
            for p in lamps {
                let d = (x as f32 - p.x).hypot((y as f32 - p.y) * 1.5) / p.r;
                l += (1.0 - d).max(0.0).powf(1.4);
            }
            let step = ((l.min(1.0) * 5.0 + bayer(x, y) - 0.5).floor()).max(0.0) / 5.0;
            if step > 0.0 {
                let tint = add(base, WARM, step * 0.5);
                out.set(x, y, mix(base, tint, 0.9));
            }
        }
    }
    out
}

/// Draw the harbor as the cartridge would show it at a tide height.
pub fn preview_map(tide: usize) -> Canvas {
    let pal = &tide_palettes()[tide];
    let sea = terrain();
    let mut out = Canvas::new(MAP_W, MAP_H);
    for (i, v) in sea.iter().enumerate() {
        let p = if *v < 4 {
            ripples()[2][*v as usize]
        } else {
            pal[*v as usize]
        };
        let five = |s: u16| ((p >> s & 31) * 255 / 31) as u8;
        out.set(
            i as i32 % MAP_W,
            i as i32 / MAP_W,
            [five(0), five(5), five(10)],
        );
    }
    let top = structures();
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            if let Some(c) = top.get(x, y) {
                out.set(x, y, c);
            }
        }
    }
    out
}
