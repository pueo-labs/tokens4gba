//! Every word on the cartridge that is not part of one night.
//!
//! Codes inside text: 1 starts a highlight and 2 ends it. 0x10 to 0x13 insert
//! the place in argument 0 to 3, 0x14 a clock time, 0x18 a number and 0x1c
//! another message. Arguments 4 to 7 are messages at 3 to 6, and clock times at
//! 7, 8, 9 and 11.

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
    // What she says about the harbor is in `says.rs`, with what makes it true.
    ("TURNED", "Right you are. Forget I spoke."),
    // Order slip.
    ("SLIP", "To \x01\x10\x02\n  < \x1d >\n  < \x1e >"),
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
    // What they remember of the last trip, person by person in the order of
    // `WHO`: in time, late, or not at all.
    // Nurse Pell.
    ("KNOW", "She was on time last time. She says to thank you."),
    (
        "KNOW1",
        "Late for her shift last time. She has not mentioned it.",
    ),
    (
        "KNOW2",
        "We never got her there last time. She has brought a book.",
    ),
    // Dr Amsel.
    ("KNOW3", "Calls us the one thing here that runs on time."),
    ("KNOW4", "We were late last time. Amsel blames the map."),
    (
        "KNOW5",
        "We never got Amsel there last time. Wrong pier, says Amsel. It was us.",
    ),
    // Mr Finch.
    ("KNOW6", "Got there last time, and feels better for it."),
    ("KNOW7", "Late last time. He has made a joke of it."),
    (
        "KNOW8",
        "We never got him there last time. He has known worse dates.",
    ),
    // Medicine.
    ("KNOW9", "The last box got there in good time."),
    ("KNOW10", "The last box was late. Mind this one."),
    (
        "KNOW11",
        "The last box never got there. I think about that one.",
    ),
    // The choir.
    ("KNOW12", "They sang our name on the platform last time."),
    ("KNOW13", "Late last time. They sang the timetable at me."),
    (
        "KNOW14",
        "We never got them there last time. They have a song about it.",
    ),
    // Pilot Roe.
    ("KNOW15", "Caught the train last time, thanks to you."),
    ("KNOW16", "Late last time. Roe says the train was later."),
    (
        "KNOW17",
        "We never got Roe there last time. No hard words. Some soft ones.",
    ),
    // Mail.
    ("KNOW18", "The last bags caught the train."),
    ("KNOW19", "The last bags missed their train."),
    (
        "KNOW20",
        "The last bags never got there. One was for the mayor.",
    ),
    // A bride.
    (
        "KNOW21",
        "She threw me the flowers last time. I caught them.",
    ),
    ("KNOW22", "Late last time. Brides are, she says."),
    (
        "KNOW23",
        "We never got her there last time. She says she is used to waiting.",
    ),
    // Mrs Oake.
    ("KNOW24", "The goat remembers you. It is nearly fond."),
    ("KNOW25", "Late last time. The goat had eaten the supper."),
    (
        "KNOW26",
        "We never got her home last time. The goat was beside itself.",
    ),
    // Nell.
    (
        "KNOW27",
        "Home in good time last time. She waves at the radio.",
    ),
    ("KNOW28", "Late last time. She says walking is faster."),
    (
        "KNOW29",
        "We never got her home last time. In the end she walked.",
    ),
    // Old Brandt.
    ("KNOW30", "Says you know your tides. High praise."),
    ("KNOW31", "Late last time. He blames the moon."),
    (
        "KNOW32",
        "We never got him home last time. He blames the moon, and me.",
    ),
    // Two cousins.
    (
        "KNOW33",
        "They have put you on the map. You are a small cloud.",
    ),
    ("KNOW34", "Late last time. Each blames the other's map."),
    (
        "KNOW35",
        "We never got them home last time. They call it an adventure.",
    ),
    // Eel boxes.
    ("KNOW36", "The last boxes got there kicking."),
    ("KNOW37", "The last boxes were late, and cross."),
    (
        "KNOW38",
        "The last boxes never got there. I do not say so near these.",
    ),
    // Lamp oil.
    ("KNOW39", "The last drums got there in good time."),
    ("KNOW40", "The last drums came late. Somebody lit candles."),
    (
        "KNOW41",
        "The last drums never got there. Somebody is sitting in the dark.",
    ),
    // Timber.
    ("KNOW42", "The last planks are part of something now."),
    (
        "KNOW43",
        "The last planks came late. The carpenter whittled a spoon.",
    ),
    (
        "KNOW44",
        "The last planks never got there. The yard wrote me a long letter.",
    ),
    // A piano.
    ("KNOW45", "The last one got there, and in one key."),
    (
        "KNOW46",
        "The last one was late. The concert began with clapping.",
    ),
    ("KNOW47", "The last one never got there. They hummed."),
    // Cards.
    ("WAITS", "\x01\x1c\x02, waiting. By \x16\n\x1d\n\x1f"),
    ("RIDES", "\x01\x1c\x02, aboard. By \x16\n\x1d\n\x1f"),
    // The list of everybody aboard or waiting, soonest first.
    ("LIST_AT", "  \x16  \x01\x1c\x02, \x1f to \x1d"),
    ("LIST_ON", "  \x16  \x01\x1c\x02, aboard for \x1d"),
    ("LIST_ONLY", "  \x16  \x01\x1c\x02, aboard, only \x1d"),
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
    ("PAUSE3", "Leave for the title"),
    (
        "AGAIN",
        "Start the night again? Tonight's log goes.\n  No, carry on\n  Yes, from eight o'clock",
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
        "DAMAGED1",
        "One copy of the log could not be read, so this is the other. It may be a watch behind.",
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
    (
        "TOO_LATE",
        "All ashore, but too late for a star. Shall we take that watch again?",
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
