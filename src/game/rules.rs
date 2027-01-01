//! Harbor rules, the crew agent's policy and the minute clock.
//!
//! This is the reference for `asm/game/crew.s` and `asm/game/clock.s`. The
//! tests run the ARM code against it. It also proves that nights can be won.

/// Berths come first, then the buoys where channels meet.
pub const PLACES: usize = 7;
pub const NODES: usize = 11;
pub const QUAY: u8 = 0;
pub const INFIRMARY: u8 = 1;
pub const EAST: u8 = 2;
pub const FORT: u8 = 3;
pub const MARSH: u8 = 4;
pub const LIGHT: u8 = 5;
pub const HALT: u8 = 6;
pub const NOWHERE: u8 = 255;

/// Map position of every node.
pub const AT: [(u8, u8); NODES] = [
    (62, 94),
    (88, 26),
    (186, 56),
    (128, 116),
    (54, 168),
    (204, 132),
    (150, 184),
    (104, 64),
    (146, 76),
    (98, 148),
    (178, 158),
];

pub const DOCTOR: u8 = 0;
pub const TRAIN: u8 = 1;
pub const HOME: u8 = 2;
pub const CARGO: u8 = 3;

/// What each berth is good for, one bit per reason.
pub const SERVES: [u8; PLACES] = [
    1 << TRAIN | 1 << HOME | 1 << CARGO,
    1 << DOCTOR,
    1 << DOCTOR | 1 << CARGO,
    1 << HOME,
    1 << HOME,
    0,
    1 << TRAIN | 1 << HOME,
];
/// Berths that go under water on a spring tide.
pub const FLOODS: u8 = 1 << QUAY | 1 << MARSH;
pub const SPRING: u8 = 3;

pub struct Channel {
    pub a: u8,
    pub b: u8,
    /// Lowest and highest tide level at which the ferry may enter.
    pub min: u8,
    pub max: u8,
}

const fn ch(a: u8, b: u8, min: u8, max: u8) -> Channel {
    Channel { a, b, min, max }
}

pub static CHANNELS: [Channel; 14] = [
    ch(0, 7, 0, 9),
    ch(7, 1, 0, 2), // under the bridge
    ch(7, 8, 0, 9),
    ch(8, 2, 0, 9),
    ch(7, 3, 0, 9),
    ch(0, 3, 0, 9),
    ch(0, 9, 1, 9), // over the flats
    ch(9, 4, 2, 9), // marsh creek
    ch(9, 6, 0, 9),
    ch(9, 3, 0, 9),
    ch(8, 10, 0, 9),
    ch(3, 10, 0, 9),
    ch(10, 5, 0, 9),
    ch(10, 6, 0, 9),
];

impl Channel {
    /// Crossing time in minutes: one minute for every five pixels, to the
    /// nearest whole one.
    pub const fn minutes(&self) -> u16 {
        let (a, b) = (AT[self.a as usize], AT[self.b as usize]);
        let (x, y) = (a.0.abs_diff(b.0) as u32, a.1.abs_diff(b.1) as u32);
        let four = (x * x + y * y) * 4;
        let mut n = 0u32;
        while (10 * n + 5) * (10 * n + 5) <= four {
            n += 1;
        }
        n as u16
    }

    /// The channel is in fog once the bank reaches its seaward end.
    pub fn fog_x(&self) -> u8 {
        AT[self.a as usize].0.max(AT[self.b as usize].0)
    }
}

pub const MINUTES: u16 = 300;
pub const TABLE: usize = 320;
pub const SEATS: usize = 2;
pub const MAX_REQUESTS: usize = 10;
pub const NO_FOG: u8 = 255;
pub const LAMP: u8 = 1;
pub const RAIN: u8 = 2;

#[derive(Clone, Debug)]
pub struct Request {
    pub from: u8,
    pub to: u8,
    pub need: u8,
    /// Only the named berth will do.
    pub strict: bool,
    /// Landing this passenger relights the lighthouse.
    pub keeper: bool,
    pub appears: u16,
    pub due: u16,
}

