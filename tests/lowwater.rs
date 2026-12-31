use armv4t_emu::{Cpu, ExampleMem, Memory, Mode::User, reg};
use ferry::lowwater::{
    ARRIVAL_ACCENT, EwramScratch, HISTORY_ACCENTS, HISTORY_AUDIO, HISTORY_COUNT, KEY_A, KEY_B,
    KEY_DOWN, KEY_L, KEY_R, KEY_SELECT, KEY_START, KEY_UP, LB_SCHED_IDLE_BURST,
    LB_SCHED_VBLANK_SLICED, LB_STATUS_ABST, LB_STATUS_AUTH, LB_STATUS_CANC, LB_STATUS_LATE,
    LB_STATUS_MLOK, LB_STATUS_STEP, LOWWATER_ALIGNED_VRAM_BYTES, LOWWATER_EWRAM_SCRATCH_BYTES,
    LOWWATER_IWRAM_STATE_BYTES, LOWWATER_PEAK_VBLANK_WRITE_BYTES, LOWWATER_SRAM_RECORD_BYTES,
    LowWaterState, STAGE_ARRIVAL, STAGE_ENDING, STAGE_RETURN_VILLAGE, compare_lowwater_profiles,
    format_report, history_script, lowwater_contrast_checks,
};
use ferry::rom::{HeaderState, LogoState, MemoryBudget, inspect_rom};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

const EWRAM_BASE: u32 = 0x0200_0000;
const IWRAM_BASE: u32 = 0x0300_0000;
const STACK_TOP: u32 = 0x0300_7f00;
const IO_BASE: u32 = 0x0400_0000;
const PALRAM_BASE: u32 = 0x0500_0000;
const VRAM_TILES: u32 = 0x0600_0000;
const VRAM_BG1_MAP: u32 = 0x0600_4000;
const VRAM_BG0_MAP: u32 = 0x0600_4800;
const VRAM_BG2_MAP: u32 = 0x0600_5000;
const ROM_BASE: u32 = 0x0800_0000;
const SRAM_BASE: u32 = 0x0e00_0000;
const SRAM_END: u32 = 0x0e00_8000;

/// GBA hardware bus wrapper enforcing read-only ROM and GBATEK 8-bit-only Cart SRAM access.
struct GbaBus {
    mem: ExampleMem,
    rom_locked: bool,
    sram_byte_reads: u64,
    sram_byte_writes: u64,
}

impl GbaBus {
    fn new() -> Self {
        Self {
            mem: ExampleMem::new(),
            rom_locked: false,
            sram_byte_reads: 0,
            sram_byte_writes: 0,
        }
    }

    fn load_rom(&mut self, rom: &[u8]) {
        self.rom_locked = false;
        for (i, &b) in rom.iter().enumerate() {
            self.mem.w8(ROM_BASE + i as u32, b);
        }
        self.rom_locked = true;
    }

    fn write_sram_raw(&mut self, bytes: &[u8]) {
        for (i, &b) in bytes.iter().enumerate() {
            self.mem.w8(SRAM_BASE + i as u32, b);
        }
    }

    fn read_sram_raw(&mut self) -> [u8; LOWWATER_SRAM_RECORD_BYTES] {
        let mut out = [0u8; LOWWATER_SRAM_RECORD_BYTES];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.mem.r8(SRAM_BASE + i as u32);
        }
        out
    }
}

impl Memory for GbaBus {
    fn r8(&mut self, addr: u32) -> u8 {
        if (SRAM_BASE..SRAM_END).contains(&addr) {
            self.sram_byte_reads += 1;
        }
        self.mem.r8(addr)
    }

    fn r16(&mut self, addr: u32) -> u16 {
        assert!(
            !(SRAM_BASE..SRAM_END).contains(&addr),
            "GBATEK violation: 16-bit read from 8-bit Cart SRAM at {addr:#010x}"
        );
        self.mem.r16(addr)
    }

    fn r32(&mut self, addr: u32) -> u32 {
        assert!(
            !(SRAM_BASE..SRAM_END).contains(&addr),
            "GBATEK violation: 32-bit read from 8-bit Cart SRAM at {addr:#010x}"
        );
        self.mem.r32(addr)
    }

    fn w8(&mut self, addr: u32, val: u8) {
        assert!(
            !(self.rom_locked && (ROM_BASE..0x0a00_0000).contains(&addr)),
            "illegal write to read-only Cart ROM at {addr:#010x}"
        );
        if (SRAM_BASE..SRAM_END).contains(&addr) {
            self.sram_byte_writes += 1;
        }
        self.mem.w8(addr, val);
    }

    fn w16(&mut self, addr: u32, val: u16) {
        assert!(
            !(self.rom_locked && (ROM_BASE..0x0a00_0000).contains(&addr)),
            "illegal 16-bit write to Cart ROM at {addr:#010x}"
        );
        assert!(
            !(SRAM_BASE..SRAM_END).contains(&addr),
            "GBATEK violation: 16-bit write to 8-bit Cart SRAM at {addr:#010x}"
        );
        self.mem.w16(addr, val);
    }

    fn w32(&mut self, addr: u32, val: u32) {
        assert!(
            !(self.rom_locked && (ROM_BASE..0x0a00_0000).contains(&addr)),
            "illegal 32-bit write to Cart ROM at {addr:#010x}"
        );
        assert!(
            !(SRAM_BASE..SRAM_END).contains(&addr),
            "GBATEK violation: 32-bit write to 8-bit Cart SRAM at {addr:#010x}"
        );
        self.mem.w32(addr, val);
    }
}

struct ArmMachine {
    cpu: Cpu,
    bus: GbaBus,
    min_sp: u32,
    total_instrs: u64,
}

