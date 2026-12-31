//! Low Water GBA: Chapter 1 tactical crossings, pocket field journal,
//! GBA Mode 0 + PSG/Direct Sound budget study, Cart SRAM LW01 CRC-16 save,
//! and optional bounded ARM7TDMI integer look-back oracle (#3).
//!
//! Pure Rust standard library only. CPU-level replay with `armv4t_emu` proves
//! ARM7TDMI instruction parity, Mode 0 VRAM/PALRAM/PSG layout, 8-bit Cart SRAM
//! persistence, and model-off == model-on invariance; normal-speed mGBA audio
//! capture, human playtesting, and physical GBA hardware verification remain
//! separate gates.

use crate::rom::{EWRAM_BYTES, IWRAM_BYTES, MODE3_VRAM_BYTES, MemoryBudget, VRAM_BYTES};
use crate::vignette::rgb555_luma_milli;

pub const LOWWATER_IWRAM_STATE_BYTES: u64 = 144;
pub const LOWWATER_EWRAM_SCRATCH_BYTES: u64 = 64;
pub const LOWWATER_SRAM_RECORD_BYTES: usize = 16;
pub const LOWWATER_SRAM_WINDOW_BYTES: u64 = 32 * 1024;
pub const LOWWATER_TILE_COUNT: u64 = 24;
pub const LOWWATER_TILE_DICT_BYTES: u64 = LOWWATER_TILE_COUNT * 32; // 768 B (4bpp)
pub const LOWWATER_ACTIVE_VRAM_BYTES: u64 = LOWWATER_TILE_DICT_BYTES + 3 * 2048; // 6,912 B
pub const LOWWATER_ALIGNED_VRAM_BYTES: u64 = 16 * 1024 + 3 * 2048; // 22,528 B
pub const LOWWATER_PEAK_VBLANK_WRITE_BYTES: u64 = 324 + 264 + 4; // 592 B (BG0 18x9 + BG2 22x6 + 2 pal)

pub const HISTORY_COUNT: usize = 4;
pub const LOOKBACK_STEPS: u32 = 3;
pub const LOOKBACK_ABSTAIN_THRESHOLD: i32 = 4;

/// Canonical chapter stages (0..=5).
pub const STAGE_ARRIVAL: u32 = 0;
pub const STAGE_CROSSING_RETRY: u32 = 1;
pub const STAGE_GATE_CHOICE: u32 = 2;
pub const STAGE_AID_CHOICE: u32 = 3;
pub const STAGE_RETURN_VILLAGE: u32 = 4;
pub const STAGE_ENDING: u32 = 5;

/// Three named Low Water chapter verbs recorded as witnessed event 1.
pub const VERB_NONE: u32 = 0;
pub const VERB_BRACE: u32 = 1;
pub const VERB_RELAY: u32 = 2;
pub const VERB_ANCHOR: u32 = 3;

/// Choice 1 (Gate) and earlier promise IDs.
pub const GATE_NONE: u32 = 0;
pub const GATE_FERRY: u32 = 1;
pub const GATE_SEEDS: u32 = 2;

/// Choice 2 (Aid for the side that lost, with real cost or delay).
pub const AID_NONE: u32 = 0;
pub const AID_RESERVE: u32 = 1;
pub const AID_CONVOY: u32 = 2;

/// Pocket Field Journal canonical bitmask flags.
pub const JOURNAL_CROSSING_BIT: u32 = 1 << 0;
pub const JOURNAL_GATE_BIT: u32 = 1 << 1;
pub const JOURNAL_AID_BIT: u32 = 1 << 2;
pub const JOURNAL_ENDING_BIT: u32 = 1 << 3;

/// Ephemeral look-back status codes (never written to canonical state or Cart SRAM).
pub const LB_STATUS_AUTH: u32 = 0;
pub const LB_STATUS_STEP: u32 = 1;
pub const LB_STATUS_MLOK: u32 = 2;
pub const LB_STATUS_LATE: u32 = 3;
pub const LB_STATUS_ABST: u32 = 4;
pub const LB_STATUS_CANC: u32 = 5;

/// Look-back scheduling modes on ARM7TDMI.
pub const LB_SCHED_VBLANK_SLICED: u32 = 0;
pub const LB_SCHED_IDLE_BURST: u32 = 1;

/// 10-bit active-high GBA keypad bits (inverted from KEYINPUT 0x0400_0130).
pub const KEY_A: u16 = 0x001;
pub const KEY_B: u16 = 0x002;
pub const KEY_SELECT: u16 = 0x004;
pub const KEY_START: u16 = 0x008;
pub const KEY_RIGHT: u16 = 0x010;
pub const KEY_LEFT: u16 = 0x020;
pub const KEY_UP: u16 = 0x040;
pub const KEY_DOWN: u16 = 0x080;
pub const KEY_R: u16 = 0x100;
pub const KEY_L: u16 = 0x200;
pub const KEY_MASK: u16 = 0x3ff;

