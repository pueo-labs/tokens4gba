//! Plays the finished cartridge in a full emulator core, by controller only.
//!
//! This program prints its own results. Without an mGBA core every check is
//! reported as skipped, and none as passed.

#[path = "support/game.rs"]
mod support;

use ferry::emu::{self, Core, Picture};
use ferry::game::layout::{MODES, SCENES, index};
use ferry::game::nights::{campaign as nights, open_water, solve};
use ferry::game::robot::{Player, campaign, field, tap};
use ferry::game::rules::CHANNELS;
use ferry::game::save::{COPY, Save};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitCode;
use support::{Dice, cart};

struct Table {
    core: PathBuf,
}

impl Table {
    fn boot(&self, save: Option<&[u8]>) -> Core {
        Core::boot(&self.core, &cart().rom, save).expect("the core boots the image")
    }

    /// Boot, and stand at the title menu.
    fn menu(&self, save: Option<&[u8]>) -> Core {
        let mut c = self.boot(save);
        idle(&mut c, 150);
        tap(&mut c, emu::START);
        idle(&mut c, 30);
        c
    }
}

fn idle(c: &mut Core, frames: u32) {
    for _ in 0..frames {
        c.frame(0);
    }
}

fn scene(name: &str) -> u32 {
    index(&SCENES, name)
}

fn mode(name: &str) -> u32 {
    index(&MODES, name)
}

/// From the menu into the night that the cursor is on.
fn into_play(c: &mut Core) {
    tap(c, emu::A);
    idle(c, 60);
    tap(c, emu::START);
    idle(c, 70);
    assert_eq!(field(c, "scene"), scene("PLAY"));
}

fn listen(samples: &[i16], rate: usize) -> Result<(), String> {
    let left: Vec<i32> = samples.iter().step_by(2).map(|s| i32::from(*s)).collect();
    // The first second holds the boot.
    let heard = &left[rate..];
    for (i, second) in heard.chunks_exact(rate).enumerate() {
        let power = second.iter().map(|s| i64::from(s * s)).sum::<i64>() / rate as i64;
        if power < 300 * 300 {
            return Err(format!("second {} is silent", i + 1));
        }
    }
    let top = heard.iter().map(|s| s.abs()).max().unwrap_or(0);
    let flat = heard
        .windows(3)
        .filter(|w| w.iter().all(|s| s.abs() == top))
        .count();
    if flat * 1000 > heard.len() {
        return Err(format!("{flat} samples are pinned at the limit"));
    }
    let jump = heard
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .max()
        .unwrap_or(0);
    if jump > 12_000 {
        return Err(format!("a click of {jump}"));
    }
    println!(
        "  sound: {} s, peak {top}, steepest step {jump}",
        heard.len() / rate
    );
    Ok(())
}

fn cold_boot_to_ending(t: &Table) {
    let (mut sound, mut seen) = (Vec::new(), BTreeSet::new());
    let mut thin = None;
    let core = t.boot(None);
    let rate = core.sample_rate as usize;
    let mut p = Player {
        core,
        watch: Box::new(|c| {
            sound.extend(c.take_audio());
            if c.frames % 120 == 0 {
                let here = field(c, "scene");
                seen.insert(here);
                let still = field(c, "fade") == 0 && field(c, "fade_dir") == 0;
                if still && c.frames > 200 && c.picture().colors() < 30 {
                    thin = Some((c.frames, here));
                }
            }
        }),
        pads: Vec::new(),
    };
    let tour = campaign(&mut p).unwrap();
    let save = Save::read(&p.core.save()).expect("a saved log");
    let pads = std::mem::take(&mut p.pads);
    drop(p);
    println!(
        "  {} frames, {} on the water, points {:?}, late {}, busiest {} of 228 lines",
        tour.frames, tour.minutes, tour.points, tour.late, tour.busy
    );
    assert!(tour.ended);
    assert_eq!(tour.stars, [3; 8]);
    assert_eq!(
        tour.points,
        tour.best.iter().map(|b| u32::from(*b)).collect::<Vec<_>>()
    );
    assert_eq!(tour.late, 0, "frames were missed");
    assert!(tour.busy < 228);
    assert_eq!(seen.len(), SCENES.len(), "every scene was shown");
    assert_eq!(thin, None, "a picture with too few colors");
    assert_eq!(save.get("sv_done"), 1);
    assert_eq!((0..8).map(|i| save.0[6 + i]).collect::<Vec<_>>(), [3; 8]);
    listen(&sound, rate).unwrap();

    // The same key presses again, without looking at anything.
    let mut c = t.boot(None);
    for p in pads {
        c.frame(p);
    }
    assert_eq!(Save::read(&c.save()), Some(save));
}