impl ArmMachine {
    fn boot(rom: &[u8], initial_sram: Option<&[u8]>) -> Self {
        let layout = inspect_rom(rom).expect("lowwater.gba must pass ROM inspection");
        assert_eq!(layout.logo, LogoState::Blank);
        assert_eq!(layout.header, HeaderState::BlankDevHeader);
        let mut bus = GbaBus::new();
        // Pre-fill IWRAM and EWRAM with non-zero poison to prove cold-boot zeroing.
        for i in 0..160u32 {
            bus.mem.w8(IWRAM_BASE + i, 0x5a);
        }
        for i in 0..80u32 {
            bus.mem.w8(EWRAM_BASE + i, 0xa5);
        }
        if let Some(sram) = initial_sram {
            bus.write_sram_raw(sram);
        }
        bus.load_rom(rom);
        let mut cpu = Cpu::new();
        cpu.reg_set(User, reg::CPSR, 0x10);
        cpu.reg_set(User, reg::PC, ROM_BASE);
        Self {
            cpu,
            bus,
            min_sp: STACK_TOP,
            total_instrs: 0,
        }
    }

    fn stack_high_water_bytes(&self) -> u32 {
        STACK_TOP.saturating_sub(self.min_sp)
    }

    fn step_one(&mut self) {
        assert!(self.cpu.step(&mut self.bus));
        self.total_instrs += 1;
        let sp = self.cpu.reg_get(User, reg::SP);
        if (IWRAM_BASE..=STACK_TOP).contains(&sp) && sp < self.min_sp {
            self.min_sp = sp;
        }
    }

    /// Run to the VBlank poll loop, supply active-high 10-bit keypad input, and complete one VBlank.
    /// Returns `(settled_state, instructions_executed_in_vblank)`.
    fn step_frame(&mut self, buttons: u16) -> (LowWaterState, u64) {
        self.bus.mem.w16(IO_BASE + 6, 0);
        for _ in 0..700_000 {
            self.step_one();
            let pc = self.cpu.reg_get(User, reg::PC);
            // `ldrh r0, [r6, #6]; cmp r0, #160; blo blank`
            if self.bus.mem.r32(pc) == 0xe1d6_00b6 && self.bus.mem.r32(pc + 8) >> 24 == 0x3a {
                assert_eq!(self.bus.mem.r16(IO_BASE), 0x0700, "Mode 0 DISPCNT mismatch");
                assert_eq!(self.bus.mem.r16(IO_BASE + 0x08), 0x0901, "BG0CNT mismatch");
                assert_eq!(self.bus.mem.r16(IO_BASE + 0x0a), 0x0802, "BG1CNT mismatch");
                assert_eq!(self.bus.mem.r16(IO_BASE + 0x0c), 0x0a00, "BG2CNT mismatch");
                assert_eq!(self.bus.mem.r16(IO_BASE + 0x18), 0, "BG2HOFS must be 0");
                assert_eq!(self.bus.mem.r16(IO_BASE + 0x1a), 0, "BG2VOFS must be 0");

                let prev_frame = self.bus.mem.r32(IWRAM_BASE + 0x74);
                let start_instrs = self.total_instrs;
                self.bus.mem.w16(IO_BASE + 0x130, !buttons);
                self.bus.mem.w16(IO_BASE + 6, 160);
                for _ in 0..10_000 {
                    self.step_one();
                    let cur_frame = self.bus.mem.r32(IWRAM_BASE + 0x74);
                    if cur_frame == prev_frame.wrapping_add(1) {
                        let vblank_instrs = self.total_instrs - start_instrs;
                        return (self.read_state(), vblank_instrs);
                    }
                }
                panic!("lowwater VBlank handler did not advance frame_count");
            }
        }
        panic!("lowwater VBlank poll timeout");
    }

    fn read_state(&mut self) -> LowWaterState {
        let m = &mut self.bus.mem;
        let ewram = EwramScratch {
            scores: [
                m.r32(EWRAM_BASE) as i32,
                m.r32(EWRAM_BASE + 0x04) as i32,
                m.r32(EWRAM_BASE + 0x08) as i32,
            ],
            features: [
                m.r32(EWRAM_BASE + 0x0c) as i32,
                m.r32(EWRAM_BASE + 0x10) as i32,
                m.r32(EWRAM_BASE + 0x14) as i32,
                m.r32(EWRAM_BASE + 0x18) as i32,
                m.r32(EWRAM_BASE + 0x1c) as i32,
                m.r32(EWRAM_BASE + 0x20) as i32,
            ],
            bound_digest: m.r32(EWRAM_BASE + 0x24),
            valid_flag: m.r32(EWRAM_BASE + 0x28),
        };
        let sram = self.bus.read_sram_raw();
        let m = &mut self.bus.mem;
        LowWaterState {
            stage: m.r32(IWRAM_BASE),
            party_lane: m.r32(IWRAM_BASE + 0x04),
            hazard_lane: m.r32(IWRAM_BASE + 0x08),
            retries: m.r32(IWRAM_BASE + 0x0c),
            event1_verb: m.r32(IWRAM_BASE + 0x10),
            promise_gate: m.r32(IWRAM_BASE + 0x14),
            event2_aid: m.r32(IWRAM_BASE + 0x18),
            history_id: m.r32(IWRAM_BASE + 0x1c),
            supply: m.r32(IWRAM_BASE + 0x20),
            delay_cycles: m.r32(IWRAM_BASE + 0x24),
            journal_flags: m.r32(IWRAM_BASE + 0x28),
            journal_cursor: m.r32(IWRAM_BASE + 0x2c),
            choice_cursor: m.r32(IWRAM_BASE + 0x30),
            ending_reached: m.r32(IWRAM_BASE + 0x34),
            visits: m.r32(IWRAM_BASE + 0x38),
            canonical_digest: m.r32(IWRAM_BASE + 0x3c),
            model_enabled: m.r32(IWRAM_BASE + 0x40) != 0,
            lb_seed: m.r32(IWRAM_BASE + 0x44),
            lb_sched_mode: m.r32(IWRAM_BASE + 0x48),
            lb_status: m.r32(IWRAM_BASE + 0x4c),
            lb_step: m.r32(IWRAM_BASE + 0x50),
            lb_class: m.r32(IWRAM_BASE + 0x54),
            lb_score: m.r32(IWRAM_BASE + 0x58) as i32,
            lb_cancel_count: m.r32(IWRAM_BASE + 0x5c),
            audio_motif_id: m.r32(IWRAM_BASE + 0x60),
            audio_freq_reg: m.r32(IWRAM_BASE + 0x64),
            audio_env_reg: m.r32(IWRAM_BASE + 0x68),
            sram_save_count: m.r32(IWRAM_BASE + 0x6c),
            frame_count: m.r32(IWRAM_BASE + 0x74),
            vblank_write_bytes: m.r32(IWRAM_BASE + 0x78),
            peak_vblank_bytes: m.r32(IWRAM_BASE + 0x7c),
            sram_corrupt_count: m.r32(IWRAM_BASE + 0x84),
            lb_active: m.r32(IWRAM_BASE + 0x88) != 0,
            ewram,
            sram,
        }
    }

