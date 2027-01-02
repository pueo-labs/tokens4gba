//! The people of the harbor: a face for each card, and a small figure who
//! waits, waves and walks.

use super::paint::{Canvas, Rgb, bayer, hex};
use super::rules::CARGO;

/// How many different people, counting things in crates as one.
pub const LOOKS: usize = 17;
/// The one who is not a person.
const GOAT: usize = LOOKS - 1;
/// Stand, wave, and two steps.
pub const POSES: usize = 4;

const INK: Rgb = hex(0x2a1c28);
const NAVY: u32 = 0x21305a;
const BLUE: u32 = 0x35508a;
const SKY: u32 = 0x5a8fb8;
const WHITE: u32 = 0xfff6e8;
const RED: u32 = 0xb8484c;
const GOLD: u32 = 0xe0a838;
const OCHRE: u32 = 0xb07a28;
const BROWN: u32 = 0x7c4a3c;
const DARK: u32 = 0x4a3038;
const BLACK: u32 = 0x2a1c28;

#[derive(Clone, Copy, PartialEq)]
enum Hat {
    None,
    Scarf,
    Nurse,
    Brim,
    Cap,
    Peak,
    Hood,
}

struct Look {
    /// 0 is pale and 2 is dark.
    skin: usize,
    hair: u32,
    long: bool,
    hat: Hat,
    hat_color: u32,
    coat: u32,
    beard: bool,
    glasses: bool,
    child: bool,
}

const PLAIN: Look = Look {
    skin: 1,
    hair: DARK,
    long: false,
    hat: Hat::None,
    hat_color: NAVY,
    coat: BLUE,
    beard: false,
    glasses: false,
    child: false,
};

/// Everybody but number 0, which is a crate.
const PEOPLE: [(&str, Look); GOAT - 1] = [
    (
        "Mrs Oake",
        Look {
            skin: 0,
            hair: WHITE,
            long: true,
            hat: Hat::Scarf,
            hat_color: RED,
            coat: BROWN,
            ..PLAIN
        },
    ),
    (
        "Nurse Pell",
        Look {
            skin: 2,
            hair: BLACK,
            hat: Hat::Nurse,
            hat_color: WHITE,
            coat: SKY,
            ..PLAIN
        },
    ),
    (
        "Dr Hale",
        Look {
            skin: 0,
            hair: OCHRE,
            long: true,
            glasses: true,
            coat: WHITE,
            ..PLAIN
        },
    ),
    (
        "Dr Amsel",
        Look {
            skin: 2,
            hair: BLACK,
            glasses: true,
            hat: Hat::Brim,
            hat_color: DARK,
            coat: WHITE,
            ..PLAIN
        },
    ),
    (
        "Old Brandt",
        Look {
            skin: 0,
            hair: WHITE,
            beard: true,
            hat: Hat::Hood,
            hat_color: OCHRE,
            coat: OCHRE,
            ..PLAIN
        },
    ),
    (
        "Nell",
        Look {
            skin: 1,
            hair: RED,
            long: true,
            coat: NAVY,
            ..PLAIN
        },
    ),
    (
        "Keeper Ede",
        Look {
            skin: 1,
            hair: DARK,
            beard: true,
            hat: Hat::Peak,
            hat_color: NAVY,
            coat: NAVY,
            ..PLAIN
        },
    ),
    (
        "Mr Finch",
        Look {
            skin: 0,
            hair: BROWN,
            hat: Hat::Brim,
            hat_color: RED,
            coat: GOLD,
            ..PLAIN
        },
    ),
    (
        "Pilot Roe",
        Look {
            skin: 2,
            hair: BLACK,
            hat: Hat::Peak,
            hat_color: WHITE,
            coat: GOLD,
            ..PLAIN
        },
    ),
    (
        "Sam",
        Look {
            skin: 1,
            hair: OCHRE,
            hat: Hat::Cap,
            hat_color: SKY,
            coat: RED,
            ..PLAIN
        },
    ),
    (
        "Ida and child",
        Look {
            skin: 2,
            hair: BLACK,
            long: true,
            hat: Hat::Scarf,
            hat_color: GOLD,
            coat: RED,
            child: true,
            ..PLAIN
        },
    ),
    (
        "Lund",
        Look {
            skin: 0,
            hair: GOLD,
            long: true,
            hat: Hat::Brim,
            hat_color: SKY,
            coat: BLUE,
            ..PLAIN
        },
    ),
    (
        "Brother Anselm",
        Look {
            skin: 1,
            hair: BROWN,
            hat: Hat::Hood,
            hat_color: BROWN,
            coat: BROWN,
            ..PLAIN
        },
    ),
    (
        "porter",
        Look {
            skin: 1,
            hair: BLACK,
            hat: Hat::Cap,
            hat_color: BROWN,
            coat: OCHRE,
            ..PLAIN
        },
    ),
    (
        "bride",
        Look {
            skin: 1,
            hair: BROWN,
            long: true,
            hat: Hat::Scarf,
            hat_color: WHITE,
            coat: WHITE,
            ..PLAIN
        },
    ),
];

