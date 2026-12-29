//! Optional Low Water GBA baked-camera tide survey reference, Mode 0 vs static/Mode 3
//! budget comparison, and non-backlit RGB555 contrast checks (#5).
//!
//! Pure Rust standard library only. CPU-level replay with `armv4t_emu` verifies
//! ARM7TDMI instruction parity, Mode 0 tile/map VRAM layout, and VBlank write
//! counts; real-time mGBA audio playback and physical handheld checks remain
//! separate gates.

use crate::rom::{EWRAM_BYTES, IWRAM_BYTES, MODE3_VRAM_BYTES, MemoryBudget, VRAM_BYTES};
use crate::vignette::rgb555_luma_milli;

pub const SURVEY_IWRAM_STATE_BYTES: u64 = 64;
pub const SURVEY_TILE_COUNT: u64 = 24;
pub const SURVEY_TILE_DICT_BYTES: u64 = SURVEY_TILE_COUNT * 32; // 768 B (4bpp)
pub const SURVEY_VIEW_COUNT: u64 = 8;
pub const SURVEY_VIEW_COLS: usize = 16;
pub const SURVEY_VIEW_ROWS: usize = 10;
pub const SURVEY_VIEW_MAP_BYTES: u64 = (SURVEY_VIEW_COLS * SURVEY_VIEW_ROWS) as u64; // 160 B
pub const SURVEY_ALL_VIEWS_BYTES: u64 = SURVEY_VIEW_COUNT * SURVEY_VIEW_MAP_BYTES; // 1,280 B
pub const SURVEY_SCENE_ASSET_BYTES: u64 = SURVEY_TILE_DICT_BYTES + SURVEY_ALL_VIEWS_BYTES; // 2,048 B
pub const SURVEY_ACTIVE_VRAM_BYTES: u64 = SURVEY_TILE_DICT_BYTES + 3 * 2048; // 6,912 B
pub const SURVEY_ALIGNED_VRAM_BYTES: u64 = 16 * 1024 + 3 * 2048; // 22,528 B (charblock 0 + 3 screenblocks)
pub const SURVEY_PEAK_VBLANK_WRITE_BYTES: u64 = 320 + 128; // 448 B (BG0 16x10 map + BG2 2 HUD rows)
pub const SURVEY_CLUE_ANGLE: u32 = 3;
pub const SURVEY_FIXED_TIDE: u32 = 1;

pub const KEY_A: u16 = 0x01;
pub const KEY_B: u16 = 0x02;
pub const KEY_SELECT: u16 = 0x04;
pub const KEY_START: u16 = 0x08;
pub const KEY_RIGHT: u16 = 0x10;
pub const KEY_LEFT: u16 = 0x20;
pub const KEY_UP: u16 = 0x40;
pub const KEY_DOWN: u16 = 0x80;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum SurveyMode {
    #[default]
    Outside = 0,
    Orbit = 1,
    Journal = 2,
}

/// Exact Rust reference twin of `asm/survey.s` (#5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurveyState {
    pub mode: SurveyMode,
    pub angle: u32,
    pub tide_level: u32,
    pub landmark_noted: bool,
    pub clue_count: u32,
    pub route_cursor: u32,
    pub chosen_route: u32,
    pub journal_refusals: u32,
    pub leave_count: u32,
    pub trans_frames: u32,
    pub trans_dir: i32,
    pub frame_count: u32,
    pub vblank_write_bytes: u32,
    pub peak_vblank_bytes: u32,
    pub bg0_hofs: u16,
    pub bg1_hofs: u16,
    pub bg2_hofs: u16,
}

impl Default for SurveyState {
    fn default() -> Self {
        Self {
            mode: SurveyMode::Outside,
            angle: 0,
            tide_level: SURVEY_FIXED_TIDE,
            landmark_noted: false,
            clue_count: 0,
            route_cursor: 0,
            chosen_route: 0,
            journal_refusals: 0,
            leave_count: 0,
            trans_frames: 0,
            trans_dir: 0,
            frame_count: 0,
            vblank_write_bytes: 0,
            peak_vblank_bytes: 0,
            bg0_hofs: 0,
            bg1_hofs: 0,
            bg2_hofs: 0,
        }
    }
}