#[derive(Clone)]
pub struct Night {
    /// Tide height for each minute. The level is the height divided by 32.
    pub tide: [u8; TABLE],
    /// Western edge of the fog bank for each minute.
    pub fog: [u8; TABLE],
    /// Berths held by other ships for each minute.
    pub taken: [u8; TABLE],
    /// `LAMP` and `RAIN` for each minute.
    pub flags: [u8; TABLE],
    pub requests: Vec<Request>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Order {
    pub place: u8,
    pub why: u8,
    pub unless: u8,
}

/// Why a plan cannot go ahead. The first four are also the exceptions.
pub const CLEAR: u8 = 0;
pub const TIDE: u8 = 1;
pub const FOG: u8 = 2;
pub const TAKEN: u8 = 3;
pub const RESERVED: u8 = 4;
pub const HERE: u8 = 5;
/// The reason given is not true of anybody aboard or waiting there.
pub const UNTRUE: u8 = 6;

/// Why somebody stays aboard at a berth.
pub const ONLY: u8 = 1;
pub const KIND: u8 = 2;
pub const KEPT: u8 = 3;

/// Minutes it costs to drop anchor at a mark and ask, when no leave was given.
pub const ANCHOR: u16 = 10;
/// Half past twelve: the last half hour of the watch.
pub const LAST_CALL: u16 = 270;

pub const GO: u8 = 0;
pub const DIVERT: u8 = 1;
pub const HOLD: u8 = 2;
pub const REFUSE: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub verdict: u8,
    /// Where the ferry will go. For a refusal, a berth that would serve.
    pub place: u8,
    pub cause: u8,
    pub eta: u16,
    pub wait: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Check {
    pub cause: u8,
    pub eta: u16,
    /// First node on the way.
    pub step: u8,
}

pub const NEVER: u16 = 0xffff;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seat {
    Unseen,
    Waiting,
    Aboard,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Calls(u8),
    Boards(u8),
    Lands(u8, u8),
    Diverts(u8, u8),
    Holds(u16),
    Stops(u8),
    Docks(u8),
    /// The keeper is at the light. True if it was dark until now.
    Relit(bool),
    /// Somebody stays aboard, and why.
    Stays(u8, u8),
    /// Somebody cannot board, because two are aboard already.
    Full(u8),
    /// The light has gone out.
    Dark,
    /// The last half hour has begun.
    LastCall,
}

#[derive(Clone)]
pub struct Harbor<'a> {
    pub night: &'a Night,
    pub now: u16,
    pub node: u8,
    pub next: u8,
    pub left: u16,
    pub order: Order,
    pub dest: u8,
    pub hold: u16,
    pub relit: bool,
    pub seats: [Seat; MAX_REQUESTS],
    pub points: u16,
    pub events: Vec<Event>,
}

impl<'a> Harbor<'a> {
    pub fn new(night: &'a Night) -> Self {
        let mut h = Self {
            night,
            now: 0,
            node: QUAY,
            next: QUAY,
            left: 0,
            order: Order {
                place: NOWHERE,
                why: 0,
                unless: 0,
            },
            dest: NOWHERE,
            hold: 0,
            relit: false,
            seats: [Seat::Unseen; MAX_REQUESTS],
            points: 0,
            events: Vec::new(),
        };
        let called = h.call_out();
        h.board(called);
        h
    }

    fn table(&self, t: u16) -> usize {
        (t as usize).min(TABLE - 1)
    }

    pub fn level(&self, t: u16) -> u8 {
        self.night.tide[self.table(t)] >> 5
    }

    pub fn fog(&self) -> u8 {
        self.night.fog[self.table(self.now)]
    }

    pub fn lamp(&self) -> bool {
        self.relit || self.night.flags[self.table(self.now)] & LAMP != 0
    }

