//! Original instruments and songs. Every sound is computed here.

use super::paint::speck;
use std::f32::consts::TAU;

/// One timer step of 924 cycles gives exactly 304 samples in a frame.
pub const RATE: f32 = 16_777_216.0 / 924.0;

pub struct Sound {
    pub name: &'static str,
    pub data: Vec<i8>,
    /// Loop start in samples, or none for a single shot.
    pub loops: Option<usize>,
    /// Pitch of the recording in hertz, for tuned instruments.
    pub pitch: f32,
}

fn render(seconds: f32, mut f: impl FnMut(f32) -> f32) -> Vec<f32> {
    (0..(seconds * RATE) as usize)
        .map(|i| f(i as f32 / RATE))
        .collect()
}

/// Scale to a peak, fade the last samples, and round to eight bits.
fn finish(mut v: Vec<f32>, peak: f32, fade: bool) -> Vec<i8> {
    let top = v.iter().fold(0.001f32, |a, b| a.max(b.abs()));
    let n = v.len();
    if fade {
        for i in 0..n.min(400) {
            v[n - 1 - i] *= i as f32 / 400.0;
        }
    }
    v.iter().map(|s| (s / top * peak).round() as i8).collect()
}

fn hiss(i: usize, seed: u32) -> f32 {
    speck(i as i32, 0, seed) * 2.0 - 1.0
}

/// Noise through a one-pole low pass. `wrap` makes it loop cleanly.
fn soft_noise(seconds: f32, k: impl Fn(f32) -> f32, seed: u32) -> Vec<f32> {
    let mut low = 0.0;
    (0..(seconds * RATE) as usize)
        .map(|i| {
            low += (hiss(i, seed) - low) * k(i as f32 / RATE);
            low
        })
        .collect()
}

fn bell(t: f32, f: f32, decay: f32) -> f32 {
    if t < 0.0 {
        return 0.0;
    }
    [
        (1.0, 1.0, 1.0),
        (2.76, 0.5, 1.8),
        (5.4, 0.25, 3.2),
        (0.5, 0.3, 0.7),
    ]
    .iter()
    .map(|(r, a, d)| (TAU * f * r * t).sin() * a * (-t * d * decay).exp())
    .sum()
}

fn hz(note: u8) -> f32 {
    440.0 * 2f32.powf((f32::from(note) - 69.0) / 12.0)
}

/// A looped tone: an attack, then whole periods.
fn sustained(
    period: usize,
    attack: usize,
    cycles: usize,
    wave: impl Fn(f32, f32) -> f32,
) -> (Vec<f32>, usize) {
    let body = period * cycles;
    let mut v = Vec::new();
    for i in 0..attack + body {
        let phase = (i % period) as f32 / period as f32;
        let along = ((i as i64 - attack as i64).rem_euclid(body as i64)) as f32 / body as f32;
        let gain = (i as f32 / attack as f32).min(1.0);
        v.push(wave(phase, along) * gain);
    }
    (v, attack)
}

pub const BASS: u8 = 0;
pub const KEYS: u8 = 1;
pub const PAD: u8 = 2;
pub const REED: u8 = 3;
pub const BELL: u8 = 4;
pub const KICK: u8 = 5;
pub const BRUSH: u8 = 6;
pub const HAT: u8 = 7;

