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
    ("o_why", 1),
    ("o_unless", 1),
    ("dest", 1),
    ("hold", 1),
    ("relit", 1),
    ("points", 1),
    ("landed", 1),
    ("over", 1),
    ("seats", 10),
    ("ev_in", 1),
    ("ev_out", 1),
    ("ev", 32),
    // The crew agent: what it was asked and what it answered.
    ("a_start", 1),
    ("a_time", 1),
    ("a_place", 1),
    ("a_why", 1),
    ("a_unless", 1),
    ("p_verdict", 1),
    ("p_place", 1),
    ("p_cause", 1),
    ("p_eta", 1),
    ("p_wait", 1),
    ("rt_at", 11),
    ("rt_step", 11),
    ("path_n", 1),
    ("path", 12),
    ("log_n", 1),
    ("log", 64),
    // Play screen.
    ("cursor", 1),
    ("row", 1),
    ("think", 1),
    ("toast", 1),
    ("card", 1),
    ("shown", 1),
    ("scroll", 1),
    ("cam", 1),
    ("beam", 1),
    ("heading", 1),
    ("ship_x", 1),
    ("ship_y", 1),
    ("wake", 24),
    ("flash", 1),
    // Text.
    ("t_ptr", 1),
    ("t_x", 1),
    ("t_y", 1),
    ("t_left", 1),
    ("t_color", 1),
    ("t_speed", 1),
    ("t_done", 1),
    ("t_dirty", 1),
    ("face", 1),
    ("arg", 4),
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
    ("damaged", 1),
    ("song", 1),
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
pub const MODES: [&str; 8] = [
    "ROAM", "SLIP", "THINK", "PLAN", "TOLD", "LOG", "PAUSE", "DONE",
];

/// Number of a scene or mode by name.
pub fn index(names: &[&str], name: &str) -> u32 {
    names
        .iter()
        .position(|n| *n == name)
        .unwrap_or_else(|| panic!("no state named {name}")) as u32
}
