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
    /// Which of the people of open water this is, or `NOBODY`.
    pub known: u8,
    /// They are not about their usual business tonight.
    pub odd: bool,
    /// Which row of `ECHOES` is theirs, or `NOBODY`.
    pub echo: u8,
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
    /// Open water: people call when there is time for them, and the shift ends
    /// when nobody else can.
    pub open: bool,
    /// Minutes that everybody can wait beyond what their card says.
    pub spare: u16,
}

impl Night {
    /// The same night at the kind pace: everybody can wait longer.
    pub fn kindly(&self) -> Self {
        Self {
            spare: KINDLY,
            ..self.clone()
        }
    }

    /// When somebody has to be ashore, at the pace this night is played at.
    pub fn due(&self, r: &Request) -> u16 {
        (r.due + self.spare).min(MINUTES - 1)
    }
}

/// Stands for a person when there is nobody to speak of.
pub const NOBODY: u8 = 255;

/// Where to, for whom, and the one trouble that gives leave to turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Order {
    pub place: u8,
    /// The request this voyage serves: somebody aboard, or waiting there.
    pub serve: u8,
    pub unless: u8,
}

impl Order {
    pub const NONE: Self = Self {
        place: NOWHERE,
        serve: NOBODY,
        unless: CLEAR,
    };
}

/// Why a plan cannot go ahead. The first four are also the exceptions.
pub const CLEAR: u8 = 0;
pub const TIDE: u8 = 1;
pub const FOG: u8 = 2;
pub const TAKEN: u8 = 3;
pub const RESERVED: u8 = 4;
pub const HERE: u8 = 5;
/// The person named is neither aboard nor waiting there.
pub const UNTRUE: u8 = 6;

/// Why somebody cannot land at a berth.
pub const ONLY: u8 = 1;
pub const KIND: u8 = 2;
pub const KEPT: u8 = 3;
/// It is where they came aboard.
pub const BACK: u8 = 4;

/// Minutes it costs to drop anchor at a mark and ask, when no leave was given.
pub const ANCHOR: u16 = 10;
/// The longest she will offer to wait for water or for a berth.
pub const PATIENCE: u16 = 90;
/// Half past twelve: the last half hour of the watch.
pub const LAST_CALL: u16 = 270;
/// Minutes with nobody aboard or waiting before the next one calls early, and
/// before Wren says something to pass the time.
pub const LULL: u16 = 8;
pub const MUSING: u16 = 2;
/// In open water nobody else calls while this many are waiting or aboard, and
/// whoever calls has this much more time than the straight way takes.
pub const CROWD: usize = 4;
pub const IN_HAND: u16 = 30;
/// What the kind pace adds to everybody's time.
pub const KINDLY: u16 = 30;

/// Rules a route may ignore, to find out what is in the way.
pub const NO_BANK: u8 = 1;
pub const NO_BRIDGE: u8 = 2;

pub const GO: u8 = 0;
pub const DIVERT: u8 = 1;
pub const HOLD: u8 = 2;
pub const REFUSE: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub verdict: u8,
    /// Where the ferry will go.
    pub place: u8,
    /// The quickest other berth where the person served can land.
    pub other: u8,
    pub cause: u8,
    pub eta: u16,
    pub wait: u16,
}