pub fn sounds() -> Vec<Sound> {
    let mut out = Vec::new();
    let mut shot = |name, v: Vec<f32>, peak: f32, pitch: f32| {
        out.push(Sound {
            name,
            data: finish(v, peak, true),
            loops: None,
            pitch,
        });
    };
    let f = hz(48);
    shot(
        "bass",
        render(1.1, |t| {
            // Doubled an octave up, because a small speaker cannot play the root.
            let e = (-t * 2.8).exp() * (t * 300.0).min(1.0);
            let s = 0.8 * (TAU * f * t).sin()
                + 0.75 * (TAU * f * 2.0 * t).sin() * (-t * 1.2).exp()
                + 0.34 * (TAU * f * 4.0 * t).sin() * (-t * 3.0).exp()
                + 0.16 * (TAU * f * 3.0 * t).sin() * (-t * 9.0).exp();
            s * e
        }),
        110.0,
        f,
    );
    let f = hz(60);
    shot(
        "keys",
        render(1.5, |t| {
            let trem = 1.0 + 0.1 * (TAU * 5.0 * t).sin();
            let m = (TAU * f * 14.0 * t).sin() * 0.25 * (-t * 22.0).exp()
                + (TAU * f * t).sin() * 1.1 * (-t * 3.0).exp();
            (TAU * f * t + m).sin() * (-t * 2.6).exp() * (t * 400.0).min(1.0) * trem
        }),
        104.0,
        f,
    );
    let (v, at) = sustained(70, 2800, 60, |p, a| {
        let mut s = 0.0;
        for h in 1..7 {
            let h = h as f32;
            let drift = (TAU * (a * (1.0 + h % 3.0) + h * 0.37)).sin();
            s += (TAU * p * h).sin() / h.powf(1.5) * (1.0 + 0.5 * drift);
        }
        s * (1.0 + 0.12 * (TAU * a * 2.0).sin())
    });
    out.push(Sound {
        name: "pad",
        data: finish(v, 84.0, false),
        loops: Some(at),
        pitch: RATE / 70.0,
    });
    let (v, at) = sustained(35, 700, 96, |p, a| {
        let mut s = 0.0;
        for h in 1..9 {
            let w = [1.0, 0.75, 0.5, 0.42, 0.2, 0.24, 0.1, 0.1][h - 1];
            s += (TAU * p * h as f32 + (TAU * a * 1.0).sin() * 0.3).sin() * w;
        }
        s * (1.0 + 0.16 * (TAU * a * 1.0).sin())
    });
    out.push(Sound {
        name: "reed",
        data: finish(v, 84.0, false),
        loops: Some(at),
        pitch: RATE / 35.0,
    });
    let mut shot = |name, v: Vec<f32>, peak: f32, pitch: f32| {
        out.push(Sound {
            name,
            data: finish(v, peak, true),
            loops: None,
            pitch,
        });
    };
    let f = hz(72);
    shot("bell", render(1.3, |t| bell(t, f, 3.2)), 90.0, f);
    shot(
        "kick",
        render(0.24, |t| {
            (TAU * (48.0 * t + 9.0 * (1.0 - (-t * 30.0).exp()))).sin() * (-t * 15.0).exp()
        }),
        118.0,
        0.0,
    );
    shot(
        "brush",
        soft_noise(0.3, |_| 0.55, 11)
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let t = i as f32 / RATE;
                s * ((-t * 22.0).exp() + 0.35 * (-(t - 0.07).abs() * 40.0).exp())
            })
            .collect(),
        74.0,
        0.0,
    );
    let mut last = 0.0;
    shot(
        "hat",
        (0..1100)
            .map(|i| {
                let n = hiss(i, 12);
                let high = n - last;
                last = n;
                high * (-(i as f32) / RATE * 62.0).exp()
            })
            .collect(),
        44.0,
        0.0,
    );
    // Cues. These play at their own pitch.
    let strikes = |notes: &'static [(f32, u8)], len: f32, decay: f32| {
        render(len, move |t| {
            notes
                .iter()
                .map(|(at, n)| bell(t - at, hz(*n), decay))
                .sum()
        })
    };
    shot(
        "calls",
        strikes(&[(0.0, 81), (0.16, 81)], 0.9, 4.0),
        84.0,
        0.0,
    );
    shot(
        "lands",
        strikes(&[(0.0, 74), (0.09, 78), (0.18, 81), (0.3, 86)], 1.4, 2.8),
        92.0,
        0.0,
    );
    shot(
        "diverts",
        strikes(&[(0.0, 76), (0.12, 73), (0.24, 78)], 0.9, 4.0),
        84.0,
        0.0,
    );
    shot(
        "starlit",
        strikes(&[(0.0, 86), (0.06, 90)], 0.8, 4.0),
        84.0,
        0.0,
    );
    shot(
        "refuses",
        render(0.42, |t| {
            let u = if t > 0.17 { t - 0.17 } else { t };
            let f = if t > 0.17 { 98.0 } else { 116.5 };
            let s: f32 = (1..6)
                .map(|h| (TAU * f * h as f32 * t).sin() / h as f32)
                .sum();
            s * (-u * 12.0).exp() * (u * 200.0).min(1.0)
        }),
        100.0,
        0.0,
    );
    shot(
        "tick",
        render(0.05, |t| (TAU * 1250.0 * t).sin() * (-t * 90.0).exp()),
        52.0,
        0.0,
    );
    shot(
        "yes",
        render(0.16, |t| {
            let f = if t > 0.06 { 1174.7 } else { 880.0 };
            (TAU * f * t).sin() * (-(t % 0.06) * 14.0).exp()
        }),
        60.0,
        0.0,
    );
    shot(
        "no",
        render(0.14, |t| {
            (TAU * (520.0 - 900.0 * t) * t).sin() * (-t * 18.0).exp()
        }),
        66.0,
        0.0,
    );
    shot(
        "horn",
        render(2.1, |t| {
            let e = (t * 6.0).min(1.0) * ((2.1 - t) * 2.5).min(1.0);
            let s: f32 = (1..8)
                .map(|h| {
                    (TAU * 87.3 * h as f32 * t).sin() / (h as f32).powf(0.9)
                        + 0.6 * (TAU * 110.2 * h as f32 * t).sin() / (h as f32).powf(1.2)
                })
                .sum();
            s * e
        }),
        100.0,
        0.0,
    );
    // The ferry's own whistle: two pipes, one short answer.
    shot(
        "toot",
        render(0.85, |t| {
            let e = (t * 24.0).min(1.0) * ((0.85 - t) * 5.0).min(1.0);
            let chuff = 1.0 - 0.35 * (-t * 30.0).exp();
            let s: f32 = (1..7)
                .map(|h| {
                    (TAU * 233.1 * h as f32 * t).sin() / h as f32
                        + 0.8 * (TAU * 293.7 * h as f32 * t).sin() / (h as f32).powf(1.2)
                })
                .sum();
            s * e * chuff
        }),
        74.0,
        0.0,
    );
    let thunder = soft_noise(2.6, |t| 0.3 * (-t * 3.0).exp() + 0.02, 15);
    shot(
        "thunder",
        thunder
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let t = i as f32 / RATE;
                // A crack, then a roll that comes back twice.
                let roll = 1.0 + 0.5 * (TAU * 2.3 * t).sin() + 0.3 * (TAU * 5.1 * t).sin();
                s * (t * 60.0).min(1.0) * (-t * 1.15).exp() * roll
            })
            .collect(),
        110.0,
        0.0,
    );
    // Water against stone, and the same with rain. Both loop.
    for (name, seed, bright, peak) in [("lapping", 13, 0.05, 44.0), ("raining", 14, 0.5, 40.0)] {
        let n = 7 * RATE as usize;
        let raw = soft_noise(7.5, |_| bright, seed);
        let v = (0..n)
            .map(|i| {
                let fade = (i as f32 / 4000.0).min(1.0);
                // Three waves of unequal size in each round, so it does not tick.
                let turn = TAU * i as f32 / n as f32;
                let wave = 0.52 + 0.3 * (turn * 3.0 - 1.0).sin() + 0.16 * (turn * 2.0).sin();
                let s = raw[i] * fade + raw[(i + n).min(raw.len() - 1)] * (1.0 - fade);
                s * if seed == 13 { wave } else { 0.9 + 0.1 * wave }
            })
            .collect();
        out.push(Sound {
            name,
            data: finish(v, peak, false),
            loops: Some(0),
            pitch: 0.0,
        });
    }
    out
}

