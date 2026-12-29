use armv4t_emu::{Cpu, ExampleMem, Memory, Mode::User, reg};
use ferry::rom::{HeaderState, LogoState, MemoryBudget, inspect_rom};
use ferry::survey::{
    KEY_A, KEY_B, KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_SELECT, KEY_START, KEY_UP,
    SURVEY_ALIGNED_VRAM_BYTES, SURVEY_CLUE_ANGLE, SURVEY_FIXED_TIDE, SURVEY_IWRAM_STATE_BYTES,
    SURVEY_PEAK_VBLANK_WRITE_BYTES, SURVEY_VIEW_COLS, SURVEY_VIEW_COUNT, SURVEY_VIEW_ROWS,
    SurveyMode, SurveyState, compare_survey_profiles, format_report, survey_contrast_checks,
};
use std::collections::BTreeSet;

const IWRAM_BASE: u32 = 0x0300_0000;
const IO_BASE: u32 = 0x0400_0000;
const PALRAM_BASE: u32 = 0x0500_0000;
const VRAM_BG1_MAP: u32 = 0x0600_4000;
const VRAM_BG0_MAP: u32 = 0x0600_4800;
const VRAM_BG2_MAP: u32 = 0x0600_5000;

fn load_survey_rom() -> Vec<u8> {
    std::fs::read("target/survey.gba").expect("run sh build.sh first")
}

fn boot_survey(rom: &[u8]) -> (Cpu, ExampleMem) {
    let layout = inspect_rom(rom).expect("built survey.gba must pass ROM inspection");
    assert_eq!(layout.logo, LogoState::Blank);
    assert_eq!(layout.header, HeaderState::BlankDevHeader);
    let mut mem = ExampleMem::new();
    // Pre-fill IWRAM with non-zero garbage to verify cold-boot zero initialization.
    for i in 0..80u32 {
        mem.w8(IWRAM_BASE + i, 0x5a);
    }
    for (i, &b) in rom.iter().enumerate() {
        mem.w8(0x0800_0000 + i as u32, b);
    }
    let mut cpu = Cpu::new();
    cpu.reg_set(User, reg::CPSR, 0x10);
    cpu.reg_set(User, reg::PC, 0x0800_0000);
    (cpu, mem)
}

fn read_iwram_state(mem: &mut ExampleMem) -> SurveyState {
    let mode = match mem.r32(IWRAM_BASE) {
        0 => SurveyMode::Outside,
        1 => SurveyMode::Orbit,
        2 => SurveyMode::Journal,
        other => panic!("unexpected mode {other}"),
    };
    SurveyState {
        mode,
        angle: mem.r32(IWRAM_BASE + 0x04),
        tide_level: mem.r32(IWRAM_BASE + 0x08),
        landmark_noted: mem.r32(IWRAM_BASE + 0x0c) != 0,
        clue_count: mem.r32(IWRAM_BASE + 0x10),
        route_cursor: mem.r32(IWRAM_BASE + 0x14),
        chosen_route: mem.r32(IWRAM_BASE + 0x18),
        journal_refusals: mem.r32(IWRAM_BASE + 0x1c),
        leave_count: mem.r32(IWRAM_BASE + 0x20),
        trans_frames: mem.r32(IWRAM_BASE + 0x24),
        trans_dir: mem.r32(IWRAM_BASE + 0x28) as i32,
        frame_count: mem.r32(IWRAM_BASE + 0x30),
        vblank_write_bytes: mem.r32(IWRAM_BASE + 0x34),
        peak_vblank_bytes: mem.r32(IWRAM_BASE + 0x38),
        bg0_hofs: mem.r16(IO_BASE + 0x10),
        bg1_hofs: mem.r16(IO_BASE + 0x14),
        bg2_hofs: mem.r16(IO_BASE + 0x18),
    }
}

fn snapshot_bg0_viewport(mem: &mut ExampleMem) -> Vec<u16> {
    let mut out = Vec::with_capacity(SURVEY_VIEW_COLS * SURVEY_VIEW_ROWS);
    for r in 0..SURVEY_VIEW_ROWS as u32 {
        for c in 0..SURVEY_VIEW_COLS as u32 {
            let addr = VRAM_BG0_MAP + ((2 + r) * 32 + (7 + c)) * 2;
            out.push(mem.r16(addr));
        }
    }
    out
}

