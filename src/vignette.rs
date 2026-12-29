//! Optional ferry-radio vignette reference, GBA audiovisual/memory budget,
//! equal-budget comparison, and GBATEK Mode 3 vs Mode 0 BLDCNT/WIN0 analysis (#6).
//!
//! Pure Rust standard library only. CPU-level replay with `armv4t_emu` proves
//! ARM7TDMI instruction parity; real-time mGBA audio, VBlank deadlines, and
//! physical handheld verification remain separate gates.

use crate::rom::{EWRAM_BYTES, IWRAM_BYTES, MODE3_VRAM_BYTES, MemoryBudget, VRAM_BYTES};
use crate::{Harbor, Signal};

pub const VIGNETTE_IWRAM_STATE_BYTES: u64 = 48;
pub const VIGNETTE_CEL_COUNT: usize = 8;
pub const VIGNETTE_CEL_TABLE_BYTES: u64 = 64;
pub const VIGNETTE_REPLY_TARGET_STEPS: u32 = 8;

/// 8 pairwise-distinct changing-region cels matching `cel_table` in `asm/vignette.s`.
pub const CEL_TABLE: [(u16, u16, u16, u16); VIGNETTE_CEL_COUNT] = [
    (92, 130, 0x4677, 0x5fff),
    (96, 126, 0x4eb9, 0x7fff),
    (100, 122, 0x56fb, 0x7fe0),
    (104, 118, 0x4eb9, 0x5fff),
    (108, 114, 0x4677, 0x2082),
    (104, 118, 0x3e35, 0x2082),
    (100, 122, 0x4677, 0x4677),
    (96, 126, 0x4eb9, 0x5fff),
];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ReplyPhase {
    #[default]
    Idle = 0,
    Pending = 1,
    Ready = 2,
}

/// Exact Rust reference twin of `asm/vignette.s` (#6).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct VignetteState {
    pub harbor: Harbor,
    pub frame_count: u32,
    pub cel_index: u32,
    pub reply_phase: ReplyPhase,
    pub reply_steps: u32,
    pub reply_acc: u16,
    pub reply_fact_tag: u32,
    pub cancel_count: u32,
}

impl VignetteState {
    pub fn fact_tag(&self) -> u32 {
        u32::from(self.harbor.east)
            | (u32::from(self.harbor.flood) << 1)
            | (u32::from(self.harbor.boat_east) << 2)
    }

    fn abort_reply(&mut self) {
        if self.reply_phase != ReplyPhase::Idle {
            self.cancel_count += 1;
        }
        self.reply_phase = ReplyPhase::Idle;
        self.reply_steps = 0;
        self.reply_acc = 0;
        self.reply_fact_tag = 0;
    }

    /// Apply one frame of keypad edge input matching `dispatch` in `asm/vignette.s`.
    pub fn dispatch(&mut self, edges: u8) {
        let edges = edges & 0x37;
        if edges == 0 {
            return;
        }
        if edges & 4 != 0 {
            self.harbor.flood = !self.harbor.flood;
            self.harbor.signal = Signal::Idle;
            self.abort_reply();
        } else if edges & 2 != 0 {
            self.harbor.signal = Signal::Idle;
            self.abort_reply();
        } else if edges & 32 != 0 {
            self.harbor.east = false;
            self.harbor.signal = Signal::Idle;
            self.abort_reply();
        } else if edges & 16 != 0 {
            self.harbor.east = true;
            self.harbor.signal = Signal::Idle;
            self.abort_reply();
        } else if edges & 1 != 0 {
            if self.harbor.east != self.harbor.flood {
                self.harbor.signal = Signal::Refused;
                self.abort_reply();
                return;
            }
            if self.harbor.signal == Signal::Preview {
                self.harbor.boat_east = self.harbor.east;
                self.harbor.signal = Signal::Idle;
                self.abort_reply();
                return;
            }
            self.harbor.signal = Signal::Preview;
            self.reply_phase = ReplyPhase::Pending;
            self.reply_steps = 0;
            let tag = self.fact_tag();
            self.reply_fact_tag = tag;
            self.reply_acc = (0x5a21u32 ^ tag.wrapping_mul(0x0137)) as u16;
        }
    }

