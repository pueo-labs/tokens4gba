//! Is anything she says false? Plays a great many watches, hears every line,
//! and holds each one against the harbor it was said in.
//!
//! `FERRY_PLAYS` sets how many watches to play. The choice of lines is checked
//! here on the Rust side. `game_rules.rs` checks that the cartridge says the
//! same words.

#[path = "support/game.rs"]
mod support;

use ferry::game::nights::{campaign, open_water};
use ferry::game::rules::*;
use ferry::game::says::*;
use ferry::game::text::LINES;
use std::collections::BTreeMap;
use support::{Dice, wild_night};

/// What a search heard.
#[derive(Default)]
struct Heard {
    plays: u32,
    lines: u64,
    voyages: u64,
    slips: u64,
    hints: u64,
    by_name: BTreeMap<&'static str, u64>,
    /// What was wrong, how often, and the first place it was heard.
    wrong: BTreeMap<String, (u32, String)>,
}

impl Heard {
    fn add(&mut self, other: Self) {
        self.plays += other.plays;
        self.lines += other.lines;
        self.voyages += other.voyages;
        self.slips += other.slips;
        self.hints += other.hints;
        for (k, n) in other.by_name {
            *self.by_name.entry(k).or_default() += n;
        }
        for (k, (n, at)) in other.wrong {
            self.wrong.entry(k).or_insert((0, at)).0 += n;
        }
    }
}

/// What she has promised and not yet done.
#[derive(Clone, Copy, Debug)]
struct Promise {
    place: u8,
    eta: u16,
    /// Somebody she said would get off there.
    ashore: u8,
    /// When she said it.
    at: u16,
    /// Whom she sails for.
    serve: u8,
    /// She has said that somebody will be late.
    warned: bool,
    /// Whom she has gone to fetch, unless she said there was no seat.
    fetch: u8,
    /// Who she said would find no seat.
    left: u8,
}

struct Play<'a> {
    h: Harbor<'a>,
    mate: Mate,
    heard: Heard,
    promise: Option<Promise>,
    title: &'a str,
    /// How it went for each known person, out of what was heard.
    went: BTreeMap<u8, &'static str>,
    called: u16,
    landed: BTreeMap<u8, &'static str>,
}

const WARNINGS: [&str; 6] = [
    "OVER",
    "LATE",
    "LATE_TOO",
    "NEWS_OVER",
    "NEWS_LATE",
    "NEWS_LATE_TOO",
];

