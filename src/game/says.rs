//! Everything Wren says about the harbor, and when it is true.
//!
//! Each line has a topic, the facts it needs, the facts that rule it out, and a
//! condition that reads the harbor itself. The cartridge picks the first line of
//! a topic whose facts fit, from a table the build writes out of `SAYS`. The
//! conditions never pick anything: a search over many plays holds every line
//! that was said against them, and fails if one is false.
//!
//! Blanks: `\x10` and `\x11` are the berth ordered and another one, `\x16` an
//! arrival, `\x17` the end of a wait, `\x03` the person served, `\x06` and
//! `\x08` somebody who would be late and when they were due, `\x09` when a ship
//! sails, and `\x1d` somebody who will find no seat. Lines about one person use `\x1c` for the name.

use super::echo::{ECHOES, IN_TIME, KNOWN, LEFT, NEAR, ODD, TARDY};
use super::rules::*;
use super::text::LINES;

// Facts, one bit each.
/// What is in the way.
pub const F_TIDE: u32 = 1 << 0;
pub const F_FOG: u32 = 1 << 1;
pub const F_TAKEN: u32 = 1 << 2;
pub const F_EAST: u32 = 1 << 3;
/// The order is for the berth she lies at.
pub const F_HERE: u32 = 1 << 4;
/// What the tide does: too little water, no room under the bridge. With fog, the
/// first one means that going slow would make her miss the tide.
pub const F_LOW: u32 = 1 << 5;
pub const F_HIGH: u32 = 1 << 6;
/// The answer.
pub const F_GO: u32 = 1 << 7;
pub const F_TURN: u32 = 1 << 8;
pub const F_WAIT: u32 = 1 << 9;
pub const F_NO: u32 = 1 << 10;
/// There is another berth for the person served.
pub const F_OTHER: u32 = 1 << 11;
/// The person served is aboard, or waits at the berth.
pub const F_ABOARD: u32 = 1 << 12;
pub const F_FETCH: u32 = 1 << 13;
/// They would land where the plan goes, and it is the berth they asked for.
pub const F_ASHORE: u32 = 1 << 14;
pub const F_BEST: u32 = 1 << 15;
/// Somebody would be late. It is somebody else than the person served.
pub const F_LATE: u32 = 1 << 16;
pub const F_LATE_TOO: u32 = 1 << 17;
/// The arrival is past the end of the watch.
pub const F_OVER: u32 = 1 << 18;
/// Some of the way is in fog.
pub const F_SLOW: u32 = 1 << 19;
/// This berth has turned them away twice.
pub const F_WARY: u32 = 1 << 20;
/// Leave was given for something.
pub const F_LEAVE: u32 = 1 << 21;
/// There is another ship in the berth ordered.
pub const F_SHIP: u32 = 1 << 22;
/// Both seats are taken, and nobody aboard is bound for that berth.
pub const F_FULL: u32 = 1 << 23;
/// She is at a mark, not a berth.
pub const F_MARK: u32 = 1 << 24;
pub const F_LIT: u32 = 1 << 25;
pub const F_RAIN: u32 = 1 << 26;
/// The fog bank is over the harbor.
pub const F_BANK: u32 = 1 << 27;
/// Which of several, for lines about one event. About a plan the first means
/// that somebody who waits there will find no seat, the second that the person
/// served could step off where she lies, and the third that the only other
/// berths for them are in the fog. The fourth is that somebody aboard could
/// step off there and make room.
pub const F_K1: u32 = 1 << 28;
pub const F_K2: u32 = 1 << 29;
pub const F_K3: u32 = 1 << 30;
pub const F_K4: u32 = 1 << 31;

pub const FACTS: [(&str, u32); 32] = [
    ("TIDE", F_TIDE),
    ("FOG", F_FOG),
    ("TAKEN", F_TAKEN),
    ("EAST", F_EAST),
    ("HERE", F_HERE),
    ("LOW", F_LOW),
    ("HIGH", F_HIGH),
    ("GO", F_GO),
    ("TURN", F_TURN),
    ("WAIT", F_WAIT),
    ("NO", F_NO),
    ("OTHER", F_OTHER),
    ("ABOARD", F_ABOARD),
    ("FETCH", F_FETCH),
    ("ASHORE", F_ASHORE),
    ("BEST", F_BEST),
    ("LATE", F_LATE),
    ("LATE_TOO", F_LATE_TOO),
    ("OVER", F_OVER),
    ("SLOW", F_SLOW),
    ("WARY", F_WARY),
    ("LEAVE", F_LEAVE),
    ("SHIP", F_SHIP),
    ("FULL", F_FULL),
    ("MARK", F_MARK),
    ("LIT", F_LIT),
    ("RAIN", F_RAIN),
    ("BANK", F_BANK),
    ("K1", F_K1),
    ("K2", F_K2),
    ("K3", F_K3),
    ("K4", F_K4),
];

pub const TOPICS: [&str; 30] = [
    "CAUSE", "PLAN", "NOTE", "WARN", "STOP", "HOLDS", "SLIPS", "REOPEN", "CALLS", "BOARDS",
    "LANDS", "STAYS", "FULL", "ASKS", "RELIT", "DARK", "LAST", "DOCKS", "COMES", "FREES", "MUSE",
    "HALT", "LOGWAY", "LOGBOOK", "BERTH", "SEATS", "KNOWS", "OPENS", "NOLAND", "ECHO",
];

pub fn topic(name: &str) -> u8 {
    TOPICS.iter().position(|t| *t == name).expect(name) as u8
}

/// A line that was said, and the harbor it was said in.
pub struct Scene<'h, 'n> {
    pub h: &'h Harbor<'n>,
    /// Whom it is about: the person served, or the one in the event.
    pub who: u8,
    /// Who would be late.
    pub late: u8,
    /// Where the plan goes.
    pub goal: u8,
    pub args: [u32; 8],
    pub trouble: [u32; PLACES],
    pub past: Past,
}

#[derive(Clone, Copy)]
pub struct Line {
    pub topic: &'static str,
    pub name: &'static str,
    pub need: u32,
    pub never: u32,
    pub text: &'static str,
    pub holds: fn(&Scene) -> bool,
}