/// Which face and figure belong to a name.
pub fn look(name: &str, need: u8) -> u8 {
    let known = PEOPLE.iter().position(|p| name.contains(p.0));
    let crates = ["Blood", "Mail", "Medicine", "supper", "piano"];
    let other = match name {
        n if need == CARGO || crates.iter().any(|c| n.contains(c)) => 0,
        "Choir" | "The choir" => 13,
        "Two cousins" => 10,
        "A goat" => GOAT as u8,
        _ => 14,
    };
    known.map_or(other, |p| p as u8 + 1)
}

fn skin(tone: usize) -> [Rgb; 3] {
    [
        [hex(0xe8b084), hex(0xc98a62), hex(0xa86a4c)],
        [hex(0xc98a62), hex(0xa86a4c), hex(0x7c4a3c)],
        [hex(0xa86a4c), hex(0x7c4a3c), hex(0x4a3038)],
    ][tone]
}

/// The next darker color of the same kind.
fn shade(c: u32) -> Rgb {
    hex(match c {
        WHITE => SKY,
        GOLD => OCHRE,
        OCHRE => BROWN,
        SKY => BLUE,
        BLUE => NAVY,
        RED => BROWN,
        BROWN => DARK,
        _ => 0x141830,
    })
}

fn backdrop(c: &mut Canvas) {
    for y in 0..32 {
        for x in 0..32 {
            let warm = 1.0 - ((x as f32 - 4.0).hypot(y as f32 - 4.0) / 26.0);
            let t = warm + (bayer(x, y) - 0.5) * 0.3;
            let tone = if t > 0.55 {
                0x35508a
            } else if t > 0.2 {
                0x21305a
            } else {
                0x141830
            };
            c.set(x, y, hex(tone));
        }
    }
}

fn crates() -> Canvas {
    let mut c = Canvas::new(32, 32);
    backdrop(&mut c);
    for (x, y, w, h) in [(3, 17, 14, 13), (17, 19, 12, 11), (9, 5, 13, 12)] {
        c.rect(x, y, w, h, hex(DARK));
        c.rect(x + 1, y + 1, w - 2, h - 2, hex(OCHRE));
        c.rect(x + 1, y + 1, w - 2, 1, hex(0xffd470));
        for j in (y + 4..y + h - 1).step_by(3) {
            c.rect(x + 1, j, w - 2, 1, hex(BROWN));
        }
        c.rect(x + 2, y + 1, 2, h - 2, hex(GOLD));
        c.rect(x + w - 4, y + 1, 2, h - 2, hex(BROWN));
    }
    c.rect(13, 9, 5, 4, hex(WHITE));
    c.rect(14, 10, 3, 1, hex(RED));
    c
}

/// She is looking at your hat.
fn goat() -> Canvas {
    let mut c = Canvas::new(32, 32);
    backdrop(&mut c);
    let (coat, dim, deep) = (hex(WHITE), hex(0xe8b084), hex(0xa86a4c));
    for y in 21..32 {
        let half = 6 + (y - 21);
        for x in 15 - half..15 + half {
            c.set(x, y, if x < 18 { coat } else { dim });
        }
    }
    // Horns, swept back, and ears held out.
    for (i, x) in [(0, 10), (0, 11), (1, 20), (1, 21)] {
        let lean = if i == 0 { -3 } else { 3 };
        c.line(x, 9, x + lean, 1, hex(if i == 0 { GOLD } else { OCHRE }));
    }
    c.disc(6.0, 12.5, 4.2, 2.2, dim);
    c.disc(6.0, 12.5, 2.6, 1.0, deep);
    c.disc(25.0, 12.5, 4.2, 2.2, dim);
    c.disc(25.0, 12.5, 2.6, 1.0, deep);
    c.disc(15.5, 13.0, 7.0, 6.0, coat);
    c.disc(15.5, 19.5, 5.0, 6.5, coat);
    for y in 8..26 {
        for x in 19..24 {
            let top = ((x as f32 - 15.5) / 7.0).hypot((y as f32 - 13.0) / 6.0) <= 1.0;
            let nose = ((x as f32 - 15.5) / 5.0).hypot((y as f32 - 19.5) / 6.5) <= 1.0;
            if (top || nose) && (x > 20 || bayer(x, y) > 0.5) {
                c.set(x, y, dim);
            }
        }
    }
    // A tuft, and eyes with the pupil lying down.
    c.rect(13, 6, 5, 3, dim);
    c.rect(14, 5, 2, 2, coat);
    for x in [10, 18] {
        c.rect(x, 12, 4, 3, hex(GOLD));
        c.rect(x, 13, 4, 1, INK);
        c.rect(x, 11, 4, 1, deep);
    }
    c.rect(13, 22, 2, 1, INK);
    c.rect(17, 22, 2, 1, INK);
    c.rect(13, 24, 6, 1, deep);
    c.rect(14, 26, 4, 4, dim);
    c.rect(15, 30, 2, 2, dim);
    // What is left of the garden.
    c.line(19, 24, 24, 26, hex(0x2c9a78));
    c.rect(23, 25, 3, 2, hex(0x2c9a78));
    c
}

