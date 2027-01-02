@ Draw the living harbor: tide, ripples, light, fog, ships and markers.

@ The whole picture is rebuilt every frame, so this runs from IWRAM too.
.equ EDGE_TOP, 2                 @ where bubbles stop when their berth is out of view
.equ EDGE_LOW, 102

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
    cmpne r2, #MD_ASK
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
    bl draw_board               @ before the glow, or the glow shows through it
    bl draw_light
    bl draw_fog
    mov r0, #1
    gld r1, mode
    cmp r1, #MD_PLAN
    cmpne r1, #MD_TOLD
    movne r0, #0
    cmp r1, #MD_SLIP
    cmpne r1, #MD_ASK
    cmpne r1, #MD_PAUSE
    cmpne r1, #MD_LIST
    moveq r0, #2
    bl panel_sprites
    bl draw_marks
    bl draw_ferry
    bl draw_people
    bl draw_scenery
    pop {r4-r10, lr}
    bx lr

@ The tide is sixteen colours for each height. Ripples take turns.
draw_sea:
    push {lr}
    mov r1, #0
    bl night_now
    ldr r1, =d_tides
    for_screen r1, 160 * 32
    add r1, r1, r0, lsl #5
    ldr r0, =pal_source
    mov r2, #32
    bl copy
    gld r0, frame
    mov r0, r0, lsr #3
    and r0, r0, #7
    ldr r1, =d_ripples
    for_screen r1, 64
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
    push {r0, r1}
    mov r1, #TABLE              @ in fog the blend would eat the tower
    bl night_now
    cmp r0, #216
    pop {r0, r1}
    ldrlo r3, =T_ring | 0x800
    ldr r2, =S_glow | 0x04000000
    bl sprite
9:  pop {lr}
    bx lr

draw_fog:
    push {r5, r10, lr}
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
    subs r2, r1, #196           @ far fog starts beyond the edge of the map
    addgt r1, r1, r2
    ldr r0, =316                @ where the bank begins in its picture
    subs r0, r0, r1
    movmi r0, #0
    gld r1, song                @ how high the sea runs
    cmp r1, #STORM
    moveq r10, #2
    movne r10, #0
    gld r1, frame
    mov r2, r1, lsr #2
    add r2, r2, r4
    mov r1, r1, lsr #1
    mov r3, r4
    bl fog_rows
    pop {r5, r10, lr}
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
    gld r0, top
    sub r5, r5, r0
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
    gld r4, top                 @ more above, or more below
    cmp r4, #0
    beq 11f
    mov r0, #226
    mov r1, #124
    ldr r2, =S_arrow
    ldr r3, =T_arrow
    bl sprite
11: gld r0, list_n
    add r4, r4, #3
    cmp r4, r0
    bhs 9f
    mov r0, #226
    mov r1, #147
    ldr r2, =S_arrow
    ldr r3, =T_arrow + 1
    bl sprite
    b 9f
1:  gld r5, face
    cmp r5, #0
    beq 2f
    subs r3, r5, #FACES         @ a passenger's own face
    blt 11f
    ldr r2, =T_face
    add r3, r2, r3, lsl #4
    ldr r2, =S_face
    mov r0, #6
    mov r1, #124
    bl sprite
    b 2f
11: sub r5, r5, #1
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
    mov r0, #38                 @ when the watch ends
    mov r1, #2
    ldr r2, =S_until
    ldr r3, =T_until
    bl sprite
    gld r0, mode                @ lying still: say what runs the clock
    cmp r0, #MD_ROAM
    bne 11f
    bl under_way
    cmp r0, #0
    gldeq r0, toast
    cmpeq r0, #0
    bne 11f
    mov r0, #204                @ at the end of the card's first line
    mov r1, #123
    ldr r2, =S_holdr
    ldr r3, =T_holdr
    bl sprite
