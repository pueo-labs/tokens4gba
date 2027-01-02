//! Std-only host for a full GBA emulator core with the libretro interface.
//!
//! It runs an image from cold boot, feeds it controller input, reads working
//! RAM and captures pictures and sound. Results are emulator results only.

use std::ffi::{CString, c_char, c_void};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

pub const B: u16 = 1;
pub const SELECT: u16 = 1 << 2;
pub const START: u16 = 1 << 3;
pub const UP: u16 = 1 << 4;
pub const DOWN: u16 = 1 << 5;
pub const LEFT: u16 = 1 << 6;
pub const RIGHT: u16 = 1 << 7;
pub const A: u16 = 1 << 8;
pub const L: u16 = 1 << 10;
pub const R: u16 = 1 << 11;

const SAVE_RAM: u32 = 0;
const SYSTEM_RAM: u32 = 2;
const VIDEO_RAM: u32 = 3;

unsafe extern "C" {
    fn dlopen(file: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
}

#[repr(C)]
struct GameInfo {
    path: *const c_char,
    data: *const c_void,
    size: usize,
    meta: *const c_char,
}

struct Screen {
    format: u32,
    width: usize,
    height: usize,
    pitch: usize,
    raw: Vec<u8>,
    audio: Vec<i16>,
    pad: u16,
}

static SCREEN: Mutex<Screen> = Mutex::new(Screen {
    format: 0,
    width: 0,
    height: 0,
    pitch: 0,
    raw: Vec::new(),
    audio: Vec::new(),
    pad: 0,
});
static ONE_CORE: Mutex<()> = Mutex::new(());

fn screen() -> MutexGuard<'static, Screen> {
    SCREEN.lock().unwrap_or_else(|e| e.into_inner())
}

extern "C" fn environment(cmd: u32, data: *mut c_void) -> bool {
    match cmd & 0xffff {
        // Pixel format: 0 is 1555, 1 is 8888, 2 is 565.
        10 => {
            screen().format = unsafe { *data.cast::<u32>() };
            true
        }
        _ => false,
    }
}

extern "C" fn video(data: *const c_void, width: u32, height: u32, pitch: usize) {
    if data.is_null() {
        return;
    }
    let mut s = screen();
    (s.width, s.height, s.pitch) = (width as usize, height as usize, pitch);
    let bytes = pitch * height as usize;
    s.raw.clear();
    s.raw
        .extend_from_slice(unsafe { std::slice::from_raw_parts(data.cast(), bytes) });
}

impl Screen {
    /// The last frame as RGB. Most frames are never looked at, so this waits
    /// until somebody asks.
    fn rgb(&self) -> Vec<u8> {
        let five = |v: u16| ((v & 31) << 3 | (v & 31) >> 2) as u8;
        let mut out = Vec::with_capacity(self.width * self.height * 3);
        for row in self.raw.chunks(self.pitch.max(1)) {
            if self.format == 1 {
                for p in row[..self.width * 4].chunks(4) {
                    out.extend([p[2], p[1], p[0]]);
                }
                continue;
            }
            let green = if self.format == 2 { 6 } else { 5 };
            for p in row[..self.width * 2].chunks(2) {
                let v = u16::from_le_bytes([p[0], p[1]]);
                out.extend([five(v >> (green + 5)), five(v >> green), five(v)]);
            }
        }
        out
    }
}

extern "C" fn sample(left: i16, right: i16) {
    screen().audio.extend([left, right]);
}

extern "C" fn samples(data: *const i16, frames: usize) -> usize {
    let slice = unsafe { std::slice::from_raw_parts(data, frames * 2) };
    screen().audio.extend_from_slice(slice);
    frames
}

extern "C" fn poll() {}

extern "C" fn input(port: u32, device: u32, _index: u32, id: u32) -> i16 {
    i16::from(port == 0 && device == 1 && id < 16 && screen().pad >> id & 1 != 0)
}

/// Where the mGBA core is, or `None` when this machine does not have one.
/// Set `GBA_CORE` to use a core from another place.
pub fn find_core() -> Option<PathBuf> {
    let asked = std::env::var_os("GBA_CORE").map(PathBuf::from);
    asked
        .or_else(|| Some("/usr/lib/libretro/mgba_libretro.so".into()))
        .filter(|p| p.is_file())
}

pub struct Core {
    run: extern "C" fn(),
    unload: extern "C" fn(),
    deinit: extern "C" fn(),
    memory: extern "C" fn(u32) -> *mut u8,
    memory_size: extern "C" fn(u32) -> usize,
    pub frames: u64,
    pub sample_rate: f64,
    // The core keeps its own globals, so only one may run in a process.
    _only: MutexGuard<'static, ()>,
}

