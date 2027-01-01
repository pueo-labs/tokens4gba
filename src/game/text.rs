//! Every word on the cartridge that is not part of one night.
//!
//! Codes inside text: 1 starts a highlight and 2 ends it. 0x10 to 0x13 insert
//! the place in argument 0 to 3, 0x14 a clock time, 0x18 a number and 0x1c
//! another message.

use super::font;

pub const PLACES: [&str; 7] = [
    "Town Quay",
    "the Infirmary",
    "East Pier",
    "Fort Isle",
    "the Marsh",
    "Light Rock",
    "Salt Halt",
];

pub const LINES: &[(&str, &str)] = &[
    // The four reasons and four exceptions, in rule order.
    ("WHY", "for the doctor"),
    ("WHY1", "for the train"),
    ("WHY2", "to get home"),
    ("WHY3", "for the cargo"),
    ("UNLESS", "no exceptions"),
    ("UNLESS1", "unless the tide shuts it"),
    ("UNLESS2", "unless fog shuts it"),
    ("UNLESS3", "unless it is taken"),
    // What the mate proposes.
    ("GO", "Aye. \x01\x10\x02 by \x15."),
    (
        "GO_SLOW",
        "There is fog on the way, so dead slow. \x01\x10\x02 by \x15.",
    ),
    (
        "GO_WARY",
        "\x01\x10\x02 by \x15. It has turned us away before, so I will keep an eye on it.",
    ),
    (
        "DIVERT1",
        "The tide shuts \x10. You gave me leave, so \x01\x11\x02, for the same reason, by \x16.",
    ),
    (
        "DIVERT2",
        "\x10 is in the fog. You gave me leave, so \x01\x11\x02, for the same reason, by \x16.",
    ),
    (
        "DIVERT3",
        "Another ship has \x10. You gave me leave, so \x01\x11\x02 by \x16.",
    ),
    (
        "WAIT",
        "Not enough water for \x10 yet. I can wait until \x01\x17\x02 and land at \x15.",
    ),
    (
        "NO1",
        "The tide shuts \x10 and my table shows no way in soon.",
    ),
    (
        "NO2",
        "Fog on the way to \x10 and no light to steer by. I will not go in blind.",
    ),
    (
        "NO3",
        "Another ship has the berth at \x10. I cannot lay her there.",
    ),
    (
        "NO4",
        "East Pier is kept clear for the medic. It is not \x1d. Only a flooded quay lifts that.",
    ),
    ("NO5", "We are lying at \x10 now."),
    (
        "TRY1",
        "The tide shuts \x10. Say \x01unless the tide shuts it\x02 and I could try \x01\x11\x02.",
    ),
    (
        "TRY2",
        "No light, and fog at \x10. Say \x01unless fog shuts it\x02 and I could try \x01\x11\x02.",
    ),
    (
        "TRY3",
        "\x10 is taken. Say \x01unless it is taken\x02 and I could try \x01\x11\x02.",
    ),
    // What the mate does under way.
    (
        "TURN1",
        "The tide has shut \x10. I am using the leave you gave me. Making for \x01\x11\x02.",
    ),
    (
        "TURN2",
        "Fog has reached \x10. I am using the leave you gave me. Making for \x01\x11\x02.",
    ),
    (
        "TURN3",
        "There is a ship in our berth at \x10. By your leave, making for \x01\x11\x02.",
    ),
    (
        "STOP1",
        "The tide has shut \x10 and you gave no leave to turn. Lying here. Orders?",
    ),
    (
        "STOP2",
        "Fog ahead and no light. You gave no leave to turn, so I am lying here. Orders?",
    ),
    (
        "STOP3",
        "There is a ship in our berth at \x10. I am lying here. Orders?",
    ),
    (
        "STOP4",
        "The quay is dry again, so East Pier is back to the medic. Lying here. Orders?",
    ),
    ("HOLDS", "Not enough water yet. Holding until \x01\x14\x02."),
    (
        "HALTS",
        "Understood. I will lie at the next mark and wait for you.",
    ),
    ("DOCKS", "Alongside at \x01\x10\x02."),
    ("CALLS", "\x01\x1c\x02 is waiting at \x11."),
    ("BOARDS", "\x01\x1c\x02 is aboard, for \x11."),
    (
        "LANDS1",
        "\x01\x1c\x02 is ashore at \x11. Late, but ashore.",
    ),
    (
        "LANDS2",
        "\x01\x1c\x02 is ashore at \x11. Near enough, and in good time.",
    ),
    ("LANDS3", "\x01\x1c\x02 is ashore at \x11, in good time."),
    ("RELIT", "Look up, Dispatch. \x01The light is back.\x02"),
    ("TURNED", "Right you are. Forget I spoke."),
    // Order slip.
    ("SLIP", "To \x01\x10\x02\n  < \x1d >\n  < \x1e >"),
    ("THINK", "Reading the tide table..."),
    ("THINK1", "Sounding the way to \x10..."),
    ("THINK2", "Asking the berth book..."),
    // Cards.
    ("WAITS", "\x01\x1c\x02 to \x01\x11\x02 by \x16\n\x1f"),
    ("RIDES", "Aboard: \x01\x1c\x02 to \x11 by \x16\n\x1f"),
    ("NOTE", "\x01\x10\x02\n\x1d"),
    (
        "PLACE",
        "Trains, beds and a cargo crane. Goes under on a spring tide.",
    ),
    (
        "PLACE1",
        "Doctors, day and night. The bridge is too low at a spring tide.",
    ),
    (
        "PLACE2",
        "East ward and cargo shed. Kept clear for the medic.",
    ),
    (
        "PLACE3",
        "An old fort with warm rooms. Deep water all round.",
    ),
    ("PLACE4", "Cottages on stilts. The creek needs a high tide."),
    (
        "PLACE5",
        "The lighthouse. Nobody lands here without a reason.",
    ),
    ("PLACE6", "A railway platform with beds upstairs."),
    // The mate's log. One line each.
    ("LOG_TIDE", "\x14  Read the tide. Level \x19 of 4."),
    ("LOG_WAY", "\x14  Sounded the way. Clear, \x16."),
    ("LOG_WAY1", "\x14  Sounded the way. Tide shuts it."),
    ("LOG_WAY2", "\x14  Sounded the way. Fog shuts it."),
    ("LOG_BOOK", "\x14  Berth book. \x11 is free."),
    ("LOG_BOOK1", "\x14  Berth book. \x11 is taken."),
    ("LOG_BOOK2", "\x14  Berth book. \x11 is the medic's."),
    ("LOG_PLAN", "\x14  Proposed \x11."),
    ("LOG_PLAN1", "\x14  Proposed \x11 instead."),
    ("LOG_PLAN2", "\x14  Proposed to wait for \x11."),
    ("LOG_PLAN3", "\x14  Said no to \x11."),
    ("LOG_SAIL", "\x14  Told to go to \x11. Sailed."),
    ("LOG_NO", "\x14  Told to forget it."),
    ("LOG_TURN", "\x14  Turned for \x11, by your leave."),
    ("LOG_STOP", "\x14  Lay to. Asked for orders."),
    ("LOG_LAND", "\x14  Landed \x1d."),
    ("LOG_NONE", "Nothing in the log yet."),
    // Menus and the frame around the nights.
    ("PRESS", "Press \x01START\x02"),
    (
        "MENU",
        "  Take the next watch: \x01\x1c\x02\n  Start over from the first night\n  \x1d",
    ),
    (
        "MENU_NEW",
        "  Take the first watch\n  \x01Saltmere Harbor, 1931\x02",
    ),
    (
        "OPEN_SHUT",
        "\x01Open Water\x02 opens when the town is safe",
    ),
    ("OPEN_MENU", "Open Water, shift \x1a. Best card \x1b"),
    (
        "OVER",
        "Start over? The log and every star go.\n  No, keep them\n  Yes, start over",
    ),
    (
        "DAMAGED",
        "The saved log could not be read, so this is a fresh one. Nothing else is wrong.",
    ),
    (
        "PAUSED",
        "  Back to the watch\n  Start this night again\n  Leave for the title",
    ),
    ("NIGHT", "Night \x19. \x01\x1c\x02"),
    ("SHIFT", "\x01Open Water\x02, shift \x19."),
    ("CARD", "\x18 of \x19 landed.   \x1a points.\n\x1f"),
    ("RECORD", "\x01Your best open-water card.\x02"),
    // Ending.
    (
        "END1",
        "That was the last night on the rota, Dispatch. \x19 stars over Saltmere.",
    ),
    (
        "END2",
        "Everyone you carried is asleep, or at work, or on a train.",
    ),
    (
        "END3",
        "The town has asked me who the voice on the radio was. I said they would know it if they heard it.",
    ),
    (
        "GOLD",
        "Not one card torn up. They are naming a boat for you. I said it should be a tug.",
    ),
    (
        "FAIR",
        "A few late, none lost. That is what a good harbor sounds like.",
    ),
    (
        "THIN",
        "It was rough going, and you stayed on. I would sail with you again tomorrow.",
    ),
    (
        "CREDIT",
        "\x01Night Ferry Dispatch\x02\nMade for a small screen and a late hour.",
    ),
    (
        "CREDIT1",
        "Wren's choices are written rules, worked out on this cartridge as you play.",
    ),
    (
        "CREDIT2",
        "\x01Open Water\x02 is on the title menu now. Good night, Dispatch.",
    ),
];

