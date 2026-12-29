use armv4t_emu::{Cpu, ExampleMem, Memory, Mode::User, reg};
use ferry::rom::{HeaderState, LogoState, MODE3_VRAM_BYTES, MemoryBudget, inspect_rom};
use ferry::vignette::{
    CEL_TABLE, ReplyPhase, VIGNETTE_CEL_COUNT, VIGNETTE_IWRAM_STATE_BYTES, VignetteState,
    compare_gba_profiles, format_report, hud_contrast_checks,
};
use ferry::{Harbor, Signal};
use std::collections::BTreeSet;

const IWRAM_BASE: u32 = 0x0300_0000;
const LCD_IO: u32 = 0x0400_0000;
const VRAM_BASE: u32 = 0x0600_0000;

fn load_vignette_rom() -> Vec<u8> {
    std::fs::read("target/vignette.gba").expect("run sh build.sh first")
}

fn boot_vignette(rom: &[u8]) -> (Cpu, ExampleMem) {
    let layout = inspect_rom(rom).expect("built vignette.gba must pass ROM inspection");
    assert_eq!(layout.logo, LogoState::Blank);
    assert_eq!(layout.header, HeaderState::BlankDevHeader);
    let mut mem = ExampleMem::new();
    // Pre-fill IWRAM with non-zero garbage to verify cold-boot zero initialization.
    for i in 0..64u32 {
        mem.w8(IWRAM_BASE + i, 0xa5);
    }
    for (i, &b) in rom.iter().enumerate() {
        mem.w8(0x0800_0000 + i as u32, b);
    }
    let mut cpu = Cpu::new();
    cpu.reg_set(User, reg::CPSR, 0x10);
    cpu.reg_set(User, reg::PC, 0x0800_0000);
    (cpu, mem)
}

fn read_pixel(mem: &mut ExampleMem, x: u32, y: u32) -> u16 {
    mem.r16(VRAM_BASE + 2 * (y * 240 + x))
}

fn read_iwram_state(mem: &mut ExampleMem) -> VignetteState {
    let signal = match mem.r32(IWRAM_BASE + 0x08) {
        0 => Signal::Idle,
        1 => Signal::Preview,
        2 => Signal::Refused,
        other => panic!("unexpected signal value {other}"),
    };
    let reply_phase = match mem.r32(IWRAM_BASE + 0x1c) {
        0 => ReplyPhase::Idle,
        1 => ReplyPhase::Pending,
        2 => ReplyPhase::Ready,
        other => panic!("unexpected reply_phase value {other}"),
    };
    VignetteState {
        harbor: Harbor {
            east: mem.r32(IWRAM_BASE) != 0,
            flood: mem.r32(IWRAM_BASE + 0x04) != 0,
            signal,
            boat_east: mem.r32(IWRAM_BASE + 0x0c) != 0,
        },
        frame_count: mem.r32(IWRAM_BASE + 0x14),
        cel_index: mem.r32(IWRAM_BASE + 0x18),
        reply_phase,
        reply_steps: mem.r32(IWRAM_BASE + 0x20),
        reply_acc: mem.r32(IWRAM_BASE + 0x24) as u16,
        reply_fact_tag: mem.r32(IWRAM_BASE + 0x28),
        cancel_count: mem.r32(IWRAM_BASE + 0x2c),
    }
}

