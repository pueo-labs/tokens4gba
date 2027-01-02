//! Pack the content, assemble the program, and write a cartridge image.

use super::bright::{self, both};
use super::paint::{
    Canvas, Layer, Rgb, Tile, bayer, bgr15, hex, mix, pack, pack_indexed, ppm, tile_bytes,
};
use super::rules::{AT, CHANNELS, LAMP, NO_FOG, NODES, Night, RAIN, SERVES};
use super::text::{Book, LINES, PLACES};
use super::{art, echo, font, layout, music, nights, says, scene, sprites};
use crate::rom;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const DIR: &str = "target/game";
pub const IMAGE: &str = "target/nightferry.gba";

/// Collects labelled data for the assembler.
#[derive(Default)]
struct Pack {
    data: String,
    defs: String,
    files: Vec<(String, Vec<u8>)>,
    near: Vec<[u16; 16]>,
}

impl Pack {
    fn blob(&mut self, name: &str, bytes: Vec<u8>) {
        let _ = writeln!(
            self.data,
            ".balign 4\n.global d_{name}\nd_{name}: .incbin \"{name}.bin\""
        );
        self.files.push((name.into(), bytes));
    }

    fn halves(&mut self, name: &str, v: impl IntoIterator<Item = u16>) {
        self.blob(name, v.into_iter().flat_map(u16::to_le_bytes).collect());
    }

    fn words(&mut self, name: &str, v: impl IntoIterator<Item = u32>) {
        self.blob(name, v.into_iter().flat_map(u32::to_le_bytes).collect());
    }

    fn tiles(&mut self, name: &str, tiles: &[Tile]) {
        self.blob(name, tiles.iter().flat_map(tile_bytes).collect());
        self.def(&format!("N_{name}"), tiles.len() as u32 * 32);
    }

    fn def(&mut self, name: &str, value: u32) {
        let _ = writeln!(self.defs, ".equ {name}, {value}");
    }
}

/// Place a layer's map in a 32 by 32 screen, moving its tile numbers.
fn screen(l: &Layer, rows: usize, base: u16, fill: u16) -> Vec<u16> {
    let mut out = vec![fill; 1024];
    for y in 0..rows {
        for x in 0..l.cols.min(32) {
            out[y * 32 + x] = l.map[y * l.cols + x] + base;
        }
    }
    out
}

fn panel(face: bool) -> Vec<Tile> {
    let mut px = vec![1u8; 240 * 40];
    for y in 0..40i32 {
        for x in 0..240i32 {
            let (ex, ey) = (x.min(239 - x), y.min(39 - y));
            let v = &mut px[(y * 240 + x) as usize];
            if ex + ey < 2 {
                *v = 0;
            } else if ex == 0 || ey == 0 || ex + ey == 2 {
                *v = 2;
            } else if ex == 1 || ey == 1 {
                *v = 3;
            }
            if face && (4..40).contains(&x) && (2..38).contains(&y) {
                let rim = x == 4 || x == 39 || y == 2 || y == 37;
                *v = if rim { 2 } else { 3 };
            }
        }
    }
    let cell = |i: usize| -> Tile {
        let (tx, ty) = (i % 30 * 8, i / 30 * 8);
        std::array::from_fn(|p| px[(ty + p / 8) * 240 + tx + p % 8])
    };
    (0..150).map(cell).collect()
}

const PANEL: [[u32; 6]; 2] = [
    [0x0c1636, 0x5f74ac, 0x1b2a58, 0xf6eedc, 0xffc860, 0x8f9cc0],
    // Paper and ink, for a screen that has no light of its own.
    [0xeef2f4, 0x5470ac, 0xb4c8e4, 0x101c48, 0xa83000, 0x4c5c88],
];

fn rgb(c: u16) -> Rgb {
    let up = |s: u16| ((c >> s & 31) * 255 / 31) as u8;
    [up(0), up(5), up(10)]
}

