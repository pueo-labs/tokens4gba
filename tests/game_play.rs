//! Plays the finished cartridge in a full emulator core, by controller only.
//!
//! This program prints its own results. Without an mGBA core every check is
//! reported as skipped, and none as passed.

#[path = "support/game.rs"]
mod support;

use ferry::emu::{self, Core, Picture};
use ferry::game::echo::{ECHOES, WORRY, faces};
use ferry::game::layout::{MODES, SCENES, index, offset};
use ferry::game::nights::{Act, Shift, campaign as nights, open_water, replay, solve};
use ferry::game::robot::{Player, campaign, field, tap};
use ferry::game::rules::*;
use ferry::game::save::{COPY, Save};
use ferry::game::says::{Mate, Past, Speech, remember};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitCode;
use support::{Dice, cart, words};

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
    let mut save = Save::at_night(8);
    let past = [0x1234_9abc, 0x0c41_2390];
    save.set_past(past);
    let mut p = Player {
        core: t.menu(Some(&save.image())),
        watch: Box::new(|_| {}),
        pads: Vec::new(),
    };
    tap(&mut p.core, emu::A);
    idle(&mut p.core, 60);
    assert_eq!(field(&p.core, "scene"), scene("BRIEF"));
    let shift = &open_water()[0];
    let mut orders = solve(&shift.night, 120).1;
    orders.truncate(4);
    let end = replay(&shift.night, &orders).0;
    p.night(&shift.night, &orders).unwrap();
    idle(&mut p.core, 200);
    let after = Save::read(&p.core.save()).expect("a saved log");
    assert_eq!(after.get("sv_open"), 1, "the next shift is up");
    assert_eq!(after.get("sv_best"), u32::from(end.points));
    assert_eq!(after.past(), remember(past, &end), "who got where");
    let left = end.seats.iter().filter(|s| **s != Seat::Done).count();
    assert!(left > 0 && end.points > 0);
    assert!(after.get("sv_turn") > save.get("sv_turn"));

    // The best card so far has a second page for whoever it left behind.
    let card = panel(&p.core);
    assert!(card.contains("Your best"), "{card}");
    p.tap(emu::A);
    idle(&mut p.core, 90);
    let (names, who) = (panel(&p.core).to_lowercase(), left_in(shift, &end));
    assert!(names.contains("did not get there"), "{names}");
    for (i, name) in who.iter().enumerate() {
        assert_eq!(names.contains(&name.to_lowercase()), i < 2, "{names}");
    }
    assert_eq!(field(&p.core, "face"), u32::from(WORRY));
    // And then the title, with the next shift under the cursor.
    p.tap(emu::A);
    idle(&mut p.core, 150);
    p.tap(emu::START);
    idle(&mut p.core, 30);
    p.tap(emu::A);
    idle(&mut p.core, 90);
    assert_eq!(field(&p.core, "scene"), scene("BRIEF"));
    assert!(panel(&p.core).contains("shift 2"), "{}", panel(&p.core));
}

