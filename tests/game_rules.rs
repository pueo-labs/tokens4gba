//! Runs the cartridge's own crew agent and harbor clock, one routine at a time,
//! on an ARM7TDMI model, against the Rust reference.

#[path = "support/game.rs"]
mod support;

use armv4t_emu::{Cpu, Memory, Mode, reg};
use ferry::game::layout::offset;
use ferry::game::nights::{campaign, marks, open_water, solve, solve_by_the_card, table};
use ferry::game::rules::*;
use support::{Cart, Dice, cart};

const BACK: u32 = 0x0800_0000 - 4;
const SPARE: u32 = 0x0203_0000;

struct Bus<'a> {
    cart: &'a Cart,
    iwram: Vec<u8>,
    ewram: Vec<u8>,
}

impl Memory for Bus<'_> {
    fn r8(&mut self, a: u32) -> u8 {
        match a >> 24 {
            2 => self.ewram[(a & 0x3ffff) as usize],
            3 => self.iwram[(a & 0x7fff) as usize],
            8 => self.cart.rom[(a & 0x1ff_ffff) as usize],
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
        for (i, b) in table(n, |_| [0; 3]).into_iter().enumerate() {
            self.bus.w8(SPARE + i as u32, b);
        }
        self.set("night", SPARE);
    }

    fn ask(&mut self, h: &Harbor, start: u8, t: u16, o: Order) {
        for (name, v) in [
            ("now", h.now),
            ("relit", h.relit.into()),
            ("nreq", h.night.requests.len() as u16),
            ("a_start", start.into()),
            ("a_time", t),
            ("a_place", o.place.into()),
            ("a_why", o.why.into()),
            ("a_unless", o.unless.into()),
        ] {
            self.set(name, v.into());
        }
        for (i, s) in h.seats.iter().enumerate() {
            let at = 0x0200_0000 + (offset("seats") + i * 4) as u32;
            self.bus.w32(at, *s as u32);
        }
    }

    fn plan(&mut self) -> Plan {
        Plan {
            verdict: self.get("p_verdict") as u8,
            place: self.get("p_place") as u8,
            cause: self.get("p_cause") as u8,
            eta: self.get("p_eta") as u16,
            wait: self.get("p_wait") as u16,
        }
    }

    fn put_plan(&mut self, p: Plan) {
        self.set("p_verdict", p.verdict.into());
        self.set("p_place", p.place.into());
        self.set("p_cause", p.cause.into());
        self.set("p_eta", p.eta.into());
        self.set("p_wait", p.wait.into());
    }
}

/// Weather and traffic nobody would write by hand.
fn wild_night(d: &mut Dice) -> Night {
    let mut n = Night {
        tide: [0; TABLE],
        fog: [NO_FOG; TABLE],
        taken: [0; TABLE],
        flags: [LAMP; TABLE],
        requests: Vec::new(),
    };
    let (mut tide, mut fog, mut taken, mut lamp) = (d.roll(150) as i32, 255i32, 0, LAMP);
    let (mut up, mut roll_in) = (1, 0);
    for t in 0..TABLE {
        if d.roll(40) == 0 {
            up = d.roll(5) as i32 - 2;
            roll_in = d.roll(9) as i32 - 4;
        }
        if d.roll(30) == 0 {
            taken = d.byte(128) & d.byte(128);
        }
        if d.roll(50) == 0 {
            lamp = d.byte(2);
        }
        tide = (tide + up).clamp(0, 159);
        fog = (fog + roll_in).clamp(40, 255);
        (n.tide[t], n.fog[t], n.taken[t], n.flags[t]) = (tide as u8, fog as u8, taken, lamp);
    }
    for i in 0..1 + d.roll(10) as u16 {
        let from = d.byte(PLACES);
        let appears = i * d.roll(30) as u16;
        n.requests.push(Request {
            from,
            to: (from + 1 + d.byte(PLACES - 1)) % PLACES as u8,
            need: d.byte(4),
            strict: d.roll(3) == 0,
            keeper: d.roll(6) == 0,
            appears,
            due: appears + 20 + d.roll(150) as u16,
        });
    }
    n
}

