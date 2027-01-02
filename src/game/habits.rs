//! Dispatchers who never think: one way to choose the next person, one
//! exception for every order. They show whether a night asks for a choice.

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

pub const NEXTS: [Next; 4] = [Next::Soonest, Next::Nearest, Next::Deliver, Next::Fill];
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
    /// berth it takes.
    fn wants(self, h: &Harbor) -> Vec<(u8, u8)> {
        let aboard = h.all(Seat::Aboard).map(|(i, r)| (i, r, r.to));
        let waiting = h.all(Seat::Waiting).map(|(i, r)| (i, r, r.from));
        let full = h.all(Seat::Aboard).count() == SEATS;
        let mut all: Vec<_> = aboard
            .map(|f| (f, true))
            .chain(waiting.map(|f| (f, false)))
            .filter(|((_, _, place), _)| !(h.docked && *place == h.node))
            .map(|((i, r, place), on)| {
                let last = match self.next {
                    Next::Soonest => false,
                    Next::Nearest => false,
                    Next::Deliver => !on,
                    Next::Fill => on != full,
                };
                let near = match self.next {
                    Next::Nearest => h.route(h.node, h.now, place, 0).0,
                    _ => 0,
                };
                ((last, near, r.due, i), place)
            })
            .collect();
        all.sort_unstable();
        all.into_iter().map(|((.., i), place)| (i, place)).collect()
    }

    /// Give the first order that she does not refuse.
    fn order(self, h: &mut Harbor) {
        for (serve, place) in self.wants(h) {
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
        let mut h = Harbor::new(night);
        loop {
            while h.asks != 0 {
                h.answer(h.asks.trailing_zeros() as u8, self.let_off);
            }
            if h.over() {
                return h;
            }
            if h.dest == NOWHERE && h.left == 0 {
                self.order(&mut h);
            }
            if h.asks == 0 && !h.over() {
                h.tick();
            }
            h.events.clear();
        }
    }
}

/// The best points any habit gets, and which one it is.
pub fn best(night: &Night) -> (u16, Habit) {
    all()
        .map(|h| (h.play(night).points, h))
        .max_by_key(|b| b.0)
        .expect("there are habits")
}