    fn snapshot_bg0_viewport(&mut self) -> Vec<u16> {
        let mut out = Vec::with_capacity(18 * 9);
        for r in 0..9u32 {
            for c in 0..18u32 {
                let addr = VRAM_BG0_MAP + ((1 + r) * 32 + (6 + c)) * 2;
                out.push(self.bus.mem.r16(addr));
            }
        }
        out
    }

    fn snapshot_accent_palette(&mut self) -> [u16; 2] {
        [
            self.bus.mem.r16(PALRAM_BASE + 14 * 2),
            self.bus.mem.r16(PALRAM_BASE + 15 * 2),
        ]
    }

    fn snapshot_psg_regs(&mut self) -> (u16, u16) {
        (
            self.bus.mem.r16(IO_BASE + 0x64), // SOUND1CNT_X
            self.bus.mem.r16(IO_BASE + 0x62), // SOUND1CNT_H
        )
    }

    /// Composite stock GBA Mode 0 layers (BG1 prio 2 -> BG0 prio 1 -> BG2 prio 0) to 240x160 RGB555.
    fn render_mode0_pixels(&mut self) -> Vec<u16> {
        let mut pal = [0u16; 16];
        for (i, slot) in pal.iter_mut().enumerate() {
            *slot = self.bus.mem.r16(PALRAM_BASE + (i as u32) * 2);
        }
        let mut pixels = vec![pal[0]; 240 * 160];
        let layers = [VRAM_BG1_MAP, VRAM_BG0_MAP, VRAM_BG2_MAP];
        for &map_base in &layers {
            for ty in 0..20u32 {
                for tx in 0..30u32 {
                    let tile_idx =
                        u32::from(self.bus.mem.r16(map_base + (ty * 32 + tx) * 2)) & 0x3ff;
                    if tile_idx == 0 {
                        continue;
                    }
                    let tile_addr = VRAM_TILES + tile_idx * 32;
                    for py in 0..8u32 {
                        let row_word = self.bus.mem.r32(tile_addr + py * 4);
                        let y = (ty * 8 + py) as usize;
                        for px in 0..8u32 {
                            let color_idx = ((row_word >> (px * 4)) & 0xf) as usize;
                            if color_idx != 0 {
                                let x = (tx * 8 + px) as usize;
                                pixels[y * 240 + x] = pal[color_idx];
                            }
                        }
                    }
                }
            }
        }
        pixels
    }
}

fn load_lowwater_rom() -> Vec<u8> {
    std::fs::read("target/lowwater.gba").expect("run sh build.sh first")
}

fn tap(
    vm: &mut ArmMachine,
    reference: &mut LowWaterState,
    prev_pad: &mut u16,
    buttons: u16,
) -> (LowWaterState, u64) {
    let (st, instrs) = vm.step_frame(buttons);
    let edges = buttons & !*prev_pad;
    *prev_pad = buttons;
    reference.tick(edges);
    assert_eq!(
        st, *reference,
        "ARM7TDMI state diverged from Rust reference"
    );
    assert!(
        u64::from(st.peak_vblank_bytes) <= LOWWATER_PEAK_VBLANK_WRITE_BYTES,
        "peak VBlank transfer {} exceeded {}",
        st.peak_vblank_bytes,
        LOWWATER_PEAK_VBLANK_WRITE_BYTES
    );
    (st, instrs)
}

fn tap_with_release(
    vm: &mut ArmMachine,
    reference: &mut LowWaterState,
    prev_pad: &mut u16,
    buttons: u16,
) -> (LowWaterState, u64) {
    if buttons == 0 {
        return tap(vm, reference, prev_pad, 0);
    }
    if (*prev_pad & buttons) != 0 {
        let _ = tap(vm, reference, prev_pad, 0);
    }
    let res = tap(vm, reference, prev_pad, buttons);
    let _ = tap(vm, reference, prev_pad, 0);
    res
}

fn rgb555_to_hex(pixel: u16) -> u32 {
    let ch = |shift: u32| {
        let v = u32::from(pixel) >> shift & 31;
        (v << 3) | (v >> 2)
    };
    (ch(0) << 16) | (ch(5) << 8) | ch(10)
}