fn any_order(d: &mut Dice) -> Order {
    Order {
        place: d.byte(PLACES),
        why: d.byte(4),
        unless: d.byte(4),
    }
}

/// Some moment in some night, with somewhere to start from.
fn moment<'a>(d: &mut Dice, n: &'a Night) -> (Harbor<'a>, u8, u16) {
    let mut h = Harbor::new(n);
    h.now = d.roll(300) as u16;
    h.relit = d.roll(4) == 0;
    // Most have somebody to speak for.
    for s in h.seats.iter_mut().take(n.requests.len()) {
        *s = [Seat::Unseen, Seat::Waiting, Seat::Aboard, Seat::Done][d.roll(4) as usize];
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
            let o = any_order(&mut d);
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

/// Said again in another way: the reason is somebody's, or there is nobody.
fn speaks_for_somebody(h: &Harbor, o: Order) -> bool {
    let needs: Vec<u8> = (0..h.night.requests.len())
        .filter(|i| {
            h.seats[*i] == Seat::Aboard
                || h.seats[*i] == Seat::Waiting && h.night.requests[*i].from == o.place
        })
        .map(|i| h.night.requests[i].need)
        .collect();
    needs.contains(&o.why) || needs.is_empty() && o.place != EAST
}

/// What the harbor allows, stated on its own and not through the policy.
fn legal(h: &Harbor, start: u8, t: u16, o: Order, p: Plan) -> bool {
    let fogged = o.place < PLACES as u8 && AT[o.place as usize].0 >= h.fog();
    let trouble = h.check(start, t, o.place, o.why).cause;
    let target = match p.verdict {
        REFUSE => return true,
        GO => p.place == o.place && p.wait == 0,
        HOLD => p.place == o.place && (1..=90).contains(&p.wait),
        DIVERT => {
            p.place < PLACES as u8
                && p.place != o.place
                && p.wait == 0
                && p.cause != CLEAR
                && p.cause == o.unless
                && SERVES[p.place as usize] >> o.why & 1 != 0
                && (p.place != EAST || o.why == DOCTOR || h.level(h.now) >= SPRING)
                && (trouble == p.cause || p.cause == FOG && trouble == CLEAR && fogged)
        }
        _ => false,
    };
    target
        && p.place < PLACES as u8
        && p.place != start
        && speaks_for_somebody(h, o)
        && h.check(start, t + p.wait, p.place, o.why).cause == CLEAR
}

#[test]
fn no_policy_can_talk_the_harbor_into_an_illegal_plan() {
    let mut d = Dice(77);
    let mut arm = Arm::new();
    let (mut stood, mut fell) = (0, 0);
    for _ in 0..150 {
        let night = wild_night(&mut d);
        arm.night(&night);
        for _ in 0..40 {
            let (h, start, t) = moment(&mut d, &night);
            let o = any_order(&mut d);
            // A policy that guesses.
            let guess = Plan {
                verdict: d.byte(5),
                place: if d.roll(3) == 0 {
                    d.byte(256)
                } else {
                    d.byte(PLACES)
                },
                cause: if d.roll(2) == 0 { o.unless } else { d.byte(6) },
                eta: d.roll(400) as u16,
                wait: if d.roll(2) == 0 {
                    0
                } else {
                    d.roll(200) as u16
                },
            };
            arm.ask(&h, start, t, o);
            arm.put_plan(guess);
            let passed = arm.call("crew_validate") == 1;
            let want = legal(&h, start, t, o, guess);
            assert_eq!(passed, want, "{guess:?} for {o:?} from {start} at {t}");
            let after = arm.plan();
            if want {
                stood += 1;
                if guess.verdict != REFUSE {
                    let c = h.check(start, t + guess.wait, guess.place, o.why);
                    assert_eq!(after.eta, c.eta, "the harbor works out the arrival itself");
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
    println!("{stood} guesses stood and {fell} were refused");
    assert!(stood > 500 && fell > 1500);
}

#[test]
fn known_bad_plans_are_refused() {
    let nights = campaign();
    let n = &nights[0].night;
    let mut arm = Arm::new();
    arm.night(n);
    let h = Harbor::new(n);
    let o = Order {
        place: FORT,
        why: HOME,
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

#[test]
fn the_cartridge_and_the_reference_live_the_same_nights() {
    let mut d = Dice(4242);
    let mut arm = Arm::new();
    let (mut landed, mut events, mut kinds) = (0, 0, [0; 16]);
    for _ in 0..160 {
        let night = wild_night(&mut d);
        arm.night(&night);
        arm.set("now", 99);
        arm.call("harbor_reset");
        let mut h = Harbor::new(&night);
        let mut heard = 0;
        loop {
            if d.roll(14) == 0 {
                // Aim at somebody now and then, or nothing is ever carried.
                let mut o = any_order(&mut d);
                let r = &night.requests[d.roll(night.requests.len() as u32) as usize];
                if d.roll(4) != 0 {
                    (o.place, o.why) = (if d.roll(2) == 0 { r.from } else { r.to }, r.need);
                }
                for (k, v) in [
                    ("a_place", o.place),
                    ("a_why", o.why),
                    ("a_unless", o.unless),
                ] {
                    arm.set(k, v.into());
                }
                arm.call("ask_from_here");
                arm.call("crew_ask");
                assert_eq!(arm.get("p_verdict"), u32::from(h.send(o).verdict));
                if arm.get("p_verdict") != u32::from(REFUSE) {
                    arm.call("accept_plan");
                }
            }
            for (name, v) in [
                ("now", h.now),
                ("node", h.node.into()),
                ("left", h.left),
                ("dest", h.dest.into()),
                ("hold", h.hold),
                ("points", h.points),
                ("relit", h.relit.into()),
            ] {
                assert_eq!(arm.get(name), u32::from(v), "{name} at minute {}", h.now);
            }
            for (i, s) in h.seats.iter().enumerate() {
                let got = arm.bus.r32(0x0200_0000 + (offset("seats") + i * 4) as u32);
                assert_eq!(got, *s as u32, "passenger {i} at minute {}", h.now);
            }
            for e in &h.events[heard..] {
                let e = match *e {
                    Event::Calls(a) => 1 | u32::from(a) << 8,
                    Event::Boards(a) => 2 | u32::from(a) << 8,
                    Event::Lands(a, p) => 3 | u32::from(a) << 8 | u32::from(p) << 16,
                    Event::Diverts(a, c) => 4 | u32::from(a) << 8 | u32::from(c) << 16,
                    Event::Holds(t) => 5 | u32::from(t) << 8,
                    Event::Stops(c) => 6 | u32::from(c) << 8,
                    Event::Docks(a) => 7 | u32::from(a) << 8,
                    Event::Relit(dark) => 8 | u32::from(dark) << 8,
                    Event::Stays(a, c) => 9 | u32::from(a) << 8 | u32::from(c) << 16,
                    Event::Full(a) => 10 | u32::from(a) << 8,
                    Event::Dark => 11,
                    Event::LastCall => 12,
                };
                let got = events_slot(&mut arm, heard);
                heard += 1;
                kinds[(e & 15) as usize] += 1;
                assert_eq!(got, e, "event {heard} at minute {}", h.now);
                events += 1;
            }
            assert_eq!(arm.get("ev_in") as usize, heard, "minute {}", h.now);
            let go_on = h.tick();
            arm.call("harbor_tick");
            assert_eq!(arm.get("over") == 1, !go_on, "minute {}", h.now);
            if !go_on {
                break;
            }
        }
        landed += h.seats.iter().filter(|s| **s == Seat::Done).count();
    }
    println!("160 random nights, {landed} landed, {events} events matched, by kind {kinds:?}");
    assert!(kinds[1..=12].iter().all(|n| *n > 2), "{kinds:?}");
    assert!(landed > 60, "only {landed} were ever landed");
}

fn events_slot(arm: &mut Arm, n: usize) -> u32 {
    arm.bus
        .r32(0x0200_0000 + (offset("ev") + n % 32 * 4) as u32)
}

#[test]
fn the_slip_opens_on_a_reason_that_is_true() {
    let mut d = Dice(7);
    let mut arm = Arm::new();
    let (mut honest, mut reasons) = (0, [0; 4]);
    for _ in 0..120 {
        let night = wild_night(&mut d);
        arm.night(&night);
        for _ in 0..30 {
            let (h, start, t) = moment(&mut d, &night);
            let o = any_order(&mut d);
            arm.ask(&h, start, t, o);
            arm.cpu.reg_set(Mode::User, 0, o.place.into());
            let why = arm.call("crew_reason") as u8;
            assert_eq!(why, h.reason_for(o.place), "{o:?}");
            let nobody = o.place == EAST && !h.seats.contains(&Seat::Aboard);
            assert!(h.honest(o.place, why) || nobody, "{o:?} opens on {why}");
            honest += u32::from(h.honest(o.place, why));
            reasons[why as usize] += 1;
        }
    }
    println!("{honest} honest, by reason {reasons:?}");
    assert!(reasons.iter().all(|n| *n > 100), "{reasons:?}");
}

#[test]
fn a_reason_or_an_exception_alone_changes_the_plan() {
    let (mut by_reason, mut by_leave) = (Vec::new(), Vec::new());
    let nights = campaign();
    for s in &nights {
        let mut h = Harbor::new(&s.night);
        for now in (0..300).step_by(20) {
            h.now = now;
            for place in 0..PLACES as u8 {
                let plan = |why, unless| h.propose(FORT, now, Order { place, why, unless });
                for why in 0..4 {
                    if plan(why, 0) != plan((why + 1) % 4, 0) {
                        by_reason.push((&s.title, now, place, why));
                    }
                    for unless in 1..4 {
                        if plan(why, 0) != plan(why, unless) {
                            by_leave.push((&s.title, now, place, why, unless));
                        }
                    }
                }
            }
        }
    }
    println!(
        "{} pairs by reason, {} by exception",
        by_reason.len(),
        by_leave.len()
    );
    assert!(by_reason.len() >= 8 && by_leave.len() >= 8);
    // Without trouble, neither word may change anything.
    let calm = Night {
        tide: [60; TABLE],
        fog: [NO_FOG; TABLE],
        taken: [0; TABLE],
        flags: [LAMP; TABLE],
        requests: Vec::new(),
    };
    let h = Harbor::new(&calm);
    let plans: Vec<Plan> = (0..16)
        .map(|i| {
            h.propose(
                QUAY,
                0,
                Order {
                    place: HALT,
                    why: i % 4,
                    unless: i / 4,
                },
            )
        })
        .collect();
    assert!(plans.iter().all(|p| *p == plans[0]));
}

#[test]
fn every_night_can_be_won_and_later_ones_reward_leave() {
    let mut gain = 0;
    for (i, s) in campaign().iter().enumerate() {
        let (best, orders) = solve(&s.night, 200);
        let most = s.fares.len() as u16 * 3;
        assert!(best * 4 >= most * 3, "{}: {best} of {most}", s.title);
        assert!(!orders.is_empty());
        let [one, two, three] = marks(best);
        assert!(0 < one && one < two && two < three && three <= best);
        // Somebody who only follows the cards does better with leave to turn.
        let [with, without] = [true, false].map(|l| solve_by_the_card(&s.night, 200, l));
        gain += u32::from(with > without && i > 0);
    }
    assert!(gain >= 5, "leave to turn only helps on {gain} nights");
    let shifts = open_water();
    assert_eq!(shifts.len(), 24);
}

#[test]
fn a_sealed_harbor_cannot_be_won() {
    let mut night = campaign().remove(1).night;
    night.taken = [127; TABLE];
    assert_eq!(solve(&night, 60).0, 0);
}
