//! Drive the finished cartridge in a full emulator core.

use super::layout::{MODES, SCENES, index, offset};
use super::nights::{Act, campaign as campaign_nights, solve};
use super::rules::{AT, Harbor, Night, Order, PLACES, Seat};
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

/// What a full play-through saw.
#[derive(Default, Debug)]
pub struct Tour {
    pub stars: Vec<u32>,
    pub points: Vec<u32>,
    pub best: Vec<u16>,
    pub minutes: u64,
    pub frames: u64,
    pub late: u32,
    pub busy: u32,
    pub ended: bool,
}

/// Plays the finished image with a controller, from what the screen's own state
/// says and a list of orders found beforehand by the solver. After every harbor
/// minute the cartridge is compared with the Rust rules.
pub struct Player<'a> {
    pub core: Core,
    /// Called once a frame, for pictures and sound.
    pub watch: Box<dyn FnMut(&mut Core) + 'a>,
    /// Every pad sample, so that the whole run can be replayed without reading
    /// any state.
    pub pads: Vec<u16>,
}

const LIMIT: u64 = 200_000;

impl Player<'_> {
    pub fn step(&mut self, pad: u16) {
        self.pads.push(pad);
        self.core.frame(pad);
        (self.watch)(&mut self.core);
    }

    fn get(&self, name: &str) -> u32 {
        field(&self.core, name)
    }

    pub fn tap(&mut self, pad: u16) {
        for p in [pad, pad, pad, 0, 0] {
            self.step(p);
        }
    }

    fn wait_for(&mut self, name: &str, value: u32, pad: u16) -> Result<(), String> {
        for i in 0..4000 {
            let there = self.get(name) == value;
            if there && self.get("fade_dir") == 0 {
                return Ok(());
            }
            self.step(if i % 24 < 3 && !there { pad } else { 0 });
        }
        Err(format!(
            "{name} never became {value}, it is {}",
            self.get(name)
        ))
    }

    /// From a cold boot to the first briefing.
    pub fn begin(&mut self) -> Result<(), String> {
        for _ in 0..140 {
            self.step(0);
        }
        self.tap(emu::START);
        for _ in 0..20 {
            self.step(0);
        }
        // A new player is asked about the screen and the pace first.
        while self.get("page") > 3 {
            self.tap(emu::A);
        }
        self.tap(emu::A);
        self.wait_for("scene", index(&SCENES, "BRIEF"), 0)
    }

    /// Point at a berth with the direction keys.
    fn point(&mut self, near: &[[u8; 4]], to: u32) {
        let from = self.get("cursor") as usize;
        let mut way = vec![None; near.len()];
        let mut queue = std::collections::VecDeque::from([from]);
        while let Some(a) = queue.pop_front() {
            for (d, b) in near[a].iter().enumerate() {
                let b = *b as usize;
                if b != from && way[b].is_none() {
                    way[b] = Some((a, d));
                    queue.push_back(b);
                }
            }
        }
        let mut keys = Vec::new();
        let mut at = to as usize;
        while at != from {
            let (a, d) = way[at].expect("every berth can be reached");
            keys.push([emu::UP, emu::DOWN, emu::LEFT, emu::RIGHT][d]);
            at = a;
        }
        for k in keys.into_iter().rev() {
            self.tap(k);
        }
    }

    fn compare(&self, h: &Harbor) -> Result<(), String> {
        let seat = |s: &Seat| match s {
            Seat::Unseen => 0,
            Seat::Waiting => 1,
            Seat::Aboard => 2,
            Seat::Done => 3,
        };
        let mut want = vec![
            ("now", u32::from(h.now)),
            ("node", h.node.into()),
            ("left", h.left.into()),
            ("dest", h.dest.into()),
            ("points", h.points.into()),
        ];
        if h.left > 0 {
            want.push(("next", h.next.into()));
        }
        for (name, v) in want {
            if self.get(name) != v {
                return Err(format!(
                    "minute {}: {name} is {} on the cartridge and {v} in the rules",
                    h.now,
                    self.get(name)
                ));
            }
        }
        for (i, s) in h.seats.iter().enumerate() {
            let got = self.core.word(offset("seats") + i * 4);
            if got != seat(s) {
                return Err(format!("minute {}: passenger {i} is {got}", h.now));
            }
        }
        Ok(())
    }

    /// Give one order through the slip and say yes to the plan.
    fn order(&mut self, near: &[[u8; 4]], o: Order) -> Result<(), String> {
        self.point(near, o.place.into());
        // A message on the panel takes the first press.
        self.wait_for("toast", 0, emu::A)?;
        self.step(0);
        self.step(0);
        self.tap(emu::A);
        for (name, v, next) in [
            ("a_serve", o.serve, emu::DOWN),
            ("a_unless", o.unless, emu::A),
        ] {
            for _ in 0..8 {
                if self.get(name) != u32::from(v) {
                    self.tap(emu::RIGHT);
                }
            }
            self.tap(next);
        }
        self.wait_for("mode", index(&MODES, "PLAN"), 0)
            .map_err(|e| format!("{o:?} at minute {}: {e}", self.get("now")))?;
        // Hear the plan out, then accept it.
        for _ in 0..90 {
            self.step(0);
        }
        self.wait_for("mode", index(&MODES, "ROAM"), emu::A)
    }

    /// Play the night on screen with a list of orders.
    pub fn night(&mut self, night: &Night, orders: &[(u16, Act)]) -> Result<u64, String> {
        let near = near_table();
        let mut h = Harbor::new(night);
        let mut orders = orders.iter().peekable();
        let start = self.core.frames;
        self.wait_for("scene", index(&SCENES, "PLAY"), emu::A)?;
        loop {
            if self.core.frames - start > LIMIT {
                return Err("the night never ended".into());
            }
            if self.get("scene") != index(&SCENES, "PLAY") {
                return Ok(self.core.frames - start);
            }
            let mode = self.get("mode");
            while self.get("now") > u32::from(h.now) {
                h.tick();
                if self.get("now") == u32::from(h.now) {
                    self.compare(&h)?;
                }
            }
            if mode == index(&MODES, "TOLD") {
                self.tap(emu::A);
                continue;
            }
            if mode == index(&MODES, "ASK") {
                // Somebody could get off here. The list says who does.
                let who = self.get("ask_who") as u8;
                let yes = matches!(orders.peek(), Some((at, Act::LetOff(i))) if *at == h.now && *i == who);
                if yes {
                    self.tap(emu::DOWN);
                    orders.next();
                }
                self.tap(emu::A);
                h.answer(who, yes);
                continue;
            }
            let heard = self.get("ev_in") == self.get("ev_out");
            if mode != index(&MODES, "ROAM") || !heard {
                self.step(0);
                continue;
            }
            // Lying still, the clock only runs while R is held.
            let still = h.left == 0 || h.next == h.node;
            match orders.peek() {
                Some((at, act)) if *at <= h.now => {
                    let Act::Give(o) = act else {
                        return Err(format!("nobody was asked at minute {at}"));
                    };
                    if *at < h.now {
                        return Err(format!("missed the order for minute {at} at {}", h.now));
                    }
                    self.order(&near, *o)?;
                    let given = self.get("a_time");
                    if given != u32::from(h.start().1) {
                        return Err(format!("order for minute {at} went out at {given}"));
                    }
                    h.send(*o);
                    orders.next();
                }
                // Get the pointer ready, and let empty time run fast.
                Some((at, Act::Give(o)))
                    if self.get("cursor") != u32::from(o.place) && h.now + 3 < *at =>
                {
                    self.point(&near, o.place.into());
                }
                Some((at, _)) => self.step(if still || h.now + 8 < *at { emu::R } else { 0 }),
                None => self.step(emu::R),
            }
        }
    }
}

