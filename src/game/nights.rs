//! The campaign: eight authored nights, and the open-water shifts.

use super::paint::speck;
use super::rules::*;

/// A person or a load, and how the radio tells it.
pub struct Fare {
    pub request: Request,
    pub name: String,
    pub card: String,
}

pub struct Shift {
    pub title: String,
    pub night: Night,
    pub fares: Vec<Fare>,
    pub brief: Vec<&'static str>,
    pub won: &'static str,
    /// Said on a card with no star, and the same when the keeper has landed.
    pub lost: &'static str,
    pub lost_lit: &'static str,
    pub song: u8,
}

/// What the card says about where somebody may land. It states
/// `Harbor::lands` in words, and a test reads it back.
pub fn rule(r: &Request) -> String {
    let to = format!("\x01{}\x02", super::text::PLACES[r.to as usize]);
    if r.strict {
        return format!("Only {to} will do.");
    }
    match (r.need, r.to) {
        (DOCTOR, INFIRMARY) => format!("{to}, or East Pier."),
        (DOCTOR, EAST) => format!("{to}, or the Infirmary."),
        (TRAIN, QUAY) => format!("{to}, or Salt Halt."),
        (TRAIN, HALT) => format!("{to}, or Town Quay."),
        (HOME, _) => format!("{to}, or any other hearth."),
        (CARGO, HALT) => format!("{to}, Town Quay. East Pier in a flood."),
        (CARGO, _) => "\x01Town Quay\x02, or East Pier in a flood.".into(),
        _ => panic!("no words for a reason that {to} does not serve"),
    }
}

/// Tide height at a minute: a sine about `base`, in units of 1/32 level.
struct Tide {
    base: f32,
    amp: f32,
    /// Minute of the first high water, and the time between two.
    high: f32,
    period: f32,
}

fn night(
    tide: Tide,
    fog: &[(u16, u8)],
    taken: &[(u8, u16, u16)],
    dark: &[(u16, u16)],
    rain: bool,
    fares: &[Fare],
) -> Night {
    let mut n = Night {
        tide: [0; TABLE],
        fog: [NO_FOG; TABLE],
        taken: [0; TABLE],
        flags: [LAMP; TABLE],
        requests: fares.iter().map(|f| f.request.clone()).collect(),
    };
    for t in 0..TABLE {
        let m = t as u16;
        let a = (t as f32 - tide.high) / tide.period * std::f32::consts::TAU;
        n.tide[t] = (tide.base + tide.amp * a.cos()).round().clamp(0.0, 159.0) as u8;
        for w in fog.windows(2) {
            let ((t0, x0), (t1, x1)) = (w[0], w[1]);
            if (t0..=t1).contains(&m) {
                let k = f32::from(m - t0) / f32::from((t1 - t0).max(1));
                n.fog[t] = (f32::from(x0) + (f32::from(x1) - f32::from(x0)) * k).round() as u8;
            }
        }
        if let Some((end, x)) = fog.last().filter(|f| m >= f.0) {
            debug_assert!(*end <= m);
            n.fog[t] = *x;
        }
        for (p, from, to) in taken {
            if (*from..*to).contains(&m) {
                n.taken[t] |= 1 << p;
            }
        }
        if dark.iter().any(|(a, b)| (*a..*b).contains(&m)) {
            n.flags[t] &= !LAMP;
        }
        if rain {
            n.flags[t] |= RAIN;
        }
    }
    n
}

#[derive(Clone, Copy, PartialEq)]
enum Ask {
    Any,
    Only,
    Keeper,
}
use Ask::{Any, Keeper, Only};

#[allow(clippy::too_many_arguments)]
fn fare(
    name: &str,
    from: u8,
    to: u8,
    need: u8,
    ask: Ask,
    appears: u16,
    due: u16,
    card: &str,
) -> Fare {
    Fare {
        request: Request {
            from,
            to,
            need,
            strict: ask != Any,
            keeper: ask == Keeper,
            appears,
            due,
        },
        name: name.into(),
        card: card.into(),
    }
}