impl Plan {
    pub const NONE: Self = Self {
        verdict: REFUSE,
        place: NOWHERE,
        other: NOWHERE,
        cause: HERE,
        eta: NEVER,
        wait: 0,
    };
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
    /// The person she sailed for cannot land here after all, and why.
    Stays(u8, u8),
    /// Somebody cannot board, because two are aboard already.
    Full(u8),
    /// The light has gone out.
    Dark,
    /// The last half hour has begun.
    LastCall,
    /// Somebody could land here, but asked for another berth.
    Asks(u8),
    /// The arrival she named no longer holds. True if it is sooner.
    Slips(bool),
    /// The berth first asked for is open again, and she makes for it.
    Reopens(u8),
    /// Another ship takes a berth, or leaves it.
    Comes(u8),
    Frees(u8),
    /// Nobody aboard and nobody waiting.
    Muses,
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
    /// The arrival she has named for `dest`.
    pub eta: u16,
    pub relit: bool,
    pub seats: [Seat; MAX_REQUESTS],
    /// When each of them has to be ashore.
    pub dues: [u16; MAX_REQUESTS],
    pub points: u16,
    /// Berths with another ship in them, one bit each.
    pub ships: u8,
    /// She lies at `node` with her lines ashore.
    pub docked: bool,
    /// Who has been asked whether this berth will do and has no answer yet.
    pub asks: u16,
    /// Berths at which each passenger has been asked.
    pub asked: [u8; MAX_REQUESTS],
    /// She turned on the way, for a trouble that was not there when she sailed.
    pub turned: bool,
    /// Who got ashore late.
    pub tardy: u16,
    /// Who got ashore in time, but at another berth than their own.
    pub second: u16,
    /// Who is to be told if there is no seat.
    pub full: u16,
    pub quiet: u16,
    /// The last question put to the crew, where and when it would take hold, and
    /// the answer.
    pub put: Order,
    pub from: (u8, u16),
    pub plan: Plan,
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
            order: Order::NONE,
            dest: NOWHERE,
            hold: 0,
            eta: 0,
            relit: false,
            seats: [Seat::Unseen; MAX_REQUESTS],
            dues: std::array::from_fn(|i| night.requests.get(i).map_or(0, |r| night.due(r))),
            points: 0,
            ships: night.taken[0] & !(1 << QUAY),
            docked: true,
            asks: 0,
            asked: [0; MAX_REQUESTS],
            turned: false,
            tardy: 0,
            second: 0,
            full: 0,
            quiet: 0,
            put: Order::NONE,
            from: (QUAY, 0),
            plan: Plan::NONE,
            events: Vec::new(),
        };
        h.call_out();
        h.board();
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

    /// The berth book: when the ship in a berth sails.
    pub fn sails(&self, place: u8) -> u16 {
        (self.now + 1..TABLE as u16)
            .find(|t| self.night.taken[*t as usize] >> place & 1 == 0)
            .unwrap_or(TABLE as u16)
    }

    /// Will the ship in this berth still be there at minute `t`? One that has no
    /// hour in the book stays.
    pub fn taken(&self, place: u8, t: u16) -> bool {
        let sails = self.sails(place);
        self.ships >> place & 1 != 0 && (sails > t || usize::from(sails) == TABLE)
    }

    /// Earliest arrival from `start` at minute `t`, and the first step. Marks are
    /// settled in the order she would reach them, so that every step of the way
    /// is one she can take at the minute she gets there.
    pub fn route(&self, start: u8, t: u16, to: u8, ignore: u8) -> (u16, u8) {
        let mut at = [NEVER; NODES];
        let mut step = [NOWHERE; NODES];
        let mut open = [true; NODES];
        at[start as usize] = t;
        step[start as usize] = start;
        loop {
            let near = (0..NODES).filter(|n| open[*n] && at[*n] != NEVER);
            let Some(a) = near.min_by_key(|n| at[*n]) else {
                return (NEVER, NOWHERE);
            };
            if a == to as usize {
                return (at[a], step[a]);
            }
            open[a] = false;
            let level = self.level(at[a]);
            for c in &CHANNELS {
                let b = match a as u8 {
                    a if a == c.a => c.b,
                    a if a == c.b => c.a,
                    _ => continue,
                };
                if level < c.min || level > c.max && ignore & NO_BRIDGE == 0 {
                    continue;
                }
                let mut minutes = c.minutes();
                if ignore & NO_BANK == 0 && c.fog_x() >= self.fog() {
                    if !self.lamp() {
                        continue;
                    }
                    minutes *= 2;
                }
                if at[a] + minutes < at[b as usize] {
                    at[b as usize] = at[a] + minutes;
                    step[b as usize] = if a == start as usize { b } else { step[a] };
                }
            }
        }
    }

    /// One passenger's request, if it is that of somebody in this state.
    pub fn fare(&self, who: u8, state: Seat) -> Option<&'a Request> {
        let night: &'a Night = self.night;
        let r = night.requests.get(who as usize)?;
        (self.seats[who as usize] == state).then_some(r)
    }

    /// Everybody in one state, in order.
    pub fn all(&self, state: Seat) -> impl Iterator<Item = (u8, &'a Request)> + '_ {
        (0..MAX_REQUESTS as u8).filter_map(move |i| Some((i, self.fare(i, state)?)))
    }

    /// May she make for East Pier while the quay is dry? With a patient or a
    /// doctor aboard, or to fetch somebody who waits there.
    pub fn medic(&self) -> bool {
        self.all(Seat::Aboard).any(|(_, r)| r.need == DOCTOR)
            || self.all(Seat::Waiting).any(|(_, r)| r.from == EAST)
    }

    /// Can a voyage to this berth serve this person? Somebody aboard, or waiting
    /// there. Nobody is the answer only when there is nobody.
    pub fn serves(&self, place: u8, who: u8) -> bool {
        let fetch = |r: &Request| r.from == place;
        if who == NOBODY {
            return self.all(Seat::Aboard).next().is_none()
                && !self.all(Seat::Waiting).any(|(_, r)| fetch(r));
        }
        self.fare(who, Seat::Aboard).is_some() || self.fare(who, Seat::Waiting).is_some_and(fetch)
    }

    /// Whom the order slip opens on: somebody aboard for that berth, somebody
    /// aboard who could land there, somebody waiting there, anybody aboard.
    pub fn serve_for(&self, place: u8) -> u8 {
        let aboard = || self.all(Seat::Aboard);
        aboard()
            .find(|(_, r)| r.to == place)
            .or_else(|| aboard().find(|(_, r)| self.lands(r, place, self.now).is_ok()))
            .or_else(|| self.all(Seat::Waiting).find(|(_, r)| r.from == place))
            .or_else(|| aboard().next())
            .map_or(NOBODY, |f| f.0)
    }

    /// The next person the order slip offers, round in a ring.
    pub fn next_serve(&self, place: u8, who: u8, back: bool) -> u8 {
        let n = MAX_REQUESTS as u8;
        let step = if back { n - 1 } else { 1 };
        (1..=n)
            .map(|i| ((u16::from(who) + u16::from(i) * u16::from(step)) % u16::from(n)) as u8)
            .find(|i| who != NOBODY && self.serves(place, *i))
            .unwrap_or(who)
    }

    /// The one landing rule, for direct orders and for turns alike. A berth will
    /// do if it is the one on the card, or if the card allows another and this
    /// one serves the same need and is not where they came aboard. East Pier is
    /// the medic's until the quay floods.
    pub fn lands(&self, r: &Request, place: u8, t: u16) -> Result<(), u8> {
        if r.to != place {
            if r.strict {
                return Err(ONLY);
            }
            if SERVES[place as usize] >> r.need & 1 == 0 {
                return Err(KIND);
            }
            if r.from == place {
                return Err(BACK);
            }
        }
        if place == EAST && r.need != DOCTOR && self.level(t) < SPRING {
            return Err(KEPT);
        }
        Ok(())
    }

    /// The harbor's own rules. Nothing moves unless this says `CLEAR`.
    pub fn check(&self, start: u8, t: u16, to: u8) -> Check {
        self.check_but(start, t, to, 0)
    }

    /// The same rules, but for one trouble that is left out.
    fn check_but(&self, start: u8, t: u16, to: u8, ignore: u8) -> Check {
        let no = |cause| Check {
            cause,
            eta: NEVER,
            step: NOWHERE,
        };
        let (eta, step) = self.route(start, t, to, ignore);
        if eta == NEVER {
            let (dry, _) = self.route(start, t, to, NO_BANK);
            return no(if dry == NEVER { TIDE } else { FOG });
        }
        if FLOODS >> to & 1 != 0 && self.level(eta) >= SPRING {
            return no(TIDE);
        }
        if self.taken(to, eta) {
            return no(TAKEN);
        }
        if to == EAST && self.level(eta) < SPRING && !self.medic() {
            return no(RESERVED);
        }
        Check {
            cause: CLEAR,
            eta,
            step,
        }
    }

    /// The quickest berth other than the one ordered where the person served can
    /// land before the watch is over. Where she lies already is no turn, and to
    /// turn from fog into fog is no help.
    pub fn another(&self, start: u8, t: u16, order: Order, cause: u8) -> (u8, u16) {
        let mut best = (NOWHERE, NEVER);
        let Some(r) = self.fare(order.serve, Seat::Aboard) else {
            return best;
        };
        for p in 0..PLACES as u8 {
            if p == order.place
                || p == self.node && self.docked
                || cause == FOG && AT[p as usize].0 >= self.fog()
            {
                continue;
            }
            let c = self.check(start, t, p);
            if c.cause == CLEAR
                && c.eta < best.1
                && c.eta < MINUTES
                && self.lands(r, p, c.eta).is_ok()
            {
                best = (p, c.eta);
            }
        }
        best
    }

    /// The crew agent's policy: authored rules, no learned model.
    pub fn propose(&self, start: u8, t: u16, order: Order) -> Plan {
        let no = |cause| Plan {
            cause,
            ..Plan::NONE
        };
        if !self.serves(order.place, order.serve) {
            return no(UNTRUE);
        }
        let here = self.docked && order.place == self.node;
        let lands = |r| self.lands(r, order.place, t).is_ok();
        if here && !self.fare(order.serve, Seat::Aboard).is_some_and(lands) {
            return no(HERE);
        }
        let c = self.check(start, t, order.place);
        let in_fog = AT[order.place as usize].0 >= self.fog();
        let cause = match c.cause {
            CLEAR if order.unless == FOG && in_fog => FOG,
            cause => cause,
        };
        // What she would be watching for, if nothing is wrong yet.
        let fear = if cause == CLEAR { order.unless } else { cause };
        let (other, eta) = self.another(start, t, order, fear);
        if cause != CLEAR && order.unless == cause && other != NOWHERE {
            return Plan {
                verdict: DIVERT,
                place: other,
                other,
                cause,
                eta,
                wait: 0,
            };
        }
        if c.cause == CLEAR {
            return Plan {
                verdict: GO,
                place: order.place,
                other,
                cause: CLEAR,
                eta: c.eta,
                wait: 0,
            };
        }
        // The tide table and the berth book are known, so look ahead, minute by
        // minute, for the wait that gets her there soonest.
        if cause == TIDE || cause == TAKEN {
            let (eta, wait) = self.soonest(start, t, order.place, PATIENCE, 0);
            if wait > 0 {
                return Plan {
                    verdict: HOLD,
                    place: order.place,
                    other,
                    cause,
                    eta,
                    wait,
                };
            }
        }
        Plan { other, ..no(cause) }
    }

    /// The wait, minute by minute, that gets her there soonest, and when that is.
    /// No wait at all if none will do before the watch is over.
    fn soonest(&self, start: u8, t: u16, to: u8, most: u16, ignore: u8) -> (u16, u16) {
        let (mut eta, mut wait) = (MINUTES, 0);
        for w in 1..=most {
            // To sail later than that is no use.
            if t + w >= eta {
                break;
            }
            let c = self.check_but(start, t + w, to, ignore);
            if c.cause == CLEAR && c.eta < eta {
                (eta, wait) = (c.eta, w);
            }
        }
        (eta, wait)
    }

    /// When she could sail for the berth she has just said no to, and whether
    /// that is only if the fog lets her. Nothing if it will not open tonight.
    pub fn opens(&self) -> Option<(u16, bool)> {
        let (start, t) = self.from;
        [0, NO_BANK].into_iter().find_map(|ignore| {
            let wait = self.soonest(start, t, self.put.place, MINUTES, ignore).1;
            (wait > 0).then_some((t + wait, ignore != 0))
        })
    }

    /// Where and when a new order would take hold.
    pub fn start(&self) -> (u8, u16) {
        if self.left > 0 {
            (self.next, self.now + self.left)
        } else {
            (self.node, self.now)
        }
    }

    /// Put an order to the crew. Nothing moves.
    pub fn ask(&mut self, order: Order) -> Plan {
        self.put = order;
        self.from = self.start();
        self.plan = self.propose(self.from.0, self.from.1, order);
        self.plan
    }

    /// Give an order and accept the plan. Returns the plan.
    pub fn send(&mut self, order: Order) -> Plan {
        let plan = self.ask(order);
        if plan.verdict != REFUSE {
            self.order = order;
            self.dest = plan.place;
            self.turned = false;
            self.eta = plan.eta;
            self.hold = if plan.verdict == HOLD {
                self.from.1 + plan.wait
            } else {
                0
            };
            if self.left == 0 {
                self.decide();
                self.lie(false);
            }
        }
        plan
    }

    /// Call the voyage off. She lies at the next mark or berth, and whoever
    /// belongs there lands.
    pub fn cancel(&mut self) {
        self.dest = NOWHERE;
        self.order = Order::NONE;
    }

    /// In open water the harbor keeps something to choose between: the next one
    /// calls as soon as fewer than two are waiting or aboard, and nobody calls
    /// who could not be there in time from where she is now. She is asked about
    /// three of them each minute.
    fn call_open(&mut self) {
        let n = self.night.requests.len();
        let mut busy = self.busy();
        let mut looked = 0;
        for i in 0..n {
            if self.seats[i] != Seat::Unseen {
                continue;
            }
            let wanted = busy < 2 || self.night.requests[i].appears <= self.now;
            if busy >= CROWD || !wanted || looked == 3 || self.all(Seat::Aboard).count() == SEATS {
                break;
            }
            looked += 1;
            if let Some(due) = self.can_meet(i) {
                self.dues[i] = due;
                self.calls(i);
                busy += 1;
            }
        }
        if busy > 0 {
            self.quiet = 0;
            return;
        }
        self.quiet += 1;
        if self.quiet == MUSING {
            self.events.push(Event::Muses);
        }
    }

    fn busy(&self) -> usize {
        let here = |s: &&Seat| matches!(s, Seat::Waiting | Seat::Aboard);
        self.seats.iter().filter(here).count()
    }

    /// When somebody who has not called yet could be ashore if she went for them
    /// now: straight there, and straight on to the berth on their card. Returns
    /// when they will say they are due, which leaves her some time in hand.
    fn can_meet(&mut self, i: usize) -> Option<u16> {
        let night = self.night;
        let r = &night.requests[i];
        let (start, t) = self.start();
        // A ship that is still on its way may have the berth by then.
        let booked = |p: u8, t: u16| night.taken[usize::from(t)] >> p & 1 != 0;
        self.seats[i] = Seat::Waiting;
        let there = if start == r.from {
            t
        } else {
            self.check(start, t, r.from).eta
        };
        self.seats[i] = Seat::Aboard;
        let ashore = if there >= MINUTES || start != r.from && booked(r.from, there) {
            NEVER
        } else {
            self.check(r.from, there, r.to).eta
        };
        self.seats[i] = Seat::Unseen;
        if ashore >= MINUTES - IN_HAND / 2
            || booked(r.to, ashore)
            || self.lands(r, r.to, ashore).is_err()
        {
            return None;
        }
        Some(
            self.dues[i]
                .max(ashore + IN_HAND + self.night.spare)
                .min(MINUTES - 5),
        )
    }

    /// Those whose time has come begin to wait. When nobody is aboard or
    /// waiting, the next one comes early: no watch has an empty hour in it.
    fn call_out(&mut self) {
        if self.night.open {
            return self.call_open();
        }
        for i in 0..self.night.requests.len() {
            if self.seats[i] == Seat::Unseen && self.night.requests[i].appears <= self.now {
                self.calls(i);
            }
        }
        if self
            .seats
            .iter()
            .any(|s| matches!(s, Seat::Waiting | Seat::Aboard))
        {
            self.quiet = 0;
            return;
        }
        let next = (0..self.night.requests.len())
            .filter(|i| self.seats[*i] == Seat::Unseen)
            .min_by_key(|i| self.night.requests[*i].appears);
        if let Some(i) = next {
            self.quiet += 1;
            if self.quiet == MUSING {
                self.events.push(Event::Muses);
            }
            if self.quiet == LULL {
                self.quiet = 0;
                self.calls(i);
            }
        }
    }

    fn calls(&mut self, i: usize) {
        self.seats[i] = Seat::Waiting;
        self.full |= 1 << i;
        self.events.push(Event::Calls(i as u8));
    }

    /// Fill the seats: first whoever the voyage was for, then the others in
    /// order. While she waits to fetch somebody elsewhere she keeps them a seat.
    /// Those in `full` are told if there is no room for them.
    fn board(&mut self) {
        let first = self.order.serve;
        let fetch = self.fare(first, Seat::Waiting);
        let kept = self.dest != NOWHERE && fetch.is_some_and(|r| r.from != self.node);
        let seats = SEATS - usize::from(kept);
        let rest = (0..MAX_REQUESTS as u8).filter(|i| *i != first);
        for i in std::iter::once(first).chain(rest) {
            if self
                .fare(i, Seat::Waiting)
                .is_none_or(|r| r.from != self.node)
            {
                continue;
            }
            if self.all(Seat::Aboard).count() < seats {
                self.seats[i as usize] = Seat::Aboard;
                self.events.push(Event::Boards(i));
            } else if self.full >> i & 1 != 0 {
                self.events.push(Event::Full(i));
            }
        }
        self.full = 0;
    }

    /// Put somebody ashore: three points where they asked to go, two at another
    /// berth that will do, and one if they are late. When the berth on the card
    /// was open as she sailed and shut on the way, a turn by leave counts in
    /// full. If it was shut already, to ask for it earns nothing extra.
    fn land(&mut self, i: u8, foreseen: bool) {
        let r = &self.night.requests[i as usize];
        let points = match (
            self.now <= self.dues[i as usize],
            r.to == self.node || foreseen,
        ) {
            (false, _) => 1,
            (true, false) => 2,
            (true, true) => 3,
        };
        self.seats[i as usize] = Seat::Done;
        self.tardy |= u16::from(points == 1) << i;
        self.second |= u16::from(points > 1 && r.to != self.node) << i;
        self.points += points;
        self.events.push(Event::Lands(i, points as u8));
        if r.keeper {
            self.events.push(Event::Relit(!self.lamp()));
            self.relit = true;
        }
    }

    /// She cannot come alongside a berth that is taken or under water.
    fn stands_off(&self, p: u8) -> bool {
        self.ships >> p & 1 != 0 || FLOODS >> p & 1 != 0 && self.level(self.now) >= SPRING
    }

    /// The berth she turned for is open, and they can still land there.
    fn keeps_on(&self) -> bool {
        let c = self.check(self.node, self.now, self.dest);
        let served = self.fare(self.order.serve, Seat::Aboard);
        c.cause == CLEAR && served.is_none_or(|r| self.lands(r, self.dest, c.eta).is_ok())
    }

    /// A minute at a berth, with an order that ends here or without. Whoever
    /// belongs here lands. Whoever could land here is asked, once.
    fn lie(&mut self, bound: bool) {
        let p = self.node;
        if self.left > 0 || p as usize >= PLACES {
            return;
        }
        let docking = !self.docked;
        if docking {
            if self.stands_off(p) {
                return;
            }
            self.docked = true;
            self.full = !0;
            self.events.push(Event::Docks(p));
        }
        for i in 0..MAX_REQUESTS as u8 {
            let Some(r) = self.fare(i, Seat::Aboard) else {
                continue;
            };
            if let Err(why) = self.lands(r, p, self.now) {
                if docking && bound && self.order.serve == i {
                    self.events.push(Event::Stays(i, why));
                }
                continue;
            }
            let told = bound && self.dest != self.order.place && self.order.place == r.to;
            if r.to == p || told || bound && self.order.serve == i {
                self.land(i, told && self.turned);
            } else if self.asked[i as usize] >> p & 1 == 0 {
                self.asked[i as usize] |= 1 << p;
                self.asks |= 1 << i;
                self.events.push(Event::Asks(i));
            }
        }
        if !bound && self.asks == 0 {
            self.board();
        }
    }

    /// Will this berth do for somebody who asked for another?
    pub fn answer(&mut self, i: u8, yes: bool) {
        self.asks &= !(1 << i);
        if yes {
            self.land(i, false);
        }
        if self.asks == 0 {
            self.board();
        }
    }

    /// Observe at a node, then act: dock, sail on, divert, hold or stop.
    fn decide(&mut self) {
        if self.dest == NOWHERE || self.now < self.hold {
            return;
        }
        if self.node != self.dest {
            // Whom she sailed for got off on the way.
            let served = self.seats.get(self.order.serve as usize);
            if served == Some(&Seat::Done) {
                return self.cancel();
            }
            let same = self.dest == self.order.place;
            if same || !self.keeps_on() {
                let plan = self.ask(self.order);
                // Before she waits or gives up at a berth she comes alongside,
                // lands who belongs there, and looks again with who is left.
                let wait = matches!(plan.verdict, HOLD | REFUSE);
                let p = self.node;
                if wait && !self.docked && (p as usize) < PLACES && !self.stands_off(p) {
                    return;
                }
                match plan.verdict {
                    REFUSE => {
                        self.cancel();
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
                        self.eta = plan.eta;
                        self.events.push(Event::Holds(self.hold));
                        return;
                    }
                    _ if plan.place != self.dest => {
                        self.eta = plan.eta;
                        self.dest = plan.place;
                        self.turned = plan.verdict == DIVERT;
                        self.events.push(if plan.verdict == GO {
                            Event::Reopens(plan.place)
                        } else {
                            Event::Diverts(plan.place, plan.cause)
                        });
                    }
                    _ => {}
                }
            }
            if self.node != self.dest {
                let c = self.check(self.node, self.now, self.dest);
                if c.eta != self.eta {
                    self.events.push(Event::Slips(c.eta < self.eta));
                }
                self.eta = c.eta;
                self.next = c.step;
                let (a, b) = (self.node, self.next);
                let channel = CHANNELS
                    .iter()
                    .find(|e| (e.a, e.b) == (a, b) || (e.b, e.a) == (a, b))
                    .expect("a step follows a channel");
                let slow = channel.fog_x() >= self.fog();
                self.left = channel.minutes() * if slow { 2 } else { 1 };
                self.docked = false;
                return;
            }
        }
        self.lie(true);
        self.dest = NOWHERE;
    }

    /// Ships come and go by the berth book. One that finds the ferry in its
    /// berth, or on the last stretch to it, stands off until she has gone.
    fn traffic(&mut self) {
        let ours = if self.left > 0 { self.next } else { self.node };
        let due = self.night.taken[self.table(self.now)];
        for p in 0..PLACES as u8 {
            let (was, is) = (self.ships >> p & 1 != 0, due >> p & 1 != 0);
            if was && !is {
                self.ships &= !(1 << p);
                self.events.push(Event::Frees(p));
            } else if is && !was && p != ours {
                self.ships |= 1 << p;
                self.events.push(Event::Comes(p));
            }
        }
    }

    /// Let one minute pass. Returns false when the night is over.
    pub fn tick(&mut self) -> bool {
        self.asks = 0;
        let lit = self.lamp();
        self.now += 1;
        if lit && !self.lamp() {
            self.events.push(Event::Dark);
        }
        if self.now == LAST_CALL {
            self.events.push(Event::LastCall);
        }
        self.traffic();
        self.call_out();
        if self.left > 0 {
            self.left -= 1;
            if self.left > 0 {
                return !self.over();
            }
            self.node = self.next;
        }
        self.decide();
        self.lie(false);
        !self.over()
    }

    pub fn over(&self) -> bool {
        self.now >= MINUTES
            || self.night.open && self.quiet >= LULL
            || self.seats[..self.night.requests.len()]
                .iter()
                .all(|s| *s == Seat::Done)
    }
}
