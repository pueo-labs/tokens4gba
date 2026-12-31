.syntax unified
.cpu arm7tdmi
.arm
.text
.global _start
_start:
    b start
    .space 188                 @ No proprietary boot logo. Skip BIOS only.

@ Low Water GBA: Chapter 1 tactical crossings, pocket field journal,
@ Mode 0 separated layers, PSG village audio motif shadow, 8-bit Cart SRAM
@ LW01 CRC-16/CCITT persistence, and bounded ARM7TDMI integer look-back (#3).
@
@ Hardware layout (GBATEK Mode 0):
@   DISPCNT (0x04000000) = 0x0700 (Mode 0, BG0 + BG1 + BG2 enabled)
@   BG0CNT  (0x04000008) = 0x0901 (charblock 0, screenblock 9 = 0x06004800, prio 1: tactical board / village)
@   BG1CNT  (0x0400000A) = 0x0802 (charblock 0, screenblock 8 = 0x06004000, prio 2: separated river water)
@   BG2CNT  (0x0400000C) = 0x0A00 (charblock 0, screenblock 10 = 0x06005000, prio 0: pocket field journal HUD)
@
@ Explicit IWRAM state layout (0x03000000..0x0300008F, 144 bytes):
@   +0x00: stage (0=Arrival, 1=Retry, 2=Gate, 3=Aid, 4=Return, 5=Ending)
@   +0x04: party_lane (0=Brace, 1=Relay, 2=Anchor)
@   +0x08: hazard_lane (0..2)
@   +0x0C: retries
@   +0x10: event1_verb (0=None, 1=Brace, 2=Relay, 3=Anchor)
@   +0x14: promise_gate (0=None, 1=Ferry, 2=Seeds)
@   +0x18: event2_aid (0=None, 1=Reserve, 2=Convoy)
@   +0x1C: history_id (0..3)
@   +0x20: supply (starts at 5; Reserve costs -2)
@   +0x24: delay_cycles (starts at 0; Convoy adds +2)
@   +0x28: journal_flags (bit0=Crossing, bit1=Gate, bit2=Aid, bit3=Ending)
@   +0x2C: journal_cursor (0..3)
@   +0x30: choice_cursor (0..1)
@   +0x34: ending_reached (0..1)
@   +0x38: visits
@   +0x3C: canonical_digest (CRC-16/CCITT over 12 canonical fields)
@   +0x40: model_enabled (0=OFF, 1=ON)
@   +0x44: lb_seed (0..7)
@   +0x48: lb_sched_mode (0=VBlankSliced, 1=IdleBurst)
@   +0x4C: lb_status (0=AUTH, 1=STEP, 2=MLOK, 3=LATE, 4=ABST, 5=CANC)
@   +0x50: lb_step (0..3)
@   +0x54: lb_class (0..3)
@   +0x58: lb_score (signed i32)
@   +0x5C: lb_cancel_count
@   +0x60: audio_motif_id (0=Arrival, 1..4=H0..H3)
@   +0x64: audio_freq_reg (SOUND1CNT_X)
@   +0x68: audio_env_reg (SOUND1CNT_H)
@   +0x6C: sram_save_count
@   +0x70: prev_pad (active-high 10-bit KEYINPUT)
@   +0x74: frame_count
@   +0x78: vblank_write_bytes
@   +0x7C: peak_vblank_bytes
@   +0x80: dirty_flags (bit0=BG0, bit1=BG2, bit2=PALRAM accent)
@   +0x84: sram_corrupt_count
@   +0x88: lb_active (0=idle, 1=running)
@   +0x8C: reserved (0)
@
@ Ephemeral EWRAM look-back scratch (0x02000000..0x0200003F, 64 bytes):
@   +0x00..+0x0B: scores[0..3] (3 x i32)
@   +0x0C..+0x23: features[0..6] (6 x i32)
@   +0x24:        bound_digest (u32)
@   +0x28:        valid_flag (0=cleared, 1=in-progress, 2=committed-ephemeral)
@
@ Cart SRAM LW01 canonical save record (0x0E000000..0x0E00000F, 16 bytes, 8-bit bus ONLY):
@   0..3: "LW01", 4: stage, 5: event1_verb, 6: promise_gate, 7: event2_aid,
@   8: history_id, 9: supply, 10: delay_cycles, 11: journal_flags,
@   12: ending_reached, 13: visits, 14..15: CRC-16/CCITT (LE)

.equ EWRAM_BASE,    0x02000000
.equ IWRAM_BASE,    0x03000000
.equ IO_BASE,       0x04000000
.equ KEYINPUT,      0x04000130
.equ PALRAM_BASE,   0x05000000
.equ VRAM_TILES,    0x06000000
.equ VRAM_BG1_MAP,  0x06004000
.equ VRAM_BG0_MAP,  0x06004800
.equ VRAM_BG2_MAP,  0x06005000
.equ SRAM_BASE,     0x0E000000

.equ KEY_A,         0x001
.equ KEY_B,         0x002
.equ KEY_SELECT,    0x004
.equ KEY_START,     0x008
.equ KEY_RIGHT,     0x010
.equ KEY_LEFT,      0x020
.equ KEY_UP,        0x040
.equ KEY_DOWN,      0x080
.equ KEY_R,         0x100
.equ KEY_L,         0x200

.equ LB_STATUS_AUTH, 0
.equ LB_STATUS_STEP, 1
.equ LB_STATUS_MLOK, 2
.equ LB_STATUS_LATE, 3
.equ LB_STATUS_ABST, 4
.equ LB_STATUS_CANC, 5

start:
    ldr sp, =0x03007f00
    mov r5, #IWRAM_BASE
    mov r6, #IO_BASE
    ldr r7, =KEYINPUT

    @ Forced blank while initializing palette, 24 shared 4bpp tiles, and BG maps.
    mov r0, #0x80
    strh r0, [r6]

    @ Enable GBA Master Sound and PSG Channel 1 L/R output.
    mov r0, #0x80
    strh r0, [r6, #0x84]       @ SOUNDCNT_X master enable
    ldr r0, =0x1177
    strh r0, [r6, #0x80]       @ SOUNDCNT_L Ch1 L/R full volume
    mov r0, #0x02
    strh r0, [r6, #0x82]       @ SOUNDCNT_H PSG 100%

    @ Cold-boot zero initialization of IWRAM state (144 B) and EWRAM scratch (64 B).
    bl init_cold_state

    @ Check Cart SRAM (8-bit bus ONLY) for a persisted non-zero save record.
    ldr r0, =SRAM_BASE
    ldrb r1, [r0, #0]
    ldrb r2, [r0, #1]
    ldrb r3, [r0, #2]
    ldrb r4, [r0, #3]
    orr r1, r1, r2
    orr r1, r1, r3
    orr r1, r1, r4
    cmp r1, #0
    blne load_sram

    @ Load 16-color RGB555 palette (32 B) to 0x05000000.
    ldr r0, =PALRAM_BASE
    ldr r1, =bg_palette
    mov r2, #16
copy_pal:
    ldrh r3, [r1], #2
    strh r3, [r0], #2
    subs r2, r2, #1
    bne copy_pal

    @ Load shared 24-tile 4bpp dictionary (768 B) to charblock 0 (0x06000000).
    ldr r0, =VRAM_TILES
    ldr r1, =tile_dict
    mov r2, #(24 * 8)          @ 192 words = 768 bytes
copy_tiles:
    ldr r3, [r1], #4
    str r3, [r0], #4
    subs r2, r2, #1
    bne copy_tiles

    @ Clear BG0 (screenblock 9) and BG2 (screenblock 10) maps to TileClear (0).
    ldr r0, =VRAM_BG0_MAP
    mov r1, #0
    mov r2, #1024              @ 2,048 B + 2,048 B = 1,024 words
clear_maps:
    str r1, [r0], #4
    subs r2, r2, #1
    bne clear_maps

    @ Fill separated BG1 river water backdrop (screenblock 8, 32x20) once at boot.
    ldr r0, =VRAM_BG1_MAP
    mov r1, #0
fill_water_row:
    mov r2, #0
fill_water_col:
    add r3, r1, r2
    and r3, r3, #1
    add r3, r3, #1             @ TileWaterA (1) or TileWaterB (2)
    strh r3, [r0], #2
    add r2, r2, #1
    cmp r2, #32
    blo fill_water_col
    add r1, r1, #1
    cmp r1, #20
    blo fill_water_row

    @ Draw static BG2 Pocket Field Journal border (rows 11..18, cols 3..26) once during blank.
    ldr r0, =(VRAM_BG2_MAP + (11 * 32 + 3) * 2)
    mov r1, #14                @ TileHudFrame
    mov r2, #24
hud_top_border:
    strh r1, [r0], #2
    subs r2, r2, #1
    bne hud_top_border

    mov r8, #12
hud_side_rows:
    ldr r0, =VRAM_BG2_MAP
    add r0, r0, r8, lsl #6
    add r0, r0, #6             @ col 3 * 2
    mov r1, #14                @ left border
    strh r1, [r0], #2
    mov r1, #13                @ TileHudPanel interior
    mov r2, #22
hud_interior:
    strh r1, [r0], #2
    subs r2, r2, #1
    bne hud_interior
    mov r1, #14                @ right border
    strh r1, [r0]
    add r8, r8, #1
    cmp r8, #18
    blo hud_side_rows

    ldr r0, =(VRAM_BG2_MAP + (18 * 32 + 3) * 2)
    mov r1, #14                @ TileHudFrame
    mov r2, #24
hud_bot_border:
    strh r1, [r0], #2
    subs r2, r2, #1
    bne hud_bot_border

    @ Configure Mode 0 background registers and zero scroll offsets.
    ldr r0, =0x0901            @ BG0: charblock 0, screenblock 9, prio 1
    strh r0, [r6, #0x08]
    ldr r0, =0x0802            @ BG1: charblock 0, screenblock 8, prio 2
    strh r0, [r6, #0x0a]
    ldr r0, =0x0a00            @ BG2: charblock 0, screenblock 10, prio 0
    strh r0, [r6, #0x0c]
    mov r0, #0
    strh r0, [r6, #0x10]       @ BG0HOFS
    strh r0, [r6, #0x12]       @ BG0VOFS
    strh r0, [r6, #0x14]       @ BG1HOFS
    strh r0, [r6, #0x16]       @ BG1VOFS
    strh r0, [r6, #0x18]       @ BG2HOFS (locked at 0)
    strh r0, [r6, #0x1a]       @ BG2VOFS (locked at 0)

    @ Paint initial scene, journal HUD, and accent palette before enabling display.
    bl draw_board
    bl draw_hud
    bl apply_palette_accent
    mov r0, #0
    str r0, [r5, #0x78]        @ reset VBlank write telemetry after cold boot
    str r0, [r5, #0x7c]
    str r0, [r5, #0x80]

    @ Enable Mode 0 with BG0 + BG1 + BG2 active.
    ldr r0, =0x0700
    strh r0, [r6]

main_loop:
visible:
    ldrh r0, [r6, #6]          @ VCOUNT
    cmp r0, #160
    bhs visible
blank:
    ldrh r0, [r6, #6]          @ VCOUNT
    cmp r0, #160
    blo blank

    @ 1. Poll 10-bit keypad edges every VBlank (active-low inverted to active-high).
    ldrh r0, [r7]
    mvn r0, r0
    ldr r3, =0x03ff
    and r0, r0, r3
    ldr r1, [r5, #0x70]        @ prev_pad
    bic r2, r0, r1             @ rising edges
    str r0, [r5, #0x70]
    mov r3, #0
    str r3, [r5, #0x80]        @ clear dirty_flags for this frame
    cmp r2, #0
    blne handle_input

    @ 2. Advance bounded native ARM7TDMI look-back slice(s) if active.
    ldr r0, [r5, #0x88]        @ lb_active
    cmp r0, #0
    beq skip_lookback_tick
    ldr r1, [r5, #0x48]        @ lb_sched_mode
    cmp r1, #1
    beq run_idle_burst
    bl step_lookback_once
    ldr r0, [r5, #0x80]
    orr r0, r0, #2
    str r0, [r5, #0x80]
    b skip_lookback_tick

run_idle_burst:
    bl step_lookback_once
    ldr r0, [r5, #0x88]
    cmp r0, #0
    bne run_idle_burst
    ldr r0, [r5, #0x80]
    orr r0, r0, #2
    str r0, [r5, #0x80]

skip_lookback_tick:
    @ 3. Perform dirty VRAM/PALRAM writes strictly inside VBlank and log byte count.
    mov r9, #0
    ldr r10, [r5, #0x80]
    tst r10, #1
    beq skip_bg0
    bl draw_board
    add r9, r9, #324           @ 18 * 9 * 2 bytes
skip_bg0:
    tst r10, #2
    beq skip_bg2
    bl draw_hud
    add r9, r9, #264           @ 22 * 6 * 2 bytes
skip_bg2:
    tst r10, #4
    beq skip_pal
    bl apply_palette_accent
    add r9, r9, #4             @ 2 RGB555 entries
skip_pal:
    mov r0, #0
    str r0, [r5, #0x80]
    str r9, [r5, #0x78]        @ vblank_write_bytes
    ldr r1, [r5, #0x7c]        @ peak_vblank_bytes
    cmp r9, r1
    strhi r9, [r5, #0x7c]

    @ 4. Advance monotonic frame_count last so test harness observes settled frame.
    ldr r0, [r5, #0x74]
    add r0, r0, #1
    str r0, [r5, #0x74]
    b main_loop

.ltorg

@ ============================================================================
@ Cold state init and soft chapter reset
@ ============================================================================
init_cold_state:
    push {r0-r3, lr}
    mov r0, #0
    mov r1, r5
    mov r2, #36                @ 144 bytes = 36 words
zero_iwram:
    str r0, [r1], #4
    subs r2, r2, #1
    bne zero_iwram
    bl set_default_chapter_fields
    mov r0, #LB_STATUS_AUTH
    bl clear_lookback
    pop {r0-r3, pc}

set_default_chapter_fields:
    push {r0-r2, lr}
    mov r0, #0
    str r0, [r5, #0x00]        @ stage = 0
    str r0, [r5, #0x04]        @ party_lane = 0
    mov r1, #1
    str r1, [r5, #0x08]        @ hazard_lane = 1
    str r0, [r5, #0x0c]        @ retries = 0
    str r0, [r5, #0x10]        @ event1_verb = 0
    str r0, [r5, #0x14]        @ promise_gate = 0
    str r0, [r5, #0x18]        @ event2_aid = 0
    str r0, [r5, #0x1c]        @ history_id = 0
    mov r1, #5
    str r1, [r5, #0x20]        @ supply = 5
    str r0, [r5, #0x24]        @ delay_cycles = 0
    str r0, [r5, #0x28]        @ journal_flags = 0
    str r0, [r5, #0x2c]        @ journal_cursor = 0
    str r0, [r5, #0x30]        @ choice_cursor = 0
    str r0, [r5, #0x34]        @ ending_reached = 0
    str r0, [r5, #0x38]        @ visits = 0
    str r0, [r5, #0x44]        @ lb_seed = 0
    str r0, [r5, #0x5c]        @ lb_cancel_count = 0
    mov r0, #0
    bl apply_audio_motif
    bl compute_canonical_digest
    pop {r0-r2, pc}

@ Clear ephemeral EWRAM look-back scratch (64 B) and set lb_status = r0.
clear_lookback:
    push {r0-r3, lr}
    str r0, [r5, #0x4c]        @ lb_status
    mov r1, #0
    str r1, [r5, #0x50]        @ lb_step
    str r1, [r5, #0x54]        @ lb_class
    str r1, [r5, #0x58]        @ lb_score
    str r1, [r5, #0x88]        @ lb_active
    ldr r2, =EWRAM_BASE
    mov r3, #16                @ 64 bytes = 16 words
zero_ewram:
    str r1, [r2], #4
    subs r3, r3, #1
    bne zero_ewram
    pop {r0-r3, pc}

@ Apply audio motif index in r0 (0=Arrival, 1..4=H0..H3) to PSG Ch1 and IWRAM shadow.
apply_audio_motif:
    push {r0-r3, lr}
    ldr r1, =audio_motif_table
    add r1, r1, r0, lsl #2     @ 4 bytes per entry: u16 freq, u16 env
    ldrh r2, [r1, #0]          @ freq_reg
    ldrh r3, [r1, #2]          @ env_reg
    str r0, [r5, #0x60]        @ audio_motif_id
    str r2, [r5, #0x64]        @ audio_freq_reg
    str r3, [r5, #0x68]        @ audio_env_reg
    strh r3, [r6, #0x62]       @ SOUND1CNT_H
    strh r2, [r6, #0x64]       @ SOUND1CNT_X
    pop {r0-r3, pc}

@ ============================================================================
@ CRC-16/CCITT (poly 0x1021, init 0xFFFF)
@ Input: r0 = ptr to bytes, r1 = length -> Output: r0 = u16 crc
@ ============================================================================
crc16_ccitt:
    push {r1-r4, lr}
    ldr r2, =0xffff            @ crc
    ldr r4, =0x1021            @ poly
crc_byte_loop:
    cmp r1, #0
    beq crc_done
    ldrb r3, [r0], #1
    eor r2, r2, r3, lsl #8
    mov r3, #8
crc_bit_loop:
    tst r2, #0x8000
    lsl r2, r2, #1
    eorne r2, r2, r4
    bic r2, r2, #0xff0000
    subs r3, r3, #1
    bne crc_bit_loop
    subs r1, r1, #1
    b crc_byte_loop
crc_done:
    ldr r3, =0xffff
    and r0, r2, r3
    pop {r1-r4, pc}

@ Pack 12 canonical bytes onto stack and store CRC-16/CCITT into IWRAM +0x3C.
compute_canonical_digest:
    push {r0-r3, lr}
    sub sp, sp, #16
    ldr r0, [r5, #0x00]        @ stage
    strb r0, [sp, #0]
    ldr r0, [r5, #0x04]        @ party_lane
    strb r0, [sp, #1]
    ldr r0, [r5, #0x08]        @ hazard_lane
    strb r0, [sp, #2]
    ldr r0, [r5, #0x0c]        @ retries
    strb r0, [sp, #3]
    ldr r0, [r5, #0x10]        @ event1_verb
    strb r0, [sp, #4]
    ldr r0, [r5, #0x14]        @ promise_gate
    strb r0, [sp, #5]
    ldr r0, [r5, #0x18]        @ event2_aid
    strb r0, [sp, #6]
    ldr r0, [r5, #0x1c]        @ history_id
    strb r0, [sp, #7]
    ldr r0, [r5, #0x20]        @ supply
    strb r0, [sp, #8]
    ldr r0, [r5, #0x24]        @ delay_cycles
    strb r0, [sp, #9]
    ldr r0, [r5, #0x28]        @ journal_flags
    strb r0, [sp, #10]
    ldr r0, [r5, #0x34]        @ ending_reached
    strb r0, [sp, #11]
    mov r0, sp
    mov r1, #12
    bl crc16_ccitt
    str r0, [r5, #0x3c]
    add sp, sp, #16
    pop {r0-r3, pc}

@ ============================================================================
@ Cart SRAM LW01 16-byte save/load (STRICTLY 8-bit ldrb/strb bus accesses)
@ ============================================================================
save_sram:
    push {r0-r4, lr}
    sub sp, sp, #16
    mov r0, #'L'
    strb r0, [sp, #0]
    mov r0, #'W'
    strb r0, [sp, #1]
    mov r0, #'0'
    strb r0, [sp, #2]
    mov r0, #'1'
    strb r0, [sp, #3]
    ldr r0, [r5, #0x00]        @ stage
    strb r0, [sp, #4]
    ldr r0, [r5, #0x10]        @ event1_verb
    strb r0, [sp, #5]
    ldr r0, [r5, #0x14]        @ promise_gate
    strb r0, [sp, #6]
    ldr r0, [r5, #0x18]        @ event2_aid
    strb r0, [sp, #7]
    ldr r0, [r5, #0x1c]        @ history_id
    strb r0, [sp, #8]
    ldr r0, [r5, #0x20]        @ supply
    strb r0, [sp, #9]
    ldr r0, [r5, #0x24]        @ delay_cycles
    strb r0, [sp, #10]
    ldr r0, [r5, #0x28]        @ journal_flags
    strb r0, [sp, #11]
    ldr r0, [r5, #0x34]        @ ending_reached
    strb r0, [sp, #12]
    ldr r0, [r5, #0x38]        @ visits
    strb r0, [sp, #13]
    mov r0, sp
    mov r1, #14
    bl crc16_ccitt
    and r1, r0, #0xff
    strb r1, [sp, #14]
    lsr r1, r0, #8
    strb r1, [sp, #15]

    ldr r2, =SRAM_BASE
    mov r3, #0
sram_write_loop:
    ldrb r0, [sp, r3]
    strb r0, [r2, r3]          @ 8-bit Cart SRAM bus write
    add r3, r3, #1
    cmp r3, #16
    blo sram_write_loop
    add sp, sp, #16
    pop {r0-r4, pc}

load_sram:
    push {r0-r4, lr}
    sub sp, sp, #16
    ldr r2, =SRAM_BASE
    mov r3, #0
sram_read_loop:
    ldrb r0, [r2, r3]          @ 8-bit Cart SRAM bus read
    strb r0, [sp, r3]
    add r3, r3, #1
    cmp r3, #16
    blo sram_read_loop

    @ Verify "LW01" magic header.
    ldrb r0, [sp, #0]
    cmp r0, #'L'
    bne sram_corrupt
    ldrb r0, [sp, #1]
    cmp r0, #'W'
    bne sram_corrupt
    ldrb r0, [sp, #2]
    cmp r0, #'0'
    bne sram_corrupt
    ldrb r0, [sp, #3]
    cmp r0, #'1'
    bne sram_corrupt

    @ Verify CRC-16/CCITT over bytes 0..13.
    mov r0, sp
    mov r1, #14
    bl crc16_ccitt
    ldrb r1, [sp, #14]
    ldrb r2, [sp, #15]
    orr r1, r1, r2, lsl #8
    cmp r0, r1
    bne sram_corrupt

    @ Restore canonical fields from verified SRAM record.
    ldrb r0, [sp, #4]
    str r0, [r5, #0x00]        @ stage
    ldrb r0, [sp, #5]
    str r0, [r5, #0x10]        @ event1_verb
    ldrb r0, [sp, #6]
    str r0, [r5, #0x14]        @ promise_gate
    ldrb r0, [sp, #7]
    str r0, [r5, #0x18]        @ event2_aid
    ldrb r0, [sp, #8]
    str r0, [r5, #0x1c]        @ history_id
    ldrb r0, [sp, #9]
    str r0, [r5, #0x20]        @ supply
    ldrb r0, [sp, #10]
    str r0, [r5, #0x24]        @ delay_cycles
    ldrb r0, [sp, #11]
    str r0, [r5, #0x28]        @ journal_flags
    ldrb r0, [sp, #12]
    str r0, [r5, #0x34]        @ ending_reached
    ldrb r0, [sp, #13]
    str r0, [r5, #0x38]        @ visits

    @ Sync audio motif to restored stage/history.
    ldr r0, [r5, #0x00]
    cmp r0, #4
    movlo r0, #0
    ldrhs r0, [r5, #0x1c]
    addhs r0, r0, #1
    bl apply_audio_motif

    bl compute_canonical_digest
    ldr r0, [r5, #0x6c]
    add r0, r0, #1
    str r0, [r5, #0x6c]        @ sram_save_count++
    b sram_load_done

sram_corrupt:
    ldr r0, [r5, #0x84]
    add r0, r0, #1
    str r0, [r5, #0x84]        @ sram_corrupt_count++

sram_load_done:
    add sp, sp, #16
    pop {r0-r4, pc}

.ltorg

@ ============================================================================
@ Keypad edge dispatcher (r2 = active-high 10-bit rising edges)
@ ============================================================================
handle_input:
    push {r0-r4, lr}

    @ 1. Select + Start -> soft chapter reset (clears canonical state and EWRAM cache).
    mov r0, #(KEY_SELECT | KEY_START)
    and r1, r2, r0
    cmp r1, r0
    beq cmd_soft_reset

    @ 2. B + R -> deterministic late/budget-exceeded abort -> authored fallback.
    ldr r0, =(KEY_B | KEY_R)
    and r1, r2, r0
    cmp r1, r0
    beq cmd_late_abort

    @ 3. B (including simultaneous A+B) -> one-button cancel without altering canonical state.
    tst r2, #KEY_B
    bne cmd_cancel

    @ 4. Select -> toggle optional native ML look-back.
    tst r2, #KEY_SELECT
    bne cmd_toggle_model

    @ 5. Start -> Save & Reopen checkpoint via 8-bit Cart SRAM LW01.
    tst r2, #KEY_START
    bne cmd_save_reopen

    @ 6. L -> cycle Pocket Field Journal cursor (0..3).
    tst r2, #KEY_L
    beq check_r_key
    ldr r0, [r5, #0x2c]
    add r0, r0, #1
    and r0, r0, #3
    str r0, [r5, #0x2c]
    ldr r0, [r5, #0x80]
    orr r0, r0, #2
    str r0, [r5, #0x80]

check_r_key:
    @ 7. R -> request / start / resume optional native ARM7TDMI look-back.
    tst r2, #KEY_R
    beq check_stage_keys
    bl start_lookback
    ldr r0, [r5, #0x80]
    orr r0, r0, #2
    str r0, [r5, #0x80]

check_stage_keys:
    ldr r0, =(KEY_UP | KEY_DOWN | KEY_LEFT | KEY_RIGHT | KEY_A)
    tst r2, r0
    beq input_done

    ldr r3, [r5, #0x00]        @ stage
    cmp r3, #1
    bls stage_crossing
    cmp r3, #2
    beq stage_gate
    cmp r3, #3
    beq stage_aid
    cmp r3, #4
    beq stage_return
    cmp r3, #5
    beq stage_ending
    b input_done

cmd_soft_reset:
    bl set_default_chapter_fields
    mov r0, #LB_STATUS_AUTH
    bl clear_lookback
    mov r0, #7
    str r0, [r5, #0x80]
    b input_done

cmd_late_abort:
    mov r0, #LB_STATUS_LATE
    bl clear_lookback
    ldr r0, [r5, #0x80]
    orr r0, r0, #2
    str r0, [r5, #0x80]
    b input_done

cmd_cancel:
    ldr r0, [r5, #0x5c]
    add r0, r0, #1
    str r0, [r5, #0x5c]        @ lb_cancel_count++
    mov r0, #LB_STATUS_CANC
    bl clear_lookback          @ negative control 2 patch target
    ldr r0, [r5, #0x80]
    orr r0, r0, #2
    str r0, [r5, #0x80]
    b input_done

cmd_toggle_model:
    ldr r0, [r5, #0x40]
    eor r0, r0, #1
    str r0, [r5, #0x40]
    mov r0, #LB_STATUS_AUTH
    bl clear_lookback
    ldr r0, [r5, #0x80]
    orr r0, r0, #2
    str r0, [r5, #0x80]
    b input_done

cmd_save_reopen:
    ldr r0, [r5, #0x38]
    add r0, r0, #1
    str r0, [r5, #0x38]        @ visits++
    bl save_sram
    mov r0, #LB_STATUS_AUTH
    bl clear_lookback          @ negative control 3 patch target
    bl load_sram
    mov r0, #7
    str r0, [r5, #0x80]
    b input_done

@ --- Stage 0 / 1: Compact tactical crossing (Brace / Relay / Anchor) ---
stage_crossing:
    tst r2, #KEY_UP
    bne crossing_up
    tst r2, #KEY_DOWN
    bne crossing_down
    tst r2, #KEY_A
    bne crossing_act
    b stage_digest_update

crossing_up:
    ldr r0, [r5, #0x04]
    cmp r0, #0
    moveq r0, #2
    subne r0, r0, #1
    str r0, [r5, #0x04]
    b mark_dirty_3

crossing_down:
    ldr r0, [r5, #0x04]
    add r0, r0, #1
    cmp r0, #3
    movhs r0, #0
    str r0, [r5, #0x04]
    b mark_dirty_3

crossing_act:
    ldr r0, [r5, #0x04]        @ party_lane
    ldr r1, [r5, #0x08]        @ hazard_lane
    cmp r0, r1
    bne crossing_success
    @ Hazard slip: readable retry without losing story progress.
    mov r0, #1
    str r0, [r5, #0x00]        @ stage = STAGE_CROSSING_RETRY
    ldr r0, [r5, #0x0c]
    add r0, r0, #1
    str r0, [r5, #0x0c]        @ retries++
    add r1, r1, #1
    cmp r1, #3
    movhs r1, #0
    str r1, [r5, #0x08]        @ hazard_lane = (hazard_lane + 1) % 3
    b mark_dirty_3

crossing_success:
    add r0, r0, #1             @ 1=Brace, 2=Relay, 3=Anchor
    str r0, [r5, #0x10]        @ event1_verb
    ldr r0, [r5, #0x28]
    orr r0, r0, #1             @ JOURNAL_CROSSING_BIT
    str r0, [r5, #0x28]
    mov r0, #2
    str r0, [r5, #0x00]        @ stage = STAGE_GATE_CHOICE
    mov r0, #0
    str r0, [r5, #0x30]        @ choice_cursor = 0
    b mark_dirty_3

@ --- Stage 2: Choice 1 (Gate: Ferry vs Seed beds) ---
stage_gate:
    tst r2, #(KEY_LEFT | KEY_UP)
    bne choice_sel_0
    tst r2, #(KEY_RIGHT | KEY_DOWN)
    bne choice_sel_1
    tst r2, #KEY_A
    beq stage_digest_update
    ldr r0, [r5, #0x30]
    add r0, r0, #1             @ 1=Ferry, 2=Seeds
    str r0, [r5, #0x14]        @ promise_gate
    ldr r0, [r5, #0x28]
    orr r0, r0, #2             @ JOURNAL_GATE_BIT
    str r0, [r5, #0x28]
    mov r0, #3
    str r0, [r5, #0x00]        @ stage = STAGE_AID_CHOICE
    mov r0, #0
    str r0, [r5, #0x30]
    b mark_dirty_3

@ --- Stage 3: Choice 2 (Aid with real cost or delay -> Return Village H0..H3) ---
stage_aid:
    tst r2, #(KEY_LEFT | KEY_UP)
    bne choice_sel_0
    tst r2, #(KEY_RIGHT | KEY_DOWN)
    bne choice_sel_1
    tst r2, #KEY_A
    beq stage_digest_update
    ldr r0, [r5, #0x30]
    add r0, r0, #1             @ 1=Reserve (-2 supply), 2=Convoy (+2 delay)
    str r0, [r5, #0x18]        @ event2_aid
    cmp r0, #1
    bne aid_convoy
    ldr r1, [r5, #0x20]
    subs r1, r1, #2
    movlt r1, #0
    str r1, [r5, #0x20]        @ supply -= 2
    b aid_commit
aid_convoy:
    ldr r1, [r5, #0x24]
    add r1, r1, #2
    str r1, [r5, #0x24]        @ delay_cycles += 2
aid_commit:
    ldr r1, [r5, #0x14]        @ promise_gate (1..2)
    sub r1, r1, #1
    lsl r1, r1, #1
    sub r3, r0, #1             @ event2_aid - 1 (0..1)
    add r1, r1, r3             @ history_id (0..3)
    str r1, [r5, #0x1c]
    ldr r0, [r5, #0x28]
    orr r0, r0, #4             @ JOURNAL_AID_BIT
    str r0, [r5, #0x28]
    mov r0, #4
    str r0, [r5, #0x00]        @ stage = STAGE_RETURN_VILLAGE
    add r0, r1, #1             @ motif_id = history_id + 1 (1..4)
    bl apply_audio_motif
    mov r0, #LB_STATUS_AUTH
    bl clear_lookback
    ldr r0, [r5, #0x80]
    orr r0, r0, #7
    str r0, [r5, #0x80]
    b stage_digest_update

choice_sel_0:
    mov r0, #0
    str r0, [r5, #0x30]
    b mark_dirty_3

choice_sel_1:
    mov r0, #1
    str r0, [r5, #0x30]
    b mark_dirty_3

@ --- Stage 4: Return to Village (Ending gated here; Up=seed, Down=sched mode) ---
stage_return:
    tst r2, #KEY_UP
    bne cycle_lb_seed
    tst r2, #KEY_DOWN
    bne toggle_lb_sched
    tst r2, #KEY_A
    beq stage_digest_update
    mov r0, #1
    str r0, [r5, #0x34]        @ ending_reached = 1
    ldr r0, [r5, #0x28]
    orr r0, r0, #8             @ JOURNAL_ENDING_BIT
    str r0, [r5, #0x28]
    mov r0, #5
    str r0, [r5, #0x00]        @ stage = STAGE_ENDING
    b mark_dirty_3

@ --- Stage 5: Ending ---
stage_ending:
    tst r2, #KEY_UP
    bne cycle_lb_seed
    tst r2, #KEY_DOWN
    bne toggle_lb_sched
    b stage_digest_update

cycle_lb_seed:
    ldr r0, [r5, #0x44]
    add r0, r0, #1
    and r0, r0, #7
    str r0, [r5, #0x44]
    mov r0, #LB_STATUS_AUTH
    bl clear_lookback
    ldr r0, [r5, #0x80]
    orr r0, r0, #2
    str r0, [r5, #0x80]
    b stage_digest_update

toggle_lb_sched:
    ldr r0, [r5, #0x48]
    eor r0, r0, #1
    str r0, [r5, #0x48]
    mov r0, #LB_STATUS_AUTH
    bl clear_lookback
    ldr r0, [r5, #0x80]
    orr r0, r0, #2
    str r0, [r5, #0x80]
    b stage_digest_update

mark_dirty_3:
    ldr r0, [r5, #0x80]
    orr r0, r0, #3
    str r0, [r5, #0x80]

stage_digest_update:
    bl compute_canonical_digest

input_done:
    pop {r0-r4, pc}

.ltorg

@ ============================================================================
@ Bounded 3-step native ARM7TDMI integer look-back kernel (EWRAM scratch only)
@ ============================================================================
start_lookback:
    push {r0-r4, lr}
    ldr r0, [r5, #0x40]        @ model_enabled
    cmp r0, #0
    bne lb_check_grounded
    mov r0, #LB_STATUS_AUTH
    bl clear_lookback
    pop {r0-r4, pc}

lb_check_grounded:
    ldr r0, [r5, #0x00]        @ stage >= 4
    cmp r0, #4
    blo lb_ungrounded
    ldr r0, [r5, #0x10]        @ event1_verb != 0
    cmp r0, #0
    beq lb_ungrounded
    ldr r0, [r5, #0x14]        @ promise_gate != 0
    cmp r0, #0
    beq lb_ungrounded
    ldr r0, [r5, #0x18]        @ event2_aid != 0
    cmp r0, #0
    beq lb_ungrounded

    @ Populate ephemeral typed context card in EWRAM (0x02000000).
    ldr r4, =EWRAM_BASE
    mov r0, #0
    str r0, [r4, #0x00]        @ scores[0] = 0
    str r0, [r4, #0x04]        @ scores[1] = 0
    str r0, [r4, #0x08]        @ scores[2] = 0

    ldr r0, [r5, #0x1c]        @ x[0] = history_id * 2 - 3
    lsl r0, r0, #1
    sub r0, r0, #3
    str r0, [r4, #0x0c]

    ldr r0, [r5, #0x10]        @ x[1] = event1_verb - 2
    sub r0, r0, #2
    str r0, [r4, #0x10]

    ldr r0, [r5, #0x18]        @ x[2] = (event2_aid == 2) ? 1 : -1
    cmp r0, #2
    moveq r0, #1
    mvnne r0, #0               @ -1
    str r0, [r4, #0x14]

    ldr r0, [r5, #0x14]        @ x[3] = (promise_gate == 2) ? 1 : -1
    cmp r0, #2
    moveq r0, #1
    mvnne r0, #0               @ -1
    str r0, [r4, #0x18]

    mov r0, #1                 @ x[4] = 1 (bias)
    str r0, [r4, #0x1c]

    ldr r0, [r5, #0x44]        @ x[5] = (lb_seed & 3) - 1
    and r0, r0, #3
    sub r0, r0, #1
    str r0, [r4, #0x20]

    ldr r0, [r5, #0x3c]        @ bound_digest = canonical_digest
    str r0, [r4, #0x24]
    mov r0, #1
    str r0, [r4, #0x28]        @ valid_flag = 1 (in-progress)

    mov r0, #LB_STATUS_STEP
    str r0, [r5, #0x4c]
    mov r0, #0
    str r0, [r5, #0x50]        @ lb_step = 0
    str r0, [r5, #0x54]        @ lb_class = 0
    str r0, [r5, #0x58]        @ lb_score = 0
    mov r0, #1
    str r0, [r5, #0x88]        @ lb_active = 1
    pop {r0-r4, pc}

lb_ungrounded:
    mov r0, #LB_STATUS_ABST
    bl clear_lookback
    pop {r0-r4, pc}

@ Execute one bounded ARM7TDMI integer dot-product slice (class k = lb_step).
step_lookback_once:
    push {r0-r4, r8-r10, lr}
    ldr r0, [r5, #0x88]        @ lb_active
    cmp r0, #0
    beq lb_step_exit

    ldr r4, =EWRAM_BASE
    ldr r0, [r4, #0x24]        @ bound_digest
    ldr r1, [r5, #0x3c]        @ canonical_digest
    cmp r0, r1
    bne lb_stale_abort

    ldr r8, [r5, #0x50]        @ k = lb_step (0..2)
    cmp r8, #3
    bhs lb_finish

    @ weights ptr = lb_weights + k * 24 (6 x i32 words)
    ldr r1, =lb_weights
    mov r2, #24
    mla r1, r8, r2, r1
    add r2, r4, #0x0c          @ features ptr = EWRAM + 0x0C
    mov r0, #0                 @ acc = 0
    mov r3, #6
lb_mac_loop:
    ldr r9, [r1], #4
    ldr r10, [r2], #4
    mla r0, r9, r10, r0        @ signed 32-bit integer MAC
    subs r3, r3, #1
    bne lb_mac_loop

    str r0, [r4, r8, lsl #2]   @ EWRAM.scores[k] = acc
    add r8, r8, #1
    str r8, [r5, #0x50]        @ lb_step++
    cmp r8, #3
    blo lb_step_exit

lb_finish:
    mov r0, #0
    str r0, [r5, #0x88]        @ lb_active = 0
    ldr r1, [r4, #0x00]        @ best_score = scores[0]
    mov r2, #0                 @ best_k = 0
    ldr r3, [r4, #0x04]        @ scores[1]
    cmp r3, r1
    movgt r1, r3
    movgt r2, #1
    ldr r3, [r4, #0x08]        @ scores[2]
    cmp r3, r1
    movgt r1, r3
    movgt r2, #2

    str r1, [r5, #0x58]        @ lb_score = best_score
    cmp r1, #4                 @ LOOKBACK_ABSTAIN_THRESHOLD = 4
    blt lb_abstain_below

    add r2, r2, #1             @ class 1..3
    str r2, [r5, #0x54]        @ lb_class
    mov r0, #2
    str r0, [r4, #0x28]        @ EWRAM.valid_flag = 2 (committed-ephemeral)
    mov r0, #LB_STATUS_MLOK
    str r0, [r5, #0x4c]        @ negative control 1 patch target (unique str r0, [r5, #0x4c] after mov #2)
    b lb_step_exit

lb_abstain_below:
    mov r0, #0
    str r0, [r5, #0x54]
    str r0, [r4, #0x28]
    mov r0, #LB_STATUS_ABST
    str r0, [r5, #0x4c]
    b lb_step_exit

lb_stale_abort:
    mov r0, #LB_STATUS_ABST
    bl clear_lookback

lb_step_exit:
    pop {r0-r4, r8-r10, pc}

.ltorg

@ ============================================================================
@ Mode 0 VRAM & PALRAM renderers (called during forced blank or VBlank)
@ ============================================================================

@ Update PALRAM slots 14 and 15 to arrival default or history-specific village accent.
apply_palette_accent:
    push {r0-r3, lr}
    ldr r0, [r5, #0x00]        @ stage
    cmp r0, #4
    movlo r1, #0
    ldrhs r1, [r5, #0x1c]      @ history_id
    addhs r1, r1, #1
    ldr r2, =accent_table
    add r2, r2, r1, lsl #2     @ 4 bytes per entry (2 x u16)
    ldr r3, =(PALRAM_BASE + 14 * 2)
    ldrh r0, [r2, #0]
    strh r0, [r3, #0]
    ldrh r0, [r2, #2]
    strh r0, [r3, #2]
    pop {r0-r3, pc}

@ Draw BG0 18x9 viewport (cols 6..23, rows 1..9 = 162 tiles = 324 B).
@ Stage 0..3: live tactical crossing board; Stage 4..5: distinct return-village map.
draw_board:
    push {r0-r4, r8-r10, lr}
    ldr r0, [r5, #0x00]
    cmp r0, #4
    bhs draw_return_village

    @ Tactical crossing board (rows 0..8, cols 0..17 inside BG0 viewport).
    ldr r8, [r5, #0x04]        @ party_lane (0..2)
    ldr r9, [r5, #0x08]        @ hazard_lane (0..2)
    ldr r10, [r5, #0x00]       @ stage (0..3)
    mov r1, #0                 @ r = 0..8
board_row_loop:
    ldr r0, =VRAM_BG0_MAP
    add r2, r1, #1             @ screen row = 1 + r
    add r0, r0, r2, lsl #6
    add r0, r0, #12            @ col 6 * 2
    mov r2, #0                 @ c = 0..17
board_col_loop:
    @ Determine lane band: rows 1..2 -> lane 0 (Brace), 4..5 -> lane 1 (Relay), 7..8 -> lane 2 (Anchor).
    mov r3, #0                 @ default TileClear (shows separated BG1 water)
    cmp r2, #2
    movlo r3, #3               @ left shore bank
    blo board_write_tile
    cmp r2, #16
    movhs r3, #3               @ right shore bank
    bhs board_write_tile

    @ Mid-river lanes (cols 2..15)
    cmp r1, #1
    beq lane0_tile
    cmp r1, #2
    beq lane0_tile
    cmp r1, #4
    beq lane1_tile
    cmp r1, #5
    beq lane1_tile
    cmp r1, #7
    beq lane2_tile
    cmp r1, #8
    beq lane2_tile
    b board_write_tile

lane0_tile:
    mov r4, #0                 @ lane index 0
    mov r3, #4                 @ TileBraceLane
    b lane_overlay
lane1_tile:
    mov r4, #1                 @ lane index 1
    mov r3, #5                 @ TileRelayLane
    b lane_overlay
lane2_tile:
    mov r4, #2                 @ lane index 2
    mov r3, #6                 @ TileAnchorLane

lane_overlay:
    @ Overlay hazard telegraph on hazard_lane across cols 8..11 during crossing (stage 0..1).
    cmp r10, #2
    bhs check_choice_overlay
    cmp r4, r9
    bne check_party_overlay
    cmp r2, #8
    blo check_party_overlay
    cmp r2, #12
    bhs check_party_overlay
    mov r3, #7                 @ TileHazard telegraph
    b board_write_tile

check_party_overlay:
    cmp r4, r8
    bne board_write_tile
    cmp r2, #4
    blo board_write_tile
    cmp r2, #6
    bhs board_write_tile
    mov r3, #8                 @ TileParty token
    b board_write_tile

check_choice_overlay:
    @ Stage 2 (Gate) / Stage 3 (Aid): party reached far bank (col 13), show Gate/Aid preview markers.
    cmp r4, r8
    bne check_preview_marker
    cmp r2, #13
    moveq r3, #8               @ TileParty on far bank
    beq board_write_tile
check_preview_marker:
    cmp r2, #9
    blo board_write_tile
    cmp r2, #11
    bhs board_write_tile
    ldr r4, [r5, #0x30]        @ choice_cursor (0 or 1)
    cmp r1, #2
    bne check_lower_preview
    cmp r4, #0
    moveq r3, #9               @ Ferry / Reserve highlight
    b board_write_tile
check_lower_preview:
    cmp r1, #7
    bne board_write_tile
    cmp r4, #1
    moveq r3, #10              @ Seeds / Convoy highlight

board_write_tile:
    strh r3, [r0], #2
    add r2, r2, #1
    cmp r2, #18
    blo board_col_loop
    add r1, r1, #1
    cmp r1, #9
    blo board_row_loop
    pop {r0-r4, r8-r10, pc}

draw_return_village:
    @ Blit one of 4 pairwise-distinct 18x9 return-village layouts from ROM.
    ldr r1, [r5, #0x1c]        @ history_id (0..3)
    mov r2, #162
    ldr r3, =village_maps
    mla r3, r1, r2, r3
    mov r1, #0                 @ r = 0..8
vil_row_loop:
    ldr r0, =VRAM_BG0_MAP
    add r2, r1, #1
    add r0, r0, r2, lsl #6
    add r0, r0, #12            @ col 6 * 2
    mov r2, #18
vil_col_loop:
    ldrb r4, [r3], #1
    strh r4, [r0], #2
    subs r2, r2, #1
    bne vil_col_loop
    add r1, r1, #1
    cmp r1, #9
    blo vil_row_loop
    pop {r0-r4, r8-r10, pc}

@ Draw BG2 22x6 Pocket Field Journal & HUD interior (rows 12..17, cols 4..25 = 264 B).
draw_hud:
    push {r0-r4, r8-r10, lr}
    @ First clear 22x6 interior to TileHudPanel (13).
    mov r1, #12
hud_clr_row:
    ldr r0, =VRAM_BG2_MAP
    add r0, r0, r1, lsl #6
    add r0, r0, #8             @ col 4 * 2
    mov r2, #22
    mov r3, #13                @ TileHudPanel
hud_clr_col:
    strh r3, [r0], #2
    subs r2, r2, #1
    bne hud_clr_col
    add r1, r1, #1
    cmp r1, #18
    blo hud_clr_row

    @ Row 12: Stage progress bar (cols 4..9), Supply pips (cols 12..16), Delay pips (cols 18..19), Tokens4 mark (cols 23..25).
    ldr r0, =(VRAM_BG2_MAP + (12 * 32 + 4) * 2)
    ldr r4, [r5, #0x00]        @ stage (0..5)
    mov r1, #0
hud_stage_pips:
    cmp r1, r4
    movls r2, #17              @ TileBadgeGreen
    movhi r2, #16              @ TileBadgeOff
    strh r2, [r0], #2
    add r1, r1, #1
    cmp r1, #6
    blo hud_stage_pips

    ldr r0, =(VRAM_BG2_MAP + (12 * 32 + 12) * 2)
    ldr r4, [r5, #0x20]        @ supply (0..5)
    mov r1, #0
hud_supply_pips:
    cmp r1, r4
    movlo r2, #18              @ TileBadgeYellow
    movhs r2, #16              @ TileBadgeOff
    strh r2, [r0], #2
    add r1, r1, #1
    cmp r1, #5
    blo hud_supply_pips

    ldr r0, =(VRAM_BG2_MAP + (12 * 32 + 18) * 2)
    ldr r4, [r5, #0x24]        @ delay_cycles
    mov r1, #0
hud_delay_pips:
    cmp r1, r4
    movlo r2, #20              @ TileBadgeOrange
    movhs r2, #16
    strh r2, [r0], #2
    add r1, r1, #1
    cmp r1, #2
    blo hud_delay_pips

    @ Tokens4 family mark glyph (3 original tiles, non-intrusive corner byline).
    ldr r0, =(VRAM_BG2_MAP + (12 * 32 + 23) * 2)
    mov r1, #21
    strh r1, [r0, #0]
    mov r1, #22
    strh r1, [r0, #2]
    mov r1, #23
    strh r1, [r0, #4]

    @ Row 14: Pocket Field Journal 4 slots (cols 5, 9, 13, 17) + active cursor arrow on row 15.
    ldr r8, [r5, #0x28]        @ journal_flags
    ldr r9, [r5, #0x2c]        @ journal_cursor (0..3)
    mov r1, #0
hud_journal_loop:
    mov r2, #1
    lsl r2, r2, r1
    tst r8, r2
    movne r3, #17              @ witnessed clue = green badge
    moveq r3, #16              @ empty slot = outline
    ldr r0, =(VRAM_BG2_MAP + (14 * 32 + 5) * 2)
    add r0, r0, r1, lsl #3     @ stride 4 tiles = 8 bytes
    strh r3, [r0]
    cmp r1, r9
    bne hud_journal_next
    ldr r0, =(VRAM_BG2_MAP + (15 * 32 + 5) * 2)
    add r0, r0, r1, lsl #3
    mov r3, #15                @ TileCursor
    strh r3, [r0]
hud_journal_next:
    add r1, r1, #1
    cmp r1, #4
    blo hud_journal_loop

    @ Row 16: Model toggle badge (col 5), Look-back 3-step bar (cols 8..10), Status badge (col 13), Class pip (cols 16..18), Visits badge (col 22).
    ldr r0, =(VRAM_BG2_MAP + (16 * 32 + 5) * 2)
    ldr r1, [r5, #0x40]        @ model_enabled
    cmp r1, #0
    movne r2, #19              @ cyan = model ON
    moveq r2, #16              @ outline = model OFF
    strh r2, [r0]

    ldr r0, =(VRAM_BG2_MAP + (16 * 32 + 8) * 2)
    ldr r4, [r5, #0x50]        @ lb_step (0..3)
    mov r1, #0
hud_lb_steps:
    cmp r1, r4
    movlo r2, #19              @ completed slice pip
    movhs r2, #16
    strh r2, [r0], #2
    add r1, r1, #1
    cmp r1, #3
    blo hud_lb_steps

    ldr r0, =(VRAM_BG2_MAP + (16 * 32 + 13) * 2)
    ldr r1, [r5, #0x4c]        @ lb_status
    mov r2, #16
    cmp r1, #LB_STATUS_AUTH
    moveq r2, #17
    cmp r1, #LB_STATUS_STEP
    moveq r2, #18
    cmp r1, #LB_STATUS_MLOK
    moveq r2, #19
    cmp r1, #LB_STATUS_LATE
    moveq r2, #20
    cmp r1, #LB_STATUS_ABST
    moveq r2, #18
    cmp r1, #LB_STATUS_CANC
    moveq r2, #20
    strh r2, [r0]

    ldr r0, =(VRAM_BG2_MAP + (16 * 32 + 16) * 2)
    ldr r4, [r5, #0x54]        @ lb_class (0..3)
    mov r1, #1
hud_lb_class:
    cmp r1, r4
    moveq r2, #18
    movne r2, #16
    strh r2, [r0], #2
    add r1, r1, #1
    cmp r1, #4
    blo hud_lb_class

    ldr r0, =(VRAM_BG2_MAP + (16 * 32 + 22) * 2)
    ldr r1, [r5, #0x38]        @ visits
    cmp r1, #0
    movne r2, #17
    moveq r2, #16
    strh r2, [r0]

    pop {r0-r4, r8-r10, pc}

.ltorg

@ ============================================================================
@ Read-only ROM tables: weights, audio motifs, RGB555 palette, tiles, village maps
@ ============================================================================
.align 4
lb_weights:
    @ Class 0 (ferry-landing / brace): [-3, -4, -2, -3, 6, 0]
    .word -3, -4, -2, -3, 6, 0
    @ Class 1 (seed-terrace / anchor): [3, 4, -1, 3, 6, 0]
    .word  3,  4, -1,  3, 6, 0
    @ Class 2 (convoy / relay):        [0, 1, 6, 0, 7, 1]
    .word  0,  1,  6,  0, 7, 1

.align 2
audio_motif_table:
    .hword 0x8400, 0xc280      @ 0: Arrival
    .hword 0x8620, 0xd280      @ 1: H0 Ferry + Reserve
    .hword 0x8590, 0xb380      @ 2: H1 Ferry + Convoy
    .hword 0x8680, 0xd240      @ 3: H2 Seeds + Reserve
    .hword 0x8530, 0xb340      @ 4: H3 Seeds + Convoy

.align 2
accent_table:
    .hword 0x5294, 0x6318      @ 0: Arrival default
    .hword 0x03df, 0x7f54      @ 1: H0 Ferry + Reserve
    .hword 0x029f, 0x6a90      @ 2: H1 Ferry + Convoy
    .hword 0x03ea, 0x4f7c      @ 3: H2 Seeds + Reserve
    .hword 0x2774, 0x5b58      @ 4: H3 Seeds + Convoy

.align 2
bg_palette:
    .hword 0x0000              @ 0: transparent
    .hword 0x3903              @ 1: deep river water A
    .hword 0x4145              @ 2: river water ripple B
    .hword 0x1084              @ 3: dark stone/iron shadow
    .hword 0x5ad6              @ 4: sunlit stone dike (Brace)
    .hword 0x2299              @ 5: warm timber/rope (Relay/Anchor)
    .hword 0x03e0              @ 6: bright green safe/sprouts
    .hword 0x03ff              @ 7: bright yellow party token
    .hword 0x01df              @ 8: high-contrast orange-red hazard
    .hword 0x7fe0              @ 9: bright cyan relay/model
    .hword 0x7fff              @ 10: pure white cursor/mark
    .hword 0x0c42              @ 11: deep navy HUD panel
    .hword 0x3def              @ 12: muted stone HUD frame
    .hword 0x02bf              @ 13: warm amber anchor/lantern
    .hword 0x5294              @ 14: dynamic return-village accent A
    .hword 0x6318              @ 15: dynamic return-village accent B

@ 24 shared 4bpp tiles (32 bytes each = 768 bytes total).
.align 4
tile_dict:
    @ Tile 0: TileClear (transparent)
    .word 0x00000000, 0x00000000, 0x00000000, 0x00000000
    .word 0x00000000, 0x00000000, 0x00000000, 0x00000000
    @ Tile 1: TileWaterA
    .word 0x11111111, 0x11222111, 0x11111111, 0x11111111
    .word 0x11111111, 0x11112211, 0x11111111, 0x11111111
    @ Tile 2: TileWaterB
    .word 0x11111111, 0x11111111, 0x12211111, 0x11111111
    .word 0x11111111, 0x11111111, 0x11122211, 0x11111111
    @ Tile 3: TileShore
    .word 0x44444444, 0x43444344, 0x33333333, 0x34433443
    .word 0x33333333, 0x44344434, 0x33333333, 0x33333333
    @ Tile 4: TileBraceLane (North Dike stone parapet)
    .word 0x66666666, 0x44444444, 0x43444344, 0x44444444
    .word 0x33333333, 0x44344434, 0x44444444, 0x33333333
    @ Tile 5: TileRelayLane (Center Span rope pulley bridge)
    .word 0x00000000, 0x99999999, 0x50550550, 0x55555555
    .word 0x55555555, 0x50550550, 0x99999999, 0x00000000
    @ Tile 6: TileAnchorLane (South Pilings timber mooring)
    .word 0x00dd0000, 0x55555555, 0x53555355, 0x55dd55dd
    .word 0x55555555, 0x53555355, 0x00550055, 0x00000000
    @ Tile 7: TileHazard (Orange-red surge warning chevron)
    .word 0x08800880, 0x88008800, 0x80088008, 0x00880088
    .word 0x08800880, 0x88008800, 0x80088008, 0x00880088
    @ Tile 8: TileParty (Yellow crossing token + white center)
    .word 0x00077000, 0x00777700, 0x077aa770, 0x77aaaa77
    .word 0x77aaaa77, 0x077aa770, 0x00777700, 0x00077000
    @ Tile 9: TileFerryDock (Ferry hull & sail using accent 14)
    .word 0x000aa000, 0x00aaa000, 0x0aaaa000, 0x000a0000
    .word 0xeeeeeeee, 0x0eeeeee0, 0x55555555, 0x53555355
    @ Tile 10: TileSeedBed (Sprouting terrace rows using green 6 & accent 14/15)
    .word 0x06060606, 0x66666666, 0xeeeeeeee, 0xffffffff
    .word 0x06060606, 0x66666666, 0xeeeeeeee, 0xffffffff
    @ Tile 11: TileConvoyCart (Lantern / supply crate using amber 13 & accent 14)
    .word 0x00dddd00, 0x0deeeed0, 0x0deaaed0, 0x0deeeed0
    .word 0x33333333, 0x3d333d33, 0x03300330, 0x00000000
    @ Tile 12: TileVillageRoof (Cottage / boathouse using accents 14 & 15)
    .word 0x000ee000, 0x00eeee00, 0x0eeeeee0, 0xeeeeeeee
    .word 0x0ff77ff0, 0x0ff77ff0, 0x0ffffff0, 0x33333333
    @ Tile 13: TileHudPanel (solid deep navy 11)
    .word 0xbbbbbbbb, 0xbbbbbbbb, 0xbbbbbbbb, 0xbbbbbbbb
    .word 0xbbbbbbbb, 0xbbbbbbbb, 0xbbbbbbbb, 0xbbbbbbbb
    @ Tile 14: TileHudFrame (muted stone 12 frame)
    .word 0xcccccccc, 0xcbbbbbbc, 0xcbbbbbbc, 0xcbbbbbbc
    .word 0xcbbbbbbc, 0xcbbbbbbc, 0xcbbbbbbc, 0xcccccccc
    @ Tile 15: TileCursor (crisp white upward pointer on navy)
    .word 0xbbbaabbb, 0xbbaaaabb, 0xbaaaaaab, 0xbbbaabbb
    .word 0xbbbaabbb, 0xbbbbbbbb, 0xbbbbbbbb, 0xbbbbbbbb
    @ Tile 16: TileBadgeOff (muted outline slot)
    .word 0xbbbbbbbb, 0xbccccccb, 0xbcbbbbcb, 0xbcbbbbcb
    .word 0xbcbbbbcb, 0xbcbbbbcb, 0xbccccccb, 0xbbbbbbbb
    @ Tile 17: TileBadgeGreen
    .word 0xbbbbbbbb, 0xb666666b, 0xb666666b, 0xb666666b
    .word 0xb666666b, 0xb666666b, 0xb666666b, 0xbbbbbbbb
    @ Tile 18: TileBadgeYellow
    .word 0xbbbbbbbb, 0xb777777b, 0xb777777b, 0xb777777b
    .word 0xb777777b, 0xb777777b, 0xb777777b, 0xbbbbbbbb
    @ Tile 19: TileBadgeCyan
    .word 0xbbbbbbbb, 0xb999999b, 0xb999999b, 0xb999999b
    .word 0xb999999b, 0xb999999b, 0xb999999b, 0xbbbbbbbb
    @ Tile 20: TileBadgeOrange
    .word 0xbbbbbbbb, 0xb888888b, 0xb888888b, 0xb888888b
    .word 0xb888888b, 0xb888888b, 0xb888888b, 0xbbbbbbbb
    @ Tile 21: TileMarkLeft (Tokens4 family mark left glyph)
    .word 0xbbbbbbbb, 0xbaaaaaab, 0xbbbaabbb, 0xbbbaabbb
    .word 0xbbbaabbb, 0xb999999b, 0xbbbbbbbb, 0xbbbbbbbb
    @ Tile 22: TileMarkMid (Tokens4 family mark center '4' glyph)
    .word 0xbbbbbbbb, 0xb77bb77b, 0xb77bb77b, 0xb777777b
    .word 0xbbbbb77b, 0xb999999b, 0xbbbbbbbb, 0xbbbbbbbb
    @ Tile 23: TileMarkRight (Tokens4 family mark right glyph)
    .word 0xbbbbbbbb, 0xbaaaabbb, 0xbaabbbbb, 0xbaaaabbb
    .word 0xbaabbbbb, 0xb999999b, 0xbbbbbbbb, 0xbbbbbbbb

@ Four pairwise-distinct 18x9 return-village layouts (4 * 162 = 648 bytes).
.align 4
village_maps:
    @ H0: Ferry + Reserve (expanded ferry piers, full reserve crates, cottages)
    .byte 3, 3, 12, 12, 3, 3, 0, 0, 0, 0, 0, 0, 3, 12, 12, 3, 3, 3
    .byte 3, 3, 3, 3, 3, 9, 9, 0, 0, 0, 0, 9, 9, 3, 3, 3, 3, 3
    .byte 3, 11, 11, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 3, 11, 3, 3
    .byte 3, 3, 3, 0, 0, 0, 9, 0, 0, 0, 9, 0, 0, 0, 0, 3, 3, 3
    .byte 3, 3, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 3, 3
    .byte 3, 3, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 3, 3
    .byte 3, 11, 3, 3, 6, 6, 6, 0, 0, 0, 6, 6, 6, 3, 3, 11, 3, 3
    .byte 3, 3, 12, 3, 3, 3, 0, 0, 0, 0, 0, 0, 3, 3, 12, 3, 3, 3
    .byte 3, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3

    @ H1: Ferry + Convoy (ferry piers + long lantern convoy across center span)
    .byte 3, 3, 12, 3, 3, 3, 0, 0, 0, 0, 0, 0, 3, 3, 12, 3, 3, 3
    .byte 3, 3, 3, 3, 9, 9, 0, 0, 0, 0, 0, 0, 9, 9, 3, 3, 3, 3
    .byte 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 3, 3
    .byte 3, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 3
    .byte 3, 3, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 3, 3
    .byte 3, 3, 0, 0, 0, 9, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 3, 3
    .byte 3, 3, 3, 6, 6, 6, 6, 0, 0, 0, 6, 6, 6, 6, 3, 3, 3, 3
    .byte 3, 12, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0, 3, 3, 3, 12, 3, 3
    .byte 3, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3

    @ H2: Seeds + Reserve (lush sprouting seed terraces + reserve crates)
    .byte 3, 10, 10, 10, 10, 3, 0, 0, 0, 0, 0, 0, 3, 10, 10, 10, 10, 3
    .byte 3, 10, 10, 10, 10, 3, 0, 0, 0, 0, 0, 0, 3, 10, 10, 10, 10, 3
    .byte 3, 3, 12, 11, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 11, 12, 3, 3
    .byte 3, 10, 10, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 10, 10, 3
    .byte 3, 3, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 3, 3
    .byte 3, 10, 10, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 10, 10, 3
    .byte 3, 10, 10, 11, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 11, 10, 10, 3
    .byte 3, 3, 12, 3, 3, 3, 0, 0, 0, 0, 0, 0, 3, 3, 3, 12, 3, 3
    .byte 3, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3

    @ H3: Seeds + Convoy (sprouting terraces + lantern convoy line along pilings)
    .byte 3, 10, 10, 10, 3, 3, 0, 0, 0, 0, 0, 0, 3, 3, 10, 10, 10, 3
    .byte 3, 10, 10, 10, 3, 12, 0, 0, 0, 0, 0, 0, 12, 3, 10, 10, 10, 3
    .byte 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 3, 3
    .byte 3, 10, 10, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 3, 10, 10, 3
    .byte 3, 3, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 3, 3
    .byte 3, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 3
    .byte 3, 10, 10, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 10, 10, 3
    .byte 3, 3, 12, 3, 3, 3, 0, 0, 0, 0, 0, 0, 3, 3, 3, 12, 3, 3
    .byte 3, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3