/// A face 32 dots square for the card.
pub fn portrait(n: usize) -> Canvas {
    if n == 0 {
        return crates();
    }
    if n == GOAT {
        return goat();
    }
    let l = &PEOPLE[n - 1].1;
    let mut c = Canvas::new(32, 32);
    backdrop(&mut c);
    let [light, mid, deep] = skin(l.skin);
    let hair = hex(l.hair);
    for y in 24..32 {
        let half = 8 + (y - 24) * 2;
        for x in 16 - half..16 + half {
            let tone = if x < 20 { hex(l.coat) } else { shade(l.coat) };
            c.set(x, y, tone);
        }
    }
    c.line(16, 27, 16, 31, shade(l.coat));
    if l.hat == Hat::Hood {
        c.disc(16.0, 15.0, 11.0, 12.0, shade(l.hat_color));
        c.disc(15.2, 14.4, 10.0, 11.2, hex(l.hat_color));
    }
    if l.long {
        c.disc(16.0, 17.0, 10.0, 10.0, hair);
        c.rect(6, 17, 20, 9, hair);
        c.rect(8, 15, 1, 10, shade(l.hair));
    } else {
        c.disc(16.0, 14.0, 8.6, 8.4, hair);
    }
    c.rect(13, 22, 7, 5, deep);
    c.disc(16.0, 16.0, 7.2, 8.2, light);
    for y in 9..25 {
        for x in 19..24 {
            let inside = ((x as f32 - 16.0) / 7.2).hypot((y as f32 - 16.0) / 8.2) <= 1.0;
            if inside && (x > 20 || bayer(x, y) > 0.5) {
                c.set(x, y, mid);
            }
        }
    }
    // Fringe.
    for x in 9..24 {
        let drop = 10 + (x * 7 + n as i32 * 3) % 3;
        for y in 7..drop {
            if ((x as f32 - 16.0) / 7.8).hypot((y as f32 - 16.0) / 8.8) <= 1.0 {
                c.set(x, y, hair);
            }
        }
    }
    for x in [12, 18] {
        c.rect(x, 15, 3, 3, hex(WHITE));
        c.rect(x + 1, 15, 2, 3, INK);
        c.set(x + 1, 15, hex(WHITE));
        c.rect(x, 14, 3, 1, INK);
        c.rect(x, 12, 3, 1, if l.hair == WHITE { mid } else { hair });
    }
    if l.glasses {
        for x in [11, 17] {
            for i in 0..5 {
                c.set(x + i, 13, hex(GOLD));
                c.set(x + i, 18, hex(GOLD));
            }
            c.rect(x, 14, 1, 4, hex(GOLD));
        }
        c.rect(22, 14, 1, 4, hex(GOLD));
    }
    c.rect(16, 17, 1, 3, mid);
    c.rect(15, 19, 2, 1, mid);
    if l.beard {
        for y in 18..27 {
            for x in 8..25 {
                let d = ((x as f32 - 16.0) / 8.0).hypot((y as f32 - 18.5) / 7.6);
                let bare = (12..21).contains(&x) && y < 20 || (14..19).contains(&x) && y == 21;
                if d <= 1.0 && !bare {
                    let dim = x > 19 || bayer(x, y) > 0.85;
                    c.set(x, y, if dim { shade(l.hair) } else { hair });
                }
            }
        }
        c.rect(14, 21, 5, 1, deep);
    } else {
        c.rect(14, 21, 5, 1, if l.long { hex(RED) } else { deep });
        c.set(13, 20, mid);
        c.set(19, 20, mid);
    }
    let (hat, dim) = (hex(l.hat_color), shade(l.hat_color));
    match l.hat {
        Hat::None => {}
        Hat::Hood => c.rect(12, 26, 9, 2, dim),
        Hat::Scarf => {
            for y in 2..13 {
                for x in 5..28 {
                    let d = ((x as f32 - 16.0) / 10.4).hypot((y as f32 - 13.0) / 10.6);
                    if d <= 1.0 && (y < 9 || d > 0.82) {
                        c.set(x, y, if x > 20 { dim } else { hat });
                    }
                }
            }
            c.rect(6, 12, 2, 13, hat);
            c.rect(25, 12, 2, 13, dim);
            for x in (8..24).step_by(4) {
                c.set(x, 6, hex(WHITE));
            }
        }
        Hat::Nurse => {
            c.rect(9, 4, 15, 5, hat);
            c.rect(9, 8, 15, 1, dim);
            c.rect(15, 4, 2, 4, hex(RED));
            c.rect(14, 5, 4, 2, hex(RED));
        }
        Hat::Brim => {
            c.rect(10, 2, 13, 6, hat);
            c.rect(19, 2, 4, 6, dim);
            c.rect(10, 6, 13, 2, dim);
            c.rect(5, 8, 23, 2, hat);
            c.rect(6, 10, 21, 1, dim);
        }
        Hat::Cap => {
            c.disc(15.5, 7.0, 9.0, 4.6, hat);
            c.rect(20, 4, 4, 5, dim);
            c.rect(6, 9, 15, 2, dim);
        }
        Hat::Peak => {
            c.rect(7, 2, 19, 4, hat);
            c.rect(9, 6, 15, 3, dim);
            c.rect(15, 5, 3, 3, hex(0xffd470));
            c.rect(8, 9, 17, 2, INK);
        }
    }
    if l.child {
        // A small face at the shoulder.
        c.disc(26.0, 25.0, 4.6, 5.2, hair);
        c.disc(26.0, 26.0, 3.8, 4.2, light);
        c.set(24, 26, INK);
        c.set(27, 26, INK);
        c.rect(25, 28, 2, 1, deep);
        c.rect(21, 30, 11, 2, hex(GOLD));
    }
    c
}

