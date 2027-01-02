//! The campaign: eight authored nights, and the open-water shifts.

use super::echo::{self, ECHOES};
use super::habits;
use super::paint::speck;
use super::rules::*;
use std::collections::BTreeSet;

/// A person or a load, and how the radio tells it.
#[derive(Clone)]
pub struct Fare {
    pub request: Request,
    pub name: String,
    pub card: String,
}

#[derive(Clone)]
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

/// What the card says about where somebody may land. It is written from the
/// landing rule itself, and a test reads it back. That nobody wants to land
/// where they started is said where it might be taken for a choice.
pub fn rule(r: &Request) -> String {
    let name = |p: u8| super::text::PLACES[p as usize];
    let to = format!("\x01{}\x02", name(r.to));
    let wet = |p: u8| p == EAST && r.need != DOCTOR;
    let other: Vec<u8> = (0..PLACES as u8)
        .filter(|p| {
            *p != r.to && *p != r.from && !r.strict && SERVES[*p as usize] >> r.need & 1 != 0
        })
        .collect();
    match other[..] {
        [] if wet(r.to) => format!("{to}, and only in a flood."),
        [] => format!("Only {to} will do."),
        _ if r.need == HOME && SERVES[r.from as usize] >> HOME & 1 != 0 => {
            format!("{to}, or any hearth but {}.", name(r.from))
        }
        _ if r.need == HOME => format!("{to}, or any other hearth."),
        [p] if wet(p) => format!("{to}. {} in a flood.", name(p)),
        [p] if wet(r.to) => format!("{to} in a flood. If not, {}.", name(p)),
        [p] => format!("{to}, or {}.", name(p)),
        [p, q] if wet(q) => format!("{to}, {}. {} in a flood.", name(p), name(q)),
        _ => panic!("no words for {other:?}"),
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
        open: false,
        spare: 0,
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
            known: known(name),
            odd: usual(known(name)).is_some_and(|u| u != need),
            echo: NOBODY,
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
                   mut night: Night,
                   mut fares: Vec<Fare>,
                   brief: &[&'static str],
                   won: &'static str,
                   lost: &'static str| {
        for i in 0..fares.len() {
            let name = &fares[i].name;
            let trip = fares[..i].iter().filter(|f| f.name == *name).count();
            if let Some(e) = echo::find(out.len() + 1, name, trip) {
                night.requests[i].echo = e;
                fares[i].request.echo = e;
            }
        }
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
            "a goat",
            FORT,
            QUAY,
            HOME,
            Any,
            95,
            160,
            "Has eaten the fort garden. Hurry.",
        ),
        fare(
            "lamp oil",
            HALT,
            QUAY,
            CARGO,
            Any,
            110,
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
            "Point at a berth and press \x01A\x02. Say where, and for whom. If it goes wrong, I look after them.",
            "I answer with a plan, and nothing moves until you say yes. I carry \x01two\x02 at a time.",
            "The clock runs while we sail. Lying still, it waits. Hold \x01R\x02 to hurry it, either way. We go off watch at \x01one\x02.",
            "\x01SELECT\x02 lists who needs us, and left or right from there is my log. \x01L\x02 turns to the next card at a berth.",
        ],
        "All quiet, all ashore. You have a good voice for this, Dispatch.",
        "We can do better than that, you and I.",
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
            "eel boxes",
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
            "the reed cutter",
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
            "I carry the tide table. If you say nothing else, I will wait for the water, up to an hour and a half.",
            "But say \x01unless the tide shuts it\x02 and I may turn to another berth that will do for them.",
            "The berth on the card counts \x01three\x02. Another that will do counts \x01two\x02, and late counts one.",
            "Some folk do not mind where they land. Some mind very much. Read the card.",
        ],
        "Everyone ashore, and the tide none the wiser.",
        "The board on the right knew. It always does.",
    );

    let f = vec![
        fare(
            "Dr Hale",
            QUAY,
            FORT,
            HOME,
            Any,
            0,
            85,
            "Off duty at last. Asleep on her feet.",
        ),
        fare(
            "radio parts",
            QUAY,
            LIGHT,
            CARGO,
            Only,
            20,
            90,
            "Valves for the light, packed in straw.",
        ),
        fare(
            "the Misses Lund",
            FORT,
            HALT,
            TRAIN,
            Any,
            85,
            150,
            "Two sisters, one trunk, no agreement.",
        ),
        fare(
            "Pilot Roe",
            LIGHT,
            HALT,
            TRAIN,
            Any,
            45,
            120,
            "Cold, wet, and owed a train.",
        ),
        fare(
            "Nurse Pell",
            FORT,
            EAST,
            DOCTOR,
            Only,
            155,
            240,
            "Called back in. They are short of hands.",
        ),
        fare(
            "the night porter",
            QUAY,
            MARSH,
            HOME,
            Only,
            85,
            170,
            "On his feet since noon.",
        ),
    ];
    add(
        "Fog on the Roads",
        2,
        night(
            Tide {
                base: 77.0,
                amp: 11.0,
                high: 30.0,
                period: 240.0,
            },
            &[
                (0, 255),
                (25, 251),
                (115, 118),
                (170, 144),
                (270, 166),
                (285, 211),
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
            "Say \x01unless fog shuts it\x02 and I will keep to clear water instead, if they can land there.",
        ],
        "Fog or no fog, everyone ashore. The rocks can keep their breath.",
        "We should be away before the white comes in.",
    );

    let f = vec![
        fare(
            "timber",
            FORT,
            QUAY,
            CARGO,
            Any,
            0,
            80,
            "Planks for the yard, still wet.",
        ),
        fare(
            "Mr Finch",
            QUAY,
            INFIRMARY,
            DOCTOR,
            Only,
            30,
            175,
            "Chest pains, and making jokes.",
        ),
        fare(
            "the choir",
            QUAY,
            HALT,
            TRAIN,
            Only,
            35,
            110,
            "Nine voices, one ticket.",
        ),
        fare(
            "Mrs Oake",
            INFIRMARY,
            HALT,
            HOME,
            Any,
            25,
            125,
            "The goat is loose in the cabbages.",
        ),
        fare(
            "ice crates",
            FORT,
            QUAY,
            CARGO,
            Any,
            100,
            170,
            "For the east shed, if it were allowed.",
        ),
        fare(
            "Dr Hale",
            FORT,
            EAST,
            DOCTOR,
            Any,
            85,
            140,
            "A fall at the east shed.",
        ),
    ];
    add(
        "Somebody Else's Berth",
        1,
        night(
            Tide {
                base: 65.0,
                amp: 26.0,
                high: -40.0,
                period: 320.0,
            },
            &CALM,
            &[(QUAY, 40, 90), (HALT, 85, 135)],
            &[],
            false,
            &f,
        ),
        f,
        &[
            "Two coasters in tonight, and they take the berths they like, whenever they like.",
            "I can wait for one to sail. Say \x01unless it is taken\x02 and I will find them another berth instead.",
            "And \x01East Pier\x02 is kept clear for the medic. I will not lay cargo there, whoever asks.",
        ],
        "Everyone ashore, and nobody swore at a coaster. Not out loud.",
        "It was a crowded night. We needed sharper elbows.",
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
            Only,
            20,
            70,
            "She has walked home in worse.",
        ),
        fare(
            "the telegram boy",
            HALT,
            QUAY,
            HOME,
            Only,
            65,
            120,
            "One letter, for one hand.",
        ),
        fare(
            "Mr Finch",
            FORT,
            EAST,
            DOCTOR,
            Any,
            115,
            165,
            "Not joking now.",
        ),
        fare(
            "Pilot Roe",
            EAST,
            QUAY,
            HOME,
            Any,
            120,
            295,
            "Soaked through, and proud of it.",
        ),
    ];
    add(
        "The Lamp Is Out",
        2,
        night(
            Tide {
                base: 63.0,
                amp: 27.0,
                high: 70.0,
                period: 260.0,
            },
            &[
                (0, 216),
                (20, 211),
                (46, 219),
                (85, 184),
                (195, 60),
                (225, 100),
                (325, 168),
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
        "The rock is still dark. Ede and his lamp first, I think.",
    );

    let f = vec![
        fare(
            "the baker's flour",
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
            0,
            140,
            "The sea is in his kitchen.",
        ),
        fare(
            "Dr Hale",
            INFIRMARY,
            EAST,
            DOCTOR,
            Any,
            20,
            195,
            "The overflow beds are at the east shed.",
        ),
        fare(
            "sand bags",
            HALT,
            EAST,
            CARGO,
            Any,
            125,
            260,
            "To shore up the pier.",
        ),
        fare(
            "Ida and child",
            FORT,
            QUAY,
            HOME,
            Any,
            90,
            210,
            "The child has counted every gull.",
        ),
    ];
    add(
        "Spring Tide",
        3,
        night(
            Tide {
                base: 87.0,
                amp: 27.0,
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
        "Everyone ashore, and dry to the ankle at least.",
        "Dry your boots, Dispatch. Mine are on the boiler.",
    );

    let f = vec![
        fare(
            "Dr Hale",
            QUAY,
            FORT,
            DOCTOR,
            Only,
            0,
            60,
            "There is fever at the fort.",
        ),
        fare(
            "Dr Amsel",
            HALT,
            INFIRMARY,
            DOCTOR,
            Any,
            0,
            80,
            "New in town, and lost already.",
        ),
        fare(
            "the blood chest",
            INFIRMARY,
            FORT,
            DOCTOR,
            Only,
            100,
            175,
            "Cold box, red tape. Do not shake.",
        ),
        fare(
            "mail",
            QUAY,
            HALT,
            TRAIN,
            Any,
            80,
            205,
            "Nine bags for the night train.",
        ),
        fare(
            "Nell",
            INFIRMARY,
            MARSH,
            HOME,
            Only,
            0,
            210,
            "Fever broken, and hungry.",
        ),
        fare(
            "Dr Hale",
            FORT,
            EAST,
            DOCTOR,
            Any,
            215,
            270,
            "No sleep for the doctor. East ward next.",
        ),
    ];
    add(
        "Two Doctors",
        2,
        night(
            Tide {
                base: 53.0,
                amp: 33.0,
                high: -65.0,
                period: 290.0,
            },
            &[(0, 255), (85, 235), (200, 157), (240, 202), (305, 223)],
            &[(HALT, 50, 120), (INFIRMARY, 55, 90)],
            &[],
            false,
            &f,
        ),
        f,
        &[
            "There is fever at the fort and two doctors on the wrong shores.",
            "A coaster is due in the river, the tide is on the turn and fog is due by half past ten.",
            "I know your voice by now. I will put up the exception you use most. Change it when I am wrong.",
        ],
        "Both doctors, one boat, and everyone where they should be.",
        "I want that one back.",
    );

    let f = vec![
        fare(
            "Keeper Ede",
            QUAY,
            LIGHT,
            HOME,
            Keeper,
            0,
            185,
            "The gale has his window out.",
        ),
        fare(
            "Mrs Oake",
            FORT,
            HALT,
            HOME,
            Only,
            15,
            110,
            "Leaving the fort. The goat is coming.",
        ),
        fare(
            "Dr Amsel",
            QUAY,
            EAST,
            DOCTOR,
            Any,
            15,
            140,
            "Two hurt at the east shed.",
        ),
        fare(
            "flares",
            HALT,
            LIGHT,
            CARGO,
            Only,
            75,
            155,
            "If the lamp goes, these are the lamp.",
        ),
        fare(
            "the Misses Lund",
            EAST,
            INFIRMARY,
            DOCTOR,
            Only,
            130,
            295,
            "One cough between them.",
        ),
        fare(
            "Sam",
            HALT,
            QUAY,
            HOME,
            Any,
            85,
            155,
            "Wants to be useful. Or asleep.",
        ),
        fare(
            "your own supper",
            QUAY,
            FORT,
            HOME,
            Any,
            180,
            295,
            "I packed it. It is still warm.",
        ),
    ];
    add(
        "The Long Night",
        3,
        night(
            Tide {
                base: 71.0,
                amp: 46.0,
                high: 105.0,
                period: 300.0,
            },
            &[
                (0, 255),
                (60, 255),
                (90, 166),
                (125, 254),
                (185, 60),
                (240, 148),
                (275, 210),
            ],
            &[(HALT, 150, 230)],
            &[(85, 400)],
            true,
            &f,
        ),
        f,
        &[
            "Glass is falling, Dispatch. Rain, a spring tide and the bank standing off the rock.",
            "If the \x01lamp\x02 goes, Ede has to be out there. But take him first and \x01Dr Amsel\x02 will be late, for the quay floods.",
            "Seven names tonight. I have been over it twice, and it \x01can\x02 be done. Not easily.",
            "Whatever comes, I will tell you what I can do and what I will not. Ready when you are.",
        ],
        "Look at that. Every lamp in town is still on, and every one of them is us.",
        "That night is not having the last word.",
    );
    out[4].lost_lit = "The light is back, at least. Now the rest of them.";
    out
}

/// Who turns up in open water, what they travel for, and how their own small
/// story goes from shift to shift.
const WHO: [(&str, u8, [&str; 5]); 16] = [
    (
        "Nurse Pell",
        DOCTOR,
        [
            "On shift soon, and counting the minutes.",
            "Has a letter from the city. Unopened.",
            "The city wants her. She has not said.",
            "Wrote back. Will not say what.",
            "She is staying. She told me first.",
        ],
    ),
    (
        "Dr Amsel",
        DOCTOR,
        [
            "Still learning which pier is which.",
            "Has drawn a map. It is mostly right.",
            "Delivered twins in a waiting room.",
            "Somebody paid in eels.",
            "Knows every pier. Asks anyway.",
        ],
    ),
    (
        "Mr Finch",
        DOCTOR,
        [
            "Chest pains, and making jokes.",
            "New pills. Old jokes.",
            "Walks to the boat now, for his heart.",
            "Jokes about Nurse Pell. Kind ones.",
            "Nearly well. He nearly cried.",
        ],
    ),
    (
        "medicine",
        DOCTOR,
        [
            "Small bottles. Mind the swell.",
            "For a fever. It is going down.",
            "Cough mixture, forty bottles of it.",
            "Half the order. It is a quiet winter.",
            "One box. Hardly anybody is ill.",
        ],
    ),
    (
        "the choir",
        TRAIN,
        [
            "Nine voices, one ticket.",
            "Eight voices. The bass has a cold.",
            "The bass is back, and flat.",
            "They have a contest in the city.",
            "Second place. They sang all the way.",
        ],
    ),
    (
        "Pilot Roe",
        TRAIN,
        [
            "Cold, wet, and owed a train.",
            "The train was late. Roe was not.",
            "Has a niece at the end of the line.",
            "Taking the niece a ship in a bottle.",
            "The niece wants to be a pilot now.",
        ],
    ),
    (
        "mail",
        TRAIN,
        [
            "Six bags, and one is ticking.",
            "It was an alarm clock. Seven bags.",
            "One letter is for me. I can wait.",
            "Two bags, and a parcel that purrs.",
            "A postcard for you. No name on it.",
        ],
    ),
    (
        "a bride",
        TRAIN,
        [
            "A day early, or a year late.",
            "Married. Going back for the flowers.",
            "Showing him the sea. He is seasick.",
            "Off to fetch her mother's recipe.",
            "Three of them now. The small one waves.",
        ],
    ),
    (
        "Mrs Oake",
        HOME,
        [
            "The goat has been at the door again.",
            "The goat ate the door.",
            "New door. The goat approves.",
            "There is a second goat. Nobody knows how.",
            "Three goats. She is delighted.",
        ],
    ),
    (
        "Nell",
        HOME,
        [
            "She has walked home in worse.",
            "Learning the accordion. Be kind.",
            "Two tunes now, both the same.",
            "Played at the quay. Somebody danced.",
            "Plays on Fridays, for money.",
        ],
    ),
    (
        "Old Brandt",
        HOME,
        [
            "Says the tide is late. It is not.",
            "Found his father's tide book.",
            "Is teaching the tide book to a boy.",
            "The boy corrected him. He is so proud.",
            "Gave the boy the book. Kept the hat.",
        ],
    ),
    (
        "two cousins",
        HOME,
        [
            "One map between them, upside down.",
            "They turned the map. Wrong map.",
            "A map each now. They disagree.",
            "Opened a map shop. I said nothing.",
            "No map tonight. They know the way.",
        ],
    ),
    (
        "eel boxes",
        CARGO,
        [
            "Live, for the morning market. It kicks.",
            "One got out. I am not looking for it.",
            "It lives in the bilge now. It is fine.",
            "These are its cousins, I think.",
            "I call it Harbormaster. It answers.",
        ],
    ),
    (
        "lamp oil",
        CARGO,
        [
            "Four drums, one dented.",
            "Four drums. The dent is fixed.",
            "One for the light, three for the town.",
            "Left over from the gale. Smells of it.",
            "Last of the year. The nights are short.",
        ],
    ),
    (
        "timber",
        CARGO,
        [
            "Planks for the yard, still wet.",
            "Ribs, by the shape. Somebody builds.",
            "It is a boat. They will not say whose.",
            "Paint too. Blue, like ours.",
            "A name board, face down. I peeked.",
        ],
    ),
    (
        "a piano",
        CARGO,
        [
            "Out of tune, and heavier than it looks.",
            "Tuned. Still heavy.",
            "It is for the choir. They wept.",
            "Back for repair. The bass sat on it.",
            "Mended. Somebody played it on deck.",
        ],
    ),
];

/// Which of them a name belongs to, if any. They turn up on the rota too.
fn known(name: &str) -> u8 {
    let plain = |s: &str| s.trim_start_matches("The ").to_lowercase();
    let at = WHO.iter().position(|w| plain(w.0) == plain(name));
    at.map_or(NOBODY, |i| i as u8)
}

pub const SHIFTS: usize = 24;

/// A generated shift. The seed fixes everything, and the packer keeps only
/// shifts that the solver can finish.
fn open_shift(seed: u32) -> Shift {
    let roll = |k: i32, n: u32| (speck(k, 7, seed) * n as f32 * 0.9999) as u32;
    let mut fares = Vec::new();
    let mut used = Vec::new();
    for i in 0..MAX_REQUESTS as i32 {
        let mut who = roll(100 + i, 16) as usize;
        while used.contains(&who) {
            who = (who + 1) % 16;
        }
        used.push(who);
        let (name, need, story) = WHO[who];
        let goals: Vec<u8> = (0..PLACES as u8)
            .filter(|p| SERVES[*p as usize] >> need & 1 != 0 && !(need == CARGO && *p == EAST))
            .collect();
        let to = goals[roll(200 + i, goals.len() as u32) as usize];
        let mut from = [QUAY, HALT, FORT, QUAY, EAST, INFIRMARY][roll(300 + i, 6) as usize];
        if from == to {
            from = if to == QUAY { HALT } else { QUAY };
        }
        let appears = i as u16 * 26 + roll(400 + i, 12) as u16;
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
            story[0],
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
    let next = if busy == HALT { QUAY } else { HALT };
    let from = 30 + roll(10, 150) as u16;
    let mut night = night(
        tide,
        &fog,
        &[(busy, from, from + 60), (next, from + 75, from + 120)],
        &[],
        weather == 2,
        &fares,
    );
    night.open = true;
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

/// Something the player does. Anybody who is not let off stays aboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Give(Order),
    LetOff(u8),
}

/// What a player did, and the minute of each.
pub type Log = Vec<(u16, Act)>;

/// Play the best sequence of orders a beam search can find. Trying fewer orders
/// leaves more room in the beam, so it looks both ways.
pub fn solve(night: &Night, width: usize) -> (u16, Log) {
    let points = |h: &Harbor| h.points;
    let [free, plain] =
        [true, false].map(|swap| search(night, width, &ANY, swap, &points, &mut |_, _| {}));
    if plain.0 > free.0 { plain } else { free }
}

/// Every exception there is.
pub const ANY: [u8; 4] = [CLEAR, TIDE, FOG, TAKEN];

/// The same search by a dispatcher who only ever asks for the berth on the
/// card, and knows only these exceptions.
pub fn solve_by_the_card(night: &Night, width: usize, exceptions: &[u8]) -> u16 {
    let points = |h: &Harbor| h.points;
    search(night, width, exceptions, false, &points, &mut |_, _| {}).0
}

/// Who landed, where, in which order: two nights that differ in this were
/// played in different ways.
pub type Course = Vec<(u8, u8)>;

/// Every course the search finds that lands everybody for this many points.
pub fn courses(night: &Night, width: usize, points: u16) -> BTreeSet<Course> {
    let mut out = BTreeSet::new();
    for swap in [true, false] {
        let mut keep = |h: &Harbor, log: &Log| {
            if h.over() && h.points >= points && h.seats.iter().all(|s| *s != Seat::Aboard) {
                out.insert(replay(night, log).1);
            }
        };
        search(night, width, &ANY, swap, &|h| h.points, &mut keep);
    }
    out.retain(|c| c.len() == night.requests.len());
    out
}

/// Play a night again from what was done in it.
pub fn replay<'n>(night: &'n Night, log: &Log) -> (Harbor<'n>, Course) {
    play_on(night, log, &mut |_| {})
}

fn play_on<'n>(night: &'n Night, log: &Log, see: &mut dyn FnMut(&Harbor)) -> (Harbor<'n>, Course) {
    let (mut h, mut course) = (Harbor::new(night), Course::new());
    let mut log = log.iter().peekable();
    loop {
        for e in std::mem::take(&mut h.events) {
            if let Event::Lands(i, _) = e {
                course.push((i, h.node));
            }
        }
        if h.asks != 0 {
            let i = h.asks.trailing_zeros() as u8;
            let yes = log.next_if(|a| **a == (h.now, Act::LetOff(i))).is_some();
            h.answer(i, yes);
        } else if h.over() {
            return (h, course);
        } else if let Some((_, Act::Give(o))) = log.next_if(|a| a.0 == h.now) {
            h.send(*o);
        } else {
            h.tick();
            see(&h);
        }
    }
}

/// The most of something anybody can find a way to, from some moment on.
pub fn the_most(from: &Harbor, width: usize, worth: &dyn Fn(&Harbor) -> u16) -> (u16, Log) {
    search_on(from, width, &ANY, true, worth, &mut |_, _| {})
}

/// The most people anybody can find a way to land, from some moment on.
pub fn land_most(from: &Harbor, width: usize) -> (u16, Log) {
    the_most(from, width, &|h| {
        h.seats.iter().filter(|s| **s == Seat::Done).count() as u16
    })
}

/// Every order worth trying from here.
fn orders(h: &Harbor, exceptions: &[u8], swap: bool) -> Vec<Order> {
    let mut out = Vec::new();
    for (i, r) in h.night.requests.iter().enumerate() {
        let order = |place, unless| Order {
            place,
            serve: i as u8,
            unless,
        };
        match h.seats[i] {
            Seat::Waiting if r.from != h.node => out.push(order(r.from, 0)),
            Seat::Aboard => {
                out.extend(exceptions.iter().map(|u| order(r.to, *u)));
                out.extend(
                    (0..PLACES as u8)
                        .filter(|p| swap && *p != r.to && h.lands(r, *p, h.now).is_ok())
                        .map(|p| order(p, 0)),
                );
            }
            _ => {}
        }
    }
    out.extend([QUAY, FORT, HALT].map(|place| Order {
        place,
        serve: h.serve_for(place),
        unless: 0,
    }));
    out
}

fn search(
    night: &Night,
    width: usize,
    exceptions: &[u8],
    swap: bool,
    worth: &dyn Fn(&Harbor) -> u16,
    seen: &mut dyn FnMut(&Harbor, &Log),
) -> (u16, Log) {
    search_on(&Harbor::new(night), width, exceptions, swap, worth, seen)
}

fn search_on<'n>(
    from: &Harbor<'n>,
    width: usize,
    exceptions: &[u8],
    swap: bool,
    worth: &dyn Fn(&Harbor) -> u16,
    seen: &mut dyn FnMut(&Harbor, &Log),
) -> (u16, Log) {
    let mut beam = vec![(from.clone(), Log::new())];
    let mut best: (u16, Log) = (0, Log::new());
    while !beam.is_empty() {
        let mut next: Vec<(Harbor, Log)> = Vec::new();
        let mut tried = Vec::new();
        for (h, log) in &beam {
            if h.asks != 0 {
                // Everybody who was asked, let off or not.
                let who: Vec<u8> = (0..16).filter(|i| h.asks >> i & 1 != 0).collect();
                for yes in 0..1u32 << who.len() {
                    let (mut h, mut log) = (h.clone(), log.clone());
                    for (k, i) in who.iter().enumerate() {
                        let off = yes >> k & 1 != 0;
                        h.answer(*i, off);
                        if off {
                            log.push((h.now, Act::LetOff(*i)));
                        }
                    }
                    let running = !h.over();
                    tried.push((h, log, running));
                }
                continue;
            }
            let mut wait = h.clone();
            let mut running = true;
            for _ in 0..8 {
                running = running && wait.tick();
            }
            tried.push((wait, log.clone(), running));
            for o in orders(h, exceptions, swap) {
                let (mut h, mut log) = (h.clone(), log.clone());
                h.events.clear();
                if h.send(o).verdict == REFUSE {
                    continue;
                }
                log.push((h.now, Act::Give(o)));
                let mut running = !h.over();
                while running && h.dest != NOWHERE {
                    running = h.tick();
                }
                tried.push((h, log, running));
            }
        }
        for (h, log, running) in tried {
            let points = worth(&h);
            seen(&h, &log);
            if points > best.0 || points == best.0 && log.len() < best.1.len() {
                best = (points, log.clone());
            }
            if running {
                next.push((h, log));
            }
        }
        // Landed points first, then seats filled, then the clock.
        next.sort_by_key(|(h, log)| {
            let aboard = h.seats.iter().filter(|s| **s == Seat::Aboard).count() as i32;
            (
                i32::from(h.now) - i32::from(worth(h)) * 55 - aboard * 22,
                log.len(),
            )
        });
        next.dedup_by(|a, b| {
            (a.0.now, a.0.node, a.0.points, a.0.seats, a.0.asks)
                == (b.0.now, b.0.node, b.0.points, b.0.seats, b.0.asks)
        });
        next.truncate(width);
        beam = next;
    }
    best
}

/// Is this something in a box or a bag?
pub fn thing(f: &Fare) -> bool {
    f.request.need == CARGO || ["mail", "medicine"].contains(&f.name.as_str())
}

/// A shift opens all over the harbor: four berths or more among the first three
/// trips, the station in one of them at most, and people before boxes: one thing
/// at most among the first three.
fn varied(s: &Shift) -> bool {
    let first: Vec<[u8; 2]> = s.fares[..3]
        .iter()
        .map(|f| [f.request.from, f.request.to])
        .collect();
    let berths: BTreeSet<u8> = first.iter().flatten().copied().collect();
    let things = s.fares[..3].iter().filter(|f| thing(f)).count();
    let halt = first.iter().filter(|f| f.contains(&HALT)).count();
    berths.len() >= 4 && halt <= 1 && things <= 1
}

/// The seeds of the shifts in the cartridge: what `find_shifts` finds. The
/// search takes minutes, so a test checks the list and a build only reads it.
const SEEDS: [u32; SHIFTS] = [
    122, 152, 161, 399, 462, 539, 693, 904, 1007, 1082, 1252, 1273, 1390, 1484, 1515, 1571, 1625,
    1710, 1744, 1799, 1893, 2015, 2168, 2233,
];

/// Look for shifts that open all over the harbor and are worth a choice.
pub fn find_shifts() -> Vec<u32> {
    (1..)
        .filter(|seed| {
            let s = open_shift(*seed);
            varied(&s) && worth_a_choice(&s.night)
        })
        .take(SHIFTS)
        .collect()
}

/// A habit gets one star at most, somebody careful gets two, and along the best
/// plan there are nearly always two people to weigh.
pub fn worth_a_choice(night: &Night) -> bool {
    let (best, log) = solve(night, 40);
    let two = marks(best)[1];
    best >= 20
        && habits::best(night).0 < two
        && habits::careful(night, 10).points >= two
        && slack(night, &log) <= 45
}

/// Minutes of a watch with fewer than two people waiting or aboard.
pub fn slack(night: &Night, log: &Log) -> u16 {
    let mut minutes = BTreeSet::new();
    let mut see = |h: &Harbor| {
        let here = |s: &&Seat| matches!(s, Seat::Waiting | Seat::Aboard);
        if h.seats.iter().filter(here).count() < 2 {
            minutes.insert(h.now);
        }
    };
    play_on(night, log, &mut see);
    minutes.len() as u16
}

/// Every open-water shift in the cartridge.
pub fn open_water() -> Vec<Shift> {
    let mut all: Vec<Shift> = SEEDS.into_iter().map(open_shift).collect();
    tell_stories(&mut all);
    all
}

/// Everybody's story moves on as the shifts go by.
fn tell_stories(all: &mut [Shift]) {
    for (name, _, story) in WHO {
        let mut cards: Vec<&mut String> = all
            .iter_mut()
            .flat_map(|s| &mut s.fares)
            .filter(|f| f.name == name)
            .map(|f| &mut f.card)
            .collect();
        let count = cards.len();
        for (i, card) in cards.iter_mut().enumerate() {
            **card = story[i * story.len() / count].into();
        }
    }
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
        // Who it is, counted from one, goes beside the keeper's mark.
        let who = if r.known < 16 { r.known + 1 } else { 0 };
        let who = u8::from(r.odd) << 7 | who << 1 | u8::from(r.keeper);
        out.extend([r.from, r.to, r.need, r.strict.into(), who, 0]);
        for v in [r.appears, r.due, name, card, rule] {
            out.extend(v.to_le_bytes());
        }
    }
    out.resize(TABLE * 4 + MAX_REQUESTS * 16, 0);
    out.push(night.requests.len() as u8);
    out
}

/// What one of the people of open water usually travels for.
pub fn usual(known: u8) -> Option<u8> {
    WHO.get(usize::from(known)).map(|w| w.1)
}

/// The night the lamp is out. It burns again on the next.
pub const DARK_NIGHT: usize = 4;

/// The night of the spring tide, whose two stories go on afterwards.
pub const SPRING_NIGHT: usize = 5;

/// Where a night keeps which words belong to each of its people.
pub const ECHO_AT: usize = TABLE * 4 + MAX_REQUESTS * 16 + 20;

/// One byte for each: the row in `ECHOES`, and the top bit if those words stand
/// alone. 127 for nobody in particular.
pub fn echo_bytes(night: &Night) -> [u8; MAX_REQUESTS] {
    std::array::from_fn(|i| {
        let row = night.requests.get(i).map_or(NOBODY, |r| r.echo);
        let whole = ECHOES.get(usize::from(row)).is_some_and(|e| e.whole);
        row.min(127) | u8::from(whole) << 7
    })
}

/// Points needed for one, two and three stars.
pub fn marks(best: u16) -> [u16; 3] {
    [
        best.div_ceil(2),
        (best * 3).div_ceil(4),
        (best * 9).div_ceil(10),
    ]
}
