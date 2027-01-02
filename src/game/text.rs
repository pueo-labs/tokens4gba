//! Every word on the cartridge that is not part of one night.
//!
//! Codes inside text: 1 starts a highlight and 2 ends it. 0x10 to 0x13 insert
//! the place in argument 0 to 3, 0x14 a clock time, 0x18 a number and 0x1c
//! another message. Arguments 4 to 7 are messages at 3 to 6, and clock times at
//! 7, 8, 9 and 11.

use super::{echo, font};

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
    // What she says about the harbor is in `says.rs`, with what makes it true.
    ("TURNED", "Right you are. Forget I spoke."),
    // Order slip.
    ("SLIP", "To \x01\x10\x02\n  < \x1d >\n  < \x1e >"),
    // When there is only one person to choose.
    ("SLIP_ONE", "To \x01\x10\x02\n  \x1d\n  < \x1e >"),
    ("SERVE", "for \x1f"),
    ("SERVE1", "to fetch \x1f"),
    ("SERVE2", "for nobody, just to lie there"),
    (
        "BELAY",
        "Call the voyage off?\n  No, carry on\n  Yes, lie up at the next mark",
    ),
    ("THINK", "Reading the tide table..."),
    ("THINK1", "Sounding the way to \x10..."),
    ("THINK2", "Asking the berth book..."),
    // Cards.
    ("WAITS", "\x01\x1c\x02, waiting. By \x16\n\x1d\n\x1f"),
    ("RIDES", "\x01\x1c\x02, aboard. By \x16\n\x1d\n\x1f"),
    // The list of everybody aboard or waiting, soonest first.
    ("LIST_AT", "  \x16  \x01\x1c\x02, \x1f to \x1d"),
    ("LIST_ON", "  \x16  \x01\x1c\x02, aboard for \x1d"),
    ("LIST_ONLY", "  \x16  \x01\x1c\x02, aboard for \x1d only"),
    ("LIST_NONE", "Nobody aboard and nobody waiting."),
    ("SHORT", "Quay"),
    ("SHORT1", "Infirmary"),
    ("SHORT2", "East Pier"),
    ("SHORT3", "Fort"),
    ("SHORT4", "Marsh"),
    ("SHORT5", "Light"),
    ("SHORT6", "Halt"),
    ("NOTE", "\x01\x10\x02\n\x1d"),
    (
        "PLACE",
        "Trains, a hearth and a cargo crane. Goes under on a spring tide.",
    ),
    (
        "PLACE1",
        "Doctors, day and night. The bridge is too low at a spring tide.",
    ),
    (
        "PLACE2",
        "Doctors, and a cargo shed. Kept for the medic unless the quay floods.",
    ),
    (
        "PLACE3",
        "An old fort with a good hearth. Deep water all round.",
    ),
    (
        "PLACE4",
        "A hearth on stilts. The creek needs half a tide, and a spring tide drowns it.",
    ),
    (
        "PLACE5",
        "The lighthouse. Nobody lands here without a reason.",
    ),
    ("PLACE6", "Trains, and a hearth upstairs."),
    // The mate's log. One line each.
    ("LOG_TIDE", "\x14  Read the tide. Level \x19 of 4."),
    ("LOG_PLAN", "\x14  Proposed \x11."),
    ("LOG_PLAN1", "\x14  Proposed \x11 instead."),
    ("LOG_PLAN2", "\x14  Proposed to wait for \x11."),
    ("LOG_PLAN3", "\x14  Said no to \x11."),
    ("LOG_SAIL", "\x14  Told to make for \x11."),
    ("LOG_NO", "\x14  Told to forget it."),
    ("LOG_TURN", "\x14  Turned for \x11, by your leave."),
    ("LOG_STOP", "\x14  Lay to. Asked for orders."),
    ("LOG_LAND", "\x14  Landed \x1d."),
    ("LOG_CALL", "\x14  \x1d waits at \x12."),
    ("LOG_BOARD", "\x14  Took \x1d aboard."),
    ("LOG_STAY", "\x14  Kept \x1d aboard."),
    ("LOG_FULL", "\x14  No seat for \x1d."),
    ("LOG_DOCK", "\x14  Alongside at \x11."),
    ("LOG_COME", "\x14  A ship took the berth at \x11."),
    ("LOG_FREE", "\x14  The ship at \x11 sailed."),
    ("LOG_HALT", "\x14  Told to lie up."),
    ("LOG_DARK", "\x14  The light went out."),
    ("LOG_LIT", "\x14  The keeper is at the light."),
    ("LOG_NONE", "Nothing in the log yet."),
    // Menus and the frame around the nights.
    ("PRESS", "Press \x01START\x02"),
    ("MENU", "Watch: < \x01\x1c\x02 > \x1d"),
    ("MENU_NEW", "Take the first watch. \x01Saltmere, 1931\x02"),
    ("MENU_OVER", "Start over from the first night"),
    ("STARS", ""),
    ("STARS1", "\x01*\x02"),
    ("STARS2", "\x01**\x02"),
    ("STARS3", "\x01***\x02"),
    (
        "OPEN_SHUT",
        "\x01Open Water\x02 opens when the town is safe",
    ),
    (
        "ASK_SCREEN",
        "Which picture is easier to see?\n  Night, for a lit screen\n  Bright, for a screen with no light",
    ),
    ("SCREEN1", "Screen: < \x01Night\x02 >"),
    ("SCREEN2", "Screen: < \x01Bright\x02 >"),
    ("FLASH", "Lightning: < \x01Full\x02 >"),
    ("FLASH1", "Lightning: < \x01Soft\x02 >"),
    ("PAUSE1", "Back to the watch"),
    ("PAUSE2", "Start this night again"),
    ("PAUSE3", "Leave for the title. The watch will keep"),
    ("RESUME", "Back to the watch, left at \x07"),
    ("PACE", "Pace: < \x01By the card\x02 >"),
    ("PACE1", "Pace: < \x01Kind\x02 >, up to half an hour more"),
    (
        "ASK_PACE",
        "Here for the puzzle, or for the people?\n  By the card: nobody can wait\n  Kind: up to half an hour more, never stuck",
    ),
    (
        "AGAIN",
        "Start the night again? Tonight's log goes.\n  No, carry on\n  Yes, from eight o'clock",
    ),
    ("OPEN_MENU", "Open Water, shift \x1a. Best card \x1b"),
    ("OPEN_FIRST", "Open Water, shift \x1a"),
    (
        "OVER",
        "Start over? The log and every star go.\n  No, keep them\n  Yes, start over",
    ),
    (
        "DAMAGED",
        "The saved log could not be read, so this is a fresh one. Nothing else is wrong.",
    ),
    (
        "DAMAGED1",
        "One copy of the log could not be read, so this is the other. It may be a watch behind.",
    ),
    (
        "DAMAGED2",
        "The watch you left could not be read. That night will have to start from eight o'clock. I am sorry.",
    ),
    ("NIGHT", "Night \x19. \x01\x1c\x02"),
    ("SHIFT", "\x01Open Water\x02, shift \x19."),
    // The card at the end of a night. Names first, so that nobody is forgotten.
    ("CARD", "\x18 of \x19 landed. \x1a points.\n"),
    (
        "CARD_FINE",
        "\x18 of \x19 landed. \x1a points. Nicely judged.\n",
    ),
    (
        "CARD_NEXT",
        "\x18 of \x19 landed. \x1a points, star at \x1b.\n",
    ),
    ("LEFT", "\x01\x1c\x02 did not get there."),
    ("LEFT1", "\x01\x1c\x02 and \x01\x1d\x02 did not get there."),
    (
        "LEFT2",
        "\x01\x1c\x02, \x01\x1d\x02 and \x1a more did not get there.",
    ),
    ("TOO_LATE", "All ashore, but too late for a star."),
    // After a card with no star. From the second on, or at the kind pace, the
    // way on is open.
    (
        "AFTER",
        "What now, Dispatch?\n  Take that watch again\n  Leave it for tonight",
    ),
    (
        "AFTER_ON",
        "That was a hard one, and you stayed.\n  Take that watch again\n  Carry on from here",
    ),
    // What became of the two people of the spring tide, a night later.
    (
        "FATE_LUND",
        "Mrs Lund has called the girl \x01Marigold\x02. After the boat, Dispatch. I had to go and look at the engine.",
    ),
    (
        "FATE_LUND1",
        "Mrs Lund's girl was born with a pier lamp for a night light. She is called \x01Marigold\x02. Yes, after us.",
    ),
    (
        "FATE_LUND2",
        "Mrs Lund's girl would not wait for us. They have called her \x01Marigold\x02 all the same. I had to go and look at the engine.",
    ),
    (
        "FATE_LUND3",
        "Mrs Lund's girl is well. I took some flowers round. She said the baker was very calm. I said I was sorry.",
    ),
    (
        "FATE_BRANDT",
        "Old Brandt is back on his stilts. He has nailed a chair to the wall, for next time.",
    ),
    (
        "FATE_BRANDT1",
        "Old Brandt is still a guest. He rebuilds their fire every morning. They let him.",
    ),
    (
        "FATE_BRANDT2",
        "Old Brandt is drying his floor. He asked what kept us. I told him. He nodded, and that was all.",
    ),
    (
        "FATE_BRANDT3",
        "Old Brandt lost the table and both chairs. He got the cat out himself. I have lent him my chair.",
    ),
    // The light, when the keeper never got out to it and the next night has it lit.
    (
        "RELIT",
        "You will have seen the light. Two crabbers rowed Ede out at dawn, lamp and all. I should have liked it to be us.",
    ),
    (
        "RELIT1",
        "The light is back. The crabbers took Ede out as soon as the wind let them. They would not take a penny.",
    ),
    ("RECORD", "\x01Your best open-water card.\x02"),
    // Ending.
    (
        "END1",
        "That was the last night on the rota, Dispatch. \x19 stars over Saltmere.",
    ),
    (
        "HOME",
        "Every last name on the rota got there. I went down the list twice.",
    ),
    (
        "HOME1",
        "\x18 of the \x1a on the rota got there. Their windows are the lit ones.",
    ),
    (
        "HOME2",
        "The lit windows are people you carried. I went along the row twice.",
    ),
    (
        "END3",
        "The town has asked me who the voice on the radio was. I said they would know it if they heard it.",
    ),
    (
        "BABY",
        "There is a baby down on the quay this morning. She has slept through all of it.",
    ),
    (
        "GOLD",
        "They are naming a boat for you. I said it should be a tug.",
    ),
    (
        "FAIR",
        "Some nights went better than others. That is what a harbor sounds like.",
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

/// Any message after the places, by number: these lines, then those in `echo`.
pub fn line_at(n: usize) -> &'static str {
    LINES.get(n).map_or_else(
        || echo::words().nth(n - LINES.len()).expect("a line"),
        |l| l.1,
    )
}