11: mov r0, #0
    mov r1, #0
    bl plate
    mov r0, #32
    mov r1, #0
    bl plate
    mov r0, #40
    mov r1, #0
    bl plate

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
    add r1, r0, r0, lsl #1
    mov r1, r1, lsr #4          @ thirty pixels for the whole range
    rsb r5, r1, #27
    mov r1, #TABLE * 3
    bl night_now
    ldr r3, =T_arrow
    tst r0, #EBBING
    addne r3, r3, #1
    tst r0, #MAKING | EBBING
    ldreq r3, =T_slack
    mov r1, r5
    mov r0, #216
    ldr r2, =S_arrow
    bl sprite
    mov r0, #195
    mov r1, #8
    ldr r2, =S_tide
    ldr r3, =T_tide
    bl sprite
    mov r0, #222
    mov r1, #0
    ldr r2, =S_gauge
    ldr r3, =T_gauge
    bl sprite
    mov r0, #194
    mov r1, #0
    bl plate
    mov r0, #208
    mov r1, #0
    bl plate
    mov r0, #194
    mov r1, #16
    bl plate
    mov r0, #208
    mov r1, #16
    bl plate
    pop {r4-r8, lr}
    bx lr

@ A dark ground at r0, r1. It goes behind what was drawn before it, and covers
@ whatever the harbor puts there.
plate:
    ldr r2, =S_plate
    ldr r3, =T_plate
    b sprite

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
    mov r12, #0                 @ out of view: wait at the edge, with an arrow
    cmp r1, #EDGE_TOP
    movlt r12, #1
    movlt r1, #EDGE_TOP
    cmp r1, #EDGE_LOW
    movgt r12, #2
    movgt r1, #EDGE_LOW
    addgt r0, r0, #34           @ beside the fort, not over it
    cmp r12, #0
    beq 31f
    push {r0, r1}
    add r0, r0, #4
    gld r2, frame
    mov r2, r2, lsr #4
    and r2, r2, #1
    ldr r3, =T_arrow | 0x400
    cmp r12, #2
    addne r1, r1, #17
    addeq r3, r3, #1
    subeq r1, r1, #9
    add r1, r1, r2
    ldr r2, =S_arrow
    bl sprite
    pop {r0, r1}