impl<'n> Scene<'_, 'n> {
    fn place(&self, i: usize) -> u8 {
        self.args[i] as u8
    }

    fn time(&self, i: usize) -> u16 {
        self.args[i] as u16
    }

    fn fare(&self) -> &'n Request {
        let night: &'n Night = self.h.night;
        &night.requests[self.who as usize]
    }

    fn aboard(&self) -> bool {
        self.h.fare(self.who, Seat::Aboard).is_some()
    }

    /// When she would get there sailing straight, and whether some of the way is
    /// fogged. Minute by minute she spreads over the chart from every mark she
    /// has just reached. This shares no code with `Harbor::route`.
    fn arrival(&self, t: u16, to: u8, spared: u8) -> Option<(u16, bool)> {
        let mut reached = [None; NODES];
        let mut sailing = vec![(t, self.h.from.0, false)];
        for minute in t..t + 600 {
            let here: Vec<_> = sailing.iter().filter(|s| s.0 == minute).copied().collect();
            for (_, at, fog) in here {
                let first = reached[at as usize].is_none();
                let same = reached[at as usize] == Some((minute, false)) && fog;
                if first || same {
                    reached[at as usize] = Some((minute, fog));
                }
                let level = self.h.night.tide[usize::from(minute).min(TABLE - 1)] / 32;
                for c in CHANNELS
                    .iter()
                    .filter(|c| (c.a == at || c.b == at) && (first || same))
                {
                    let next = if c.a == at { c.b } else { c.a };
                    let shallow = level < c.min && spared & WATER == 0;
                    let low_bridge = level > c.max && spared & BRIDGE == 0;
                    let fogged = c.fog_x() >= self.h.fog() && spared & BANK == 0;
                    if !(shallow || low_bridge || fogged && !self.h.lamp()) {
                        let time = c.minutes() * if fogged { 2 } else { 1 };
                        sailing.push((minute + time, next, fog | fogged));
                    }
                }
            }
            sailing.retain(|s| s.0 > minute);
            if sailing.is_empty() {
                break;
            }
        }
        reached[to as usize]
    }

    fn no_way(&self, t: u16, to: u8, spared: u8) -> bool {
        self.arrival(t, to, spared).is_none()
    }

    fn arrives(&self, t: u16, to: u8, at: u16) -> bool {
        self.arrival(t, to, 0).is_some_and(|a| a.0 == at)
    }

    /// The berth ordered is open to her at minute `at`, by every rule there is.
    fn open(&self, to: u8, at: u16) -> bool {
        let flooded = self.h.night.tide[usize::from(at).min(TABLE - 1)] >= 96;
        let ship = self.h.ships >> to & 1 != 0
            && (self.h.now..=at).all(|t| {
                t == self.h.now || self.h.night.taken[usize::from(t).min(TABLE - 1)] >> to & 1 != 0
            });
        let medic = to != EAST || flooded || self.medic();
        !(ship || flooded && matches!(to, QUAY | MARSH)) && medic
    }

    fn medic(&self) -> bool {
        self.h
            .night
            .requests
            .iter()
            .zip(&self.h.seats)
            .any(|(r, s)| {
                *s == Seat::Aboard && r.need == DOCTOR || *s == Seat::Waiting && r.from == EAST
            })
    }

    /// The card lets this person land at a berth at minute `at`.
    fn ashore(&self, who: u8, to: u8, at: u16) -> bool {
        self.ashore_as(&self.h.night.requests[who as usize], to, at)
    }

    fn ashore_as(&self, r: &Request, to: u8, at: u16) -> bool {
        let flooded = self.h.night.tide[usize::from(at).min(TABLE - 1)] >= 96;
        let card =
            r.to == to || !r.strict && SERVES[to as usize] >> r.need & 1 != 0 && r.from != to;
        card && (to != EAST || r.need == DOCTOR || flooded)
    }

    /// If she went there now, would the person served get off before one?
    fn helps(&self, to: u8) -> bool {
        self.aboard()
            && self.arrival(self.h.from.1, to, 0).is_some_and(|(t, _)| {
                t < MINUTES && self.open(to, t) && self.ashore(self.who, to, t)
            })
    }

    /// She turned for the berth she was passing, and they are off already.
    fn gone_ashore(&self) -> bool {
        self.h.seats[self.who as usize] == Seat::Done && self.h.node == self.place(1)
    }

    /// She lies at another berth than the one ordered, and it would do.
    fn step_off(&self) -> bool {
        self.aboard()
            && self.h.docked
            && self.h.node != self.place(0)
            && self.ashore(self.who, self.h.node, self.h.now)
    }

    /// Who stays aboard, the person fetched, and all who come before leave no
    /// seat for somebody waiting there.
    fn no_seat(&self, left: u8) -> bool {
        let stay = self.h.all(Seat::Aboard).filter(|(i, r)| {
            !self.ashore_as(r, self.goal, self.time(2)) || *i != self.who && r.to != self.goal
        });
        let fetched = self.h.fare(self.who, Seat::Waiting);
        let fetched = usize::from(fetched.is_some_and(|r| r.from == self.goal));
        let first = self
            .h
            .all(Seat::Waiting)
            .filter(|(i, r)| r.from == self.goal && *i < left && *i != self.who);
        left != self.who
            && self
                .h
                .fare(left, Seat::Waiting)
                .is_some_and(|r| r.from == self.goal)
            && stay.count() + fetched + first.count() >= 2
    }

    fn nowhere_else(&self) -> bool {
        self.aboard()
            && !self.step_off()
            && !(0..PLACES as u8).any(|p| p != self.place(0) && self.helps(p))
    }

    /// No other wait would bring her there sooner than the time she gave.
    fn no_sooner(&self) -> bool {
        let (start, to) = (self.h.from.1, self.place(0));
        !(start + 1..self.time(2)).take(90).any(|t| {
            let there = self.arrival(t, to, 0);
            there.is_some_and(|(at, _)| at < self.time(2) && self.open(to, at))
        })
    }

    /// Leave was given to turn from this trouble. She may only wait or stop if
    /// turning would not help.
    fn obeys(&self) -> bool {
        let p = self.h.plan;
        p.cause == CLEAR
            || p.cause != self.h.put.unless
            || !(0..PLACES as u8).any(|q| {
                q != self.place(0)
                    && !(self.h.docked && q == self.h.node)
                    && !(p.cause == FOG && AT[q as usize].0 >= self.h.fog())
                    && self.helps(q)
            })
    }

    fn waits_there(&self) -> bool {
        self.h
            .fare(self.who, Seat::Waiting)
            .is_some_and(|r| r.from == self.place(0))
    }

    /// Somebody is late for their own time, and by this voyage.
    fn late(&self) -> bool {
        let r = &self.h.night.requests[self.late as usize];
        let there = match self.h.seats[self.late as usize] {
            Seat::Aboard => self.ashore(self.late, self.goal, self.time(2)),
            Seat::Waiting => r.from == self.goal,
            _ => false,
        };
        let due = self.h.dues[self.late as usize];
        there && self.time(5) == due && self.time(2) > due
    }

    fn due(&self) -> u16 {
        self.h.dues[self.who as usize]
    }

    /// Sailing at minute `t`, she would get to the berth ordered before one.
    fn serves_at(&self, t: u16, spared: u8) -> bool {
        self.arrival(t, self.place(0), spared)
            .is_some_and(|(at, _)| at < MINUTES && self.open(self.place(0), at))
    }

    /// From now until minute `t`, there is no time to sail for that berth.
    fn shut_until(&self, t: u16, spared: u8) -> bool {
        !(self.h.from.1 + 1..t).any(|t| self.serves_at(t, spared))
    }

    /// No good to them at any hour: the card names one berth, this one does not
    /// serve their need, or they came from it.
    fn never_lands(&self, why: u8) -> bool {
        let (r, p) = (self.fare(), self.place(0));
        let other = r.to != p && !self.ashore(self.who, p, self.time(2));
        self.aboard()
            && match why {
                ONLY => other && r.strict && self.place(1) == r.to,
                KIND => other && !r.strict && SERVES[p as usize] >> r.need & 1 == 0,
                BACK => other && !r.strict && r.from == p,
                _ => p == EAST && !self.ashore(self.who, p, self.time(2)) && r.need != DOCTOR,
            }
    }

    /// She gets there when she said, now or after the wait.
    fn gets_there(&self) -> bool {
        let t = if self.h.plan.verdict == HOLD {
            self.time(3)
        } else {
            self.h.from.1
        };
        by(self, t, self.place(0))
    }

    /// How it went for them, worked out from the card and the clock.
    fn went(&self) -> u8 {
        let r = self.fare();
        match self.h.seats[self.who as usize] {
            Seat::Done if self.h.now > self.due() => TARDY,
            Seat::Done if self.h.node == r.to => IN_TIME,
            Seat::Done => NEAR,
            _ => LEFT,
        }
    }

    /// Leave for the trouble in the way would change the plan to this berth.
    fn hint(&self, cause: u8) -> bool {
        let order = Order {
            unless: cause,
            ..self.h.put
        };
        let plan = self.h.propose(self.h.from.0, self.h.from.1, order);
        plan.verdict == DIVERT && plan.place == self.place(1) && self.helps(self.place(1))
    }

    fn idle(&self) -> bool {
        !self
            .h
            .seats
            .iter()
            .any(|s| matches!(s, Seat::Aboard | Seat::Waiting))
    }
}

/// Troubles the search for a way may be spared.
const WATER: u8 = 1;
const BRIDGE: u8 = 2;
const BANK: u8 = 4;