/// A figure eight dots wide and sixteen high, feet on the lowest line.
pub fn figure(n: usize, pose: usize) -> Canvas {
    let mut c = Canvas::new(8, 16);
    if n == 0 {
        c.rect(1, 9, 6, 6, hex(OCHRE));
        c.rect(1, 9, 6, 1, hex(0xffd470));
        c.rect(1, 12, 6, 1, hex(BROWN));
        c.rect(3, 9, 1, 6, hex(BROWN));
        if pose == 1 {
            c.rect(3, 6, 2, 2, hex(0xffd470));
        }
        c.outline(hex(0x141830));
        return c;
    }
    if n == GOAT {
        let (coat, dim) = (hex(WHITE), hex(0xe8b084));
        c.rect(1, 9, 5, 3, coat);
        c.rect(1, 11, 5, 1, dim);
        for x in [[1, 4], [1, 5], [0, 5], [2, 4]][pose] {
            c.rect(x, 12, 1, 3, dim);
        }
        let up = i32::from(pose == 1);
        c.rect(5, 6 - up, 2, 4, coat);
        c.set(5, 5 - up, hex(OCHRE));
        c.set(6, 7 - up, INK);
        c.set(0, 8, coat);
        c.outline(hex(0x141830));
        return c;
    }
    let l = &PEOPLE[n - 1].1;
    let [light, mid, _] = skin(l.skin);
    let coat = hex(l.coat);
    let (a, b) = [(2, 5), (2, 5), (1, 5), (3, 4)][pose];
    for x in [a, b] {
        c.rect(x, 12, 1, 3, hex(BLACK));
    }
    c.rect(2, 7, 4, 5 + i32::from(l.long), coat);
    c.rect(5, 7, 1, 5, shade(l.coat));
    // Arms.
    if pose == 1 {
        c.line(6, 7, 7, 3, coat);
        c.set(7, 3, light);
        c.rect(1, 8, 1, 3, coat);
    } else {
        c.rect(1, 8, 1, 3, coat);
        c.rect(6, 8, 1, 3, shade(l.coat));
    }
    c.rect(2, 3, 4, 4, light);
    c.rect(5, 3, 1, 4, mid);
    c.rect(2, 3, 4, 1, hex(l.hair));
    if l.long {
        c.rect(1, 4, 1, 3, hex(l.hair));
    }
    if l.beard {
        c.rect(2, 6, 4, 1, hex(l.hair));
    }
    if l.hat != Hat::None {
        c.rect(2, 2, 4, 2, hex(l.hat_color));
        if matches!(l.hat, Hat::Brim | Hat::Peak) {
            c.rect(1, 3, 6, 1, shade(l.hat_color));
        }
    }
    c.outline(hex(0x141830));
    c
}

/// Where people stand at each berth, which way a line of them grows, and the
/// door they go home by. Map positions of their feet.
pub const SPOTS: [[i32; 5]; 7] = [
    [43, 98, -8, 31, 89],
    [79, 29, -8, 66, 22],
    [193, 49, 8, 200, 48],
    [138, 117, 7, 150, 113],
    [46, 172, -8, 28, 164],
    [212, 131, 8, 216, 122],
    [158, 199, 8, 137, 200],
];
