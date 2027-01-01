//! Pack the content, assemble the program, and write a cartridge image.

use super::paint::{
    Canvas, Layer, Tile, bayer, bgr15, hex, mix, pack, pack_indexed, ppm, tile_bytes,
};
use super::rules::{AT, CHANNELS, NODES, PLACES as BERTHS, SERVES};
use super::text::{Book, LINES, PLACES};
use super::{art, font, layout, music, nights, scene, sprites};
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

const PANEL: [u32; 6] = [0x0c1636, 0x5f74ac, 0x1b2a58, 0xf6eedc, 0xffc860, 0x8f9cc0];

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
    sizes.extend([("title", 64, 32), ("subtitle", 32, 16), ("press", 32, 16)]);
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
    p.halves("obj_pal", sheet.palettes.iter().flatten().copied());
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
    // Which berth each direction key reaches: up, down, left, right.
    let mut near = Vec::new();
    for a in 0..BERTHS {
        for (ux, uy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
            let best = (0..BERTHS)
                .filter(|b| *b != a)
                .filter_map(|b| {
                    let dx = i32::from(AT[b].0) - i32::from(AT[a].0);
                    let dy = i32::from(AT[b].1) - i32::from(AT[a].1);
                    let along = dx * ux + dy * uy;
                    let across = (dx * uy).abs() + (dy * ux).abs();
                    (along > 6 && across < along * 3).then_some((along + across * 2, b))
                })
                .min();
            near.push(best.map_or(a, |v| v.1) as u8);
        }
    }
    p.blob("near", near);
    p.def("NODES", NODES as u32);
    // Where pier lamps fall on water. A zero ends the list.
    p.blob(
        "streaks",
        vec![
            58, 99, 85, 31, 191, 56, 135, 118, 51, 173, 212, 133, 153, 176, 0, 0,
        ],
    );
}

fn add_nights(p: &mut Pack, book: &mut Book) {
    let campaign = nights::campaign();
    p.def("NIGHTS", campaign.len() as u32);
    p.def("SHIFTS", nights::SHIFTS as u32);
    let mut table = Vec::new();
    let mut all = campaign;
    all.extend(nights::open_water());
    for s in &all {
        let mut blob = Vec::new();
        for t in [&s.night.tide, &s.night.fog, &s.night.taken, &s.night.flags] {
            blob.extend(t);
        }
        for f in &s.fares {
            let r = &f.request;
            blob.extend([r.from, r.to, r.need, r.strict.into(), r.keeper.into(), 0]);
            for v in [r.appears, r.due, book.add(&f.name), book.add(&f.card), 0] {
                blob.extend(v.to_le_bytes());
            }
        }
        blob.resize(1280 + 160, 0);
        let best = nights::solve(&s.night, 200).0;
        let [one, two, three] = nights::marks(best);
        blob.extend([s.fares.len() as u8, one as u8, two as u8, three as u8]);
        let title = book.add(&s.title);
        let first: Vec<u16> = s.brief.iter().map(|b| book.add(b)).collect();
        for v in [
            title,
            first[0],
            first.len() as u16,
            book.add(s.won),
            book.add(s.lost),
            s.song.into(),
        ] {
            blob.extend(v.to_le_bytes());
        }
        table.push(blob);
    }
    p.def("NIGHT_SIZE", table[0].len() as u32);
    p.blob("nights", table.concat());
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
    let (mut rows, mut songs) = (Vec::new(), Vec::new());
    for s in music::songs() {
        songs.extend([rows.len() as u32, s.rows.len() as u32]);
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
    p.halves("map_pal", land.palettes.iter().flatten().copied());
    p.halves("tides", art::tide_palettes().into_iter().flatten());
    p.halves("ripples", art::ripples().into_iter().flatten());

    let fog = pack_indexed(&scene::fog(), scene::FOG_W, 13, true);
    p.tiles("fog_tiles", &fog.tiles);
    let side = |left: usize| {
        let fog = &fog;
        (0..1024).map(move |i| fog.map[i / 32 % 16 * 64 + left + i % 32])
    };
    p.halves("fog_map", side(0).chain(side(32)));
    p.halves("fog_pal", scene::fog_palette());

    let far = pack(&scene::far(), 3, 1);
    let near = pack(&scene::near(), 5, 4);
    let base = far.tiles.len();
    let mut tiles = far.tiles.clone();
    tiles.extend(&near.tiles);
    p.tiles("pan_tiles", &tiles);
    p.halves("pan_far", screen(&far, 11, 0, 0));
    p.halves("pan_near", screen(&near, 11, base as u16, base as u16));
    p.halves(
        "pan_pal",
        far.palettes.iter().chain(&near.palettes).flatten().copied(),
    );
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
    p.halves(
        "water_pal",
        [0].into_iter().chain(scene::WATER.map(|c| bgr15(hex(c)))),
    );
    p.halves("sky", scene::sky(0).into_iter().chain(scene::sky(1)));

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
        [0].into_iter().chain(PANEL.map(|c| bgr15(hex(c)))),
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
    run("arm-none-eabi-objcopy", &["-O", "binary", &elf, IMAGE])?;
    let symbols = run("arm-none-eabi-nm", &[&elf])?;
    std::fs::write(dir.join("symbols.txt"), &symbols).map_err(io)?;
    let mut image = std::fs::read(IMAGE).map_err(io)?;
    image.resize(image.len().next_multiple_of(4), 0);
    write_header(
        &mut image,
        &Header {
            title: "NIGHT FERRY",
            code: "ZNFE",
            maker: "PL",
        },
    )?;
    std::fs::write(IMAGE, &image).map_err(io)?;
    let layout = rom::inspect_rom(&image)?;
    if layout.header != rom::HeaderState::CheckedComplement {
        return Err("header did not check".into());
    }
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
        ("low", art::preview_map(20)),
        ("high", art::preview_map(112)),
        ("far", scene::far()),
        ("near", scene::near()),
        ("sprites", sheet),
    ] {
        std::fs::write(dir.join(format!("{name}.ppm")), ppm(&c)).map_err(|e| e.to_string())?;
    }
    Ok(())
}