/// The town, and lists of small changes to its tiles: one for each window that
/// can light up, and a last one that puts the lighthouse lamp out.
fn add_town(p: &mut Pack, base: usize) -> Vec<Tile> {
    let (dark, panes) = scene::near();
    let mut lit = dark.clone();
    let mut sets: Vec<Vec<(i32, i32, Rgb)>> = Vec::new();
    for q in &panes {
        let spots: Vec<_> = (0..6).map(|i| (q.0 + i % 2, q.1 + i / 2, q.2)).collect();
        for (x, y, c) in &spots {
            lit.set(*x, *y, *c);
        }
        sets.push(spots);
    }
    let mut out = dark.clone();
    scene::dark_lamp(&mut out);
    let mut spots = Vec::new();
    for y in 0..dark.h {
        for x in 0..dark.w {
            if out.get(x, y) != dark.get(x, y) {
                spots.push((x, y, out.get(x, y).expect("a dark pane")));
            }
        }
    }
    sets.push(spots);
    // Palettes are chosen with every window lit, so that all tones are there.
    let mut layer = pack(&lit, 5, 4);
    let near = |bank: usize, c: Rgb| -> u8 {
        let d = |q: u16| -> i32 {
            let q = rgb(q);
            (0..3)
                .map(|i| (i32::from(q[i]) - i32::from(c[i])).pow(2) * [3, 5, 2][i])
                .sum()
        };
        let bank = &layer.palettes[bank];
        (1..16).min_by_key(|i| d(bank[*i])).unwrap_or(1) as u8
    };
    // Each tile with something that changes is kept apart from the others.
    let mut own = std::collections::BTreeMap::new();
    for (x, y, _) in sets.iter().flatten() {
        let cell = (y / 8) as usize * layer.cols + (x / 8) as usize;
        let bank = (layer.map[cell] >> 12) as usize - 4;
        own.entry(cell).or_insert_with(|| -> (usize, Tile) {
            let tile = std::array::from_fn(|i| {
                let (px, py) = (x / 8 * 8 + i as i32 % 8, y / 8 * 8 + i as i32 / 8);
                dark.get(px, py).map_or(0, |c| near(bank, c))
            });
            (bank, tile)
        });
    }
    let mut ops: Vec<u16> = Vec::new();
    let mut at = Vec::new();
    let first = layer.tiles.len();
    for set in &sets {
        at.push((ops.len() / 3) as u16);
        let mut words = std::collections::BTreeMap::new();
        for (x, y, c) in set {
            let cell = (y / 8) as usize * layer.cols + (x / 8) as usize;
            let (n, (_, (bank, _))) = own
                .iter()
                .enumerate()
                .find(|(_, (k, _))| **k == cell)
                .expect("a tile of its own");
            let (px, py) = (x % 8, y % 8);
            let word = ((base + first + n) * 16) as i32 + py * 2 + px / 4;
            let e = words.entry(word).or_insert((0u16, 0u16));
            e.0 |= 15 << (px % 4 * 4);
            e.1 |= u16::from(near(*bank, *c)) << (px % 4 * 4);
        }
        for (word, (mask, value)) in words {
            ops.extend([word as u16, mask, value]);
        }
    }
    at.push((ops.len() / 3) as u16);
    p.def("WINDOWS", panes.len() as u32);
    p.halves("window_ops", ops);
    p.halves("window_at", at);
    for (cell, (bank, tile)) in own {
        layer.map[cell] = layer.tiles.len() as u16 | (bank as u16 + 4) << 12;
        layer.tiles.push(tile);
    }
    p.halves("pan_near", screen(&layer, 11, base as u16, base as u16));
    p.near = layer.palettes;
    layer.tiles
}