const CALM: [(u16, u8); 1] = [(0, NO_FOG)];

pub fn campaign() -> Vec<Shift> {
    let mut out = Vec::new();
    let mut add = |title: &str,
                   song: u8,
                   night: Night,
                   fares: Vec<Fare>,
                   brief: &[&'static str],
                   won: &'static str,
                   lost: &'static str| {
        out.push(Shift {
            title: title.into(),
            night,
            fares,
            brief: brief.to_vec(),
            won,
            lost,
            lost_lit: lost,
            song,
        });
    };

    let f = vec![
        fare(
            "Mrs Oake",
            QUAY,
            FORT,
            HOME,
            Any,
            0,
            70,
            "Keeps the fort garden, and talks to it.",
        ),
        fare(
            "Nurse Pell",
            FORT,
            INFIRMARY,
            DOCTOR,
            Any,
            30,
            110,
            "On shift at ten, and never yet late.",
        ),
        fare(
            "Sam",
            INFIRMARY,
            HALT,
            TRAIN,
            Any,
            75,
            170,
            "Stitched up, cheerful, and no luggage.",
        ),
        fare(
            "Lamp oil",
            HALT,
            QUAY,
            CARGO,
            Any,
            130,
            240,
            "Four drums off the train, one dented.",
        ),
    ];
    add(
        "First Watch",
        1,
        night(
            Tide {
                base: 72.0,
                amp: 6.0,
                high: 60.0,
                period: 300.0,
            },
            &CALM,
            &[],
            &[],
            false,
            &f,
        ),
        f,
        &[
            "Evening, Dispatch. I am Wren, mate of the \x01Marigold\x02. I steer. You say where.",
            "Point at a berth and press \x01A\x02. Say where and why, and say it true. I can see who is aboard.",
            "I answer with a plan, and nothing moves until you say yes. I carry \x01two\x02 at a time.",
            "The clock waits while you read or point. Hold \x01R\x02 to run it. We go off watch at \x01one\x02.",
            "\x01SELECT\x02 lists who needs us. \x01L\x02 turns to the next card at a berth.",
        ],
        "All quiet, all ashore. You have a good voice for this, Dispatch.",
        "We can do better than that. Shall we take that watch again?",
    );

    let f = vec![
        fare(
            "Old Brandt",
            QUAY,
            MARSH,
            HOME,
            Any,
            0,
            60,
            "Marsh man. Smells of eels and is one.",
        ),
        fare(
            "Eel boxes",
            HALT,
            QUAY,
            CARGO,
            Any,
            10,
            120,
            "Live, for the morning market. It kicks.",
        ),
        fare(
            "Ida and child",
            QUAY,
            MARSH,
            HOME,
            Only,
            60,
            240,
            "Her mother has the kettle on.",
        ),
        fare(
            "Brother Anselm",
            INFIRMARY,
            HALT,
            TRAIN,
            Any,
            90,
            200,
            "Has the sleeper to catch, and a flask.",
        ),
        fare(
            "Reed cutter",
            MARSH,
            QUAY,
            HOME,
            Any,
            170,
            290,
            "Done for the day, and mud to the knees.",
        ),
    ];
    add(
        "Low Water",
        1,
        night(
            Tide {
                base: 56.0,
                amp: 38.0,
                high: 190.0,
                period: 380.0,
            },
            &CALM,
            &[],
            &[],
            false,
            &f,
        ),
        f,
        &[
            "See the mud? The board on the right is the water. The \x01flats\x02 want it at blue, the \x01marsh creek\x02 at green.",
            "I carry the tide table. If you say nothing else, I will wait for the water.",
            "But say \x01unless the tide shuts it\x02 and I may turn to another berth for the same reason.",
            "A turn you gave me leave for counts \x01in full\x02. Changing your mind for them counts less.",
            "Some folk do not mind where they land. Some mind very much. Read the card.",
        ],
        "Everyone ashore, and the tide none the wiser. Nicely judged.",
        "Once more, and watch the board on the right.",
    );

    let f = vec![
        fare(
            "Dr Hale",
            QUAY,
            FORT,
            HOME,
            Any,
            0,
            60,
            "Off duty at last. Asleep on her feet.",
        ),
        fare(
            "Radio parts",
            QUAY,
            LIGHT,
            CARGO,
            Only,
            20,
            190,
            "Valves for the light, packed in straw.",
        ),
        fare(
            "The Misses Lund",
            FORT,
            HALT,
            TRAIN,
            Any,
            95,
            128,
            "Two sisters, one trunk, no agreement.",
        ),
        fare(
            "Pilot Roe",
            LIGHT,
            HALT,
            TRAIN,
            Any,
            90,
            240,
            "Cold, wet, and owed a train.",
        ),
        fare(
            "Nurse Pell",
            HALT,
            INFIRMARY,
            DOCTOR,
            Any,
            150,
            285,
            "Called back in. They are short of hands.",
        ),
        fare(
            "Night porter",
            INFIRMARY,
            FORT,
            HOME,
            Any,
            150,
            180,
            "On his feet since noon.",
        ),
    ];
    add(
        "Fog on the Roads",
        2,
        night(
            Tide {
                base: 74.0,
                amp: 8.0,
                high: 120.0,
                period: 300.0,
            },
            &[
                (0, 255),
                (50, 244),
                (90, 150),
                (150, 120),
                (210, 190),
                (260, 255),
            ],
            &[],
            &[],
            false,
            &f,
        ),
        f,
        &[
            "Fog tonight. It comes off the sea and it does not read my table.",
            "While the \x01light\x02 turns I can feel my way through it, at half speed.",
            "Say \x01unless fog shuts it\x02 and I will keep to clear water instead, if the reason allows.",
        ],
        "Fog or no fog, everyone ashore. The rocks can keep their breath.",
        "Let us take that night again, and be away before the white comes in.",
    );

    let f = vec![
        fare(
            "Timber",
            HALT,
            QUAY,
            CARGO,
            Any,
            0,
            100,
            "Planks for the yard, still wet.",
        ),
        fare(
            "Mr Finch",
            QUAY,
            INFIRMARY,
            DOCTOR,
            Any,
            0,
            90,
            "Chest pains, and making jokes.",
        ),
        fare(
            "Choir",
            QUAY,
            HALT,
            TRAIN,
            Any,
            60,
            190,
            "Nine voices, one ticket.",
        ),
        fare(
            "Ice crates",
            FORT,
            EAST,
            CARGO,
            Any,
            100,
            220,
            "For the east shed, if it were allowed.",
        ),
        fare(
            "Mrs Oake",
            HALT,
            FORT,
            HOME,
            Only,
            130,
            270,
            "The goat is loose in the cabbages.",
        ),
        fare(
            "Dr Hale",
            FORT,
            EAST,
            DOCTOR,
            Any,
            170,
            285,
            "A fall at the east shed.",
        ),
    ];
    add(
        "Somebody Else's Berth",
        1,
        night(
            Tide {
                base: 74.0,
                amp: 14.0,
                high: 200.0,
                period: 400.0,
            },
            &CALM,
            &[(QUAY, 20, 85), (HALT, 85, 190)],
            &[],
            false,
            &f,
        ),
        f,
        &[
            "Two coasters in tonight, and they take the berths they like, whenever they like.",
            "Say \x01unless it is taken\x02 and I will find another berth for the same reason.",
            "And \x01East Pier\x02 is kept clear for the medic. I will not lay cargo there, whoever asks.",
        ],
        "Everyone ashore, and not one crate on the medic's pier. That is down to you.",
        "Shall we try again, with sharper elbows?",
    );

    let f = vec![
        fare(
            "Keeper Ede",
            QUAY,
            LIGHT,
            HOME,
            Keeper,
            0,
            120,
            "He has the spare lamp in his coat.",
        ),
        fare(
            "Nell",
            QUAY,
            FORT,
            HOME,
            Any,
            10,
            200,
            "She has walked home in worse.",
        ),
        fare(
            "Telegram boy",
            HALT,
            FORT,
            HOME,
            Only,
            70,
            230,
            "One letter, for one hand.",
        ),
        fare(
            "Mr Finch",
            FORT,
            INFIRMARY,
            DOCTOR,
            Any,
            120,
            240,
            "Not joking now.",
        ),
        fare(
            "Pilot Roe",
            EAST,
            QUAY,
            HOME,
            Any,
            140,
            290,
            "Soaked through, and proud of it.",
        ),
    ];
    add(
        "The Lamp Is Out",
        2,
        night(
            Tide {
                base: 72.0,
                amp: 12.0,
                high: 40.0,
                period: 420.0,
            },
            &[
                (0, 196),
                (20, 232),
                (56, 240),
                (80, 176),
                (110, 104),
                (230, 128),
                (290, 200),
            ],
            &[],
            &[(0, 400)],
            false,
            &f,
        ),
        f,
        &[
            "Look at the rock. No light. The lamp failed at dusk and the fog knows it.",
            "Without the light I will not enter fog at all. Not for you, not for anyone.",
            "Old \x01Ede\x02 has a spare lamp. There is a gap in the bank now. It will not last.",
        ],
        "Did you see it come round? I have never been so glad to be dazzled.",
        "The rock is still dark. Ede and his lamp first, I think. Again?",
    );

    let f = vec![
        fare(
            "Baker's flour",
            QUAY,
            HALT,
            CARGO,
            Any,
            0,
            110,
            "Forty sacks. Keep it out of the rain.",
        ),
        fare(
            "Mrs Lund",
            QUAY,
            INFIRMARY,
            DOCTOR,
            Any,
            20,
            120,
            "The baby will not wait for the bridge.",
        ),
        fare(
            "Old Brandt",
            MARSH,
            FORT,
            HOME,
            Any,
            40,
            190,
            "The sea is in his kitchen.",
        ),
        fare(
            "Dr Hale",
            INFIRMARY,
            EAST,
            DOCTOR,
            Any,
            60,
            200,
            "The overflow beds are at the east shed.",
        ),
        fare(
            "Sand bags",
            HALT,
            EAST,
            CARGO,
            Any,
            110,
            250,
            "To shore up the pier.",
        ),
        fare(
            "Ida and child",
            FORT,
            QUAY,
            HOME,
            Any,
            95,
            180,
            "The child has counted every gull.",
        ),
    ];
    add(
        "Spring Tide",
        3,
        night(
            Tide {
                base: 84.0,
                amp: 36.0,
                high: 130.0,
                period: 300.0,
            },
            &CALM,
            &[],
            &[],
            true,
            &f,
        ),
        f,
        &[
            "Spring tide, and rain behind it. At orange on the board the \x01quay\x02 and the \x01marsh\x02 go under.",
            "The bridge is no good either. At the top of the tide I would take the funnel off.",
            "When the quay floods, the medic rule lifts and \x01East Pier\x02 takes anyone. That is the law, not me.",
        ],
        "Everyone ashore, and dry to the ankle at least. Good work.",
        "Dry your boots. We go again.",
    );

    let f = vec![
        fare(
            "Dr Hale",
            QUAY,
            FORT,
            DOCTOR,
            Only,
            0,
            70,
            "There is fever at the fort.",
        ),
        fare(
            "Dr Amsel",
            HALT,
            INFIRMARY,
            DOCTOR,
            Any,
            10,
            100,
            "New in town, and lost already.",
        ),
        fare(
            "Blood chest",
            INFIRMARY,
            FORT,
            DOCTOR,
            Only,
            70,
            165,
            "Cold box, red tape. Do not shake.",
        ),
        fare(
            "Mail",
            QUAY,
            HALT,
            TRAIN,
            Any,
            80,
            200,
            "Nine bags for the night train.",
        ),
        fare(
            "Nell",
            FORT,
            MARSH,
            HOME,
            Any,
            120,
            240,
            "Fever broken, and hungry.",
        ),
        fare(
            "Dr Hale",
            FORT,
            EAST,
            DOCTOR,
            Any,
            190,
            292,
            "No sleep for the doctor. East ward next.",
        ),
    ];
    add(
        "Two Doctors",
        2,
        night(
            Tide {
                base: 62.0,
                amp: 30.0,
                high: 10.0,
                period: 330.0,
            },
            &[(0, 255), (100, 250), (150, 165), (230, 150), (290, 220)],
            &[(HALT, 120, 190), (INFIRMARY, 45, 95)],
            &[],
            false,
            &f,
        ),
        f,
        &[
            "There is fever at the fort and two doctors on the wrong shores.",
            "A coaster is in the river, the tide is going and fog is due by half past ten.",
            "I know your voice by now. I will put up the exception you use most. Change it when I am wrong.",
        ],
        "Both doctors, one boat, and everyone where they should be.",
        "I want that one back. Do you?",
    );

    let f = vec![
        fare(
            "Keeper Ede",
            QUAY,
            LIGHT,
            HOME,
            Keeper,
            0,
            190,
            "The gale has his window out.",
        ),
        fare(
            "Mrs Oake",
            FORT,
            HALT,
            HOME,
            Any,
            10,
            110,
            "Leaving the fort. The goat is coming.",
        ),
        fare(
            "Dr Amsel",
            QUAY,
            EAST,
            DOCTOR,
            Any,
            40,
            150,
            "Two hurt at the east shed.",
        ),
        fare(
            "Flares",
            HALT,
            LIGHT,
            CARGO,
            Only,
            60,
            210,
            "If the lamp goes, these are the lamp.",
        ),
        fare(
            "The Misses Lund",
            EAST,
            INFIRMARY,
            DOCTOR,
            Any,
            120,
            250,
            "One cough between them.",
        ),
        fare(
            "Sam",
            HALT,
            QUAY,
            HOME,
            Any,
            150,
            270,
            "Wants to be useful. Or asleep.",
        ),
        fare(
            "Your own supper",
            QUAY,
            FORT,
            HOME,
            Any,
            200,
            295,
            "I packed it. It is still warm.",
        ),
    ];
    add(
        "The Long Night",
        3,
        night(
            Tide {
                base: 86.0,
                amp: 34.0,
                high: 110.0,
                period: 260.0,
            },
            &[
                (0, 255),
                (40, 255),
                (90, 190),
                (130, 190),
                (170, 90),
                (240, 120),
                (290, 210),
            ],
            &[(HALT, 90, 130)],
            &[(85, 400)],
            true,
            &f,
        ),
        f,
        &[
            "Glass is falling, Dispatch. Rain, a spring tide and the bank standing off the rock.",
            "If the \x01lamp\x02 goes, Ede has to be out there. I would carry him first, but it is your watch.",
            "Whatever comes, I will tell you what I can do and what I will not. Ready when you are.",
        ],
        "It is getting light. Look at that. Every lamp in town is still on.",
        "That night is not having the last word. Again?",
    );
    out[4].lost_lit = "The light is back, at least. Now the rest of them. Again?";
    out
}

