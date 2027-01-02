//! Runs the cartridge's own crew agent and harbor clock, one routine at a time,
//! on an ARM7TDMI model, against the Rust reference.

#[path = "support/game.rs"]
mod support;

use std::collections::BTreeSet;

use armv4t_emu::{Cpu, Memory, Mode, reg};
use ferry::game::echo;
use ferry::game::habits::{self, Next};
use ferry::game::layout::offset;
use ferry::game::nights::{
    ANY, Act, EBBING, ECHO_AT, campaign, courses, echo_bytes, land_most, marks, open_water, replay,
    solve, solve_by_the_card, streams, table, the_most, thing, worth_a_choice,
};
use ferry::game::rules::*;
use ferry::game::says::{Mate, Past, SAYS, Speech};
use ferry::game::text::{LINES, PLACES as PLACES_TEXT, line_at};
use support::{Cart, Dice, cart, wild_night, words};

const BACK: u32 = 0x0800_0000 - 4;
const SPARE: u32 = 0x0203_0000;

struct Bus<'a> {
    cart: &'a Cart,
    iwram: Vec<u8>,
    ewram: Vec<u8>,
    sram: Vec<u8>,
    /// Every byte written to the save, in order.
    saved: Vec<(u32, u8)>,
}

impl Memory for Bus<'_> {
    fn r8(&mut self, a: u32) -> u8 {
        match a >> 24 {
            2 => self.ewram[(a & 0x3ffff) as usize],
            3 => self.iwram[(a & 0x7fff) as usize],
            8 => self.cart.rom[(a & 0x1ff_ffff) as usize],
            0xe => self.sram[(a & 0x7fff) as usize],
            _ => panic!("read from {a:08x}"),
        }
    }
    fn r16(&mut self, a: u32) -> u16 {
        u16::from(self.r8(a)) | u16::from(self.r8(a + 1)) << 8
    }
    fn r32(&mut self, a: u32) -> u32 {
        u32::from(self.r16(a)) | u32::from(self.r16(a + 2)) << 16
    }
    fn w8(&mut self, a: u32, v: u8) {
        match a >> 24 {
            2 => self.ewram[(a & 0x3ffff) as usize] = v,
            3 => self.iwram[(a & 0x7fff) as usize] = v,
            4 => {}
            0xe => {
                self.sram[(a & 0x7fff) as usize] = v;
                self.saved.push((a & 0x7fff, v));
            }
            _ => panic!("the crew agent wrote to {a:08x}"),
        }
    }
    fn w16(&mut self, a: u32, v: u16) {
        self.w8(a, v as u8);
        self.w8(a + 1, (v >> 8) as u8);
    }
    fn w32(&mut self, a: u32, v: u32) {
        self.w16(a, v as u16);
        self.w16(a + 2, (v >> 16) as u16);
    }
}

struct Arm<'a> {
    cpu: Cpu,
    bus: Bus<'a>,
    steps: u32,
}

impl Arm<'_> {
    fn new() -> Arm<'static> {
        let cart = cart();
        let (from, size) = (
            (cart.at("__iwram_load") & 0x1ff_ffff) as usize,
            (cart.at("__iwram_code_end") - cart.at("__iwram_start")) as usize,
        );
        let mut iwram = vec![0; 0x8000];
        iwram[..size].copy_from_slice(&cart.rom[from..from + size]);
        Arm {
            cpu: Cpu::new(),
            bus: Bus {
                cart,
                iwram,
                ewram: vec![0; 0x40000],
                sram: vec![0xff; 0x8000],
                saved: Vec::new(),
            },
            steps: 0,
        }
    }

    fn call(&mut self, name: &str) -> u32 {
        let c = &mut self.cpu;
        c.reg_set(Mode::User, reg::CPSR, 0x1f);
        c.reg_set(Mode::User, reg::SP, 0x0300_7f00);
        c.reg_set(Mode::User, reg::LR, BACK);
        c.reg_set(Mode::User, 11, 0x0200_0000);
        c.reg_set(Mode::User, reg::PC, self.bus.cart.at(name));
        self.steps = 0;
        while self.cpu.reg_get(Mode::User, reg::PC) != BACK {
            assert!(self.cpu.step(&mut self.bus), "{name} stopped");
            self.steps += 1;
            assert!(self.steps < 400_000, "{name} never came back");
        }
        assert_eq!(self.cpu.reg_get(Mode::User, reg::SP), 0x0300_7f00);
        self.cpu.reg_get(Mode::User, 0)
    }

    fn get(&mut self, name: &str) -> u32 {
        self.bus.r32(0x0200_0000 + offset(name) as u32)
    }

    fn set(&mut self, name: &str, v: u32) {
        self.bus.w32(0x0200_0000 + offset(name) as u32, v);
    }

    fn night(&mut self, n: &Night) {
        for (i, b) in table(n, |i| [i as u16; 3]).into_iter().enumerate() {
            self.bus.w8(SPARE + i as u32, b);
        }
        for (i, b) in echo_bytes(n).into_iter().enumerate() {
            self.bus.w8(SPARE + (ECHO_AT + i) as u32, b);
        }
        self.set("open", n.open.into());
        self.set("sv_pace", 1 + u32::from(n.spare > 0));
        self.set("night", SPARE);
    }

    fn words(&mut self, name: &str) -> Vec<u32> {
        let at = 0x0200_0000 + offset(name) as u32;
        (0..MAX_REQUESTS as u32)
            .map(|i| self.bus.r32(at + i * 4))
            .collect()
    }

    fn give(&mut self, o: Order) {
        self.set("a_place", o.place.into());
        self.set("a_serve", o.serve.into());
        self.set("a_unless", o.unless.into());
    }

    fn call_with(&mut self, name: &str, args: &[u32]) -> u32 {
        for (i, v) in args.iter().enumerate() {
            self.cpu.reg_set(Mode::User, i as u8, *v);
        }
        self.call(name)
    }

    fn ask(&mut self, h: &Harbor, start: u8, t: u16, o: Order) {
        for (name, v) in [
            ("now", h.now),
            ("relit", h.relit.into()),
            ("nreq", h.night.requests.len() as u16),
            ("node", h.node.into()),
            ("docked", h.docked.into()),
            ("ships", h.ships.into()),
            ("a_start", start.into()),
            ("a_time", t),
        ] {
            self.set(name, v.into());
        }
        self.give(o);
        for (i, s) in h.seats.iter().enumerate() {
            let at = 0x0200_0000 + (offset("seats") + i * 4) as u32;
            self.bus.w32(at, *s as u32);
            let at = 0x0200_0000 + (offset("dues") + i * 4) as u32;
            self.bus.w32(at, h.dues[i].into());
        }
    }

    fn plan(&mut self) -> Plan {
        Plan {
            verdict: self.get("p_verdict") as u8,
            place: self.get("p_place") as u8,
            other: self.get("p_other") as u8,
            cause: self.get("p_cause") as u8,
            eta: self.get("p_eta") as u16,
            wait: self.get("p_wait") as u16,
        }
    }

    fn put_plan(&mut self, p: Plan) {
        self.set("p_verdict", p.verdict.into());
        self.set("p_place", p.place.into());
        self.set("p_other", p.other.into());
        self.set("p_cause", p.cause.into());
        self.set("p_eta", p.eta.into());
        self.set("p_wait", p.wait.into());
    }

    /// The words in the panel, or nothing if the last routine said nothing.
    fn said(&mut self) -> Option<String> {
        let at = self.bus.cart.at("words_buf");
        let bytes: Vec<u8> = (at..)
            .map(|a| self.bus.r8(a))
            .take_while(|b| *b != 0)
            .collect();
        self.bus.w8(at, 0);
        let words = String::from_utf8(bytes).expect("plain words");
        (!words.is_empty()).then(|| words.replace('\n', " "))
    }

    /// The words of the last `n` lines in the log, as messages.
    fn log(&mut self, n: u32) -> Vec<(usize, [u32; 3])> {
        let (end, at) = (self.get("log_n"), 0x0200_0000 + offset("log") as u32);
        (end - n..end)
            .map(|i| {
                let w = |k: u32| at + (i % 32) * 16 + k * 4;
                let args = [1, 2, 3].map(|k| self.bus.r32(w(k)));
                (self.bus.r32(w(0)) as usize, args)
            })
            .collect()
    }
}