/// Which berth each direction key reaches: up, down, left, right.
pub fn near_table() -> Vec<[u8; 4]> {
    (0..PLACES)
        .map(|a| {
            [(0, -1), (0, 1), (-1, 0), (1, 0)].map(|(ux, uy): (i32, i32)| {
                (0..PLACES)
                    .filter(|b| *b != a)
                    .filter_map(|b| {
                        let dx = i32::from(AT[b].0) - i32::from(AT[a].0);
                        let dy = i32::from(AT[b].1) - i32::from(AT[a].1);
                        let along = dx * ux + dy * uy;
                        let across = (dx * uy).abs() + (dy * ux).abs();
                        (along > 6 && across < along * 3).then_some((along + across * 2, b))
                    })
                    .min()
                    .map_or(a, |v| v.1) as u8
            })
        })
        .collect()
}

/// Play the whole campaign from cold boot to the end of the credits.
pub fn campaign(p: &mut Player) -> Result<Tour, String> {
    let mut tour = Tour::default();
    p.begin()?;
    for (i, shift) in campaign_nights().iter().enumerate() {
        let (best, orders) = solve(&shift.night, 200);
        let name = |e: String| format!("night {} ({}): {e}", i + 1, shift.title);
        tour.minutes += p.night(&shift.night, &orders).map_err(name)?;
        tour.best.push(best);
        p.wait_for("scene", index(&SCENES, "RESULT"), 0)
            .map_err(name)?;
        for _ in 0..140 {
            p.step(0);
        }
        tour.points.push(p.get("points"));
        tour.stars.push(p.get("leg"));
        let next = if i == 7 { "ENDING" } else { "BRIEF" };
        p.wait_for("scene", index(&SCENES, next), emu::A)
            .map_err(name)?;
    }
    for _ in 0..900 {
        p.step(0);
    }
    p.wait_for("scene", index(&SCENES, "TITLE"), emu::A)?;
    tour.ended = true;
    tour.frames = p.core.frames;
    tour.late = p.get("late");
    tour.busy = p.get("busy");
    Ok(tour)
}