const fn say(
    topic: &'static str,
    name: &'static str,
    need: u32,
    never: u32,
    text: &'static str,
    holds: fn(&Scene) -> bool,
) -> Line {
    Line {
        topic,
        name,
        need,
        never,
        text,
        holds,
    }
}

/// An arrival the crew has named, with nothing in the way of it.
fn by(s: &Scene, t: u16, to: u8) -> bool {
    s.h.docked && s.h.node == to && s.time(2) == s.h.now
        || s.arrives(t, to, s.time(2)) && s.open(to, s.time(2))
}

/// In each topic the first line that fits is the one that is said.
#[rustfmt::skip]
pub static SAYS: &[Line] = &[
    // What is in the way of the berth that was ordered.
    say("CAUSE", "TIDE_LOW", F_TIDE | F_LOW, 0,
        "Not enough water for \x10.",
        |s| s.no_way(s.h.from.1, s.place(0), BANK | BRIDGE)
            && !s.no_way(s.h.from.1, s.place(0), BANK | BRIDGE | WATER)),
    say("CAUSE", "TIDE_HIGH", F_TIDE | F_HIGH, 0,
        "No room under the bridge.",
        |s| s.no_way(s.h.from.1, s.place(0), BANK)
            && !s.no_way(s.h.from.1, s.place(0), BANK | BRIDGE)),
    say("CAUSE", "TIDE_OVER", F_TIDE, 0,
        "\x10 will be under water.",
        |s| matches!(s.place(0), QUAY | MARSH)
            && s.arrival(s.h.from.1, s.place(0), 0)
                .is_some_and(|(t, _)| s.h.level(t) >= SPRING)),
    say("CAUSE", "FOG_BLIND", F_FOG, F_LIT,
        "Fog that way, and no light.",
        |s| !s.h.lamp() && s.no_way(s.h.from.1, s.place(0), 0)
            && !s.no_way(s.h.from.1, s.place(0), BANK)),
    say("CAUSE", "FOG_LATE", F_FOG | F_LOW, 0,
        "In this fog I would miss the tide.",
        |s| s.h.lamp() && s.no_way(s.h.from.1, s.place(0), 0)
            && !s.no_way(s.h.from.1, s.place(0), BANK)),
    say("CAUSE", "FOG_OVER", F_FOG, 0,
        "Fog over \x10.",
        |s| AT[s.place(0) as usize].0 >= s.h.fog()),
    say("CAUSE", "SHIP_IN", F_TAKEN, 0,
        "A ship has \x10 until \x09.",
        |s| s.h.ships >> s.place(0) & 1 != 0 && sails(s.h, s.place(0)) == s.time(6)),
    say("CAUSE", "MEDICS", F_EAST, 0,
        "East Pier is the medic's until a flood.",
        |s| s.place(0) == EAST && !s.medic()),

    // When it opens, if it does.
    say("OPENS", "OPENS_FOG", F_K1 | F_K4, F_GO | F_TURN | F_WAIT | F_TAKEN | F_FOG | F_HERE,
        "Maybe at \x17, fog permitting.",
        |s| s.serves_at(s.time(3), BANK) && s.shut_until(MINUTES, 0)),
    say("OPENS", "OPENS_AT", F_K1, F_GO | F_TURN | F_WAIT | F_TAKEN | F_FOG | F_HERE,
        "I could go at \x17.",
        |s| s.time(3) > s.h.from.1 && s.serves_at(s.time(3), 0)),
    say("OPENS", "NOT_TONIGHT", F_K4, F_GO | F_TURN | F_WAIT | F_EAST | F_FOG | F_HERE,
        "Not before one.",
        |s| s.shut_until(MINUTES, 0) && s.shut_until(MINUTES, BANK)),

    // The landing comes before the way there: a berth that is no good to them is
    // no good at any hour.
    say("NOLAND", "NO_LAND_ONLY", F_NO | F_K1, 0,
        "No landing there for \x03. Only \x11 will do.",
        |s| s.never_lands(ONLY)),
    say("NOLAND", "NO_LAND_KIND", F_NO | F_K2, 0,
        "\x10 is no good to \x03.",
        |s| s.never_lands(KIND)),
    say("NOLAND", "NO_LAND_BACK", F_NO | F_K4, 0,
        "\x03 came from \x10. That would be no trip at all.",
        |s| s.never_lands(BACK)),
    say("NOLAND", "GO_ONLY", F_K1, F_NO,
        "There by \x16, but no landing for \x03. Only \x11 will do.",
        |s| s.never_lands(ONLY) && s.gets_there()),
    say("NOLAND", "GO_KIND", F_K2, F_NO,
        "There by \x16, but \x10 is no good to \x03.",
        |s| s.never_lands(KIND) && s.gets_there()),
    say("NOLAND", "GO_KEPT", F_K3, F_NO,
        "There by \x16, but the quay is dry, so no landing for \x03.",
        |s| s.never_lands(KEPT) && s.gets_there()),
    say("NOLAND", "GO_BACK", F_K4, F_NO,
        "There by \x16, but \x03 came from there. No trip at all.",
        |s| s.never_lands(BACK) && s.gets_there()),

    // What she offers.
    say("PLAN", "ASHORE_HERE", F_GO | F_HERE, 0,
        "Aye. \x01\x03\x02 ashore here, then.",
        |s| s.aboard() && s.h.docked && s.place(0) == s.h.node
            && s.ashore(s.who, s.h.node, s.h.now)),
    say("PLAN", "GO", F_GO, 0,
        "Aye. \x01\x10\x02 by \x16.",
        |s| by(s, s.h.from.1, s.place(0))),
    say("PLAN", "TURN", F_TURN, 0,
        "By your leave, \x03 to \x01\x11\x02 by \x16.",
        |s| s.place(0) != s.place(1) && (s.aboard() || s.gone_ashore()) && s.h.put.unless == s.h.plan.cause
            && by(s, s.h.from.1, s.place(1)) && s.ashore(s.who, s.place(1), s.time(2))),
    say("PLAN", "WAIT", F_WAIT, 0,
        "I can wait until \x01\x17\x02, there by \x16.",
        |s| s.time(3) > s.h.from.1 && by(s, s.time(3), s.place(0)) && s.no_sooner() && s.obeys()),
    say("PLAN", "LYING_HERE", F_NO | F_HERE, 0,
        "We are lying at \x10 now.",
        |s| s.h.docked && s.h.left == 0 && s.h.node == s.place(0)),
    say("PLAN", "HINT_TIDE", F_NO | F_OTHER | F_TIDE, 0,
        "Say \x01unless the tide shuts it\x02, and \x11 would do.",
        |s| s.hint(TIDE)),
    say("PLAN", "HINT_FOG", F_NO | F_OTHER | F_FOG, 0,
        "Say \x01unless fog shuts it\x02, and \x11 would do.",
        |s| s.hint(FOG)),
    say("PLAN", "HINT_TAKEN", F_NO | F_OTHER | F_TAKEN, 0,
        "Say \x01unless it is taken\x02, and \x11 would do.",
        |s| s.hint(TAKEN)),
    say("PLAN", "HINT_EAST", F_NO | F_OTHER | F_EAST, 0,
        "\x01\x11\x02 would do.",
        |s| s.helps(s.place(1))),
    say("PLAN", "HINT_HERE", F_NO | F_ABOARD | F_K2, 0,
        "\x03 could step off here.",
        |s| s.step_off()),
    say("PLAN", "HINT_FOGGED", F_NO | F_ABOARD | F_K3, 0,
        "\x01\x11\x02 would do, but it is in the fog too.",
        |s| s.helps(s.place(1)) && AT[s.place(1) as usize].0 >= s.h.fog()),
    say("PLAN", "NO_OTHER", F_NO | F_ABOARD, 0,
        "I can reach nowhere else that would do.",
        |s| s.nowhere_else()),
    say("PLAN", "FETCH_ONLY", F_NO | F_FETCH, 0,
        "\x03 waits only there.",
        |s| s.waits_there()),

    // One thing worth knowing before you say yes.
    say("NOTE", "OVER", F_OVER, F_NO,
        "That is after one, and we are off.",
        |s| s.time(2) >= 300),
    say("NOTE", "LATE_TOO", F_LATE | F_LATE_TOO, F_NO,
        "Late for \x06.",
        |s| s.late()),
    say("NOTE", "LATE_LEAVE", F_LATE | F_LEAVE | F_ABOARD, F_NO | F_TURN | F_OTHER | F_K2 | F_K3,
        "Late, and I can reach nowhere else now.",
        |s| s.late == s.who && s.late() && s.nowhere_else()),
    say("NOTE", "LATE_FETCH", F_LATE | F_LEAVE | F_FETCH, F_NO | F_TURN,
        "Late, and \x03 waits nowhere else.",
        |s| s.late == s.who && s.late() && s.waits_there()),
    say("NOTE", "LATE", F_LATE, F_NO,
        "Late, though: due \x08.",
        |s| s.late == s.who && s.late()),
    say("NOTE", "NEAR", F_GO | F_ASHORE, F_BEST | F_HERE,
        "Near enough for \x03.",
        |s| s.aboard() && s.fare().to != s.goal && s.ashore(s.who, s.goal, s.time(2))),
    say("NOTE", "WAIT_TIDE", F_WAIT | F_LEAVE | F_OTHER | F_TIDE, 0,
        "It is the tide. Say so, and \x11 would do.",
        |s| s.hint(TIDE)),
    say("NOTE", "WAIT_SHIP", F_WAIT | F_LEAVE | F_OTHER | F_TAKEN, 0,
        "It is taken. Say so, and \x11 would do.",
        |s| s.hint(TAKEN)),
    say("NOTE", "IF_NOT", F_GO | F_LEAVE | F_OTHER, F_HERE,
        "If not, \x11 would do for \x03.",
        |s| s.place(1) != s.place(0) && s.helps(s.place(1))),
    say("NOTE", "IF_NOT_HERE", F_LEAVE | F_ABOARD | F_K2, F_HERE | F_NO | F_TURN,
        "\x03 could step off here, mind.",
        |s| s.step_off()),
    say("NOTE", "IF_NOT_FOGGED", F_GO | F_LEAVE | F_ABOARD | F_K3, F_HERE,
        "Nowhere else clear of the fog will do for \x03.",
        |s| s.aboard() && !(0..PLACES as u8).any(|p| {
            p != s.place(0) && AT[p as usize].0 < s.h.fog() && s.helps(p)
        })),
    say("NOTE", "IF_NOT_ALONE", F_LEAVE | F_ABOARD, F_HERE | F_NO | F_TURN,
        "I can reach nowhere else that would do.",
        |s| s.nowhere_else()),
    say("NOTE", "IF_NOT_FETCH", F_LEAVE | F_FETCH, F_NO | F_TURN,
        "\x03 waits only there.",
        |s| s.waits_there()),
    say("NOTE", "SLOW", F_GO | F_SLOW, 0,
        "Fog on the way, so dead slow.",
        |s| s.h.lamp() && s.arrival(s.h.from.1, s.goal, 0) == Some((s.time(2), true))),
    say("NOTE", "WARY", F_GO | F_WARY, F_HERE,
        "It has turned us away before.",
        |s| s.trouble[s.place(0) as usize] >= 2),

    // Is there a seat, and whom does it leave behind?
    say("SEATS", "NO_SEAT_IF", F_FULL | F_K4, F_NO,
        "No seat, unless somebody steps off there.",
        |s| s.waits_there() && s.h.all(Seat::Aboard).count() == 2
            && s.h.all(Seat::Aboard).any(|(i, _)| s.ashore(i, s.goal, s.time(2)))),
    say("SEATS", "NO_SEAT", F_FULL, F_NO,
        "I have no seat yet.",
        |s| s.waits_there() && s.h.all(Seat::Aboard).count() == 2
            && !s.h.all(Seat::Aboard).any(|(i, _)| s.ashore(i, s.goal, s.time(2)))),
    say("SEATS", "NO_SEAT_REST", F_K1 | F_K2, F_NO | F_TURN,
        "No seat then for \x1d or the rest.",
        |s| s.no_seat(s.place(1)) && s.h.all(Seat::Waiting).any(|(i, _)| {
            i > s.place(1) && s.no_seat(i)
        })),
    say("SEATS", "NO_SEAT_THEN", F_K1, F_NO | F_TURN | F_K2,
        "No seat then for \x1d.",
        |s| s.no_seat(s.place(1))),

    // The same warnings for news on the way.
    say("WARN", "NEWS_OVER", F_OVER, 0,
        "That is after one, and we are off.",
        |s| s.time(2) >= 300),
    say("WARN", "NEWS_LATE_TOO", F_LATE | F_LATE_TOO, 0,
        "Late for \x06.",
        |s| s.late()),
    say("WARN", "NEWS_LATE", F_LATE, 0,
        "Late for \x03, due \x08.",
        |s| s.late == s.who && s.late()),

    // Under way.
    say("STOP", "ANCHOR", F_MARK, 0,
        "Anchoring, ten minutes lost. Orders?",
        |s| s.h.node as usize >= PLACES && s.h.left == 10 && s.h.dest == NOWHERE
            && s.obeys()),
    say("STOP", "STAY", 0, 0,
        "We stay here. Orders?",
        |s| (s.h.node as usize) < PLACES && s.h.left == 0 && s.h.dest == NOWHERE
            && s.obeys()),
    say("HOLDS", "HOLDS", F_WAIT, 0,
        "Holding until \x01\x17\x02, then \x10 by \x16.",
        |s| s.h.hold == s.time(3) && s.time(3) > s.h.now && by(s, s.time(3), s.place(0))
            && s.no_sooner() && s.obeys()),
    say("SLIPS", "SOONER", F_K1, 0,
        "Better going than I feared. \x01\x11\x02 by \x16 now.",
        |s| s.h.dest == s.place(1) && s.h.eta == s.time(2)),
    say("SLIPS", "LATER", 0, 0,
        "Slower going than I said. \x01\x11\x02 by \x16 now.",
        |s| s.h.dest == s.place(1) && s.h.eta == s.time(2)),
    say("REOPEN", "REOPEN", 0, 0,
        "\x01\x10\x02 is open again. There by \x16.",
        |s| s.h.order.place == s.place(0) && by(s, s.h.from.1, s.place(0))),

    // People.
    say("CALLS", "CALLS", 0, 0,
        "\x01\x1c\x02, waiting at \x11.",
        |s| s.h.seats[s.who as usize] == Seat::Waiting && s.fare().from == s.place(1)),
    say("BOARDS", "BOARDS", 0, 0,
        "\x01\x1c\x02 aboard, for \x11.",
        |s| s.aboard() && s.fare().to == s.place(1)),
    say("LANDS", "LANDS_LATE", F_LATE | F_K1, 0,
        "\x01\x1c\x02 ashore at \x11, late.",
        |s| landed(s) && s.went() == TARDY),
    say("LANDS", "LANDS_LATE_BUT", F_LATE, 0,
        "\x01\x1c\x02 ashore at \x11. Late, but ashore.",
        |s| landed(s) && s.went() == TARDY),
    say("LANDS", "LANDS", F_BEST, 0,
        "\x01\x1c\x02 ashore at \x11, in good time.",
        |s| landed(s) && s.went() == IN_TIME),
    say("LANDS", "LANDS_BY_LEAVE", F_LEAVE | F_K1, 0,
        "\x01\x1c\x02 ashore at \x11, by your leave.",
        by_leave),
    say("LANDS", "LANDS_LEAVE", F_LEAVE, 0,
        "\x01\x1c\x02 ashore at \x11, as you gave me leave. Full marks.",
        by_leave),
    say("LANDS", "LANDS_NEAR", 0, 0,
        "\x01\x1c\x02 ashore at \x11. Near enough.",
        |s| landed(s) && s.went() == NEAR),
    // A word about what it meant to them.
    say("ECHO", "ECHO", 0, 0,
        "\x1e",
        |s| {
            let row = usize::from(s.fare().echo);
            s.args[2] as usize == echo_line(row, s.went()) && !ECHOES[row].words[usize::from(s.went()) - 1].is_empty()
        }),
    say("STAYS", "STAYS_ONLY", F_K1, 0,
        "No landing here for \x01\x1c\x02. Only \x11 will do.",
        |s| s.aboard() && s.fare().strict && s.fare().to == s.place(1)
            && s.h.node != s.place(1)),
    say("STAYS", "STAYS_KIND", F_K2, 0,
        "No landing here for \x01\x1c\x02. \x11 is no good \x1e.",
        |s| s.aboard() && s.h.node == s.place(1) && s.fare().need == s.place(2)
            && SERVES[s.place(1) as usize] >> s.place(2) & 1 == 0),
    say("STAYS", "STAYS_KEPT", F_K3, 0,
        "No landing here for \x01\x1c\x02. East Pier is the medic's while the quay is dry.",
        |s| s.aboard() && s.h.node == EAST && s.h.night.tide[usize::from(s.h.now)] < 96
            && s.fare().need != DOCTOR),
    say("STAYS", "STAYS_BACK", F_K4, 0,
        "\x01\x1c\x02 came aboard here. That would be no trip at all.",
        |s| s.aboard() && s.fare().from == s.h.node),
    say("FULL", "FULL_KEPT", F_K1, 0,
        "No seat for \x01\x1c\x02. I am keeping one for \x1d.",
        |s| s.h.seats[s.who as usize] == Seat::Waiting && s.fare().from == s.h.node
            && s.h.all(Seat::Aboard).count() == 1 && s.h.dest != NOWHERE
            && s.h.order.serve == s.place(1)
            && s.h.fare(s.place(1), Seat::Waiting).is_some_and(|r| r.from != s.h.node)),
    say("FULL", "FULL", 0, 0,
        "No seat for \x01\x1c\x02 yet. I carry two at a time and no more.",
        |s| s.h.seats[s.who as usize] == Seat::Waiting && s.fare().from == s.h.node
            && s.h.all(Seat::Aboard).count() == 2),
    say("ASKS", "ASKS", 0, 0,
        "\x01\x1c\x02, for \x11. Ashore here?\n  No, carry on\n  Yes, near enough",
        |s| s.aboard() && s.fare().to == s.place(1) && s.h.node != s.place(1)
            && s.ashore(s.who, s.h.node, s.h.now)),
    say("RELIT", "RELIT_DARK", F_K1, 0,
        "Look up, Dispatch. \x01The light is back.\x02",
        |s| s.h.relit && s.h.lamp()),
    say("RELIT", "RELIT", 0, 0,
        "The light has its keeper. Whatever blows tonight, \x01it stays lit.\x02",
        |s| s.h.relit && s.h.lamp()),
    say("DARK", "DARK", 0, 0,
        "\x01The light has gone out.\x02 I will not enter fog until somebody mends it.",
        |s| !s.h.lamp()),
    say("LAST", "LAST", 0, 0,
        "Half past twelve. We go off watch at \x01one\x02, so finish what is in hand.",
        |s| s.h.now == 270),
    say("DOCKS", "DOCKS", 0, 0,
        "Alongside at \x01\x10\x02.",
        |s| s.h.docked && s.h.node == s.place(0)),
    say("COMES", "COMES", 0, 0,
        "A ship is taking the berth at \x01\x11\x02. She sails at \x09.",
        |s| s.h.ships >> s.place(1) & 1 != 0 && sails(s.h, s.place(1)) == s.time(6)
            && !(s.h.docked && s.h.node == s.place(1))),
    say("FREES", "FREES", 0, 0,
        "The ship at \x01\x11\x02 has sailed. The berth is free.",
        |s| s.h.ships >> s.place(1) & 1 == 0
            && s.h.night.taken[usize::from(s.h.now)] >> s.place(1) & 1 == 0),
    // In open water they remember the last time, on the rota or since. The
    // words are theirs, so the line is all blank.
    say("KNOWS", "KNOWS", 0, 0,
        "\x1e",
        |s| {
            let past = last_trip(s.past, s.fare().known);
            past != 0 && s.args[2] as usize == memory(s.fare().known, past)
        }),
    // The card of a berth there is news of. Other berths have a fixed card.
    say("BERTH", "BERTH_WAIT", F_WAIT, 0,
        "\x01\x10\x02\nWaiting until \x01\x17\x02, and then we go.",
        |s| s.h.left == 0 && s.h.dest == s.place(0)
            && s.h.hold == s.time(3) && s.h.hold > s.h.now),
    say("BERTH", "BERTH_SHIP", F_SHIP, 0,
        "\x01\x10\x02\nAnother ship has the berth until \x09.",
        |s| s.h.ships >> s.place(0) & 1 != 0 && sails(s.h, s.place(0)) == s.time(6)),

    // Something to pass the time, when nobody is aboard or waiting.
    say("MUSE", "MUSE_RAIN", F_RAIN, 0,
        "Nobody about. Even the gulls have gone under the pier, out of this rain.",
        |s| s.idle() && s.h.night.flags[usize::from(s.h.now)] & RAIN != 0),
    say("MUSE", "MUSE_DARK", 0, F_LIT,
        "Nobody waiting. I keep looking up for the light. Habit.",
        |s| s.idle() && !s.h.lamp()),
    say("MUSE", "MUSE_BANK", F_BANK, 0,
        "Nobody waiting. That bank out there smells of wet wool. I do not know why.",
        |s| s.idle() && s.h.fog() <= 204),
    say("MUSE", "MUSE_SEAL", 0, F_RAIN,
        "Nobody waiting. There is a seal off the bow, and it has opinions.",
        |s| s.idle()),
    say("MUSE", "MUSE_LIGHT", F_LIT, F_RAIN,
        "Quiet. If you hold your breath you can hear the light turn.",
        |s| s.idle() && s.h.lamp()),
    say("MUSE", "MUSE_TEA", 0, 0,
        "Nobody waiting. I have made tea. I would send you some if the wire were wider.",
        |s| s.idle()),
    say("MUSE", "MUSE_PIANO", 0, F_RAIN,
        "Somebody ashore is learning the piano. The same four bars since Tuesday.",
        |s| s.idle()),
    say("MUSE", "MUSE_KNOT", 0, 0,
        "Nobody waiting. I am splicing a rope that did not need it.",
        |s| s.idle()),

    // You called it off.
    say("HALT", "HALT_LYING", F_K1, 0,
        "Understood. We stay where we are.",
        |s| s.h.dest == NOWHERE && (s.h.left == 0 || s.h.next == s.h.node)),
    say("HALT", "HALT_BERTH", F_K2, 0,
        "Understood. We lie at \x01\x10\x02 by \x16 and wait for you.",
        |s| s.h.dest == NOWHERE && s.h.left > 0 && s.h.next == s.place(0)
            && s.h.now + s.h.left == s.time(2) && s.open(s.place(0), s.time(2))),
    say("HALT", "HALT_OFF", F_K3, 0,
        "Understood. I will stand off \x01\x10\x02 and wait for you.",
        |s| s.h.dest == NOWHERE && s.h.left > 0 && s.h.next == s.place(0)
            && !s.open(s.place(0), s.h.now + s.h.left)),
    say("HALT", "HALT_MARK", 0, 0,
        "Understood. I will lie at the next mark and wait for you.",
        |s| s.h.dest == NOWHERE && s.h.left > 0 && s.h.next as usize >= PLACES),

    // The log: what each tool found.
    say("LOGWAY", "LOG_WAY_TIDE", F_TIDE, 0,
        "\x14  Sounded the way. Tide shuts it.",
        |s| s.no_way(s.h.from.1, s.goal, BANK)
            || matches!(s.goal, QUAY | MARSH) && s.arrival(s.h.from.1, s.goal, 0)
                .is_some_and(|(t, _)| s.h.level(t) >= SPRING)),
    say("LOGWAY", "LOG_WAY_FOG", F_FOG | F_LOW, 0,
        "\x14  Sounded the way. Fog shuts it.",
        |s| s.no_way(s.h.from.1, s.goal, 0)),
    say("LOGWAY", "LOG_WAY_HERE", F_HERE, 0,
        "\x14  Sounded the way. We are there.",
        |s| s.h.docked && s.h.node == s.goal),
    say("LOGWAY", "LOG_WAY", F_GO, 0,
        "\x14  Sounded the way. Clear, \x16.",
        |s| s.arrives(s.h.from.1, s.goal, s.time(2))),
    say("LOGWAY", "LOG_WAY_OPEN", 0, 0,
        "\x14  Sounded the way. Open.",
        |s| !s.no_way(s.h.from.1, s.goal, 0)),
    say("LOGBOOK", "LOG_BOOK_SHIP", F_SHIP, 0,
        "\x14  Berth book. \x11 taken till \x16.",
        |s| s.h.ships >> s.place(1) & 1 != 0 && sails(s.h, s.place(1)) == s.time(2)),
    say("LOGBOOK", "LOG_BOOK_MEDIC", F_EAST, 0,
        "\x14  Berth book. \x11 is the medic's.",
        |s| s.place(1) == EAST && !s.medic()),
    say("LOGBOOK", "LOG_BOOK", 0, 0,
        "\x14  Berth book. \x11 is free.",
        |s| s.h.ships >> s.place(1) & 1 == 0),
];