fn encode_native_svg(title: &str, pixels: &[u16]) -> String {
    assert_eq!(pixels.len(), 240 * 160);
    let mut paths = BTreeMap::<u32, String>::new();
    for (y, row) in pixels.as_chunks::<240>().0.iter().enumerate() {
        let mut x = 0usize;
        for run in row.chunk_by(|a, b| a == b) {
            let n = run.len();
            write!(
                paths.entry(rgb555_to_hex(run[0])).or_default(),
                "M{x} {y}h{n}v1H{x}Z"
            )
            .unwrap();
            x += n;
        }
    }
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"480\" viewBox=\"0 0 240 160\">\n<title>{title}</title>\n<g shape-rendering=\"crispEdges\">\n"
    );
    for (color, path) in paths {
        writeln!(out, "<path fill=\"#{color:06x}\" d=\"{path}\"/>").unwrap();
    }
    out.push_str("</g>\n</svg>\n");
    out
}

fn decode_native_svg(svg: &str) -> Vec<u16> {
    let mut pixels = vec![u16::MAX; 240 * 160];
    for line in svg.lines().filter(|s| s.starts_with("<path ")) {
        let (fill, data) = line
            .strip_prefix("<path fill=\"#")
            .unwrap()
            .split_once("\" d=\"")
            .unwrap();
        let color = u32::from_str_radix(fill, 16).unwrap();
        let bgr = ((color >> 19) | ((color >> 11 & 31) << 5) | ((color >> 3 & 31) << 10)) as u16;
        for rect in data.strip_suffix("\"/>").unwrap().split_terminator('Z') {
            let (x, tail) = rect.strip_prefix('M').unwrap().split_once(' ').unwrap();
            let (y, tail) = tail.split_once('h').unwrap();
            let (w, end) = tail.split_once("v1H").unwrap();
            assert_eq!(x, end);
            let x: usize = x.parse().unwrap();
            let y: usize = y.parse().unwrap();
            let w: usize = w.parse().unwrap();
            assert!(x + w <= 240 && y < 160);
            for dx in 0..w {
                let idx = y * 240 + x + dx;
                assert_eq!(
                    pixels[idx],
                    u16::MAX,
                    "overlapping SVG pixel at ({}, {})",
                    x + dx,
                    y
                );
                pixels[idx] = bgr;
            }
        }
    }
    assert!(
        pixels.iter().all(|&p| p != u16::MAX),
        "uncovered pixel in SVG capture"
    );
    pixels
}

fn find_word_pair(rom: &[u8], first: u32, second: u32) -> usize {
    let mut matches = Vec::new();
    for off in (0..rom.len().saturating_sub(4)).step_by(4) {
        let w0 = u32::from_le_bytes(rom[off..off + 4].try_into().unwrap());
        let w1 = u32::from_le_bytes(rom[off + 4..off + 8].try_into().unwrap());
        if w0 == first && w1 == second {
            matches.push(off);
        }
    }
    assert_eq!(
        matches.len(),
        1,
        "expected unique word pair ({first:#010x}, {second:#010x}), found {}",
        matches.len()
    );
    matches[0]
}

fn find_bl_after_imm(rom: &[u8], imm_word: u32) -> usize {
    let mut matches = Vec::new();
    for off in (0..rom.len().saturating_sub(4)).step_by(4) {
        let w0 = u32::from_le_bytes(rom[off..off + 4].try_into().unwrap());
        let w1 = u32::from_le_bytes(rom[off + 4..off + 8].try_into().unwrap());
        if w0 == imm_word && (w1 >> 24) == 0xeb {
            matches.push(off + 4);
        }
    }
    assert_eq!(
        matches.len(),
        1,
        "expected unique BL after {imm_word:#010x}, found {}",
        matches.len()
    );
    matches[0]
}

#[test]
fn budgets_iwram_placement_and_non_backlit_contrast_hold() {
    let profiles = compare_lowwater_profiles();
    assert_eq!(profiles.len(), 4);
    assert!(profiles[0].validate().is_ok());
    assert!(profiles[1].validate().is_ok());
    assert!(profiles[2].validate().is_ok());
    assert!(profiles[3].validate().is_err());

    // Stock Mode 0 frees 54,272 B VRAM over Mode 3 and isolates IWRAM kernel displacement.
    assert_eq!(
        profiles[3].vram_aligned_bytes - profiles[0].vram_aligned_bytes,
        54_272
    );
    assert_eq!(
        profiles[2].iwram_kernel_bytes - profiles[1].iwram_kernel_bytes,
        1_024
    );

    for (name, _fg, _bg, diff) in lowwater_contrast_checks() {
        assert!(diff >= 4500, "contrast {name} too low: {diff}");
    }

    let report = format_report().expect("lowwater report must succeed");
    assert!(report.contains("gba-stock-model-off"));
    assert!(report.contains("gba-stock-ml-rom"));
    assert!(report.contains("gba-stock-ml-iwram"));
    assert!(report.contains("gba-oversized-mode3-negative"));
    assert!(report.contains("off==on: true"));
}

