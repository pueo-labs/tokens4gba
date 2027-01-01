//! A small pixel painter and the tile packer behind all Night Ferry art.

pub type Rgb = [u8; 3];

/// Read a colour written as 0xRRGGBB.
pub const fn hex(v: u32) -> Rgb {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

/// Pack a colour into the console's 15-bit format.
pub fn bgr15(c: Rgb) -> u16 {
    let five = |v: u8| ((u16::from(v) * 31 + 127) / 255).min(31);
    five(c[0]) | five(c[1]) << 5 | five(c[2]) << 10
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t) as u8)
}

/// Add light to a colour.
pub fn add(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|i| (f32::from(a[i]) + f32::from(b[i]) * t).clamp(0.0, 255.0) as u8)
}

/// Ordered dither threshold in 0..1 for a pixel.
pub fn bayer(x: i32, y: i32) -> f32 {
    const M: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    (f32::from(M[((y & 3) * 4 + (x & 3)) as usize]) + 0.5) / 16.0
}

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ seed.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

/// One random value for a lattice point, in 0..1.
pub fn speck(x: i32, y: i32, seed: u32) -> f32 {
    hash(x, y, seed)
}

/// Smooth value noise in 0..1. `wrap` is the lattice period, or 0 for none.
pub fn noise(x: f32, y: f32, wrap: (i32, i32), seed: u32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let at = |dx: i32, dy: i32| {
        let (mut ix, mut iy) = (x0 as i32 + dx, y0 as i32 + dy);
        if wrap.0 > 0 {
            ix = ix.rem_euclid(wrap.0);
        }
        if wrap.1 > 0 {
            iy = iy.rem_euclid(wrap.1);
        }
        hash(ix, iy, seed)
    };
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * sx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * sx;
    top + (bottom - top) * sy
}

/// A true-colour canvas with transparency.
#[derive(Clone)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Option<Rgb>>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            px: vec![None; (w * h) as usize],
        }
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Rgb> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        self.px[(y * self.w + x) as usize]
    }

    pub fn set(&mut self, x: i32, y: i32, c: Rgb) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = Some(c);
        }
    }

    pub fn clear(&mut self, x: i32, y: i32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            self.px[(y * self.w + x) as usize] = None;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb) {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i, j, c);
            }
        }
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: Rgb) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            let x = x0 as f32 + (x1 - x0) as f32 * i as f32 / n as f32;
            let y = y0 as f32 + (y1 - y0) as f32 * i as f32 / n as f32;
            self.set(x.round() as i32, y.round() as i32, c);
        }
    }

    pub fn disc(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: Rgb) {
        for y in (cy - ry) as i32 - 1..=(cy + ry) as i32 + 1 {
            for x in (cx - rx) as i32 - 1..=(cx + rx) as i32 + 1 {
                let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, c);
                }
            }
        }
    }

    /// Draw rows of letters through a small palette. A space or dot is clear.
    pub fn stamp(&mut self, x: i32, y: i32, rows: &[&str], key: &[(char, Rgb)]) {
        for (j, row) in rows.iter().enumerate() {
            for (i, ch) in row.chars().enumerate() {
                if let Some((_, c)) = key.iter().find(|(k, _)| *k == ch) {
                    self.set(x + i as i32, y + j as i32, *c);
                }
            }
        }
    }

    /// Trace a dark outline around every painted shape.
    pub fn outline(&mut self, c: Rgb) {
        let before = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| before.get(x + dx, y + dy).is_some());
                if before.get(x, y).is_none() && near {
                    self.set(x, y, c);
                }
            }
        }
    }
}

pub type Tile = [u8; 64];

/// Pack one 8 by 8 tile at four bits a pixel.
pub fn tile_bytes(t: &Tile) -> [u8; 32] {
    std::array::from_fn(|i| t[i * 2] | t[i * 2 + 1] << 4)
}

/// A tile layer ready for video memory.
pub struct Layer {
    /// Map entries in row order, `cols` wide.
    pub map: Vec<u16>,
    pub cols: usize,
    pub tiles: Vec<Tile>,
    pub palettes: Vec<[u16; 16]>,
}

fn distance(a: Rgb, b: Rgb) -> i32 {
    let d = |i: usize| i32::from(a[i]) - i32::from(b[i]);
    3 * d(0) * d(0) + 5 * d(1) * d(1) + 2 * d(2) * d(2)
}

fn nearest(p: &[Rgb], c: Rgb) -> (usize, i32) {
    p.iter()
        .enumerate()
        .map(|(i, q)| (i, distance(*q, c)))
        .min_by_key(|v| v.1)
        .unwrap_or((0, 0))
}

/// Choose up to 15 colours for a weighted set of pixels.
fn choose(colors: &std::collections::BTreeMap<Rgb, u32>) -> Vec<Rgb> {
    if colors.len() <= 15 {
        return colors.keys().copied().collect();
    }
    // Farthest-point start, then a few rounds of averaging.
    let mut picked: Vec<Rgb> = colors
        .iter()
        .max_by_key(|(_, n)| **n)
        .map(|(c, _)| vec![*c])
        .unwrap_or_default();
    while picked.len() < 15 {
        let far = colors
            .iter()
            .max_by_key(|(c, n)| i64::from(nearest(&picked, **c).1) * i64::from(n.ilog2() + 1))
            .map(|(c, _)| *c);
        picked.extend(far);
    }
    for _ in 0..8 {
        let mut sums = vec![[0u64; 4]; picked.len()];
        for (c, n) in colors {
            let s = &mut sums[nearest(&picked, *c).0];
            for i in 0..3 {
                s[i] += u64::from(c[i]) * u64::from(*n);
            }
            s[3] += u64::from(*n);
        }
        for (p, s) in picked.iter_mut().zip(&sums) {
            if s[3] > 0 {
                *p = std::array::from_fn(|i| (s[i] / s[3]) as u8);
            }
        }
    }
    picked
}