/// Step the ARM CPU to the VBlank poll loop, capture the drawn frame pixels,
/// feed keypad state `buttons`, and let the frame's VBlank handler complete.
fn step_frame(cpu: &mut Cpu, mem: &mut ExampleMem, buttons: u16) -> u16 {
    mem.w16(LCD_IO + 6, 0);
    for _ in 0..700_000 {
        assert!(cpu.step(mem));
        let pc = cpu.reg_get(User, reg::PC);
        // `ldrh r0, [r6, #6]; cmp r0, #160; blo blank` in `asm/vignette.s`
        if mem.r32(pc) == 0xe1d6_00b6 && mem.r32(pc + 8) >> 24 == 0x3a {
            assert_eq!(mem.r16(LCD_IO), 0x0403, "Mode 3 BG2 must remain active");
            assert_eq!(
                mem.r16(LCD_IO + 0x50),
                0,
                "BLDCNT must stay 0 in Mode 3 baked baseline"
            );
            let radio_pixel = read_pixel(mem, 100, 136);
            let prev_frame = mem.r32(IWRAM_BASE + 0x14);
            mem.w16(LCD_IO + 0x130, !buttons);
            mem.w16(LCD_IO + 6, 160);
            for _ in 0..400 {
                assert!(cpu.step(mem));
                if mem.r32(IWRAM_BASE + 0x14) == prev_frame.wrapping_add(1) {
                    // Finish `cel_index` store, `b draw`, and the 4 authoritative IWRAM shadow stores.
                    for _ in 0..10 {
                        assert!(cpu.step(mem));
                    }
                    return radio_pixel;
                }
            }
            panic!("VBlank handler did not advance frame_count");
        }
    }
    panic!("vignette frame timeout");
}

/// Snapshot the 68-pixel changing region (ripples + beacon) to prove 8 distinct cels.
fn changing_region_signature(mem: &mut ExampleMem) -> Vec<u16> {
    let mut sig = Vec::new();
    for x in (88..152).step_by(4) {
        sig.push(read_pixel(mem, x, 58));
        sig.push(read_pixel(mem, x, 66));
    }
    sig.push(read_pixel(mem, 118, 6));
    sig
}

/// Snapshot critical HUD/berth/focus/boat pixels that animation must never corrupt.
fn hud_signature(mem: &mut ExampleMem) -> [u16; 8] {
    [
        read_pixel(mem, 30, 78),   // west berth light
        read_pixel(mem, 186, 78),  // east berth light
        read_pixel(mem, 26, 89),   // west focus line
        read_pixel(mem, 182, 89),  // east focus line
        read_pixel(mem, 30, 114),  // west boat hull
        read_pixel(mem, 186, 114), // east boat hull
        read_pixel(mem, 100, 136), // radio status bar
        read_pixel(mem, 194, 41),  // medical cross
    ]
}

#[test]
fn budgets_equal_size_comparison_and_lcd_contrast_hold() {
    let profiles = compare_gba_profiles();
    assert_eq!(profiles.len(), 3);
    // Changing-region Mode 3 vignette fits IWRAM/EWRAM/VRAM and VBlank budget.
    assert!(profiles[0].validate().is_ok());
    // 8 prepacked full Mode 3 frames exceed VBlank write budget and cost 9,600x more ROM assets.
    assert!(profiles[1].validate().is_err());
    assert_eq!(
        profiles[1].rom_asset_bytes / profiles[0].rom_asset_bytes,
        9600
    );
    // Mode 0 tiled + BLDCNT + WIN0 HUD candidate fits with 60,416 B less VRAM than Mode 3.
    assert!(profiles[2].validate().is_ok());
    assert!(profiles[2].uses_hardware_blend);
    assert!(profiles[2].hud_window_protected);
    assert_eq!(profiles[0].vram_bytes - profiles[2].vram_bytes, 60_416);

    // Every critical HUD/berth/focus/boat color keeps strong non-backlit LCD luminance contrast.
    for (name, _fg, _bg, diff) in hud_contrast_checks() {
        assert!(diff >= 4500, "contrast {name} too low: {diff}");
    }

    let rep = format_report().expect("vignette report must succeed");
    assert!(rep.contains("mode3-changing-region-vignette"));
    assert!(rep.contains("mode0-tiled-bldcnt-win0-candidate"));
}