impl Play<'_> {
    fn wrong(&mut self, what: String) {
        let h = &self.h;
        let at = format!(
            "{} at minute {}, {:?} {:?} {:?} {:?} from {:?}, node {} next {} left {} seats {:?}",
            self.title,
            h.now,
            self.promise,
            h.order,
            h.put,
            h.plan,
            h.from,
            h.node,
            h.next,
            h.left,
            h.seats
        );
        self.heard.wrong.entry(what).or_insert((0, at)).0 += 1;
    }

    /// Hear one speech out.
    fn hear(&mut self, s: &Speech) {
        self.heard.lines += s.lines.len() as u64;
        for l in &s.lines {
            *self.heard.by_name.entry(l.name).or_default() += 1;
            self.heard.hints += u64::from(l.name.starts_with("HINT"));
        }
        for l in s.lines.iter().filter(|l| l.name == "KNOWS") {
            // She remembers what was written down the watch before.
            let known = self.h.night.requests[s.who as usize].known;
            let told = LINES[s.args[2] as usize].0;
            let want = self.went.get(&known).copied().unwrap_or("nothing");
            let three = ["in time", "late", "left behind"];
            let n: usize = told[4..].parse().unwrap_or(0);
            if three[n % 3] != want || n / 3 != usize::from(known) {
                self.wrong(format!("{} remembered wrong", l.name));
            }
        }
        for l in s.lies(&self.h, &self.mate) {
            self.wrong(format!("{} is false", l.name));
        }
    }

    fn has(s: &Speech, names: &[&str]) -> bool {
        s.lines.iter().any(|l| names.contains(&l.name))
    }

    /// Order, hear the answer, and say yes to it or not.
    fn order(&mut self, o: Order, yes: bool) {
        self.h.ask(o);
        let (told, log) = self.mate.answers(&self.h);
        if told.lines.is_empty() {
            self.wrong("an answer without words".into());
        }
        self.hear(&told);
        log.iter().for_each(|l| self.hear(l));
        if !yes || self.h.plan.verdict == REFUSE {
            return;
        }
        let plan = self.h.plan;
        let fetch = self.h.fare(o.serve, Seat::Waiting).is_some();
        self.heard.voyages += 1;
        self.promise = Some(Promise {
            place: plan.place,
            eta: plan.eta,
            ashore: if plan.verdict == DIVERT || Self::has(&told, &["ASHORE_HERE"]) {
                o.serve
            } else {
                NOBODY
            },
            at: self.h.now,
            serve: o.serve,
            warned: Self::has(&told, &WARNINGS),
            fetch: if fetch && !Self::has(&told, &["NO_SEAT", "NO_SEAT_IF"]) {
                o.serve
            } else {
                NOBODY
            },
            left: if Self::has(&told, &["NO_SEAT_THEN", "NO_SEAT_REST"]) {
                told.args[1] as u8
            } else {
                NOBODY
            },
        });
        self.h.events.clear();
        self.h.send(o);
        self.news();
    }

    /// The radio after something has happened.
    fn news(&mut self) {
        let events = std::mem::take(&mut self.h.events);
        for (i, e) in events.iter().enumerate() {
            if let Some(s) = self.mate.tells(&self.h, *e, i + 1 == events.len()) {
                if s.lines.is_empty() {
                    self.wrong(format!("nothing to say about {e:?}"));
                }
                self.hear(&s);
                let warned = Self::has(&s, &WARNINGS);
                let stated = s.args[2] as u16;
                match e {
                    Event::Diverts(..) => {
                        self.promise = Some(Promise {
                            place: s.goal,
                            eta: stated,
                            ashore: s.who,
                            at: self.h.now,
                            serve: self.h.order.serve,
                            warned,
                            fetch: NOBODY,
                            left: NOBODY,
                        });
                    }
                    Event::Holds(_) | Event::Slips(_) | Event::Reopens(_) => {
                        let spoke = !s.lines.is_empty();
                        if let Some(p) = self.promise.as_mut().filter(|_| spoke) {
                            if !matches!(e, Event::Slips(_)) {
                                (p.place, p.ashore) = (s.args[0] as u8, NOBODY);
                            }
                            if p.place == EAST {
                                // Who gets off there depends on the minute.
                                (p.fetch, p.left) = (NOBODY, NOBODY);
                            }
                            (p.eta, p.warned, p.at) = (stated, warned, self.h.now);
                        }
                        self.heard.slips += 1;
                    }
                    Event::Boards(_) if warned => {
                        if let Some(p) = self.promise.as_mut() {
                            p.warned = true;
                        }
                    }
                    Event::Stops(_) => self.promise = None,
                    _ => {}
                }
            }
            match *e {
                Event::Asks(i) => {
                    if self.h.asks >> i & 1 == 0 {
                        self.wrong("a question nobody waits on".into());
                    }
                }
                Event::Calls(i) => self.called |= 1 << i,
                Event::Lands(i, points) => {
                    let how = if points == 1 { "late" } else { "in time" };
                    self.landed.insert(i, how);
                    let r = &self.h.night.requests[i as usize];
                    let bound = r.to == self.h.node || self.h.order.serve == i;
                    // Somebody got off whom she was not counting on.
                    let node = self.h.node;
                    if let Some(p) = self.promise.as_mut()
                        && (p.place != node || r.to != node)
                    {
                        p.left = NOBODY;
                    }
                    if let Some(p) = self.promise.filter(|p| p.place == self.h.node && bound)
                        && points == 1
                        && !p.warned
                        && p.at < self.h.now
                    {
                        self.wrong("late without a warning".into());
                    }
                }
                _ => {}
            }
        }
    }

    /// Her word against what has happened.
    fn keep(&mut self) {
        let h = &self.h;
        let Some(p) = self.promise else {
            return;
        };
        if h.asks != 0 {
            return;
        }
        if h.dest == NOWHERE {
            let (there, on_time) = (h.node == p.place && h.left == 0, h.now == p.eta);
            let ashore = h.fare(p.ashore, Seat::Aboard).is_none();
            // Whom she sailed for got off on the way, and that is that.
            let done = h.docked && h.seats.get(p.serve as usize) == Some(&Seat::Done);
            let aboard = |i: u8| h.fare(i, Seat::Aboard).is_some();
            if !there && done {
            } else if !there {
                self.wrong("she did not go where she said".into());
            } else if !on_time {
                self.wrong("she came at another time than she said".into());
            } else if !ashore {
                self.wrong("she said they would land, and they did not".into());
            } else if h.docked && p.fetch != NOBODY && !aboard(p.fetch) {
                self.wrong("she did not fetch whom she was sent for".into());
            } else if aboard(p.left) {
                self.wrong("there was a seat after all".into());
            }
            self.promise = None;
        } else if h.now > p.eta {
            self.wrong("the time she gave has passed in silence".into());
            self.promise = None;
        }
    }

    /// Nobody is left aboard at a berth that is theirs.
    fn nobody_is_forgotten(&mut self) {
        let h = &self.h;
        let left = h.docked
            && h.all(Seat::Aboard)
                .any(|(_, r)| r.to == h.node && h.lands(r, h.node, h.now).is_ok());
        let lull = h.quiet > LULL;
        if left {
            self.wrong("somebody was kept aboard at their own stop".into());
        }
        if lull {
            self.wrong("nothing to do for too long".into());
        }
    }
}