/// The nights in these tests give passenger `i` message `i` for a name.
fn message(i: usize) -> &'static str {
    PLACES_TEXT
        .get(i)
        .copied()
        .unwrap_or_else(|| line_at(i - PLACES))
}

fn any_order(d: &mut Dice) -> Order {
    Order {
        place: d.byte(PLACES),
        serve: if d.roll(8) == 0 { NOBODY } else { d.byte(10) },
        unless: d.byte(4),
    }
}

/// Most orders are for somebody the voyage could serve.
fn fair_order(d: &mut Dice, h: &Harbor) -> Order {
    let mut o = any_order(d);
    if d.roll(8) != 0 {
        o.serve = h.serve_for(o.place);
        for _ in 0..d.roll(3) {
            o.serve = h.next_serve(o.place, o.serve, false);
        }
    }
    o
}

/// Some moment in some night, with somewhere to start from.
fn moment<'a>(d: &mut Dice, n: &'a Night) -> (Harbor<'a>, u8, u16) {
    let mut h = Harbor::new(n);
    h.now = d.roll(300) as u16;
    h.relit = d.roll(4) == 0;
    h.ships = n.taken[h.now as usize];
    h.node = d.byte(PLACES);
    h.docked = d.roll(2) == 0;
    // Most have somebody to speak for.
    for s in h.seats.iter_mut().take(n.requests.len()) {
        *s = [Seat::Unseen, Seat::Waiting, Seat::Aboard, Seat::Done][d.roll(4) as usize];
    }
    if h.docked && d.roll(2) == 0 {
        let (node, now) = (h.node, h.now);
        return (h, node, now);
    }
    let t = h.now + d.roll(30) as u16;
    (h, d.byte(NODES), t)
}

#[test]
fn the_cartridge_and_the_reference_propose_the_same_plans() {
    let mut d = Dice(0x1931);
    let mut arm = Arm::new();
    let (mut verdicts, mut causes, mut worst) = ([0; 4], [0; 7], 0);
    let authored = campaign();
    for round in 0..150 {
        let wild = wild_night(&mut d);
        let night = authored.get(round).map_or(&wild, |s| &s.night);
        arm.night(night);
        for _ in 0..40 {
            let (h, start, t) = moment(&mut d, night);
            let o = fair_order(&mut d, &h);
            let want = h.propose(start, t, o);
            arm.ask(&h, start, t, o);
            arm.call("crew_ask");
            worst = worst.max(arm.steps);
            assert_eq!(arm.plan(), want, "{o:?} from {start} at {}, {t}", h.now);
            verdicts[want.verdict as usize] += 1;
            causes[want.cause as usize] += 1;
        }
    }
    println!("plans by verdict {verdicts:?}, by cause {causes:?}, longest {worst} instructions");
    assert!(verdicts.iter().all(|n| *n > 50), "{verdicts:?}");
    assert!(causes.iter().all(|n| *n > 50), "{causes:?}");
}

/// What the harbor allows, stated on its own and not through the policy.
fn legal(h: &Harbor, start: u8, t: u16, o: Order, p: Plan) -> bool {
    let seat = |i: u8| h.seats.get(i as usize).copied().unwrap_or(Seat::Unseen);
    let request = || &h.night.requests[o.serve as usize];
    let aboard = seat(o.serve) == Seat::Aboard;
    let fetch = seat(o.serve) == Seat::Waiting && request().from == o.place;
    let idle = h.seats.iter().enumerate().all(|(i, s)| match s {
        Seat::Aboard => false,
        Seat::Waiting => h.night.requests[i].from != o.place,
        _ => true,
    });
    if !(aboard || fetch || o.serve == NOBODY && idle) {
        return false;
    }
    if h.docked && h.node == o.place && !(aboard && h.lands(request(), o.place, t).is_ok()) {
        return p.verdict == REFUSE && p.cause == HERE;
    }
    let fogged = |q: u8| AT[q as usize].0 >= h.fog();
    let trouble = h.check(start, t, o.place).cause;
    let clear = || h.check(start, t + p.wait, p.place);
    match p.verdict {
        REFUSE => p.cause != CLEAR && p.cause == trouble,
        GO => p.place == o.place && p.wait == 0 && p.cause == CLEAR && clear().cause == CLEAR,
        HOLD => {
            p.place == o.place
                && (1..=90).contains(&p.wait)
                && matches!(p.cause, TIDE | TAKEN)
                && p.cause == trouble
                && clear().cause == CLEAR
                && clear().eta < MINUTES
        }
        DIVERT => {
            p.place < PLACES as u8
                && p.place != o.place
                && p.wait == 0
                && p.cause != CLEAR
                && p.cause == o.unless
                && (trouble == p.cause || p.cause == FOG && trouble == CLEAR && fogged(o.place))
                && !(h.docked && p.place == h.node)
                && !(p.cause == FOG && fogged(p.place))
                && clear().cause == CLEAR
                && clear().eta < MINUTES
                && aboard
                && h.lands(request(), p.place, clear().eta).is_ok()
        }
        _ => false,
    }
}