    /// Earliest arrival from `start` at minute `t`, and the first step.
    pub fn route(&self, start: u8, t: u16, to: u8, ignore_fog: bool) -> (u16, u8) {
        let mut at = [NEVER; NODES];
        let mut step = [NOWHERE; NODES];
        at[start as usize] = t;
        step[start as usize] = start;
        loop {
            let mut changed = false;
            for c in &CHANNELS {
                for (a, b) in [(c.a, c.b), (c.b, c.a)] {
                    let leave = at[a as usize];
                    if leave == NEVER {
                        continue;
                    }
                    let level = self.level(leave);
                    if level < c.min || level > c.max {
                        continue;
                    }
                    let mut minutes = c.minutes();
                    if !ignore_fog && c.fog_x() >= self.fog() {
                        if !self.lamp() {
                            continue;
                        }
                        minutes *= 2;
                    }
                    if leave + minutes < at[b as usize] {
                        at[b as usize] = leave + minutes;
                        step[b as usize] = if a == start { b } else { step[a as usize] };
                        changed = true;
                    }
                }
            }
            if !changed {
                return (at[to as usize], step[to as usize]);
            }
        }
    }

    fn waits_at(&self, place: u8) -> bool {
        self.night
            .requests
            .iter()
            .zip(&self.seats)
            .any(|(r, s)| *s == Seat::Waiting && r.from == place)
    }

    /// Is the reason true of somebody aboard, or of somebody waiting there?
    /// With nobody to speak for, any reason will do, but not for East Pier.
    pub fn honest(&self, place: u8, why: u8) -> bool {
        let mut nobody = true;
        for (r, s) in self.night.requests.iter().zip(&self.seats) {
            if *s == Seat::Aboard || *s == Seat::Waiting && r.from == place {
                if r.need == why {
                    return true;
                }
                nobody = false;
            }
        }
        nobody && place != EAST
    }

    /// The reason the order slip opens on: of somebody aboard for that berth, of
    /// somebody aboard who could land there, of somebody waiting there, of
    /// anybody aboard. Going home is the plain one when there is nobody.
    pub fn reason_for(&self, place: u8) -> u8 {
        let fares = || self.night.requests.iter().zip(&self.seats);
        let aboard = || fares().filter(|(_, s)| **s == Seat::Aboard).map(|f| f.0);
        let waits = fares().filter(|(r, s)| **s == Seat::Waiting && r.from == place);
        aboard()
            .find(|r| r.to == place)
            .or_else(|| aboard().find(|r| self.lands(r, place).is_ok()))
            .or_else(|| waits.map(|f| f.0).next())
            .or_else(|| aboard().next())
            .map_or(HOME, |r| r.need)
    }

    /// The one landing rule, for direct orders and for turns alike. A berth will
    /// do if it is the one on the card, or if the card allows another and this
    /// one serves the same reason. East Pier is the medic's until the quay floods.
    pub fn lands(&self, r: &Request, place: u8) -> Result<(), u8> {
        let serves = SERVES[place as usize] >> r.need & 1 != 0;
        if r.to != place && (r.strict || !serves) {
            return Err(if r.strict { ONLY } else { KIND });
        }
        if place == EAST && r.need != DOCTOR && self.level(self.now) < SPRING {
            return Err(KEPT);
        }
        Ok(())
    }

    /// The harbor's own rules. Nothing moves unless this says `CLEAR`.
    pub fn check(&self, start: u8, t: u16, to: u8, why: u8) -> Check {
        let no = |cause| Check {
            cause,
            eta: NEVER,
            step: NOWHERE,
        };
        let medic = why == DOCTOR || self.waits_at(EAST);
        if to == EAST && !medic && self.level(self.now) < SPRING {
            return no(RESERVED);
        }
        if self.night.taken[self.table(self.now)] >> to & 1 != 0 {
            return no(TAKEN);
        }
        let (eta, step) = self.route(start, t, to, false);
        if eta == NEVER {
            let (dry, _) = self.route(start, t, to, true);
            return no(if dry == NEVER { TIDE } else { FOG });
        }
        if FLOODS >> to & 1 != 0 && self.level(eta) >= SPRING {
            return no(TIDE);
        }
        Check {
            cause: CLEAR,
            eta,
            step,
        }
    }

