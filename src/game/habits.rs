//! Dispatchers who never think: one way to choose the next person, one
//! exception for every order. They show whether a night asks for a choice.

use super::nights::{Act, the_most};
use super::rules::*;

/// Whom to look after next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The top of the list: whoever is due soonest.
    Soonest,
    /// Whatever berth is nearest.
    Nearest,
    /// Land whoever is aboard before fetching anybody else.
    Deliver,
    /// Fill both seats before landing anybody.
    Fill,
    /// Press A on the first name in the list, and if she says no, wait and
    /// press it again.
    Top,
    /// The same with the next name down the list every time.
    Cycle,
}

/// The exception put on every order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leave {
    Always(u8),
    /// None, until the mate says which one would help.
    AsTold,
}

#[derive(Clone, Copy, Debug)]
pub struct Habit {
    pub next: Next,
    pub leave: Leave,
    /// What they say when somebody could get off short of their own berth.
    pub let_off: bool,
}

pub const NEXTS: [Next; 6] = [
    Next::Soonest,
    Next::Nearest,
    Next::Deliver,
    Next::Fill,
    Next::Top,
    Next::Cycle,
];
pub const LEAVES: [Leave; 5] = [
    Leave::Always(CLEAR),
    Leave::Always(TIDE),
    Leave::Always(FOG),
    Leave::Always(TAKEN),
    Leave::AsTold,
];

/// Every habit there is.
pub fn all() -> impl Iterator<Item = Habit> {
    NEXTS.into_iter().flat_map(|next| {
        LEAVES.into_iter().flat_map(move |leave| {
            [false, true].map(|let_off| Habit {
                next,
                leave,
                let_off,
            })
        })
    })
}

impl Habit {
    /// Everybody who could be looked after now, the first choice first, and the
    /// berth it takes. `turn` counts the orders so far.
    fn wants(self, h: &Harbor, turn: usize) -> Vec<(u8, u8)> {
        let aboard = h.all(Seat::Aboard).map(|(i, r)| (i, r, r.to));
        let waiting = h.all(Seat::Waiting).map(|(i, r)| (i, r, r.from));
        let full = h.all(Seat::Aboard).count() == SEATS;
        let mut all: Vec<_> = aboard
            .map(|f| (f, true))
            .chain(waiting.map(|f| (f, false)))
            .filter(|((_, _, place), _)| !(h.docked && *place == h.node))
            .map(|((i, _, place), on)| {
                let last = match self.next {
                    Next::Soonest | Next::Nearest | Next::Top | Next::Cycle => false,
                    Next::Deliver => !on,
                    Next::Fill => on != full,
                };
                let near = match self.next {
                    Next::Nearest => h.route(h.node, h.now, place, 0).0,
                    _ => 0,
                };
                ((last, near, h.dues[i as usize], i), place)
            })
            .collect();
        all.sort_unstable();
        // The list shows three names, and a thumb picks one.
        let rows = all.len().min(3);
        match self.next {
            Next::Top => all.truncate(1),
            Next::Cycle if rows > 0 => all = vec![all[turn % rows]],
            _ => {}
        }
        all.into_iter().map(|((.., i), place)| (i, place)).collect()
    }

    /// Give the first order that she does not refuse.
    fn order(self, h: &mut Harbor, turn: usize) {
        for (serve, place) in self.wants(h, turn) {
            let mut order = Order {
                place,
                serve,
                unless: match self.leave {
                    Leave::Always(u) => u,
                    Leave::AsTold => CLEAR,
                },
            };
            let mut plan = h.send(order);
            if self.leave == Leave::AsTold
                && plan.verdict == REFUSE
                && plan.other != NOWHERE
                && (TIDE..=TAKEN).contains(&plan.cause)
            {
                order.unless = plan.cause;
                plan = h.send(order);
            }
            if plan.verdict != REFUSE {
                return;
            }
        }
    }

    /// Play a whole night.
    pub fn play(self, night: &Night) -> Harbor<'_> {
        let (mut h, mut turn) = (Harbor::new(night), 0);
        loop {
            while h.asks != 0 {
                h.answer(h.asks.trailing_zeros() as u8, self.let_off);
            }
            if h.over() {
                return h;
            }
            if h.dest == NOWHERE && h.left == 0 {
                self.order(&mut h, turn);
                turn += 1;
            }
            if h.asks == 0 && !h.over() {
                h.tick();
            }
            h.events.clear();
        }
    }
}

/// Somebody who thinks, but has no way to know what is coming. Each time the
/// ferry lies idle they look for the best plan for the people who have called,
/// by the tide table, the berth book and the fog as it is, and give its first
/// order. What this earns is what a night is worth to a careful player.
pub fn careful(night: &Night, width: usize) -> Harbor<'_> {
    let mut h = Harbor::new(night);
    let mut wait_until = 0;
    while !h.over() {
        if h.asks != 0 || h.dest == NOWHERE && h.left == 0 && h.now >= wait_until {
            let mut known = night.clone();
            known.open = false;
            let now = usize::from(h.now);
            known.fog[now..].fill(night.fog[now]);
            let mut from = Harbor {
                night: &known,
                ..h.clone()
            };
            for s in from.seats.iter_mut().filter(|s| **s == Seat::Unseen) {
                *s = Seat::Done;
            }
            let plan = the_most(&from, width, &|h| h.points).1;
            if h.asks != 0 {
                for i in (0..16)
                    .filter(|i| h.asks >> i & 1 != 0)
                    .collect::<Vec<u8>>()
                {
                    h.answer(i, plan.contains(&(h.now, Act::LetOff(i))));
                }
                continue;
            }
            match plan.first() {
                Some((t, Act::Give(o))) if *t == h.now => {
                    h.send(*o);
                    if h.asks != 0 {
                        continue;
                    }
                }
                Some((t, _)) => wait_until = *t,
                None => {}
            }
        }
        h.events.clear();
        h.tick();
        if h.events.iter().any(|e| matches!(e, Event::Calls(_))) {
            wait_until = 0;
        }
    }
    h
}

/// The best points any habit gets, and which one it is.
pub fn best(night: &Night) -> (u16, Habit) {
    all()
        .map(|h| (h.play(night).points, h))
        .max_by_key(|b| b.0)
        .expect("there are habits")
}
