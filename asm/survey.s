.syntax unified
.cpu arm7tdmi
.arm
.text
.global _start
_start:
    b start
    .space 188                 @ No proprietary boot logo. Skip BIOS only.

@ Optional Low Water GBA baked-camera tide survey (#5):
@ Mode 0 tiled background reusing one shared 24-tile 4bpp dictionary (768 B)
@ across 8 fixed 16x10 baked crossing views (1,280 B), with separated BG1 water,
@ BG0 baked crossing/railing/stepping stones, and BG2 live HUD/field journal.
@
@ Hardware layout (GBATEK Mode 0):
@   DISPCNT (0x04000000) = 0x0700 (Mode 0, BG0 + BG1 + BG2 enabled)
@   BG0CNT  (0x04000008) = 0x0901 (charblock 0, screenblock 9 = 0x06004800, prio 1: baked crossing)
@   BG1CNT  (0x0400000A) = 0x0802 (charblock 0, screenblock 8 = 0x06004000, prio 2: separated water)
@   BG2CNT  (0x0400000C) = 0x0A00 (charblock 0, screenblock 10 = 0x06005000, prio 0: live HUD)
@
@ Explicit IWRAM state layout (0x03000000..0x0300003F, 64 bytes total):
@   +0x00 (u32): mode (0=Outside, 1=Orbit, 2=Journal)
@   +0x04 (u32): angle (0..7)
@   +0x08 (u32): tide_level (fixed = 1; turning changes visibility, not tide)
@   +0x0C (u32): landmark_noted (0=no, 1=yes)
@   +0x10 (u32): clue_count (0 or 1; strictly idempotent)
@   +0x14 (u32): route_cursor (0=NorthPier, 1=SouthStones, 2=WestBridge)
@   +0x18 (u32): chosen_route (0=none, 1=NorthPier, 2=SouthStones, 3=WestBridge)
@   +0x1C (u32): journal_refusals (premature journal confirms refused)
@   +0x20 (u32): leave_count (number of leave cycles)
@   +0x24 (u32): trans_frames (0..2 modest turn settle frames)
@   +0x28 (u32): trans_dir (0, 1=+right, -1=left)
@   +0x2C (u32): prev_pad (active-high previous keypad bits)
@   +0x30 (u32): frame_count (monotonic VBlank counter)
@   +0x34 (u32): vblank_write_bytes (VRAM bytes written on last VBlank)
@   +0x38 (u32): peak_vblank_bytes (high-water VRAM bytes/VBlank)
@   +0x3C (u32): dirty_flags (bit 0 = BG0 view dirty, bit 1 = BG2 HUD dirty)

@ Keypad bits (active-high after inverting KEYINPUT 0x04000130):
@   A=0x01, B=0x02, Select=0x04, Start=0x08, Right=0x10, Left=0x20, Up=0x40, Down=0x80

.equ IWRAM_BASE,    0x03000000
.equ IO_BASE,       0x04000000
.equ KEYINPUT,      0x04000130
.equ PALRAM_BASE,   0x05000000
.equ VRAM_TILES,    0x06000000
.equ VRAM_BG1_MAP,  0x06004000
.equ VRAM_BG0_MAP,  0x06004800
.equ VRAM_BG2_MAP,  0x06005000

.equ MODE_OUTSIDE,  0
.equ MODE_ORBIT,    1
.equ MODE_JOURNAL,  2
.equ CLUE_ANGLE,    3

start:
    ldr sp, =0x03007f00
    mov r5, #IWRAM_BASE
    mov r6, #IO_BASE
    ldr r7, =KEYINPUT

    @ Forced blank while loading shared palette, 24 shared 4bpp tiles, and BG maps.
    mov r0, #0x80
    strh r0, [r6]

    @ Zero-initialize all 64 bytes of IWRAM state, then set fixed tide_level = 1.
    bl reset_state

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
    mov r2, #1024              @ 2,048 bytes (BG0) + 2,048 bytes (BG2) = 1,024 words
clear_maps:
    str r1, [r0], #4
    subs r2, r2, #1
    bne clear_maps

    @ Fill separated BG1 water backdrop (screenblock 8, 32x20 tiles) once at boot.
    @ Camera turns never rewrite BG1 map entries.
    ldr r0, =VRAM_BG1_MAP
    mov r1, #0                 @ row 0..19
fill_water_row:
    mov r2, #0                 @ col 0..31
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

    @ Draw static BG2 HUD frame (rows 13..18, cols 6..23) once during blank.
    ldr r0, =(VRAM_BG2_MAP + (13 * 32 + 6) * 2)
    mov r1, #16                @ TileHudFrame
    mov r2, #18
hud_top_border:
    strh r1, [r0], #2
    subs r2, r2, #1
    bne hud_top_border

    mov r8, #14
hud_fill_rows:
    ldr r0, =VRAM_BG2_MAP
    add r0, r0, r8, lsl #6     @ row * 64
    add r0, r0, #12            @ col 6 * 2
    mov r1, #15                @ TileHudPanel
    mov r2, #18
hud_fill_col:
    strh r1, [r0], #2
    subs r2, r2, #1
    bne hud_fill_col
    add r8, r8, #1
    cmp r8, #18
    blo hud_fill_rows

    ldr r0, =(VRAM_BG2_MAP + (18 * 32 + 6) * 2)
    mov r1, #16                @ TileHudFrame
    mov r2, #18
hud_bot_border:
    strh r1, [r0], #2
    subs r2, r2, #1
    bne hud_bot_border

    @ Configure Mode 0 background control registers and zero scroll offsets.
    ldr r0, =0x0901            @ BG0: charblock 0, screenblock 9, prio 1 (baked views)
    strh r0, [r6, #0x08]
    ldr r0, =0x0802            @ BG1: charblock 0, screenblock 8, prio 2 (separated water)
    strh r0, [r6, #0x0a]
    ldr r0, =0x0a00            @ BG2: charblock 0, screenblock 10, prio 0 (live HUD)
    strh r0, [r6, #0x0c]
    mov r0, #0
    strh r0, [r6, #0x10]       @ BG0HOFS
    strh r0, [r6, #0x12]       @ BG0VOFS
    strh r0, [r6, #0x14]       @ BG1HOFS
    strh r0, [r6, #0x16]       @ BG1VOFS
    strh r0, [r6, #0x18]       @ BG2HOFS (locked at 0)
    strh r0, [r6, #0x1a]       @ BG2VOFS (locked at 0)

    @ Paint initial view (angle 0) and live HUD before enabling display.
    bl blit_view
    bl draw_hud
    mov r0, #0
    str r0, [r5, #0x34]        @ reset VBlank write telemetry after cold boot init
    str r0, [r5, #0x38]
    str r0, [r5, #0x3c]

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

    @ 1. Poll keypad edges every VBlank (never locked out during transitions).
    ldrh r0, [r7]
    mvn r0, r0
    and r0, r0, #0xff
    ldr r1, [r5, #0x2c]        @ prev_pad
    bic r2, r0, r1             @ rising edges
    str r0, [r5, #0x2c]
    cmp r2, #0
    blne handle_input

    @ 2. Step modest 2-frame horizontal settle transition on BG0/BG1 only (BG2 stays 0).
    bl update_scroll

    @ 3. Perform dirty VRAM writes strictly inside VBlank and record exact byte count.
    mov r9, #0                 @ vblank_write_bytes accumulator
    ldr r10, [r5, #0x3c]       @ dirty_flags
    tst r10, #1
    beq check_hud_dirty
    bl blit_view
    add r9, r9, #320           @ 16x10 * 2 B = 320 B
check_hud_dirty:
    tst r10, #2
    beq finish_vblank
    bl draw_hud
    add r9, r9, #128           @ 2 HUD rows * 32 tiles * 2 B = 128 B
finish_vblank:
    mov r0, #0
    str r0, [r5, #0x3c]        @ clear dirty_flags
    str r9, [r5, #0x34]        @ vblank_write_bytes
    ldr r1, [r5, #0x38]        @ peak_vblank_bytes
    cmp r9, r1
    strhi r9, [r5, #0x38]

    @ 4. Increment monotonic frame counter.
    ldr r0, [r5, #0x30]
    add r0, r0, #1
    str r0, [r5, #0x30]
    b main_loop

@ Zero all 64 bytes of IWRAM state and initialize fixed tide_level = 1.
reset_state:
    mov r0, #0
    mov r1, #0
zero_state_loop:
    str r0, [r5, r1]
    add r1, r1, #4
    cmp r1, #64
    blo zero_state_loop
    mov r0, #1
    str r0, [r5, #0x08]        @ tide_level = 1 (fixed invariant)
    mov r0, #3
    str r0, [r5, #0x3c]        @ dirty_flags = BG0 | BG2
    bx lr

@ Authoritative game logic (r2 = rising keypad edges; never mutates tide_level).
handle_input:
    @ Start performs a full clean reset (preserving current prev_pad to block held keys).
    tst r2, #0x08
    beq check_mode
    ldr r3, [r5, #0x2c]        @ preserve current pad across reset
    mov r0, #0
    mov r1, #0
start_zero_loop:
    str r0, [r5, r1]
    add r1, r1, #4
    cmp r1, #64
    blo start_zero_loop
    mov r0, #1
    str r0, [r5, #0x08]        @ tide_level = 1 (fixed)
    str r3, [r5, #0x2c]        @ keep prev_pad so held directions do not fire
    mov r0, #3
    str r0, [r5, #0x3c]        @ redraw view 0 and HUD
    bx lr

check_mode:
    ldr r0, [r5, #0x00]        @ mode
    cmp r0, #MODE_OUTSIDE
    beq mode_outside
    cmp r0, #MODE_ORBIT
    beq mode_orbit
    b mode_journal

mode_outside:
    @ A enters (or reopens) the crossing without clearing landmark_noted or chosen_route.
    tst r2, #0x01
    bxeq lr
    mov r0, #MODE_ORBIT
    str r0, [r5, #0x00]
    mov r0, #0
    str r0, [r5, #0x04]        @ angle = 0
    str r0, [r5, #0x24]        @ trans_frames = 0
    str r0, [r5, #0x28]        @ trans_dir = 0
    mov r0, #3
    str r0, [r5, #0x3c]        @ redraw BG0 and BG2
    bx lr

mode_orbit:
    @ B leaves the crossing cleanly, preserving landmark_noted, clue_count, chosen_route.
    tst r2, #0x02
    beq orbit_check_select
    mov r0, #MODE_OUTSIDE
    str r0, [r5, #0x00]
    mov r0, #0
    str r0, [r5, #0x04]
    str r0, [r5, #0x24]
    str r0, [r5, #0x28]
    ldr r0, [r5, #0x20]        @ leave_count++
    add r0, r0, #1
    str r0, [r5, #0x20]
    mov r0, #3
    str r0, [r5, #0x3c]
    bx lr

orbit_check_select:
    @ Select opens the field journal (game owns journal gate).
    tst r2, #0x04
    beq orbit_check_right
    mov r0, #MODE_JOURNAL
    str r0, [r5, #0x00]
    mov r0, #0
    str r0, [r5, #0x24]
    str r0, [r5, #0x28]
    ldr r0, [r5, #0x3c]
    orr r0, r0, #2
    str r0, [r5, #0x3c]
    bx lr

orbit_check_right:
    @ Right orbits clockwise (+1 mod 8) with modest 2-frame scroll settle.
    tst r2, #0x10
    beq orbit_check_left
    ldr r0, [r5, #0x04]
    add r0, r0, #1
    and r0, r0, #7
    str r0, [r5, #0x04]
    mov r0, #2
    str r0, [r5, #0x24]        @ trans_frames = 2
    mov r0, #1
    str r0, [r5, #0x28]        @ trans_dir = +1
    mov r0, #3
    str r0, [r5, #0x3c]
    bx lr

orbit_check_left:
    @ Left orbits counter-clockwise (-1 mod 8) with modest 2-frame scroll settle.
    tst r2, #0x20
    beq orbit_check_action
    ldr r0, [r5, #0x04]
    sub r0, r0, #1
    and r0, r0, #7
    str r0, [r5, #0x04]
    mov r0, #2
    str r0, [r5, #0x24]        @ trans_frames = 2
    mvn r0, #0                 @ trans_dir = -1
    str r0, [r5, #0x28]
    mov r0, #3
    str r0, [r5, #0x3c]
    bx lr

orbit_check_action:
    @ A notes the landmark ONLY when facing the unoccluded Southeast angle (angle == 3).
    @ Strictly idempotent: clue_count stays 1 on repeat presses or reopens.
    tst r2, #0x01
    bxeq lr
    ldr r0, [r5, #0x04]
    cmp r0, #CLUE_ANGLE
    bxne lr
    ldr r0, [r5, #0x0c]        @ landmark_noted
    cmp r0, #0
    bxne lr
    mov r0, #1
    str r0, [r5, #0x0c]        @ landmark_noted = 1
    str r0, [r5, #0x10]        @ clue_count = 1 (never duplicates)
    ldr r0, [r5, #0x3c]
    orr r0, r0, #2
    str r0, [r5, #0x3c]
    bx lr

mode_journal:
    @ B or Select closes the field journal back to ModeOrbit.
    tst r2, #0x06
    beq journal_check_up
    mov r0, #MODE_ORBIT
    str r0, [r5, #0x00]
    ldr r0, [r5, #0x3c]
    orr r0, r0, #2
    str r0, [r5, #0x3c]
    bx lr

journal_check_up:
    @ Up cycles route_cursor (0..2) while no route has been committed yet.
    tst r2, #0x40
    beq journal_check_down
    ldr r0, [r5, #0x18]        @ chosen_route
    cmp r0, #0
    bxne lr
    ldr r0, [r5, #0x14]        @ route_cursor
    cmp r0, #0
    moveq r0, #2
    subne r0, r0, #1
    str r0, [r5, #0x14]
    ldr r0, [r5, #0x3c]
    orr r0, r0, #2
    str r0, [r5, #0x3c]
    bx lr

journal_check_down:
    @ Down cycles route_cursor (0..2) while no route has been committed yet.
    tst r2, #0x80
    beq journal_check_confirm
    ldr r0, [r5, #0x18]        @ chosen_route
    cmp r0, #0
    bxne lr
    ldr r0, [r5, #0x14]
    add r0, r0, #1
    cmp r0, #3
    movhs r0, #0
    str r0, [r5, #0x14]
    ldr r0, [r5, #0x3c]
    orr r0, r0, #2
    str r0, [r5, #0x3c]
    bx lr

journal_check_confirm:
    @ A commits chosen_route = route_cursor + 1 ONLY if landmark_noted == 1 and uncommitted.
    tst r2, #0x01
    bxeq lr
    ldr r0, [r5, #0x18]        @ chosen_route
    cmp r0, #0
    bxne lr
    ldr r0, [r5, #0x0c]        @ landmark_noted
    cmp r0, #0
    bne journal_commit
    @ Premature route commit refused!
    ldr r0, [r5, #0x1c]
    add r0, r0, #1
    str r0, [r5, #0x1c]
    ldr r0, [r5, #0x3c]
    orr r0, r0, #2
    str r0, [r5, #0x3c]
    bx lr
journal_commit:
    ldr r0, [r5, #0x14]        @ route_cursor (0..2)
    add r0, r0, #1             @ 1=North, 2=SouthStones, 3=WestBridge
    str r0, [r5, #0x18]
    ldr r0, [r5, #0x3c]
    orr r0, r0, #2
    str r0, [r5, #0x3c]
    bx lr

@ Apply modest horizontal parallax transition on BG0/BG1 while BG2 stays locked at 0.
update_scroll:
    ldr r0, [r5, #0x24]        @ trans_frames (0..2)
    cmp r0, #0
    bne scroll_active
    mov r1, #0
    strh r1, [r6, #0x10]       @ BG0HOFS = 0
    strh r1, [r6, #0x14]       @ BG1HOFS = 0
    strh r1, [r6, #0x18]       @ BG2HOFS = 0 (always)
    bx lr
scroll_active:
    ldr r1, [r5, #0x28]        @ trans_dir (+1 or -1)
    ldr r4, =0x1ff
    mov r2, r0, lsl #1         @ magnitude = trans_frames * 2 (4 then 2 px on BG0)
    mul r3, r1, r2
    and r3, r3, r4
    strh r3, [r6, #0x10]       @ BG0HOFS
    mul r3, r1, r0             @ half parallax (2 then 1 px on separated BG1 water)
    and r3, r3, r4
    strh r3, [r6, #0x14]       @ BG1HOFS
    mov r3, #0
    strh r3, [r6, #0x18]       @ BG2HOFS stays strictly 0
    sub r0, r0, #1
    str r0, [r5, #0x24]
    bx lr

@ Blit 16x10 = 160 tilemap entries (320 B) from views_table[angle * 160] into BG0
@ screenblock 9 centered at cols 7..22, rows 2..11.
blit_view:
    ldr r0, [r5, #0x04]        @ angle (0..7)
    mov r1, #160
    mul r2, r0, r1
    ldr r3, =views_table
    add r3, r3, r2             @ src byte pointer
    ldr r0, =(VRAM_BG0_MAP + (2 * 32 + 7) * 2)
    mov r1, #10                @ 10 rows
blit_row:
    mov r2, #16                @ 16 cols
blit_col:
    ldrb r4, [r3], #1
    strh r4, [r0], #2
    subs r2, r2, #1
    bne blit_col
    add r0, r0, #32            @ advance (32 - 16) * 2 bytes to next screenblock row
    subs r1, r1, #1
    bne blit_row
    bx lr

@ Draw live HUD on BG2 screenblock 10 (rows 14 and 16, 128 B total):
@   Row 14 cols 7..14:  8-angle live orbit compass (active dot at 7 + angle)
@   Row 14 cols 16..18: fixed tide gauge (3 cyan tiles; never changes on turn)
@   Row 14 cols 20..22: landmark badge (yellow when noted, dark when unseen)
@   Row 16 cols 7..22:  mode & field-journal route selection/confirmation strip
draw_hud:
    @ Row 14: live compass + fixed tide + landmark status
    ldr r0, =(VRAM_BG2_MAP + (14 * 32 + 7) * 2)
    ldr r1, [r5, #0x04]        @ angle
    ldr r4, [r5, #0x00]        @ mode
    mov r2, #0
compass_loop:
    mov r3, #17                @ TileDotIdle
    cmp r4, #MODE_OUTSIDE
    beq compass_write
    cmp r2, r1
    moveq r3, #18              @ TileDotActive
compass_write:
    strh r3, [r0], #2
    add r2, r2, #1
    cmp r2, #8
    blo compass_loop

    @ Fixed tide gauge (cols 16..18): always reflects tide_level == 1
    ldr r0, =(VRAM_BG2_MAP + (14 * 32 + 16) * 2)
    mov r3, #19                @ TileTideFixed
    strh r3, [r0], #2
    strh r3, [r0], #2
    strh r3, [r0], #2

    @ Landmark badge (cols 20..22)
    ldr r0, =(VRAM_BG2_MAP + (14 * 32 + 20) * 2)
    ldr r1, [r5, #0x0c]        @ landmark_noted
    cmp r1, #0
    movne r3, #21              @ TileClueFound (yellow)
    moveq r3, #20              @ TileClueIdle
    strh r3, [r0], #2
    strh r3, [r0], #2
    strh r3, [r0], #2

    @ Row 16: mode indicator (cols 7..8), 3 route slots (cols 10, 13, 16), status (cols 19..22)
    ldr r0, =(VRAM_BG2_MAP + (16 * 32 + 7) * 2)
    mov r1, #15                @ TileHudPanel clear
    mov r2, #16
clear_row16:
    strh r1, [r0], #2
    subs r2, r2, #1
    bne clear_row16

    @ Mode badge at cols 7..8: Outside=17, Orbit=18, Journal=21
    ldr r0, =(VRAM_BG2_MAP + (16 * 32 + 7) * 2)
    ldr r1, [r5, #0x00]
    mov r3, #17
    cmp r1, #MODE_ORBIT
    moveq r3, #18
    cmp r1, #MODE_JOURNAL
    moveq r3, #21
    strh r3, [r0], #2
    strh r3, [r0], #2

    @ Three journal route slots at cols 10, 13, 16 (cursor 0, 1, 2)
    ldr r1, [r5, #0x14]        @ route_cursor
    ldr r4, [r5, #0x18]        @ chosen_route (0 or 1..3)
    mov r2, #0
route_slot_loop:
    ldr r0, =(VRAM_BG2_MAP + (16 * 32 + 10) * 2)
    add r3, r2, r2, lsl #1     @ r2 * 3
    add r0, r0, r3, lsl #1     @ col = 10 + r2 * 3
    mov r3, #17                @ default idle
    add r8, r2, #1
    cmp r4, r8
    moveq r3, #22              @ TileRouteSafe (green committed route)
    beq write_route_slot
    cmp r2, r1
    moveq r3, #18              @ TileDotActive (current cursor)
write_route_slot:
    strh r3, [r0], #2
    strh r3, [r0], #2
    add r2, r2, #1
    cmp r2, #3
    blo route_slot_loop

    @ Refusal / committed status badge at cols 20..22
    ldr r0, =(VRAM_BG2_MAP + (16 * 32 + 20) * 2)
    cmp r4, #0
    bne status_committed
    ldr r1, [r5, #0x1c]        @ journal_refusals
    cmp r1, #0
    movne r3, #23              @ TileRefused (red)
    moveq r3, #15              @ TileHudPanel
    b write_status
status_committed:
    mov r3, #22                @ TileRouteSafe (green)
write_status:
    strh r3, [r0], #2
    strh r3, [r0], #2
    strh r3, [r0], #2
    bx lr

.ltorg
.align 2
@ 16-color RGB555 palette (32 bytes): high-contrast for non-backlit GBA LCD.
bg_palette:
    .hword 0x2082, 0x3903, 0x4677, 0x5fff
    .hword 0x294a, 0x4210, 0x5ad6, 0x1084
    .hword 0x7fff, 0x03e0, 0x03ff, 0x001f
    .hword 0x7fe0, 0x2192, 0x0c42, 0x6b5a

.align 2
@ Shared 24-tile 4bpp dictionary (24 * 32 = 768 bytes).
@ Each .word encodes one 8-pixel row (nibble 0 = leftmost pixel, nibble 7 = rightmost).
tile_dict:
    @ Tile 0: TileClear (transparent on BG0/BG2)
    .word 0x00000000, 0x00000000, 0x00000000, 0x00000000
    .word 0x00000000, 0x00000000, 0x00000000, 0x00000000
    @ Tile 1: TileWaterA (separated BG1 deep water + ripple)
    .word 0x11111111, 0x12222111, 0x11111111, 0x11111111
    .word 0x11111111, 0x11122211, 0x11111111, 0x11111111
    @ Tile 2: TileWaterB (separated BG1 deep water + highlight)
    .word 0x11111111, 0x11111111, 0x11232111, 0x11111111
    .word 0x11111111, 0x11111111, 0x11123211, 0x11111111
    @ Tile 3: TileSky (slate night sky band)
    .word 0x00000000, 0x00000000, 0x00000000, 0x00000000
    .word 0x44444444, 0x44444444, 0x44444444, 0x44444444
    @ Tile 4: TileWallDark (dark damp lock masonry)
    .word 0x77777777, 0x44474444, 0x44474444, 0x77777777
    .word 0x47444447, 0x47444447, 0x47444447, 0x77777777
    @ Tile 5: TileWallMid (mid stone masonry)
    .word 0x44444444, 0x55545555, 0x55545555, 0x44444444
    .word 0x54555554, 0x54555554, 0x54555554, 0x44444444
    @ Tile 6: TileWallLight (lit stone parapet)
    .word 0x55555555, 0x66656666, 0x66656666, 0x55555555
    .word 0x65666665, 0x65666665, 0x65666665, 0x55555555
    @ Tile 7: TileRailTop (iron handrail over transparent BG1 water)
    .word 0x00000000, 0xffffffff, 0x77777777, 0x00000000
    .word 0x07000070, 0x07000070, 0x07000070, 0x07000070
    @ Tile 8: TileRailBar (vertical iron pickets over transparent BG1 water)
    .word 0x07000070, 0x07000070, 0x07000070, 0x07000070
    .word 0x07000070, 0x07000070, 0x07000070, 0x07000070
    @ Tile 9: TileRailPost (corner iron post over transparent water)
    .word 0x007ff700, 0x007ff700, 0x007ff700, 0x007ff700
    .word 0x007ff700, 0x007ff700, 0x007ff700, 0x007ff700
    @ Tile 10: TilePier (bridge abutment stone)
    .word 0x66666666, 0x55555555, 0x44444444, 0x44555544
    .word 0x44555544, 0x44444444, 0x77777777, 0x44444444
    @ Tile 11: TileBrokenWood (washed-out west bridge pilings over water)
    .word 0x00dd0000, 0x00dd00dd, 0x007d00dd, 0x007d007d
    .word 0x00dd007d, 0x00dd00dd, 0x007d00dd, 0x00000000
    @ Tile 12: TileStoneSafe (safe dry stepping stones in green 9 + white rim 8)
    .word 0x00000000, 0x00888800, 0x08999980, 0x08999980
    .word 0x08999980, 0x00777700, 0x00000000, 0x00000000
    @ Tile 13: TileLandmark (iron flood gauge landmark: yellow 10 + white cap 8)
    .word 0x00088000, 0x008aa800, 0x008aa800, 0x007aa700
    .word 0x00077000, 0x00077000, 0x00777700, 0x00000000
    @ Tile 14: TileMudBank (wet muddy west bank)
    .word 0x44444444, 0xd4dd4dd4, 0xdd4ddd4d, 0x4ddd4ddd
    .word 0xd4dd4dd4, 0xdd4ddd4d, 0x44444444, 0xdddddddd
    @ Tile 15: TileHudPanel (opaque dark HUD panel)
    .word 0xeeeeeeee, 0xeeeeeeee, 0xeeeeeeee, 0xeeeeeeee
    .word 0xeeeeeeee, 0xeeeeeeee, 0xeeeeeeee, 0xeeeeeeee
    @ Tile 16: TileHudFrame (crisp white HUD rule)
    .word 0xeeeeeeee, 0x88888888, 0x88888888, 0xeeeeeeee
    .word 0xeeeeeeee, 0xeeeeeeee, 0xeeeeeeee, 0xeeeeeeee
    @ Tile 17: TileDotIdle (inactive compass/slot dot)
    .word 0xeeeeeeee, 0xeeeeeeee, 0xeeffffee, 0xeeffffee
    .word 0xeeffffee, 0xeeffffee, 0xeeeeeeee, 0xeeeeeeee
    @ Tile 18: TileDotActive (active white marker)
    .word 0xeeeeeeee, 0xe888888e, 0xe888888e, 0xe888888e
    .word 0xe888888e, 0xe888888e, 0xe888888e, 0xeeeeeeee
    @ Tile 19: TileTideFixed (cyan fixed-tide indicator)
    .word 0xeeeeeeee, 0xecccccce, 0xecccccce, 0xeeeeeeee
    .word 0xecccccce, 0xecccccce, 0xeeeeeeee, 0xeeeeeeee
    @ Tile 20: TileClueIdle (unfound landmark slot)
    .word 0xeeeeeeee, 0xe444444e, 0xe4eeee4e, 0xe4eeee4e
    .word 0xe4eeee4e, 0xe444444e, 0xeeeeeeee, 0xeeeeeeee
    @ Tile 21: TileClueFound (yellow landmark noted badge)
    .word 0xeeeeeeee, 0xe8aaaa8e, 0xeaaaaaae, 0xeaaaaaae
    .word 0xeaaaaaae, 0xe8aaaa8e, 0xeeeeeeee, 0xeeeeeeee
    @ Tile 22: TileRouteSafe (green committed route badge)
    .word 0xeeeeeeee, 0xe899998e, 0xe999999e, 0xe999999e
    .word 0xe999999e, 0xe899998e, 0xeeeeeeee, 0xeeeeeeee
    @ Tile 23: TileRefused (red refused indicator)
    .word 0xeeeeeeee, 0xebbbbbbe, 0xebbbbbbe, 0xebbbbbbe
    .word 0xebbbbbbe, 0xebbbbbbe, 0xeeeeeeee, 0xeeeeeeee

.align 2
@ Eight fixed 16x10 baked crossing views (8 * 160 = 1,280 bytes).
@ Tile 0 (transparent) lets the separated BG1 water show behind railings & stones.
@ Only View 3 (Southeast) unoccludes TileStoneSafe (12) and TileLandmark (13).
views_table:
@ View 0 (North approach: straight-on parapet & railing, stones occluded)
    .byte  3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3
    .byte  6, 6, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 6, 6
    .byte  5, 4, 4,10, 7, 7, 7, 7, 7, 7, 7, 7,10, 4, 4, 5
    .byte  4, 4, 9, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 9, 4, 4
    .byte  4, 4, 9, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 9, 4, 4
    .byte 10,10,10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,10,10,10
    .byte  4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 14,14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5
    .byte 14,14,14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 6

@ View 1 (Northeast corner: pier wall blocks stones)
    .byte  3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3
    .byte  3, 3, 6, 6, 6, 5, 5, 5, 0, 0, 0, 0, 0, 0, 5, 6
    .byte  6, 5, 5, 4, 4,10,10, 7, 7, 7, 7, 7, 7, 9, 4, 5
    .byte  5, 4, 4, 4, 4,10,10, 8, 8, 8, 8, 8, 8, 9, 4, 4
    .byte  4, 4, 4, 4, 4,10,10, 8, 8, 8, 8, 8, 8, 9, 4, 4
    .byte 10,10,10,10, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0,10,10
    .byte  4, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 6, 6
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 6, 6, 6

@ View 2 (East railing: side gap shows open flooded channel, pier still hides stones)
    .byte  3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3
    .byte  0, 0, 0, 0, 6, 6, 6, 6, 5, 5, 5, 4, 4, 4, 4, 4
    .byte  7, 7, 9, 7, 7, 7, 7, 7, 7, 7, 9, 5, 5, 4, 4, 4
    .byte  8, 8, 9, 8, 8, 8, 8, 8, 8, 8, 9,10,10, 4, 4, 4
    .byte  8, 8, 9, 8, 8, 8, 8, 8, 8, 8, 9,10,10, 4, 4, 4
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,10,10,10, 4, 4
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  5, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  6, 6, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0

@ View 3 (Southeast CLUE & LANDMARK ANGLE: unoccludes safe stepping stones + flood gauge!)
    .byte  3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3
    .byte  6, 6, 6, 5, 5, 5, 0, 0, 0, 0, 0, 5, 5, 6, 6, 6
    .byte  5, 4, 9, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 9, 4, 5
    .byte  4, 4, 9, 8, 8, 0, 0, 0,13, 0, 0, 8, 8, 9, 4, 4
    .byte  4, 4, 9, 8, 0, 0,12, 0,13, 0,12, 0, 8, 9, 4, 4
    .byte  0, 0, 0, 0,12, 0, 0,12, 0,12, 0, 0, 0, 0, 0, 0
    .byte  0, 0, 0,12, 0, 0,12, 0, 0, 0,12, 0, 0, 0, 0, 0
    .byte  0, 0, 5, 5, 0, 0, 0, 0, 0, 0, 0, 5, 5, 0, 0, 0
    .byte  5, 5, 6, 6, 0, 0, 0, 0, 0, 0, 0, 6, 6, 5, 5, 4
    .byte  6, 6, 6, 6, 5, 0, 0, 0, 0, 0, 5, 6, 6, 6, 5, 4

@ View 4 (South bank: looking back toward north lockhouse, stones hidden behind low wall)
    .byte  3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3
    .byte  0, 0, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 5, 5, 0, 0
    .byte  0, 5, 5, 4, 4, 4,10,10,10,10, 4, 4, 4, 5, 5, 0
    .byte  0, 4, 4, 4, 4, 4,10,10,10,10, 4, 4, 4, 4, 4, 0
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6
    .byte  5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5
    .byte  4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4
    .byte  4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4

@ View 5 (Southwest: washed-out wooden footbridge pilings and muddy bank)
    .byte  3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 6, 6, 6, 6, 5, 5
    .byte  0, 0, 0, 0, 0, 0, 0, 5, 5, 4, 4, 4, 4, 4, 4, 4
    .byte  0, 0,11, 0,11, 0,11, 0, 4, 4, 4, 4, 4, 4, 4, 4
    .byte  0, 0,11, 0,11, 0,11, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  0, 0,11, 0, 0, 0,11, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 14,14,14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 14,14,14,14,14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 14,14,14,14,14,14,14, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte 14,14,14,14,14,14,14,14,14, 0, 0, 0, 0, 0, 0, 0

@ View 6 (West sluice channel: deep flooded water behind iron railings)
    .byte  3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3
    .byte  4, 4, 4, 5, 5, 5, 6, 6, 6, 6, 0, 0, 0, 0, 0, 0
    .byte  4, 4, 5, 5, 9, 7, 7, 7, 7, 7, 7, 7, 9, 7, 7, 7
    .byte  4, 4,10,10, 9, 8, 8, 8, 8, 8, 8, 8, 9, 8, 8, 8
    .byte  4, 4,10,10, 9, 8, 8, 8, 8, 8, 8, 8, 9, 8, 8, 8
    .byte  4, 4,10,10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,14,14,14
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,14,14,14,14

@ View 7 (Northwest intake wall: high lockhouse stone wall and spillway)
    .byte  3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3
    .byte  6, 6, 5, 0, 0, 0, 0, 0, 5, 5, 6, 6, 6, 6, 3, 3
    .byte  5, 4, 9, 7, 7, 7, 7, 7, 7,10,10, 4, 4, 5, 5, 6
    .byte  4, 4, 9, 8, 8, 8, 8, 8, 8,10,10, 4, 4, 4, 4, 5
    .byte  4, 4, 9, 8, 8, 8, 8, 8, 8,10,10, 4, 4, 4, 4, 4
    .byte 10,10, 0, 0, 0, 0, 0, 0, 0, 4, 4,10,10,10,10, 4
    .byte  4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 4, 4
    .byte  0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .byte  6, 6, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