#[test]
fn no_policy_can_talk_the_harbor_into_an_illegal_plan() {
    let mut d = Dice(77);
    let mut arm = Arm::new();
    let (mut stood, mut fell) = ([0; 4], 0);
    for _ in 0..250 {
        let night = wild_night(&mut d);
        arm.night(&night);
        for _ in 0..40 {
            let (h, start, t) = moment(&mut d, &night);
            let o = fair_order(&mut d, &h);
            // A policy that guesses.
            let guess = Plan {
                verdict: d.byte(5),
                place: match d.roll(6) {
                    0 | 1 => d.byte(256),
                    2 | 3 => o.place,
                    _ => d.byte(PLACES),
                },
                other: if d.roll(2) == 0 { NOWHERE } else { d.byte(9) },
                cause: match d.roll(3) {
                    0 => o.unless,
                    1 => h.check(start, t, o.place).cause,
                    _ => d.byte(6),
                },
                eta: d.roll(400) as u16,
                wait: if d.roll(2) == 0 {
                    0
                } else {
                    d.roll(200) as u16
                },
            };
            // Or one that is nearly right.
            let good = h.propose(start, t, o);
            let guess = match d.roll(8) {
                0 | 1 => guess,
                2 => Plan {
                    verdict: guess.verdict,
                    ..good
                },
                3 => Plan {
                    place: guess.place,
                    ..good
                },
                4 => Plan {
                    cause: guess.cause,
                    ..good
                },
                5 => Plan {
                    wait: guess.wait,
                    ..good
                },
                6 => Plan {
                    other: guess.other,
                    ..good
                },
                _ => Plan {
                    eta: guess.eta,
                    ..good
                },
            };
            arm.ask(&h, start, t, o);
            arm.put_plan(guess);
            let passed = arm.call("crew_validate") == 1;
            let want = legal(&h, start, t, o, guess);
            assert_eq!(passed, want, "{guess:?} for {o:?} from {start} at {t}");
            let after = arm.plan();
            if want {
                stood[guess.verdict as usize] += 1;
                if guess.verdict != REFUSE {
                    let c = h.check(start, t + guess.wait, guess.place);
                    assert_eq!(after.eta, c.eta, "the harbor works out the arrival itself");
                }
                if after.other != NOWHERE {
                    let leave = if guess.cause == CLEAR {
                        o.unless
                    } else {
                        guess.cause
                    };
                    let turn = Plan {
                        verdict: DIVERT,
                        place: after.other,
                        ..Plan::NONE
                    };
                    let c = h.check(start, t, turn.place);
                    let r = &night.requests[o.serve as usize];
                    assert!(
                        c.cause == CLEAR
                            && h.lands(r, turn.place, c.eta).is_ok()
                            && !(leave == FOG && AT[turn.place as usize].0 >= h.fog()),
                        "{after:?} offers a berth that will not do"
                    );
                }
            } else {
                fell += 1;
                assert_eq!(
                    after.verdict, REFUSE,
                    "an illegal plan has to become a refusal"
                );
            }
        }
    }
    println!("guesses that stood, by verdict: {stood:?}. {fell} were refused");
    assert!(stood.iter().all(|n| *n > 20) && fell > 1500, "{stood:?}");
}

#[test]
fn known_bad_plans_are_refused() {
    let nights = campaign();
    let n = &nights[0].night;
    let mut arm = Arm::new();
    arm.night(n);
    let mut h = Harbor::new(n);
    h.seats = [Seat::Unseen; MAX_REQUESTS];
    let o = Order {
        place: FORT,
        serve: NOBODY,
        unless: CLEAR,
    };
    let good = h.propose(QUAY, 0, o);
    assert_eq!(good.verdict, GO);
    let bad = [
        (
            "no leave to turn",
            Plan {
                verdict: DIVERT,
                place: HALT,
                cause: TIDE,
                ..good
            },
        ),
        (
            "a berth that is not on the chart",
            Plan { place: 9, ..good },
        ),
        (
            "another berth under the same order",
            Plan {
                place: HALT,
                ..good
            },
        ),
        (
            "where we already lie",
            Plan {
                place: QUAY,
                ..good
            },
        ),
        (
            "a wait without end",
            Plan {
                verdict: HOLD,
                wait: 5000,
                ..good
            },
        ),
        (
            "a refusal with no reason",
            Plan {
                verdict: REFUSE,
                cause: FOG,
                ..good
            },
        ),
        ("no such verdict", Plan { verdict: 7, ..good }),
    ];
    for (why, plan) in bad {
        arm.ask(&h, QUAY, 0, o);
        arm.put_plan(plan);
        assert_eq!(arm.call("crew_validate"), 0, "{why} was let through");
        assert_eq!(arm.get("p_verdict"), u32::from(REFUSE), "{why}");
    }
    arm.ask(&h, QUAY, 0, o);
    arm.put_plan(good);
    assert_eq!(arm.call("crew_validate"), 1, "the good plan has to stand");
}

/// Where the cartridge keeps the event the reference has just raised.
fn event_word(e: Event) -> u32 {
    let (kind, a, b) = match e {
        Event::Calls(a) => (1, a.into(), 0),
        Event::Boards(a) => (2, a.into(), 0),
        Event::Lands(a, p) => (3, a.into(), p),
        Event::Diverts(a, c) => (4, a.into(), c),
        Event::Holds(t) => (5, u32::from(t), 0),
        Event::Stops(c) => (6, c.into(), 0),
        Event::Docks(a) => (7, a.into(), 0),
        Event::Relit(dark) => (8, dark.into(), 0),
        Event::Stays(a, c) => (9, a.into(), c),
        Event::Full(a) => (10, a.into(), 0),
        Event::Dark => (11, 0, 0),
        Event::LastCall => (12, 0, 0),
        Event::Asks(a) => (13, a.into(), 0),
        Event::Slips(sooner) => (14, sooner.into(), 0),
        Event::Reopens(a) => (15, a.into(), 0),
        Event::Comes(a) => (16, a.into(), 0),
        Event::Frees(a) => (17, a.into(), 0),
        Event::Muses => (18, 0, 0),
    };
    kind | a << 8 | u32::from(b) << 16
}

