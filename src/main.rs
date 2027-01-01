use ferry::rom::{MemoryBudget, report_reader};
use ferry::{game, lowwater, survey, vignette};
use std::{env, fs::File, path::Path, process::ExitCode};

fn usage() -> String {
    "usage: ferry inspect PATH [--iwram BYTES] [--ewram BYTES] [--vram BYTES]\n       ferry vignette\n       ferry survey\n       ferry lowwater\n       ferry build\n       ferry art DIR\n       ferry play IMAGE OUTDIR STEP...\n       ferry tour IMAGE OUTDIR\n       ferry logo IMAGE FROM [OUT]\n       ferry header IN OUT".into()
}

fn parse_u64(raw: Option<&std::ffi::OsString>, flag: &str) -> Result<u64, String> {
    raw.and_then(|s| s.to_str())
        .and_then(|s| s.parse::<u64>().ok())
        .ok_or_else(|| format!("{flag} expects a decimal byte count"))
}

fn run() -> Result<String, String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() == 1 && args[0] == "vignette" {
        return vignette::format_report().map_err(str::to_owned);
    }
    if args.len() == 1 && args[0] == "survey" {
        return survey::format_report().map_err(str::to_owned);
    }
    if args.len() == 1 && args[0] == "lowwater" {
        return lowwater::format_report().map_err(str::to_owned);
    }
    if args.len() == 1 && args[0] == "build" {
        return game::build::build();
    }
    if args.len() == 2 && args[0] == "art" {
        game::build::preview(Path::new(&args[1]))?;
        return Ok("pictures written".into());
    }
    if args.len() == 3 && args[0] == "tour" {
        return tour(Path::new(&args[1]), Path::new(&args[2]));
    }
    if (3..=4).contains(&args.len()) && args[0] == "logo" {
        let out = args.get(3).unwrap_or(&args[1]);
        return rewrite(&args[1], out, |image| {
            let from = std::fs::read(&args[2]).map_err(|e| e.to_string())?;
            game::build::supply_logo(image, &from)
        });
    }
    if args.len() == 3 && args[0] == "header" {
        return rewrite(&args[1], &args[2], |image| {
            game::build::write_header(image, &game::build::HEADER)
        });
    }
    if args.len() > 3 && args[0] == "play" {
        let core = ferry::emu::find_core().ok_or("no mGBA libretro core. Set GBA_CORE.")?;
        let steps: Vec<String> = args[3..]
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        return game::robot::script(&core, Path::new(&args[1]), Path::new(&args[2]), &steps);
    }
    if args.len() < 2 || args[0] != "inspect" {
        return Err(usage());
    }
    let path = Path::new(&args[1]);
    let mut budget = MemoryBudget::default();
    let mut i = 2usize;
    while i < args.len() {
        let flag = args[i].to_str().ok_or_else(usage)?;
        match flag {
            "--iwram" => {
                budget.iwram = parse_u64(args.get(i + 1), flag)?;
                i += 2;
            }
            "--ewram" => {
                budget.ewram = parse_u64(args.get(i + 1), flag)?;
                i += 2;
            }
            "--vram" => {
                budget.vram = parse_u64(args.get(i + 1), flag)?;
                i += 2;
            }
            _ => return Err(usage()),
        }
    }
    let file = File::open(path).map_err(|e| e.to_string())?;
    report_reader(file, budget)
}

/// Change an image and write it only if the result still inspects clean.
fn rewrite(
    from: &std::ffi::OsString,
    to: &std::ffi::OsString,
    change: impl FnOnce(&mut Vec<u8>) -> Result<(), String>,
) -> Result<String, String> {
    let mut image = std::fs::read(from).map_err(|e| e.to_string())?;
    change(&mut image)?;
    ferry::rom::inspect_rom(&image)?;
    std::fs::write(to, &image).map_err(|e| e.to_string())?;
    Ok(format!("{}: written", Path::new(to).display()))
}

/// Play the campaign, keep a picture every eight seconds and all of the sound.
fn tour(image: &Path, out: &Path) -> Result<String, String> {
    let core = ferry::emu::find_core().ok_or("no mGBA libretro core. Set GBA_CORE.")?;
    let rom = std::fs::read(image).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let core = ferry::emu::Core::boot(&core, &rom, None)?;
    let rate = core.sample_rate as u32;
    let mut sound = Vec::new();
    let mut failed = None;
    let mut player = game::robot::Player {
        core,
        watch: Box::new(|core| {
            sound.extend(core.take_audio());
            if core.frames % 480 == 0 {
                let name = format!("{:06}.ppm", core.frames);
                if let Err(e) = std::fs::write(out.join(name), core.picture().ppm()) {
                    failed = Some(e.to_string());
                }
            }
        }),
        pads: Vec::new(),
    };
    let tour = game::robot::campaign(&mut player);
    let save = player.core.save();
    drop(player);
    std::fs::write(out.join("sound.wav"), ferry::emu::wav(&sound, rate))
        .map_err(|e| e.to_string())?;
    std::fs::write(out.join("cart.sav"), save).map_err(|e| e.to_string())?;
    failed.map_or(Ok(()), Err)?;
    Ok(format!("{:?}", tour?))
}

fn main() -> ExitCode {
    match run() {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}