/// The air the lighthouse beam shows: soft streaks in two tones.
fn haze() -> Vec<Tile> {
    (0..8)
        .map(|t| {
            std::array::from_fn(|p| {
                let (x, y) = ((p % 8) as i32 + t * 8, (p / 8) as i32);
                1 + u8::from(super::paint::speck(x / 3, y / 2, 60) + bayer(x, y) * 0.4 > 0.9)
            })
        })
        .collect()
}

fn shape(w: i32, h: i32) -> (u32, u32) {
    match (w, h) {
        (8, 8) => (0, 0),
        (16, 16) => (0, 1),
        (32, 32) => (0, 2),
        (16, 8) => (1, 0),
        (32, 8) => (1, 1),
        (32, 16) => (1, 2),
        (64, 32) => (1, 3),
        (8, 16) => (2, 0),
        (16, 32) => (2, 2),
        _ => panic!("no sprite is {w} by {h}"),
    }
}

fn add_sprites(p: &mut Pack) {
    let sheet = sprites::sheet();
    let mut tiles = vec![[0u8; 64]];
    let mut sizes: Vec<(&str, i32, i32)> = sprites::pictures()
        .iter()
        .map(|(n, _, f)| (*n, f[0].w, f[0].h))
        .collect();
    sizes.extend([
        ("title", 64, 32),
        ("subtitle", 32, 16),
        ("press", 32, 16),
        ("flood", 16, 16),
    ]);
    for (cel, (name, w, h)) in sheet.cels.iter().zip(sizes) {
        assert_eq!(cel.name, name);
        let (sh, sz) = shape(w, h);
        p.def(
            &format!("T_{name}"),
            tiles.len() as u32 | u32::from(cel.bank) << 12,
        );
        p.def(&format!("S_{name}"), sh << 30 | sz << 14);
        p.def(&format!("K_{name}"), (w * h / 64) as u32);
        tiles.extend(&cel.tiles);
    }
    assert!(tiles.len() <= 1024, "sprites need {} tiles", tiles.len());
    p.tiles("obj_tiles", &tiles);
    let mut colors = both(sheet.palettes.iter().flatten().copied(), 0.7, 0.0);
    let board = 256 + usize::from(sprites::BOARD) * 16;
    colors[board..board + 16].copy_from_slice(&sprites::paper());
    p.halves("obj_pal", colors);
}

fn add_places(p: &mut Pack) {
    let angle = |dx: f64, dy: f64| {
        ((dy.atan2(dx) / std::f64::consts::TAU * 256.0).round() as i32 & 255) as u8
    };
    let mut table = Vec::new();
    for c in &CHANNELS {
        let (a, b) = (AT[c.a as usize], AT[c.b as usize]);
        let (dx, dy) = (
            f64::from(b.0) - f64::from(a.0),
            f64::from(b.1) - f64::from(a.1),
        );
        let m = f64::from(c.minutes());
        table.extend([
            c.a,
            c.b,
            c.min,
            c.max,
            c.minutes() as u8,
            c.fog_x(),
            angle(dx, dy),
            0,
        ]);
        for d in [dx, dy] {
            table.extend(((d * 256.0 / m).round() as i16).to_le_bytes());
        }
    }
    p.blob("channels", table);
    p.blob("at", AT.iter().flat_map(|q| [q.0, q.1]).collect());
    p.blob("serves", SERVES.to_vec());
    p.blob("near", super::robot::near_table().concat());
    p.def("NODES", NODES as u32);
    p.blob(
        "spots",
        super::people::SPOTS
            .iter()
            .flat_map(|s| [s[0], s[1], s[2], s[3], s[4], 0, 0, 0])
            .map(|v| v as u8)
            .collect(),
    );
    // Where pier lamps fall on water. A zero ends the list.
    p.blob(
        "streaks",
        vec![
            58, 99, 85, 31, 191, 56, 135, 118, 51, 173, 212, 133, 153, 176, 0, 0,
        ],
    );
}