impl SurveyState {
    /// Step one VBlank with active-high rising keypad edges, matching `asm/survey.s`.
    pub fn tick(&mut self, edges: u16) {
        let edges = edges & 0xff;
        let mut dirty = 0u32;

        if edges != 0 {
            if edges & KEY_START != 0 {
                *self = Self::default();
                dirty = 3;
            } else {
                match self.mode {
                    SurveyMode::Outside => {
                        if edges & KEY_A != 0 {
                            self.mode = SurveyMode::Orbit;
                            self.angle = 0;
                            self.trans_frames = 0;
                            self.trans_dir = 0;
                            dirty = 3;
                        }
                    }
                    SurveyMode::Orbit => {
                        if edges & KEY_B != 0 {
                            self.mode = SurveyMode::Outside;
                            self.angle = 0;
                            self.trans_frames = 0;
                            self.trans_dir = 0;
                            self.leave_count += 1;
                            dirty = 3;
                        } else if edges & KEY_SELECT != 0 {
                            self.mode = SurveyMode::Journal;
                            self.trans_frames = 0;
                            self.trans_dir = 0;
                            dirty |= 2;
                        } else if edges & KEY_RIGHT != 0 {
                            self.angle = (self.angle + 1) & 7;
                            self.trans_frames = 2;
                            self.trans_dir = 1;
                            dirty = 3;
                        } else if edges & KEY_LEFT != 0 {
                            self.angle = self.angle.wrapping_sub(1) & 7;
                            self.trans_frames = 2;
                            self.trans_dir = -1;
                            dirty = 3;
                        } else if edges & KEY_A != 0
                            && self.angle == SURVEY_CLUE_ANGLE
                            && !self.landmark_noted
                        {
                            self.landmark_noted = true;
                            self.clue_count = 1;
                            dirty |= 2;
                        }
                    }
                    SurveyMode::Journal => {
                        if edges & (KEY_B | KEY_SELECT) != 0 {
                            self.mode = SurveyMode::Orbit;
                            dirty |= 2;
                        } else if edges & KEY_UP != 0 {
                            if self.chosen_route == 0 {
                                self.route_cursor = if self.route_cursor == 0 {
                                    2
                                } else {
                                    self.route_cursor - 1
                                };
                                dirty |= 2;
                            }
                        } else if edges & KEY_DOWN != 0 {
                            if self.chosen_route == 0 {
                                self.route_cursor = (self.route_cursor + 1) % 3;
                                dirty |= 2;
                            }
                        } else if edges & KEY_A != 0 && self.chosen_route == 0 {
                            if self.landmark_noted {
                                self.chosen_route = self.route_cursor + 1;
                            } else {
                                self.journal_refusals += 1;
                            }
                            dirty |= 2;
                        }
                    }
                }
            }
        }

        // Modest 2-frame horizontal scroll settle on BG0/BG1 while BG2 stays locked at 0.
        if self.trans_frames == 0 {
            self.bg0_hofs = 0;
            self.bg1_hofs = 0;
            self.bg2_hofs = 0;
        } else {
            let mag = (self.trans_frames * 2) as i32;
            self.bg0_hofs = (self.trans_dir * mag).rem_euclid(512) as u16;
            self.bg1_hofs = (self.trans_dir * self.trans_frames as i32).rem_euclid(512) as u16;
            self.bg2_hofs = 0;
            self.trans_frames -= 1;
        }

        let mut writes = 0u32;
        if dirty & 1 != 0 {
            writes += 320;
        }
        if dirty & 2 != 0 {
            writes += 128;
        }
        self.vblank_write_bytes = writes;
        self.peak_vblank_bytes = self.peak_vblank_bytes.max(writes);
        self.frame_count += 1;
    }
}

/// Static GBA memory, ROM asset, and VBlank transfer profile for tide survey comparisons (#5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurveyProfile {
    pub label: &'static str,
    pub rom_asset_bytes: u64,
    pub vram_aligned_bytes: u64,
    pub vram_active_bytes: u64,
    pub iwram_bytes: u64,
    pub ewram_bytes: u64,
    pub vblank_write_bytes: u64,
    pub audio_fifo_dma_bytes_per_frame: u64,
    pub separates_water_and_hud: bool,
    pub supports_angle_occlusion: bool,
}

