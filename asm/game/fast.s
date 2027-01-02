@ Code that runs from IWRAM: one cycle an instruction, 32 bits at a time.

.equ SCROLL_SET, 1960            @ bytes of line scrolls in each of two sets

.section .iwram, "ax"
.balign 4

@ Runs at line 160. The sound buffer comes first, then the picture, and last
@ the three transfers that rewrite registers on every line of the next frame.
fn interrupt
    push {r4-r8, lr}
    mov r8, #IO
    add r0, r8, #0x200
    ldrh r1, [r0, #2]
    strh r1, [r0, #2]
    ldr r2, =0x03007ff8
    ldrh r3, [r2]
    orr r3, r3, r1
    strh r3, [r2]
    tst r1, #1
    beq 9f

    ldr r4, =half
    ldr r0, [r4]
    eors r0, r0, #1
    str r0, [r4]
    bne 1f
    mov r1, #0                  @ two frames played: start the buffer again
    str r1, [r8, #0xc4]
    ldr r1, =sound_buf
    str r1, [r8, #0xbc]
    add r1, r8, #0xa0
    str r1, [r8, #0xc0]
    ldr r1, =0xb6400004
    str r1, [r8, #0xc4]

1:  mov r0, #0                  @ stop last frame's line transfers
    strh r0, [r8, #0xba]
    strh r0, [r8, #0xd2]
    strh r0, [r8, #0xde]
    ldr r5, =back
    ldr r6, [r5]
    ldr r4, =ready
    ldr r1, [r4]
    cmp r1, #0
    bne 2f
    ldr r1, =loading
    ldr r1, [r1]
    cmp r1, #0
    bne 4f
    mov r1, #0x02000000         @ the last frame was not finished in time
    ldr r2, [r1, #g_late]
    add r2, r2, #1
    str r2, [r1, #g_late]
    b 4f

2:  str r0, [r4]
    eor r6, r6, #1
    str r6, [r5]
    ldr r1, =io_copy
    ldrh r2, [r1]
    strh r2, [r8]
    mov r3, #8
3:  ldrh r2, [r1, r3]
    strh r2, [r8, r3]
    add r3, r3, #2
    cmp r3, #0x20
    moveq r3, #0x40
    cmp r3, #0x56
    blo 3b
    add r3, r8, #0xd4           @ channel 3: sprites, colours, panel
    ldr r0, =sprites
    mov r1, #0x07000000
    ldr r2, =0x84000100
    stm r3, {r0-r2}
    ldr r0, =pal_ready
    mov r1, #0x05000000
    stm r3, {r0-r2}
    mov r7, #0x02000000
    ldr r0, [r7, #g_t_dirty]
    cmp r0, #0
    beq 4f
    mov r0, #0
    str r0, [r7, #g_t_dirty]
    ldr r0, =panel_tiles
    ldr r1, =VRAM + 0xc000
    ldr r2, =0x840004b0
    stm r3, {r0-r2}

@ r6 is the set being built, so the finished one is the other.
4:  eor r6, r6, #1
    ldr r0, =hd_window
    ldr r0, [r0]
    cmp r0, #0
    beq 5f
    ldr r0, =window_rows
    add r0, r0, r6, lsl #8
    add r0, r0, r6, lsl #6
    add r0, r0, r6, lsl #3
    ldrh r1, [r0], #2
    strh r1, [r8, #0x40]
    add r1, r8, #0x40
    ldr r2, =0xa2400001
    add r3, r8, #0xb0
    stm r3, {r0-r2}
5:  ldr r4, =hd_to
    ldr r1, [r4]
    cmp r1, #0
    beq 6f
    ldr r0, =scroll_rows
    ldr r2, =SCROLL_SET
    mla r0, r2, r6, r0
    ldr r3, [r4, #8]            @ bytes a line
    mov r7, #0
7:  ldrh r2, [r0, r7]
    strh r2, [r1, r7]
    add r7, r7, #2
    cmp r7, r3
    blo 7b
    add r0, r0, r3
    ldr r2, [r4, #4]
    add r3, r8, #0xd4
    stm r3, {r0-r2}
6:  ldr r0, =hd_sky
    ldr r0, [r0]
    cmp r0, #0
    beq 9f
    ldr r0, =sky_rows
    mov r1, #0x05000000
    ldrh r2, [r0], #2
    strh r2, [r1]
    ldr r2, =0xa2400001
    add r3, r8, #0xc8
    stm r3, {r0-r2}
9:  pop {r4-r8, lr}
    bx lr
.ltorg

@ r0 = to, r1 = from, r2 = bytes, rounded up to 32.
fn copy
    push {r4-r10, lr}
1:  ldm r1!, {r3-r10}
    stm r0!, {r3-r10}
    subs r2, r2, #32
    bgt 1b
    pop {r4-r10, lr}
    bx lr

@ r0 / r1, both unsigned. Result in r0, remainder in r1.
fn divide
    mov r2, #0
    mov r3, #1
    cmp r1, #0
    bxeq lr
1:  cmp r1, r0
    cmplo r1, #0x80000000
    movlo r1, r1, lsl #1
    movlo r3, r3, lsl #1
    blo 1b
2:  cmp r0, r1
    subhs r0, r0, r1
    orrhs r2, r2, r3
    mov r1, r1, lsr #1
    movs r3, r3, lsr #1
    bne 2b
    mov r1, r0
    mov r0, r2
    bx lr

@ Add a sprite. r0 = x, r1 = y, r2 = shape and flags, r3 = tile and palette.
@ Earlier sprites lie on top of later ones.
fn sprite
    cmp r0, #240
    cmplt r1, #160
    bxge lr
    cmn r0, #64
    cmngt r1, #64
    bxle lr
    push {r4, lr}
    ldr r12, =sprite_n
    ldr r4, [r12]
    cmp r4, #128
    bhs 1f
    add lr, r4, #1
    str lr, [r12]
    ldr r12, =sprites
    add r12, r12, r4, lsl #3
    and r1, r1, #255
    orr r1, r1, r2, lsr #16
    strh r1, [r12]
    mov r0, r0, lsl #23
    mov r2, r2, lsl #16
    orr r0, r2, r0, lsr #7
    mov r0, r0, lsr #16
    strh r0, [r12, #2]
    strh r3, [r12, #4]
1:  pop {r4, lr}
    bx lr

@ Hide the sprites nobody asked for.
fn close_sprites
    ldr r12, =sprite_n
    ldr r0, [r12]
    mov r1, #0
    str r1, [r12]
    ldr r1, =sprites
    add r1, r1, r0, lsl #3
    mov r2, #0x200
1:  cmp r0, #128
    bxhs lr
    strh r2, [r1], #8
    add r0, r0, #1
    b 1b

@ Scale 512 colours and the sky by the fade. Lightning lifts the water and the
@ fog and leaves the land black against them. Panel and sprites keep still.
fn palette_out
    push {r4-r10, lr}
    gld r4, fade
    gld r5, flash
    ldr r0, =pal_ready
    ldr r1, =pal_source
    cmp r4, #16
    bne 1f
    mov r2, #1024               @ nothing to change: this is most frames
    bl copy
    b 2f
1:  mov r3, #512
    bl 5f
2:  cmp r5, #0
    beq 3f
    mov r4, r5
    ldr r6, =0x7f59
    ldr r0, =pal_ready          @ the sea
    mov r1, r0
    mov r3, #16
    bl 6f
    ldr r0, =pal_ready + 13 * 32 @ the fog
    mov r1, r0
    mov r3, #16
    bl 6f
    mov r4, r5, lsl #1
    ldr r6, =0x1482
    ldr r0, =pal_ready + 32     @ the land
    mov r1, r0
    mov r3, #(10 * 16)
    bl 6f
    gld r4, fade
3:  ldr r0, =hd_sky
    ldr r0, [r0]
    cmp r0, #0
    beq 4f
    mov r1, r0
    ldr r0, =sky_rows
    mov r3, #160
    bl 5f
4:  pop {r4-r10, lr}
    bx lr

@ r3 colours from r1 to r0, toward black as r4 falls from 16.
5:  mov r6, #0
    rsb r7, r4, #16
    mov r4, r7
    push {lr}
    bl 6f
    pop {lr}
    rsb r4, r4, #16
    bx lr

@ r3 colours from r1 to r0, r4 sixteenths of the way to colour r6.
6:  ldr r8, =0x7c1f             @ red and blue
    mov r9, #0x3e0              @ green
    rsb r7, r4, #16
    and r10, r6, r8
    mul r10, r4, r10
    and r6, r6, r9
    mul r6, r4, r6
7:  ldrh r2, [r1], #2
    and r12, r2, r8
    and r2, r2, r9
    mla r12, r7, r12, r10
    mla r2, r7, r2, r6
    and r12, r8, r12, lsr #4
    and r2, r9, r2, lsr #4
    orr r2, r2, r12
    strh r2, [r0], #2
    subs r3, r3, #1
    bne 7b
    bx lr
.ltorg

@ Cut the lighthouse beam into one window span for each line.
@ r0, r1 = lamp on screen. r2 = angle, 64 is south. r3 = half width.
@ The span is exact on every line: two rays, stepped by their slope.
fn beam_rows
    push {r4-r10, lr}
    sub r4, r2, r3
    and r4, r4, #255
    add r5, r2, r3
    and r5, r5, #255
    ldr r6, =d_slope
    ldr r7, [r6, r4, lsl #2]
    ldr r8, [r6, r5, lsl #2]
    cmp r4, #128                @ a ray goes down, or level, when 0..128
    movls r4, #1
    movhi r4, #0
    cmp r5, #128
    movls r5, #1
    movhi r5, #0
    add r2, r2, #64             @ does the beam lean right?
    and r2, r2, #255
    cmp r2, #128
    movlo r6, #240
    movhs r6, #0
    bl back_window
    mov r10, r0                 @ r12 = rows, r10 = lamp x
    mov r9, #0
1:  subs r2, r9, r1             @ lines below the lamp
    beq 5f
    movgt r3, #1
    movlt r3, #0
    cmp r4, r3
    bne 2f
    cmp r5, r3
    mul r0, r2, r7              @ both rays, or ray one and the screen edge
    add r0, r10, r0, asr #8
    muleq r3, r2, r8
    addeq r3, r10, r3, asr #8
    movne r3, r6
    b 3f
2:  cmp r5, r3
    bne 4f
    mul r0, r2, r8
    add r0, r10, r0, asr #8
    mov r3, r6
3:  cmp r0, r3
    movgt r2, r0
    movgt r0, r3
    movgt r3, r2
    cmp r0, #0
    movlt r0, #0
    cmp r3, #240
    movgt r3, #240
    cmp r0, r3
    bge 4f
    orr r0, r3, r0, lsl #8
    b 6f
5:  cmp r4, r5                  @ level with the lamp: lit only if it is level
    beq 4f
    mov r0, r10
    mov r3, r6
    b 3b
4:  mov r0, #0
6:  strh r0, [r12], #2
    add r9, r9, #1
    cmp r9, #120
    blo 1b
    mov r0, #0
7:  strh r0, [r12], #2
    add r9, r9, #1
    cmp r9, #162
    blo 7b
    pop {r4-r10, lr}
    bx lr

@ r12 = window rows of the set being built. Changes r2 and r3.
fn back_window
    ldr r12, =back
    ldr r12, [r12]
    mov r3, #328
    ldr r2, =window_rows
    mla r12, r3, r12, r2
    bx lr

fn back_scroll
    ldr r12, =back
    ldr r12, [r12]
    ldr r3, =SCROLL_SET
    ldr r2, =scroll_rows
    mla r12, r3, r12, r2
    bx lr

@ Every line gets its own scroll: fog drifts, and in a storm the sea heaves.
@ r0 = fog scroll, r1 = time, r2 = fog lines, r3 = camera, r10 = swell, 0 to 2.
fn fog_rows
    push {r4-r9, lr}
    mov r8, r2, lsl #16
    mov r9, r3, lsl #16
    bl back_scroll
    ldr r4, =d_sine
    mov r5, #0
1:  add r2, r1, r5, lsl #1
    and r2, r2, #255
    mov r2, r2, lsl #1
    ldrsh r6, [r4, r2]
    rsb r2, r1, r5, lsl #2
    and r2, r2, #255
    mov r2, r2, lsl #1
    ldrsh r7, [r4, r2]
    add r6, r6, r7, asr #1
    add r6, r0, r6, asr #6
    mov r6, r6, lsl #16
    orr r6, r8, r6, lsr #16
    str r6, [r12], #4
    str r9, [r12], #4           @ the land keeps still
    add r2, r5, r9, lsr #16     @ waves belong to the water, not to the screen
    add r2, r2, r2, lsl #1
    sub r2, r2, r1, lsl #1
    and r2, r2, #255
    mov r2, r2, lsl #1
    ldrsh r6, [r4, r2]
    mul r6, r10, r6
    add r6, r6, #128
    mov r6, r6, asr #8
    mov r6, r6, lsl #16
    orr r6, r9, r6, lsr #16
    str r6, [r12], #4
    add r5, r5, #1
    cmp r5, #161
    blo 1b
    pop {r4-r9, lr}
    bx lr

@ Mirror the town below the horizon. Each line picks its own source line and
@ its own sideways slip, and the slip grows toward the viewer.
@ r0 = time.
fn mirror_rows
    push {r4-r9, lr}
    mov r9, r0
    bl back_scroll
    ldr r4, =d_sine
    mov r5, #0
    mov r6, #0
1:  str r6, [r12], #4
    str r6, [r12], #4
    add r5, r5, #1
    cmp r5, #84
    blo 1b
2:  sub r6, r5, #84             @ depth into the water
    mov r0, r6, lsl #4
    sub r0, r0, r6, lsl #1
    add r0, r0, r9, lsl #1
    and r0, r0, #255
    mov r0, r0, lsl #1
    ldrsh r0, [r4, r0]
    add r1, r6, #20
    mul r0, r1, r0
    mov r0, r0, asr #12
    rsb r1, r9, r6, lsl #4
    add r1, r1, r6, lsl #2
    and r1, r1, #255
    mov r1, r1, lsl #1
    ldrsh r1, [r4, r1]
    rsb r2, r5, #167
    add r2, r2, r1, asr #7
    cmp r2, #83
    movgt r2, #83
    sub r2, r2, r5
    mov r2, r2, lsl #16
    mov r0, r0, lsl #16
    orr r0, r2, r0, lsr #16
    str r0, [r12], #4
    str r0, [r12], #4
    add r5, r5, #1
    cmp r5, #161
    blo 2b
    pop {r4-r9, lr}
    bx lr
.ltorg

@ Mix nine voices into 304 samples, then clip them to eight bits.
@ Voice: data, position, step, end, loop length, volume, release, unused.
fn mix
    push {r4-r11, lr}
    ldr r0, =mix_sums
    mov r1, #0
    mov r2, #304
1:  str r1, [r0], #4
    subs r2, r2, #1
    bne 1b
    ldr r10, =voices
    mov r9, #9
2:  ldr r1, [r10]
    cmp r1, #0
    beq 7f
    ldmib r10, {r2-r4}
    ldr r5, [r10, #20]
    ldr r6, [r10, #24]          @ a released voice fades a little each frame
    subs r5, r5, r6
    movle r5, #0
    str r5, [r10, #20]
    strle r5, [r10]
    ble 7f
    ldr r0, =mix_sums
    mov r8, #304
3:  mov r6, r2, lsr #12
    ldrsb r6, [r1, r6]
    ldr r7, [r0]
    add r2, r2, r3
    mla r7, r5, r6, r7
    str r7, [r0], #4
    cmp r2, r4
    bhs 5f
4:  mov r6, r2, lsr #12
    ldrsb r6, [r1, r6]
    ldr r7, [r0]
    add r2, r2, r3
    mla r7, r5, r6, r7
    str r7, [r0], #4
    cmp r2, r4
    bhs 6f
    subs r8, r8, #2
    bne 3b
    b 8f
6:  sub r8, r8, #1              @ ended on the second of a pair
5:  ldr r6, [r10, #16]
    cmp r6, #0
    streq r6, [r10]
    beq 7f
    sub r2, r2, r6
    subs r8, r8, #1
    beq 8f
    tst r8, #1
    beq 3b
    mov r6, r2, lsr #12         @ one to make the count even
    ldrsb r6, [r1, r6]
    ldr r7, [r0]
    add r2, r2, r3
    mla r7, r5, r6, r7
    str r7, [r0], #4
    subs r8, r8, #1
    bne 3b
8:  str r2, [r10, #4]
7:  add r10, r10, #32
    subs r9, r9, #1
    bne 2b

    ldr r0, =half
    ldr r0, [r0]
    ldr r1, =sound_buf
    cmp r0, #0
    addeq r1, r1, #304
    ldr r0, =mix_sums
    mov r2, #76
    mvn r8, #127
3:  ldm r0!, {r3-r6}
    .irp reg, r3, r4, r5, r6
    mov \reg, \reg, asr #7
    cmp \reg, #127
    movgt \reg, #127
    cmp \reg, r8
    movlt \reg, r8
    and \reg, \reg, #255
    .endr
    orr r3, r3, r4, lsl #8
    orr r3, r3, r5, lsl #16
    orr r3, r3, r6, lsl #24
    str r3, [r1], #4
    subs r2, r2, #1
    bne 3b
    pop {r4-r11, lr}
    bx lr
.ltorg

@ Draw one letter in the panel at the pen. r0 = letter.
fn letter
    push {r4-r10, lr}
    sub r0, r0, #32
    add r0, r0, r0, lsl #1
    ldr r1, =d_font
    add r4, r1, r0, lsl #2
    gld r5, t_x
    gld r6, t_y
    gld r7, t_color
    ldr r8, =d_spread
    mov r9, #9
1:  ldrb r0, [r4], #1
    cmp r0, #0
    beq 2f
    ldr r0, [r8, r0, lsl #2]    @ one nibble for each pixel
    mov r1, r6, lsr #3
    rsb r1, r1, r1, lsl #4      @ thirty tiles a row
    mov r1, r1, lsl #1
    add r1, r1, r5, lsr #3
    ldr r2, =panel_tiles
    add r1, r2, r1, lsl #5
    and r2, r6, #7
    add r1, r1, r2, lsl #2
    and r2, r5, #7
    mov r2, r2, lsl #2
    mov r3, r0, lsl r2
    ldr r10, [r1]
    rsb r12, r3, r3, lsl #4
    bic r10, r10, r12
    mla r10, r3, r7, r10
    str r10, [r1]
    rsb r2, r2, #32
    mov r3, r0, lsr r2
    cmp r2, #32
    moveq r3, #0
    ldr r10, [r1, #32]
    rsb r12, r3, r3, lsl #4
    bic r10, r10, r12
    mla r10, r3, r7, r10
    str r10, [r1, #32]
2:  add r6, r6, #1
    subs r9, r9, #1
    bne 1b
    ldrb r0, [r4]
    add r5, r5, r0
    gst r5, t_x
    pop {r4-r10, lr}
    bx lr
.ltorg

@ Cartridge RAM has an eight bit bus, so it is read and written by bytes.
@ r0 = to, r1 = from, r2 = bytes.
fn copy_bytes
1:  ldrb r3, [r1], #1
    strb r3, [r0], #1
    subs r2, r2, #1
    bne 1b
    bx lr

.section .ibss, "aw", %nobits
.balign 4
mix_sums:   .space 304 * 4
voices:     .space 9 * 32
.text
