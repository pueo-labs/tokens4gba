//! One list of the cartridge's working state, shared by the assembly program,
//! the tests and the player robot. Every entry is a run of 32-bit words.

pub const FIELDS: &[(&str, usize)] = &[
    ("magic", 1),
    // Frame and scene control.
    ("scene", 1),
    ("scene_to", 1),
    ("frame", 1),
    ("keys", 1),
    ("new", 1),
    ("held", 1),
    ("fade", 1),
    ("fade_dir", 1),
    ("seed", 1),
    ("late", 1),
    ("busy", 1),
    ("spent", 1),
    ("page", 1),
    ("timer", 1),
    // The night.
    ("night_no", 1),
    ("open", 1),
    ("night", 1),
    ("nreq", 1),
    ("mode", 1),
    ("sub", 1),
    ("now", 1),
    ("node", 1),
    ("next", 1),
    ("left", 1),
    ("leg", 1),
    ("o_place", 1),
    ("o_serve", 1),
    ("o_unless", 1),
    ("dest", 1),
    ("hold", 1),
    ("eta", 1),
    ("relit", 1),
    ("points", 1),
    ("landed", 1),
    ("over", 1),
    ("lit", 1),
    ("ships", 1),
    ("docked", 1),
    ("docking", 1),
    ("asks", 1),
    ("turned", 1),
    ("tardy", 1),
    ("second", 1),
    // Berths she has called wary tonight.
    ("wary", 1),
    ("full", 1),
    ("quiet", 1),
    ("seats", 10),
    // When each of them has to be ashore.
    ("dues", 10),
    ("asked", 10),
    ("ev_in", 1),
    ("ev_out", 1),
    ("ev", 32),
    // The crew agent: what it was asked and what it answered.
    ("a_start", 1),
    ("a_time", 1),
    ("a_place", 1),
    ("a_serve", 1),
    ("a_unless", 1),
    ("p_verdict", 1),
    ("p_place", 1),
    ("p_other", 1),
    ("p_cause", 1),
    ("p_eta", 1),
    ("p_wait", 1),
    ("slow", 1),
    ("path_n", 1),
    ("path", 12),
    ("log_n", 1),
    ("log", 128),
    // Play screen.
    ("cursor", 1),
    ("row", 1),
    ("top", 1),
    ("list_n", 1),
    ("list", 10),
    ("think", 1),
    ("toast", 1),
    ("card", 1),
    // The person the player has picked by name, or nobody.
    ("pick", 1),
    ("shown", 1),
    ("scroll", 1),
    ("cam", 1),
    ("beam", 1),
    ("heading", 1),
    ("ship_x", 1),
    ("ship_y", 1),
    ("wake", 24),
    ("walk", 10),
    ("flash", 1),
    ("strike", 1),
    // Text.
    // What she knows when she speaks, one bit for each fact.
    ("facts", 1),
    // A yes or no she waits for: what it is about, and about whom.
    ("ask_kind", 1),
    ("ask_who", 1),
    // A box put aside while a menu is up.
    ("box_mode", 1),
    ("box_face", 1),
    ("box_row", 1),
    ("t_ptr", 1),
    ("t_x", 1),
    ("t_y", 1),
    ("t_left", 1),
    ("t_color", 1),
    ("t_speed", 1),
    ("t_done", 1),
    ("t_dirty", 1),
    ("face", 1),
    ("arg", 8),
    // What the save keeps.
    ("sv_turn", 1),
    ("sv_night", 1),
    ("sv_done", 1),
    ("sv_open", 1),
    ("sv_best", 1),
    ("sv_carried", 1),
    ("sv_stars", 8),
    ("sv_habit", 16),
    ("sv_trouble", 7),
    ("sv_screen", 1),
    ("sv_flash", 1),
    ("sv_lit", 8),
    ("sv_extra", 1),
    // How the last trip went for everybody in open water, four bits each, and
    // the same for Mrs Lund and Old Brandt on the night of the spring tide.
    ("sv_past", 2),
    ("sv_fate", 1),
    // 1 by the card, 2 kind, 0 if nobody has been asked.
    ("sv_pace", 1),
    // Watches without a star in a row: the night's number times 16, and how many.
    ("sv_tries", 1),
    // A watch in progress was found in the save: 1 if it can be gone on with, 2 if
    // it could not be read.
    ("kept", 1),
    ("damaged", 1),
    ("song", 1),
    // The town seen from the water.
    ("weather", 1),
    ("dark", 1),
    ("windows", 1),
    ("windows_to", 1),
];

/// Byte offset of a field from the start of external working RAM.
pub fn offset(name: &str) -> usize {
    let mut at = 0;
    for (n, words) in FIELDS {
        if *n == name {
            return at;
        }
        at += words * 4;
    }
    panic!("no state field named {name}");
}

pub fn size() -> usize {
    FIELDS.iter().map(|f| f.1 * 4).sum()
}

pub const SCENES: [&str; 5] = ["TITLE", "BRIEF", "PLAY", "RESULT", "ENDING"];
pub const MODES: [&str; 10] = [
    "ROAM", "SLIP", "THINK", "PLAN", "TOLD", "LOG", "PAUSE", "DONE", "LIST", "ASK",
];

/// Number of a scene or mode by name.
pub fn index(names: &[&str], name: &str) -> u32 {
    names
        .iter()
        .position(|n| *n == name)
        .unwrap_or_else(|| panic!("no state named {name}")) as u32
}