/// What is known of people when a watch begins, as the log has it and as it was.
type Past = (u32, BTreeMap<u8, &'static str>);

/// One watch, by somebody between careful and careless.
fn play(night: &Night, title: &str, d: &mut Dice, book: &[Line], past: &mut Past) -> Heard {
    let mut p = Play {
        h: Harbor::new(night),
        mate: Mate {
            book: book.to_vec(),
            past: past.0,
            ..Mate::default()
        },
        went: past.1.clone(),
        called: 0,
        landed: BTreeMap::new(),
        heard: Heard {
            plays: 1,
            ..Heard::default()
        },
        promise: None,
        title,
    };
    let (slack, sense, nerves) = (1 + d.roll(12), d.roll(4), d.roll(60));
    p.news();
    loop {
        while p.h.asks != 0 {
            let i = p.h.asks.trailing_zeros() as u8;
            let yes = d.roll(3) != 0;
            p.h.answer(i, yes);
            p.news();
        }
        p.keep();
        let idle = p.h.dest == NOWHERE;
        if idle && d.roll(slack) == 0 || !idle && d.roll(90) == 0 {
            let mut place = d.byte(PLACES);
            let seats = |s| p.h.all(s).collect::<Vec<_>>();
            let (aboard, waiting) = (seats(Seat::Aboard), seats(Seat::Waiting));
            let mut serve = p.h.serve_for(place);
            if d.roll(5) >= sense {
                // Somebody with a plan.
                if !aboard.is_empty() && (waiting.is_empty() || d.roll(3) != 0) {
                    let (i, r) = aboard[d.roll(aboard.len() as u32) as usize];
                    (place, serve) = (r.to, i);
                } else if !waiting.is_empty() {
                    let (i, r) = waiting[d.roll(waiting.len() as u32) as usize];
                    (place, serve) = (r.from, i);
                }
            }
            for _ in 0..d.roll(3) {
                serve = p.h.next_serve(place, serve, false);
            }
            let mut unless = d.byte(4);
            let fits = |p: &Play| serve != NOBODY || p.h.serves(place, NOBODY);
            if fits(&p) {
                let yes = d.roll(6) != 0;
                p.order(
                    Order {
                        place,
                        serve,
                        unless,
                    },
                    yes,
                );
                // Take her advice, now and then.
                if p.h.plan.verdict == REFUSE && p.h.plan.cause <= TAKEN && d.roll(2) == 0 {
                    unless = p.h.plan.cause;
                    p.order(
                        Order {
                            place,
                            serve,
                            unless,
                        },
                        true,
                    );
                }
            }
        } else if p.h.dest != NOWHERE && d.roll(20 + nerves) == 0 {
            p.h.cancel();
            p.promise = None;
            let s = p.mate.halts(&p.h);
            p.hear(&s);
        }
        if d.roll(30) == 0
            && let Some(s) = p.mate.berth(&p.h, d.byte(PLACES))
        {
            p.hear(&s);
        }
        p.keep();
        if p.h.over() {
            break;
        }
        let on = p.h.tick();
        p.news();
        p.keep();
        p.nobody_is_forgotten();
        if !on {
            break;
        }
    }
    past.0 = remember(past.0, &p.h);
    for (i, r) in night.requests.iter().enumerate() {
        let (i, called) = (i as u8, p.called >> i & 1 != 0);
        if called {
            let how = p.landed.get(&i).copied().unwrap_or("left behind");
            past.1.insert(r.known, how);
        }
    }
    p.heard
}

/// Play many watches on a few threads: half on the nights in the cartridge, and
/// half in weather nobody would write.
fn search(plays: u32, seed: u32, book: &[Line]) -> Heard {
    let mut nights: Vec<(String, Night)> =
        campaign().into_iter().map(|s| (s.title, s.night)).collect();
    nights.extend(
        open_water()
            .into_iter()
            .enumerate()
            .map(|(i, s)| (format!("shift {}", i + 1), s.night)),
    );
    let hands = 4;
    let mut all = Heard::default();
    std::thread::scope(|scope| {
        let nights = &nights;
        let runs: Vec<_> = (0..hands)
            .map(|hand| {
                scope.spawn(move || {
                    let mut heard = Heard::default();
                    for i in 0..plays / hands / 2 {
                        let mut d =
                            Dice(seed.wrapping_add((i * hands + hand).wrapping_mul(7919)) | 1);
                        for _ in 0..4 {
                            d.roll(2);
                        }
                        // Two watches in a row, with one log.
                        let mut past = Past::default();
                        for _ in 0..2 {
                            heard.add(if i % 2 == 0 {
                                let (title, night) = &nights[d.roll(nights.len() as u32) as usize];
                                play(night, title, &mut d, book, &mut past)
                            } else {
                                let night = wild_night(&mut d);
                                play(&night, "a wild night", &mut d, book, &mut past)
                            });
                        }
                    }
                    heard
                })
            })
            .collect();
        for r in runs {
            all.add(r.join().expect("a search ran"));
        }
    });
    all
}

fn report(h: &Heard) -> String {
    h.wrong
        .iter()
        .map(|(what, (n, at))| format!("{n} times: {what}\n    first {at}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn nothing_she_says_is_false() {
    let plays = std::env::var("FERRY_PLAYS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(20_000);
    let h = search(plays, 1931, SAYS);
    println!(
        "{} watches, {} voyages, {} lines, {} new times, {} hints",
        h.plays, h.voyages, h.lines, h.slips, h.hints
    );
    println!("{:?}", h.by_name);
    assert!(h.wrong.is_empty(), "{}", report(&h));
    let silent: Vec<&str> = SAYS
        .iter()
        .map(|l| l.name)
        .filter(|n| !h.by_name.contains_key(n))
        .collect();
    assert!(silent.is_empty(), "never heard: {silent:?}");
}

/// Her lines with one change.
fn with(change: impl Fn(&mut Vec<Line>)) -> Vec<Line> {
    let mut book = SAYS.to_vec();
    change(&mut book);
    book
}

fn line<'a>(book: &'a mut [Line], name: &str) -> &'a mut Line {
    book.iter_mut().find(|l| l.name == name).expect(name)
}

/// Lines that are false now and then, most of them out of an older version.
/// The search has to hear every one.
#[test]
fn a_false_line_is_caught() {
    type Plant = (&'static str, Vec<Line>, &'static str);
    let plants: [Plant; 9] = [
        (
            "a hint that helps nobody",
            with(|b| line(b, "HINT_FOG").need = F_NO | F_FOG),
            "HINT_FOG is false",
        ),
        (
            "the bridge, for any trouble with the tide",
            with(|b| {
                line(b, "TIDE_LOW").need = F_HERE | F_TIDE;
                line(b, "TIDE_HIGH").need = F_TIDE;
            }),
            "TIDE_HIGH is false",
        ),
        (
            "ten minutes lost, at a berth",
            with(|b| line(b, "ANCHOR").need = 0),
            "ANCHOR is false",
        ),
        (
            "a new arrival kept quiet",
            with(|b| b.retain(|l| l.topic != "SLIPS" && l.topic != "WARN")),
            "she came at another time than she said",
        ),
        (
            "a deadline missed and not mentioned",
            with(|b| b.retain(|l| !l.name.contains("LATE") || l.topic == "LANDS")),
            "late without a warning",
        ),
        (
            "a taken berth called free",
            with(|b| b.retain(|l| l.name != "LOG_BOOK_SHIP")),
            "LOG_BOOK is false",
        ),
        (
            "nowhere else, when there is",
            with(|b| b.retain(|l| !l.name.starts_with("HINT"))),
            "NO_OTHER is false",
        ),
        (
            "in good time, when it was late",
            with(|b| {
                b.retain(|l| l.name != "LANDS_LATE");
                line(b, "LANDS_NEAR").need = 0;
            }),
            "LANDS_NEAR is false",
        ),
        (
            "a seat promised with two aboard",
            with(|b| line(b, "NO_SEAT").need = F_FETCH),
            "NO_SEAT is false",
        ),
    ];
    for (what, book, want) in plants {
        let h = search(2_000, 77, &book);
        let caught = h.wrong.get(want).map_or(0, |w| w.0);
        println!("{what}: {want}, {caught} times in {} watches", h.plays);
        assert!(caught > 0, "{what} was not caught\n{}", report(&h));
    }
}