/// What the sky over the town looks like that night: 0 clear, 1 fog, 2 rain.
/// Four more if the lamp is out from the start.
fn weather(n: &Night) -> u16 {
    let air = if n.flags.iter().any(|f| f & RAIN != 0) {
        2
    } else {
        u16::from(n.fog.iter().any(|f| *f < NO_FOG))
    };
    air + if n.flags[0] & LAMP == 0 { 4 } else { 0 }
}

fn add_nights(p: &mut Pack, book: &mut Book) {
    let campaign = nights::campaign();
    p.def("NIGHTS", campaign.len() as u32);
    p.def("ROTA", campaign.iter().map(|s| s.fares.len() as u32).sum());
    p.def("SHIFTS", nights::SHIFTS as u32);
    p.def("ECHO_AT", nights::ECHO_AT as u32);
    for (i, f) in campaign[nights::SPRING_NIGHT].fares.iter().enumerate() {
        match f.name.as_str() {
            "Mrs Lund" => p.def("LUND", i as u32),
            "Old Brandt" => p.def("BRANDT", i as u32),
            _ => {}
        }
    }
    // The nights with a keeper to carry, and the keeper's place on them.
    let keeper = |n: usize| campaign[n].fares.iter().position(|f| f.request.keeper);
    let dark: Vec<usize> = (0..campaign.len())
        .filter(|n| keeper(*n).is_some())
        .collect();
    assert_eq!(dark, [nights::DARK_NIGHT, campaign.len() - 1]);
    assert!(
        dark.iter().all(|n| keeper(*n) == Some(0)),
        "the keeper is first"
    );
    p.def("DARK_NIGHT", nights::DARK_NIGHT as u32);
    p.def("SPRING_NIGHT", nights::SPRING_NIGHT as u32);
    let mut table = Vec::new();
    let mut all = campaign;
    all.extend(nights::open_water());
    let best = nights::best_cards(&all);
    for (s, best) in all.iter().zip(best) {
        let mut blob = nights::table(&s.night, |i| {
            let f = &s.fares[i];
            [
                book.add(&f.name),
                book.add(&f.card),
                book.add(&nights::rule(&f.request)),
            ]
        });
        for (i, f) in s.fares.iter().enumerate() {
            blob[nights::TABLE_LOOK + i * 16] = super::people::look(&f.name, f.request.need);
        }
        let [one, two, three] = nights::marks(best);
        blob.extend([one as u8, two as u8, three as u8]);
        let title = book.add(&s.title);
        let first: Vec<u16> = s.brief.iter().map(|b| book.add(b)).collect();
        for v in [
            title,
            first[0],
            first.len() as u16,
            book.add(s.won),
            book.add(s.lost),
            s.song.into(),
            book.add(s.lost_lit),
            weather(&s.night),
        ] {
            blob.extend(v.to_le_bytes());
        }
        assert_eq!(blob.len(), nights::ECHO_AT);
        blob.extend(nights::echo_bytes(&s.night));
        blob.resize(blob.len().next_multiple_of(4), 0);
        table.push(blob);
    }
    p.def("NIGHT_SIZE", table[0].len() as u32);
    p.blob("nights", table.concat());
}

/// What the mate can say, and the facts each line needs: two words of facts, then
/// the topic and the message. All ones end the list.
fn add_says(p: &mut Pack, book: &mut Book) {
    for (name, bit) in says::FACTS {
        p.def(&format!("F_{name}"), bit);
    }
    for (i, name) in says::TOPICS.iter().enumerate() {
        p.def(&format!("T_{name}"), i as u32);
    }
    let mut table = Vec::new();
    for l in says::SAYS {
        let words = u32::from(book.add(l.text)) << 16;
        table.extend([l.need, l.never, words | u32::from(says::topic(l.topic))]);
    }
    table.extend([u32::MAX; 3]);
    p.words("says", table);
}