fn by_leave(s: &Scene) -> bool {
    landed(s)
        && s.went() == NEAR
        && s.h.turned
        && s.h.order.place == s.fare().to
        && s.h.order.unless != CLEAR
}

fn landed(s: &Scene) -> bool {
    s.h.seats[s.who as usize] == Seat::Done && s.h.node == s.place(1)
}

/// The minute a ship leaves, straight from the berth book.
fn sails(h: &Harbor, place: u8) -> u16 {
    let mut t = h.now;
    while usize::from(t) < TABLE && (t == h.now || h.night.taken[usize::from(t)] >> place & 1 != 0)
    {
        t += 1;
    }
    t
}

/// The first line of a topic that fits the facts. Of the musings, which all say
/// much the same, the `turn`th.
pub fn pick(book: &[Line], name: &str, facts: u32, turn: u16) -> Option<Line> {
    let fits: Vec<Line> = book
        .iter()
        .filter(|l| l.topic == name && facts & l.need == l.need && facts & l.never == 0)
        .copied()
        .collect();
    let n = if name == "MUSE" {
        usize::from(turn) % fits.len().max(1)
    } else {
        0
    };
    fits.get(n).copied()
}

/// What she says at one time: a few lines, and what fills their blanks.
#[derive(Clone)]
pub struct Speech {
    pub lines: Vec<Line>,
    pub facts: u32,
    pub args: [u32; 8],
    pub who: u8,
    pub late: u8,
    pub goal: u8,
}