/// Who called on a watch and did not get anywhere, in order.
fn left_in<'a>(s: &'a Shift, h: &Harbor) -> Vec<&'a str> {
    let waits = |s: &Seat| matches!(s, Seat::Waiting | Seat::Aboard);
    let left = s.fares.iter().zip(&h.seats).filter(|f| waits(f.1));
    left.map(|(f, _)| f.name.as_str()).collect()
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
    for cut in [4, 40, 100, 211, 215] {
        let mut torn = ram.clone();
        torn[COPY + cut..COPY + 216].fill(0xff);
        let c = t.menu(Some(&torn));
        assert_eq!(field(&c, "sv_night"), 2, "cut at {cut}");
        assert_eq!(field(&c, "page"), 3, "the player is told");
        assert!(
            panel(&c).starts_with("One copy of the log"),
            "{}",
            panel(&c)
        );
    }
    // One wrong bit anywhere is enough.
    let mut flipped = ram.clone();
    flipped[COPY + 60] ^= 4;
    assert_eq!(field(&t.menu(Some(&flipped)), "sv_night"), 2);
    // Both gone: a fresh log, and the player is told.
    flipped[60] ^= 4;
    let c = t.menu(Some(&flipped));
    assert_eq!((field(&c, "sv_night"), field(&c, "page")), (0, 3));
    assert!(!panel(&c).starts_with("One copy"), "{}", panel(&c));
    drop(c);
    // The same if what went is the mark that says whose log it is.
    let mut unmarked = ram.clone();
    unmarked[..4].fill(0xff);
    unmarked[COPY..COPY + 4].fill(0);
    let c = t.menu(Some(&unmarked));
    assert_eq!((field(&c, "sv_night"), field(&c, "page")), (0, 3));
    drop(c);
    unmarked[..4].copy_from_slice(&ram[..4]);
    assert_eq!(field(&t.menu(Some(&unmarked)), "sv_night"), 2);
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
    // One press asks, and a second one changes nothing.
    for _ in 0..2 {
        tap(&mut c, emu::B);
        assert_ne!(field(&c, "dest"), 255, "a slip of the thumb ended a voyage");
    }
    tap(&mut c, emu::B);
    assert_eq!(field(&c, "mode"), mode("ASK"));
    tap(&mut c, emu::DOWN);
    tap(&mut c, emu::A);
    assert_eq!(field(&c, "dest"), 255, "it lies at the next mark");
}

/// Give the order that is right for somebody aboard, and say yes to it.
fn send(c: &mut Core, cursor: u32) {
    for key in [emu::RIGHT, emu::DOWN, emu::LEFT, emu::UP].repeat(3) {
        if field(c, "cursor") == cursor {
            break;
        }
        tap(c, key);
    }
    assert_eq!(field(c, "cursor"), cursor);
    tap(c, emu::A);
    tap(c, emu::A);
    idle(c, 90);
    assert_eq!(field(c, "mode"), mode("PLAN"));
    hear(c);
    assert_eq!(field(c, "dest"), cursor);
}

fn the_clock_waits_while_she_lies_still(t: &Table) {
    let mut c = t.menu(Some(&Save::at_night(0).image()));
    into_play(&mut c);
    let now = |c: &Core| (field(c, "now"), field(c, "sub"));
    let start = now(&c);
    idle(&mut c, 1800);
    tap(&mut c, emu::RIGHT);
    idle(&mut c, 600);
    assert_eq!(now(&c), start, "half a minute with a card open");
    for _ in 0..100 {
        c.frame(emu::R);
    }
    assert_eq!(field(&c, "now"), start.0 + 20, "R runs it");
    send(&mut c, FORT.into());
    let sailed = field(&c, "now");
    idle(&mut c, 200);
    assert_eq!(field(&c, "now"), sailed + 10, "and so does sailing");
}

/// Call the voyage off on the last stretch, in every night where the first
/// person aboard can be taken straight home.
fn whoever_belongs_at_a_berth_lands_after_a_cancel(t: &Table) {
    let mut c = t.menu(Some(&Save::at_night(0).image()));
    into_play(&mut c);
    send(&mut c, FORT.into());
    for _ in 0..4000 {
        let last = field(&c, "next") == u32::from(FORT) && field(&c, "left") < 3;
        if last {
            break;
        }
        c.frame(0);
    }
    hear(&mut c);
    tap(&mut c, emu::B);
    tap(&mut c, emu::DOWN);
    tap(&mut c, emu::A);
    assert_eq!(field(&c, "dest"), 255);
    hear(&mut c);
    for _ in 0..60 {
        c.frame(emu::R);
    }
    assert_eq!(field(&c, "seats"), 3, "Mrs Oake is home");
}

