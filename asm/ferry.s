.syntax unified
.cpu arm7tdmi
.arm
.text
.global _start
_start:
    b start
    .space 188                 @ No proprietary boot logo. Skip BIOS only.

@ One frame of authored dispatch, callable independently at offset 0xc0.
@ r0 = new presses, r1 = focus, r2 = flood, r3 = response, r4 = last dock
@ west=0 east=1. response: idle=0 preview=1 refused=2
dispatch:
    tst r0, #4                 @ Select changes the map, invalidating any reply
    eorne r2, r2, #1
    bne clear
    tst r0, #2                 @ B cancels even alongside A
    bne clear
    tst r0, #32
    movne r1, #0
    bne clear
    tst r0, #16
    movne r1, #1
    bne clear
    tst r0, #1
    bxeq lr
    cmp r1, r2                 @ reserve east unless west is flooded
    movne r3, #2
    bxne lr
    cmp r3, #1
    movne r3, #1
    bxne lr
    mov r4, r1                 @ explicit second A with same legal focus
clear:
    mov r3, #0
    bx lr

.macro rect x, y, w, h, color
    ldr r8, =(0x06000000 + (240 * \y + \x) * 2)
    mov r9, #\w
    mov r10, #\h
    ldr r11, =\color
    bl paint
.endm

start:
    mov r5, #0x04000000
    mov r0, #0x80
    strh r0, [r5]
    mov r1, #0
    mov r2, #0
    mov r3, #0
    mov r4, #0
    mov r6, #0
    ldr r7, =0x04000130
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
    ldr r0, =0x403             @ Mode 3, BG2
    strh r0, [r5]
draw:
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
    ldr r8, =(0x06000000 + (240 * 136 + 100) * 2)
    mov r9, #40
    mov r10, #8
    ldr r11, =0x2082
    cmp r3, #1
    ldreq r11, =0x03ff
    cmp r3, #2
    moveq r11, #31
    bl paint
visible:
    ldrh r0, [r5, #6]
    cmp r0, #160
    bhs visible
blank:
    ldrh r0, [r5, #6]
    cmp r0, #160
    blo blank
    ldrh r0, [r7]
    mvn r0, r0
    bic r12, r0, r6
    mov r6, r0
    ands r0, r12, #0x37
    beq visible
    bl dispatch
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