impl Speech {
    /// The lines whose condition does not hold.
    pub fn lies(&self, h: &Harbor, mate: &Mate) -> Vec<Line> {
        let scene = Scene {
            h,
            who: self.who,
            late: self.late,
            goal: self.goal,
            args: self.args,
            trouble: mate.trouble,
            past: mate.past,
        };
        let lines = self.lines.iter().copied();
        lines.filter(|l| !(l.holds)(&scene)).collect()
    }
}

/// The mate's side of a watch: what she remembers of each berth, and how she
/// tells what the rules have done.
#[derive(Clone)]
pub struct Mate {
    /// Her lines. A test puts false ones in.
    pub book: Vec<Line>,
    /// How often each berth has turned them away.
    pub trouble: [u32; PLACES],
    /// Berths she has said that of tonight, one bit each. Once is enough.
    pub wary: u8,
    /// In open water, how the last trip went for each of the people there. On
    /// the rota, nothing.
    pub past: Past,
}

/// How the last trip went for the people of open water, four bits each.
pub type Past = [u32; 2];

/// What is remembered of one of them, or nothing.
pub fn last_trip(past: Past, known: u8) -> u8 {
    past.get(usize::from(known) / 8)
        .map_or(0, |w| (w >> (known % 8 * 4) & 15) as u8)
}

