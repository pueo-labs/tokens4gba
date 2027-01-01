//! Drive the finished cartridge in a full emulator core.

use super::layout::offset;
use crate::emu::{self, Core};
use std::path::Path;

/// Buttons by the names used in play scripts.
pub fn button(name: &str) -> Option<u16> {
    Some(match name {
        "A" => emu::A,
        "B" => emu::B,
        "L" => emu::L,
        "R" => emu::R,
        "START" => emu::START,
        "SELECT" => emu::SELECT,
        "UP" => emu::UP,
        "DOWN" => emu::DOWN,
        "LEFT" => emu::LEFT,
        "RIGHT" => emu::RIGHT,
        _ => return None,
    })
}

pub fn field(core: &Core, name: &str) -> u32 {
    core.word(offset(name))
}

/// Press a button for four frames and release it for four.
pub fn tap(core: &mut Core, pad: u16) {
    for p in [pad, 0] {
        for _ in 0..4 {
            core.frame(p);
        }
    }
}

/// Run a script from cold boot. A number waits that many frames, a button name
/// taps it, `+R` and `-R` hold and release, and `@name` saves a picture.
pub fn script(
    core_path: &Path,
    image: &Path,
    out: &Path,
    steps: &[String],
) -> Result<String, String> {
    let text = |e: std::io::Error| e.to_string();
    std::fs::create_dir_all(out).map_err(text)?;
    let rom = std::fs::read(image).map_err(text)?;
    let save = out.join("cart.sav");
    let old = std::fs::read(&save).ok();
    let mut core = Core::boot(core_path, &rom, old.as_deref())?;
    let (mut held, mut sound) = (0, Vec::new());
    for s in steps {
        if let Ok(n) = s.parse::<u32>() {
            for _ in 0..n {
                core.frame(held);
            }
        } else if let Some(name) = s.strip_prefix('@') {
            std::fs::write(out.join(format!("{name}.ppm")), core.picture().ppm()).map_err(text)?;
        } else if let Some(b) = s.strip_prefix('+').and_then(button) {
            held |= b;
        } else if let Some(b) = s.strip_prefix('-').and_then(button) {
            held &= !b;
        } else {
            tap(
                &mut core,
                button(s).ok_or_else(|| format!("unknown step {s}"))?,
            );
        }
        sound.extend(core.take_audio());
    }
    std::fs::write(
        out.join("sound.wav"),
        emu::wav(&sound, core.sample_rate as u32),
    )
    .map_err(text)?;
    std::fs::write(&save, core.save()).map_err(text)?;
    Ok(format!(
        "{} frames, scene {} mode {} minute {} points {}, late frames {}, busiest frame {} of 228 lines",
        core.frames,
        field(&core, "scene"),
        field(&core, "mode"),
        field(&core, "now"),
        field(&core, "points"),
        field(&core, "late"),
        field(&core, "busy"),
    ))
}