    /// Could somebody with this reason land at this berth instead?
    pub fn swaps(&self, place: u8, why: u8) -> bool {
        SERVES[place as usize] >> why & 1 != 0
            && (place != EAST || why == DOCTOR || self.level(self.now) >= SPRING)
    }

    /// The quickest other berth that serves the same reason.
    fn another(&self, start: u8, t: u16, order: Order) -> (u8, u16) {
        let mut best = (NOWHERE, NEVER);
        for p in 0..PLACES as u8 {
            if p == order.place || p == start || !self.swaps(p, order.why) {
                continue;
            }
            let c = self.check(start, t, p, order.why);
            if c.cause == CLEAR && c.eta < best.1 {
                best = (p, c.eta);
            }
        }
        best
    }

    /// The crew agent's policy: authored rules, no learned model.
    pub fn propose(&self, start: u8, t: u16, order: Order) -> Plan {
        let here = order.place == start;
        if here || !self.honest(order.place, order.why) {
            return Plan {
                verdict: REFUSE,
                place: NOWHERE,
                cause: if here { HERE } else { UNTRUE },
                eta: NEVER,
                wait: 0,
            };
        }
        let c = self.check(start, t, order.place, order.why);
        let in_fog = AT[order.place as usize].0 >= self.fog();
        let go = Plan {
            verdict: GO,
            place: order.place,
            cause: CLEAR,
            eta: c.eta,
            wait: 0,
        };
        if c.cause == CLEAR && !(order.unless == FOG && in_fog) {
            return go;
        }
        let cause = if c.cause == CLEAR { FOG } else { c.cause };
        let (other, eta) = self.another(start, t, order);
        if order.unless == cause && other != NOWHERE {
            return Plan {
                verdict: DIVERT,
                place: other,
                cause,
                eta,
                wait: 0,
            };
        }
        if c.cause == CLEAR {
            return go;
        }
        if cause == TIDE {
            for wait in (10..=90).step_by(10) {
                let c = self.check(start, t + wait, order.place, order.why);
                if c.cause == CLEAR {
                    return Plan {
                        verdict: HOLD,
                        place: order.place,
                        cause,
                        eta: c.eta,
                        wait,
                    };
                }
            }
        }
        Plan {
            verdict: REFUSE,
            place: other,
            cause,
            eta: NEVER,
            wait: 0,
        }
    }

    /// What the tide is doing to a berth: 0 too little water, 1 the berth is
    /// drowned, 2 no room under the bridge.
    pub fn tide_why(&self, start: u8, t: u16, place: u8) -> u32 {
        if self.route(start, t, place, true).0 != NEVER {
            1
        } else if place == INFIRMARY || start == INFIRMARY && self.level(t) >= SPRING {
            2
        } else {
            0
        }
    }

    /// Where and when a new order would take hold.
    pub fn start(&self) -> (u8, u16) {
        if self.left > 0 {
            (self.next, self.now + self.left)
        } else {
            (self.node, self.now)
        }
    }

    /// Give an order and accept the plan. Returns the plan.
    pub fn send(&mut self, order: Order) -> Plan {
        let (start, t) = self.start();
        let plan = self.propose(start, t, order);
        if plan.verdict != REFUSE {
            self.order = order;
            self.dest = plan.place;
            self.hold = if plan.verdict == HOLD {
                t + plan.wait
            } else {
                0
            };
            if self.left == 0 {
                self.decide();
            }
        }
        plan
    }

    /// Returns a bit for everybody who has just begun to wait.
    fn call_out(&mut self) -> u16 {
        let mut called = 0;
        for (i, r) in self.night.requests.iter().enumerate() {
            if self.seats[i] == Seat::Unseen && r.appears <= self.now {
                self.seats[i] = Seat::Waiting;
                self.events.push(Event::Calls(i as u8));
                called |= 1 << i;
            }
        }
        called
    }

