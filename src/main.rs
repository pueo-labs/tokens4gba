use ferry::rom::{MemoryBudget, report_reader};
use ferry::{game, lowwater, survey, vignette};
use std::{env, fs::File, path::Path, process::ExitCode};

fn usage() -> String {
    "usage: ferry inspect PATH [--iwram BYTES] [--ewram BYTES] [--vram BYTES]\n       ferry vignette\n       ferry survey\n       ferry lowwater\n       ferry build\n       ferry art DIR\n       ferry play IMAGE OUTDIR STEP...".into()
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
