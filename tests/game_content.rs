//! Words, pictures, header and save, checked without running the cartridge.

#[path = "support/game.rs"]
mod support;

use ferry::game::build::{HEADER, Header, supply_logo, write_header};
use ferry::game::echo::{ECHOES, KNOWN, SMILE, WORRY, faces, find};
use ferry::game::font;
use ferry::game::nights::{EBBING, MAKING, Shift, campaign, open_water, rule, streams};
use ferry::game::rules::*;
use ferry::game::save::{COPY, Save};
use ferry::game::says::{self, SAYS};
use ferry::game::text::{LINES, PLACES as NAMES, width, wrap};
use ferry::rom::{HeaderState, LogoState, inspect_rom};
use support::cart;

const PLAIN: usize = 224;
const WITH_FACE: usize = 189;
/// The round A key sits over the end of the third line.
const KEY: usize = 18;

fn line(name: &str) -> &'static str {
    LINES.iter().find(|l| l.0 == name).expect(name).1
}

/// The widest thing each blank can hold, except the message blanks.
fn fill(s: &str, messages: [&str; 4]) -> String {
    // Codes 3 and 6 are names too, 7 to 9 are times.
    let s = s.replace(['\x03', '\x06'], "\x1c");
    let s = s.replace(['\x07', '\x08', '\x09'], "\x14");
    let (dry, over) = (s.contains("water for"), s.contains("under water"));
    let first = match () {
        () if dry => "The Marsh",
        () if over => "Town Quay",
        () => "The Infirmary",
    };
    let second = if s.contains('\x10') && first == "The Infirmary" {
        "Town Quay"
    } else {
        "The Infirmary"
    };
    let place = |s: &str| {
        let mut c = s.chars();
        c.next()
            .map(|a| a.to_uppercase().chain(c).collect::<String>())
            .unwrap_or_default()
    };
    let widest = NAMES
        .map(place)
        .into_iter()
        .max_by_key(|p| width(p))
        .expect("places");
    s.chars().fold(String::new(), |mut out, c| {
        match c as u32 {
            0x10 => out.push_str(first),
            0x11 => out.push_str(second),
            0x12 | 0x13 => out.push_str(&widest),
            0x14..0x18 => out.push_str("00:00"),
            0x18..0x1c => out.push_str("88"),
            i @ 0x1c..0x20 => out.push_str(messages[i as usize - 0x1c]),
            _ => out.push(c),
        }
        out
    })
}

fn fits(s: &str, room: usize, key: bool) -> Result<(), String> {
    let lines = wrap(s, room);
    let wide = lines.iter().map(|l| width(l.trim_end())).max().unwrap_or(0);
    let last = lines.get(2).map_or(0, |l| width(l.trim_end()));
    if lines.len() > 3 {
        Err(format!("{} lines: {s:?}", lines.len()))
    } else if wide > room {
        Err(format!("{wide} dots wide: {s:?}"))
    } else if key && last > room - KEY {
        Err(format!("runs under the key: {s:?}"))
    } else {
        Ok(())
    }
}

fn shifts() -> Vec<Shift> {
    let mut all = campaign();
    all.extend(open_water());
    all
}