#[test]
fn arm_all_four_histories_model_off_vs_model_on_and_sram_power_cycle() {
    // Verify earlier ROM artifacts remain untouched byte-for-byte in size.
    assert_eq!(std::fs::read("target/ferry.gba").unwrap().len(), 1108);
    assert_eq!(std::fs::read("target/vignette.gba").unwrap().len(), 1852);
    assert_eq!(std::fs::read("target/survey.gba").unwrap().len(), 3940);

    let rom = load_lowwater_rom();
    assert!(
        rom.len() <= 8192,
        "lowwater.gba unexpectedly large: {}",
        rom.len()
    );
    let budget = MemoryBudget {
        iwram: LOWWATER_IWRAM_STATE_BYTES,
        ewram: LOWWATER_EWRAM_SCRATCH_BYTES,
        vram: LOWWATER_ALIGNED_VRAM_BYTES,
    };
    assert!(budget.remaining().is_ok());

    let mut distinct_villages = BTreeSet::new();
    let mut distinct_accents = BTreeSet::new();
    let mut distinct_psg = BTreeSet::new();
    let mut distinct_digests = BTreeSet::new();

    for h in 0..HISTORY_COUNT {
        // --- 1. Model-OFF canonical run ---
        let mut vm_off = ArmMachine::boot(&rom, None);
        let mut ref_off = LowWaterState::default();
        let mut pad_off = 0u16;
        let _ = tap(&mut vm_off, &mut ref_off, &mut pad_off, 0);
        assert_eq!(vm_off.snapshot_accent_palette(), ARRIVAL_ACCENT);

        for &keys in &history_script(h, false) {
            let _ = tap_with_release(&mut vm_off, &mut ref_off, &mut pad_off, keys);
        }
        let final_off = vm_off.read_state();
        let village_off = vm_off.snapshot_bg0_viewport();
        let accent_off = vm_off.snapshot_accent_palette();
        let psg_off = vm_off.snapshot_psg_regs();
        assert_eq!(final_off.stage, STAGE_ENDING);
        assert_eq!(final_off.history_id, h as u32);
        assert_eq!(final_off.ending_reached, 1);
        assert_eq!(final_off.visits, 1);
        assert_eq!(final_off.sram_save_count, 1);
        assert_eq!(final_off.sram_corrupt_count, 0);
        assert_eq!(final_off.ewram, EwramScratch::default());
        assert_eq!(accent_off, HISTORY_ACCENTS[h]);
        assert_eq!(
            psg_off,
            (HISTORY_AUDIO[h].freq_reg, HISTORY_AUDIO[h].env_reg)
        );
        assert!(vm_off.bus.sram_byte_writes >= 16);
        assert!(vm_off.bus.sram_byte_reads >= 16);

        // --- 2. Model-ON (VBlank-sliced native ARM7TDMI look-back) run ---
        let mut vm_on = ArmMachine::boot(&rom, None);
        let mut ref_on = LowWaterState::default();
        let mut pad_on = 0u16;
        let _ = tap(&mut vm_on, &mut ref_on, &mut pad_on, 0);

        let script_on = history_script(h, true);
        let mut observed_ml_class = 0u32;
        let mut observed_ml_score = 0i32;
        for (idx, &keys) in script_on.iter().enumerate() {
            let (st, _) = tap_with_release(&mut vm_on, &mut ref_on, &mut pad_on, keys);
            // Right before Ending commit + Save/Reopen, confirm native ARM7TDMI MLOK committed.
            if idx + 2 == script_on.len() {
                assert_eq!(st.lb_status, LB_STATUS_MLOK, "H{h} should commit MLOK");
                assert!(st.lb_class >= 1 && st.lb_class <= 3);
                assert_eq!(st.ewram.valid_flag, 2);
                observed_ml_class = st.lb_class;
                observed_ml_score = st.lb_score;
            }
        }
        let final_on = vm_on.read_state();
        let village_on = vm_on.snapshot_bg0_viewport();
        let accent_on = vm_on.snapshot_accent_palette();
        let psg_on = vm_on.snapshot_psg_regs();

        // Core invariance: model-off == model-on across canonical state, digest, village art, palette, audio!
        assert_eq!(
            final_off.canonical_snapshot(),
            final_on.canonical_snapshot(),
            "H{h} canonical state diverged between model-off and model-on"
        );
        assert_eq!(village_off, village_on, "H{h} return-village BG0 diverged");
        assert_eq!(
            accent_off, accent_on,
            "H{h} return-village palette diverged"
        );
        assert_eq!(psg_off, psg_on, "H{h} PSG audio motif diverged");
        assert_eq!(
            final_on.ewram,
            EwramScratch::default(),
            "H{h} ephemeral EWRAM scratch leaked past Save & Reopen"
        );
        assert_eq!(final_on.lb_status, LB_STATUS_AUTH);
        assert_eq!(final_on.lb_class, 0);

        // --- 3. True cold-boot power-cycle recovery from 8-bit Cart SRAM LW01 ---
        let saved_sram = vm_on.bus.read_sram_raw();
        let mut vm_reboot = ArmMachine::boot(&rom, Some(&saved_sram));
        let (reopened, _) = vm_reboot.step_frame(0);
        assert_eq!(reopened.stage, STAGE_ENDING);
        assert_eq!(reopened.history_id, h as u32);
        assert_eq!(reopened.event1_verb, final_on.event1_verb);
        assert_eq!(reopened.promise_gate, final_on.promise_gate);
        assert_eq!(reopened.event2_aid, final_on.event2_aid);
        assert_eq!(reopened.supply, final_on.supply);
        assert_eq!(reopened.delay_cycles, final_on.delay_cycles);
        assert_eq!(reopened.journal_flags, final_on.journal_flags);
        assert_eq!(reopened.ending_reached, 1);
        assert_eq!(reopened.visits, 1);
        assert_eq!(reopened.sram_save_count, 1);
        assert_eq!(reopened.sram_corrupt_count, 0);
        assert_eq!(reopened.ewram, EwramScratch::default());
        assert_eq!(vm_reboot.snapshot_accent_palette(), HISTORY_ACCENTS[h]);
        assert_eq!(
            vm_reboot.snapshot_psg_regs(),
            (HISTORY_AUDIO[h].freq_reg, HISTORY_AUDIO[h].env_reg)
        );

        // --- 4. Soft chapter reset (Select + Start) invalidates branch & EWRAM cache ---
        let mut ref_reset = final_on;
        let (reset_st, _) = tap_with_release(
            &mut vm_on,
            &mut ref_reset,
            &mut pad_on,
            KEY_SELECT | KEY_START,
        );
        assert_eq!(reset_st.stage, STAGE_ARRIVAL);
        assert_eq!(reset_st.journal_flags, 0);
        assert_eq!(reset_st.ewram, EwramScratch::default());
        assert_eq!(vm_on.snapshot_accent_palette(), ARRIVAL_ACCENT);

        distinct_villages.insert(village_off);
        distinct_accents.insert(accent_off);
        distinct_psg.insert(psg_off);
        distinct_digests.insert(final_off.canonical_digest);

        println!(
            "RECEIPT H{h}: digest={:#06x} motif={} ml_class={} ml_score={} instrs_off={} instrs_on={} stack_hw={}B peak_vblank={}B",
            final_off.canonical_digest,
            final_off.audio_motif_id,
            observed_ml_class,
            observed_ml_score,
            vm_off.total_instrs,
            vm_on.total_instrs,
            vm_on.stack_high_water_bytes(),
            final_on.peak_vblank_bytes,
        );
    }

    assert_eq!(
        distinct_villages.len(),
        4,
        "all 4 histories must show distinct return villages"
    );
    assert_eq!(
        distinct_accents.len(),
        4,
        "all 4 histories must use distinct village palettes"
    );
    assert_eq!(
        distinct_psg.len(),
        4,
        "all 4 histories must play distinct PSG village motifs"
    );
    assert_eq!(
        distinct_digests.len(),
        4,
        "all 4 histories must produce distinct canonical digests"
    );
}