fn add_music(p: &mut Pack) {
    let mut data = Vec::new();
    let mut records = Vec::new();
    for (i, s) in music::sounds().iter().enumerate() {
        p.def(&format!("SND_{}", s.name), i as u32);
        let step = if s.pitch > 0.0 {
            (4096.0 * 261.625_58 / s.pitch).round() as u32
        } else {
            4096
        };
        let looped = s.loops.map_or(0, |l| s.data.len() - l);
        records.extend([data.len() as u32, s.data.len() as u32, looped as u32, step]);
        data.extend(s.data.iter().map(|b| *b as u8));
        // The mixer may read a little past the end before it notices.
        data.extend([0; 16]);
        data.resize(data.len().next_multiple_of(4), 0);
    }
    p.blob("sound_data", data);
    p.words("sounds", records);
    p.words(
        "pitch",
        (0..128).map(|n| (4096.0 * 2f64.powf((f64::from(n) - 60.0) / 12.0)).round() as u32),
    );
    // The console's own two soft voices take the same scale: a divider for each
    // note. The wave voice reads it an octave up.
    p.halves(
        "divider",
        (0..140).map(|n| {
            let hz = 440.0 * 2f64.powf((f64::from(n) - 69.0) / 12.0);
            (2048.0 - 131_072.0 / hz).round().max(0.0) as u16
        }),
    );
    let (mut rows, mut songs) = (Vec::new(), Vec::new());
    for s in music::songs() {
        let first = rows.len() / (music::CHANNELS * 3);
        songs.extend([first as u32, s.rows.len() as u32]);
        songs.push(u32::from(s.frames[0]) | u32::from(s.frames[1]) << 8);
        songs.push(s.loops.into());
        for step in s.rows.iter().flatten() {
            rows.extend([step.note, step.instrument, step.volume * 4]);
        }
    }
    p.blob("rows", rows);
    p.words("songs", songs);
}