31: gld r2, frame
    add r2, r2, r7, lsl #3
    tst r2, #24
    subeq r1, r1, #1
    ldrb r3, [r5, #2]
    mov r3, r3, lsl #2
    rsb r2, r7, #10             @ red edge when time is short
    due_of r2, r2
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
@ Leaves g_slow at 1 if any of it is in fog.
fn draw_path
    push {r4-r9, lr}
    mov r0, #0
    gst r0, slow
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
    gset slow, 1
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
    cmp r1, r2                  @ at anchor: she only swings a little
    ldreq r8, [r11, #g_heading]
    beq 21f
    bl find_channel
    ldrb r8, [r0, #6]
    cmp r3, #0
    addne r8, r8, #128
    and r8, r8, #255
21:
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
    gld r1, node
    gld r2, next
    cmp r1, r2
    beq 2f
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

    gld r0, song                @ rotation for the sprite hardware
    cmp r0, #STORM
    gld r0, heading
    bne 10f
    gld r1, frame               @ in a storm she rolls and yaws
    ldr r2, =d_sine
    and r1, r1, #127
    mov r1, r1, lsl #2
    ldrsh r1, [r2, r1]
    add r0, r0, r1, asr #5
10: bl point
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
    gld r3, song
    cmp r3, #STORM
    bne 11f
    ldr r3, =d_sine
    add r2, r2, r2, lsl #1
    and r2, r2, #255
    mov r2, r2, lsl #1
    ldrsh r2, [r3, r2]
    add r1, r1, r2, asr #7
    b 12f
11: tst r2, #32
    addne r1, r1, #1
12: ldr r2, =S_ferry | 0x03000000
    ldr r3, =T_ferry | 0x800
    cmp r6, #112                @ under the bridge, not over it
    bhs 13f
    sub r12, r7, #28
    cmp r12, #30
    addlo r3, r3, #0x400
13:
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

@ The people: waiting on the quay, walking aboard, and going home.
draw_people:
    push {r4-r10, lr}
    gld r5, night
    add r5, r5, #0x500
    mov r6, #0
    mov r10, #0                 @ how many wait at each berth, a nibble each
1:  add r0, r11, #g_walk & 0xff
    add r0, r0, #g_walk & 0xff00
    add r0, r0, r6, lsl #2
    ldr r9, [r0]
    cmp r9, #0
    bne 4f
    add r0, r11, #g_seats
    ldr r0, [r0, r6, lsl #2]
    cmp r0, #WAITING
    bne 8f
    ldrb r0, [r5]
    bl spot
    mov r0, r0, lsl #2
    mov r2, r10, lsr r0
    and r2, r2, #15
    mov r3, #1
    add r10, r10, r3, lsl r0
    ldrb r7, [r1]
    ldrb r8, [r1, #1]
    ldrsb r3, [r1, #2]
    mla r7, r3, r2, r7
    gld r0, frame               @ a wave now and then, and often when it is late
    add r0, r0, r6, lsl #5
    due_of r2, r6
    gld r3, now
    sub r2, r2, r3
    cmp r2, #30
    movlt r2, #0x40
    movge r2, #0xc0
    and r3, r0, r2
    cmp r3, r2
    movne r3, #0
    bne 7f
    mov r3, r0, lsr #3
    and r3, r3, #1
    b 7f

4:  and r0, r9, #255            @ walking: kind, step, berth
    mov r2, r9, lsl #16
    mov r2, r2, lsr #24
    add r2, r2, #2
    cmp r0, #1                  @ 64 steps to board, 128 to get home
    moveq r3, #64
    movne r3, #128
    cmp r2, r3
    add r3, r11, #g_walk & 0xff
    add r3, r3, #g_walk & 0xff00
    movhs r9, #0
    strhs r9, [r3, r6, lsl #2]
    bhs 8f
    bic r9, r9, #0xff00
    orr r9, r9, r2, lsl #8
    str r9, [r3, r6, lsl #2]
    mov r12, r2
    push {r0}
    mov r0, r9, lsr #16
    bl spot
    ldr r2, =d_at
    add r2, r2, r0, lsl #1
    pop {r0}
    cmp r0, #1
    beq 5f
    cmp r12, #64
    subhs r12, r12, #64         @ from the quay to the door
    addhs r2, r1, #3
    bhs 6f
    rsb r12, r12, #64           @ from the ferry to the quay
    b 6f
5:
6:  ldrb r7, [r1]               @ r12 64ths of the way from spot r1 to spot r2
    ldrb r8, [r1, #1]
    ldrb r0, [r2]
    ldrb r3, [r2, #1]
    sub r0, r0, r7
    sub r3, r3, r8
    mul r0, r12, r0
    mul r3, r12, r3
    add r7, r7, r0, asr #6
    add r8, r8, r3, asr #6
    gld r3, frame
    mov r3, r3, lsr #3
    and r3, r3, #1
    add r3, r3, #2
7:  ldrb r0, [r5, #5]
    add r3, r3, r0, lsl #2
    ldr r2, =T_figure | 0x800
    add r3, r2, r3, lsl #1
    sub r0, r7, #4
    sub r1, r8, #15
    sub r1, r1, r4
    ldr r2, =S_figure
    bl sprite
8:  add r5, r5, #16
    add r6, r6, #1
    cmp r6, #10
    blo 1b
    pop {r4-r10, lr}
    bx lr

@ r0 = berth. Returns r1 = where its people stand.
spot:
    ldr r1, =d_spots
    add r1, r1, r0, lsl #3
    bx lr
.ltorg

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
    gld r5, ships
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

5:  bl draw_tower
    bl draw_flood
    gld r0, song                @ a horn far out, while there is fog
    cmp r0, #FOGGY
    ldreq r0, [r11, #g_frame]
    ldreq r1, =0x3ff
    andeq r0, r0, r1
    ldreq r1, =0x180
    cmpeq r0, r1
    bne 51f
    mov r0, #SND_horn
    mov r2, #30
    bl play_far
51:
    mov r1, #TABLE * 3
    bl night_now
    tst r0, #RAIN
    beq 9f
    mov r0, #120
    bl rain
    gld r0, song
    cmp r0, #STORM
    bleq lightning
9:  pop {r4-r8, lr}
    bx lr

@ Rain over the top r0 lines. In a storm it is thicker and drives harder.
fn rain
    push {r4-r8, lr}
    mov r7, r0
    gld r8, song
    cmp r8, #STORM
    movne r6, #22
    moveq r6, #40
    mov r5, #0
1:  gld r2, frame
    mov r0, #53
    mul r0, r5, r0
    sub r0, r0, r2, lsl #1
    cmp r8, #STORM
    subeq r0, r0, r2, lsl #1
    and r0, r0, #255
    mov r1, #97
    mul r1, r5, r1
    add r1, r1, r2, lsl #2
    add r1, r1, r2
    cmp r8, #STORM
    addeq r1, r1, r2, lsl #1
    and r1, r1, #127
    sub r1, r1, #8
    cmp r1, r7
    bge 2f
    ldr r2, =S_rain
    ldr r3, =T_rain | 0x800
    cmp r8, #STORM
    bne 3f
    tst r5, #1
    ldrne r2, =S_sheet
    ldrne r3, =T_sheet | 0x800
3:  bl sprite
2:  add r5, r5, #1
    cmp r5, r6
    blo 1b
    pop {r4-r8, lr}
    bx lr

@ A strike is one flash, or two a third of a second apart. Strikes are at least
@ four seconds apart, so there are never three flashes in one second.
lightning:
    push {r4, lr}
    gld r0, flash               @ let the last one fade
    cmp r0, #0
    gld r1, frame
    beq 1f
    tst r1, #1
    subeq r0, r0, #1
    gst r0, flash
1:  gld r4, strike
    subs r4, r4, #1
    bmi 3f                      @ the first strike waits for its turn too
    gst r4, strike
    ldr r0, =280                @ the second flash of a double strike
    cmp r4, r0
    gld r0, seed
    tsteq r0, #0x100
    beq 9f
    ldr r0, =280
    cmp r4, r0
    beq 2f
    cmp r4, #0
    bne 9f
    gld r0, seed                @ and when will the next one be?
    mov r0, r0, lsr #4
    ldr r1, =0x1ff
    and r0, r0, r1
    add r0, r0, #300
    gst r0, strike
    sfx thunder
2:  gld r0, sv_flash
    cmp r0, #0
    moveq r0, #8
    movne r0, #2
    gst r0, flash
    b 9f
3:  gset strike, 300
9:  pop {r4, lr}
    bx lr

@ On the bright screen the lighthouse stands in front of the fog, or its pale
@ walls would be lost in it.
draw_tower:
    push {lr}
    gld r0, sv_screen
    cmp r0, #2
    bne 9f
    mov r1, #TABLE
    bl night_now
    cmp r0, #224
    bhs 9f
    bl lamp_lit
    cmp r0, #0
    ldr r3, =T_tower | 0x400
    addeq r3, r3, #8
    mov r0, #208
    rsb r1, r4, #85
    ldr r2, =S_tower
    bl sprite
9:  pop {lr}
    bx lr

@ On a spring tide the sea stands over the planks. Only the lamp is above it.
draw_flood:
    push {r4-r6, lr}
    mov r1, #0
    bl night_now
    cmp r0, #SPRING * 32
    blo 9f
    ldr r1, =d_tides            @ these sprites wear the water's own colors
    for_screen r1, 160 * 32
    add r1, r1, r0, lsl #5
    ldr r0, =pal_source + 0x200 + 7 * 32
    mov r2, #32
    bl copy
    gld r0, sv_screen
    cmp r0, #2
    ldrne r1, =0x5ed0           @ foam and wet light
    ldreq r1, =0x7bda
    ldr r0, =pal_source + 0x200 + 7 * 32
    strh r1, [r0, #2]
    ldr r1, =0x7bde
    strh r1, [r0, #4]
    ldr r5, =flood_at
    mov r6, #0
1:  ldrb r0, [r5], #1
    ldrb r1, [r5], #1
    sub r1, r1, r4
    gld r3, frame
    mov r3, r3, lsr #4
    and r3, r3, #1
    add r3, r3, r6, lsl #1
    ldr r2, =T_flood | 0x800
    add r3, r2, r3, lsl #2
    ldr r2, =S_flood
    bl sprite
    add r6, r6, #1
    cmp r6, #3
    blo 1b
9:  pop {r4-r6, lr}
    bx lr
.ltorg
flood_at:                       @ quay, upper quay and marsh
    .byte 44, 92, 44, 82, 36, 162
    .balign 4

.text