const WHO: [(&str, u8, &str); 16] = [
    ("Nurse Pell", DOCTOR, "On shift, and never yet late."),
    ("Dr Amsel", DOCTOR, "Still learning which pier is which."),
    ("Mr Finch", DOCTOR, "Chest pains, and making jokes."),
    ("Medicine", DOCTOR, "Small bottles. Mind the swell."),
    ("The choir", TRAIN, "Nine voices, one ticket."),
    ("Pilot Roe", TRAIN, "Cold, wet, and owed a train."),
    ("Mail", TRAIN, "Six bags, and one is ticking."),
    ("A bride", TRAIN, "A day early, or a year late."),
    ("Mrs Oake", HOME, "The goat has been at the door again."),
    ("Nell", HOME, "She has walked home in worse."),
    ("Old Brandt", HOME, "Says the tide is late. It is not."),
    ("Two cousins", HOME, "One map between them, upside down."),
    (
        "Eel boxes",
        CARGO,
        "Live, for the morning market. It kicks.",
    ),
    ("Lamp oil", CARGO, "Four drums, one dented."),
    ("Timber", CARGO, "Planks for the yard, still wet."),
    ("A piano", CARGO, "Out of tune, and heavier than it looks."),
];

pub const SHIFTS: usize = 24;

/// A generated shift. The seed fixes everything, and the packer keeps only
/// shifts that the solver can finish.
fn open_shift(seed: u32) -> Shift {
    let roll = |k: i32, n: u32| (speck(k, 7, seed) * n as f32 * 0.9999) as u32;
    let mut fares = Vec::new();
    let mut used = Vec::new();
    for i in 0..6i32 {
        let mut who = roll(100 + i, 16) as usize;
        while used.contains(&who) {
            who = (who + 1) % 16;
        }
        used.push(who);
        let (name, need, word) = WHO[who];
        let goals: Vec<u8> = (0..PLACES as u8)
            .filter(|p| SERVES[*p as usize] >> need & 1 != 0 && !(need == CARGO && *p == EAST))
            .collect();
        let to = goals[roll(200 + i, goals.len() as u32) as usize];
        let mut from = [QUAY, HALT, FORT, QUAY, EAST, INFIRMARY][roll(300 + i, 6) as usize];
        if from == to {
            from = if to == QUAY { HALT } else { QUAY };
        }
        let appears = i as u16 * 32 + roll(400 + i, 20) as u16;
        let due = (appears + 85 + roll(500 + i, 50) as u16).min(292);
        let only = roll(600 + i, 4) == 0;
        fares.push(fare(
            name,
            from,
            to,
            need,
            if only { Only } else { Any },
            appears,
            due,
            word,
        ));
    }
    let weather = roll(1, 4);
    let tide = Tide {
        base: 60.0 + roll(2, 24) as f32,
        amp: 14.0 + roll(3, 26) as f32,
        high: roll(4, 300) as f32,
        period: 260.0 + roll(5, 160) as f32,
    };
    let edge = 110 + roll(6, 80) as u8;
    let at = 40 + roll(8, 120) as u16;
    let fog: Vec<(u16, u8)> = if weather & 1 == 1 {
        vec![
            (0, 255),
            (at, 250),
            (at + 40, edge),
            (at + 90, edge),
            (at + 130, 255),
        ]
    } else {
        CALM.to_vec()
    };
    let busy = [QUAY, HALT, INFIRMARY][roll(9, 3) as usize];
    let from = 30 + roll(10, 150) as u16;
    let night = night(
        tide,
        &fog,
        &[(busy, from, from + 60)],
        &[],
        weather == 2,
        &fares,
    );
    Shift {
        title: "Open Water".into(),
        night,
        fares,
        brief: vec!["No orders from town tonight. Just us, the board and whoever turns up."],
        won: "That was a good shift. I have kept the card.",
        lost: "A ragged shift. The harbor forgives. It always does.",
        lost_lit: "A ragged shift. The harbor forgives. It always does.",
        song: [1, 2, 3, 2][weather as usize],
    }
}