/// START and SELECT work while the crew waits for an answer, and the answer is
/// still wanted afterwards.
fn a_menu_opens_over_a_box_and_gives_it_back(t: &Table) {
    let mut c = t.menu(Some(&Save::at_night(0).image()));
    into_play(&mut c);
    for _ in 0..8 {
        if field(&c, "cursor") == u32::from(FORT) {
            break;
        }
        tap(&mut c, emu::DOWN);
        tap(&mut c, emu::RIGHT);
    }
    let check = |c: &mut Core, name: &str| {
        idle(c, 200);
        let (words, row) = (panel(c), field(c, "row"));
        for (key, menu) in [(emu::START, "PAUSE"), (emu::SELECT, "LIST")] {
            tap(c, key);
            assert_eq!(field(c, "mode"), mode(menu), "over {name}");
            tap(c, emu::B);
            idle(c, 4);
            assert_eq!(field(c, "mode"), mode(name));
            assert_eq!((panel(c), field(c, "row")), (words.clone(), row), "{name}");
        }
    };
    tap(&mut c, emu::A);
    check(&mut c, "SLIP");
    tap(&mut c, emu::A);
    idle(&mut c, 90);
    check(&mut c, "PLAN");
    hear(&mut c);
    tap(&mut c, emu::B);
    check(&mut c, "ASK");
}

/// Whoever is picked from the list is on the card, on the order and in the seat.
/// The test looks for a shift and a minute with more people at one berth than she
/// has seats for, if she only lies at the quay and listens.
fn a_pick_from_the_list_is_kept(t: &Table) {
    let shifts = open_water();
    let crowd = |n: usize| {
        let mut h = Harbor::new(&shifts[n].night);
        while h.asks == 0 && !h.over() && h.tick() {
            let free = SEATS - h.all(Seat::Aboard).count();
            for place in 1..PLACES as u8 {
                let there = h.all(Seat::Waiting).filter(|(_, r)| r.from == place);
                let there: BTreeSet<usize> = there.map(|(i, _)| i as usize).collect();
                // And whoever is aboard has no reason to get off there.
                let off = |r: &Request| SERVES[place as usize] >> r.need & 1 != 0;
                let stays = !h.all(Seat::Aboard).any(|(_, r)| off(r));
                if free == 1 && there.len() > 1 && stays {
                    return Some((n, h.now, place, there));
                }
            }
        }
        None
    };
    let (n, now, place, there) = (0..shifts.len()).find_map(crowd).expect("a crowd");
    println!(
        "  shift {}, minute {now}, {} at one berth",
        n + 1,
        there.len()
    );
    let shift = &shifts[n];
    let seat = |c: &Core, i: usize| c.word(offset("seats") + 4 * i);
    let mut fetched = BTreeSet::new();
    for row in 0..5 {
        let mut save = Save::at_night(8);
        save.set("sv_open", n as u32);
        let mut c = t.menu(Some(&save.image()));
        into_play(&mut c);
        while field(&c, "now") < now.into() {
            hear(&mut c);
            c.frame(emu::R);
        }
        hear(&mut c);
        tap(&mut c, emu::SELECT);
        for _ in 0..row {
            tap(&mut c, emu::DOWN);
        }
        tap(&mut c, emu::A);
        idle(&mut c, 20);
        let who = field(&c, "pick") as usize - 1;
        let fare = &shift.fares[who];
        let card = panel(&c).to_lowercase();
        assert!(card.starts_with(&fare.name.to_lowercase()), "{card}");
        if !there.contains(&who) {
            continue;
        }
        tap(&mut c, emu::A);
        assert_eq!(field(&c, "a_serve") as usize, who, "{}", fare.name);
        for _ in 0..40 {
            if field(&c, "dest") == u32::from(place) {
                break;
            }
            tap(&mut c, emu::A);
            idle(&mut c, 20);
        }
        while field(&c, "dest") == u32::from(place) {
            hear(&mut c);
            c.frame(emu::R);
        }
        assert_eq!(seat(&c, who), 2, "{} is aboard", fare.name);
        for i in there.iter().filter(|i| **i != who) {
            assert_eq!(seat(&c, *i), 1, "{}", shift.fares[*i].name);
        }
        fetched.insert(who);
    }
    assert_eq!(fetched, there);
}

/// Bytes in one night's table.
fn night_size() -> usize {
    std::fs::read_to_string("target/game/defs.inc")
        .expect("definitions")
        .lines()
        .find_map(|l| l.strip_prefix(".equ NIGHT_SIZE, ")?.parse().ok())
        .expect("a size")
}