#[test]
fn every_line_fits_the_panel_at_its_widest() {
    let mut bad = Vec::new();
    let mut check = |s: String, room, key| bad.extend(fits(&s, room, key).err());
    let all = shifts();
    let names: Vec<&str> = all
        .iter()
        .flat_map(|s| s.fares.iter().map(|f| f.name.as_str()))
        .collect();
    let name = names.iter().max_by_key(|n| width(n)).expect("names");
    let why = ["WHY", "WHY1", "WHY2", "WHY3"].map(line);
    let unless = ["UNLESS", "UNLESS1", "UNLESS2", "UNLESS3"].map(line);
    let widest = |v: &[&'static str]| *v.iter().max_by_key(|s| width(s)).expect("lines");
    // Said by the mate, beside her picture, and waiting for the A key.
    for n in [
        "TOO_LATE",
        "TURNED",
        "THINK",
        "THINK1",
        "THINK2",
        "END1",
        "HOME",
        "HOME1",
        "HOME2",
        "END3",
        "GOLD",
        "FAIR",
        "THIN",
        "BABY",
        "RELIT",
        "RELIT1",
        "FATE_LUND",
        "FATE_LUND1",
        "FATE_LUND2",
        "FATE_LUND3",
        "FATE_BRANDT",
        "FATE_BRANDT1",
        "FATE_BRANDT2",
        "FATE_BRANDT3",
    ] {
        check(fill(line(n), [name, "", "", ""]), WITH_FACE, true);
    }
    // Her answers and her news, in every way the lines can follow each other.
    let speeches: [&[&str]; 11] = [
        &["CAUSE", "OPENS", "PLAN", "NOTE"],
        &["NOLAND", "WARN"],
        &["CAUSE", "HOLDS", "WARN"],
        &["CAUSE", "OPENS", "STOP"],
        &["SLIPS", "WARN"],
        &["REOPEN", "WARN"],
        &["BOARDS", "WARN"],
        &["CALLS"],
        &["LANDS"],
        &["FULL"],
        &["RELIT"],
    ];
    let single = ["DARK", "LAST", "DOCKS", "COMES", "FREES", "MUSE", "HALT"];
    let single = single.iter().map(std::slice::from_ref);
    let mut ways = 0;
    for topics in speeches.into_iter().chain(single) {
        for s in follow(topics) {
            ways += 1;
            // A shorter name can break a line in a worse place than a longer one.
            for name in &names {
                check(fill(&s, [name, "", "", ""]), WITH_FACE, true);
            }
        }
    }
    println!("{ways} ways to speak");
    // What becomes of people: the berth and the word, whoever it is.
    for e in ECHOES {
        for (said, way) in [
            ("LANDS", 0),
            ("LANDS_NEAR", 1),
            ("LANDS_BY_LEAVE", 1),
            ("LANDS_LATE", 2),
        ] {
            let said = SAYS.iter().find(|l| l.name == said).expect("a landing");
            let s = if e.whole {
                String::new()
            } else {
                fill(said.text, [e.name, "", "", ""]) + " "
            };
            check(fill(&(s + e.words[way]), [""; 4]), WITH_FACE, true);
        }
        check(e.words[3].into(), WITH_FACE, true);
    }
    let calls = fill(&follow(&["CALLS"])[0], [name, "", "", ""]);
    for words in KNOWN.iter().flatten() {
        check(format!("{calls} {words}"), WITH_FACE, true);
    }
    for s in follow(&["BERTH"]) {
        check(fill(&s, [""; 4]), PLAIN, false);
    }
    for (i, r) in all
        .iter()
        .flat_map(|s| s.fares.iter())
        .map(|f| (&f.name, &f.request))
    {
        let own = |s: &str| s.replace('\x11', NAMES[r.to as usize]);
        for s in follow(&["STAYS"]) {
            for why in &why {
                check(fill(&own(&s), [i, "", why, ""]), WITH_FACE, true);
            }
        }
        for s in follow(&["ASKS"]) {
            check(fill(&own(&s), [i, "", "", ""]), PLAIN, false);
        }
        for who in ["SERVE", "SERVE1", "SERVE2"] {
            let who = fill(line(who), ["", "", "", i]);
            for slip in ["SLIP", "SLIP_ONE"] {
                let s = fill(line(slip), ["", &who, widest(&unless), ""]);
                check(s, PLAIN, false);
            }
        }
    }
    for n in [
        "CREDIT",
        "CREDIT1",
        "CREDIT2",
        "DAMAGED",
        "DAMAGED1",
        "DAMAGED2",
        "OVER",
        "OPEN_SHUT",
        "OPEN_MENU",
        "OPEN_FIRST",
        "RESUME",
        "PACE",
        "PACE1",
        "ASK_PACE",
        "AFTER",
        "AFTER_ON",
        "PAUSE3",
        "MENU_NEW",
        "LIST_NONE",
    ] {
        check(fill(line(n), [""; 4]), PLAIN, false);
    }
    check(line("BELAY").into(), PLAIN, false);
    let open = fill(line("OPEN_MENU"), [""; 4]);
    for s in &all {
        check(fill(line("NIGHT"), [&s.title, "", "", ""]), PLAIN, false);
        for third in [line("OPEN_SHUT"), &open] {
            check(fill(line("MENU"), [&s.title, third, "", ""]), PLAIN, false);
        }
        for b in &s.brief {
            check((*b).into(), WITH_FACE, true);
        }
        let card = |end: &str| fill(line("CARD_NEXT"), [""; 4]) + end;
        for end in [s.won, line("RECORD"), line("TOO_LATE")] {
            check(card(end), WITH_FACE, true);
        }
        for end in [s.lost, s.lost_lit] {
            check(end.into(), WITH_FACE, true);
        }
        for f in &s.fares {
            let rule = rule(&f.request);
            for n in ["WAITS", "RIDES"] {
                check(
                    fill(line(n), [&f.name, &rule, "", &f.card]),
                    WITH_FACE,
                    false,
                );
            }
            let names = [&f.name, "", "", ""];
            check(card(&fill(line("LEFT"), names)), WITH_FACE, true);
            for g in s.fares.iter().filter(|g| g.name != f.name) {
                for n in ["LEFT1", "LEFT2"] {
                    let names = [f.name.as_str(), &g.name, "", ""];
                    check(card(&fill(line(n), names)), WITH_FACE, true);
                }
            }
            // The list keeps each person on one line.
            for (n, from, to) in [
                ("LIST_AT", f.request.from, f.request.to),
                ("LIST_ON", 1, f.request.to),
                ("LIST_ONLY", 1, f.request.to),
            ] {
                let short = |p: u8| {
                    [
                        "SHORT", "SHORT1", "SHORT2", "SHORT3", "SHORT4", "SHORT5", "SHORT6",
                    ][p as usize]
                };
                let row = fill(line(n), [&f.name, line(short(to)), "", line(short(from))]);
                if wrap(&row, PLAIN).len() != 1 {
                    check(format!("{row}\n\n\n\n"), PLAIN, false);
                }
            }
        }
    }
    for n in [
        "PLACE", "PLACE1", "PLACE2", "PLACE3", "PLACE4", "PLACE5", "PLACE6",
    ] {
        check(fill(line("NOTE"), ["", line(n), "", ""]), PLAIN, false);
    }
    // The log shows three entries at once, so each has to stay on one line.
    let tools = SAYS.iter().filter(|l| l.topic.starts_with("LOG"));
    let notes = LINES.iter().filter(|(n, _)| n.starts_with("LOG_"));
    for (n, l) in notes.copied().chain(tools.map(|l| (l.name, l.text))) {
        let s = fill(l, ["", name, "", ""]);
        if wrap(&s, PLAIN).len() != 1 {
            check(format!("{n} {s}\n\n\n\n"), PLAIN, false);
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Every way one line of each topic can follow another, where the facts they need
/// do not rule each other out. A topic may have nothing to say.
fn follow(topics: &[&str]) -> Vec<String> {
    let apart = [
        says::F_GO | says::F_TURN | says::F_WAIT | says::F_NO,
        says::F_TIDE | says::F_FOG | says::F_TAKEN | says::F_EAST,
        says::F_TIDE | says::F_FOG | says::F_TAKEN | says::F_EAST | says::F_HERE,
        // Without trouble she simply goes, and only then past one.
        says::F_GO | says::F_TIDE | says::F_TAKEN | says::F_EAST | says::F_FOG,
        says::F_OVER | says::F_TURN | says::F_WAIT,
        says::F_ABOARD | says::F_FETCH,
        // She turns only for somebody aboard.
        says::F_TURN | says::F_FULL,
        says::F_EAST | says::F_WAIT,
        says::F_FOG | says::F_WAIT,
        says::F_EAST | says::F_TURN,
    ];
    let mut out: Vec<(String, u32, u32)> = vec![(String::new(), 0, 0)];
    for t in topics {
        let mut next = Vec::new();
        for (words, need, never) in out {
            let may_skip = topics.len() > 1 && matches!(*t, "CAUSE" | "OPENS" | "NOTE" | "WARN");
            if may_skip {
                next.push((words.clone(), need, never));
            }
            // Somebody with no landing there is never said to land late.
            let mine = |l: &&says::Line| topics[0] != "NOLAND" || l.name != "NEWS_LATE";
            for l in SAYS.iter().filter(|l| l.topic == *t).filter(mine) {
                let (need, never) = (need | l.need, never | l.never);
                let fits = need & never == 0 && apart.iter().all(|a| (need & a).count_ones() < 2);
                if fits {
                    let gap = if words.is_empty() { "" } else { " " };
                    next.push((format!("{words}{gap}{}", l.text), need, never));
                }
            }
        }
        out = next;
    }
    out.into_iter().map(|o| o.0).collect()
}

#[test]
fn a_line_that_is_too_long_is_caught() {
    assert!(fits(&"fog ".repeat(60), PLAIN, false).is_err());
    assert!(fits(&"w".repeat(80), PLAIN, false).is_err());
}

#[test]
fn words_use_only_glyphs_we_have_and_plain_marks() {
    let all = shifts();
    let mut texts: Vec<&str> = LINES.iter().map(|l| l.1).collect();
    texts.extend(SAYS.iter().map(|l| l.text));
    texts.extend(ferry::game::echo::words().map(|w| -> &str { w }));
    for s in &all {
        texts.extend(
            s.fares
                .iter()
                .flat_map(|f| [f.name.as_str(), f.card.as_str()]),
        );
        texts.extend(&s.brief);
        texts.extend([s.title.as_str(), s.won, s.lost, s.lost_lit]);
    }
    for t in &texts {
        for c in t.chars().filter(|c| *c >= ' ') {
            assert!(c.is_ascii() && font::has(c), "{c:?} in {t:?}");
        }
        let (on, off) = (t.matches('\x01').count(), t.matches('\x02').count());
        assert_eq!(on, off, "a highlight is left open in {t:?}");
    }
    assert!(!font::has('\u{2014}') && !font::has('\u{1f6a2}'));
}

/// The berths a card promises, read from its words alone.
fn promised(words: &str, flood: bool) -> Vec<u8> {
    let plain = words.replace(['\x01', '\x02'], "").to_lowercase();
    (0..PLACES as u8)
        .filter(|p| {
            let name = NAMES[*p as usize].trim_start_matches("the ").to_lowercase();
            if plain.contains(&format!("hearth but {name}")) {
                return false;
            }
            let hearth = (plain.contains("any other hearth") || plain.contains("any hearth but"))
                && line(&format!(
                    "PLACE{}",
                    if *p == 0 {
                        String::new()
                    } else {
                        p.to_string()
                    }
                ))
                .contains("hearth");
            let wet = plain.contains(&format!("{name} in a flood"));
            hearth || plain.contains(&name) && (flood || !wet)
        })
        .collect()
}

/// Every card in the game, at every berth, dry and flooded: who the card says
/// may land there, and who does.
#[test]
fn every_card_says_what_the_landing_rule_does() {
    let (mut cards, mut landings) = (0, 0);
    for s in shifts() {
        for f in &s.fares {
            let words = rule(&f.request);
            for flood in [false, true] {
                let mut night = s.night.clone();
                night.tide.fill(if flood { 110 } else { 80 });
                let promised = promised(&words, flood);
                let h = Harbor::new(&night);
                for p in 0..PLACES as u8 {
                    // Nobody is put off where they got on. The card need not
                    // say so.
                    let here = p == f.request.from;
                    assert_eq!(
                        h.lands(&f.request, p, 0).is_ok(),
                        promised.contains(&p) && !here,
                        "{}: {} at {} (flood {flood}): {words:?}",
                        s.title,
                        f.name,
                        NAMES[p as usize],
                    );
                    landings += u32::from(promised.contains(&p) && !here);
                }
            }
            cards += 1;
        }
    }
    println!("{cards} cards, {landings} landings");
}

/// The arrow on the tide board turns once at each slack water and never flutters.
#[test]
fn the_tide_arrow_turns_only_at_slack_water() {
    for s in shifts() {
        let run: Vec<u8> = streams(&s.night)[..MINUTES as usize].to_vec();
        for t in 12..MINUTES as usize - 12 {
            let (was, is) = (s.night.tide[t - 12], s.night.tide[t + 11]);
            match run[t] {
                MAKING => assert!(is > was, "{} {t}", s.title),
                EBBING => assert!(was > is, "{} {t}", s.title),
                _ => assert!(is.abs_diff(was) < 7, "{} {t}", s.title),
            }
        }
        let turns: Vec<u8> = run.chunk_by(|a, b| a == b).map(|c| c[0]).collect();
        assert!(turns.len() <= 6, "{}: {turns:?}", s.title);
        assert!(
            turns
                .windows(2)
                .all(|w| w[0] | w[1] != MAKING | EBBING || w.contains(&0)),
            "{turns:?}"
        );
    }
}

/// What the note on a berth offers is what the berth serves.
#[test]
fn every_berth_note_lists_its_services() {
    for (p, serves) in SERVES.iter().enumerate() {
        let n = if p == 0 { String::new() } else { p.to_string() };
        let note = line(&format!("PLACE{n}")).to_lowercase();
        for (why, word) in [
            (DOCTOR, "doctor"),
            (TRAIN, "train"),
            (HOME, "hearth"),
            (CARGO, "cargo"),
        ] {
            assert_eq!(
                serves >> why & 1 != 0,
                note.contains(word),
                "{note} and {word}"
            );
        }
    }
}

#[test]
fn the_header_is_one_a_console_accepts_once_the_logo_is_in() {
    let rom = &cart().rom;
    let h = inspect_rom(rom).unwrap();
    assert_eq!(
        (h.header, h.logo),
        (HeaderState::CheckedComplement, LogoState::Blank)
    );
    assert_eq!(&rom[0xa0..0xb3], b"NIGHT FERRY\0ZNFEPL\x96");
    assert!(
        rom.windows(10).any(|w| w == b"SRAM_V113\0"),
        "no save type string"
    );

    // A wrong checksum is what a console stops at.
    let mut wrong = rom.clone();
    wrong[0xbd] ^= 1;
    assert!(inspect_rom(&wrong).is_err());

    // Supplying a logo touches nothing else.
    let mut with = rom.clone();
    supply_logo(&mut with, &[0x5a; 156]).unwrap();
    assert_eq!(&with[0x04..0xa0], &[0x5a; 156]);
    assert_eq!((&with[..4], &with[0xa0..]), (&rom[..4], &rom[0xa0..]));
    assert_eq!(
        inspect_rom(&with).unwrap().logo,
        LogoState::PresentUnchecked
    );
    assert!(supply_logo(&mut with, &[0; 156]).is_err(), "a blank logo");
    assert!(supply_logo(&mut with, &[1; 20]).is_err(), "a short file");
    assert!(supply_logo(&mut with, rom).is_err(), "our own blank image");
    assert!(
        write_header(
            &mut with,
            &Header {
                title: "far too long a name",
                ..HEADER
            }
        )
        .is_err()
    );
    assert!(
        write_header(
            &mut with,
            &Header {
                code: "zz",
                ..HEADER
            }
        )
        .is_err()
    );
}

#[test]
fn saves_read_back_and_damage_is_noticed() {
    let mut s = Save::at_night(5);
    s.set("sv_turn", 9);
    let ram = s.image();
    assert_eq!(Save::read(&ram), Some(s.clone()));
    for at in [0, 4, 77, 203] {
        let mut bad = ram.clone();
        bad[COPY + at] ^= 1;
        assert_eq!(Save::read(&bad), None, "byte {at}");
    }
    assert_eq!(Save::read(&[0xff; 0x8000]), None);
    // A log from the first version, which knew less.
    s.set("sv_carried", 30);
    s.set("sv_past", 0x1234);
    let [third, second, first] = s.old_images().map(|o| Save::read(&o).expect("an old log"));
    assert_eq!((first.get("sv_night"), first.get("sv_screen")), (5, 0));
    assert_eq!(first.get("sv_extra"), 16);
    assert_eq!((second.get("sv_screen"), second.get("sv_past")), (1, 0));
    // What the third one remembered of a trip could be wrong, so it is forgotten.
    assert_eq!((third.get("sv_screen"), third.get("sv_past")), (1, 0));
}

#[test]
fn the_build_gives_the_same_image_twice() {
    let first = cart().rom.clone();
    ferry::game::build::build().unwrap();
    assert!(std::fs::read(ferry::game::build::IMAGE).unwrap() == first);
}

/// Everybody on the rota has a word for each way it can go, and it is theirs.
#[test]
fn everybody_on_the_rota_has_their_own_words() {
    let mut used = Vec::new();
    for (n, s) in campaign().iter().enumerate() {
        for f in &s.fares {
            let row = f.request.echo;
            // Loads have no voice, but for the two that a life hangs on.
            if f.request.need == CARGO || f.name == "mail" {
                continue;
            }
            assert!(row != NOBODY, "night {}: no words for {}", n + 1, f.name);
            let e = &ECHOES[usize::from(row)];
            assert_eq!((e.night, e.name), (n + 1, f.name.as_str()));
            used.push(row);
            let near = (0..PLACES as u8).any(|p| {
                let h = Harbor::new(&s.night);
                p != f.request.to
                    && (h.lands(&f.request, p, 0).is_ok()
                        || p == EAST
                            && !f.request.strict
                            && f.request.from != p
                            && SERVES[EAST as usize] >> f.request.need & 1 != 0
                            && s.night.tide.iter().any(|t| t >> 5 >= SPRING))
            });
            assert_eq!(
                near,
                !e.words[1].is_empty(),
                "{} on night {}",
                f.name,
                n + 1
            );
            assert!(
                [0, 2, 3].iter().all(|i| !e.words[*i].is_empty()),
                "{}",
                f.name
            );
        }
    }
    used.sort_unstable();
    used.dedup();
    assert_eq!(used.len(), ECHOES.len(), "words for nobody");
}

/// She never grins over somebody late or left, and never frets over somebody who
/// is where they asked to be. There is a face for each word, and no other.
#[test]
fn her_face_goes_with_her_words() {
    assert_eq!(faces().count(), ECHOES.len() * 4);
    for (e, face) in ECHOES.iter().zip(faces().collect::<Vec<_>>().chunks(4)) {
        let at = format!("{} on night {}", e.name, e.night);
        for (way, mark) in e.faces.bytes().enumerate() {
            let none = e.words[way].is_empty();
            assert!(
                if none {
                    mark == b'-'
                } else {
                    b"spw".contains(&mark)
                },
                "{at}"
            );
        }
        assert_eq!(e.faces.len(), 4, "{at}");
        assert!(
            face[0] != WORRY && face[2] != SMILE && face[3] != SMILE,
            "{at}"
        );
    }
    let finch = find(5, "Mr Finch", 0).expect("Mr Finch");
    let near = faces().nth(usize::from(finch) * 4 + 1);
    assert_eq!(near, Some(WORRY), "no jokes at all");
}