fn snapshot_bg1_water(mem: &mut ExampleMem) -> Vec<u16> {
    let mut out = Vec::with_capacity(32 * 20);
    for i in 0..(32 * 20u32) {
        out.push(mem.r16(VRAM_BG1_MAP + i * 2));
    }
    out
}

fn bg2_tile(mem: &mut ExampleMem, col: u32, row: u32) -> u16 {
    mem.r16(VRAM_BG2_MAP + (row * 32 + col) * 2)
}

/// Step the ARM CPU to the VBlank wait loop, feed keypad bits, and complete one VBlank tick.
fn step_frame(cpu: &mut Cpu, mem: &mut ExampleMem, buttons: u16) -> SurveyState {
    mem.w16(IO_BASE + 6, 0);
    for _ in 0..700_000 {
        assert!(cpu.step(mem));
        let pc = cpu.reg_get(User, reg::PC);
        // `ldrh r0, [r6, #6]; cmp r0, #160; blo blank` in `asm/survey.s`
        if mem.r32(pc) == 0xe1d6_00b6 && mem.r32(pc + 8) >> 24 == 0x3a {
            assert_eq!(
                mem.r16(IO_BASE),
                0x0700,
                "Mode 0 BG0+BG1+BG2 must stay active"
            );
            assert_eq!(mem.r16(IO_BASE + 0x08), 0x0901, "BG0CNT mismatch");
            assert_eq!(mem.r16(IO_BASE + 0x0a), 0x0802, "BG1CNT mismatch");
            assert_eq!(mem.r16(IO_BASE + 0x0c), 0x0a00, "BG2CNT mismatch");
            assert_eq!(mem.r16(IO_BASE + 0x18), 0, "BG2HOFS must stay locked at 0");
            assert_eq!(mem.r16(IO_BASE + 0x1a), 0, "BG2VOFS must stay locked at 0");

            let prev_frame = mem.r32(IWRAM_BASE + 0x30);
            mem.w16(IO_BASE + 0x130, !buttons);
            mem.w16(IO_BASE + 6, 160);
            for _ in 0..2500 {
                assert!(cpu.step(mem));
                let cur_frame = mem.r32(IWRAM_BASE + 0x30);
                if cur_frame == prev_frame.wrapping_add(1)
                    || ((buttons & KEY_START) != 0 && cur_frame == 1)
                {
                    return read_iwram_state(mem);
                }
            }
            panic!("survey VBlank handler did not advance frame_count");
        }
    }
    panic!("survey frame timeout");
}

#[test]
fn budgets_comparisons_and_non_backlit_contrast_hold() {
    let profiles = compare_survey_profiles();
    assert_eq!(profiles.len(), 4);
    assert!(profiles[0].validate().is_ok());
    assert!(profiles[1].validate().is_ok());
    assert!(profiles[2].validate().is_ok());
    assert!(profiles[3].validate().is_err());

    // Mode 0 8-view shared dictionary is 300x smaller than Mode 3 8 baked frames and
    // 3.6x smaller than unshared Mode 0 view packs, while only 80 B above a static map.
    assert_eq!(
        profiles[3].rom_asset_bytes / profiles[0].rom_asset_bytes,
        300
    );
    assert!(profiles[2].rom_asset_bytes > profiles[0].rom_asset_bytes * 3);
    assert_eq!(
        profiles[0].rom_asset_bytes - profiles[1].rom_asset_bytes,
        80
    );
    assert_eq!(
        profiles[3].vram_aligned_bytes - profiles[0].vram_aligned_bytes,
        54_272
    );
    assert!(profiles[0].separates_water_and_hud);
    assert!(profiles[0].supports_angle_occlusion);
    assert!(!profiles[1].supports_angle_occlusion);

    for (name, _fg, _bg, diff) in survey_contrast_checks() {
        assert!(diff >= 4500, "contrast {name} too low: {diff}");
    }

    let report = format_report().expect("survey report must succeed");
    assert!(report.contains("mode0-8view-baked-survey"));
    assert!(report.contains("mode0-static-topdown-map"));
    assert!(report.contains("mode3-8view-baked-frames"));
}