/// The same watch on the cartridge and in the reference, side by side. Without
/// the cartridge it is only a rehearsal, to see what would happen.
struct Pair<'n> {
    arm: Option<Arm<'static>>,
    h: Harbor<'n>,
    mate: Mate,
    heard: usize,
    kinds: [u32; 19],
    said: u32,
    worst: (u32, &'static str),
}

impl Pair<'_> {
    fn run(&mut self, name: &'static str, args: &[u32]) {
        if let Some(arm) = &mut self.arm {
            arm.call_with(name, args);
            self.worst = self.worst.max((arm.steps, name));
        }
    }

    fn same_state(&mut self) {
        let h = &self.h;
        let Some(arm) = &mut self.arm else {
            return;
        };
        for (name, v) in [
            ("now", h.now),
            ("node", h.node.into()),
            ("left", h.left),
            ("dest", h.dest.into()),
            ("hold", h.hold),
            ("eta", h.eta),
            ("points", h.points),
            ("relit", h.relit.into()),
            ("ships", h.ships.into()),
            ("docked", h.docked.into()),
            ("asks", h.asks),
            ("tardy", h.tardy),
            ("second", h.second),
            ("turned", h.turned.into()),
            ("quiet", h.quiet),
        ] {
            assert_eq!(arm.get(name), u32::from(v), "{name} at minute {}", h.now);
        }
        let seats: Vec<u32> = h.seats.iter().map(|s| *s as u32).collect();
        assert_eq!(arm.words("seats"), seats, "minute {}", h.now);
        let dues: Vec<u32> = h.dues.iter().map(|d| u32::from(*d)).collect();
        assert_eq!(arm.words("dues"), dues, "minute {}", h.now);
        assert_eq!(arm.get("wary"), self.mate.wary.into(), "minute {}", h.now);
        let asked: Vec<u32> = h.asked.iter().map(|a| u32::from(*a)).collect();
        assert_eq!(arm.words("asked"), asked, "minute {}", h.now);
    }

    fn same_words(&mut self, want: Option<Speech>, about: &str) {
        let Some(arm) = &mut self.arm else {
            return;
        };
        let got = arm.said();
        self.said += u32::from(got.is_some());
        let want = want
            .map(|s| words(&s, &|i| message(i as usize).into()))
            .filter(|w| !w.is_empty());
        assert_eq!(got, want, "{about} at minute {}", self.h.now);
    }

    /// Hear the radio out on both sides.
    fn news(&mut self) {
        self.same_state();
        let events = std::mem::take(&mut self.h.events);
        for (i, e) in events.iter().enumerate() {
            let word = event_word(*e);
            if let Some(arm) = &mut self.arm {
                let at = 0x0200_0000 + (offset("ev") + self.heard % 32 * 4) as u32;
                let got = arm.bus.r32(at);
                assert_eq!(got, word, "{e:?} at minute {}", self.h.now);
            }
            self.heard += 1;
            self.kinds[(word & 255) as usize] += 1;
            self.run("radio", &[]);
            let want = self.mate.tells(&self.h, *e, i + 1 == events.len());
            self.same_words(want, &format!("{e:?}"));
        }
        if let Some(arm) = &mut self.arm {
            assert_eq!(arm.get("ev_in") as usize, self.heard);
        }
    }

    fn order(&mut self, o: Order, yes: bool) {
        if let Some(arm) = &mut self.arm {
            arm.give(o);
        }
        for name in ["ask_from_here", "crew_ask", "draw_path", "plan_facts"] {
            self.run(name, &[]);
        }
        let plan = self.h.ask(o);
        let (told, log) = self.mate.answers(&self.h);
        self.run("log_way", &[]);
        self.run("log_book", &[]);
        if let Some(arm) = &mut self.arm {
            assert_eq!(arm.plan(), plan, "{o:?} at minute {}", self.h.now);
            for (l, (id, args)) in log.iter().zip(arm.log(2)) {
                let line = SAYS[id - PLACES - LINES.len() - echo::words().count()];
                assert_eq!(line.name, l.lines[0].name, "{o:?} at minute {}", self.h.now);
                assert_eq!(args.map(|a| a as u16)[..], l.args.map(|a| a as u16)[..3]);
            }
            arm.said();
        }
        self.run("say_plan", &[]);
        self.same_words(Some(told), &format!("{o:?} {plan:?}"));
        if yes && plan.verdict != REFUSE {
            self.run("accept_plan", &[]);
            self.h.send(o);
            self.news();
        }
    }

    /// A whole watch. Every choice comes from the dice and the reference.
    fn watch(&mut self, d: &mut Dice) {
        let night = self.h.night;
        let (slack, leave) = (4 + d.roll(20), d.roll(3) != 0);
        self.news();
        loop {
            while self.h.asks != 0 {
                let (i, yes) = (self.h.asks.trailing_zeros() as u8, d.roll(2) == 0);
                self.run("harbor_answer", &[i.into(), yes.into()]);
                self.h.answer(i, yes);
                self.news();
            }
            if d.roll(slack) == 0 {
                let o = fair_order(d, &self.h);
                // Aim at somebody now and then, or nothing is ever carried.
                let i = d.roll(night.requests.len() as u32) as usize;
                let r = &night.requests[i];
                let to = match self.h.seats[i] {
                    Seat::Aboard => Some(r.to),
                    Seat::Waiting => Some(r.from),
                    _ => None,
                };
                let o = match to {
                    Some(place) if d.roll(4) != 0 => Order {
                        place,
                        serve: i as u8,
                        unless: if leave { 1 + d.byte(3) } else { o.unless },
                    },
                    _ => o,
                };
                self.order(o, d.roll(6) != 0);
            } else if self.h.dest != NOWHERE && d.roll(60) == 0 {
                self.run("harbor_cancel", &[]);
                self.h.cancel();
                if let Some(arm) = &mut self.arm {
                    arm.said();
                }
                self.run("say_halt", &[]);
                let want = self.mate.halts(&self.h);
                self.same_words(Some(want), "called off");
            }
            if d.roll(12) == 0 {
                let place = d.byte(PLACES);
                self.run("say_berth", &[place.into()]);
                let want = self.mate.berth(&self.h, place);
                self.same_words(want, "a card");
            }
            let go_on = self.h.tick();
            self.run("harbor_tick", &[]);
            if let Some(arm) = &mut self.arm {
                let over = arm.get("over") == 1;
                assert_eq!(over, !go_on, "minute {}", self.h.now);
            }
            self.news();
            if !go_on {
                return;
            }
        }
    }
}