pub const CHANNELS: usize = 6;
pub const ROWS: usize = 48;

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Step {
    /// 0 keeps the last note, 1 lets it go, otherwise a note number.
    pub note: u8,
    pub instrument: u8,
    /// 1 to 15.
    pub volume: u8,
}

pub struct Song {
    pub name: &'static str,
    /// Frames for even and odd rows. Unequal values swing.
    pub frames: [u8; 2],
    pub loops: bool,
    pub rows: Vec<[Step; CHANNELS]>,
}

fn note(s: &str) -> u8 {
    let b = s.as_bytes();
    let base = match b[0] {
        b'C' => 0,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => panic!("bad note {s}"),
    };
    let (sharp, rest) = match b[1] {
        b'#' => (1, &s[2..]),
        b'b' => (-1, &s[2..]),
        _ => (0, &s[1..]),
    };
    let octave: i32 = rest.parse().expect("octave");
    (base + sharp + 12 * (octave + 1)) as u8
}

struct Part<'a> {
    /// A bass note and three upper notes for each bar.
    chords: &'a [[&'a str; 4]],
    /// Lead line, one token a row: a note, `-` to hold, `x` to let go.
    lead: &'a str,
    /// Rows where each part strikes, as text with one letter a row.
    bass: &'a str,
    comp: &'a str,
    drums: &'a str,
    upper: u8,
    voice: u8,
    lead_volume: u8,
}