/// Width of a line in pixels, codes excluded.
pub fn width(s: &str) -> usize {
    s.chars()
        .filter(|c| *c >= ' ')
        .map(|c| font::glyph(c).map_or(0, |g| usize::from(g.1) + 1))
        .sum()
}

/// Break text the way the cartridge does.
pub fn wrap(s: &str, room: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for (i, para) in s.split('\n').enumerate() {
        if i > 0 {
            out.push(String::new());
        }
        for (j, word) in para.split(' ').enumerate() {
            let line = out.last_mut().expect("a line");
            if j > 0 {
                line.push(' ');
            }
            if width(line) + width(word) > room {
                out.push(String::new());
            }
            out.last_mut().expect("a line").push_str(word);
        }
    }
    out
}

/// A collection of messages addressed by number.
#[derive(Default)]
pub struct Book {
    pub text: Vec<u8>,
    pub at: Vec<u32>,
}

impl Book {
    pub fn add(&mut self, s: &str) -> u16 {
        for c in s.chars() {
            assert!(
                font::has(c) || matches!(c, '\n' | '\x01' | '\x02' | '\x10'..='\x1f'),
                "no glyph for {c:?} in {s:?}"
            );
        }
        self.at.push(self.text.len() as u32);
        self.text.extend(s.bytes());
        self.text.push(0);
        self.at.len() as u16 - 1
    }
}