#[test]
fn arm_scheduling_idle_vs_vblank_slices_cancel_resume_abstain_and_late_fallback() {
    let rom = load_lowwater_rom();
    let mut vm = ArmMachine::boot(&rom, None);
    let mut reference = LowWaterState::default();
    let mut prev_pad = 0u16;

    // Idle VBlank instruction baseline.
    let (_, idle_instrs) = tap(&mut vm, &mut reference, &mut prev_pad, 0);

    // 1. Toggle model ON before Stage 4 -> R must honestly abstain (ABST) with zero EWRAM leak.
    let _ = tap_with_release(&mut vm, &mut reference, &mut prev_pad, KEY_SELECT);
    let (abst, _) = tap_with_release(&mut vm, &mut reference, &mut prev_pad, KEY_R);
    assert_eq!(abst.lb_status, LB_STATUS_ABST);
    assert_eq!(abst.lb_class, 0);
    assert_eq!(abst.ewram, EwramScratch::default());

    // Advance to Stage 4 (H0: Brace -> Ferry -> Reserve).
    for &k in &[KEY_A, KEY_A, KEY_A] {
        let _ = tap_with_release(&mut vm, &mut reference, &mut prev_pad, k);
    }
    let stage4 = vm.read_state();
    assert_eq!(stage4.stage, STAGE_RETURN_VILLAGE);
    let canonical_before = stage4.canonical_snapshot();

    // 2. VBlank-sliced look-back: start on R (step 0 -> 1), browse journal (L) mid-inference,
    //    then cancel mid-flight with simultaneous A+B -> zero leak and canonical state intact!
    let (s1, vblank_slice0_instrs) = tap(&mut vm, &mut reference, &mut prev_pad, KEY_R);
    assert_eq!(s1.lb_status, LB_STATUS_STEP);
    assert_eq!(s1.lb_step, 1);
    assert!(s1.lb_active);
    let (s2, vblank_slice1_instrs) = tap(&mut vm, &mut reference, &mut prev_pad, KEY_L);
    assert_eq!(
        s2.journal_cursor, 1,
        "journal L must stay responsive during active look-back"
    );
    assert_eq!(s2.lb_step, 2);
    assert!(s2.lb_active);

    // Simultaneous A+B must prioritize B cancel and MUST NOT commit Ending (stage stays 4)!
    let (canc, _) = tap(&mut vm, &mut reference, &mut prev_pad, KEY_A | KEY_B);
    assert_eq!(canc.stage, STAGE_RETURN_VILLAGE);
    assert_eq!(canc.lb_status, LB_STATUS_CANC);
    assert_eq!(canc.lb_step, 0);
    assert_eq!(canc.lb_class, 0);
    assert!(!canc.lb_active);
    assert_eq!(canc.ewram, EwramScratch::default());
    assert_eq!(canc.canonical_snapshot(), canonical_before);
    let _ = tap(&mut vm, &mut reference, &mut prev_pad, 0);

    // 3. Clean resume with R -> completes in 3 VBlank slices (MLOK).
    let (r0, _) = tap(&mut vm, &mut reference, &mut prev_pad, KEY_R);
    assert_eq!(r0.lb_step, 1);
    let (r1, _) = tap(&mut vm, &mut reference, &mut prev_pad, 0);
    assert_eq!(r1.lb_step, 2);
    let (r2, vblank_slice2_instrs) = tap(&mut vm, &mut reference, &mut prev_pad, 0);
    assert_eq!(r2.lb_status, LB_STATUS_MLOK);
    assert_eq!(r2.lb_class, 1);
    let sliced_class = r2.lb_class;
    let sliced_score = r2.lb_score;

    // 4. Deterministic late / budget-exceeded abort (B+R) -> instant LATE authored fallback.
    let (late, _) = tap_with_release(&mut vm, &mut reference, &mut prev_pad, KEY_B | KEY_R);
    assert_eq!(late.lb_status, LB_STATUS_LATE);
    assert_eq!(late.lb_class, 0);
    assert_eq!(late.ewram, EwramScratch::default());
    assert_eq!(late.canonical_snapshot(), canonical_before);

    // 5. Switch to Idle-burst scheduling (Down in Stage 4) and compare instruction peak.
    let (sw, _) = tap_with_release(&mut vm, &mut reference, &mut prev_pad, KEY_DOWN);
    assert_eq!(sw.lb_sched_mode, LB_SCHED_IDLE_BURST);
    let (burst, idle_burst_instrs) = tap(&mut vm, &mut reference, &mut prev_pad, KEY_R);
    assert_eq!(burst.lb_status, LB_STATUS_MLOK);
    assert_eq!(burst.lb_class, sliced_class);
    assert_eq!(burst.lb_score, sliced_score);
    let _ = tap(&mut vm, &mut reference, &mut prev_pad, 0);

    // Switch back to VBlank-sliced, toggle model OFF, measure instant authored R.
    let _ = tap_with_release(&mut vm, &mut reference, &mut prev_pad, KEY_DOWN);
    assert_eq!(vm.read_state().lb_sched_mode, LB_SCHED_VBLANK_SLICED);
    let _ = tap_with_release(&mut vm, &mut reference, &mut prev_pad, KEY_SELECT);
    let (auth, authored_r_instrs) = tap(&mut vm, &mut reference, &mut prev_pad, KEY_R);
    assert_eq!(auth.lb_status, LB_STATUS_AUTH);
    assert_eq!(auth.ewram, EwramScratch::default());

    let max_vblank_slice_instrs = vblank_slice0_instrs
        .max(vblank_slice1_instrs)
        .max(vblank_slice2_instrs);
    assert!(
        max_vblank_slice_instrs < idle_burst_instrs,
        "VBlank-sliced peak ({max_vblank_slice_instrs}) should be strictly below Idle-burst ({idle_burst_instrs})"
    );
    assert!(idle_instrs < authored_r_instrs);

    // Seed cycling (Up in Stage 4) clears stale look-back cleanly.
    let (seeded, _) = tap_with_release(&mut vm, &mut reference, &mut prev_pad, KEY_UP);
    assert_eq!(seeded.lb_seed, 1);

    println!(
        "SCHEDULING RECEIPT: idle={idle_instrs} instrs | authored_R={authored_r_instrs} instrs | vblank_slices=[{vblank_slice0_instrs}, {vblank_slice1_instrs}, {vblank_slice2_instrs}] (peak {max_vblank_slice_instrs}) | idle_burst={idle_burst_instrs} instrs"
    );
}