/// The comparison above has to be able to fail.
fn a_wrong_chart_is_caught(t: &Table) {
    let mut rom = cart().rom.clone();
    let chart = (cart().at("d_channels") - 0x0800_0000) as usize;
    for (i, c) in CHANNELS.iter().enumerate() {
        assert_eq!(rom[chart + i * 12 + 4], c.minutes() as u8);
        rom[chart + i * 12 + 4] += 1;
    }
    let mut p = Player {
        core: Core::boot(&t.core, &rom, None).unwrap(),
        watch: Box::new(|_| {}),
        pads: Vec::new(),
    };
    let wrong = campaign(&mut p).expect_err("a cartridge with a wrong chart passed");
    println!("  caught: {wrong}");
}

fn an_open_water_shift(t: &Table) {
    let save = Save::at_night(8);
    let mut p = Player {
        core: t.menu(Some(&save.image())),
        watch: Box::new(|_| {}),
        pads: Vec::new(),
    };
    tap(&mut p.core, emu::DOWN);
    tap(&mut p.core, emu::DOWN);
    tap(&mut p.core, emu::A);
    idle(&mut p.core, 60);
    assert_eq!(field(&p.core, "scene"), scene("BRIEF"));
    let shift = &open_water()[0];
    let (best, orders) = solve(&shift.night, 120);
    p.night(&shift.night, &orders).unwrap();
    idle(&mut p.core, 200);
    let after = Save::read(&p.core.save()).expect("a saved log");
    assert_eq!(after.get("sv_open"), 1, "the next shift is up");
    assert_eq!(after.get("sv_best"), u32::from(best));
    assert!(after.get("sv_turn") > save.get("sv_turn"));
}

fn the_log_survives_power_off(t: &Table) {
    // Play the first night, pull the power at the result, and come back.
    let mut p = Player {
        core: t.boot(None),
        watch: Box::new(|_| {}),
        pads: Vec::new(),
    };
    p.begin().unwrap();
    let first = &nights()[0];
    p.night(&first.night, &solve(&first.night, 200).1).unwrap();
    idle(&mut p.core, 30);
    let ram = p.core.save();
    drop(p);
    let c = t.menu(Some(&ram));
    assert_eq!(field(&c, "sv_night"), 1);
    assert_eq!(field(&c, "sv_stars"), 3);
    assert_eq!(field(&c, "page"), 1);
}

fn a_torn_save_costs_one_night_at_most(t: &Table) {
    let (mut old, mut new) = (Save::at_night(2), Save::at_night(3));
    old.set("sv_turn", 4);
    new.set("sv_turn", 5);
    let mut ram = old.image();
    ram[COPY..2 * COPY].copy_from_slice(&new.image()[COPY..2 * COPY]);
    assert_eq!(field(&t.menu(Some(&ram)), "sv_night"), 3);

    // The power went half way through writing the newer copy.
    for cut in [4, 40, 100, 151, 155] {
        let mut torn = ram.clone();
        torn[COPY + cut..COPY + 156].fill(0xff);
        let c = t.menu(Some(&torn));
        assert_eq!(field(&c, "sv_night"), 2, "cut at {cut}");
        assert_eq!(field(&c, "page"), 1);
    }
    // One wrong bit anywhere is enough.
    let mut flipped = ram.clone();
    flipped[COPY + 60] ^= 4;
    assert_eq!(field(&t.menu(Some(&flipped)), "sv_night"), 2);
    // Both gone: a fresh log, and the player is told.
    flipped[60] ^= 4;
    let c = t.menu(Some(&flipped));
    assert_eq!((field(&c, "sv_night"), field(&c, "page")), (0, 3));
    drop(c);
    // A new cartridge is not a damaged one.
    let c = t.menu(Some(&[0xff; 0x8000]));
    assert_eq!((field(&c, "sv_night"), field(&c, "page")), (0, 1));
}

fn restless_hands_never_drop_a_frame(t: &Table) {
    let keys = [
        emu::A,
        emu::A,
        emu::A,
        emu::B,
        emu::UP,
        emu::DOWN,
        emu::LEFT,
        emu::RIGHT,
        emu::LEFT,
        emu::RIGHT,
        emu::L,
        emu::SELECT,
        emu::START,
        emu::R,
        0,
        0,
    ];
    let mut busiest = 0;
    for night in 0..8 {
        let mut c = t.menu(Some(&Save::at_night(night).image()));
        into_play(&mut c);
        let mut d = Dice(1000 + night);
        for _ in 0..240 {
            tap(&mut c, keys[d.roll(16) as usize]);
            idle(&mut c, d.roll(8));
            assert!(field(&c, "scene") < SCENES.len() as u32);
            assert!(field(&c, "mode") < MODES.len() as u32);
            assert_eq!(field(&c, "magic"), 0x4e46_4431);
        }
        assert_eq!(field(&c, "late"), 0, "night {} missed frames", night + 1);
        busiest = busiest.max(field(&c, "busy"));
    }
    println!("  busiest frame {busiest} of 228 lines");
}