fn add_layers(p: &mut Pack) -> Result<(), String> {
    let sea = pack_indexed(&art::terrain(), 240, 0, true);
    let land = pack(&art::structures(), 10, 1);
    let base = sea.tiles.len();
    if base + land.tiles.len() > 1024 {
        return Err(format!("harbor needs {} tiles", base + land.tiles.len()));
    }
    let mut tiles = sea.tiles.clone();
    tiles.extend(&land.tiles);
    p.tiles("map_tiles", &tiles);
    p.halves("map_sea", screen(&sea, 26, 0, 0));
    p.halves("map_land", screen(&land, 26, base as u16, base as u16));
    let walls: Vec<u16> = land.palettes.iter().flatten().copied().collect();
    let pale: Vec<u16> = walls.iter().map(|c| bright::land(*c)).collect();
    p.halves("map_pal", [walls, pale].concat());
    // Each list of colors is followed by the same list for the bright screen.
    let seas = [&bright::NIGHT, &bright::BRIGHT];
    p.halves(
        "tides",
        seas.iter().flat_map(|s| art::tide_palettes(s)).flatten(),
    );
    p.halves(
        "ripples",
        seas.iter().flat_map(|s| art::ripples(s)).flatten(),
    );

    let fog = pack_indexed(&scene::fog(), scene::FOG_W, 13, true);
    p.tiles("fog_tiles", &fog.tiles);
    let side = |left: usize| {
        let fog = &fog;
        (0..1024).map(move |i| fog.map[i / 32 % 16 * 64 + left + i % 32])
    };
    p.halves("fog_map", side(0).chain(side(32)));
    p.halves("fog_pal", bright::FOG.iter().flat_map(|f| bright::fog(*f)));

    // A clear sky and an overcast one, one above the other.
    let mut skies = Canvas::new(256, 176);
    for (i, c) in [scene::far(false), scene::far(true)].iter().enumerate() {
        for y in 0..88 {
            for x in 0..256 {
                if let Some(q) = c.get(x, y) {
                    skies.set(x, y + i as i32 * 88, q);
                }
            }
        }
    }
    let far = pack(&skies, 3, 1);
    let mut tiles = far.tiles.clone();
    tiles.extend(add_town(p, far.tiles.len()));
    if tiles.len() > 1024 {
        return Err(format!("panorama needs {} tiles", tiles.len()));
    }
    p.tiles("pan_tiles", &tiles);
    for (i, name) in ["pan_far", "pan_far_gray"].iter().enumerate() {
        let part = Layer {
            map: far.map[i * 11 * far.cols..(i + 1) * 11 * far.cols].to_vec(),
            cols: far.cols,
            tiles: Vec::new(),
            palettes: Vec::new(),
        };
        p.halves(name, screen(&part, 11, 0, 0));
    }
    // Eight palettes for each weather.
    let mut colors = Vec::new();
    for weather in 0..3 {
        for (i, bank) in far.palettes.iter().chain(&p.near).enumerate() {
            colors.extend(
                bank.iter()
                    .map(|c| bgr15(scene::air(rgb(*c), weather, i < 3))),
            );
        }
    }
    p.halves("pan_pal", both(colors, 0.6, 0.0));
    let water = pack_indexed(&scene::water(), 128, 13, true);
    p.tiles("water_tiles", &water.tiles);
    p.halves(
        "water_map",
        (0..1024).map(|i| {
            let (x, y) = (i % 32, i / 32);
            if (11..21).contains(&y) {
                water.map[(y - 11) % 8 * 16 + x % 16]
            } else {
                0
            }
        }),
    );
    let mut water = [0; 16];
    for (w, c) in water[1..].iter_mut().zip(scene::WATER) {
        *w = bgr15(hex(c));
    }
    p.halves("water_pal", both(water, 0.6, 0.0));
    p.halves("sky", both((0..4).flat_map(scene::sky), 0.6, 0.0));

    let mut text = panel(true);
    text.extend(panel(false));
    p.tiles("panel", &text);
    p.tiles("haze", &haze());
    p.halves(
        "text_map",
        (0..1024).map(|i| {
            let (x, y) = (i % 32, i / 32);
            match y {
                15..20 if x < 30 => 0xf000 | ((y - 15) * 30 + x) as u16,
                _ => 0xe000 | (150 + (x * 5 + y * 3) % 8) as u16,
            }
        }),
    );
    p.halves(
        "text_pal",
        PANEL.iter().flat_map(|set| {
            let mut bank = [0; 16];
            for (b, c) in bank[1..].iter_mut().zip(set) {
                *b = bgr15(hex(*c));
            }
            bank
        }),
    );
    Ok(())
}

/// Draw and pack everything the program includes.
fn assets() -> Result<Pack, String> {
    let mut p = Pack::default();
    add_layers(&mut p)?;
    add_sprites(&mut p);
    add_places(&mut p);
    add_music(&mut p);
    let mut book = Book::default();
    for (i, name) in PLACES.iter().enumerate() {
        assert_eq!(usize::from(book.add(name)), i);
    }
    for (name, line) in LINES {
        let id = book.add(line);
        p.def(&format!("M_{name}"), id.into());
    }
    p.blob("faces", echo::faces().collect());
    p.def("M_KNOW", book.at.len() as u32);
    p.def("M_ECHO", (book.at.len() + echo::KNOWN.len() * 4) as u32);
    for words in echo::words() {
        book.add(words);
    }
    add_says(&mut p, &mut book);
    add_nights(&mut p, &mut book);
    p.words("text_at", book.at.iter().copied());
    p.blob("text", book.text);
    p.blob("font", font::table());
    p.words(
        "spread",
        (0..256u32).map(|b| (0..8).map(|i| (b >> i & 1) << (i * 4)).sum()),
    );
    let turn = std::f64::consts::TAU / 256.0;
    p.halves(
        "sine",
        (0..256).map(|i| ((f64::from(i) * turn).sin() * 256.0).round() as i16 as u16),
    );
    // Horizontal step for each line along a ray, in 1/256 pixel.
    p.words(
        "slope",
        (0..256).map(|i| {
            let s = (f64::from(i) * turn).sin();
            let c = (f64::from(i) * turn).cos();
            let v = if s.abs() < 1e-9 {
                65_536.0 * c.signum()
            } else {
                c / s * 256.0
            };
            v.clamp(-65_536.0, 65_536.0).round() as i32 as u32
        }),
    );
    let mut at = 0;
    for (name, words) in layout::FIELDS {
        p.def(&format!("g_{name}"), at);
        at += *words as u32 * 4;
    }
    p.def("G_SIZE", at);
    // A watch put away in the save is only good for the program that wrote it.
    let parts = p.files.iter().flat_map(|f| &f.1).chain(p.defs.as_bytes());
    let id = parts.fold(0x811c_9dc5u32, |h, b| {
        (h ^ u32::from(*b)).wrapping_mul(0x0100_0193)
    });
    p.def("BUILD_ID", id | 1);
    for (prefix, names) in [("SC", &layout::SCENES[..]), ("MD", &layout::MODES[..])] {
        for (i, n) in names.iter().enumerate() {
            p.def(&format!("{prefix}_{n}"), i as u32);
        }
    }
    Ok(p)
}