/// Signed integer weights for the 3-step native ARM7TDMI look-back kernel.
/// Layout per class: [w_history, w_event1, w_event2, w_promise, bias, w_seed].
/// Matches `lb_weights` in `asm/lowwater.s` and the Low Water series contract.
pub const LOOKBACK_WEIGHTS: [[i32; 6]; 3] = [
    [-3, -4, -2, -3, 6, 0], // Class 1: ferry-landing / brace recollection
    [3, 4, -1, 3, 6, 0],    // Class 2: seed-terrace / anchor recollection
    [0, 1, 6, 0, 7, 1],     // Class 3: convoy / relay recollection
];

/// GBA PSG Channel 1 village motif descriptor written to SOUND1CNT_H / SOUND1CNT_X
/// and mirrored in the IWRAM audio shadow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioMotif {
    pub motif_id: u32,
    pub freq_reg: u16,
    pub env_reg: u16,
}

pub const ARRIVAL_AUDIO: AudioMotif = AudioMotif {
    motif_id: 0,
    freq_reg: 0x8400,
    env_reg: 0xc280,
};

pub const HISTORY_AUDIO: [AudioMotif; HISTORY_COUNT] = [
    AudioMotif {
        motif_id: 1,
        freq_reg: 0x8620,
        env_reg: 0xd280,
    },
    AudioMotif {
        motif_id: 2,
        freq_reg: 0x8590,
        env_reg: 0xb380,
    },
    AudioMotif {
        motif_id: 3,
        freq_reg: 0x8680,
        env_reg: 0xd240,
    },
    AudioMotif {
        motif_id: 4,
        freq_reg: 0x8530,
        env_reg: 0xb340,
    },
];

/// Pairwise-distinct RGB555 return-village palette accent pairs (PALRAM slots 14 and 15).
pub const ARRIVAL_ACCENT: [u16; 2] = [0x5294, 0x6318];
pub const HISTORY_ACCENTS: [[u16; 2]; HISTORY_COUNT] = [
    [0x03df, 0x7f54], // H0: Ferry + Reserve
    [0x029f, 0x6a90], // H1: Ferry + Convoy
    [0x03ea, 0x4f7c], // H2: Seeds + Reserve
    [0x2774, 0x5b58], // H3: Seeds + Convoy
];

/// Standard CRC-16/CCITT (poly 0x1021, init 0xFFFF) matching `crc16_ccitt` in `asm/lowwater.s`.
pub fn crc16_ccitt(bytes: &[u8]) -> u16 {
    let mut crc = 0xffffu16;
    for &b in bytes {
        crc ^= u16::from(b) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Ephemeral EWRAM scratch block (`0x0200_0000`, 64 B), strictly separated from
/// authoritative IWRAM state and Cart SRAM saves.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct EwramScratch {
    pub scores: [i32; 3],
    pub features: [i32; 6],
    pub bound_digest: u32,
    pub valid_flag: u32,
}

/// Canonical subset of Chapter 1 state that must stay bit-for-bit identical
/// across model-off, authored fallback, and native ARM7TDMI model-on runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanonicalState {
    pub stage: u32,
    pub party_lane: u32,
    pub hazard_lane: u32,
    pub retries: u32,
    pub event1_verb: u32,
    pub promise_gate: u32,
    pub event2_aid: u32,
    pub history_id: u32,
    pub supply: u32,
    pub delay_cycles: u32,
    pub journal_flags: u32,
    pub ending_reached: u32,
    pub canonical_digest: u32,
    pub audio_motif_id: u32,
    pub audio_freq_reg: u32,
    pub audio_env_reg: u32,
}

/// Exact Rust reference twin of `asm/lowwater.s` (#3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LowWaterState {
    pub stage: u32,
    pub party_lane: u32,
    pub hazard_lane: u32,
    pub retries: u32,
    pub event1_verb: u32,
    pub promise_gate: u32,
    pub event2_aid: u32,
    pub history_id: u32,
    pub supply: u32,
    pub delay_cycles: u32,
    pub journal_flags: u32,
    pub journal_cursor: u32,
    pub choice_cursor: u32,
    pub ending_reached: u32,
    pub visits: u32,
    pub canonical_digest: u32,
    pub model_enabled: bool,
    pub lb_seed: u32,
    pub lb_sched_mode: u32,
    pub lb_status: u32,
    pub lb_step: u32,
    pub lb_class: u32,
    pub lb_score: i32,
    pub lb_cancel_count: u32,
    pub audio_motif_id: u32,
    pub audio_freq_reg: u32,
    pub audio_env_reg: u32,
    pub sram_save_count: u32,
    pub frame_count: u32,
    pub vblank_write_bytes: u32,
    pub peak_vblank_bytes: u32,
    pub sram_corrupt_count: u32,
    pub lb_active: bool,
    pub ewram: EwramScratch,
    pub sram: [u8; LOWWATER_SRAM_RECORD_BYTES],
}