#[test]
fn native_mode0_captures_match_arm_replay_and_catch_single_pixel_drift() {
    let rom = load_lowwater_rom();
    let mut vm = ArmMachine::boot(&rom, None);
    let mut reference = LowWaterState::default();
    let mut prev_pad = 0u16;

    // Capture 1: Stage 0 tactical crossing board + Pocket Field Journal + Tokens4 family mark.
    let _ = tap(&mut vm, &mut reference, &mut prev_pad, 0);
    // Verify Tokens4 3-tile family mark present on BG2 row 12 cols 23..25.
    assert_eq!(vm.bus.mem.r16(VRAM_BG2_MAP + (12 * 32 + 23) * 2), 21);
    assert_eq!(vm.bus.mem.r16(VRAM_BG2_MAP + (12 * 32 + 24) * 2), 22);
    assert_eq!(vm.bus.mem.r16(VRAM_BG2_MAP + (12 * 32 + 25) * 2), 23);
    let crossing_pixels = vm.render_mode0_pixels();
    let crossing_svg = encode_native_svg(
        "Low Water GBA, tactical crossing ARM Mode 0 replay",
        &crossing_pixels,
    );

    // Capture 2: Stage 4 return-village H0 (Ferry + Reserve) with completed native look-back.
    let script = history_script(0, true);
    for &k in &script[..script.len() - 2] {
        let _ = tap_with_release(&mut vm, &mut reference, &mut prev_pad, k);
    }
    assert_eq!(vm.read_state().stage, STAGE_RETURN_VILLAGE);
    assert_eq!(vm.read_state().lb_status, LB_STATUS_MLOK);
    let return_pixels = vm.render_mode0_pixels();
    assert_ne!(
        crossing_pixels, return_pixels,
        "crossing and return-village frames must differ"
    );
    let return_svg = encode_native_svg(
        "Low Water GBA, H0 return village ARM Mode 0 replay",
        &return_pixels,
    );

    let captures = [
        (
            "docs/captures/lowwater_crossing.svg",
            &crossing_svg,
            &crossing_pixels,
        ),
        (
            "docs/captures/lowwater_return_h0.svg",
            &return_svg,
            &return_pixels,
        ),
    ];

    let refresh = std::env::var_os("LOWWATER_REFRESH").is_some();
    for (path_str, expected_svg, expected_pixels) in captures {
        let path = Path::new(path_str);
        if refresh {
            std::fs::write(path, expected_svg).unwrap();
        }
        let saved = std::fs::read_to_string(path).unwrap_or_else(|e| {
            panic!("missing capture {path_str} (run with LOWWATER_REFRESH=1): {e}")
        });
        assert_eq!(
            saved, *expected_svg,
            "saved SVG {path_str} drifted from ARM replay"
        );
        assert_eq!(decode_native_svg(&saved), *expected_pixels);

        // Single-pixel negative control must fail readback parity.
        let mut mutated = (*expected_pixels).clone();
        mutated[0] ^= 0x001f;
        assert_ne!(decode_native_svg(&saved), mutated);
    }
}