/// What is in the panel, on one line and without its colors.
fn panel(c: &Core) -> String {
    let at = cart().at("words_buf") as usize - 0x0200_0000;
    let text = c.ewram()[at..].iter().take_while(|b| **b != 0);
    plain(&text.map(|b| *b as char).collect::<String>())
}

fn plain(s: &str) -> String {
    s.replace(['\x01', '\x02'], "").replace('\n', " ")
}

/// A dispatcher who carries people about in no good order, and forgets some.
/// Also returns everything that the mate should say, by the rules and the table
/// of lines, and the harbor at the end.
fn careless<'a>(
    s: &'a Shift,
    busy: bool,
    past: Past,
    d: &mut Dice,
) -> (Vec<(u16, Act)>, Vec<String>, Harbor<'a>) {
    let mut h = Harbor::new(&s.night);
    let mut mate = Mate {
        past,
        ..Mate::default()
    };
    let (mut acts, mut said) = (Vec::new(), Vec::new());
    let name = |i: u32| {
        let fare = s.fares.get(i as usize);
        fare.map_or(String::new(), |f| f.name.clone())
    };
    let idle = d.roll(30);
    let quits = 120 + d.roll(200) as u16;
    loop {
        loop {
            news(&mut h, &mut mate, &mut |s| {
                said.push(plain(&words(&s, &name)));
            });
            if h.asks == 0 {
                break;
            }
            // They are all asked before the first is let off.
            for i in (0..16)
                .filter(|i| h.asks >> i & 1 != 0)
                .collect::<Vec<u8>>()
            {
                let yes = d.roll(2) == 0;
                h.answer(i, yes);
                if yes {
                    acts.push((h.now, Act::LetOff(i)));
                }
            }
        }
        if h.over() {
            return (acts, said, h);
        }
        if busy && h.dest == NOWHERE && h.left == 0 && h.now < quits && d.roll(idle + 1) == 0 {
            let place = d.byte(PLACES);
            let o = Order {
                place,
                serve: h.next_serve(place, h.serve_for(place), d.roll(2) == 0),
                unless: d.byte(4),
            };
            if h.ask(o).verdict != REFUSE {
                said.push(plain(&words(&mate.answers(&h).0, &name)));
                h.send(o);
                acts.push((h.now, Act::Give(o)));
                continue;
            }
        }
        h.tick();
    }
}

/// Everything since the last time that stops the clock until it is read.
fn news(h: &mut Harbor, mate: &mut Mate, hear: &mut dyn FnMut(Speech)) {
    let events = std::mem::take(&mut h.events);
    for (i, e) in events.iter().enumerate() {
        let speech = mate.tells(h, *e, i + 1 == events.len());
        let stops = match *e {
            Event::Muses => false,
            Event::Frees(p) => {
                h.order.place == p
                    || h.dest == p
                    || h.all(Seat::Aboard).any(|(_, r)| r.to == p)
                    || h.all(Seat::Waiting).any(|(_, r)| r.from == p)
            }
            _ => true,
        };
        if let Some(s) = speech.filter(|_| stops) {
            hear(s);
        }
    }
}