/// Write one part out as rows.
fn play(part: &Part, bar: usize, out: &mut Vec<[Step; CHANNELS]>) {
    let lead: Vec<&str> = part.lead.split_whitespace().filter(|t| *t != "|").collect();
    let at = |s: &str, r: usize| -> u8 {
        let s = s.as_bytes();
        if s.is_empty() { b'.' } else { s[r % s.len()] }
    };
    for (b, chord) in part.chords.iter().enumerate() {
        for r in 0..bar {
            let mut row = [Step::default(); CHANNELS];
            let go = |n: u8, instrument: u8, volume: u8| Step {
                note: n,
                instrument,
                volume,
            };
            let root = note(chord[0]);
            row[0] = match at(part.bass, r) {
                b'1' => go(root, BASS, 13),
                b'5' => go(root + 7, BASS, 10),
                b'8' => go(root + 12, BASS, 10),
                _ => Step::default(),
            };
            let c = at(part.comp, r);
            for i in 0..3 {
                let n = note(chord[i + 1]);
                row[1 + i] = match c {
                    b'X' => go(n, part.upper, 8),
                    b'x' => go(n, part.upper, 5),
                    b'0'..=b'2' if usize::from(c - b'0') == i => go(n, part.upper, 8),
                    b'-' => go(1, 0, 0),
                    _ => Step::default(),
                };
            }
            row[4] = match lead.get((b * bar + r) % lead.len().max(1)) {
                None | Some(&"-") => Step::default(),
                Some(&"x") => go(1, 0, 0),
                Some(n) => go(note(n), part.voice, part.lead_volume),
            };
            row[5] = match at(part.drums, r) {
                b'K' => go(60, KICK, 12),
                b'S' => go(60, BRUSH, 10),
                b's' => go(60, BRUSH, 5),
                b'h' => go(60, HAT, 7),
                b'H' => go(60, HAT, 11),
                _ => Step::default(),
            };
            out.push(row);
        }
    }
}