/// Any mix of how the last trip went for the people of open water.
fn some_past(seed: u32) -> Past {
    let mut d = Dice(seed * 31 + 1);
    [0; 2]
        .map(|_: u32| (0..8).fold(0, |w, i| w | (d.roll(5) | d.roll(2) << 3) << (i * 4)))
        .map(|w| {
            // Nothing is remembered of a trip that never was.
            (0..8).fold(0, |v, i| {
                let n = w >> (i * 4) & 15;
                v | if n == 8 { 0 } else { n } << (i * 4)
            })
        })
}

#[test]
fn the_cartridge_and_the_reference_live_the_same_nights() {
    let mut authored: Vec<Night> = campaign().into_iter().map(|s| s.night).collect();
    authored.extend(open_water().into_iter().map(|s| s.night));
    let (mut landed, mut kinds, mut said, mut worst) = (0, [0; 19], 0, (0, ""));
    let (mut lived, mut rehearsed) = (0, 0);
    for seed in 1..60_000 {
        let few = (1..19).any(|k| kinds[k] < 4);
        if seed > 70 && !few {
            break;
        }
        let mut d = Dice((seed * 7919) | 1);
        let wild = wild_night(&mut d);
        let night = authored.get(seed as usize / 2).filter(|_| seed % 2 == 0);
        let night = night.unwrap_or(&wild);
        // In open water they remember the last time. No way it went is 5 or more.
        let past = if night.open { some_past(seed) } else { [0; 2] };
        let pair = |arm| Pair {
            arm,
            h: Harbor::new(night),
            mate: Mate {
                past,
                ..Mate::default()
            },
            heard: 0,
            kinds: [0; 19],
            said: 0,
            worst: (0, ""),
        };
        // Look for the rare things first, and live those nights too.
        let mut p = pair(None);
        p.watch(&mut Dice(d.0));
        rehearsed += 1;
        if seed > 70 && !(1..19).any(|k| kinds[k] < 4 && p.kinds[k] > 0) {
            continue;
        }
        let mut arm = Arm::new();
        arm.night(night);
        arm.set("now", 99);
        let kept = if night.open { past } else { [0x4321_4321; 2] };
        let at = 0x0200_0000 + offset("sv_past") as u32;
        (0..2).for_each(|i| arm.bus.w32(at + i * 4, kept[i as usize]));
        arm.call("harbor_reset");
        p = pair(Some(arm));
        p.watch(&mut d);
        lived += 1;
        landed += p.h.seats.iter().filter(|s| **s == Seat::Done).count();
        said += p.said;
        worst = worst.max(p.worst);
        for (k, n) in kinds.iter_mut().zip(p.kinds) {
            *k += n;
        }
    }
    println!(
        "{lived} nights of {rehearsed}, {landed} landed, {said} speeches word for word, events by kind {kinds:?}, longest {worst:?}"
    );
    assert!(kinds[1..].iter().all(|n| *n > 3), "{kinds:?}");
    assert!(landed > 60, "only {landed} were ever landed");
}

/// One minute from any state at all. Some turns of a voyage come once in a
/// hundred thousand watches, so they are set up here instead of waited for.
#[test]
fn any_minute_ends_the_same_on_the_cartridge() {
    let mut d = Dice(0x1932);
    let (mut rare, mut run) = ([0; 2], 0);
    for round in 0..40_000u32 {
        let night = wild_night(&mut d);
        let (mut h, _, _) = moment(&mut d, &night);
        h.order = fair_order(&mut d, &h);
        if d.roll(2) == 0 {
            (h.node, h.docked) = (d.byte(NODES), false);
        }
        h.next = h.node;
        h.left = d.roll(3) as u16;
        h.dest = match d.roll(3) {
            0 => d.byte(PLACES),
            _ => h.order.place,
        };
        h.eta = h.now + d.roll(60) as u16;
        h.events.clear();
        let before = h.clone();
        h.tick();
        // She comes alongside on the way, before she waits or gives up.
        let off =
            h.dest != NOWHERE && h.node != before.dest && h.left == 0 && h.docked != before.docked;
        // The berth she turned for is open, but not to them any more.
        let shut = before.dest != before.order.place
            && h.node != before.dest
            && h.check(before.node, h.now, before.dest).cause == CLEAR
            && h.events
                .iter()
                .any(|e| matches!(e, Event::Diverts(..) | Event::Holds(_) | Event::Stops(_)));
        let known = [off, shut];
        if round % 50 != 0 && !(0..2).any(|i| known[i] && rare[i] < 40) {
            continue;
        }
        (0..2).for_each(|i| rare[i] += u32::from(known[i]));
        run += 1;
        let mut arm = Arm::new();
        arm.night(&night);
        arm.ask(&before, before.node, before.now, before.order);
        for (name, v) in [
            ("next", before.next.into()),
            ("left", before.left),
            ("lit", before.lamp().into()),
            ("dest", before.dest.into()),
            ("eta", before.eta),
            ("quiet", before.quiet),
            ("o_place", before.order.place.into()),
            ("o_serve", before.order.serve.into()),
            ("o_unless", before.order.unless.into()),
        ] {
            arm.set(name, v.into());
        }
        arm.call("harbor_tick");
        let mut p = Pair {
            arm: Some(arm),
            h,
            mate: Mate::default(),
            heard: 0,
            kinds: [0; 19],
            said: 0,
            worst: (0, ""),
        };
        p.same_state();
        for (i, e) in p.h.events.iter().enumerate() {
            let at = 0x0200_0000 + ((offset("ev") + i * 4) as u32);
            let got = p.arm.as_mut().expect("the cartridge").bus.r32(at);
            assert_eq!(got, event_word(*e), "{e:?} after {:?}", before.order);
        }
    }
    println!(
        "{run} minutes; alongside on the way {}, shut to them {}",
        rare[0], rare[1]
    );
    assert!(rare.iter().all(|n| *n >= 20), "{rare:?}");
}

