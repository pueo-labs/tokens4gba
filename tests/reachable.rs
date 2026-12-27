//! Exhaust the reachable controller graph at the ARM VBlank poll.
use armv4t_emu::{Cpu, Memory, Mode::User, reg};
use ferry::{Harbor, Signal};
use std::collections::{HashSet, VecDeque};

const ROM: u32 = 0x08000000;
const SCRIPT: [u8; 14] = [16, 1, 4, 1, 1, 2, 1, 4, 1, 4, 1, 0, 1, 0];

fn image() -> Vec<u32> {
    let bytes = std::fs::read("target/ferry.gba").expect("run sh build.sh");
    assert!(bytes.len().is_multiple_of(4));
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&b| u32::from_le_bytes(b))
        .collect()
}

// Flat framebuffer avoids doing a tree lookup for every halfword. Reject any
// access outside the memory and port widths used by this exact cartridge.
#[derive(Clone, PartialEq, Eq)]
struct Bus<'a> {
    rom: &'a [u32],
    pixels: Vec<u16>,
    vcount: u16,
    keys: u16,
    display: u16,
}
impl Memory for Bus<'_> {
    fn r8(&mut self, a: u32) -> u8 {
        panic!("byte read at {a:x}")
    }
    fn w8(&mut self, a: u32, _: u8) {
        panic!("byte write at {a:x}")
    }
    fn r32(&mut self, a: u32) -> u32 {
        self.rom[((a - ROM) / 4) as usize]
    }
    fn w32(&mut self, a: u32, _: u32) {
        panic!("word write at {a:x}")
    }
    fn r16(&mut self, a: u32) -> u16 {
        match a {
            0x04000006 => self.vcount,
            0x04000130 => self.keys,
            _ => panic!("halfword read at {a:x}"),
        }
    }
    fn w16(&mut self, a: u32, v: u16) {
        match a {
            0x04000000 => self.display = v,
            0x06000000..=0x06012bff => self.pixels[((a - 0x06000000) / 2) as usize] = v,
            _ => panic!("halfword write at {a:x}"),
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Machine<'a> {
    cpu: Cpu,
    bus: Bus<'a>,
    poll: u32,
}
impl<'a> Machine<'a> {
    fn boot(rom: &'a [u32]) -> Self {
        let mut cpu = Cpu::new();
        cpu.reg_set(User, reg::CPSR, 0x10);
        cpu.reg_set(User, reg::PC, ROM);
        let offset = rom
            .windows(3)
            .position(|w| w[0] == 0xe1d500b6 && w[2] >> 24 == 0x3a)
            .unwrap();
        let mut game = Self {
            cpu,
            bus: Bus {
                rom,
                pixels: vec![0; 240 * 160],
                display: 0,
                vcount: 0,
                keys: 0xffff,
            },
            poll: ROM + 4 * offset as u32,
        };
        game.wait();
        game
    }
    fn wait(&mut self) {
        self.bus.vcount = 0;
        for _ in 0..700_000 {
            assert!(self.cpu.step(&mut self.bus));
            if self.cpu.reg_get(User, reg::PC) == self.poll {
                return;
            }
        }
        panic!("ARM frame timed out")
    }
    fn frame(&mut self, pad: u8) {
        self.bus.keys = !u16::from(pad);
        self.bus.vcount = 160;
        for _ in 0..3 {
            assert!(self.cpu.step(&mut self.bus));
        }
        self.wait();
    }
    fn play(rom: &'a [u32], route: &[u8]) -> Self {
        let mut game = Self::boot(rom);
        for &pad in route {
            game.frame(pad)
        }
        game
    }
    fn view(&self) -> [u16; 8] {
        let p = |x: usize, y: usize| self.bus.pixels[y * 240 + x];
        [
            self.bus.display,
            p(30, 89),
            p(186, 89),
            p(30, 78),
            p(186, 78),
            p(30, 114),
            p(186, 114),
            p(100, 136),
        ]
    }
}

fn expected(h: Harbor) -> [u16; 8] {
    let pair = |east: bool, bright, dim| if east { [dim, bright] } else { [bright, dim] };
    let [fw, fe] = pair(h.east, 0x7fff, 0x3903);
    let [ow, oe] = pair(h.flood, 0x03e0, 31);
    let [bw, be] = pair(h.boat_east, 0x7fff, 0x3903);
    let radio = match h.signal {
        Signal::Idle => 0x2082,
        Signal::Preview => 0x03ff,
        Signal::Refused => 31,
    };
    [0x403, fw, fe, ow, oe, bw, be, radio]
}

type Node = (Harbor, u8);
fn step((mut h, old): Node, pad: u8) -> Node {
    h.press(pad & !old);
    (h, pad)
}

#[derive(Debug)]
struct Failure {
    route: Vec<u8>,
    expected: [u16; 8],
    observed: [u16; 8],
}

fn sweep(rom: &[u32]) -> Result<(usize, usize, usize), Failure> {
    let start = Node::default();
    let game = Machine::boot(rom);
    assert_eq!(game.view(), expected(start.0));
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, game, Vec::new())]);
    let mut transitions = 0;
    let mut longest = 0;
    while let Some((node, game, path)) = queue.pop_front() {
        // Independently reconstruct the first snapshot at every new depth.
        if path.len() > longest {
            assert!(
                game == Machine::play(rom, &path),
                "snapshot differs after {path:?}"
            );
            longest = path.len();
        }
        for direction in [0, 16, 32] {
            for buttons in 0..8 {
                let pad = direction | buttons;
                let next = step(node, pad);
                let mut after = game.clone();
                after.frame(pad);
                transitions += 1;
                let want = expected(next.0);
                let got = after.view();
                if got != want {
                    let mut route = path;
                    route.push(pad);
                    return Err(Failure {
                        route,
                        expected: want,
                        observed: got,
                    });
                }
                if seen.insert(next) {
                    let mut route = path.clone();
                    route.push(pad);
                    queue.push_back((next, after, route));
                }
            }
        }
    }
    Ok((seen.len(), transitions, longest))
}