/// The number, among all the lines, of the one in which somebody remembers that.
pub fn memory(known: u8, past: u8) -> usize {
    let row = if past & ODD != 0 {
        KNOWN.len() - 1
    } else {
        usize::from(known)
    };
    LINES.len() + row * 4 + usize::from(past & 7) - 1
}

/// The same for what Wren has to say about how it went for somebody tonight.
pub fn echo_line(row: usize, went: u8) -> usize {
    LINES.len() + (KNOWN.len() + row) * 4 + usize::from(went) - 1
}

/// How tonight went for the `i`th person, if they ever called.
pub fn how_it_went(h: &Harbor, i: usize) -> u8 {
    match h.seats[i] {
        Seat::Unseen => 0,
        Seat::Done if h.tardy >> i & 1 != 0 => TARDY,
        Seat::Done if h.second >> i & 1 != 0 => NEAR,
        Seat::Done => IN_TIME,
        _ => LEFT,
    }
}

/// What is remembered once a watch is over. Whoever never called has nothing
/// new to remember.
pub fn remember(mut past: Past, h: &Harbor) -> Past {
    for (i, r) in h.night.requests.iter().enumerate() {
        let went = how_it_went(h, i);
        if r.known < 16 && went != 0 {
            let (word, at) = (usize::from(r.known) / 8, r.known % 8 * 4);
            let went = went | if r.odd { ODD } else { 0 };
            past[word] = past[word] & !(15 << at) | u32::from(went) << at;
        }
    }
    past
}

impl Default for Mate {
    fn default() -> Self {
        Self {
            book: SAYS.to_vec(),
            trouble: [0; PLACES],
            wary: 0,
            past: [0; 2],
        }
    }
}

/// Would anybody be late for a berth reached at this minute? The person served
/// counts first, then whoever gets off there unasked: those bound for it, and
/// those bound for the berth she turned from.
fn late_for(h: &Harbor, serve: u8, from: u8, place: u8, eta: u16) -> u8 {
    let late = |i: u8, r: &Request| eta > h.dues[i as usize] && h.lands(r, place, eta).is_ok();
    let fetch = |r: &Request| eta > h.dues[serve as usize] && r.from == place;
    if h.fare(serve, Seat::Aboard).is_some_and(|r| late(serve, r))
        || h.fare(serve, Seat::Waiting).is_some_and(fetch)
    {
        return serve;
    }
    h.all(Seat::Aboard)
        .find(|(i, r)| (r.to == place || r.to == from) && late(*i, r))
        .map_or(NOBODY, |f| f.0)
}

fn warnings(h: &Harbor, serve: u8, from: u8, place: u8, eta: u16) -> (u32, u8) {
    let late = late_for(h, serve, from, place, eta);
    let mut f = if eta >= MINUTES { F_OVER } else { 0 };
    if late != NOBODY {
        f |= F_LATE | if late == serve { 0 } else { F_LATE_TOO };
    }
    (f, late)
}

/// Is any of the way in fog?
fn slow(h: &Harbor, mut at: u8, mut t: u16, to: u8) -> bool {
    while at != to {
        let (_, step) = h.route(at, t, to, 0);
        let c = CHANNELS
            .iter()
            .find(|c| (c.a, c.b) == (at, step) || (c.b, c.a) == (at, step))
            .expect("a step follows a channel");
        if c.fog_x() >= h.fog() {
            return true;
        }
        t += c.minutes();
        at = step;
    }
    false
}