#[test]
fn the_slip_offers_everybody_the_voyage_could_serve() {
    let mut d = Dice(7);
    let mut arm = Arm::new();
    let (mut people, mut nobody) = (0, 0);
    for _ in 0..120 {
        let night = wild_night(&mut d);
        arm.night(&night);
        for _ in 0..30 {
            let (h, start, t) = moment(&mut d, &night);
            let o = any_order(&mut d);
            arm.ask(&h, start, t, o);
            let first = arm.call_with("crew_serve_for", &[o.place.into()]) as u8;
            assert_eq!(first, h.serve_for(o.place), "{o:?}");
            assert!(h.serves(o.place, first), "{o:?} opens on {first}");
            let mut seen = vec![first];
            loop {
                let last = seen[seen.len() - 1];
                let args = [o.place.into(), last.into(), 1];
                let next = arm.call_with("crew_next_serve", &args) as u8;
                assert_eq!(next, h.next_serve(o.place, last, false));
                let args = [o.place.into(), next.into(), 9];
                assert_eq!(arm.call_with("crew_next_serve", &args) as u8, last);
                if next == first {
                    break;
                }
                seen.push(next);
            }
            let all = (0..MAX_REQUESTS as u8).filter(|i| h.serves(o.place, *i));
            if first == NOBODY {
                assert_eq!(all.count(), 0);
                nobody += 1;
            } else {
                assert_eq!(all.count(), seen.len());
                people += seen.len();
            }
        }
    }
    println!("{people} people offered, {nobody} slips for nobody");
    assert!(people > 3000 && nobody > 50);
}

/// Whom she serves decides where she goes when the plan breaks, and the
/// exception decides whether she may turn at all.
#[test]
fn the_person_or_the_exception_alone_changes_the_voyage() {
    let (mut by_person, mut by_leave) = ([0; 8], [0; 8]);
    let nights = campaign();
    for (n, s) in nights.iter().enumerate() {
        let mut h = Harbor::new(&s.night);
        h.node = FORT;
        let fares = s.night.requests.len();
        for now in (0..300).step_by(20) {
            h.now = now;
            h.ships = s.night.taken[now as usize] & !(1 << FORT);
            for (a, b) in (0..fares).flat_map(|a| (a + 1..fares).map(move |b| (a, b))) {
                h.seats = [Seat::Unseen; MAX_REQUESTS];
                (h.seats[a], h.seats[b]) = (Seat::Aboard, Seat::Aboard);
                for place in [s.night.requests[a].to, s.night.requests[b].to] {
                    let plan = |serve: usize, unless| {
                        let serve = serve as u8;
                        let p = h.propose(
                            FORT,
                            now,
                            Order {
                                place,
                                serve,
                                unless,
                            },
                        );
                        (p.verdict, p.place, p.wait)
                    };
                    by_person[n] += (1..4).filter(|u| plan(a, *u) != plan(b, *u)).count();
                    by_leave[n] += (1..4).filter(|u| plan(a, *u) != plan(a, 0)).count();
                }
            }
        }
    }
    println!("plans changed on each night, by person {by_person:?}, by exception {by_leave:?}");
    assert!(by_person[1..].iter().filter(|n| **n > 0).count() >= 6);
    assert!(by_leave[1..].iter().filter(|n| **n > 0).count() >= 6);
    // Without trouble, neither may change anything.
    let calm = Night {
        tide: [60; TABLE],
        fog: [NO_FOG; TABLE],
        taken: [0; TABLE],
        flags: [LAMP; TABLE],
        requests: nights[1].night.requests.clone(),
        open: false,
        spare: 0,
    };
    let mut h = Harbor::new(&calm);
    (h.seats[0], h.seats[1]) = (Seat::Aboard, Seat::Aboard);
    let plans: Vec<_> = (0..8)
        .map(|i| {
            let p = h.propose(
                QUAY,
                0,
                Order {
                    place: HALT,
                    serve: i % 2,
                    unless: i / 2,
                },
            );
            (p.verdict, p.place, p.eta)
        })
        .collect();
    assert!(plans.iter().all(|p| *p == plans[0]));
}

#[test]
fn every_night_can_be_won_and_no_habit_wins_the_later_ones() {
    println!("stars by habit, and the good plans, on each night:");
    for (i, s) in campaign().iter().enumerate() {
        let n = i + 1;
        let (best, log) = solve(&s.night, 200);
        let most = s.fares.len() as u16 * 3;
        assert!(best * 5 >= most * 4, "{}: {best} of {most}", s.title);
        let marks = marks(best);
        let [one, two, three] = marks;
        assert!(0 < one && one < two && two < three && three <= best);
        // Everybody who reads the list, and a thumb that never does.
        let points = |blind: bool| {
            let mine = move |h: &habits::Habit| matches!(h.next, Next::Top | Next::Cycle) == blind;
            let all = habits::all().filter(mine);
            all.map(|h| h.play(&s.night).points).collect::<Vec<u16>>()
        };
        let (read, blind) = (points(false), points(true));
        let low = read.iter().min().unwrap();
        let high = read.iter().chain(&blind).max().unwrap();
        let care = habits::careful(&s.night, 40).points;
        let good = courses(&s.night, 200, three).len();
        println!(
            "{n}: best {best} of {most}, {marks:?}, habits {low} to {high}, thumb {}, careful {care}, {good} plans",
            blind.iter().max().unwrap()
        );
        assert!(care >= two, "night {n}: care gets {care}");
        assert!(good >= 4, "night {n} has {good} good plans");
        match n {
            1 => assert!(*low >= two, "the first night is kind"),
            2 => assert!(*low >= one, "the second night is kind"),
            _ => assert!(*high < two, "night {n}: a habit gets {high}"),
        }
        // Give every order of the best plan a wrong exception, one at a time.
        let plan = replay(&s.night, &log).0;
        let worst = (0..log.len())
            .flat_map(|k| ANY.map(|unless| (k, unless)))
            .filter_map(|(k, unless)| {
                let mut log = log.clone();
                let Act::Give(order) = &mut log[k].1 else {
                    return None;
                };
                order.unless = unless;
                Some(replay(&s.night, &log).0.points)
            })
            .min()
            .expect("orders");
        println!("   a wrong exception costs up to {}", plan.points - worst);
    }
    // The nights that are about an exception need it.
    let gain = |n: usize, unless: u8| {
        let night = &campaign()[n - 1].night;
        let with = |e: &[u8]| solve_by_the_card(night, 200, e);
        with(&[CLEAR, unless]) - with(&[CLEAR])
    };
    assert!(gain(3, FOG) > 0);
    assert!(gain(4, TAKEN) > 0);
    assert!(gain(5, FOG) > 0);
    let seven = &campaign()[6].night;
    let [any, none] = [&ANY[..], &[CLEAR]].map(|e| solve_by_the_card(seven, 200, e));
    assert!(any >= none + 2, "night 7 is about leave: {any} and {none}");
}