    /// Fill the seats. Those in `ask` are told if there is no room for them.
    fn board(&mut self, ask: u16) {
        for (i, r) in self.night.requests.iter().enumerate() {
            if self.seats[i] != Seat::Waiting || r.from != self.node {
                continue;
            }
            let aboard = self.seats.iter().filter(|s| **s == Seat::Aboard).count();
            if aboard < SEATS {
                self.seats[i] = Seat::Aboard;
                self.events.push(Event::Boards(i as u8));
            } else if ask >> i & 1 != 0 {
                self.events.push(Event::Full(i as u8));
            }
        }
    }

    fn dock(&mut self) {
        self.events.push(Event::Docks(self.node));
        for (i, r) in self.night.requests.iter().enumerate() {
            if self.seats[i] != Seat::Aboard {
                continue;
            }
            if let Err(why) = self.lands(r, self.node) {
                self.events.push(Event::Stays(i as u8, why));
                continue;
            }
            // Leave given beforehand is as good as the berth on the card.
            let told = self.dest != self.order.place && self.order.place == r.to;
            let points = match (self.now <= r.due, r.to == self.node || told) {
                (false, _) => 1,
                (true, false) => 2,
                (true, true) => 3,
            };
            self.seats[i] = Seat::Done;
            self.points += points;
            self.events.push(Event::Lands(i as u8, points as u8));
            if r.keeper {
                self.events.push(Event::Relit(!self.lamp()));
                self.relit = true;
            }
        }
        self.dest = NOWHERE;
    }

    /// Observe at a node, then act: dock, sail on, divert, hold or stop.
    fn decide(&mut self) {
        if self.dest == NOWHERE || self.now < self.hold {
            return;
        }
        if self.node == self.dest {
            self.dock();
            return;
        }
        let same = self.dest == self.order.place;
        let c = self.check(self.node, self.now, self.dest, self.order.why);
        if same || c.cause != CLEAR {
            let plan = self.propose(self.node, self.now, self.order);
            match plan.verdict {
                REFUSE => {
                    self.dest = NOWHERE;
                    self.events.push(Event::Stops(plan.cause));
                    if self.node as usize >= PLACES {
                        self.next = self.node;
                        self.left = ANCHOR;
                    }
                    return;
                }
                HOLD => {
                    self.hold = self.now + plan.wait;
                    self.dest = plan.place;
                    self.events.push(Event::Holds(self.hold));
                    return;
                }
                _ => {
                    if plan.place != self.dest {
                        self.events.push(Event::Diverts(plan.place, plan.cause));
                    }
                    self.dest = plan.place;
                }
            }
        }
        let c = self.check(self.node, self.now, self.dest, self.order.why);
        self.next = c.step;
        let channel = CHANNELS
            .iter()
            .find(|e| (e.a, e.b) == (self.node, self.next) || (e.b, e.a) == (self.node, self.next))
            .expect("a step follows a channel");
        let slow = channel.fog_x() >= self.fog();
        self.left = channel.minutes() * if slow { 2 } else { 1 };
    }

    /// Let one minute pass. Returns false when the night is over.
    pub fn tick(&mut self) -> bool {
        let lit = self.lamp();
        self.now += 1;
        if lit && !self.lamp() {
            self.events.push(Event::Dark);
        }
        if self.now == LAST_CALL {
            self.events.push(Event::LastCall);
        }
        let mut ask = self.call_out();
        if self.left > 0 {
            self.left -= 1;
            if self.left > 0 {
                return !self.over();
            }
            self.node = self.next;
        }
        let bound = self.dest != NOWHERE && self.dest == self.node;
        self.decide();
        if bound && self.dest == NOWHERE {
            ask = !0;
        }
        if self.left == 0 && (self.node as usize) < PLACES {
            self.board(ask);
        }
        !self.over()
    }

    pub fn over(&self) -> bool {
        self.now >= MINUTES
            || self.seats[..self.night.requests.len()]
                .iter()
                .all(|s| *s == Seat::Done)
    }
}