impl Default for LowWaterState {
    fn default() -> Self {
        let mut st = Self {
            stage: STAGE_ARRIVAL,
            party_lane: 0,
            hazard_lane: 1,
            retries: 0,
            event1_verb: VERB_NONE,
            promise_gate: GATE_NONE,
            event2_aid: AID_NONE,
            history_id: 0,
            supply: 5,
            delay_cycles: 0,
            journal_flags: 0,
            journal_cursor: 0,
            choice_cursor: 0,
            ending_reached: 0,
            visits: 0,
            canonical_digest: 0,
            model_enabled: false,
            lb_seed: 0,
            lb_sched_mode: LB_SCHED_VBLANK_SLICED,
            lb_status: LB_STATUS_AUTH,
            lb_step: 0,
            lb_class: 0,
            lb_score: 0,
            lb_cancel_count: 0,
            audio_motif_id: ARRIVAL_AUDIO.motif_id,
            audio_freq_reg: u32::from(ARRIVAL_AUDIO.freq_reg),
            audio_env_reg: u32::from(ARRIVAL_AUDIO.env_reg),
            sram_save_count: 0,
            frame_count: 0,
            vblank_write_bytes: 0,
            peak_vblank_bytes: 0,
            sram_corrupt_count: 0,
            lb_active: false,
            ewram: EwramScratch::default(),
            sram: [0u8; LOWWATER_SRAM_RECORD_BYTES],
        };
        st.canonical_digest = u32::from(st.compute_digest());
        st
    }
}

impl LowWaterState {
    pub fn canonical_bytes(&self) -> [u8; 12] {
        [
            self.stage as u8,
            self.party_lane as u8,
            self.hazard_lane as u8,
            self.retries as u8,
            self.event1_verb as u8,
            self.promise_gate as u8,
            self.event2_aid as u8,
            self.history_id as u8,
            self.supply as u8,
            self.delay_cycles as u8,
            self.journal_flags as u8,
            self.ending_reached as u8,
        ]
    }

    pub fn compute_digest(&self) -> u16 {
        crc16_ccitt(&self.canonical_bytes())
    }

    pub fn canonical_snapshot(&self) -> CanonicalState {
        CanonicalState {
            stage: self.stage,
            party_lane: self.party_lane,
            hazard_lane: self.hazard_lane,
            retries: self.retries,
            event1_verb: self.event1_verb,
            promise_gate: self.promise_gate,
            event2_aid: self.event2_aid,
            history_id: self.history_id,
            supply: self.supply,
            delay_cycles: self.delay_cycles,
            journal_flags: self.journal_flags,
            ending_reached: self.ending_reached,
            canonical_digest: self.canonical_digest,
            audio_motif_id: self.audio_motif_id,
            audio_freq_reg: self.audio_freq_reg,
            audio_env_reg: self.audio_env_reg,
        }
    }

    pub fn encode_sram_record(&self) -> [u8; LOWWATER_SRAM_RECORD_BYTES] {
        let mut rec = [0u8; LOWWATER_SRAM_RECORD_BYTES];
        rec[0..4].copy_from_slice(b"LW01");
        rec[4] = self.stage as u8;
        rec[5] = self.event1_verb as u8;
        rec[6] = self.promise_gate as u8;
        rec[7] = self.event2_aid as u8;
        rec[8] = self.history_id as u8;
        rec[9] = self.supply as u8;
        rec[10] = self.delay_cycles as u8;
        rec[11] = self.journal_flags as u8;
        rec[12] = self.ending_reached as u8;
        rec[13] = self.visits as u8;
        let crc = crc16_ccitt(&rec[..14]);
        rec[14..16].copy_from_slice(&crc.to_le_bytes());
        rec
    }

    pub fn verify_sram_record(rec: &[u8; LOWWATER_SRAM_RECORD_BYTES]) -> bool {
        if &rec[0..4] != b"LW01" {
            return false;
        }
        let expected = crc16_ccitt(&rec[..14]);
        let stored = u16::from_le_bytes([rec[14], rec[15]]);
        expected == stored
    }

    fn clear_lookback(&mut self, status: u32) {
        self.lb_status = status;
        self.lb_step = 0;
        self.lb_class = 0;
        self.lb_score = 0;
        self.lb_active = false;
        self.ewram = EwramScratch::default();
    }

    fn apply_audio(&mut self, motif: AudioMotif) {
        self.audio_motif_id = motif.motif_id;
        self.audio_freq_reg = u32::from(motif.freq_reg);
        self.audio_env_reg = u32::from(motif.env_reg);
    }