    /// Advance the bounded integer radio reply by at most 1 step per frame.
    pub fn step_reply(&mut self) {
        if self.harbor.signal != Signal::Preview || self.reply_phase != ReplyPhase::Pending {
            return;
        }
        if self.reply_steps >= VIGNETTE_REPLY_TARGET_STEPS {
            self.reply_phase = ReplyPhase::Ready;
            return;
        }
        let s = self.reply_steps;
        let acc = u32::from(self.reply_acc);
        let next = (acc
            .wrapping_mul(29)
            .wrapping_add(s.wrapping_mul(17))
            .wrapping_add(self.reply_fact_tag.wrapping_mul(13))
            .wrapping_add(0x0105))
            ^ (acc >> 3);
        self.reply_acc = (next & 0xffff) as u16;
        self.reply_steps += 1;
        if self.reply_steps >= VIGNETTE_REPLY_TARGET_STEPS {
            self.reply_phase = ReplyPhase::Ready;
        }
    }

    /// Run one full VBlank tick: dispatch input edges, step bounded reply, advance cel.
    pub fn tick(&mut self, edges: u8) {
        self.dispatch(edges);
        self.step_reply();
        self.frame_count += 1;
        self.cel_index = self.frame_count & 7;
    }
}

/// Separate audiovisual, model, and memory budget accounting on stock GBA (#6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudiovisualBudget {
    pub label: &'static str,
    pub vram_bytes: u64,
    pub iwram_state_bytes: u64,
    pub iwram_stack_bytes: u64,
    pub iwram_hot_kernel_bytes: u64,
    pub ewram_audio_fifo_bytes: u64,
    pub ewram_model_state_bytes: u64,
    pub rom_asset_bytes: u64,
    pub vblank_vram_write_bytes: u64,
    pub audio_fifo_dma_bytes_per_frame: u64,
    pub uses_hardware_blend: bool,
    pub hud_window_protected: bool,
}