/// Width of a line in pixels, codes excluded.
pub fn width(s: &str) -> usize {
    s.chars()
        .filter(|c| *c >= ' ')
        .map(|c| font::glyph(c).map_or(0, |g| usize::from(g.1) + 1))
        .sum()
}

/// Fill the blanks the way the cartridge does. `name` turns a message argument
/// into its words.
pub fn fill(s: &str, args: &[u32; 8], name: &dyn Fn(usize, u32) -> String) -> String {
    let (mut out, mut start) = (String::new(), true);
    fill_on(s, args, name, &mut out, &mut start);
    out
}

fn fill_on(
    s: &str,
    args: &[u32; 8],
    name: &dyn Fn(usize, u32) -> String,
    out: &mut String,
    start: &mut bool,
) {
    for c in s.chars() {
        let code = c as usize;
        let inner = match code {
            0x10..=0x13 => PLACES[args[code - 0x10] as usize].into(),
            0x1c..=0x1f => name(code - 0x1c, args[code - 0x1c]),
            3..=6 => name(code + 1, args[code + 1]),
            0x07..=0x09 | 0x0b | 0x14..=0x17 => {
                let n = match code {
                    0x0b => 7,
                    7..=9 => code - 3,
                    _ => code - 0x14,
                };
                let t = args[n];
                out.push_str(&format!("{:02}:{:02}", (t / 60 + 20) % 24, t % 60));
                *start = false;
                continue;
            }
            0x18..=0x1b => {
                out.push_str(&args[code - 0x18].to_string());
                *start = false;
                continue;
            }
            0..0x20 => {
                out.push(c);
                continue;
            }
            _ => {
                // Places start with a small letter, except in a new sentence.
                out.push(if *start { c.to_ascii_uppercase() } else { c });
                *start = match c {
                    '.' | '?' => true,
                    ' ' => *start,
                    _ => false,
                };
                continue;
            }
        };
        fill_on(&inner, args, name, out, start);
    }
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
                font::has(c) || matches!(c, '\x01'..='\x0b' | '\x10'..='\x1f'),
                "no glyph for {c:?} in {s:?}"
            );
        }
        self.at.push(self.text.len() as u32);
        self.text.extend(s.bytes());
        self.text.push(0);
        self.at.len() as u16 - 1
    }
}