fn count_route(rom: &[u32], pads: impl IntoIterator<Item = u8>) -> usize {
    let mut seen = HashSet::new();
    let mut node = Node::default();
    let mut machine = Machine::boot(rom);
    for pad in pads {
        seen.insert((node, pad));
        node = step(node, pad);
        machine.frame(pad);
        assert_eq!(machine.view(), expected(node.0));
    }
    seen.len()
}

#[test]
fn shortest_paths_cover_every_reachable_input() {
    let rom = image();
    let time = std::time::Instant::now();
    let (states, transitions, depth) = sweep(&rom).unwrap();
    let elapsed = time.elapsed();
    let script = count_route(&rom, SCRIPT);
    let mut seed = 0x89ab_cdefu32;
    let random = count_route(
        &rom,
        (0..transitions).map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let n = (seed % 24) as u8;
            (n / 8) * 16 + (n % 8)
        }),
    );
    println!(
        "{states} states, {transitions} transitions, max prefix {depth}, sweep {elapsed:?}, script {script}, random {random}"
    );
    assert_eq!((states, transitions, depth), (384, 9216, 9));
    assert_eq!((script, random), (12, 3657));
    assert!(transitions >= 100 * script);
}

#[test]
fn cancel_hold_tide_and_refocus() {
    for pads in [
        &[1, 1][..],
        &[1, 0, 3],
        &[1, 4, 1],
        &[1, 16, 1, 32, 1, 0, 1],
        &[20, 0, 16, 1, 0, 1],
    ] {
        count_route(&image(), pads.iter().copied());
    }
}

#[test]
fn shortest_counterexamples_replay_from_boot() {
    // Patch an in-memory copy only. Require a unique matching instruction.
    for (word, replacement, witness) in [
        (0xe1c0c006, 0xe1a0c000, &[1, 1][..]), // BIC -> MOV, A repeats
        (0xe3100002, 0xe3100000, &[3]),        // ignore cancel
        (0x1a000010, 0x112fff1e, &[1, 4]),     // return before clearing the preview
    ] {
        let mut rom = image();
        let mut matches = rom.iter_mut().filter(|v| **v == word);
        *matches.next().unwrap() = replacement;
        assert!(matches.next().is_none());
        let failure = sweep(&rom).unwrap_err();
        assert_eq!(failure.route, witness);
        assert_eq!(Machine::play(&rom, witness).view(), failure.observed);
        assert_eq!(Machine::play(&image(), witness).view(), failure.expected);
    }
}

#[path = "support/showcase.rs"]
mod showcase;
