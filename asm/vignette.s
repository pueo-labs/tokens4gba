.syntax unified
.cpu arm7tdmi
.arm
.text
.global _start
_start:
    b start
    .space 188                 @ No proprietary boot logo. Skip BIOS only.

@ Optional ferry-radio vignette (#6): Mode 3 harbor with 8-cel changing-region
@ water shimmer and radio beacon, explicit IWRAM state at 0x03000000 (48 B),
@ and a bounded 8-step cancellable integer radio-reply step.
@
@ IWRAM layout (0x03000000..0x0300002F, 48 bytes total):
@   +0x00 (u32): focus (0=west, 1=east)
@   +0x04 (u32): flood (0=west ok, 1=west flooded / east ok)
@   +0x08 (u32): signal (0=idle, 1=preview, 2=refused)
@   +0x0C (u32): boat_east (0=west, 1=east)
@   +0x10 (u32): prev_pad
@   +0x14 (u32): frame_count
@   +0x18 (u32): cel_index (0..7)
@   +0x1C (u32): reply_phase (0=idle, 1=pending, 2=ready)
@   +0x20 (u32): reply_steps (0..8)
@   +0x24 (u32): reply_acc (u16 integer oracle accumulator)
@   +0x28 (u32): reply_fact_tag (bound authorized focus|flood|boat bits)
@   +0x2C (u32): cancel_count (increments when active reply aborted)

@ Authoritative dispatch + cancellable reply control, callable at offset 0xc0.
@ r0 = new edge presses (bits: A=1, B=2, Select=4, Right=16, Left=32)
@ r1..r4 = focus, flood, signal, boat_east
@ r5 = IWRAM base (0x03000000)
dispatch:
    tst r0, #4                 @ Select reverses tide, invalidates preview and reply
    eorne r2, r2, #1
    bne cancel_all
    tst r0, #2                 @ B cancels even alongside A
    bne cancel_all
    tst r0, #32                @ Left focuses west, invalidates preview and reply
    movne r1, #0
    bne cancel_all
    tst r0, #16                @ Right focuses east, invalidates preview and reply
    movne r1, #1
    bne cancel_all
    tst r0, #1                 @ A: preview or confirm if legal
    bxeq lr
    cmp r1, r2                 @ east berth reserved unless west is flooded
    beq legal_berth
    mov r3, #2                 @ refused: abort any pending reply
    b abort_reply_only
legal_berth:
    cmp r3, #1
    bne start_preview
    mov r4, r1                 @ explicit second A commits route
    mov r3, #0
    b abort_reply_only
start_preview:
    mov r3, #1                 @ enter preview and arm bounded 8-step integer reply
    mov r12, #1
    str r12, [r5, #0x1c]       @ reply_phase = 1 (pending)
    mov r12, #0
    str r12, [r5, #0x20]       @ reply_steps = 0
    @ fact_tag = (focus) | (flood << 1) | (boat_east << 2)
    orr r12, r1, r2, lsl #1
    orr r12, r12, r4, lsl #2
    str r12, [r5, #0x28]       @ reply_fact_tag
    @ Initial deterministic seed = 0x5A21 ^ (fact_tag * 0x137)
    ldr r8, =0x0137
    mul r9, r12, r8
    ldr r8, =0x5a21
    eor r8, r8, r9
    ldr r9, =0xffff
    and r8, r8, r9
    str r8, [r5, #0x24]        @ reply_acc
    bx lr

cancel_all:
    mov r3, #0
abort_reply_only:
    ldr r12, [r5, #0x1c]
    cmp r12, #0
    beq clear_reply_fields
    ldr r12, [r5, #0x2c]
    add r12, r12, #1
    str r12, [r5, #0x2c]
clear_reply_fields:
    mov r12, #0
    str r12, [r5, #0x1c]       @ reply_phase = 0 (idle)
    str r12, [r5, #0x20]       @ reply_steps = 0
    str r12, [r5, #0x24]       @ reply_acc = 0
    str r12, [r5, #0x28]       @ reply_fact_tag = 0
    bx lr

@ Advance bounded integer radio-reply model by at most 1 step per frame.
@ Only runs while reply_phase == 1 and signal == 1 (preview).
@ Never mutates focus, flood, signal, or boat_east.
step_reply:
    cmp r3, #1
    bxne lr
    ldr r12, [r5, #0x1c]
    cmp r12, #1
    bxne lr
    ldr r8, [r5, #0x20]        @ step index s in 0..7
    cmp r8, #8
    bhs finish_reply
    ldr r9, [r5, #0x24]        @ acc
    ldr r10, [r5, #0x28]       @ fact_tag
    @ Integer recurrence step:
    @   acc = ((acc * 29 + (s * 17) + (fact_tag * 13) + 0x105) ^ (acc >> 3)) & 0xFFFF
    mov r11, #29
    mul r12, r9, r11
    mov r11, #17
    mla r12, r8, r11, r12
    mov r11, #13
    mla r12, r10, r11, r12
    ldr r11, =0x0105
    add r12, r12, r11
    eor r12, r12, r9, lsr #3
    ldr r11, =0xffff
    and r12, r12, r11
    str r12, [r5, #0x24]
    add r8, r8, #1
    str r8, [r5, #0x20]
    cmp r8, #8
    bxlo lr
finish_reply:
    mov r12, #2                @ reply_phase = 2 (ready)
    str r12, [r5, #0x1c]
    bx lr

.macro rect x, y, w, h, color
    ldr r8, =(0x06000000 + (240 * \y + \x) * 2)
    mov r9, #\w
    mov r10, #\h
    ldr r11, =\color
    bl paint
.endm

start:
    mov r5, #0x03000000        @ IWRAM base (48 B zero-initialized on boot)
    mov r0, #0
    mov r12, #0
zero_iwram:
    str r0, [r5, r12]
    add r12, r12, #4
    cmp r12, #48
    blo zero_iwram

    mov r6, #0x04000000        @ LCD I/O base
    mov r0, #0x80
    strh r0, [r6]              @ Forced blank during initial Mode 3 paint
    mov r0, #0
    strh r0, [r6, #0x50]       @ BLDCNT = 0 (Mode 3 baked baseline, no blend)

    mov r1, #0                 @ focus = west
    mov r2, #0                 @ flood = 0
    mov r3, #0                 @ signal = idle
    mov r4, #0                 @ boat_east = 0
    ldr r7, =0x04000130        @ KEYINPUT

    @ Static Night Ferry Mode 3 harbor background (identical palette & HUD layout)
    rect 0, 0, 240, 160, 0x2082
    rect 0, 48, 240, 112, 0x3903
    rect 110, 14, 20, 20, 0x5fff
    rect 116, 12, 8, 24, 0x5fff
    rect 106, 53, 28, 2, 0x4677
    rect 112, 61, 20, 2, 0x4677
    rect 104, 72, 30, 2, 0x4677
    rect 0, 95, 72, 8, 0x2236
    rect 168, 95, 72, 8, 0x2236
    rect 194, 41, 6, 24, 0x7fff
    rect 185, 50, 24, 6, 0x7fff

    ldr r0, =0x403             @ Mode 3, BG2 enabled
    strh r0, [r6]

draw:
    @ Sync authoritative state into IWRAM shadow
    str r1, [r5, #0x00]
    str r2, [r5, #0x04]
    str r3, [r5, #0x08]
    str r4, [r5, #0x0c]

    @ 1. Changing-region water ripples (y=58..67, x=88..152) + harbor beacon (x=118..122, y=6..10)
    @    Strictly outside berth lights (y=78..85), focus (y=89..91), boat (y=108..119), radio HUD (y=136..143).
    rect 88, 58, 64, 2, 0x3903
    rect 88, 66, 64, 2, 0x3903
    rect 118, 6, 4, 4, 0x2082

    ldr r0, [r5, #0x18]        @ cel_index (0..7)
    adr r12, cel_table
    add r12, r12, r0, lsl #3   @ 8 bytes per cel: x1(u16), x2(u16), ripple_col(u16), beacon_col(u16)

    @ Ripple 1: 16x2 at (x1, 58)
    ldrh r0, [r12, #0]
    ldr r8, =(0x06000000 + (240 * 58) * 2)
    add r8, r8, r0, lsl #1
    mov r9, #16
    mov r10, #2
    ldrh r11, [r12, #4]
    bl paint

    @ Ripple 2: 14x2 at (x2, 66)
    ldr r0, [r5, #0x18]
    adr r12, cel_table
    add r12, r12, r0, lsl #3
    ldrh r0, [r12, #2]
    ldr r8, =(0x06000000 + (240 * 66) * 2)
    add r8, r8, r0, lsl #1
    mov r9, #14
    mov r10, #2
    ldrh r11, [r12, #4]
    bl paint

    @ Beacon pulse: 4x4 at (118, 6)
    ldr r0, [r5, #0x18]
    adr r12, cel_table
    add r12, r12, r0, lsl #3
    ldr r8, =(0x06000000 + (240 * 6 + 118) * 2)
    mov r9, #4
    mov r10, #4
    ldrh r11, [r12, #6]
    bl paint

    @ 2. Berth lights (identical to baseline ferry.s)
    rect 30, 78, 24, 8, 0x001f
    rect 186, 78, 24, 8, 0x001f
    cmp r2, #0
    bne east
    rect 30, 78, 24, 8, 0x03e0
    b focus
east:
    rect 186, 78, 24, 8, 0x03e0

focus:
    rect 26, 89, 32, 3, 0x3903
    rect 182, 89, 32, 3, 0x3903
    cmp r1, #0
    bne right
    rect 26, 89, 32, 3, 0x7fff
    b boat
right:
    rect 182, 89, 32, 3, 0x7fff

boat:
    rect 30, 108, 24, 12, 0x3903
    rect 186, 108, 24, 12, 0x3903
    cmp r4, #0
    bne starboard
    rect 30, 114, 24, 6, 0x7fff
    rect 38, 108, 10, 6, 0x03ff
    b radio
starboard:
    rect 186, 114, 24, 6, 0x7fff
    rect 194, 108, 10, 6, 0x03ff

radio:
    @ Clear 40x8 radio bar (x=100..139, y=136..143)
    rect 100, 136, 40, 8, 0x2082
    cmp r3, #2
    beq radio_refused
    cmp r3, #1
    bne wait_vblank
    @ Preview active: draw yellow bar (x=100..139, y=136..143) plus progress strip
    @ at (x=100..100+steps*5, y=146..147) so reply progress is visible without blocking HUD.
    rect 100, 136, 40, 8, 0x03ff
    rect 100, 146, 40, 2, 0x3903
    ldr r9, [r5, #0x20]        @ reply_steps (0..8)
    cmp r9, #0
    beq wait_vblank
    add r9, r9, r9, lsl #2     @ width = steps * 5 (5..40 px)
    ldr r8, =(0x06000000 + (240 * 146 + 100) * 2)
    mov r10, #2
    ldr r11, =0x7fe0           @ cyan progress bar
    ldr r0, [r5, #0x1c]
    cmp r0, #2
    ldreq r11, =0x03e0         @ green when bounded reply ready
    bl paint
    b wait_vblank

radio_refused:
    rect 100, 136, 40, 8, 0x001f
    rect 100, 146, 40, 2, 0x3903

wait_vblank:
    cmp r3, #0
    bne visible
    rect 100, 146, 40, 2, 0x3903
visible:
    ldrh r0, [r6, #6]          @ VCOUNT
    cmp r0, #160
    bhs visible
blank:
    ldrh r0, [r6, #6]          @ VCOUNT
    cmp r0, #160
    blo blank

    @ Poll keypad every single VBlank (no noninteractive lockout during animation or reply)
    ldrh r0, [r7]
    mvn r0, r0
    ldr r12, [r5, #0x10]       @ prev_pad
    bic r11, r0, r12           @ new rising edges
    str r0, [r5, #0x10]
    and r0, r11, #0x37
    cmp r0, #0
    blne dispatch

    @ Advance bounded integer radio-reply step (at most 1 step/frame while pending)
    bl step_reply

    @ Advance frame counter and 8-cel changing-region index
    ldr r0, [r5, #0x14]
    add r0, r0, #1
    str r0, [r5, #0x14]
    and r0, r0, #7
    str r0, [r5, #0x18]
    b draw

paint:
    mov r12, r9
pixel:
    strh r11, [r8], #2
    subs r12, r12, #1
    bne pixel
    add r8, r8, #480
    sub r8, r8, r9, lsl #1
    subs r10, r10, #1
    bne paint
    bx lr

.align 2
@ 8 pairwise-distinct changing-region cels (64 B total):
@   x1 (u16), x2 (u16), ripple_rgb555 (u16), beacon_rgb555 (u16)
cel_table:
    .hword  92, 130, 0x4677, 0x5fff
    .hword  96, 126, 0x4eb9, 0x7fff
    .hword 100, 122, 0x56fb, 0x7fe0
    .hword 104, 118, 0x4eb9, 0x5fff
    .hword 108, 114, 0x4677, 0x2082
    .hword 104, 118, 0x3e35, 0x2082
    .hword 100, 122, 0x4677, 0x4677
    .hword  96, 126, 0x4eb9, 0x5fff
