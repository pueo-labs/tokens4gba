//! Plays the finished cartridge in a full emulator core, by controller only.
//!
//! This program prints its own results. Without an mGBA core every check is
//! reported as skipped, and none as passed.

#[path = "support/game.rs"]
mod support;

use ferry::emu::{self, Core, Picture};
use ferry::game::layout::{MODES, SCENES, index, offset};
use ferry::game::nights::{Shift, campaign as nights, open_water, solve};
use ferry::game::robot::{Player, campaign, field, tap};
use ferry::game::rules::*;
use ferry::game::save::{COPY, Save};
use ferry::game::text::{LINES, PLACES as NAMES};
use std::cell::RefCell;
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
    hear(c);
}

/// Press A until nothing is waiting to be read.
fn hear(c: &mut Core) {
    for _ in 0..40 {
        if field(c, "mode") == mode("ROAM") && field(c, "ev_in") == field(c, "ev_out") {
            return;
        }
        tap(c, emu::A);
    }
    panic!("a message would not go away");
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
    assert!(tour.busy <= 200, "{} lines", tour.busy);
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
    for cut in [4, 40, 100, 195, 199] {
        let mut torn = ram.clone();
        torn[COPY + cut..COPY + 200].fill(0xff);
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
    assert_eq!((field(&c, "sv_night"), field(&c, "page")), (0, 4));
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
    assert!(busiest <= 200, "{busiest} lines");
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

/// Bytes in one night's table.
fn night_size() -> usize {
    std::fs::read_to_string("target/game/defs.inc")
        .expect("definitions")
        .lines()
        .find_map(|l| l.strip_prefix(".equ NIGHT_SIZE, ")?.parse().ok())
        .expect("a size")
}

fn said(name: &str) -> &'static str {
    LINES.iter().find(|l| l.0 == name).expect(name).1
}

/// Fill a line's blanks the way the cartridge does, without its colors.
fn fill(template: &str, places: [u8; 2], time: u16, names: [&str; 2]) -> String {
    let clock = |t: u16| format!("{:02}:{:02}", (t / 60 + 20) % 24, t % 60);
    let mut out = String::new();
    for c in template.chars() {
        match c as u32 {
            1 | 2 => {}
            10 => out.push(' '),
            i @ 0x10..0x12 => out.push_str(NAMES[places[i as usize - 0x10] as usize]),
            0x14..0x18 => out.push_str(&clock(time)),
            i @ 0x1c..0x1e => out.push_str(names[i as usize - 0x1c]),
            _ => out.push(c),
        }
    }
    out.to_lowercase()
}

/// What may be said about each thing that happened, worked out from the rules'
/// own record and not from the cartridge.
fn truth(h: &Harbor, s: &Shift, events: &[Event]) -> Vec<String> {
    let fare = |a: u8| (&s.fares[a as usize], s.fares[a as usize].name.as_str());
    let mut out = Vec::new();
    for (i, e) in events.iter().enumerate() {
        out.push(match *e {
            Event::Calls(a) if h.seats[a as usize] != Seat::Waiting => continue,
            Event::Docks(_) if i + 1 < events.len() => continue,
            Event::Calls(a) => fill(
                said("CALLS"),
                [0, fare(a).0.request.from],
                0,
                [fare(a).1, ""],
            ),
            Event::Boards(a) => fill(
                said("BOARDS"),
                [0, fare(a).0.request.to],
                0,
                [fare(a).1, ""],
            ),
            Event::Lands(a, points) => {
                let (f, name) = fare(a);
                let late = h.now > f.request.due;
                let here = f.request.to == h.node;
                let line = match (late, here, points) {
                    (true, _, 1) => "LANDS1",
                    (false, false, 2) => "LANDS2",
                    (false, true, 3) => "LANDS3",
                    (false, false, 3) => "LANDS4",
                    odd => panic!("{name}: {odd:?}"),
                };
                fill(said(line), [0, h.node], 0, [name, ""])
            }
            Event::Diverts(to, cause) => fill(
                said(&format!("TURN{cause}")),
                [h.order.place, to],
                0,
                [""; 2],
            ),
            Event::Stops(cause) => fill(
                said(&format!("STOP{cause}")),
                [h.order.place, 0],
                0,
                [""; 2],
            ),
            Event::Holds(until) => {
                let why = h.tide_why(h.node, h.now, h.order.place);
                let line = ["HOLDS", "HOLDS1", "HOLDS2"][why as usize];
                fill(said(line), [0; 2], until, [""; 2])
            }
            Event::Docks(a) => fill(said("DOCKS"), [a, 0], 0, [""; 2]),
            Event::Relit(dark) => fill(
                said(if dark { "RELIT1" } else { "RELIT" }),
                [0; 2],
                0,
                [""; 2],
            ),
            Event::Stays(a, why) => {
                let (f, name) = fare(a);
                let need = said(["WHY", "WHY1", "WHY2", "WHY3"][f.request.need as usize]);
                match why {
                    ONLY => fill(said("STAYS1"), [0, f.request.to], 0, [name, ""]),
                    KIND => {
                        let line = said("STAYS2").replace('\x1e', need);
                        fill(&line, [0, h.node], 0, [name, ""])
                    }
                    _ => fill(said("STAYS3"), [0; 2], 0, [name, ""]),
                }
            }
            Event::Full(a) => fill(said("FULL"), [0; 2], 0, [fare(a).1, ""]),
            Event::Dark => fill(said("DARK"), [0; 2], 0, [""; 2]),
            Event::LastCall => fill(said("LAST"), [0; 2], 0, [""; 2]),
        });
    }
    out
}

/// A dispatcher who carries people about in no good order, and forgets some.
fn careless(night: &Night, d: &mut Dice) -> Vec<(u16, Order)> {
    let mut h = Harbor::new(night);
    let mut out = Vec::new();
    let idle = d.roll(30);
    let quits = 120 + d.roll(200) as u16;
    loop {
        if h.dest == NOWHERE && h.left == 0 && h.now < quits && d.roll(idle + 1) == 0 {
            let o = Order {
                place: d.byte(PLACES),
                why: d.byte(4),
                unless: d.byte(4),
            };
            if h.send(o).verdict != REFUSE {
                out.push((h.now, o));
            }
        }
        if !h.tick() {
            return out;
        }
    }
}

/// Early, late, partial and out of order: whatever a dispatcher makes of a
/// night, everything said about it has to be what the rules recorded.
fn every_claim_on_the_radio_is_true(t: &Table) {
    let mut d = Dice(77);
    let mut all = nights();
    all.truncate(8);
    all.extend(open_water().into_iter().take(1));
    let (mut lines, mut kinds) = (0, BTreeSet::new());
    let mut endings = [0; 4];
    for (n, s) in all.iter().enumerate() {
        for round in 0..3 {
            let orders = match round {
                0 => Vec::new(),
                _ => careless(&s.night, &mut d),
            };
            // What should be heard.
            let mut h = Harbor::new(&s.night);
            let mut want = truth(&h, s, &h.events.clone());
            let mut plan = orders.iter().peekable();
            loop {
                while let Some((_, o)) = plan.next_if(|(at, _)| *at == h.now) {
                    h.send(*o);
                }
                h.events.clear();
                let more = h.tick();
                want.extend(truth(&h, s, &h.events.clone()));
                if !more {
                    break;
                }
            }
            // What is heard.
            let mut save = Save::at_night(n.min(8) as u32);
            save.set("sv_open", n.saturating_sub(8) as u32);
            let heard = RefCell::new(Vec::<(u32, String)>::new());
            let words = cart().at("words_buf") as usize - 0x0200_0000;
            let mut done = true;
            let mut core = t.menu(Some(&save.image()));
            if n >= 8 {
                tap(&mut core, emu::DOWN);
            }
            tap(&mut core, emu::A);
            let mut p = Player {
                core,
                watch: Box::new(|c| {
                    let now = field(c, "t_done") != 0 && field(c, "t_ptr") != 0;
                    let here = field(c, "scene");
                    let told = here == scene("PLAY") && field(c, "mode") == mode("TOLD");
                    if now && !done && (told || here == scene("RESULT")) {
                        let text = c.ewram()[words..].iter().take_while(|b| **b != 0);
                        let text: String = text
                            .filter(|b| !matches!(**b, 1 | 2))
                            .map(|b| if *b == 10 { ' ' } else { *b as char })
                            .collect();
                        heard.borrow_mut().push((here, text.to_lowercase()));
                    }
                    done = now;
                }),
                pads: Vec::new(),
            };
            p.night(&s.night, &orders).unwrap();
            for _ in 0..300 {
                p.step(0);
            }
            let stars = field(&p.core, "leg") as usize;
            p.tap(emu::A);
            for _ in 0..200 {
                p.step(0);
            }
            drop(p);
            let heard = heard.into_inner();
            let split = heard
                .iter()
                .position(|h| h.0 == scene("RESULT"))
                .expect("a card");
            let got: Vec<&String> = heard[..split].iter().map(|h| &h.1).collect();
            for (i, w) in want.iter().enumerate() {
                assert_eq!(got.get(i), Some(&w), "{} round {round}, line {i}", s.title);
                kinds.insert(w.split(' ').rev().take(2).collect::<Vec<_>>().join(" "));
            }
            assert_eq!(got.len(), want.len(), "{}: {got:?}", s.title);
            lines += got.len();

            // The card: who landed, who did not, and nothing more.
            let card = &heard[split].1;
            let mut left: Vec<&str> = s
                .fares
                .iter()
                .zip(&h.seats)
                .filter(|(_, seat)| **seat != Seat::Done)
                .map(|(f, _)| f.name.as_str())
                .collect();
            let total = s.fares.len();
            assert!(
                card.contains(&format!("{} of {total} landed.", total - left.len())),
                "{card}"
            );
            assert!(card.contains(&format!("{} points", h.points)), "{card}");
            let table = cart().at("d_nights") as usize - 0x0800_0000 + n * night_size() + 1441;
            let marks = &cart().rom[table..table + 3];
            assert_eq!(
                stars,
                marks.iter().filter(|m| h.points >= u16::from(**m)).count()
            );
            let all_home = left.is_empty();
            let mut known = BTreeSet::new();
            left.retain(|n| known.insert(*n));
            if n < 8 {
                for (i, name) in left.iter().enumerate() {
                    assert_eq!(card.contains(&name.to_lowercase()), i < 2, "{name}: {card}");
                }
                assert_eq!(card.contains("did not get there"), !all_home, "{card}");
                assert_eq!(card.ends_with(&s.won.to_lowercase()), all_home && stars > 0);
            }
            if stars == 0 && !all_home && n < 8 {
                let after = &heard[split + 1].1;
                let line = if h.relit { s.lost_lit } else { s.lost };
                assert_eq!(after, &fill(line, [0; 2], 0, [""; 2]));
            }
            endings[stars] += 1;
        }
    }
    println!(
        "  {lines} lines heard, {} kinds, stars {endings:?}",
        kinds.len()
    );
    assert!(lines > 200 && endings[0] > 5, "{lines} {endings:?}");
}

/// A new player is asked once, the answer is kept, and it changes colors only.
fn the_screen_setting_is_asked_once_and_kept(t: &Table) {
    let mut c = t.menu(None);
    assert_eq!(field(&c, "page"), 4, "a new player is asked");
    tap(&mut c, emu::DOWN);
    tap(&mut c, emu::A);
    idle(&mut c, 20);
    assert_eq!((field(&c, "page"), field(&c, "sv_screen")), (1, 2));
    let ram = c.save();
    drop(c);
    let c = t.menu(Some(&ram));
    assert_eq!((field(&c, "page"), field(&c, "sv_screen")), (1, 2));
    drop(c);

    // The same night in both, press for press.
    let light = |p: &Picture| p.rgb.iter().map(|v| u64::from(*v)).sum::<u64>();
    let run = |screen: u32| {
        let mut save = Save::at_night(3);
        save.set("sv_screen", screen);
        let mut c = t.menu(Some(&save.image()));
        into_play(&mut c);
        idle(&mut c, 200);
        (c.vram().to_vec(), light(&c.picture()))
    };
    let ((tiles, dark), (same, bright)) = (run(1), run(2));
    assert!(tiles.len() >= 0x18000 && tiles.iter().any(|b| *b != 0));
    assert!(tiles == same, "only the palettes may differ");
    println!("  light {dark} at night, {bright} bright");
    assert!(bright * 2 > dark * 3);

    // Changed from the pause menu, it is kept as well.
    let mut c = t.menu(Some(&Save::at_night(0).image()));
    into_play(&mut c);
    tap(&mut c, emu::START);
    for _ in 0..8 {
        if field(&c, "sv_screen") == 2 {
            break;
        }
        tap(&mut c, emu::RIGHT);
        tap(&mut c, emu::DOWN);
    }
    idle(&mut c, 10);
    let kept = Save::read(&c.save()).expect("a log");
    assert_eq!((kept.get("sv_screen"), kept.get("sv_night")), (2, 0));
}

/// The title picture once the town has settled.
fn town(c: &mut Core) -> Picture {
    idle(c, 100);
    c.picture()
}

fn windows_stay_lit_across_nights(t: &Table) {
    let mut p = Player {
        core: t.menu(Some(&Save::at_night(0).image())),
        watch: Box::new(|_| {}),
        pads: Vec::new(),
    };
    let first = &nights()[0];
    tap(&mut p.core, emu::A);
    p.night(&first.night, &solve(&first.night, 200).1).unwrap();
    idle(&mut p.core, 300);
    let save = Save::read(&p.core.save()).expect("a log");
    drop(p);
    let lit = |s: &Save| (0..8).map(|i| s.0[at_lit() + i].count_ones()).sum::<u32>();
    assert_eq!(lit(&save), first.fares.len() as u32, "one for each landed");

    // Another night, where nobody gets anywhere, puts none of them out.
    let mut c = t.menu(Some(&save.image()));
    into_play(&mut c);
    for _ in 0..40 {
        if field(&c, "scene") != scene("PLAY") {
            break;
        }
        hear(&mut c);
        for _ in 0..400 {
            c.frame(emu::R);
        }
    }
    idle(&mut c, 200);
    assert_eq!(field(&c, "scene"), scene("RESULT"));
    let after = Save::read(&c.save()).expect("a log");
    assert_eq!(lit(&after), lit(&save));
    drop(c);

    // And they are on the title picture.
    let mut none = save.clone();
    for i in 0..8 {
        none.set_word(at_lit() + i, 0);
    }
    let with = town(&mut t.boot(Some(&save.image())));
    let without = town(&mut t.boot(Some(&none.image())));
    let dots = changed(&with, &without);
    println!("  {} windows, {dots} dots of light", lit(&save));
    assert!((4..400).contains(&dots));
}

fn at_lit() -> usize {
    (offset("sv_lit") - offset("sv_turn")) / 4
}

fn a_log_from_the_first_version_still_opens(t: &Table) {
    let mut old = Save::at_night(4);
    for (i, stars) in [3, 2, 1, 3].into_iter().enumerate() {
        old.set_word(6 + i, stars);
    }
    old.set("sv_carried", 19);
    let c = t.menu(Some(&old.old_image()));
    assert_eq!(field(&c, "page"), 4, "no damage, and one new question");
    let mut c = c;
    tap(&mut c, emu::A);
    idle(&mut c, 20);
    assert_eq!((field(&c, "page"), field(&c, "sv_night")), (1, 4));
    let new = Save::read(&c.save()).expect("a log of the new kind");
    assert_eq!(new.0[6..14], old.0[6..14]);
    assert_eq!((new.get("sv_carried"), new.get("sv_extra")), (19, 16));
}

/// Light over the map, frame by frame, in a storm.
fn storm(t: &Table, soft: u32) -> Vec<u32> {
    let mut save = Save::at_night(7);
    save.set("sv_flash", soft);
    let mut c = t.menu(Some(&save.image()));
    into_play(&mut c);
    (0..3600)
        .map(|_| {
            c.frame(0);
            let p = c.picture();
            let map = &p.rgb[..p.width * 120 * 3];
            map.iter().map(|v| u32::from(*v)).sum::<u32>() / map.len() as u32
        })
        .collect()
}

/// A flash is a jump in light that falls back. Never more than three in a
/// second, and the soft choice keeps them faint.
fn lightning_is_never_a_strobe(t: &Table) {
    let mut jumps = Vec::new();
    for soft in [0, 1] {
        let light = storm(t, soft);
        let (mut starts, mut most) = (Vec::new(), 0);
        for (i, w) in light.windows(4).enumerate() {
            let jump = w[3].saturating_sub(w[0]);
            most = most.max(jump);
            if jump > 12 && starts.last().is_none_or(|l| i - l > 6) {
                starts.push(i);
            }
        }
        let busiest = starts
            .iter()
            .map(|a| starts.iter().filter(|b| (*a..a + 60).contains(b)).count())
            .max()
            .unwrap_or(0);
        println!(
            "  soft {soft}: {} flashes in a minute, at most {busiest} in a second, steepest {most}",
            starts.len()
        );
        assert!(busiest <= 3);
        jumps.push((starts.len(), most));
    }
    assert!(jumps[0].0 >= 4, "there is lightning to see");
    assert!(jumps[1].1 * 2 < jumps[0].1, "soft is not soft");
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
    let all: [Check; 14] = [
        (
            "every_claim_on_the_radio_is_true",
            every_claim_on_the_radio_is_true,
        ),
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
        (
            "the_screen_setting_is_asked_once_and_kept",
            the_screen_setting_is_asked_once_and_kept,
        ),
        (
            "windows_stay_lit_across_nights",
            windows_stay_lit_across_nights,
        ),
        (
            "a_log_from_the_first_version_still_opens",
            a_log_from_the_first_version_still_opens,
        ),
        ("lightning_is_never_a_strobe", lightning_is_never_a_strobe),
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