/// Nobody on the rota is lost before they call. All of them can be on time in
/// one and the same watch, and for each of them it is enough to start when the
/// card goes up, with an empty boat, from Town Quay and from most of the others.
#[test]
fn everybody_can_be_on_time() {
    for (n, s) in campaign().iter().enumerate() {
        let n = n + 1;
        let on_time = |h: &Harbor| {
            let there = h.seats.iter().filter(|s| **s == Seat::Done).count() as u16;
            there * 20 - h.tardy.count_ones() as u16 * 19
        };
        let all = s.fares.len() as u16 * 20;
        let got = the_most(&Harbor::new(&s.night), 200, &on_time).0;
        assert_eq!(got, all, "night {n}: all on time together");
        for (i, f) in s.fares.iter().enumerate() {
            let mut left = Vec::new();
            for node in 0..PLACES as u8 {
                let mut h = Harbor::new(&s.night);
                while h.now < f.request.appears {
                    h.tick();
                }
                for (k, seat) in h.seats.iter_mut().enumerate() {
                    if k != i {
                        *seat = Seat::Done;
                    }
                }
                h.node = node;
                // The lamp is lit by then, if there is a lamp to light.
                h.relit = f.request.appears > 0;
                let mine = |h: &Harbor| u16::from(h.seats[i] == Seat::Done && h.tardy == 0);
                if the_most(&h, 12, &mine).0 == 0 {
                    left.push(PLACES_TEXT[node as usize]);
                }
            }
            let (from, due) = (f.request.appears, f.request.due);
            println!(
                "night {n}: {} {from} to {due}, too late from {left:?}",
                f.name
            );
            let quay = left.contains(&PLACES_TEXT[QUAY as usize]);
            assert!(left.len() < 4 && !quay, "night {n}: {}, {left:?}", f.name);
        }
    }
}

/// The shifts in the cartridge are ones the search would find: a habit gets one
/// star at most, somebody careful gets two, and there is something to weigh.
#[test]
fn open_water_is_worth_a_choice() {
    let shifts = open_water();
    assert_eq!(shifts.len(), 24);
    let mut first = BTreeSet::new();
    for (i, s) in shifts.iter().enumerate() {
        assert!(worth_a_choice(&s.night), "shift {}", i + 1);
        let trips = s.fares[..3].iter().map(|f| [f.request.from, f.request.to]);
        let halt = trips.clone().filter(|t| t.contains(&HALT)).count();
        assert!(halt <= 1, "shift {} opens at Salt Halt", i + 1);
        let things = s.fares[..3].iter().filter(|f| thing(f)).count();
        assert!(things <= 1, "shift {} opens with boxes", i + 1);
        first.extend(trips.take(1));
    }
    assert!(first.len() >= 8, "first trips: {first:?}");
}

/// Whoever calls in open water could be fetched and landed in time from where she
/// is, however the shift has gone so far: the reference is asked to do it, by
/// plain orders, each time. Only fog that comes later may prevent it.
#[test]
fn every_call_in_open_water_can_be_met() {
    let mut d = Dice(0x1934);
    let (mut calls, mut least) = ([0; 2], u16::MAX);
    let mut missed = [0; 2];
    let shifts = open_water();
    for round in 0..400usize {
        let other = {
            let mut n = wild_night(&mut d);
            n.open = true;
            n
        };
        let night = shifts.get(round % 48).map_or(&other, |s| &s.night);
        let mut h = Harbor::new(night);
        loop {
            for e in std::mem::take(&mut h.events) {
                let Event::Calls(i) = e else { continue };
                let r = &night.requests[i as usize];
                let mut go = h.clone();
                // Anybody else aboard is not her business here.
                for (k, s) in go.seats.iter_mut().enumerate() {
                    if k != i as usize && *s != Seat::Done {
                        *s = Seat::Done;
                    }
                }
                go.cancel();
                let mut ordered = [false; 2];
                while go.seats[i as usize] != Seat::Done && go.now < MINUTES {
                    let aboard = go.seats[i as usize] == Seat::Aboard;
                    let place = if aboard { r.to } else { r.from };
                    if go.dest == NOWHERE && go.left == 0 && !ordered[usize::from(aboard)] {
                        ordered[usize::from(aboard)] = true;
                        go.send(Order {
                            place,
                            serve: i,
                            unless: CLEAR,
                        });
                    }
                    if go.seats[i as usize] != Seat::Done {
                        go.tick();
                    }
                }
                let met = go.seats[i as usize] == Seat::Done && go.tardy == h.tardy;
                let ours = round % 48 < 24;
                calls[usize::from(ours)] += 1;
                if met && ours {
                    least = least.min(go.dues[i as usize] - go.now);
                }
                if !met {
                    // Fog that moves in later can still cost her the time.
                    missed[usize::from(ours)] += 1;
                }
            }
            while h.asks != 0 {
                h.answer(h.asks.trailing_zeros() as u8, d.roll(2) == 0);
            }
            if h.dest == NOWHERE && h.left == 0 && d.roll(6) == 0 {
                let o = fair_order(&mut d, &h);
                h.send(o);
            }
            if h.over() || !h.tick() {
                break;
            }
        }
    }
    println!(
        "calls on wild nights and in our shifts {calls:?}, {least} minutes to spare at the least"
    );
    println!(
        "not met: {} on wild nights, {} in our shifts",
        missed[0], missed[1]
    );
    assert!(calls[1] > 700 && missed[1] * 100 <= calls[1]);
}