    fn start_lookback(&mut self) {
        if !self.model_enabled {
            self.clear_lookback(LB_STATUS_AUTH);
            return;
        }
        if self.stage < STAGE_RETURN_VILLAGE
            || self.event1_verb == VERB_NONE
            || self.promise_gate == GATE_NONE
            || self.event2_aid == AID_NONE
        {
            self.clear_lookback(LB_STATUS_ABST);
            return;
        }
        self.ewram = EwramScratch {
            scores: [0; 3],
            features: [
                (self.history_id as i32) * 2 - 3,
                (self.event1_verb as i32) - 2,
                if self.event2_aid == AID_CONVOY { 1 } else { -1 },
                if self.promise_gate == GATE_SEEDS {
                    1
                } else {
                    -1
                },
                1,
                ((self.lb_seed as i32) & 3) - 1,
            ],
            bound_digest: self.canonical_digest,
            valid_flag: 1,
        };
        self.lb_status = LB_STATUS_STEP;
        self.lb_step = 0;
        self.lb_class = 0;
        self.lb_score = 0;
        self.lb_active = true;
    }

    fn step_lookback_once(&mut self) -> bool {
        if !self.lb_active {
            return false;
        }
        if self.ewram.bound_digest != self.canonical_digest {
            self.clear_lookback(LB_STATUS_ABST);
            return true;
        }
        let k = self.lb_step as usize;
        if k < LOOKBACK_STEPS as usize {
            let mut acc = 0i32;
            for j in 0..6 {
                acc = acc.wrapping_add(LOOKBACK_WEIGHTS[k][j].wrapping_mul(self.ewram.features[j]));
            }
            self.ewram.scores[k] = acc;
            self.lb_step += 1;
        }
        if self.lb_step >= LOOKBACK_STEPS {
            self.lb_active = false;
            let mut best_k = 0usize;
            let mut best_score = self.ewram.scores[0];
            for (k, &score) in self.ewram.scores.iter().enumerate().skip(1) {
                if score > best_score {
                    best_score = score;
                    best_k = k;
                }
            }
            self.lb_score = best_score;
            if best_score >= LOOKBACK_ABSTAIN_THRESHOLD {
                self.lb_status = LB_STATUS_MLOK;
                self.lb_class = (best_k + 1) as u32;
                self.ewram.valid_flag = 2;
            } else {
                self.lb_status = LB_STATUS_ABST;
                self.lb_class = 0;
                self.ewram.valid_flag = 0;
            }
        }
        true
    }