fn sky(h: &Harbor) -> u32 {
    let wet = h.night.flags[usize::from(h.now)] & RAIN != 0;
    let bank = h.fog() <= AT[LIGHT as usize].0;
    [(h.lamp(), F_LIT), (wet, F_RAIN), (bank, F_BANK)]
        .iter()
        .filter(|f| f.0)
        .fold(0, |sum, f| sum | f.1)
}

/// All there is to know about the last question put to the crew.
fn plan_facts(h: &Harbor, mate: &Mate) -> (u32, [u32; 8]) {
    let (o, p, (start, t)) = (h.put, h.plan, h.from);
    let mut f = sky(h);
    f |= [0, F_TIDE, 0, F_TAKEN, F_EAST, F_HERE, 0][p.cause as usize];
    f |= [F_GO, F_TURN, F_WAIT, F_NO][p.verdict as usize];
    if p.cause == TIDE && h.route(start, t, o.place, NO_BANK).0 == NEVER {
        let bridge = h.route(start, t, o.place, NO_BANK | NO_BRIDGE).0 != NEVER;
        f |= if bridge { F_HIGH } else { F_LOW };
    }
    if p.cause == FOG {
        // The keeper may have got there since, in the same minute.
        let shut = h.route(start, t, o.place, 0).0 == NEVER;
        f |= if shut { F_FOG | F_LOW } else { 0 };
        f |= if AT[o.place as usize].0 >= h.fog() {
            F_FOG
        } else {
            0
        };
    }
    let mut set = |on: bool, bit| f |= if on { bit } else { 0 };
    let aboard = h.fare(o.serve, Seat::Aboard);
    set(h.docked && o.place == h.node, F_HERE);
    set(p.other != NOWHERE, F_OTHER);
    set(aboard.is_some(), F_ABOARD);
    set(h.fare(o.serve, Seat::Waiting).is_some(), F_FETCH);
    set(o.unless != CLEAR, F_LEAVE);
    set(h.ships >> o.place & 1 != 0, F_SHIP);
    set(
        mate.trouble[o.place as usize] >= 2 && mate.wary >> o.place & 1 == 0,
        F_WARY,
    );
    set(start as usize >= PLACES, F_MARK);
    let mut late = NOBODY;
    if p.verdict != REFUSE {
        let ashore = |r: &Request| h.lands(r, p.place, p.eta).is_ok();
        set(aboard.is_some_and(ashore), F_ASHORE);
        set(aboard.is_some_and(|r| r.to == p.place), F_BEST);
        set(slow(h, start, t + p.wait, p.place), F_SLOW);
        let bound = |r: &Request| r.to == p.place && ashore(r);
        let full =
            h.all(Seat::Aboard).count() == SEATS && !h.all(Seat::Aboard).any(|(_, r)| bound(r));
        let full = full && h.fare(o.serve, Seat::Waiting).is_some();
        set(full, F_FULL);
        set(full && h.all(Seat::Aboard).any(|(_, r)| ashore(r)), F_K4);
        let (w, l) = warnings(h, o.serve, o.place, p.place, p.eta);
        // No seat comes before whether she may turn.
        f = f & !if full { F_LEAVE } else { 0 } | w;
        late = l;
    }
    let mut other = p.other;
    if other == NOWHERE
        && let Some(r) = aboard
    {
        let fear = if p.cause == CLEAR { o.unless } else { p.cause };
        if h.docked && h.node != o.place && h.lands(r, h.node, t).is_ok() {
            f |= F_K2;
            other = h.node;
        } else if fear == FOG {
            other = h.another(start, t, o, CLEAR).0;
            f |= if other != NOWHERE { F_K3 } else { 0 };
        }
    }
    let fetch = h.fare(o.serve, Seat::Waiting).is_some();
    if fetch && p.verdict != REFUSE || p.verdict == GO || p.verdict == HOLD && o.unless == CLEAR {
        let mut left = left_behind(h, o.serve, p.place, p.eta);
        if let Some(i) = left.next() {
            // That comes before what else would do.
            f = f & !(F_LEAVE | F_OTHER | F_K2 | F_K3) | F_K1;
            f |= if left.next().is_some() { F_K2 } else { 0 };
            other = i;
        } else if fetch {
            other = NOBODY;
        }
    }
    let args = [
        o.place.into(),
        other.into(),
        p.eta.into(),
        (t + p.wait).into(),
        o.serve.into(),
        due(h, late),
        h.sails(o.place).into(),
        late.into(),
    ];
    (f, args)
}

/// When the tide will let her through, for an answer that is no.
fn opens(h: &Harbor, f: &mut u32, args: &mut [u32; 8]) {
    let p = h.plan;
    let shut = matches!(p.cause, TIDE | TAKEN) || p.cause == RESERVED;
    if !shut || p.verdict != REFUSE {
        return;
    }
    match h.opens() {
        // For a ship, she has said when it sails.
        Some(_) if p.cause == TAKEN => {}
        // A patient may call yet, and open East Pier.
        None if p.cause == RESERVED => {}
        Some((t, fog)) => {
            args[3] = t.into();
            *f |= F_K1 | if fog { F_K4 } else { 0 };
        }
        None => *f |= F_K4,
    }
}

/// Why the berth ordered is no landing for the person served, whatever the way
/// there is like: the reason, and the one berth that will do if that is it.
fn no_landing(h: &Harbor) -> Option<(u8, u8)> {
    let (o, p) = (h.put, h.plan);
    let r = h.fare(o.serve, Seat::Aboard)?;
    let t = if p.verdict == REFUSE { h.from.1 } else { p.eta };
    let why = h.lands(r, o.place, t).err()?;
    let own = match p.verdict {
        DIVERT => false,
        // East Pier has its own word for that.
        REFUSE => why != KEPT,
        _ => true,
    };
    own.then_some((why, r.to))
}

/// Who would still be waiting there after this person has come aboard, or has
/// got off? Of the others only those whose own berth it is are sure to get off.
fn left_behind(h: &Harbor, serve: u8, place: u8, eta: u16) -> impl Iterator<Item = u8> {
    let off = |i: u8, r: &Request| (i == serve || r.to == place) && h.lands(r, place, eta).is_ok();
    let stay = h.all(Seat::Aboard).filter(|(i, r)| !off(*i, r)).count();
    let others = h
        .all(Seat::Waiting)
        .filter(move |(i, r)| *i != serve && r.from == place);
    // With no seat for the person served, that is the thing to say.
    let fetch = usize::from(h.fare(serve, Seat::Waiting).is_some());
    let free = (SEATS - stay).checked_sub(fetch).unwrap_or(MAX_REQUESTS);
    others.skip(free).map(|f| f.0)
}

fn due(h: &Harbor, who: u8) -> u32 {
    h.dues.get(who as usize).map_or(0, |due| (*due).into())
}

impl Mate {
    fn speech(&self, topics: &[&str], facts: u32, args: [u32; 8], who: u8, turn: u16) -> Speech {
        let lines = topics
            .iter()
            .filter_map(|t| pick(&self.book, t, facts, turn));
        Speech {
            lines: lines.collect(),
            facts,
            args,
            who,
            late: args[7] as u8,
            goal: args[1] as u8,
        }
    }