fn run(tool: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(tool)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run {tool}: {e}. Install GNU ARM binutils."))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!("{tool}: {}", String::from_utf8_lossy(&out.stderr)))
    }
}

pub struct Header<'a> {
    pub title: &'a str,
    pub code: &'a str,
    pub maker: &'a str,
}

pub const HEADER: Header = Header {
    title: "NIGHT FERRY",
    code: "ZNFE",
    maker: "PL",
};

/// Write the cartridge name, the fixed byte and the checksum. The logo area is
/// left alone.
pub fn write_header(image: &mut [u8], h: &Header) -> Result<(), String> {
    let plain = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b' ')
    };
    if image.len() < rom::HEADER_SIZE {
        return Err("image is shorter than its header".into());
    }
    if h.title.len() > 12 || h.code.len() != 4 || h.maker.len() != 2 {
        return Err("title fits 12 letters, code 4, maker 2".into());
    }
    if !plain(h.title) || !plain(h.code) || !plain(h.maker) {
        return Err("header text is capitals, digits and spaces".into());
    }
    image[0xa0..0xc0].fill(0);
    image[0xa0..0xa0 + h.title.len()].copy_from_slice(h.title.as_bytes());
    image[0xac..0xb0].copy_from_slice(h.code.as_bytes());
    image[0xb0..0xb2].copy_from_slice(h.maker.as_bytes());
    image[0xb2] = 0x96;
    image[0xbd] = rom::header_complement(&image[0xa0..=0xbc]);
    Ok(())
}

/// Copy the 156 boot bytes from a file the user owns into an image.
pub fn supply_logo(image: &mut [u8], from: &[u8]) -> Result<(), String> {
    let logo = match from.len() {
        156 => from,
        n if n >= rom::HEADER_SIZE => &from[0x04..0xa0],
        _ => return Err("give a 156 byte file, or a cartridge image you dumped yourself".into()),
    };
    if logo.iter().all(|b| *b == 0) {
        return Err("that file has a blank boot area".into());
    }
    if image.len() < rom::HEADER_SIZE {
        return Err("image is shorter than its header".into());
    }
    image[0x04..0xa0].copy_from_slice(logo);
    Ok(())
}