/// Early, late, partial and out of order: whatever a dispatcher makes of a
/// night, every word said about it on screen has to be the one that the table of
/// lines gives for it. `game_words.rs` proves that those are true.
fn every_claim_on_the_radio_is_true(t: &Table) {
    let mut d = Dice(77);
    let mut all = nights();
    all.truncate(8);
    all.extend(open_water().into_iter().take(1));
    let mut lines = 0;
    let mut endings = [0; 4];
    let mut looks = BTreeSet::new();
    for (n, s) in all.iter().enumerate() {
        for round in 0..3 {
            // In open water, each round brings other memories.
            let past = match round {
                1 if n >= 8 => [0x1111_1111; 2],
                2 if n >= 8 => [0x9ab4_c321, 0x234c_ba91],
                _ => [0; 2],
            };
            let (orders, want, h) = careless(s, round > 0, past, &mut d);
            // What is heard.
            let mut save = Save::at_night(n.min(8) as u32);
            save.set("sv_open", n.saturating_sub(8) as u32);
            save.set_past(past);
            let heard = RefCell::new(Vec::<(u32, String, u32)>::new());
            // A question is there all at once, so look for a new end as well.
            let (mut done, mut end) = (true, 0);
            let mut core = t.menu(Some(&save.image()));
            tap(&mut core, emu::A);
            let mut p = Player {
                core,
                watch: Box::new(|c| {
                    let now = field(c, "t_done") != 0 && field(c, "t_ptr") != 0;
                    let here = field(c, "scene");
                    let told = here == scene("PLAY")
                        && ["TOLD", "PLAN", "ASK"]
                            .map(mode)
                            .contains(&field(c, "mode"));
                    if now
                        && (!done || end != field(c, "t_ptr"))
                        && (told || here == scene("RESULT"))
                    {
                        heard.borrow_mut().push((here, panel(c), field(c, "face")));
                    }
                    (done, end) = (now, field(c, "t_ptr"));
                }),
                pads: Vec::new(),
            };
            if let Err(e) = p.night(&s.night, &orders) {
                let on = panel(&p.core);
                drop(p);
                panic!("{} round {round}: {e}\n{on}\n{:?}", s.title, heard.borrow());
            }
            for _ in 0..300 {
                p.step(0);
            }
            let stars = field(&p.core, "leg") as usize;
            // Read on for as long as there is something to read.
            for _ in 0..5 {
                if field(&p.core, "scene") == scene("RESULT") && field(&p.core, "page") < 21 {
                    p.tap(emu::A);
                }
                for _ in 0..200 {
                    p.step(0);
                }
            }
            drop(p);
            let heard = heard.into_inner();
            // She looks the way she sounds.
            for (_, words, face) in &heard {
                let mut all = ECHOES.iter().flat_map(|e| e.words).zip(faces());
                let told = all.find(|(w, _)| !w.is_empty() && words.ends_with(w));
                if let Some((_, want)) = told {
                    assert_eq!(*face, u32::from(want), "{words}");
                    looks.insert(want);
                }
            }
            let split = heard
                .iter()
                .position(|h| h.0 == scene("RESULT"))
                .expect("a card");
            let got: Vec<&String> = heard[..split].iter().map(|h| &h.1).collect();
            for (i, w) in want.iter().enumerate() {
                let near = &got[i.saturating_sub(4).min(got.len())..(i + 3).min(got.len())];
                let at = format!("{} round {round}, line {i}, after {near:#?}", s.title);
                assert_eq!(got.get(i), Some(&w), "{at}");
            }
            assert_eq!(got.len(), want.len(), "{}: {got:?}", s.title);
            lines += got.len();

            // The card: who landed, who did not, and nothing more.
            let card = &heard[split].1.to_lowercase();
            let mut left = left_in(s, &h);
            // In open water, only those who called.
            let total = h.seats.iter().filter(|s| **s != Seat::Unseen).count();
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
            if n >= 8 {
                // The first card there is the best yet if it has any points, and
                // then the names have a page of their own.
                let more = usize::from(!all_home && h.points > 0);
                assert_eq!(heard.len() - split - 1, more);
                let page = heard.last().expect("a page").1.to_lowercase();
                assert!(
                    left.iter()
                        .take(2)
                        .all(|n| page.contains(&n.to_lowercase()))
                );
            }
            if n < 8 {
                // A word for three of those who were left, and with no star
                // what she makes of it, and a choice.
                let mut after: Vec<&str> = (0..total)
                    .filter(|i| h.seats[*i] != Seat::Done)
                    .filter_map(|i| ECHOES.get(usize::from(s.fares[i].request.echo)))
                    .map(|e| e.words[3])
                    .take(3)
                    .collect();
                if stars == 0 && !all_home {
                    after.push(if h.relit { s.lost_lit } else { s.lost });
                }
                let got: Vec<&str> = heard[split + 1..].iter().map(|h| h.1.as_str()).collect();
                assert_eq!(got.len(), after.len() + usize::from(stars == 0), "{got:?}");
                assert_eq!(got[..after.len()], after);
                assert!(stars > 0 || got[after.len()].starts_with("What now, Dispatch?"));
            }
            endings[stars] += 1;
        }
    }
    assert_eq!(looks.len(), 3, "{looks:?}");
    println!("  {lines} speeches heard, stars {endings:?}");
    assert!(lines > 200 && endings[0] > 5, "{lines} {endings:?}");
}