/// Share of the map, above the panel, that differs.
fn changed(a: &Picture, b: &Picture) -> usize {
    let map = a.width * 120 * 3;
    a.rgb[..map]
        .chunks(3)
        .zip(b.rgb[..map].chunks(3))
        .filter(|(p, q)| p != q)
        .count()
}

fn a_key_shows_within_three_frames(t: &Table) {
    // Two runs, alike but for one press. The first picture that differs is the
    // answer to the key.
    let run = |key: u16| -> Vec<Picture> {
        let mut c = t.menu(Some(&Save::at_night(0).image()));
        into_play(&mut c);
        idle(&mut c, 400);
        (0..8)
            .map(|_| {
                c.frame(key);
                c.picture()
            })
            .collect()
    };
    let still = run(0);
    for (name, key) in [("down", emu::DOWN), ("right", emu::RIGHT)] {
        let moved = run(key);
        let first = (0..8).find(|i| changed(&still[*i], &moved[*i]) > 8);
        println!("  {name} shows in frame {:?}", first.map(|f| f + 1));
        assert!(first.is_some_and(|f| f < 3), "{name} took too long");
    }
}

fn the_crew_can_be_stopped(t: &Table) {
    let mut c = t.menu(Some(&Save::at_night(0).image()));
    into_play(&mut c);
    tap(&mut c, emu::B);
    tap(&mut c, emu::RIGHT);
    assert_ne!(field(&c, "cursor"), 0);
    // While it is working a plan out.
    tap(&mut c, emu::A);
    assert_eq!(field(&c, "mode"), mode("SLIP"));
    tap(&mut c, emu::A);
    idle(&mut c, 20);
    assert_eq!(field(&c, "mode"), mode("THINK"));
    tap(&mut c, emu::B);
    assert_eq!(field(&c, "mode"), mode("ROAM"));
    assert_eq!(field(&c, "dest"), 255);
    // When it has proposed one.
    for _ in 0..2 {
        tap(&mut c, emu::A);
    }
    idle(&mut c, 90);
    assert_eq!(field(&c, "mode"), mode("PLAN"));
    assert_eq!(field(&c, "dest"), 255, "nothing moves before you say yes");
    tap(&mut c, emu::B);
    assert_eq!((field(&c, "dest"), field(&c, "left")), (255, 0));
    // And under way: cancel with B.
    idle(&mut c, 90);
    for _ in 0..2 {
        tap(&mut c, emu::A);
    }
    idle(&mut c, 90);
    for _ in 0..40 {
        if field(&c, "mode") == mode("ROAM") {
            break;
        }
        tap(&mut c, emu::A);
    }
    assert_ne!(field(&c, "dest"), 255);
    idle(&mut c, 60);
    tap(&mut c, emu::B);
    assert_eq!(field(&c, "dest"), 255, "it lies at the next mark");
}

/// Signature moment: the beam sweeps, and lights only what it covers.
fn the_light_sweeps_the_harbor(t: &Table) {
    let mut c = t.menu(Some(&Save::at_night(0).image()));
    into_play(&mut c);
    idle(&mut c, 300);
    let mut angles = BTreeSet::new();
    let mut widest = 0;
    let mut last = c.picture();
    for _ in 0..40 {
        idle(&mut c, 8);
        angles.insert(field(&c, "beam"));
        let now = c.picture();
        widest = widest.max(changed(&last, &now));
        last = now;
    }
    println!(
        "  {} beam angles, up to {widest} dots changed in 8 frames",
        angles.len()
    );
    assert!(angles.len() > 30 && widest > 1500);
}

type Check = (&'static str, fn(&Table));

fn main() -> ExitCode {
    let all: [Check; 9] = [
        ("cold_boot_to_ending", cold_boot_to_ending),
        ("a_wrong_chart_is_caught", a_wrong_chart_is_caught),
        ("an_open_water_shift", an_open_water_shift),
        ("the_log_survives_power_off", the_log_survives_power_off),
        (
            "a_torn_save_costs_one_night_at_most",
            a_torn_save_costs_one_night_at_most,
        ),
        (
            "restless_hands_never_drop_a_frame",
            restless_hands_never_drop_a_frame,
        ),
        (
            "a_key_shows_within_three_frames",
            a_key_shows_within_three_frames,
        ),
        ("the_crew_can_be_stopped", the_crew_can_be_stopped),
        ("the_light_sweeps_the_harbor", the_light_sweeps_the_harbor),
    ];
    let wanted: Vec<String> = std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .collect();
    let all = all
        .iter()
        .filter(|(n, _)| wanted.is_empty() || wanted.iter().any(|w| n.contains(w.as_str())));
    let Some(core) = emu::find_core() else {
        for (name, _) in all {
            println!("test {name} ... skipped, no mGBA libretro core. Set GBA_CORE.");
        }
        return ExitCode::SUCCESS;
    };
    let table = Table { core };
    let mut bad = 0;
    for (name, test) in all {
        let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| test(&table))).is_ok();
        println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
        bad += u32::from(!ok);
    }
    if bad == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