/// Nobody can be lost by taking the mate's advice on the last night, and what
/// she says it costs is what it costs.
#[test]
fn ede_first_is_late_for_dr_amsel_and_loses_nobody() {
    let s = &campaign()[7];
    assert!(
        s.brief
            .concat()
            .contains("will be late, for the quay floods")
    );
    let who = |name: &str| s.fares.iter().position(|f| f.name == name).unwrap();
    let (ede, amsel) = (who("Keeper Ede"), who("Dr Amsel"));
    let in_time = |h: &Harbor| u16::from(h.seats[amsel] == Seat::Done && h.tardy >> amsel & 1 == 0);
    let mut h = Harbor::new(&s.night);
    assert_eq!(the_most(&h, 100, &in_time).0, 1, "there is another way");
    h.send(Order {
        place: LIGHT,
        serve: ede as u8,
        unless: 0,
    });
    while h.dest != NOWHERE {
        h.tick();
    }
    assert_eq!(h.node, LIGHT);
    assert!(h.level(h.now + 34) >= SPRING, "the quay is under");
    assert_eq!(the_most(&h, 100, &in_time).0, 0);
    assert_eq!(land_most(&h, 300).0, 7);
}

/// Asking for a berth that is shut already, with leave to turn, earns what the
/// other berth earns by itself. Leave for a trouble that comes later is worth
/// full points.
#[test]
fn pretending_earns_nothing() {
    let sail = |night: &Night, at: u16, place, serve, unless| {
        let mut h = Harbor::new(night);
        while h.now < at {
            h.tick();
        }
        let plan = h.send(Order {
            place,
            serve,
            unless,
        });
        while h.dest != NOWHERE {
            h.tick();
        }
        (plan.verdict, h.node, h.points)
    };
    let two = &campaign()[1].night;
    assert_eq!(
        sail(two, 0, MARSH, 0, TIDE),
        (DIVERT, FORT, 2),
        "the long way"
    );
    assert_eq!(sail(two, 0, FORT, 0, CLEAR), (GO, FORT, 2), "and the short");

    // The same berth, shut on the way.
    let mut night = two.clone();
    night.tide = [80; TABLE];
    night.taken[10..].fill(1 << MARSH);
    assert_eq!(sail(&night, 0, MARSH, 0, TAKEN).2, 3);
    night.taken.fill(1 << MARSH);
    assert_eq!(sail(&night, 0, MARSH, 0, TAKEN).2, 2);
}

/// What the briefings say about a night is so.
#[test]
fn the_briefings_tell_the_truth() {
    let nights = campaign();
    let claims = |n: usize, words: &str| {
        let said = nights[n - 1].brief.concat();
        assert!(said.contains(words), "night {n} no longer says {words:?}");
        Harbor::new(&nights[n - 1].night)
    };
    let plain = |place, serve| Order {
        place,
        serve,
        unless: 0,
    };

    // Old Brandt is aboard from the start, and the creek is dry. She waits for the
    // water as long as she said, and no longer.
    let mut h = claims(2, "up to an hour and a half.");
    let opens = (0..MINUTES).find(|t| {
        h.now = *t;
        h.ask(plain(MARSH, 0)).verdict == HOLD
    });
    let plan = h.plan;
    println!(
        "she offers to wait from minute {opens:?}, for {}",
        plan.wait
    );
    assert!(opens.is_some_and(|t| t > 0) && plan.wait == 90);

    let h = claims(4, "Two coasters in tonight");
    let ships = (0..PLACES).map(|p| {
        let there = |t: usize| h.night.taken[t] >> p & 1;
        (1..TABLE).filter(|t| there(*t) > there(*t - 1)).count()
    });
    assert_eq!(ships.sum::<usize>(), 2);

    let mut h = claims(5, "There is a gap in the bank now.");
    assert!(!h.lamp());
    let ede = (0..h.night.requests.len() as u8)
        .find(|i| h.night.requests[*i as usize].to == LIGHT)
        .expect("somebody for the rock");
    assert_eq!(h.seats[ede as usize], Seat::Aboard);
    assert_eq!(h.ask(plain(LIGHT, ede)).verdict, GO);
    claims(5, "It will not last.");
    let shut = (1..MINUTES).find(|t| {
        h.now = *t;
        h.ask(plain(LIGHT, ede)).verdict != GO
    });
    println!("the gap shuts at minute {shut:?}");
    assert!(shut.is_some_and(|t| t < 120));

    let h = claims(6, "At orange on the board");
    let springs = (0..MINUTES).filter(|t| h.level(*t) >= SPRING).count();
    assert!(springs > 30);

    let h = claims(
        7,
        "A coaster is due in the river, the tide is on the turn and fog is due by half past ten",
    );
    let way = streams(h.night).into_iter().find(|w| *w != 0);
    assert_eq!(way, Some(EBBING));
    // Fog counts from the first channel it reaches.
    let reach = CHANNELS.iter().map(Channel::fog_x).max().expect("channels");
    let in_fog = (0..MINUTES as usize).find(|t| h.night.fog[*t] <= reach);
    println!("fog from minute {in_fog:?}");
    assert!(in_fog.is_some_and(|t| (60..=150).contains(&t)));
    assert!((1..90).any(|t| h.night.taken[t] >> INFIRMARY & 1 != 0));

    let h = claims(8, "Seven names tonight");
    assert_eq!(h.night.requests.len(), 7);
    let (landed, _) = land_most(&h, 400);
    assert_eq!(landed, 7, "all seven can be landed");
}

#[test]
fn a_sealed_harbor_cannot_be_won() {
    let mut night = campaign().remove(1).night;
    night.taken = [127; TABLE];
    assert_eq!(solve(&night, 60).0, 0);
}

/// The power can go after any byte of a watch that is being kept. Then it is not
/// gone on with, and not passed over in silence either.
#[test]
fn a_watch_cut_short_is_missed() {
    let mut arm = Arm::new();
    let mut kept = |sram: &[u8]| {
        arm.bus.sram.copy_from_slice(sram);
        arm.call("keep_read");
        arm.get("kept")
    };
    let mut pen = Arm::new();
    assert_eq!(kept(&pen.bus.sram), 0, "a new cartridge");
    for round in 1..3 {
        pen.set("now", 40 * round);
        let mut sram = pen.bus.sram.clone();
        pen.bus.saved.clear();
        pen.call("keep_store");
        let writes = std::mem::take(&mut pen.bus.saved);
        for (i, (at, byte)) in writes.iter().enumerate() {
            sram[*at as usize] = *byte;
            let last = i + 1 == writes.len();
            // All of the name and both ends, and now and then between.
            if i < 16 || i + 16 > writes.len() || i % 97 == 0 {
                let want = if last { 1 } else { 2 };
                assert_eq!(kept(&sram), want, "byte {i} of {}", writes.len());
            }
        }
    }
    pen.call("keep_clear");
    assert_eq!(kept(&pen.bus.sram), 0, "put an end to");
}