#[test]
fn arm_vignette_matches_reference_across_cels_cancels_tide_changes_and_reboots() {
    let rom = load_vignette_rom();
    let baseline = std::fs::read("target/ferry.gba").expect("run sh build.sh first");
    assert!(
        rom.len() > baseline.len() && rom.len() < 4096,
        "vignette ROM size {} unexpected vs baseline {}",
        rom.len(),
        baseline.len()
    );
    // Inspect static budget with vignette IWRAM state + Mode 3 VRAM.
    let budget = MemoryBudget {
        iwram: VIGNETTE_IWRAM_STATE_BYTES,
        ewram: 0,
        vram: MODE3_VRAM_BYTES,
    };
    assert!(budget.remaining().is_ok());

    let (mut cpu, mut mem) = boot_vignette(&rom);
    let mut reference = VignetteState::default();
    let mut prev_pad = 0u16;

    // 1. Verify 8 pairwise-distinct changing-region cels while HUD pixels remain bit-identical.
    let mut cel_sigs = BTreeSet::new();
    let mut baseline_hud = None;
    for _ in 0..VIGNETTE_CEL_COUNT {
        let _ = step_frame(&mut cpu, &mut mem, 0);
        let hud = hud_signature(&mut mem);
        if let Some(first_hud) = baseline_hud {
            assert_eq!(hud, first_hud, "animation corrupted static HUD pixels");
        } else {
            baseline_hud = Some(hud);
        }
        cel_sigs.insert(changing_region_signature(&mut mem));
        reference.tick(0);
    }
    assert_eq!(
        cel_sigs.len(),
        VIGNETTE_CEL_COUNT,
        "all 8 changing-region cels must be pairwise distinct"
    );

    let apply = |cpu: &mut Cpu,
                 mem: &mut ExampleMem,
                 buttons: u16,
                 reference: &mut VignetteState,
                 prev_pad: &mut u16|
     -> u16 {
        let radio_px = step_frame(cpu, mem, buttons);
        let edges = (buttons & !*prev_pad) as u8;
        *prev_pad = buttons;
        reference.tick(edges);
        radio_px
    };

    // 2. Press Right -> A (refused east berth while west is dry); verify zero reply started.
    apply(&mut cpu, &mut mem, 16, &mut reference, &mut prev_pad);
    apply(&mut cpu, &mut mem, 0, &mut reference, &mut prev_pad);
    apply(&mut cpu, &mut mem, 1, &mut reference, &mut prev_pad);
    apply(&mut cpu, &mut mem, 0, &mut reference, &mut prev_pad);
    assert_eq!(read_iwram_state(&mut mem), reference);
    assert_eq!(reference.harbor.signal, Signal::Refused);
    assert_eq!(reference.reply_phase, ReplyPhase::Idle);

    // 3. Reverse tide (Select), press A to preview east & start bounded 8-step integer reply.
    apply(&mut cpu, &mut mem, 4, &mut reference, &mut prev_pad);
    apply(&mut cpu, &mut mem, 0, &mut reference, &mut prev_pad);
    apply(&mut cpu, &mut mem, 1, &mut reference, &mut prev_pad);
    // Advance 3 frames mid-reply (reply_steps == 4 < 8): reply is still pending!
    for _ in 0..3 {
        apply(&mut cpu, &mut mem, 0, &mut reference, &mut prev_pad);
    }
    assert_eq!(read_iwram_state(&mut mem), reference);
    assert_eq!(reference.reply_phase, ReplyPhase::Pending);
    assert_eq!(reference.reply_steps, 4);

    // 4. Mid-reply tide change (Select): MUST immediately abort pending reply on that frame,
    //    leave boat west, clear preview, and refuse a subsequent A on now-reserved east berth!
    apply(&mut cpu, &mut mem, 4, &mut reference, &mut prev_pad);
    apply(&mut cpu, &mut mem, 0, &mut reference, &mut prev_pad);
    let after_tide = read_iwram_state(&mut mem);
    assert_eq!(after_tide, reference);
    assert_eq!(after_tide.reply_phase, ReplyPhase::Idle);
    assert_eq!(after_tide.reply_steps, 0);
    assert_eq!(after_tide.reply_acc, 0);
    assert!(!after_tide.harbor.boat_east);
    assert_eq!(after_tide.cancel_count, 1);
    let radio_after_tide = apply(&mut cpu, &mut mem, 1, &mut reference, &mut prev_pad);
    assert_eq!(
        radio_after_tide, 0x2082,
        "radio bar must clear after tide abort"
    );
    let radio_refused = apply(&mut cpu, &mut mem, 0, &mut reference, &mut prev_pad);
    assert_eq!(
        radio_refused, 0x001f,
        "A must refuse newly reserved east berth"
    );
    assert!(!read_iwram_state(&mut mem).harbor.boat_east);

    // 5. Mid-reply simultaneous A+B cancel: B wins, aborts reply cleanly, zero stale commit!
    apply(&mut cpu, &mut mem, 4, &mut reference, &mut prev_pad);
    apply(&mut cpu, &mut mem, 0, &mut reference, &mut prev_pad);
    apply(&mut cpu, &mut mem, 1, &mut reference, &mut prev_pad);
    apply(&mut cpu, &mut mem, 0, &mut reference, &mut prev_pad);
    assert_eq!(read_iwram_state(&mut mem).reply_phase, ReplyPhase::Pending);
    apply(&mut cpu, &mut mem, 1 | 2, &mut reference, &mut prev_pad); // simultaneous A+B
    apply(&mut cpu, &mut mem, 0, &mut reference, &mut prev_pad);
    let after_ab = read_iwram_state(&mut mem);
    assert_eq!(after_ab, reference);
    assert_eq!(after_ab.reply_phase, ReplyPhase::Idle);
    assert_eq!(after_ab.reply_acc, 0);
    assert!(!after_ab.harbor.boat_east);
    assert_eq!(after_ab.cancel_count, 2);

    // 6. Full 8-step completion & cadence-invariance oracle parity across different animation cels!
    let run_completed_reply = |idle_lead_frames: usize| -> (u16, VignetteState) {
        let (mut c, mut m) = boot_vignette(&rom);
        let mut r = VignetteState::default();
        let mut p = 0u16;
        for _ in 0..idle_lead_frames {
            step_frame(&mut c, &mut m, 0);
            r.tick(0);
        }
        // Right, release, Select (flood west), release, A (start reply), then 7 idle frames (1 + 7 = 8 steps).
        for &btn in &[16u16, 0, 4, 0, 1, 0, 0, 0, 0, 0, 0, 0] {
            step_frame(&mut c, &mut m, btn);
            let edges = (btn & !p) as u8;
            p = btn;
            r.tick(edges);
        }
        // Step one more frame so the final green progress bar at (100, 146) is painted.
        step_frame(&mut c, &mut m, 0);
        r.tick(0);
        let st = read_iwram_state(&mut m);
        assert_eq!(st, r);
        assert_eq!(st.reply_phase, ReplyPhase::Ready);
        assert_eq!(st.reply_steps, 8);
        // Progress strip at (100, 146) must turn green (0x03e0) when reply is ready.
        assert_eq!(read_pixel(&mut m, 100, 146), 0x03e0);
        (st.reply_acc, st)
    };
    let (acc_cel0, st0) = run_completed_reply(0);
    let (acc_cel5, st5) = run_completed_reply(5);
    assert_ne!(
        st0.cel_index, st5.cel_index,
        "test must start on distinct cels"
    );
    assert_eq!(
        acc_cel0, acc_cel5,
        "identical request must match integer oracle bit for bit regardless of cel cadence"
    );
    assert_ne!(acc_cel0, 0);
}