impl Core {
    /// Cold boot `rom`. `save` is the cartridge RAM left by an earlier run.
    pub fn boot(core: &Path, rom: &[u8], save: Option<&[u8]>) -> Result<Self, String> {
        let only = ONE_CORE.lock().unwrap_or_else(|e| e.into_inner());
        *screen() = Screen {
            format: 0,
            width: 0,
            height: 0,
            pitch: 0,
            raw: Vec::new(),
            audio: Vec::new(),
            pad: 0,
        };
        let file = CString::new(core.to_str().ok_or("core path is not text")?)
            .map_err(|e| e.to_string())?;
        let lib = unsafe { dlopen(file.as_ptr(), 2) };
        if lib.is_null() {
            return Err(format!("cannot open core {}", core.display()));
        }
        macro_rules! sym {
            ($name:literal, $t:ty) => {{
                let p = unsafe { dlsym(lib, concat!($name, "\0").as_ptr().cast()) };
                if p.is_null() {
                    return Err(concat!("core has no ", $name).into());
                }
                unsafe { std::mem::transmute::<*mut c_void, $t>(p) }
            }};
        }
        sym!(
            "retro_set_environment",
            extern "C" fn(extern "C" fn(u32, *mut c_void) -> bool)
        )(environment);
        sym!("retro_init", extern "C" fn())();
        sym!(
            "retro_set_video_refresh",
            extern "C" fn(extern "C" fn(*const c_void, u32, u32, usize))
        )(video);
        sym!(
            "retro_set_audio_sample",
            extern "C" fn(extern "C" fn(i16, i16))
        )(sample);
        sym!(
            "retro_set_audio_sample_batch",
            extern "C" fn(extern "C" fn(*const i16, usize) -> usize)
        )(samples);
        sym!("retro_set_input_poll", extern "C" fn(extern "C" fn()))(poll);
        sym!(
            "retro_set_input_state",
            extern "C" fn(extern "C" fn(u32, u32, u32, u32) -> i16)
        )(input);
        let info = GameInfo {
            path: c"cart.gba".as_ptr(),
            data: rom.as_ptr().cast(),
            size: rom.len(),
            meta: std::ptr::null(),
        };
        if !sym!("retro_load_game", extern "C" fn(*const GameInfo) -> bool)(&info) {
            return Err("core refused the image".into());
        }
        let mut av = [0u64; 16];
        sym!("retro_get_system_av_info", extern "C" fn(*mut c_void))(av.as_mut_ptr().cast());
        let core = Self {
            run: sym!("retro_run", extern "C" fn()),
            unload: sym!("retro_unload_game", extern "C" fn()),
            deinit: sym!("retro_deinit", extern "C" fn()),
            memory: sym!("retro_get_memory_data", extern "C" fn(u32) -> *mut u8),
            memory_size: sym!("retro_get_memory_size", extern "C" fn(u32) -> usize),
            frames: 0,
            sample_rate: f64::from_bits(av[4]),
            _only: only,
        };
        if let Some(save) = save {
            let n = save.len().min((core.memory_size)(SAVE_RAM));
            let p = (core.memory)(SAVE_RAM);
            if p.is_null() {
                return Err("core has no cartridge RAM".into());
            }
            unsafe { std::ptr::copy_nonoverlapping(save.as_ptr(), p, n) };
        }
        Ok(core)
    }

    pub fn frame(&mut self, pad: u16) {
        screen().pad = pad;
        (self.run)();
        self.frames += 1;
    }

    fn region(&self, id: u32) -> &[u8] {
        let (p, n) = ((self.memory)(id), (self.memory_size)(id));
        if p.is_null() {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(p, n) }
    }

    /// Video RAM: tiles and maps, without the palettes.
    pub fn vram(&self) -> &[u8] {
        self.region(VIDEO_RAM)
    }

    /// External working RAM, 256 KiB from 0x02000000.
    pub fn ewram(&self) -> &[u8] {
        self.region(SYSTEM_RAM)
    }

    /// Cartridge RAM.
    pub fn save(&self) -> Vec<u8> {
        self.region(SAVE_RAM).to_vec()
    }

    /// Read one word of external working RAM by byte offset.
    pub fn word(&self, offset: usize) -> u32 {
        let b = &self.ewram()[offset..offset + 4];
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }

    pub fn picture(&self) -> Picture {
        let s = screen();
        Picture {
            width: s.width,
            height: s.height,
            rgb: s.rgb(),
        }
    }

    /// Take the interleaved stereo samples produced since the last call.
    pub fn take_audio(&mut self) -> Vec<i16> {
        std::mem::take(&mut screen().audio)
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        (self.unload)();
        (self.deinit)();
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
}

impl Picture {
    pub fn ppm(&self) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        out.extend(&self.rgb);
        out
    }

    pub fn colors(&self) -> usize {
        let mut all: Vec<&[u8]> = self.rgb.chunks(3).collect();
        all.sort_unstable();
        all.dedup();
        all.len()
    }
}

/// Interleaved 16-bit stereo as a WAV file.
pub fn wav(samples: &[i16], rate: u32) -> Vec<u8> {
    let bytes = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + bytes as usize);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * 4).to_le_bytes());
    out.extend(4u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for s in samples {
        out.extend(s.to_le_bytes());
    }
    out
}