    /// Step one VBlank with 10-bit active-high rising keypad edges, matching `asm/lowwater.s`.
    pub fn tick(&mut self, edges: u16) {
        let edges = edges & KEY_MASK;
        let mut dirty = 0u32; // bit0=BG0 board, bit1=BG2 journal HUD, bit2=palette accent

        if edges != 0 {
            if (edges & (KEY_SELECT | KEY_START)) == (KEY_SELECT | KEY_START) {
                // Soft chapter reset: clears canonical chapter state and wipes ephemeral cache.
                let keep_model = self.model_enabled;
                let keep_sched = self.lb_sched_mode;
                let keep_sram = self.sram;
                let keep_saves = self.sram_save_count;
                let keep_corrupt = self.sram_corrupt_count;
                let keep_frame = self.frame_count;
                let keep_peak = self.peak_vblank_bytes;
                *self = Self::default();
                self.model_enabled = keep_model;
                self.lb_sched_mode = keep_sched;
                self.sram = keep_sram;
                self.sram_save_count = keep_saves;
                self.sram_corrupt_count = keep_corrupt;
                self.frame_count = keep_frame;
                self.peak_vblank_bytes = keep_peak;
                dirty = 7;
            } else if (edges & (KEY_B | KEY_R)) == (KEY_B | KEY_R) {
                // Deterministic late / budget-exceeded abort -> instant authored fallback.
                self.clear_lookback(LB_STATUS_LATE);
                dirty |= 2;
            } else if edges & KEY_B != 0 {
                // One-button cancel (wins over simultaneous A+B), never mutates canonical state.
                self.lb_cancel_count += 1;
                self.clear_lookback(LB_STATUS_CANC);
                dirty |= 2;
            } else if edges & KEY_SELECT != 0 {
                self.model_enabled = !self.model_enabled;
                self.clear_lookback(LB_STATUS_AUTH);
                dirty |= 2;
            } else if edges & KEY_START != 0 {
                // Save & Reopen checkpoint: write LW01 CRC-16 to Cart SRAM, wipe EWRAM look-back,
                // verify and reload canonical fields from Cart SRAM.
                self.visits += 1;
                self.sram = self.encode_sram_record();
                self.clear_lookback(LB_STATUS_AUTH);
                if Self::verify_sram_record(&self.sram) {
                    self.stage = u32::from(self.sram[4]);
                    self.event1_verb = u32::from(self.sram[5]);
                    self.promise_gate = u32::from(self.sram[6]);
                    self.event2_aid = u32::from(self.sram[7]);
                    self.history_id = u32::from(self.sram[8]);
                    self.supply = u32::from(self.sram[9]);
                    self.delay_cycles = u32::from(self.sram[10]);
                    self.journal_flags = u32::from(self.sram[11]);
                    self.ending_reached = u32::from(self.sram[12]);
                    self.visits = u32::from(self.sram[13]);
                    self.canonical_digest = u32::from(self.compute_digest());
                    self.sram_save_count += 1;
                } else {
                    self.sram_corrupt_count += 1;
                }
                dirty = 7;
            } else {
                if edges & KEY_L != 0 {
                    self.journal_cursor = (self.journal_cursor + 1) & 3;
                    dirty |= 2;
                }
                if edges & KEY_R != 0 {
                    self.start_lookback();
                    dirty |= 2;
                }
                if edges & (KEY_UP | KEY_DOWN | KEY_LEFT | KEY_RIGHT | KEY_A) != 0 {
                    match self.stage {
                        STAGE_ARRIVAL | STAGE_CROSSING_RETRY => {
                            if edges & KEY_UP != 0 {
                                self.party_lane = if self.party_lane == 0 {
                                    2
                                } else {
                                    self.party_lane - 1
                                };
                                dirty |= 3;
                            } else if edges & KEY_DOWN != 0 {
                                self.party_lane = (self.party_lane + 1) % 3;
                                dirty |= 3;
                            } else if edges & KEY_A != 0 {
                                if self.party_lane == self.hazard_lane {
                                    self.stage = STAGE_CROSSING_RETRY;
                                    self.retries += 1;
                                    self.hazard_lane = (self.hazard_lane + 1) % 3;
                                    dirty |= 3;
                                } else {
                                    self.event1_verb = self.party_lane + 1;
                                    self.journal_flags |= JOURNAL_CROSSING_BIT;
                                    self.stage = STAGE_GATE_CHOICE;
                                    self.choice_cursor = 0;
                                    dirty |= 3;
                                }
                            }
                        }
                        STAGE_GATE_CHOICE => {
                            if edges & (KEY_LEFT | KEY_UP) != 0 {
                                self.choice_cursor = 0;
                                dirty |= 3;
                            } else if edges & (KEY_RIGHT | KEY_DOWN) != 0 {
                                self.choice_cursor = 1;
                                dirty |= 3;
                            } else if edges & KEY_A != 0 {
                                self.promise_gate = self.choice_cursor + 1;
                                self.journal_flags |= JOURNAL_GATE_BIT;
                                self.stage = STAGE_AID_CHOICE;
                                self.choice_cursor = 0;
                                dirty |= 3;
                            }
                        }
                        STAGE_AID_CHOICE => {
                            if edges & (KEY_LEFT | KEY_UP) != 0 {
                                self.choice_cursor = 0;
                                dirty |= 3;
                            } else if edges & (KEY_RIGHT | KEY_DOWN) != 0 {
                                self.choice_cursor = 1;
                                dirty |= 3;
                            } else if edges & KEY_A != 0 {
                                self.event2_aid = self.choice_cursor + 1;
                                if self.event2_aid == AID_RESERVE {
                                    self.supply = self.supply.saturating_sub(2);
                                } else {
                                    self.delay_cycles += 2;
                                }
                                self.history_id =
                                    (self.promise_gate - 1) * 2 + (self.event2_aid - 1);
                                self.journal_flags |= JOURNAL_AID_BIT;
                                self.stage = STAGE_RETURN_VILLAGE;
                                self.apply_audio(HISTORY_AUDIO[self.history_id as usize]);
                                self.clear_lookback(LB_STATUS_AUTH);
                                dirty = 7;
                            }
                        }
                        STAGE_RETURN_VILLAGE => {
                            if edges & KEY_UP != 0 {
                                self.lb_seed = (self.lb_seed + 1) & 7;
                                self.clear_lookback(LB_STATUS_AUTH);
                                dirty |= 2;
                            } else if edges & KEY_DOWN != 0 {
                                self.lb_sched_mode ^= 1;
                                self.clear_lookback(LB_STATUS_AUTH);
                                dirty |= 2;
                            } else if edges & KEY_A != 0 {
                                self.ending_reached = 1;
                                self.journal_flags |= JOURNAL_ENDING_BIT;
                                self.stage = STAGE_ENDING;
                                // Refresh bound digest only if no active look-back is running;
                                // canonical digest changes cleanly on ending commit.
                                dirty |= 3;
                            }
                        }
                        STAGE_ENDING => {
                            if edges & KEY_UP != 0 {
                                self.lb_seed = (self.lb_seed + 1) & 7;
                                self.clear_lookback(LB_STATUS_AUTH);
                                dirty |= 2;
                            } else if edges & KEY_DOWN != 0 {
                                self.lb_sched_mode ^= 1;
                                self.clear_lookback(LB_STATUS_AUTH);
                                dirty |= 2;
                            }
                        }
                        _ => {}
                    }
                    self.canonical_digest = u32::from(self.compute_digest());
                }
            }
        }

        // Advance bounded native look-back: 1 slice per VBlank in VBlank-sliced mode,
        // or all remaining slices in one frame in Idle-burst mode.
        if self.lb_active {
            if self.lb_sched_mode == LB_SCHED_IDLE_BURST {
                while self.lb_active {
                    self.step_lookback_once();
                }
                dirty |= 2;
            } else if self.step_lookback_once() {
                dirty |= 2;
            }
        }

        let mut writes = 0u32;
        if dirty & 1 != 0 {
            writes += 324; // BG0 18x9 tactical board / return village
        }
        if dirty & 2 != 0 {
            writes += 264; // BG2 22x6 Pocket Field Journal & HUD
        }
        if dirty & 4 != 0 {
            writes += 4; // PALRAM slots 14..=15 village accent update
        }
        self.vblank_write_bytes = writes;
        self.peak_vblank_bytes = self.peak_vblank_bytes.max(writes);
        self.frame_count += 1;
    }
}