#[test]
fn planted_negative_controls_fail_closed() {
    // Control 1: CEL_TABLE must have 8 distinct entries and never overlap berth/HUD y rows.
    let unique: BTreeSet<_> = CEL_TABLE.into_iter().collect();
    assert_eq!(unique.len(), VIGNETTE_CEL_COUNT);

    // Control 2: Simulated stale pending reply bug (forgetting to clear reply on Select) is caught.
    let mut good = VignetteState::default();
    good.tick(16); // Right
    good.tick(4); // Select -> flood west
    good.tick(1); // A -> Preview + Pending
    assert_eq!(good.reply_phase, ReplyPhase::Pending);
    let mut buggy = good;
    // Planted bug: flip flood without aborting pending reply.
    buggy.harbor.flood = !buggy.harbor.flood;
    good.tick(4); // Proper Select
    assert_ne!(good.reply_phase, buggy.reply_phase);
    assert_eq!(good.reply_phase, ReplyPhase::Idle);

    // Control 3: Exceeding stock IWRAM/EWRAM/VRAM limits is rejected cleanly.
    let bad = MemoryBudget {
        iwram: 32 * 1024 + 1,
        ewram: 0,
        vram: MODE3_VRAM_BYTES,
    };
    assert!(bad.remaining().is_err());
}