impl SurveyProfile {
    pub fn memory_budget(&self) -> MemoryBudget {
        MemoryBudget {
            iwram: self.iwram_bytes,
            ewram: self.ewram_bytes,
            vram: self.vram_aligned_bytes,
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        self.memory_budget().remaining()?;
        // Conservative 16 KiB per-VBlank transfer ceiling leaving ample Direct Sound DMA margin.
        if self.vblank_write_bytes > 16 * 1024 {
            return Err("VBlank transfer exceeds 16 KiB conservative GBA VBlank ceiling");
        }
        Ok(())
    }
}

/// Compare the implemented Mode 0 8-view baked tide survey against a static top-down map,
/// unshared Mode 0 view packs, and 8 baked Mode 3 full frames.
pub fn compare_survey_profiles() -> [SurveyProfile; 4] {
    // Common full-game IWRAM/EWRAM reserves: 64 B state + 512 B stack + 4,096 B hot kernel,
    // and 16 KiB + 896 B Direct Sound double buffer + 32 KiB EWRAM working reserve.
    let iwram_total = SURVEY_IWRAM_STATE_BYTES + 512 + 4096;
    let ewram_total = 16 * 1024 + 896 + 32 * 1024;
    [
        SurveyProfile {
            label: "mode0-8view-baked-survey",
            rom_asset_bytes: SURVEY_SCENE_ASSET_BYTES,
            vram_aligned_bytes: SURVEY_ALIGNED_VRAM_BYTES,
            vram_active_bytes: SURVEY_ACTIVE_VRAM_BYTES,
            iwram_bytes: iwram_total,
            ewram_bytes: ewram_total,
            vblank_write_bytes: SURVEY_PEAK_VBLANK_WRITE_BYTES,
            audio_fifo_dma_bytes_per_frame: 224,
            separates_water_and_hud: true,
            supports_angle_occlusion: true,
        },
        SurveyProfile {
            label: "mode0-static-topdown-map",
            rom_asset_bytes: SURVEY_TILE_DICT_BYTES + 30 * 20 * 2,
            vram_aligned_bytes: 16 * 1024 + 2 * 2048,
            vram_active_bytes: SURVEY_TILE_DICT_BYTES + 2 * 2048,
            iwram_bytes: iwram_total,
            ewram_bytes: ewram_total,
            vblank_write_bytes: 128,
            audio_fifo_dma_bytes_per_frame: 224,
            separates_water_and_hud: true,
            supports_angle_occlusion: false,
        },
        SurveyProfile {
            label: "mode0-8view-unshared-packs",
            rom_asset_bytes: SURVEY_VIEW_COUNT * (SURVEY_TILE_DICT_BYTES + SURVEY_VIEW_MAP_BYTES),
            vram_aligned_bytes: SURVEY_ALIGNED_VRAM_BYTES,
            vram_active_bytes: SURVEY_ACTIVE_VRAM_BYTES,
            iwram_bytes: iwram_total,
            ewram_bytes: ewram_total,
            vblank_write_bytes: SURVEY_TILE_DICT_BYTES + 320,
            audio_fifo_dma_bytes_per_frame: 224,
            separates_water_and_hud: true,
            supports_angle_occlusion: true,
        },
        SurveyProfile {
            label: "mode3-8view-baked-frames",
            rom_asset_bytes: SURVEY_VIEW_COUNT * MODE3_VRAM_BYTES,
            vram_aligned_bytes: MODE3_VRAM_BYTES,
            vram_active_bytes: MODE3_VRAM_BYTES,
            iwram_bytes: iwram_total,
            ewram_bytes: ewram_total,
            vblank_write_bytes: MODE3_VRAM_BYTES,
            audio_fifo_dma_bytes_per_frame: 224,
            separates_water_and_hud: false,
            supports_angle_occlusion: true,
        },
    ]
}

/// Non-backlit GBA LCD RGB555 luminance contrast checks for critical survey palette pairs.
pub fn survey_contrast_checks() -> [(&'static str, u16, u16, u32); 6] {
    let water = 0x3903u16;
    let hud_bg = 0x0c42u16;
    let pairs = [
        ("safe-stones-vs-water", 0x03e0, water),
        ("landmark-yellow-vs-water", 0x03ff, water),
        ("iron-railing-vs-stone", 0x1084, 0x5ad6),
        ("fixed-tide-cyan-vs-hud", 0x7fe0, hud_bg),
        ("active-compass-white-vs-hud", 0x7fff, hud_bg),
        ("refused-red-vs-hud", 0x001f, hud_bg),
    ];
    pairs.map(|(name, fg, bg)| {
        let diff = rgb555_luma_milli(fg).abs_diff(rgb555_luma_milli(bg));
        (name, fg, bg, diff)
    })
}

/// Format a deterministic summary report for `ferry survey`.
pub fn format_report() -> Result<String, &'static str> {
    let profiles = compare_survey_profiles();
    profiles[0].validate()?;
    profiles[1].validate()?;
    profiles[2].validate()?;
    let contrasts = survey_contrast_checks();
    let mut out = String::new();
    out.push_str("Low Water GBA Baked-Camera Tide Survey (#5) | static budget & contrast report\n");
    out.push_str(&format!(
        "Stock limits: IWRAM {} B | EWRAM {} B | VRAM {} B\n",
        IWRAM_BYTES, EWRAM_BYTES, VRAM_BYTES
    ));
    for p in profiles {
        let fit = if p.validate().is_ok() {
            "fits"
        } else {
            "exceeds-vblank"
        };
        out.push_str(&format!(
            "- {}: ROM assets {} B | VRAM {} B aligned ({} B active) | VBlank peak {} B/f | audio FIFO {} B/f | IWRAM {} B | EWRAM {} B | sep_layers={} occlusion={} [{}]\n",
            p.label,
            p.rom_asset_bytes,
            p.vram_aligned_bytes,
            p.vram_active_bytes,
            p.vblank_write_bytes,
            p.audio_fifo_dma_bytes_per_frame,
            p.iwram_bytes,
            p.ewram_bytes,
            p.separates_water_and_hud,
            p.supports_angle_occlusion,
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