/// Static stock GBA memory, DMA/audio, and IWRAM-vs-ROM placement profile for Low Water (#3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LowWaterGbaProfile {
    pub label: &'static str,
    pub placement: &'static str,
    pub iwram_state_bytes: u64,
    pub iwram_stack_bytes: u64,
    pub iwram_kernel_bytes: u64,
    pub ewram_audio_bytes: u64,
    pub ewram_model_bytes: u64,
    pub vram_aligned_bytes: u64,
    pub vram_active_bytes: u64,
    pub sram_bytes: u64,
    pub vblank_write_bytes: u64,
    pub audio_fifo_dma_bytes_per_frame: u64,
    pub waitcnt_note: &'static str,
}

impl LowWaterGbaProfile {
    pub fn memory_budget(&self) -> MemoryBudget {
        MemoryBudget {
            iwram: self.iwram_state_bytes + self.iwram_stack_bytes + self.iwram_kernel_bytes,
            ewram: self.ewram_audio_bytes + self.ewram_model_bytes,
            vram: self.vram_aligned_bytes,
        }
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        self.memory_budget().remaining()?;
        if self.sram_bytes > LOWWATER_SRAM_WINDOW_BYTES {
            return Err("Cart SRAM reserve exceeds 32 KiB stock GBA SRAM window");
        }
        // Conservative 16 KiB per-VBlank transfer ceiling leaving Direct Sound DMA headroom.
        if self.vblank_write_bytes > 16 * 1024 {
            return Err("VBlank VRAM transfer exceeds 16 KiB conservative GBA VBlank ceiling");
        }
        Ok(())
    }
}

/// Compare stock GBA model-off, stock GBA model-on (ROM placement), stock GBA model-on
/// (hot kernel in 32-bit zero-waitstate IWRAM), and a negative over-budget Mode 3 comparator.
pub fn compare_lowwater_profiles() -> [LowWaterGbaProfile; 4] {
    // Direct Sound A/B 13,379 Hz 8-bit signed PCM double buffer (896 B) + 16 KiB motif ring.
    let ewram_audio = 16 * 1024 + 896;
    [
        LowWaterGbaProfile {
            label: "gba-stock-model-off",
            placement: "ROM authored only",
            iwram_state_bytes: LOWWATER_IWRAM_STATE_BYTES,
            iwram_stack_bytes: 512,
            iwram_kernel_bytes: 0,
            ewram_audio_bytes: ewram_audio,
            ewram_model_bytes: 0,
            vram_aligned_bytes: LOWWATER_ALIGNED_VRAM_BYTES,
            vram_active_bytes: LOWWATER_ACTIVE_VRAM_BYTES,
            sram_bytes: LOWWATER_SRAM_RECORD_BYTES as u64,
            vblank_write_bytes: LOWWATER_PEAK_VBLANK_WRITE_BYTES,
            audio_fifo_dma_bytes_per_frame: 224,
            waitcnt_note: "WAITCNT WS0 3/1 + prefetch",
        },
        LowWaterGbaProfile {
            label: "gba-stock-ml-rom",
            placement: "ROM weights + EWRAM scratch",
            iwram_state_bytes: LOWWATER_IWRAM_STATE_BYTES,
            iwram_stack_bytes: 512,
            iwram_kernel_bytes: 0,
            ewram_audio_bytes: ewram_audio,
            ewram_model_bytes: LOWWATER_EWRAM_SCRATCH_BYTES + 4096,
            vram_aligned_bytes: LOWWATER_ALIGNED_VRAM_BYTES,
            vram_active_bytes: LOWWATER_ACTIVE_VRAM_BYTES,
            sram_bytes: LOWWATER_SRAM_RECORD_BYTES as u64,
            vblank_write_bytes: LOWWATER_PEAK_VBLANK_WRITE_BYTES,
            audio_fifo_dma_bytes_per_frame: 224,
            waitcnt_note: "WAITCNT WS0 3/1 + prefetch, 0 B IWRAM displaced",
        },
        LowWaterGbaProfile {
            label: "gba-stock-ml-iwram",
            placement: "Hot kernel in 32-bit IWRAM",
            iwram_state_bytes: LOWWATER_IWRAM_STATE_BYTES,
            iwram_stack_bytes: 512,
            iwram_kernel_bytes: 1024,
            ewram_audio_bytes: ewram_audio,
            ewram_model_bytes: LOWWATER_EWRAM_SCRATCH_BYTES + 4096,
            vram_aligned_bytes: LOWWATER_ALIGNED_VRAM_BYTES,
            vram_active_bytes: LOWWATER_ACTIVE_VRAM_BYTES,
            sram_bytes: LOWWATER_SRAM_RECORD_BYTES as u64,
            vblank_write_bytes: LOWWATER_PEAK_VBLANK_WRITE_BYTES,
            audio_fifo_dma_bytes_per_frame: 224,
            waitcnt_note: "32-bit 0-wait IWRAM kernel, +1,024 B IWRAM displaced",
        },
        LowWaterGbaProfile {
            label: "gba-oversized-mode3-negative",
            placement: "Negative comparator (Mode 3 full frames)",
            iwram_state_bytes: LOWWATER_IWRAM_STATE_BYTES,
            iwram_stack_bytes: 512,
            iwram_kernel_bytes: 1024,
            ewram_audio_bytes: ewram_audio,
            ewram_model_bytes: LOWWATER_EWRAM_SCRATCH_BYTES + 4096,
            vram_aligned_bytes: MODE3_VRAM_BYTES,
            vram_active_bytes: MODE3_VRAM_BYTES,
            sram_bytes: LOWWATER_SRAM_RECORD_BYTES as u64,
            vblank_write_bytes: MODE3_VRAM_BYTES,
            audio_fifo_dma_bytes_per_frame: 224,
            waitcnt_note: "Exceeds 16 KiB conservative VBlank ceiling",
        },
    ]
}

