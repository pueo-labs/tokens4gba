@ Draw the living harbor: tide, ripples, light, fog, ships and markers.

@ The whole picture is rebuilt every frame, so this runs from IWRAM too.
.section .iwram, "ax"
.balign 4

@ r4 = camera in every drawing routine below.
fn draw_harbor
    push {r4-r10, lr}
    @ The camera eases toward the pointer, or the ferry when left alone.
    gld r0, scroll
    cmp r0, #0
    subne r0, r0, #1
    gst r0, scroll
    gld r1, left
    cmp r1, #0
    cmpne r0, #0                @ sailing and not pointing
    gld r2, mode
    gld r0, cursor
    ldr r3, =d_at
    add r3, r3, r0, lsl #1
    ldrb r0, [r3, #1]
    bne 1f
    cmp r1, #0
    cmpne r2, #MD_SLIP
    cmpne r2, #MD_TOLD
    ldrne r0, [r11, #g_ship_y]
1:  subs r0, r0, #66
    movmi r0, #0
    cmp r0, #88
    movgt r0, #88
    mov r0, r0, lsl #4
    gld r4, cam
    sub r1, r0, r4
    mov r2, r1, asr #4
    cmp r1, #0
    addgt r2, r2, #1
    add r4, r4, r2
    gst r4, cam
    mov r4, r4, lsr #4
    ldr r1, =io_copy
    strh r4, [r1, #0x1a]
    strh r4, [r1, #0x1e]

    bl draw_sea
    bl draw_light
    bl draw_fog
    mov r0, #1
    gld r1, mode
    cmp r1, #MD_PLAN
    cmpne r1, #MD_TOLD
    movne r0, #0
    cmp r1, #MD_SLIP
    cmpne r1, #MD_PAUSE
    moveq r0, #2
    bl panel_sprites
    bl draw_board
    bl draw_marks
    bl draw_ferry
    bl draw_scenery
    pop {r4-r10, lr}
    bx lr

@ The tide is sixteen colours for each height. Ripples take turns.
draw_sea:
    push {lr}
    mov r1, #0
    bl night_now
    ldr r1, =d_tides
    add r1, r1, r0, lsl #5
    ldr r0, =pal_source
    mov r2, #32
    bl copy
    gld r0, frame
    mov r0, r0, lsr #3
    and r0, r0, #7
    ldr r1, =d_ripples
    add r1, r1, r0, lsl #3
    ldr r0, =pal_source
    mov r2, #8
    bl copy_bytes
    pop {lr}
    bx lr

@ The lighthouse sweeps the map. Its beam also lifts the fog it crosses.
draw_light:
    push {lr}
    bl lamp_lit
    cmp r0, #0
    bne 1f
    bl back_window              @ dark: an empty window on every line
    mov r0, #0
    mov r1, #81
2:  str r0, [r12], #4
    subs r1, r1, #1
    bne 2b
    b 9f
1:  gld r2, beam
    gld r0, frame
    tst r0, #1
    addne r2, r2, #1
    and r2, r2, #255
    gst r2, beam
    mov r0, #216
    rsb r1, r4, #92
    mov r3, #7
    push {r1, r2}
    bl beam_rows
    pop {r1, r2}
    mov r0, #216 - 16
    sub r1, r1, #16
    ldr r2, =S_glow | 0x04000000
    ldr r3, =T_glow | 0x800
    bl sprite
9:  pop {lr}
    bx lr

draw_fog:
    push {r5, lr}
    mov r1, #TABLE
    bl night_now
    mov r5, r0
    gld r0, now                 @ glide between one minute and the next
    add r0, r0, #1
    ldr r1, =TABLE - 1
    cmp r0, r1
    movhi r0, r1
    gld r1, night
    add r1, r1, #TABLE
    ldrb r0, [r1, r0]
    sub r0, r0, r5
    gld r1, sub
    mul r1, r0, r1
    add r1, r1, r5, lsl #4
    add r1, r1, r5, lsl #2      @ front in twentieths of a pixel
    ldr r2, =3277
    mul r1, r2, r1
    mov r1, r1, lsr #16
    ldr r3, =io_copy
    ldr r0, =0x7f40
    cmp r1, #250
    bichs r0, r0, #0x200        @ clear night: no fog layer at all
    strh r0, [r3]
    bhs 9f
    subs r2, r1, #196           @ far fog starts beyond the edge of the map
    addgt r1, r1, r2
    rsb r0, r1, #244
    gld r1, frame
    mov r2, r1, lsr #2
    add r2, r2, r4
    strh r2, [r3, #0x16]
    mov r1, r1, lsr #1
    bl fog_rows
9:  pop {r5, lr}
    bx lr
.ltorg

@ Portrait, button and pointer. r0: 1 = waits for an answer, 2 = a menu.
fn panel_sprites
    push {r4-r6, lr}
    mov r6, r0
    ldr r0, =panel_now
    ldr r0, [r0]
    cmp r0, #40
    bne 9f
    cmp r6, #2
    bne 1f
    gld r5, row
    cmp r5, #3
    bhs 9f
    add r1, r5, r5, lsl #2
    add r1, r5, r1, lsl #1      @ eleven lines a row
    add r1, r1, #125
    gld r0, frame
    mov r0, r0, lsr #4
    and r0, r0, #1
    add r0, r0, #7
    ldr r2, =S_pointer
    ldr r3, =T_pointer
    bl sprite
    b 9f
1:  gld r5, face
    cmp r5, #0
    beq 2f
    sub r5, r5, #1
    gld r0, t_done
    gld r1, frame
    cmp r0, #0
    bne 3f
    tst r1, #4                  @ talking
    movne r5, #1
    b 4f
3:  cmp r5, #0                  @ blinking now and then
    bne 4f
    and r1, r1, #127
    cmp r1, #6
    movlo r5, #2
4:  ldr r2, =S_mate
    ldr r3, =T_mate
    add r3, r3, r5, lsl #4
    mov r0, #6
    mov r1, #124
    bl sprite
2:  gld r0, t_done
    cmp r0, #0
    cmpne r6, #0
    beq 9f
    gld r1, frame
    mov r1, r1, lsr #4
    and r1, r1, #1
    add r1, r1, #142
    mov r0, #221
    ldr r2, =S_button
    ldr r3, =T_button
    bl sprite
9:  pop {r4-r6, lr}
    bx lr

@ Clock, passengers aboard and the tide board.
draw_board:
    push {r4-r8, lr}
    gld r0, now
    mov r1, #60
    bl divide
    mov r7, r1
    add r0, r0, #20
    cmp r0, #24
    subhs r0, r0, #24
    mov r5, #3
    bl two_digits
    mov r0, #10
    bl digit
    sub r5, r5, #2
    mov r0, r7
    bl two_digits

    add r5, r11, #g_seats       @ who is aboard, by reason
    gld r6, night
    add r6, r6, #0x500
    mov r7, #10
    mov r8, #3
1:  ldr r0, [r5], #4
    cmp r0, #ABOARD
    bne 2f
    ldrb r3, [r6, #2]
    ldr r2, =T_bubble
    add r3, r2, r3, lsl #2
    ldr r2, =S_bubble
    mov r0, r8
    mov r1, #18
    bl sprite
    add r8, r8, #17
2:  add r6, r6, #16
    subs r7, r7, #1
    bne 1b

    mov r1, #0
    bl night_now
    mov r5, r0
    gld r0, now
    add r0, r0, #8
    gld r1, night
    ldrb r0, [r1, r0]
    cmp r0, r5
    ldr r3, =T_arrow
    addlo r3, r3, #1
    add r1, r5, r5, lsl #1
    mov r1, r1, lsr #4          @ thirty pixels for the whole range
    rsb r1, r1, #29
    mov r0, #216
    ldr r2, =S_arrow
    bl sprite
    mov r0, #222
    mov r1, #2
    ldr r2, =S_gauge
    ldr r3, =T_gauge
    bl sprite
    pop {r4-r8, lr}
    bx lr

two_digits:
    push {lr}
    mov r1, #10
    bl divide
    push {r1}
    bl digit
    pop {r0}
    bl digit
    pop {lr}
    bx lr

digit:
    push {lr}
    ldr r3, =T_digit
    add r3, r3, r0, lsl #1
    mov r0, r5
    mov r1, #2
    ldr r2, =S_digit
    bl sprite
    add r5, r5, #7
    pop {lr}
    bx lr
.ltorg

@ Pointer bracket, flag, the proposed way, and everyone who is waiting.
draw_marks:
    push {r4-r10, lr}
    gld r0, mode
    cmp r0, #MD_DONE
    beq 1f
    gld r0, cursor
    ldr r5, =d_at
    add r5, r5, r0, lsl #1
    ldrb r0, [r5]
    ldrb r1, [r5, #1]
    sub r0, r0, #16
    sub r1, r1, r4
    sub r1, r1, #18
    gld r2, frame
    tst r2, #16
    addne r1, r1, #1
    ldr r2, =S_bracket
    ldr r3, =T_bracket | 0x400
    bl sprite
1:  bl walk_path
    gld r0, dest
    gld r1, mode
    cmp r1, #MD_PLAN
    ldreq r0, [r11, #g_p_place]
    cmp r0, #PLACES
    bhs 2f
    ldr r5, =d_at
    add r5, r5, r0, lsl #1
    ldrb r0, [r5]
    ldrb r1, [r5, #1]
    sub r0, r0, #4
    sub r1, r1, r4
    sub r1, r1, #14
    ldr r2, =S_flag
    ldr r3, =T_flag | 0x400
    bl sprite

2:  gld r5, night               @ bubbles over the berths
    add r5, r5, #0x500
    add r6, r11, #g_seats
    mov r7, #10
    mov r10, #0                 @ bubbles already at each berth, a nibble each
3:  ldr r0, [r6], #4
    cmp r0, #WAITING
    bne 4f
    ldrb r8, [r5]
    mov r0, r8, lsl #2
    mov r9, r10, lsr r0
    and r9, r9, #15
    mov r1, #1
    add r10, r10, r1, lsl r0
    ldr r0, =d_at
    add r0, r0, r8, lsl #1
    ldrb r1, [r0, #1]
    ldrb r0, [r0]
    sub r0, r0, #8
    mov r2, r9, lsl #4
    add r0, r0, r2              @ side by side
    sub r1, r1, r4
    sub r1, r1, #32
    gld r2, frame
    add r2, r2, r7, lsl #3
    tst r2, #24
    subeq r1, r1, #1
    ldrb r3, [r5, #2]
    mov r3, r3, lsl #2
    ldrh r2, [r5, #8]           @ red edge when time is short
    gld r12, now
    sub r2, r2, r12
    cmp r2, #30
    ldr r12, =T_bubble | 0x400
    addge r3, r3, r12
    ldr r12, =T_urgent | 0x400
    addlt r3, r3, r12
    ldr r2, =S_bubble
    bl sprite
4:  add r5, r5, #16
    subs r7, r7, #1
    bne 3b
    pop {r4-r10, lr}
    bx lr
.ltorg

@ Work out the marks along the way to the proposed berth, once.
@ Leaves g_think at 1 if any of it is in fog.
fn draw_path
    push {r4-r9, lr}
    mov r0, #0
    gst r0, think
    gst r0, path_n
    gld r0, p_verdict
    cmp r0, #REFUSE
    beq 9f
    gld r4, a_start
    gld r5, a_time
    gld r0, p_wait
    add r5, r5, r0
    gld r6, p_place
    add r7, r11, #g_path & 0xff
    add r7, r7, #g_path & 0xff00
    mov r8, #1
    str r4, [r7], #4
1:  cmp r4, r6
    beq 3f
    mov r0, r4
    mov r1, r5
    mov r2, r6
    mov r3, #0
    bl crew_route
    cmn r0, #1
    beq 3f
    mov r9, r1
    mov r1, r4
    mov r2, r9
    bl find_channel
    mov r2, r0
    ldrb r0, [r2, #4]
    ldrb r3, [r2, #5]
    push {r0, r3}
    mov r1, #TABLE
    bl night_now
    pop {r1, r3}
    cmp r3, r0
    blo 2f
    mov r1, r1, lsl #1
    gset think, 1
2:  add r5, r5, r1
    mov r4, r9
    str r4, [r7], #4
    add r8, r8, #1
    cmp r8, #12
    blo 1b
3:  gst r8, path_n
9:  pop {r4-r9, lr}
    bx lr

@ Lanterns along the proposed way, with one running ahead.
walk_path:
    push {r4-r10, lr}
    gld r0, mode
    cmp r0, #MD_PLAN
    bne 9f
    gld r5, path_n
    subs r5, r5, #1
    ble 9f
    add r6, r11, #g_path & 0xff
    add r6, r6, #g_path & 0xff00
    gld r9, frame
    mov r9, r9, lsr #2
1:  ldr r1, [r6], #4
    ldr r2, [r6]
    ldr r0, =d_at
    add r0, r0, r1, lsl #1
    ldrb r7, [r0]
    ldrb r8, [r0, #1]
    mov r7, r7, lsl #8
    mov r8, r8, lsl #8
    bl find_channel
    ldrb r10, [r0, #4]
    ldrsh r1, [r0, #8]
    ldrsh r2, [r0, #10]
    cmp r3, #0
    rsbne r1, r1, #0
    rsbne r2, r2, #0
2:  push {r1, r2}
    add r7, r7, r1, lsl #1
    add r8, r8, r2, lsl #1
    sub r9, r9, #1
    mov r0, r7, asr #8
    sub r0, r0, #4
    mov r1, r8, asr #8
    sub r1, r1, #4
    sub r1, r1, r4
    ldr r2, =S_dot
    ldr r3, =T_dot | 0x400
    tst r9, #7
    addeq r3, r3, #1
    bl sprite
    pop {r1, r2}
    subs r10, r10, #2
    bgt 2b
    subs r5, r5, #1
    bne 1b
9:  pop {r4-r10, lr}
    bx lr

@ The ferry: placed along her channel, turned toward her course, with a
@ lamp, a wake and an engine.
draw_ferry:
    push {r4-r10, lr}
    gld r1, node
    ldr r5, =d_at
    add r0, r5, r1, lsl #1
    ldrb r6, [r0]
    ldrb r7, [r0, #1]
    gld r0, left
    cmp r0, #0
    beq 2f
    gld r2, next
    bl find_channel
    ldrb r8, [r0, #6]
    cmp r3, #0
    addne r8, r8, #128
    and r8, r8, #255
    gld r0, leg                 @ progress in 1/4096 of the way
    gld r1, left
    sub r2, r0, r1
    add r2, r2, r2, lsl #2
    gld r1, sub
    add r2, r1, r2, lsl #2
    add r1, r0, r0, lsl #2
    mov r1, r1, lsl #2
    mov r0, r2, lsl #12
    bl divide
    gld r1, next
    add r1, r5, r1, lsl #1
    ldrb r2, [r1]
    ldrb r3, [r1, #1]
    sub r2, r2, r6
    sub r3, r3, r7
    mul r1, r0, r2
    add r6, r6, r1, asr #12
    mul r1, r0, r3
    add r7, r7, r1, asr #12
    gld r0, heading             @ turn the short way round
    sub r1, r8, r0
    mov r1, r1, lsl #24
    movs r1, r1, asr #24
    beq 1f
    addgt r0, r0, #2
    sublt r0, r0, #2
    cmp r1, #1
    cmpne r1, #-1
    moveq r0, r8
    and r0, r0, #255
    gst r0, heading
1:  gld r0, frame               @ leave some wake astern
    tst r0, #7
    bne 2f
    gld r1, mode
    cmp r1, #MD_ROAM
    bne 2f
    mov r0, r0, lsr #3
    and r0, r0, #7
    add r0, r0, r0, lsl #1
    add r9, r11, #g_wake & 0xff
    add r9, r9, #g_wake & 0xff00
    add r9, r9, r0, lsl #2
    gld r0, heading
    bl point
    sub r0, r6, r0, asr #5
    sub r1, r7, r1, asr #5
    mov r2, #1
    stm r9, {r0-r2}
2:  gst r6, ship_x
    gst r7, ship_y

    gld r0, heading             @ rotation for the sprite hardware
    bl point
    ldr r2, =sprites
    strh r0, [r2, #6]
    strh r1, [r2, #14]
    strh r0, [r2, #30]
    rsb r1, r1, #0
    strh r1, [r2, #22]
    sub r0, r6, #32
    sub r1, r7, #32
    sub r1, r1, r4
    gld r2, frame               @ she rides the swell
    tst r2, #32
    addne r1, r1, #1
    ldr r2, =S_ferry | 0x03000000
    cmp r7, #58                 @ under the bridge, not over it
    ldrhs r3, =T_ferry | 0x800
    ldrlo r3, =T_ferry | 0xc00
    bl sprite

    gld r0, heading             @ the lamp on the bow
    bl point
    add r0, r6, r0, asr #4
    sub r0, r0, #8
    add r1, r7, r1, asr #4
    sub r1, r1, #8
    sub r1, r1, r4
    ldr r2, =S_halo | 0x04000000
    ldr r3, =T_halo | 0x800
    bl sprite

    add r9, r11, #g_wake & 0xff
    add r9, r9, #g_wake & 0xff00
    mov r10, #8
3:  ldr r5, [r9, #8]
    cmp r5, #0
    beq 4f
    add r0, r5, #1
    cmp r0, #56
    movhs r0, #0
    str r0, [r9, #8]
    ldr r0, [r9]
    ldr r1, [r9, #4]
    sub r0, r0, #4
    sub r1, r1, #4
    sub r1, r1, r4
    mov r3, r5, lsr #4
    ldr r2, =T_puff | 0xc00
    add r3, r3, r2
    ldr r2, =S_puff
    bl sprite
4:  add r9, r9, #12
    subs r10, r10, #1
    bne 3b
    pop {r4-r10, lr}
    bx lr

@ r0 = angle. Returns r0 = cosine and r1 = sine, 256 to one.
point:
    ldr r2, =d_sine
    add r1, r0, #64
    and r1, r1, #255
    and r0, r0, #255
    mov r0, r0, lsl #1
    mov r1, r1, lsl #1
    ldrsh r1, [r2, r1]
    ldrsh r0, [r2, r0]
    eor r0, r0, r1
    eor r1, r0, r1
    eor r0, r0, r1
    bx lr
.ltorg

@ Other ships, buoys, lamplight on the water, gulls and rain.
draw_scenery:
    push {r4-r8, lr}
    mov r1, #TABLE * 2
    bl night_now
    mov r5, r0
    ldr r6, =d_at
1:  tst r5, #1
    beq 2f
    ldrb r0, [r6]
    ldrb r1, [r6, #1]
    sub r0, r0, #10
    sub r1, r1, r4
    sub r1, r1, #8
    gld r2, frame
    tst r2, #64
    addne r1, r1, #1
    ldr r2, =S_coaster
    ldr r3, =T_coaster | 0x800
    bl sprite
2:  add r6, r6, #2
    movs r5, r5, lsr #1
    bne 1b

    ldr r6, =d_at + PLACES * 2
    mov r5, #0
3:  ldrb r0, [r6], #1
    ldrb r1, [r6], #1
    sub r0, r0, #4
    sub r1, r1, r4
    sub r1, r1, #10
    gld r2, frame
    add r2, r2, r5, lsl #5
    add r2, r2, r5, lsl #2
    ldr r3, =T_buoy | 0x800
    tst r2, #0x60
    addeq r3, r3, #2
    ldr r2, =S_buoy
    bl sprite
    add r5, r5, #1
    cmp r5, #NODES - PLACES
    blo 3b

    ldr r6, =d_streaks
    mov r5, #0
4:  ldrb r0, [r6], #1
    cmp r0, #0
    beq 5f
    ldrb r1, [r6], #1
    sub r0, r0, #4
    sub r1, r1, r4
    gld r3, frame
    add r3, r3, r5, lsl #3
    mov r3, r3, lsr #3
    and r3, r3, #3
    ldr r2, =T_streak | 0x800
    add r3, r2, r3, lsl #1
    ldr r2, =S_streak | 0x04000000
    bl sprite
    add r5, r5, #1
    b 4b

5:  mov r1, #TABLE * 3
    bl night_now
    tst r0, #RAIN
    beq 9f
    mov r5, #0
6:  gld r2, frame
    mov r0, #53
    mul r0, r5, r0
    sub r0, r0, r2, lsl #1
    and r0, r0, #255
    mov r1, #97
    mul r1, r5, r1
    add r1, r1, r2, lsl #2
    add r1, r1, r2
    and r1, r1, #127
    sub r1, r1, #8
    ldr r2, =S_rain
    ldr r3, =T_rain | 0x800
    bl sprite
    add r5, r5, #1
    cmp r5, #22
    blo 6b
    @ Lightning lifts the picture by a third at most, and fades slowly.
    gld r0, flash
    cmp r0, #0
    beq 7f
    gld r1, frame
    tst r1, #3
    subeq r0, r0, #1
    gst r0, flash
    b 9f
7:  gld r0, song
    cmp r0, #3
    bne 9f
    gld r0, frame
    ldr r1, =0x3ff
    and r0, r0, r1
    ldr r1, =0x2f0
    cmp r0, r1
    bne 9f
    gset flash, 5
    sfx thunder
9:  pop {r4-r8, lr}
    bx lr
.ltorg

.text