/// Build the cartridge. Returns a short report.
pub fn build() -> Result<String, String> {
    let io = |e: std::io::Error| e.to_string();
    let dir = PathBuf::from(DIR);
    std::fs::create_dir_all(&dir).map_err(io)?;
    // One build at a time. Readers only ever see a whole image, because it is
    // moved into place when it is done.
    let turn = std::fs::File::create(dir.join("lock")).map_err(io)?;
    turn.lock().map_err(io)?;
    let place = |name: &Path, bytes: &[u8]| {
        let part = dir.join("part");
        std::fs::write(&part, bytes).map_err(io)?;
        std::fs::rename(&part, name).map_err(io)
    };
    let pack = assets()?;
    for (name, bytes) in &pack.files {
        std::fs::write(dir.join(format!("{name}.bin")), bytes).map_err(io)?;
    }
    std::fs::write(dir.join("defs.inc"), &pack.defs).map_err(io)?;
    std::fs::write(dir.join("data.inc"), &pack.data).map_err(io)?;
    let (o, elf) = (format!("{DIR}/game.o"), format!("{DIR}/game.elf"));
    run(
        "arm-none-eabi-as",
        &[
            "--fatal-warnings",
            "-I",
            "asm/game",
            "-I",
            DIR,
            "-o",
            &o,
            "asm/game/main.s",
        ],
    )?;
    run(
        "arm-none-eabi-ld",
        &["-T", "asm/game/cart.ld", "-o", &elf, &o],
    )?;
    let raw = format!("{DIR}/game.bin");
    run("arm-none-eabi-objcopy", &["-O", "binary", &elf, &raw])?;
    let symbols = run("arm-none-eabi-nm", &[&elf])?;
    place(&dir.join("symbols.txt"), symbols.as_bytes())?;
    let mut image = std::fs::read(&raw).map_err(io)?;
    image.resize(image.len().next_multiple_of(4), 0);
    write_header(&mut image, &HEADER)?;
    let layout = rom::inspect_rom(&image)?;
    if layout.header != rom::HeaderState::CheckedComplement {
        return Err("header did not check".into());
    }
    place(Path::new(IMAGE), &image)?;
    let at = |name: &str| symbol(&symbols, name).unwrap_or(0);
    Ok(format!(
        "{IMAGE}: {} bytes\nIWRAM code {} bytes, IWRAM used {} of 32768 before the stacks\nEWRAM used {} of 262144\nboot area blank: add your own bytes with `ferry logo` before using a console",
        image.len(),
        at("__iwram_code_end") - at("__iwram_start"),
        at("__iwram_end") - 0x0300_0000,
        at("__ewram_end") - 0x0200_0000,
    ))
}

/// Address of a symbol in the listing the build leaves behind.
pub fn symbol(listing: &str, name: &str) -> Option<u32> {
    listing.lines().find_map(|l| {
        let mut w = l.split_whitespace();
        let at = w.next()?;
        (w.nth(1)? == name).then(|| u32::from_str_radix(at, 16).ok())?
    })
}

/// Write the art as pictures for a person to look at.
pub fn preview(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut sheet = Canvas::new(304, 200);
    sheet.rect(0, 0, 304, 200, mix(hex(0x0d2547), hex(0x347a92), 0.2));
    let (mut x, mut y, mut tall) = (2, 2, 0);
    for c in sprites::pictures().iter().flat_map(|p| &p.2) {
        if x + c.w > 302 {
            (x, y, tall) = (2, y + tall + 2, 0);
        }
        for j in 0..c.h {
            for i in 0..c.w {
                if let Some(p) = c.get(i, j) {
                    sheet.set(x + i, y + j, p);
                }
            }
        }
        x += c.w + 2;
        tall = tall.max(c.h);
    }
    for (name, c) in [
        ("low", art::preview_map(&bright::NIGHT, 20)),
        ("high", art::preview_map(&bright::NIGHT, 112)),
        ("low-bright", art::preview_map(&bright::BRIGHT, 20)),
        ("far", scene::far(false)),
        ("far-gray", scene::far(true)),
        ("near", scene::near().0),
        ("sprites", sheet),
    ] {
        std::fs::write(dir.join(format!("{name}.ppm")), ppm(&c)).map_err(|e| e.to_string())?;
    }
    Ok(())
}