    /// Her answer to the last question, and the lines that go in the log.
    pub fn answers(&mut self, h: &Harbor) -> (Speech, [Speech; 2]) {
        let p = h.plan;
        if p.verdict == REFUSE && (TIDE..=TAKEN).contains(&p.cause) {
            self.trouble[h.put.place as usize] += 1;
        }
        let (f, args) = plan_facts(h, self);
        let mut told = if let Some((why, only)) = no_landing(h) {
            let mut args = args;
            if why == ONLY {
                args[1] = only.into();
            }
            let f = f & !(F_K1 | F_K2 | F_K3 | F_K4) | F_K1 << (why - 1);
            self.speech(&["NOLAND", "WARN"], f, args, h.put.serve, 0)
        } else {
            let (mut f, mut args) = (f, args);
            opens(h, &mut f, &mut args);
            let mut topics = &["CAUSE", "OPENS", "PLAN", "NOTE", "SEATS"][..];
            // Late, and somebody left: there is no room for why she waits.
            if f & (F_WAIT | F_LATE) == F_WAIT | F_LATE && f & (F_K1 | F_FULL) != 0 {
                topics = &topics[1..];
            }
            if p.verdict == GO && f & F_WARY != 0 {
                self.wary |= 1 << h.put.place;
            }
            self.speech(topics, f, args, h.put.serve, 0)
        };
        told.goal = p.place;

        let log = |topic: &str, time: u32| {
            let args = [h.now.into(), args[0], time, 0, 0, 0, 0, 0];
            self.speech(&[topic], f, args, h.put.serve, 0)
        };
        let log = [log("LOGWAY", args[2]), log("LOGBOOK", args[6])];
        (told, log)
    }

    /// What she says about one event, if it is worth saying. `last` is true when
    /// nothing else has happened.
    pub fn tells(&mut self, h: &Harbor, e: Event, last: bool) -> Option<Speech> {
        if matches!(e, Event::Diverts(..) | Event::Stops(_)) {
            self.trouble[h.put.place as usize] += 1;
        }
        let person = |topic: &str, who: u8, f: u32, place: u8, third: u32| {
            let args = [who.into(), place.into(), third, 0, 0, 0, 0, 0];
            self.speech(&[topic], f, args, who, 0)
        };
        let fare = |who: u8| &h.night.requests[who as usize];
        let berth = |topic: &str, p: u8| {
            let args = [p.into(), p.into(), 0, 0, 0, 0, h.sails(p).into(), 0];
            self.speech(&[topic], 0, args, NOBODY, 0)
        };
        let plain = |topic: &str, f: u32| self.speech(&[topic], f, [0; 8], NOBODY, 0);
        let kind = |why: u8| F_K1 << (why - 1);
        Some(match e {
            Event::Calls(a) if h.seats[a as usize] != Seat::Waiting => return None,
            Event::Docks(_) if !last => return None,
            // Out and back in the same minute, when the keeper got there.
            Event::Dark if h.lamp() => return None,
            Event::Calls(a) => {
                let known = fare(a).known;
                let past = last_trip(self.past, known);
                if past == 0 {
                    return Some(person("CALLS", a, 0, fare(a).from, 0));
                }
                let line = memory(known, past) as u32;
                let mut s = person("CALLS", a, 0, fare(a).from, line);
                s.lines.extend(pick(&self.book, "KNOWS", 0, 0));
                s
            }
            Event::Boards(a) => {
                let mut s = person("BOARDS", a, 0, fare(a).to, 0);
                let bound = fare(a).to == h.dest || fare(a).to == h.order.place;
                if h.dest != NOWHERE && bound && late_for(h, a, h.order.place, h.dest, h.eta) == a {
                    // Aboard on a voyage that is too slow for them already.
                    s.late = a;
                    s.goal = h.dest;
                    (s.args[2], s.args[4], s.args[5]) = (h.eta.into(), a.into(), due(h, a));
                    s.lines.extend(pick(&self.book, "WARN", F_LATE, 0));
                }
                s
            }
            Event::Lands(a, points) => {
                let f = match points {
                    1 => F_LATE,
                    3 if fare(a).to == h.node => F_BEST,
                    3 => F_LEAVE,
                    _ => 0,
                };
                let row = usize::from(fare(a).echo);
                let Some(echo) = ECHOES.get(row) else {
                    return Some(person("LANDS", a, f, h.node, 0));
                };
                let went = match points {
                    1 => TARDY,
                    3 if fare(a).to == h.node => IN_TIME,
                    _ => NEAR,
                };
                let line = echo_line(row, went) as u32;
                let mut s = person("LANDS", a, f | F_K1, h.node, line);
                if echo.whole {
                    s.lines.clear();
                }
                s.lines.extend(pick(&self.book, "ECHO", 0, 0));
                s
            }
            Event::Stays(a, why) => {
                let place = if why == ONLY { fare(a).to } else { h.node };
                person("STAYS", a, kind(why), place, fare(a).need.into())
            }
            Event::Full(a) if h.all(Seat::Aboard).count() < SEATS => {
                person("FULL", a, F_K1, h.order.serve, 0)
            }
            Event::Full(a) => person("FULL", a, 0, h.node, 0),
            Event::Asks(a) => person("ASKS", a, 0, fare(a).to, 0),
            Event::Docks(p) => berth("DOCKS", p),
            Event::Comes(p) => berth("COMES", p),
            Event::Frees(p) => berth("FREES", p),
            Event::Relit(dark) => plain("RELIT", if dark { F_K1 } else { 0 }),
            Event::Dark => plain("DARK", 0),
            Event::LastCall => plain("LAST", 0),
            Event::Muses => {
                let turn = h.now + h.night.requests[0].due;
                self.speech(&["MUSE"], sky(h), [0; 8], NOBODY, turn)
            }
            Event::Diverts(..) | Event::Holds(_) | Event::Stops(_) => {
                let (mut f, mut args) = plan_facts(h, self);
                opens(h, &mut f, &mut args);
                let topics: &[&str] = match e {
                    Event::Diverts(..) => &["CAUSE", "OPENS", "PLAN", "NOTE"],
                    Event::Holds(_) => &["CAUSE", "HOLDS", "WARN"],
                    _ => &["CAUSE", "OPENS", "STOP"],
                };
                let mut s = self.speech(topics, f, args, h.put.serve, 0);
                s.goal = h.plan.place;
                s
            }
            Event::Reopens(_) | Event::Slips(_) => {
                let (topic, place, sooner) = match e {
                    Event::Slips(sooner) => ("SLIPS", h.dest, sooner),
                    Event::Reopens(p) => ("REOPEN", p, false),
                    _ => unreachable!(),
                };
                let (w, late) = warnings(h, h.order.serve, h.order.place, place, h.eta);
                let f = w | if sooner { F_K1 } else { 0 };
                let args = [
                    place.into(),
                    place.into(),
                    h.eta.into(),
                    0,
                    h.order.serve.into(),
                    due(h, late),
                    0,
                    late.into(),
                ];
                self.speech(&[topic, "WARN"], f, args, h.order.serve, 0)
            }
        })
    }

    /// The card of a berth you point at, if there is news of it.
    pub fn berth(&self, h: &Harbor, place: u8) -> Option<Speech> {
        let hold = h.hold.into();
        let args = [place.into(), 0, 0, hold, 0, 0, h.sails(place).into(), 0];
        let waits = h.left == 0 && h.dest == place && h.now < h.hold;
        let f = if h.ships >> place & 1 != 0 { F_SHIP } else { 0 } | if waits { F_WAIT } else { 0 };
        let s = self.speech(&["BERTH"], f, args, NOBODY, 0);
        (!s.lines.is_empty()).then_some(s)
    }

    /// What she says when an order is called off. Call it after `cancel`.
    pub fn halts(&self, h: &Harbor) -> Speech {
        let (next, t) = h.start();
        let f = if h.left == 0 || h.next == h.node {
            F_K1
        } else if next as usize >= PLACES {
            0
        } else if h.taken(next, t) || FLOODS >> next & 1 != 0 && h.level(t) >= SPRING {
            F_K3
        } else {
            F_K2
        };
        let args = [next.into(), next.into(), t.into(), 0, 0, 0, 0, 0];
        self.speech(&["HALT"], f, args, NOBODY, 0)
    }
}