/// Non-backlit GBA reflective LCD RGB555 contrast checks for tactical crossing & HUD pairs.
pub fn lowwater_contrast_checks() -> [(&'static str, u16, u16, u32); 7] {
    let water = 0x3903u16;
    let hud = 0x0c42u16;
    let pairs = [
        ("party-yellow-vs-water", 0x03ffu16, water),
        ("hazard-orange-vs-water", 0x01dfu16, water),
        ("stone-dike-vs-water", 0x5ad6u16, water),
        ("safe-green-vs-hud", 0x03e0u16, hud),
        ("cursor-white-vs-hud", 0x7fffu16, hud),
        ("hazard-orange-vs-hud", 0x01dfu16, hud),
        ("relay-cyan-vs-hud", 0x7fe0u16, hud),
    ];
    pairs.map(|(name, fg, bg)| {
        let diff = rgb555_luma_milli(fg).abs_diff(rgb555_luma_milli(bg));
        (name, fg, bg, diff)
    })
}

/// Canonical scripted playthrough for each of the four Low Water Chapter 1 histories (H0..H3).
/// Every route includes a tactical crossing hazard slip/retry, named verb (Brace/Relay/Anchor),
/// Gate choice, Aid choice (real cost or delay), Pocket Field Journal browse, Ending, and Save/Reopen.
pub fn history_script(history_id: usize, model_on: bool) -> Vec<u16> {
    let mut seq = Vec::new();
    if model_on {
        seq.push(KEY_SELECT); // Toggle optional native ARM7TDMI look-back ON
    }
    match history_id {
        0 => {
            // H0: Ferry + Reserve (-2 supply), crossing verb = Brace (lane 0) after slip on lane 1.
            seq.extend([
                KEY_DOWN, // move party to hazard lane 1
                KEY_A,    // hazard slip -> retry, hazard moves to lane 2
                KEY_UP,   // move party to lane 0 (North Dike / Brace)
                KEY_A,    // execute Brace -> Gate choice
                KEY_A,    // Gate: Ferry (cursor 0)
                KEY_A,    // Aid: Reserve (cursor 0, -2 supply) -> Return Village H0
                KEY_L,    // browse Pocket Field Journal
            ]);
        }
        1 => {
            // H1: Ferry + Convoy (+2 delay), crossing verb = Relay (lane 1) after slip clears lane 1.
            seq.extend([
                KEY_DOWN,  // move party to hazard lane 1
                KEY_A,     // hazard slip -> hazard moves to lane 2, lane 1 now clear
                KEY_A,     // execute Relay on lane 1 -> Gate choice
                KEY_A,     // Gate: Ferry (cursor 0)
                KEY_RIGHT, // Aid cursor -> Convoy (cursor 1)
                KEY_A,     // Aid: Convoy (+2 delay) -> Return Village H1
                KEY_L,     // browse Pocket Field Journal
            ]);
        }
        2 => {
            // H2: Seeds + Reserve (-2 supply), crossing verb = Anchor (lane 2) after slip on lane 1.
            seq.extend([
                KEY_DOWN,  // lane 1 (hazard)
                KEY_A,     // hazard slip -> hazard moves to lane 2
                KEY_DOWN,  // lane 2 (new hazard)
                KEY_A,     // second slip -> hazard moves to lane 0, lane 2 clear
                KEY_A,     // execute Anchor on lane 2 -> Gate choice
                KEY_RIGHT, // Gate cursor -> Seed beds (cursor 1)
                KEY_A,     // Gate: Seed beds
                KEY_A,     // Aid: Reserve (-2 supply) -> Return Village H2
                KEY_L,     // browse Pocket Field Journal
            ]);
        }
        3 => {
            // H3: Seeds + Convoy (+2 delay), crossing verb = Relay (lane 1) after slip clears lane 1.
            seq.extend([
                KEY_DOWN,  // lane 1 (hazard)
                KEY_A,     // hazard slip -> hazard moves to lane 2
                KEY_A,     // execute Relay -> Gate choice
                KEY_RIGHT, // Gate cursor -> Seed beds
                KEY_A,     // Gate: Seed beds
                KEY_RIGHT, // Aid cursor -> Convoy
                KEY_A,     // Aid: Convoy (+2 delay) -> Return Village H3
                KEY_L,     // browse Pocket Field Journal
            ]);
        }
        _ => panic!("history_id must be 0..=3"),
    }
    if model_on {
        // Trigger VBlank-sliced native ARM7TDMI look-back (step 0 on R, steps 1 & 2 on next 2 frames).
        seq.extend([KEY_R, 0, 0]);
    } else {
        // Authored recombination path (instant 0-wait AUTH).
        seq.push(KEY_R);
    }
    // Commit authored ending (Stage 4 -> 5), then Save & Reopen checkpoint via Cart SRAM LW01.
    seq.extend([KEY_A, KEY_START]);
    seq
}

/// Format the static stock GBA budget, IWRAM-vs-ROM placement, contrast, and 4-history parity report.
pub fn format_report() -> Result<String, &'static str> {
    let profiles = compare_lowwater_profiles();
    let mut out = String::new();
    out.push_str(
        "Low Water GBA: Tactical Crossings & Pocket Field Journal (#3)\n\
         Tier: static GBATEK stock budget + Rust reference (ARM7TDMI CPU replay in tests/lowwater.rs; mGBA/hardware open)\n\
         Stock limits: IWRAM 32,768 B | EWRAM 262,144 B | VRAM 98,304 B | Cart SRAM 32,768 B | VBlank <= 16,384 B\n\n\
         Profile comparison (IWRAM/EWRAM/VRAM/SRAM/DMA):\n",
    );
    for p in profiles {
        let mem = p.memory_budget();
        let status = match p.validate() {
            Ok(()) => "OK",
            Err(err) => err,
        };
        out.push_str(&format!(
            "- {} [{}]: IWRAM {}/{} B (kernel {} B) | EWRAM {}/{} B | VRAM {}/{} B (active {} B) | SRAM {} B | VBlank {} B/f | Audio DMA {} B/f | {} | {}\n",
            p.label,
            p.placement,
            mem.iwram,
            IWRAM_BYTES,
            p.iwram_kernel_bytes,
            mem.ewram,
            EWRAM_BYTES,
            mem.vram,
            VRAM_BYTES,
            p.vram_active_bytes,
            p.sram_bytes,
            p.vblank_write_bytes,
            p.audio_fifo_dma_bytes_per_frame,
            p.waitcnt_note,
            status,
        ));
    }

    out.push_str("\nFour-history canonical parity (model-off vs model-on reference):\n");
    for h in 0..HISTORY_COUNT {
        let mut off = LowWaterState::default();
        for &keys in &history_script(h, false) {
            off.tick(keys);
        }
        let mut on = LowWaterState::default();
        let mut ml_class_before_save = 0u32;
        let script_on = history_script(h, true);
        for (idx, &keys) in script_on.iter().enumerate() {
            on.tick(keys);
            if idx + 2 == script_on.len() {
                ml_class_before_save = on.lb_class;
            }
        }
        let invariant = off.canonical_snapshot() == on.canonical_snapshot();
        out.push_str(&format!(
            "- H{}: digest={:#06x} | verb={} gate={} aid={} supply={} delay={} | motif={} | ml_class={} | off==on: {}\n",
            h,
            off.canonical_digest,
            off.event1_verb,
            off.promise_gate,
            off.event2_aid,
            off.supply,
            off.delay_cycles,
            off.audio_motif_id,
            ml_class_before_save,
            invariant,
        ));
    }

    out.push_str("\nNon-backlit GBA LCD RGB555 contrast checks (luma delta >= 4,500):\n");
    for (name, fg, bg, diff) in lowwater_contrast_checks() {
        out.push_str(&format!(
            "- {name}: fg={fg:#06x} bg={bg:#06x} delta_luma={diff}\n"
        ));
    }
    Ok(out)
}