/// Play the best sequence of orders a beam search can find.
/// Returns the points and the orders with the minute each was given.
pub fn solve(night: &Night, width: usize) -> (u16, Vec<(u16, Order)>) {
    search(night, width, 4, true)
}

/// The same search by a dispatcher who only ever asks for the berth on the
/// card, with or without leave to turn.
pub fn solve_by_the_card(night: &Night, width: usize, leave: bool) -> u16 {
    search(night, width, if leave { 4 } else { 1 }, false).0
}

fn search(night: &Night, width: usize, exceptions: u8, swap: bool) -> (u16, Vec<(u16, Order)>) {
    let mut beam = vec![(Harbor::new(night), Vec::new())];
    let mut best: (u16, Vec<(u16, Order)>) = (0, Vec::new());
    while !beam.is_empty() {
        let mut next: Vec<(Harbor, Vec<(u16, Order)>)> = Vec::new();
        for (h, log) in &beam {
            let mut options: Vec<Option<Order>> = vec![None];
            for (i, r) in night.requests.iter().enumerate() {
                let order = |place, unless| {
                    Some(Order {
                        place,
                        why: r.need,
                        unless,
                    })
                };
                match h.seats[i] {
                    Seat::Waiting if r.from != h.node => options.push(order(r.from, 0)),
                    Seat::Aboard => {
                        options.extend((0..exceptions).map(|u| order(r.to, u)));
                        options.extend(
                            (0..PLACES as u8)
                                .filter(|p| swap && *p != r.to && !r.strict)
                                .filter(|p| h.swaps(*p, r.need))
                                .map(|p| order(p, 0)),
                        );
                    }
                    _ => {}
                }
            }
            options.extend([QUAY, FORT, HALT].into_iter().filter_map(|place| {
                let why = (0..4).find(|w| h.honest(place, *w))?;
                Some(Some(Order {
                    place,
                    why,
                    unless: 0,
                }))
            }));
            for o in options {
                let mut h = h.clone();
                let mut log = log.clone();
                h.events.clear();
                let mut running = true;
                if let Some(o) = o {
                    if h.send(o).verdict == REFUSE {
                        continue;
                    }
                    log.push((h.now, o));
                    while running && h.dest != NOWHERE {
                        running = h.tick();
                    }
                } else {
                    for _ in 0..8 {
                        running = running && h.tick();
                    }
                }
                let early = h.points == best.0 && log.len() < best.1.len();
                if h.points > best.0 || early {
                    best = (h.points, log.clone());
                }
                if running {
                    next.push((h, log));
                }
            }
        }
        // Landed points first, then seats filled, then the clock.
        next.sort_by_key(|(h, log)| {
            let aboard = h.seats.iter().filter(|s| **s == Seat::Aboard).count() as i32;
            (
                i32::from(h.now) - i32::from(h.points) * 55 - aboard * 22,
                log.len(),
            )
        });
        next.dedup_by(|a, b| {
            (a.0.now, a.0.node, a.0.points, a.0.seats) == (b.0.now, b.0.node, b.0.points, b.0.seats)
        });
        next.truncate(width);
        beam = next;
    }
    best
}