fn find_tile(tiles: &mut Vec<Tile>, t: Tile) -> u16 {
    let flip = |t: &Tile, h: bool, v: bool| -> Tile {
        std::array::from_fn(|i| {
            let (x, y) = (i % 8, i / 8);
            t[if v { 7 - y } else { y } * 8 + if h { 7 - x } else { x }]
        })
    };
    for (bits, h, v) in [
        (0, false, false),
        (0x400, true, false),
        (0x800, false, true),
        (0xc00, true, true),
    ] {
        let f = flip(&t, h, v);
        if let Some(i) = tiles.iter().position(|o| *o == f) {
            return i as u16 | bits;
        }
    }
    tiles.push(t);
    tiles.len() as u16 - 1
}

/// Turn a canvas into tiles using at most `limit` palettes, numbered from
/// `first`. Tile 0 is always empty.
pub fn pack(canvas: &Canvas, limit: usize, first: u16) -> Layer {
    let (cols, rows) = ((canvas.w / 8) as usize, (canvas.h / 8) as usize);
    let cells: Vec<Vec<Option<Rgb>>> = (0..cols * rows)
        .map(|i| {
            let (tx, ty) = ((i % cols) as i32 * 8, (i / cols) as i32 * 8);
            (0..64)
                .map(|p| canvas.get(tx + p % 8, ty + p / 8))
                .collect()
        })
        .collect();
    let used: Vec<usize> = (0..cells.len())
        .filter(|i| cells[*i].iter().any(Option::is_some))
        .collect();
    // Start each palette from an evenly spaced tile in brightness order.
    let mean = |i: usize| -> i64 {
        let c: Vec<Rgb> = cells[i].iter().flatten().copied().collect();
        let warm: i64 = c
            .iter()
            .map(|c| i64::from(c[0]) * 2 + i64::from(c[1]) - i64::from(c[2]) * 2)
            .sum();
        warm / c.len() as i64
    };
    let mut order = used.clone();
    order.sort_by_key(|i| (mean(*i), *i));
    let mut of = vec![0usize; cells.len()];
    for (n, i) in order.iter().enumerate() {
        of[*i] = n * limit / order.len().max(1);
    }
    let mut palettes: Vec<Vec<Rgb>> = vec![Vec::new(); limit];
    for _ in 0..14 {
        for (p, palette) in palettes.iter_mut().enumerate() {
            let mut colors = std::collections::BTreeMap::new();
            for i in used.iter().filter(|i| of[**i] == p) {
                for c in cells[*i].iter().flatten() {
                    *colors.entry(*c).or_insert(0u32) += 1;
                }
            }
            if !colors.is_empty() {
                *palette = choose(&colors);
            }
        }
        for i in &used {
            of[*i] = (0..limit)
                .filter(|p| !palettes[*p].is_empty())
                .min_by_key(|p| -> i64 {
                    cells[*i]
                        .iter()
                        .flatten()
                        .map(|c| i64::from(nearest(&palettes[*p], *c).1))
                        .sum()
                })
                .unwrap_or(0);
        }
    }
    let mut tiles = vec![[0u8; 64]];
    let map = cells
        .iter()
        .enumerate()
        .map(|(i, cell)| {
            if cell.iter().all(Option::is_none) {
                return 0;
            }
            let t: Tile = std::array::from_fn(|p| {
                cell[p].map_or(0, |c| nearest(&palettes[of[i]], c).0 as u8 + 1)
            });
            find_tile(&mut tiles, t) | (of[i] as u16 + first) << 12
        })
        .collect();
    let palettes = palettes
        .iter()
        .map(|p| {
            std::array::from_fn(|i| {
                if i == 0 {
                    0
                } else {
                    p.get(i - 1).map_or(0, |c| bgr15(*c))
                }
            })
        })
        .collect();
    Layer {
        map,
        cols,
        tiles,
        palettes,
    }
}

/// Pack an image that already holds palette indexes.
pub fn pack_indexed(px: &[u8], w: usize, bank: u16, reserve_empty: bool) -> Layer {
    let (cols, rows) = (w / 8, px.len() / w / 8);
    let mut tiles = if reserve_empty {
        vec![[0u8; 64]]
    } else {
        Vec::new()
    };
    let map = (0..cols * rows)
        .map(|i| {
            let (tx, ty) = (i % cols * 8, i / cols * 8);
            let t: Tile = std::array::from_fn(|p| px[(ty + p / 8) * w + tx + p % 8]);
            find_tile(&mut tiles, t) | bank << 12
        })
        .collect();
    Layer {
        map,
        cols,
        tiles,
        palettes: Vec::new(),
    }
}

/// Cut a canvas into sprite tiles in one-dimensional order against a palette.
pub fn sprite(canvas: &Canvas, palette: &[Rgb]) -> Vec<Tile> {
    let mut out = Vec::new();
    for ty in 0..canvas.h / 8 {
        for tx in 0..canvas.w / 8 {
            out.push(std::array::from_fn(|p| {
                let p = p as i32;
                canvas
                    .get(tx * 8 + p % 8, ty * 8 + p / 8)
                    .map_or(0, |c| nearest(palette, c).0 as u8 + 1)
            }));
        }
    }
    out
}

/// Write a canvas as a PPM picture over black, for looking at on the host.
pub fn ppm(c: &Canvas) -> Vec<u8> {
    let mut out = format!("P6\n{} {}\n255\n", c.w, c.h).into_bytes();
    for p in &c.px {
        out.extend(p.unwrap_or([0, 0, 0]));
    }
    out
}