#[test]
fn planted_negative_controls_fail_closed_on_arm7tdmi() {
    let clean_rom = load_lowwater_rom();

    // --- Negative Control 1: Planted canonical state corruption during native look-back commit ---
    // Patch unique `mov r0, #2; str r0, [r5, #0x4c]` in `lb_finish` to overwrite `supply` (+0x20).
    let mut bad_corrupt = clean_rom.clone();
    let off1 = find_word_pair(&bad_corrupt, 0xe3a0_0002, 0xe585_004c);
    bad_corrupt[off1 + 4..off1 + 8].copy_from_slice(&0xe585_0020u32.to_le_bytes());

    let mut vm1 = ArmMachine::boot(&bad_corrupt, None);
    let mut ref1 = LowWaterState::default();
    let mut pad1 = 0u16;
    let _ = tap(&mut vm1, &mut ref1, &mut pad1, 0);
    let script = history_script(0, true);
    for &k in &script[..script.len() - 2] {
        if k != 0 && (pad1 & k) != 0 {
            let _ = vm1.step_frame(0);
            ref1.tick(0);
            pad1 = 0;
        }
        let _ = vm1.step_frame(k);
        let edges = k & !pad1;
        pad1 = k;
        ref1.tick(edges);
        if k != 0 {
            let _ = vm1.step_frame(0);
            ref1.tick(0);
            pad1 = 0;
        }
    }
    let st1 = vm1.read_state();
    assert_ne!(
        st1.supply, ref1.supply,
        "negative control 1 failed to corrupt supply"
    );
    assert_ne!(
        st1.canonical_snapshot(),
        ref1.canonical_snapshot(),
        "negative control 1 must be caught by canonical snapshot parity"
    );

    // --- Negative Control 2: Planted stale look-back leak after B cancel ---
    // Patch `bl clear_lookback` after `mov r0, #5` (LB_STATUS_CANC) in `cmd_cancel` to NOP.
    let mut bad_cancel = clean_rom.clone();
    let off2 = find_bl_after_imm(&bad_cancel, 0xe3a0_0005);
    bad_cancel[off2..off2 + 4].copy_from_slice(&0xe1a0_0000u32.to_le_bytes());

    let mut vm2 = ArmMachine::boot(&bad_cancel, None);
    let _ = vm2.step_frame(0);
    for &k in &script[..script.len() - 2] {
        let _ = vm2.step_frame(k);
        if k != 0 {
            let _ = vm2.step_frame(0);
        }
    }
    let (leaked_cancel, _) = vm2.step_frame(KEY_B);
    assert_ne!(
        leaked_cancel.lb_class, 0,
        "negative control 2 must leak stale lb_class after B cancel"
    );
    assert_ne!(
        leaked_cancel.ewram,
        EwramScratch::default(),
        "negative control 2 must leak EWRAM scratch after B cancel"
    );

    // --- Negative Control 3: Planted ephemeral look-back leak across Start Save & Reopen ---
    // In `cmd_save_reopen`, locate the unique `bl save_sram; mov r0, #0; bl clear_lookback` sequence.
    let mut bad_save = clean_rom.clone();
    let mut save_patch_off = None;
    for off in (0..bad_save.len().saturating_sub(12)).step_by(4) {
        let w0 = u32::from_le_bytes(bad_save[off..off + 4].try_into().unwrap());
        let w1 = u32::from_le_bytes(bad_save[off + 4..off + 8].try_into().unwrap());
        let w2 = u32::from_le_bytes(bad_save[off + 8..off + 12].try_into().unwrap());
        let w3 = u32::from_le_bytes(bad_save[off + 12..off + 16].try_into().unwrap());
        if (w0 >> 24) == 0xeb && w1 == 0xe3a0_0000 && (w2 >> 24) == 0xeb && (w3 >> 24) == 0xeb {
            assert!(save_patch_off.is_none(), "ambiguous save_reopen patch site");
            save_patch_off = Some(off + 8);
        }
    }
    let off3 = save_patch_off.expect("could not locate cmd_save_reopen clear_lookback call");
    bad_save[off3..off3 + 4].copy_from_slice(&0xe1a0_0000u32.to_le_bytes());

    let mut vm3 = ArmMachine::boot(&bad_save, None);
    let _ = vm3.step_frame(0);
    for &k in &script {
        let _ = vm3.step_frame(k);
        if k != 0 {
            let _ = vm3.step_frame(0);
        }
    }
    let leaked_save = vm3.read_state();
    assert_ne!(
        leaked_save.ewram,
        EwramScratch::default(),
        "negative control 3 must leak ephemeral EWRAM across Save & Reopen"
    );

    // --- Negative Control 4: Corrupted 8-bit Cart SRAM LW01 CRC-16 on cold power-on ---
    let mut valid_vm = ArmMachine::boot(&clean_rom, None);
    let mut valid_ref = LowWaterState::default();
    let mut valid_pad = 0u16;
    let _ = tap(&mut valid_vm, &mut valid_ref, &mut valid_pad, 0);
    for &k in &history_script(2, false) {
        let _ = tap_with_release(&mut valid_vm, &mut valid_ref, &mut valid_pad, k);
    }
    let mut corrupt_sram = valid_vm.bus.read_sram_raw();
    corrupt_sram[9] ^= 0x01; // Flip 1 bit in saved `supply` without updating CRC-16.

    let mut vm4 = ArmMachine::boot(&clean_rom, Some(&corrupt_sram));
    let (boot4, _) = vm4.step_frame(0);
    assert_eq!(
        boot4.sram_corrupt_count, 1,
        "ARM7TDMI CRC-16 must reject corrupted Cart SRAM"
    );
    assert_eq!(
        boot4.sram_save_count, 0,
        "corrupted Cart SRAM must not load"
    );
    assert_eq!(
        boot4.stage, STAGE_ARRIVAL,
        "corrupted Cart SRAM must fall back to clean arrival"
    );
    assert_eq!(
        boot4.supply, 5,
        "corrupted Cart SRAM must not taint IWRAM supply"
    );
}