impl AudiovisualBudget {
    pub fn memory_budget(&self) -> MemoryBudget {
        MemoryBudget {
            iwram: self.iwram_state_bytes + self.iwram_stack_bytes + self.iwram_hot_kernel_bytes,
            ewram: self.ewram_audio_fifo_bytes + self.ewram_model_state_bytes,
            vram: self.vram_bytes,
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        self.memory_budget().remaining()?;
        // GBATEK VBlank is 68 scanlines * 1,232 cycles = 83,776 cycles (~16 KiB DMA ceiling).
        if self.vblank_vram_write_bytes > 16 * 1024 {
            return Err("VBlank VRAM transfer exceeds conservative 16 KiB GBA VBlank budget");
        }
        Ok(())
    }
}

/// Compare the three GBA rendering/compositing profiles from #6 and its Dec 27 comment:
/// 1. Mode 3 baked changing-region vignette (implemented in `asm/vignette.s`),
/// 2. Mode 3 equal-count prepacked independent full frames (negative size comparator),
/// 3. Future Mode 0 tiled + water/cel layer with restricted `BLDCNT`/`BLDALPHA` and `WIN0` HUD protection.
pub fn compare_gba_profiles() -> [AudiovisualBudget; 3] {
    [
        AudiovisualBudget {
            label: "mode3-changing-region-vignette",
            vram_bytes: MODE3_VRAM_BYTES,
            iwram_state_bytes: VIGNETTE_IWRAM_STATE_BYTES,
            iwram_stack_bytes: 512,
            iwram_hot_kernel_bytes: 4096,
            // 13,379 Hz 8-bit signed Direct Sound A/B double buffer (224 B/frame x 2 x 2 ch = 896 B,
            // plus 16 KiB PCM motif ring in EWRAM)
            ewram_audio_fifo_bytes: 16 * 1024 + 896,
            // Compact recurrent state + working activations in EWRAM (leaves >200 KiB free)
            ewram_model_state_bytes: 32 * 1024,
            rom_asset_bytes: VIGNETTE_CEL_TABLE_BYTES,
            // Clear + redraw 3 small regions: (64*2 + 64*2 + 4*4 + 16*2 + 14*2 + 4*4) * 2 B = 696 B/frame
            vblank_vram_write_bytes: 696,
            audio_fifo_dma_bytes_per_frame: 224,
            uses_hardware_blend: false,
            hud_window_protected: true,
        },
        AudiovisualBudget {
            label: "mode3-8-prepacked-full-frames",
            vram_bytes: MODE3_VRAM_BYTES,
            iwram_state_bytes: VIGNETTE_IWRAM_STATE_BYTES,
            iwram_stack_bytes: 512,
            iwram_hot_kernel_bytes: 4096,
            ewram_audio_fifo_bytes: 16 * 1024 + 896,
            ewram_model_state_bytes: 32 * 1024,
            rom_asset_bytes: MODE3_VRAM_BYTES * VIGNETTE_CEL_COUNT as u64,
            vblank_vram_write_bytes: MODE3_VRAM_BYTES,
            audio_fifo_dma_bytes_per_frame: 224,
            uses_hardware_blend: false,
            hud_window_protected: false,
        },
        AudiovisualBudget {
            label: "mode0-tiled-bldcnt-win0-candidate",
            // 256 4bpp shared tiles (8,192 B) + 3 screenblocks (BG0 HUD, BG1 harbor, BG2 water/cel = 6,144 B)
            // + 64 OBJ tiles (2,048 B) = 16,384 B VRAM (frees 60,416 B vs Mode 3!)
            vram_bytes: 16_384,
            iwram_state_bytes: VIGNETTE_IWRAM_STATE_BYTES + 16,
            iwram_stack_bytes: 512,
            iwram_hot_kernel_bytes: 4096,
            ewram_audio_fifo_bytes: 16 * 1024 + 896,
            ewram_model_state_bytes: 32 * 1024,
            // 256 shared tiles + 8 small water/cel map deltas (8 * 64 B = 512 B)
            rom_asset_bytes: 8_192 + 512,
            // BG2 map delta + OAM update = 384 B/frame
            vblank_vram_write_bytes: 384,
            audio_fifo_dma_bytes_per_frame: 224,
            uses_hardware_blend: true,
            hud_window_protected: true,
        },
    ]
}

/// Convert GBA RGB555 (0bbbbbgggggrrrrr) to integer relative luminance proxy in 0..=31000
/// (0.299*R + 0.587*G + 0.114*B scaled by 1000) for non-backlit LCD legibility checks.
pub fn rgb555_luma_milli(c: u16) -> u32 {
    let r = u32::from(c & 0x1f);
    let g = u32::from((c >> 5) & 0x1f);
    let b = u32::from((c >> 10) & 0x1f);
    299 * r + 587 * g + 114 * b
}

/// Check that every critical HUD/berth/focus/boat color maintains readable luminance
/// separation against the harbor water field (0x3903) and night sky (0x2082) on a
/// non-backlit GBA LCD (Dec 27 issue #6 comment).
pub fn hud_contrast_checks() -> [(&'static str, u16, u16, u32); 5] {
    let water = 0x3903u16;
    let sky = 0x2082u16;
    let pairs = [
        ("focus-white-vs-water", 0x7fff, water),
        ("safe-green-vs-water", 0x03e0, water),
        ("preview-yellow-vs-sky", 0x03ff, sky),
        ("refused-red-vs-sky", 0x001f, sky),
        ("boat-hull-vs-water", 0x7fff, water),
    ];
    pairs.map(|(name, fg, bg)| {
        let diff = rgb555_luma_milli(fg).abs_diff(rgb555_luma_milli(bg));
        (name, fg, bg, diff)
    })
}

/// Format a deterministic summary report for `ferry vignette`.
pub fn format_report() -> Result<String, &'static str> {
    let profiles = compare_gba_profiles();
    profiles[0].validate()?;
    profiles[2].validate()?;
    let contrasts = hud_contrast_checks();
    let mut out = String::new();
    out.push_str("GBA Ferry-Radio Vignette (#6) | static budget & contrast analysis\n");
    out.push_str(&format!(
        "Stock limits: IWRAM {} B | EWRAM {} B | VRAM {} B\n",
        IWRAM_BYTES, EWRAM_BYTES, VRAM_BYTES
    ));
    for p in profiles {
        let m = p.memory_budget();
        let fit = if p.validate().is_ok() {
            "fits"
        } else {
            "exceeds-vblank"
        };
        out.push_str(&format!(
            "- {}: ROM assets {} B | VBlank write {} B | audio FIFO {} B/f | IWRAM {} B | EWRAM {} B | VRAM {} B | blend={} win0_hud={} [{}]\n",
            p.label,
            p.rom_asset_bytes,
            p.vblank_vram_write_bytes,
            p.audio_fifo_dma_bytes_per_frame,
            m.iwram,
            m.ewram,
            m.vram,
            p.uses_hardware_blend,
            p.hud_window_protected,
            fit,
        ));
    }
    for (name, fg, bg, diff) in contrasts {
        out.push_str(&format!(
            "  contrast {name}: fg={fg:#06x} bg={bg:#06x} delta_luma={diff}\n"
        ));
    }
    Ok(out)
}