/// A new player is asked once, the answer is kept, and it changes colors only.
fn the_screen_setting_is_asked_once_and_kept(t: &Table) {
    let mut c = t.menu(None);
    assert_eq!(field(&c, "page"), 4, "a new player is asked");
    tap(&mut c, emu::DOWN);
    tap(&mut c, emu::A);
    idle(&mut c, 20);
    assert_eq!(field(&c, "page"), 5, "and what they came for");
    tap(&mut c, emu::A);
    idle(&mut c, 20);
    assert_eq!(field(&c, "sv_pace"), 1);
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
    for _ in 0..400 {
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
    let [third, second, first] = old.old_images();
    let c = t.menu(Some(&third));
    assert_eq!((field(&c, "page"), field(&c, "sv_night")), (1, 4));
    drop(c);
    let c = t.menu(Some(&second));
    assert_eq!((field(&c, "page"), field(&c, "sv_night")), (1, 4));
    assert_eq!(field(&c, "sv_past"), 0);
    drop(c);
    let c = t.menu(Some(&first));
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

/// The harbor as the state has it, but for the menu it was put away from.
fn harbor_words(c: &Core) -> Vec<(&'static str, u32)> {
    [
        "night_no", "open", "now", "sub", "node", "next", "left", "leg", "o_place", "o_serve",
        "o_unless", "dest", "hold", "eta", "relit", "points", "landed", "ships", "docked", "asks",
        "turned", "tardy", "second", "wary", "quiet", "ev_in", "ev_out", "log_n", "cursor",
    ]
    .into_iter()
    .map(|n| (n, field(c, n)))
    .chain((0..40).map(|i| ("seats, dues and so on", c.word(offset("seats") + i * 4))))
    .collect()
}

/// From the pause menu to the title.
fn leave(c: &mut Core) {
    tap(c, emu::START);
    tap(c, emu::DOWN);
    tap(c, emu::DOWN);
    assert_eq!(field(c, "mode"), mode("PAUSE"));
    tap(c, emu::A);
    idle(c, 120);
    assert_eq!(field(c, "scene"), scene("TITLE"));
}

/// A watch that is left, or cut off by the power, goes on where it stopped.
fn a_watch_put_away_goes_on(t: &Table) {
    let mut c = t.menu(Some(&Save::at_night(0).image()));
    assert_eq!(field(&c, "kept"), 0);
    into_play(&mut c);
    send(&mut c, FORT.into());
    // The power goes just after she sets off.
    let cut = c.save();
    idle(&mut c, 130);
    // Left with an order slip open.
    tap(&mut c, emu::A);
    assert_eq!(field(&c, "mode"), mode("SLIP"));
    let (was, slip) = (harbor_words(&c), panel(&c));
    leave(&mut c);
    tap(&mut c, emu::START);
    idle(&mut c, 30);
    assert!(panel(&c).contains("Back to the watch"), "{}", panel(&c));
    let ram = c.save();
    drop(c);

    let resume = |ram: &[u8]| {
        let mut c = t.menu(Some(ram));
        assert_eq!(field(&c, "kept"), 1);
        tap(&mut c, emu::A);
        idle(&mut c, 70);
        assert_eq!(field(&c, "scene"), scene("PLAY"));
        c
    };
    let mut c = resume(&ram);
    assert_eq!(field(&c, "mode"), mode("SLIP"));
    assert_eq!((harbor_words(&c), panel(&c)), (was, slip));
    tap(&mut c, emu::B);
    for _ in 0..6000 {
        if field(&c, "seats") == 3 {
            break;
        }
        hear(&mut c);
        c.frame(emu::R);
    }
    assert_eq!(field(&c, "seats"), 3, "Mrs Oake gets home after all");
    assert_eq!(field(&c, "late"), 0);
    drop(c);
    let c = resume(&cut);
    assert_eq!(field(&c, "dest"), FORT.into());
    drop(c);

    // One wrong bit, or the name of another build, and it is not offered, and
    // the player is told. The log itself is fine.
    let sorry = |c: &Core| panel(c).starts_with("The watch you left could not be read");
    for at in [0x404, 0x480, 0x700] {
        let mut bad = ram.clone();
        bad[at] ^= 1;
        let mut c = t.menu(Some(&bad));
        assert_eq!((field(&c, "kept"), field(&c, "page")), (0, 3), "{at:x}");
        assert!(sorry(&c), "{}", panel(&c));
        tap(&mut c, emu::A);
        assert_eq!(field(&c, "page"), 1);
        // Once is enough.
        let after = c.save();
        drop(c);
        assert_eq!(field(&t.menu(Some(&after)), "page"), 1);
    }
    // The power went before the name was in: there was a watch. With no name at
    // all there was none.
    for (name, page) in [(1, 3), (0, 1), (0xff, 1)] {
        let mut bad = ram.clone();
        bad[0x404..0x408].fill(if name == 1 { 0 } else { name });
        bad[0x404] = name;
        assert_eq!(field(&t.menu(Some(&bad)), "page"), page, "{name:x}");
    }
    // The watch and the log both: one after the other.
    let mut bad = ram.clone();
    bad[0x480] ^= 1;
    bad[60] ^= 4;
    bad[COPY + 60] ^= 4;
    let mut c = t.menu(Some(&bad));
    assert!(sorry(&c), "{}", panel(&c));
    tap(&mut c, emu::A);
    idle(&mut c, 60);
    assert_eq!(field(&c, "page"), 3);
    assert!(panel(&c).contains("saved log"), "{}", panel(&c));
    drop(c);
    // Beginning a night puts an end to the one that was kept.
    let mut c = t.menu(Some(&ram));
    tap(&mut c, emu::DOWN);
    into_play(&mut c);
    let ram = c.save();
    drop(c);
    assert_eq!(field(&t.menu(Some(&ram)), "kept"), 0);
}

/// Let a night run out with nobody carried anywhere, and read up to the choice.
fn lose_a_night(c: &mut Core) {
    for _ in 0..400 {
        if field(c, "scene") != scene("PLAY") {
            break;
        }
        hear(c);
        for _ in 0..400 {
            c.frame(emu::R);
        }
    }
    idle(c, 200);
    assert_eq!(field(c, "scene"), scene("RESULT"));
    for _ in 0..12 {
        if field(c, "page") == 21 {
            return;
        }
        tap(c, emu::A);
        idle(c, 20);
    }
    panic!("no choice after a lost night");
}

/// Nobody is held at a night they cannot do: after the second try the next one
/// opens, and at the kind pace after the first. Nobody gets a star for it.
fn nobody_is_stuck_on_a_night(t: &Table) {
    let mut save = Save::at_night(1);
    save.set("sv_pace", 1);
    // Past the first night with nobody carried, it is not the first watch.
    save.set("sv_carried", 0);
    let c = t.menu(Some(&save.image()));
    assert!(panel(&c).contains("Low Water"), "{}", panel(&c));
    drop(c);
    let mut c = t.menu(Some(&save.image()));
    into_play(&mut c);
    let first = field(&c, "dues");
    lose_a_night(&mut c);
    assert!(panel(&c).contains("Leave it for tonight"), "{}", panel(&c));
    tap(&mut c, emu::A);
    idle(&mut c, 80);
    assert_eq!(field(&c, "scene"), scene("PLAY"), "the same night again");
    lose_a_night(&mut c);
    assert!(panel(&c).contains("Carry on"), "{}", panel(&c));
    tap(&mut c, emu::DOWN);
    tap(&mut c, emu::A);
    idle(&mut c, 80);
    assert_eq!(
        (field(&c, "scene"), field(&c, "night_no")),
        (scene("BRIEF"), 2)
    );
    let after = Save::read(&c.save()).expect("a log");
    assert_eq!((after.get("sv_night"), after.0[7]), (2, 0));
    drop(c);

    save.set("sv_pace", 2);
    let mut c = t.menu(Some(&save.image()));
    into_play(&mut c);
    assert_eq!(field(&c, "dues"), first + 30, "half an hour more");
    lose_a_night(&mut c);
    assert!(panel(&c).contains("Carry on"), "{}", panel(&c));
    drop(c);

    // The last night lets go as well.
    let mut save = Save::at_night(7);
    save.set("sv_pace", 2);
    let mut c = t.menu(Some(&save.image()));
    into_play(&mut c);
    lose_a_night(&mut c);
    tap(&mut c, emu::DOWN);
    tap(&mut c, emu::A);
    idle(&mut c, 80);
    assert_eq!(field(&c, "scene"), scene("ENDING"));
    assert_eq!(field(&c, "sv_done"), 1);
    assert!(
        pages(&mut c)
            .iter()
            .any(|p| p.contains("The crabbers took Ede out"))
    );
}

/// Read a briefing or the ending, page by page, until it is over.
fn pages(c: &mut Core) -> Vec<String> {
    let (mut out, start) = (Vec::new(), field(c, "scene"));
    while field(c, "scene") == start && out.len() < 20 {
        out.push(panel(c));
        tap(c, emu::A);
        idle(c, 20);
        tap(c, emu::A);
        idle(c, 60);
    }
    out
}

/// The night after the dark one has the lamp lit. If it was not our doing, she
/// says whose it was, and if it was, or nobody can know, she says nothing.
fn somebody_lit_the_lamp(t: &Table) {
    let mut save = Save::at_night(4);
    save.set("sv_pace", 2);
    let mut c = t.menu(Some(&save.image()));
    into_play(&mut c);
    lose_a_night(&mut c);
    tap(&mut c, emu::DOWN);
    tap(&mut c, emu::A);
    idle(&mut c, 80);
    assert_eq!(field(&c, "night_no"), 5);
    let told = |p: &[String]| p.iter().any(|p| p.contains("Two crabbers rowed Ede out"));
    let first = pages(&mut c);
    assert!(told(&first[..2]), "{first:?}");
    drop(c);

    // Who got ashore on the dark night, the stars for it, and is there news?
    for (lit, stars, news) in [
        (1, 0, false),
        (0b10011, 1, false),
        (0b11010, 1, true),
        (0, 2, false),
    ] {
        let mut save = Save::at_night(5);
        let at = |name| (offset(name) - offset("sv_turn")) / 4 + 4;
        save.set_word(at("sv_lit"), lit);
        save.set_word(at("sv_stars"), stars);
        let mut c = t.menu(Some(&save.image()));
        tap(&mut c, emu::A);
        idle(&mut c, 60);
        assert_eq!(field(&c, "scene"), scene("BRIEF"));
        assert_eq!(told(&pages(&mut c)), news, "{lit:b} {stars}");
    }
}

type Check = (&'static str, fn(&Table));

fn main() -> ExitCode {
    let all: [Check; 21] = [
        ("somebody_lit_the_lamp", somebody_lit_the_lamp),
        ("a_watch_put_away_goes_on", a_watch_put_away_goes_on),
        ("nobody_is_stuck_on_a_night", nobody_is_stuck_on_a_night),
        (
            "the_clock_waits_while_she_lies_still",
            the_clock_waits_while_she_lies_still,
        ),
        (
            "whoever_belongs_at_a_berth_lands_after_a_cancel",
            whoever_belongs_at_a_berth_lands_after_a_cancel,
        ),
        (
            "a_menu_opens_over_a_box_and_gives_it_back",
            a_menu_opens_over_a_box_and_gives_it_back,
        ),
        (
            "every_claim_on_the_radio_is_true",
            every_claim_on_the_radio_is_true,
        ),
        ("cold_boot_to_ending", cold_boot_to_ending),
        ("a_wrong_chart_is_caught", a_wrong_chart_is_caught),
        ("an_open_water_shift", an_open_water_shift),
        ("a_pick_from_the_list_is_kept", a_pick_from_the_list_is_kept),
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