#[test]
fn arm_survey_full_route_separated_layers_transition_and_reopen_parity() {
    let rom = load_survey_rom();
    let ferry_rom = std::fs::read("target/ferry.gba").expect("run sh build.sh first");
    assert_eq!(
        ferry_rom.len(),
        1108,
        "baseline ferry.gba must remain untouched"
    );
    assert!(
        rom.len() < 4096,
        "survey.gba unexpectedly large: {}",
        rom.len()
    );

    let budget = MemoryBudget {
        iwram: SURVEY_IWRAM_STATE_BYTES,
        ewram: 0,
        vram: SURVEY_ALIGNED_VRAM_BYTES,
    };
    assert!(budget.remaining().is_ok());

    let (mut cpu, mut mem) = boot_survey(&rom);
    let mut reference = SurveyState::default();
    let mut prev_pad = 0u16;

    let apply = |buttons: u16,
                 cpu: &mut Cpu,
                 mem: &mut ExampleMem,
                 reference: &mut SurveyState,
                 prev_pad: &mut u16|
     -> SurveyState {
        let st = step_frame(cpu, mem, buttons);
        let edges = buttons & !*prev_pad;
        *prev_pad = buttons;
        reference.tick(edges);
        assert_eq!(
            st, *reference,
            "ARM IWRAM/scroll diverged from Rust reference"
        );
        assert_eq!(
            st.tide_level, SURVEY_FIXED_TIDE,
            "tide level must stay fixed"
        );
        assert!(
            u64::from(st.peak_vblank_bytes) <= SURVEY_PEAK_VBLANK_WRITE_BYTES,
            "peak VBlank transfer {} exceeded expected {}",
            st.peak_vblank_bytes,
            SURVEY_PEAK_VBLANK_WRITE_BYTES
        );
        st
    };

    // Idle boot frame: check palette loaded, BG1 water initialized, mode Outside.
    let boot = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert_eq!(boot.mode, SurveyMode::Outside);
    assert_eq!(
        mem.r16(PALRAM_BASE + 9 * 2),
        0x03e0,
        "safe stone palette mismatch"
    );
    assert_eq!(
        mem.r16(PALRAM_BASE + 10 * 2),
        0x03ff,
        "landmark palette mismatch"
    );
    let initial_water = snapshot_bg1_water(&mut mem);
    assert!(initial_water.iter().all(|&t| t == 1 || t == 2));

    // 1. Enter crossing with A -> ModeOrbit at angle 0.
    let enter = apply(KEY_A, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert_eq!((enter.mode, enter.angle), (SurveyMode::Orbit, 0));
    assert_eq!(enter.vblank_write_bytes, 448);
    assert_eq!(
        bg2_tile(&mut mem, 7, 14),
        18,
        "angle 0 compass dot should be active"
    );
    assert_eq!(
        bg2_tile(&mut mem, 16, 14),
        19,
        "fixed tide gauge tile must stay cyan"
    );
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);

    // 2. Open Field Journal prematurely (Select -> A): MUST be refused before landmark noted!
    let _ = apply(
        KEY_SELECT,
        &mut cpu,
        &mut mem,
        &mut reference,
        &mut prev_pad,
    );
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let refused = apply(KEY_A, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert_eq!(refused.mode, SurveyMode::Journal);
    assert_eq!(refused.chosen_route, 0);
    assert_eq!(refused.journal_refusals, 1);
    assert_eq!(
        bg2_tile(&mut mem, 20, 16),
        23,
        "HUD should show red refused badge"
    );
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    // Close journal back to orbit.
    let _ = apply(KEY_B, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);

    // 3. Orbit all 8 fixed baked views (Right x 8):
    //    - Verify all 8 BG0 viewports are pairwise distinct.
    //    - Verify ONLY View 3 exposes TileStoneSafe (12) and TileLandmark (13).
    //    - Verify modest 2-frame transition offsets BG0HOFS (4 -> 2 -> 0) and BG1HOFS (2 -> 1 -> 0)
    //      while BG2HOFS stays strictly 0 and BG1 map bytes remain completely untouched!
    let mut views = Vec::with_capacity(SURVEY_VIEW_COUNT as usize);
    views.push(snapshot_bg0_viewport(&mut mem));
    for step in 1..=7u32 {
        let turn = apply(KEY_RIGHT, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
        assert_eq!(turn.angle, step);
        assert_eq!(turn.bg0_hofs, 4);
        assert_eq!(turn.bg1_hofs, 2);
        assert_eq!(turn.bg2_hofs, 0);
        assert_eq!(turn.vblank_write_bytes, 448);

        let settle1 = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
        assert_eq!(settle1.bg0_hofs, 2);
        assert_eq!(settle1.bg1_hofs, 1);
        assert_eq!(settle1.bg2_hofs, 0);
        assert_eq!(settle1.vblank_write_bytes, 0);

        let settle2 = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
        assert_eq!(settle2.bg0_hofs, 0);
        assert_eq!(settle2.bg1_hofs, 0);
        assert_eq!(settle2.bg2_hofs, 0);

        let vp = snapshot_bg0_viewport(&mut mem);
        let has_stones = vp.contains(&12);
        let has_landmark = vp.contains(&13);
        assert_eq!(has_stones, step == SURVEY_CLUE_ANGLE);
        assert_eq!(has_landmark, step == SURVEY_CLUE_ANGLE);
        views.push(vp);
    }
    let unique_views: BTreeSet<_> = views.iter().cloned().collect();
    assert_eq!(unique_views.len(), SURVEY_VIEW_COUNT as usize);
    assert_eq!(
        snapshot_bg1_water(&mut mem),
        initial_water,
        "camera turns must never overwrite separated BG1 water map"
    );

    // Pressing A at an occluded angle (angle 7) must NOT note the landmark.
    let occ = apply(KEY_A, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert!(!occ.landmark_noted && occ.clue_count == 0);
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);

    // 4. Orbit Left 4 steps (7 -> 6 -> 5 -> 4 -> 3) verifying negative scroll parallax wrap.
    for expected in [6u32, 5, 4, 3] {
        let turn = apply(KEY_LEFT, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
        assert_eq!(turn.angle, expected);
        assert_eq!(turn.bg0_hofs, 508); // -4 mod 512
        assert_eq!(turn.bg1_hofs, 510); // -2 mod 512
        assert_eq!(turn.bg2_hofs, 0);
        let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    }
    let view3_clean = snapshot_bg0_viewport(&mut mem);
    assert!(view3_clean.contains(&12) && view3_clean.contains(&13));

    // 5. Identify the landmark with A at angle 3, then press A again to verify idempotency.
    let noted = apply(KEY_A, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert!(noted.landmark_noted && noted.clue_count == 1);
    assert_eq!(
        bg2_tile(&mut mem, 20, 14),
        21,
        "HUD should show yellow landmark badge"
    );
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let nodup = apply(KEY_A, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert!(nodup.landmark_noted && nodup.clue_count == 1);
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);

    // 6. Leave with B and reopen with A BEFORE choosing route: clue persists, zero duplicates.
    let left1 = apply(KEY_B, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert_eq!(
        (
            left1.mode,
            left1.leave_count,
            left1.landmark_noted,
            left1.clue_count
        ),
        (SurveyMode::Outside, 1, true, 1)
    );
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let reopen1 = apply(KEY_A, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert_eq!(
        (
            reopen1.mode,
            reopen1.angle,
            reopen1.landmark_noted,
            reopen1.clue_count
        ),
        (SurveyMode::Orbit, 0, true, 1)
    );
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);

    // 7. Open Field Journal (Select), select South Stones (Down -> cursor 1), commit with A.
    let _ = apply(
        KEY_SELECT,
        &mut cpu,
        &mut mem,
        &mut reference,
        &mut prev_pad,
    );
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let _ = apply(KEY_DOWN, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let committed = apply(KEY_A, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert_eq!(committed.chosen_route, 2); // South Stepping Stones
    assert_eq!(
        bg2_tile(&mut mem, 13, 16),
        22,
        "South Stones slot should turn green"
    );
    assert_eq!(
        bg2_tile(&mut mem, 20, 16),
        22,
        "HUD status should turn green"
    );
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    // Further Up/A cannot overwrite committed journal route.
    let _ = apply(KEY_UP, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let sticky = apply(KEY_A, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert_eq!(sticky.chosen_route, 2);
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);

    // 8. Close journal (B), leave crossing (B), reopen (A): clue & chosen route intact.
    let _ = apply(KEY_B, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let left2 = apply(KEY_B, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert_eq!(
        (
            left2.mode,
            left2.leave_count,
            left2.landmark_noted,
            left2.clue_count,
            left2.chosen_route
        ),
        (SurveyMode::Outside, 2, true, 1, 2)
    );
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    let reopen2 = apply(KEY_A, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert_eq!(
        (
            reopen2.mode,
            reopen2.landmark_noted,
            reopen2.clue_count,
            reopen2.chosen_route
        ),
        (SurveyMode::Orbit, true, 1, 2)
    );
    let _ = apply(0, &mut cpu, &mut mem, &mut reference, &mut prev_pad);

    // 9. Start reset while holding Right: clean zeroed restart, held Right does not fire.
    let reset = apply(
        KEY_START | KEY_RIGHT,
        &mut cpu,
        &mut mem,
        &mut reference,
        &mut prev_pad,
    );
    assert_eq!(
        (
            reset.mode,
            reset.angle,
            reset.tide_level,
            reset.landmark_noted,
            reset.clue_count,
            reset.chosen_route
        ),
        (SurveyMode::Outside, 0, SURVEY_FIXED_TIDE, false, 0, 0)
    );
    let still_held = apply(KEY_RIGHT, &mut cpu, &mut mem, &mut reference, &mut prev_pad);
    assert_eq!(
        (still_held.mode, still_held.angle),
        (SurveyMode::Outside, 0)
    );

    assert_eq!(reset.peak_vblank_bytes, 448);
    println!(
        "survey: {} B ROM ({} B scene assets), {} B IWRAM, {} B VRAM aligned ({} B active), peak VBlank {} B/f, 8 distinct views, fixed tide invariant PASS",
        rom.len(),
        profiles_scene_bytes(),
        SURVEY_IWRAM_STATE_BYTES,
        SURVEY_ALIGNED_VRAM_BYTES,
        ferry::survey::SURVEY_ACTIVE_VRAM_BYTES,
        SURVEY_PEAK_VBLANK_WRITE_BYTES,
    );
}

fn profiles_scene_bytes() -> u64 {
    compare_survey_profiles()[0].rom_asset_bytes
}

#[test]
fn planted_negative_controls_catch_erased_clue_lost_state_and_overbudget() {
    let rom = load_survey_rom();

    // Control 1: Mutate View 3 inside the assembled ROM to erase TileStoneSafe (12) and TileLandmark (13).
    let mut erased = rom.clone();
    // Views table sits at the tail of survey.gba (8 * 160 = 1,280 bytes).
    let views_start =
        erased.len() - (SURVEY_VIEW_COUNT as usize * SURVEY_VIEW_COLS * SURVEY_VIEW_ROWS);
    let view3_start =
        views_start + (SURVEY_CLUE_ANGLE as usize * SURVEY_VIEW_COLS * SURVEY_VIEW_ROWS);
    let mut replaced = 0usize;
    for b in &mut erased[view3_start..view3_start + 160] {
        if *b == 12 || *b == 13 {
            *b = 0;
            replaced += 1;
        }
    }
    assert!(
        replaced >= 8,
        "expected safe stones and landmark tiles in View 3"
    );

    let (mut cpu, mut mem) = boot_survey(&erased);
    step_frame(&mut cpu, &mut mem, 0);
    step_frame(&mut cpu, &mut mem, KEY_A);
    step_frame(&mut cpu, &mut mem, 0);
    for _ in 0..3 {
        step_frame(&mut cpu, &mut mem, KEY_RIGHT);
        step_frame(&mut cpu, &mut mem, 0);
    }
    let mutated_vp = snapshot_bg0_viewport(&mut mem);
    assert!(!mutated_vp.contains(&12) && !mutated_vp.contains(&13));

    // Control 2: Simulated state-loss bug on leave/reopen is caught against reference.
    let mut good = SurveyState::default();
    good.tick(KEY_A);
    for _ in 0..3 {
        good.tick(KEY_RIGHT);
    }
    good.tick(KEY_A); // note landmark
    assert!(good.landmark_noted && good.clue_count == 1);
    let mut buggy = good;
    good.tick(KEY_B); // leave cleanly -> retains landmark
    buggy.tick(KEY_B);
    buggy.landmark_noted = false; // planted bug: dropped clue on leave
    buggy.clue_count = 0;
    assert_ne!(good, buggy);

    // Control 3: Exceeding Mode 0 / stock GBA memory or VBlank transfer ceiling is rejected.
    let over_vram = MemoryBudget {
        iwram: SURVEY_IWRAM_STATE_BYTES,
        ewram: 0,
        vram: 96 * 1024 + 1,
    };
    assert!(over_vram.remaining().is_err());
    assert!(compare_survey_profiles()[3].validate().is_err());
}