pub fn songs() -> Vec<Song> {
    let mut out = Vec::new();
    // Title: a slow harbor waltz in D minor, twelve rows to the bar.
    let dark = [
        ["D2", "F3", "A3", "E4"],
        ["Bb1", "D3", "F3", "A3"],
        ["G2", "Bb3", "D4", "F4"],
        ["A1", "C#4", "E4", "G4"],
        ["D2", "F3", "A3", "D4"],
        ["F2", "A3", "C4", "E4"],
        ["G2", "Bb3", "D4", "E4"],
        ["A1", "C#4", "E4", "G4"],
    ];
    let tune = "A4 - - - - - D5 - - E5 - - | F5 - - - - - E5 - - D5 - - \
         | Bb4 - - - - - D5 - - C5 - - | A4 - - - - - - - - x - - \
         | A4 - - - - - D5 - - E5 - - | F5 - - - - - G5 - - A5 - - \
         | G5 - - F5 - - E5 - - D5 - - | C#5 - - E5 - - A4 - - x - -";
    let mut rows = Vec::new();
    play(
        &Part {
            chords: &dark[..4],
            lead: "x",
            bass: "1...........",
            comp: "x...........",
            drums: "",
            upper: PAD,
            voice: BELL,
            lead_volume: 0,
        },
        12,
        &mut rows,
    );
    // Out past the breakwater: the relative major, and a tune that opens up.
    let wide = [
        ["F2", "A3", "C4", "E4"],
        ["E2", "G3", "C4", "E4"],
        ["D2", "F3", "A3", "D4"],
        ["Bb1", "F3", "Bb3", "D4"],
        ["A1", "F3", "A3", "C4"],
        ["G2", "Bb3", "D4", "F4"],
        ["Bb1", "G3", "Bb3", "E4"],
        ["A1", "G3", "C#4", "E4"],
    ];
    let roads = "C5 - - - - - F5 - - E5 - - | G5 - - - - - E5 - - C5 - - \
         | D5 - - - - - F5 - - A5 - - | Bb5 - - A5 - - F5 - - D5 - - \
         | C5 - - - - - A4 - - C5 - - | D5 - - - - - G5 - - F5 - - \
         | E5 - - D5 - - C5 - - Bb4 - - | A4 - - - - - C#5 - - x - -";
    // The way back in: long notes over a low bell.
    let home = "D5 - - - - - - - - A4 - - | F5 - - - - - - - - x - - \
         | G5 - - - - - - - - D5 - - | E5 - - - - - C#5 - - x - -";
    let soft = "K.....s..s..";
    for (chords, tune, voice, comp, drums) in [
        (&dark[..], tune, REED, "0.1.2.1.2.1.", ""),
        (&dark[..], tune, BELL, "0.1.2.1.2.1.", soft),
        (&wide[..], roads, REED, "x.....x.....", soft),
        (&dark[..4], home, BELL, "0...1...2...", ""),
        (&wide[..], roads, BELL, "0.1.2.1.2.1.", soft),
        (&dark[..], tune, REED, "X.....x..x..", "K..h..s..h.."),
    ] {
        play(
            &Part {
                chords,
                lead: tune,
                bass: "1.....5.....",
                comp,
                drums,
                upper: KEYS,
                voice,
                lead_volume: 9,
            },
            12,
            &mut rows,
        );
    }
    out.push(Song {
        name: "Harbor Lights",
        frames: [7, 7],
        loops: true,
        rows,
    });

    // First Watch: an easy swung walk in F.
    let walk = [
        ["F2", "A3", "C4", "E4"],
        ["A1", "G3", "C4", "E4"],
        ["Bb1", "A3", "D4", "F4"],
        ["C2", "Bb3", "D4", "F4"],
        ["D2", "F3", "A3", "C4"],
        ["Bb1", "F3", "A3", "D4"],
        ["G2", "F3", "Bb3", "D4"],
        ["C2", "E3", "Bb3", "D4"],
    ];
    let whistle = "C5 - - A4 - - C5 - E5 - - - D5 - C5 - | E5 - - - - - x - - - - - G4 - A4 - \
         | D5 - - Bb4 - - D5 - F5 - - - E5 - D5 - | C5 - - - - - x - - - - - - - - - \
         | A4 - - F4 - - A4 - C5 - - - D5 - C5 - | F5 - - - E5 - D5 - Bb4 - - - x - - - \
         | Bb4 - - D5 - - F5 - G5 - - F5 - - D5 - | E5 - - - D5 - Bb4 - G4 - - - x - - -";
    let mut rows = Vec::new();
    let beat = "K..hS..hK.KhS.sh";
    play(
        &Part {
            chords: &walk,
            lead: "x",
            bass: "1.....8.5...1...",
            comp: "..X...x...X.....",
            drums: beat,
            upper: KEYS,
            voice: BELL,
            lead_volume: 0,
        },
        16,
        &mut rows,
    );
    play(
        &Part {
            chords: &walk,
            lead: whistle,
            bass: "1.....8.5...1...",
            comp: "..X...x...X.....",
            drums: beat,
            upper: KEYS,
            voice: REED,
            lead_volume: 8,
        },
        16,
        &mut rows,
    );
    play(
        &Part {
            chords: &walk[4..],
            lead: "x",
            bass: "1.......5.......",
            comp: "0.1.2...2.1.0...",
            drums: "K...s...K...s..h",
            upper: KEYS,
            voice: BELL,
            lead_volume: 0,
        },
        16,
        &mut rows,
    );
    play(
        &Part {
            chords: &walk,
            lead: whistle,
            bass: "1..1..8.5...1.8.",
            comp: "..X...x...X...x.",
            drums: beat,
            upper: KEYS,
            voice: BELL,
            lead_volume: 9,
        },
        16,
        &mut rows,
    );
    out.push(Song {
        name: "First Watch",
        frames: [8, 6],
        loops: true,
        rows,
    });

    // Fog: long pads, a far bell, nothing in a hurry.
    let fog = [
        ["C2", "Eb3", "Bb3", "D4"],
        ["Ab1", "C4", "Eb4", "G4"],
        ["F2", "Ab3", "C4", "G4"],
        ["G1", "C4", "D4", "F4"],
    ];
    let far = "G5 - - - - - - - - - - - D5 - - - | - - - - - - - - Eb5 - - - - - - - \
         | C5 - - - - - - - - - - - G5 - - - | F5 - - - D5 - - - - - - - - - - -";
    let near = "x - - - G4 - - - Bb4 - - - C5 - - - | Eb5 - - - - - D5 - C5 - - - - - - - \
         | x - - - Ab4 - - - C5 - - - Eb5 - - - | D5 - - - - - C5 - B4 - - - - - x -";
    let mut rows = Vec::new();
    play(
        &Part {
            chords: &fog,
            lead: far,
            bass: "1...............",
            comp: "x...............",
            drums: "",
            upper: PAD,
            voice: BELL,
            lead_volume: 7,
        },
        16,
        &mut rows,
    );
    play(
        &Part {
            chords: &fog,
            lead: near,
            bass: "1.........5.....",
            comp: "x...............",
            drums: "K.......s.....h.",
            upper: PAD,
            voice: REED,
            lead_volume: 6,
        },
        16,
        &mut rows,
    );
    play(
        &Part {
            chords: &fog,
            lead: far,
            bass: "1.........5.....",
            comp: "0...1...2...1...",
            drums: "K.......s.....h.",
            upper: KEYS,
            voice: BELL,
            lead_volume: 7,
        },
        16,
        &mut rows,
    );
    // The bank lifts for eight bars: warmer chords, and a tune that climbs.
    let lift = [
        ["Ab1", "C4", "Eb4", "G4"],
        ["Bb1", "D4", "F4", "A4"],
        ["Eb2", "Bb3", "D4", "G4"],
        ["C2", "Bb3", "Eb4", "G4"],
        ["Ab1", "C4", "Eb4", "G4"],
        ["Bb1", "C4", "D4", "F4"],
        ["G1", "B3", "D4", "F4"],
        ["G1", "B3", "D4", "F4"],
    ];
    let climb = "Eb4 - - - G4 - - - C5 - - - Bb4 - - - | D5 - - - - - C5 - Bb4 - - - F4 - - - \
         | G4 - - - Bb4 - - - Eb5 - - - D5 - - - | C5 - - - - - - - - - x - G4 - Bb4 - \
         | C5 - - - Eb5 - - - G5 - - - F5 - Eb5 - | D5 - - - - - F5 - - - - - C5 - - - \
         | D5 - - - - - B4 - - - G4 - - - F4 - | G4 - - - - - - - - - - - x - - -";
    play(
        &Part {
            chords: &lift,
            lead: climb,
            bass: "1.......5...8...",
            comp: "0.1.2.1.0.1.2.1.",
            drums: "K.....s...K.s.h.",
            upper: KEYS,
            voice: REED,
            lead_volume: 7,
        },
        16,
        &mut rows,
    );
    out.push(Song {
        name: "Off the Sea",
        frames: [9, 9],
        loops: true,
        rows,
    });

    // Storm: a driving line in E minor.
    let storm = [
        ["E2", "G3", "B3", "E4"],
        ["E2", "G3", "B3", "D4"],
        ["C2", "G3", "C4", "E4"],
        ["D2", "F#3", "A3", "D4"],
        ["E2", "G3", "B3", "E4"],
        ["G2", "G3", "B3", "D4"],
        ["A1", "A3", "C4", "E4"],
        ["B1", "A3", "B3", "D#4"],
    ];
    let cry = "E5 - - - - - B4 - - - D5 - - - B4 - | G4 - - - A4 - - - B4 - - - - - x - \
         | E5 - - - - - G5 - - - F#5 - - - E5 - | D5 - - - - - E5 - F#5 - - - D5 - - - \
         | E5 - - - - - B4 - - - D5 - - - E5 - | G5 - - - - - F#5 - - - D5 - - - B4 - \
         | C5 - - - B4 - A4 - - - C5 - E5 - - - | D#5 - - - - - F#5 - B5 - - - - - x -";
    let drive = "K.hhS.hKK.hhS.hh";
    let mut rows = Vec::new();
    // The answer: higher, over chords that open out, and then fall back.
    let open = [
        ["C2", "G3", "C4", "E4"],
        ["D2", "F#3", "A3", "D4"],
        ["G2", "G3", "B3", "D4"],
        ["E2", "G3", "B3", "E4"],
        ["A1", "A3", "C4", "E4"],
        ["C2", "G3", "C4", "E4"],
        ["B1", "F#3", "B3", "E4"],
        ["B1", "F#3", "A3", "D#4"],
    ];
    let answer = "G5 - - - E5 - G5 - - - A5 - G5 - E5 - | F#5 - - - D5 - A4 - - - D5 - F#5 - - - \
         | G5 - - - - - B5 - - - A5 - G5 - D5 - | E5 - - - - - - - B4 - D5 - E5 - G5 - \
         | A5 - - - - - G5 - E5 - - - C5 - - - | G5 - - - - - E5 - C5 - - - E5 - G5 - \
         | F#5 - - - E5 - - - B4 - - - E5 - - - | D#5 - - - F#5 - - - A5 - - - B5 - x -";
    let lull = [storm[0], storm[2], storm[6], storm[7]];
    for (chords, tune, voice, volume, comp, drums) in [
        (&storm[..4], "x", REED, 0, "0.1.2.1.0.1.2.1.", drive),
        (&storm[..], cry, REED, 9, "X.....X.....x...", drive),
        (&open[..], answer, REED, 9, "0.1.2.1.X...x...", drive),
        (
            &lull[..],
            "x",
            BELL,
            0,
            "x...............",
            "K.......K...K.s.",
        ),
        (&storm[..], cry, BELL, 9, "0.1.2.1.0.1.2.1.", drive),
        (
            &open[..],
            answer,
            REED,
            9,
            "X.....X.....x...",
            "K.hHS.hKK.hHS.SH",
        ),
    ] {
        play(
            &Part {
                chords,
                lead: tune,
                bass: if volume == 0 {
                    "1.......1...1..."
                } else {
                    "1.1.8.1.1.1.8.5."
                },
                comp,
                drums,
                upper: KEYS,
                voice,
                lead_volume: volume,
            },
            16,
            &mut rows,
        );
    }
    out.push(Song {
        name: "The Long Night",
        frames: [6, 6],
        loops: true,
        rows,
    });

    // Ending: the title waltz comes home to D major.
    let light = [
        ["D2", "F#3", "A3", "E4"],
        ["B1", "D3", "F#3", "A3"],
        ["G2", "B3", "D4", "F#4"],
        ["A1", "D4", "E4", "G4"],
        ["D2", "F#3", "A3", "D4"],
        ["F#2", "A3", "C#4", "E4"],
        ["G2", "B3", "D4", "E4"],
        ["A1", "C#4", "E4", "G4"],
    ];
    let home = "A4 - - - - - D5 - - E5 - - | F#5 - - - - - E5 - - D5 - - \
         | B4 - - - - - D5 - - C#5 - - | A4 - - - - - - - - x - - \
         | A4 - - - - - D5 - - E5 - - | F#5 - - - - - G5 - - A5 - - \
         | G5 - - F#5 - - E5 - - D5 - - | E5 - - - - - D5 - - x - -";
    let mut rows = Vec::new();
    for (voice, upper, drums) in [
        (BELL, PAD, ""),
        (REED, KEYS, "K.....s..s.."),
        (BELL, KEYS, "K..h..S..h.h"),
    ] {
        let comp = if upper == PAD {
            "x..........."
        } else {
            "0.1.2.1.2.1."
        };
        play(
            &Part {
                chords: &light,
                lead: home,
                bass: "1.....5.....",
                comp,
                drums,
                upper,
                voice,
                lead_volume: 9,
            },
            12,
            &mut rows,
        );
    }
    out.push(Song {
        name: "Morning Boat",
        frames: [7, 7],
        loops: true,
        rows,
    });
    out
}
