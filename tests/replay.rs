use armv4t_emu::{Cpu, ExampleMem, Memory, Mode::User, reg};
use ferry::{Harbor, Signal};

fn machine(entry: u32) -> (Cpu, ExampleMem) {
    let rom = std::fs::read("target/ferry.gba").expect("run sh build.sh first");
    let layout = ferry::rom::inspect_rom(&rom).expect("built ferry.gba must pass ROM inspection");
    assert_eq!(layout.logo, ferry::rom::LogoState::Blank);
    assert_eq!(layout.header, ferry::rom::HeaderState::BlankDevHeader);
    let mut mem = ExampleMem::new();
    for (i, b) in rom.into_iter().enumerate() {
        mem.w8(0x08000000 + i as u32, b);
    }
    let mut cpu = Cpu::new();
    cpu.reg_set(User, reg::CPSR, 0x10);
    cpu.reg_set(User, reg::PC, 0x08000000 + entry);
    (cpu, mem)
}

fn regs(h: Harbor) -> [u32; 4] {
    [
        h.east as u32,
        h.flood as u32,
        h.signal as u32,
        h.boat_east as u32,
    ]
}

#[test]
fn every_state_and_press_combination_matches_reference() {
    let (mut cpu, mut mem) = machine(0xc0);
    for flags in 0..8 {
        for signal in [Signal::Idle, Signal::Preview, Signal::Refused] {
            for edges in 0..64 {
                let mut h = Harbor {
                    east: flags & 1 != 0,
                    flood: flags & 2 != 0,
                    boat_east: flags & 4 != 0,
                    signal,
                };
                cpu.reg_set(User, reg::PC, 0x080000c0);
                cpu.reg_set(User, reg::LR, 0x100);
                cpu.reg_set(User, 0, edges);
                for (i, r) in regs(h).into_iter().enumerate() {
                    cpu.reg_set(User, i as u8 + 1, r);
                }
                h.press(edges as u8);
                for _ in 0..32 {
                    assert!(cpu.step(&mut mem));
                    if cpu.reg_get(User, reg::PC) == 0x100 {
                        break;
                    }
                }
                assert_eq!(cpu.reg_get(User, reg::PC), 0x100);
                assert_eq!([1, 2, 3, 4].map(|i| cpu.reg_get(User, i)), regs(h));
            }
        }
    }
}

#[test]
fn boot_and_play_with_synthetic_scanlines() {
    let (mut cpu, mut mem) = machine(0);
    let mut frame = |buttons: u16, x: u32, y: u32, color: u16| {
        // Wait until the game reads VCOUNT in its VBlank wait loop.
        mem.w16(0x04000006, 0);

        for _ in 0..700_000 {
            assert!(cpu.step(&mut mem));
            let pc = cpu.reg_get(User, reg::PC);
            // Repeated three-instruction poll with VCOUNT=0 is the blank wait.
            if mem.r32(pc) == 0xe1d500b6 && mem.r32(pc + 8) >> 24 == 0x3a {
                assert_eq!(mem.r16(0x04000000), 0x403);
                assert_eq!(mem.r16(0x06000000 + 2 * (y * 240 + x)), color);
                mem.w16(0x04000130, !buttons);
                mem.w16(0x04000006, 160);
                for _ in 0..3 {
                    assert!(cpu.step(&mut mem));
                }
                return;
            }
        }
        panic!("frame timeout")
    };
    frame(16, 30, 114, 0x7fff);
    frame(1, 182, 89, 0x7fff);
    frame(4, 100, 136, 31);
    frame(1, 186, 78, 0x03e0);
    frame(1, 100, 136, 0x03ff);
    frame(2, 100, 136, 0x03ff);
    frame(1, 100, 136, 0x2082);
    frame(4, 100, 136, 0x03ff);
    frame(1, 100, 136, 0x2082);
    frame(4, 30, 114, 0x7fff);
    frame(1, 186, 78, 0x03e0);
    frame(0, 100, 136, 0x03ff);
    frame(1, 30, 114, 0x7fff);
    frame(0, 186, 114, 0x7fff);
}