/// A night with a dispatcher who knows only the present: the nearest caller
/// first, then the berth on the most pressing card. With `leave`, each order
/// names the trouble most likely at that berth. Returns points and minutes at
/// sea or at anchor.
pub fn by_ear(night: &Night, leave: bool) -> (u16, u16) {
    let mut h = Harbor::new(night);
    let mut busy = 0;
    let foggy = night.fog.iter().any(|x| *x < NO_FOG);
    loop {
        if h.dest == NOWHERE && h.left == 0 {
            let fares = || night.requests.iter().zip(&h.seats);
            let aboard = fares().filter(|(_, s)| **s == Seat::Aboard);
            let waiting = fares().filter(|(r, s)| **s == Seat::Waiting && r.from != h.node);
            let full = aboard.clone().count() == SEATS;
            let fetch = waiting
                .filter(|_| !full)
                .min_by_key(|(r, _)| h.route(h.node, h.now, r.from, true).0)
                .map(|(r, _)| (r.from, r.need));
            let carry = aboard
                .min_by_key(|(r, _)| r.due)
                .map(|(r, _)| (r.to, r.need));
            let tries = [carry, fetch];
            for (place, why) in tries.into_iter().flatten() {
                let unless = match place {
                    _ if !leave => CLEAR,
                    QUAY | INFIRMARY | MARSH => TIDE,
                    _ if foggy => FOG,
                    _ => TAKEN,
                };
                let plan = h.send(Order { place, why, unless });
                if plan.verdict != REFUSE {
                    break;
                }
                let other = Order {
                    place: plan.place,
                    why,
                    unless,
                };
                if carry == Some((place, why))
                    && plan.place != NOWHERE
                    && h.send(other).verdict != REFUSE
                {
                    break;
                }
            }
        }
        busy += u16::from(h.left > 0 || h.dest != NOWHERE);
        if !h.tick() {
            return (h.points, busy);
        }
    }
}

/// Every open-water shift in the cartridge, each proved by the solver.
pub fn open_water() -> Vec<Shift> {
    (1..)
        .map(open_shift)
        .filter(|s| solve(&s.night, 40).0 >= 14)
        .take(SHIFTS)
        .collect()
}

/// The best card the solver finds for each shift, worked out side by side.
pub fn best_cards(shifts: &[Shift]) -> Vec<u16> {
    let hands = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
    std::thread::scope(|scope| {
        shifts
            .chunks(shifts.len().div_ceil(hands).max(1))
            .map(|part| {
                scope.spawn(|| {
                    part.iter()
                        .map(|s| solve(&s.night, 120).0)
                        .collect::<Vec<u16>>()
                })
            })
            .collect::<Vec<_>>()
            .into_iter()
            .flat_map(|h| h.join().expect("the solver ran"))
            .collect()
    })
}

/// Flags for the tide board: making, ebbing, or neither at slack water.
pub const MAKING: u8 = 4;
pub const EBBING: u8 = 8;

/// Which way the tide runs, minute by minute: the twelve minutes ahead against
/// the twelve behind. Heights are whole steps, so it takes a clear run to leave
/// slack water and a clear stop to come back to it.
pub fn streams(night: &Night) -> Vec<u8> {
    let sum = |r: &[u8]| r.iter().map(|h| i32::from(*h)).sum::<i32>();
    let run = |t: usize| {
        let t = t.clamp(12, TABLE - 12);
        sum(&night.tide[t..t + 12]) - sum(&night.tide[t - 12..t])
    };
    let mut now = 0;
    (0..TABLE)
        .map(|t| {
            let d = run(t);
            let way = if d > 0 { MAKING } else { EBBING };
            if d.abs() > 30 {
                now = way;
            } else if d.abs() < 12 || way != now {
                now = 0;
            }
            now
        })
        .collect()
}

/// Where the first request keeps the number of its face.
pub const TABLE_LOOK: usize = TABLE * 4 + 5;

/// A night as the cartridge holds it: four minute tables, then the requests.
/// `book` numbers a fare's name, card and landing rule.
pub fn table(night: &Night, mut book: impl FnMut(usize) -> [u16; 3]) -> Vec<u8> {
    let mut out = Vec::new();
    for t in [&night.tide, &night.fog, &night.taken] {
        out.extend(t);
    }
    out.extend(night.flags.iter().zip(streams(night)).map(|(f, s)| f | s));
    for (i, r) in night.requests.iter().enumerate() {
        let [name, card, rule] = book(i);
        out.extend([r.from, r.to, r.need, r.strict.into(), r.keeper.into(), 0]);
        for v in [r.appears, r.due, name, card, rule] {
            out.extend(v.to_le_bytes());
        }
    }
    out.resize(TABLE * 4 + MAX_REQUESTS * 16, 0);
    out.push(night.requests.len() as u8);
    out
}

/// Points needed for one, two and three stars.
pub fn marks(best: u16) -> [u16; 3] {
    [
        best.div_ceil(2),
        (best * 3).div_ceil(4),
        (best * 9).div_ceil(10),
    ]
}
