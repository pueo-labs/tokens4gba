@ The watch itself: pointing, ordering, the crew's answers and the radio.

.text

play_start:
    push {r4, lr}
    ldr r0, =VRAM
    ldr r1, =d_map_tiles
    ldr r2, =N_map_tiles
    bl copy
    bl breathe
    ldr r0, =VRAM + 0x8000
    ldr r1, =d_fog_tiles
    ldr r2, =N_fog_tiles
    bl copy
    bl breathe
    ldr r0, =VRAM + 0xb000
    ldr r1, =d_fog_map
    mov r2, #0x1000
    bl copy
    bl breathe
    ldr r0, =VRAM + 0xe800
    ldr r1, =d_map_land
    mov r2, #0x800
    bl copy
    bl breathe
    ldr r0, =VRAM + 0xf000
    ldr r1, =d_map_sea
    mov r2, #0x800
    bl copy
    bl breathe
    bl play_colors
    display 0x08, 0x1c0c        @ panel and beam
    display 0x0a, 0x5609        @ fog, two screens wide
    display 0x0c, 0x1d02        @ land and buildings
    display 0x0e, 0x1e03        @ sea floor
    display 0x10, 0
    display 0x12, 0
    display 0x14, 0
    display 0x16, 0
    display 0x18, 0
    display 0x1c, 0
    display 0x44, 0x00a0
    display 0x48, 0x1f3d
    display 0x4a, 0x003e
    display 0x50, 0x3c43
    display 0x52, 0x0c07
    ldr r0, =hd_window
    mov r1, #1
    str r1, [r0]
    mov r1, #0
    str r1, [r0, #4]            @ no sky
    ldr r0, =hd_to
    ldr r1, =0x04000014
    ldr r2, =0xa6600003         @ fog, land and sea, twelve bytes a line
    mov r3, #12
    stm r0, {r1-r3}

    gld r0, night_no
    bl night_at
    gst r0, night
    bl harbor_reset
    mov r0, #0
    gst r0, cursor
    gst r0, card
    gst r0, think
    gst r0, mode
    gst r0, heading
    gst r0, scroll
    gst r0, a_why
    mvn r1, #0
    gst r1, shown
    mov r0, #20
    gst r0, cam
    add r0, r11, #g_wake & 0xff
    add r0, r0, #g_wake & 0xff00
    mov r1, #(24 + 10)          @ no wake, and nobody walking
    mov r2, #0
1:  str r2, [r0], #4
    subs r1, r1, #1
    bne 1b
    gld r4, night
    ldr r1, =1454
    ldrh r0, [r4, r1]
    bl play_song
    ldrb r0, [r4, #TABLE * 3]
    tst r0, #RAIN
    moveq r0, #SND_lapping + 1
    movne r0, #SND_raining + 1
    ldr r1, =ambient_to
    str r0, [r1]
    mov r0, #40
    bl panel_to
    mov r0, #0
    gst r0, toast
    gst r0, top
    bl draw_harbor
    display 0x00, 0x7f40
    pop {r4, lr}
    bx lr

play_colors:
    push {lr}
    ldr r0, =pal_source + 32
    ldr r1, =d_map_pal
    for_screen r1, 10 * 32
    mov r2, #(10 * 32)
    bl copy
    ldr r0, =pal_source + 13 * 32
    ldr r1, =d_fog_pal
    for_screen r1, 32
    mov r2, #32
    bl copy
    pop {lr}
    bx lr

play_step:
    push {r4, lr}
    gld r0, fade_dir
    cmp r0, #0
    bmi 1f
    gld r0, mode
    ldr r1, =play_modes
    ldr r0, [r1, r0, lsl #2]
    mov lr, pc
    bx r0
1:  bl panel_step
    bl draw_harbor
    pop {r4, lr}
    bx lr

play_modes:
    .word roam, slip, think, plan, told, read_log, pause, wind_up, people
.ltorg

@ Speak in the panel for a while without stopping the clock. r0 = message.
toast:
    push {lr}
    bl speak
    gset toast, 130
    pop {lr}
    bx lr

@ Say something the player has to hear. Time waits until they press A.
announce:
    push {lr}
    bl speak
    gset mode, MD_TOLD
    pop {lr}
    bx lr

@ Free play: the clock runs, the radio talks, and you point.
roam:
    push {r4, r5, lr}
    gld r0, ev_out              @ hear the radio out before anything moves
    gld r1, ev_in
    cmp r0, r1
    beq 1f
    bl radio
    b 9f
1:  gld r0, over
    cmp r0, #0
    bne 7f
    gld r0, keys                @ hold R to let time pass, and pass faster
    tst r0, #KEY_R
    mov r2, #1
    beq 11f
    mov r2, #4
    mov r0, #0
    gst r0, scroll
    gld r1, toast
    cmp r1, #0
    gst r0, toast
    mvnne r0, #0
    strne r0, [r11, #g_shown]
11: gld r0, scroll              @ time waits while you point and read
    gld r1, toast
    orr r0, r0, r1
    gld r1, fade_dir
    orrs r0, r0, r1
    bne 12f
    gld r0, sub
    add r0, r0, r2
    gst r0, sub
    cmp r0, #FRAMES
    blo 12f
    sub r0, r0, #FRAMES
    gst r0, sub
    bl harbor_tick
12: gld r4, new
    gld r0, cursor              @ point at another berth
    ldr r1, =d_near
    add r1, r1, r0, lsl #2
    mov r5, r0
    tst r4, #KEY_UP
    ldrbne r5, [r1]
    tst r4, #KEY_DOWN
    ldrbne r5, [r1, #1]
    tst r4, #KEY_LEFT
    ldrbne r5, [r1, #2]
    tst r4, #KEY_RIGHT
    ldrbne r5, [r1, #3]
    tst r4, #0xf0
    beq 2f
    gst r5, cursor
    gset scroll, READING
    mov r0, #0
    gst r0, toast
    gst r0, card
    mvn r0, #0
    gst r0, shown
    sfx tick
2:  tst r4, #KEY_L              @ the next card at this berth
    beq 3f
    gld r0, card
    add r0, r0, #1
    gst r0, card
    gset scroll, READING
    mov r0, #0
    gst r0, toast
3:  tst r4, #KEY_A
    beq 4f
    gld r0, toast               @ A clears a message before it opens the slip
    cmp r0, #0
    bne 31f
    bl open_slip
    b 9f
4:  tst r4, #KEY_B
    beq 5f
    gld r0, dest
    cmp r0, #NOWHERE
    beq 9f
    gset dest, NOWHERE
    sfx no
    gset face, 1
    ldr r0, =M_HALTS
    bl announce
    b 9f
31: gset toast, 1
    b 8f
5:  tst r4, #KEY_SELECT
    beq 6f
    sfx tick
    bl open_list
    b 9f
6:  tst r4, #KEY_START
    beq 8f
    gset mode, MD_PAUSE
    mov r0, #0
    gst r0, row
    gst r0, top
    gst r0, page
    sfx tick
    bl pause_menu
    b 9f
7:  gset mode, MD_DONE
    mov r0, #SC_RESULT
    bl go_scene
    b 9f
8:  bl cards
9:  pop {r4, r5, lr}
    bx lr

@ When the radio is quiet, show what is known about the chosen berth.
cards:
    push {r4-r8, lr}
    gld r0, toast
    cmp r0, #0
    beq 1f
    subs r0, r0, #1
    gst r0, toast
    bne 9f
    mvn r0, #0
    gst r0, shown
1:  gld r0, cursor
    gld r1, card
    gld r2, ev_in
    orr r0, r0, r1, lsl #8
    orr r0, r0, r2, lsl #16
    gld r1, shown
    cmp r0, r1
    beq 9f
    gst r0, shown
    mov r0, #0
    gst r0, face
    mov r7, #0                  @ cards for this berth
    gld r8, card
2:  each_request
3:  bl card_fits
    cmp r0, #0
    beq 4f
    cmp r7, r8
    beq 5f
    add r7, r7, #1
4:  next_request 3b
    cmp r7, #0                  @ past the last card: start over
    beq 6f
    mov r8, #0
    gst r8, card
    mov r7, #0
    b 2b
5:  ldrh r0, [r4, #10]
    setarg 0, r0
    ldrh r0, [r4, #14]
    setarg 1, r0
    ldrh r0, [r4, #8]
    setarg 2, r0
    ldrh r0, [r4, #12]
    setarg 3, r0
    ldrb r0, [r4, #5]
    add r0, r0, #FACES
    gst r0, face
    ldr r0, [r5]
    cmp r0, #WAITING
    ldreq r0, =M_WAITS
    ldrne r0, =M_RIDES
    b 7f
6:  gld r0, cursor
    setarg 0, r0
    ldr r1, =M_PLACE
    add r1, r1, r0
    setarg 1, r1
    ldr r0, =M_NOTE
7:  bl speak
    gset t_speed, 3
9:  pop {r4-r8, lr}
    bx lr

@ Does request r4 with state r5 belong on the pointer's berth?
card_fits:
    ldr r0, [r5]
    gld r1, cursor
    cmp r0, #WAITING
    ldrbeq r2, [r4]
    beq 1f
    cmp r0, #ABOARD
    movne r0, #0
    bxne lr
    ldrb r2, [r4, #1]
1:  cmp r1, r2
    moveq r0, #1
    movne r0, #0
    bx lr
.ltorg

@ Write a line in the mate's log. r0 = message, r1 and r2 = what it mentions.
fn log_add
    push {r4, lr}
    gld r3, log_n
    add r4, r3, #1
    gst r4, log_n
    and r3, r3, #31
    add r4, r11, #g_log & 0xff
    add r4, r4, #g_log & 0xff00
    add r4, r4, r3, lsl #4
    str r0, [r4]
    gld r0, now
    str r0, [r4, #4]
    str r1, [r4, #8]
    str r2, [r4, #12]
    pop {r4, lr}
    bx lr

@ Tell the player what the clock has done, one thing at a time.
radio:
    push {r4-r7, lr}
    gld r0, ev_out
    and r2, r0, #31
    add r2, r11, r2, lsl #2
    ldr r4, [r2, #g_ev]
    and r5, r4, #255
    add r0, r0, #1
    gst r0, ev_out
    mov r6, r4, lsl #16
    mov r6, r6, lsr #24         @ first detail
    mov r7, r4, lsr #16         @ second detail
    gset face, 1
    ldr r1, =radio_kinds
    ldr r1, [r1, r5, lsl #2]
    mov lr, pc
    bx r1
    pop {r4-r7, lr}
    bx lr

radio_kinds:
    .word 0, tell_calls, tell_boards, tell_lands, tell_diverts
    .word tell_holds, tell_stops, tell_docks, tell_relit
    .word tell_stays, tell_full, tell_dark, tell_last

@ r6 = request number. Sets argument 0 to its name. Returns r0 = record.
who:
    gld r0, night
    add r0, r0, #0x500
    add r0, r0, r6, lsl #4
    ldrh r1, [r0, #10]
    setarg 0, r1
    bx lr

tell_calls:
    push {lr}
    bl who
    ldrb r2, [r0]
    setarg 1, r2
    ldr r0, =M_LOG_CALL
    bl log_add
    add r0, r11, #g_seats       @ already aboard: the next line says so
    ldr r0, [r0, r6, lsl #2]
    cmp r0, #WAITING
    bne 9f
    sfx calls
    ldr r0, =M_CALLS
    bl announce
9:  pop {lr}
    bx lr

tell_boards:
    push {lr}
    bl who
    ldrb r2, [r0, #1]
    setarg 1, r2
    ldr r0, =M_LOG_BOARD
    bl log_add
    ldr r0, =M_BOARDS
    bl announce
    mov r0, #1
    bl set_off
    pop {lr}
    bx lr

tell_lands:
    push {r4, lr}
    bl who
    mov r4, r0
    mov r2, #0
    ldr r0, =M_LOG_LAND
    bl log_add
    gld r1, node
    setarg 1, r1
    gset face, 5
    sfx lands
    ldrb r0, [r4, #1]           @ another berth, but they were told beforehand
    gld r1, node
    cmp r0, r1
    cmpne r7, #2
    addhi r7, r7, #1
    ldr r0, =M_LANDS1 - 1
    add r0, r0, r7
    bl announce
    mov r0, #2
    bl set_off
    pop {r4, lr}
    bx lr

@ Passenger r6 starts to walk. r0 = 1 to board, 2 to go home.
set_off:
    gld r1, node
    orr r0, r0, r1, lsl #16
    add r1, r11, #g_walk & 0xff
    add r1, r1, #g_walk & 0xff00
    str r0, [r1, r6, lsl #2]
    bx lr

tell_relit:
    push {lr}
    gset face, 5
    sfx starlit
    ldr r0, =M_LOG_LIT
    bl log_add
    ldr r0, =M_RELIT
    add r0, r0, r6
    bl announce
    pop {lr}
    bx lr

tell_stays:
    push {lr}
    bl who
    ldrb r2, [r0, #1]
    cmp r7, #KIND
    ldreq r2, [r11, #g_node]
    setarg 1, r2
    ldrb r2, [r0, #2]
    ldr r3, =M_WHY
    add r2, r2, r3
    setarg 2, r2
    ldr r0, =M_LOG_STAY
    bl log_add
    ldr r0, =M_STAYS1 - 1
    add r0, r0, r7
    bl announce
    pop {lr}
    bx lr

tell_full:
    push {lr}
    bl who
    ldr r0, =M_LOG_FULL
    bl log_add
    ldr r0, =M_FULL
    bl announce
    pop {lr}
    bx lr

tell_dark:
    push {lr}
    gset face, 4
    sfx refuses
    ldr r0, =M_LOG_DARK
    bl log_add
    ldr r0, =M_DARK
    bl announce
    pop {lr}
    bx lr

tell_last:
    push {lr}
    sfx calls
    ldr r0, =M_LAST
    bl announce
    pop {lr}
    bx lr

tell_docks:
    push {lr}
    setarg 0, r6
    mov r1, r6
    ldr r0, =M_LOG_DOCK
    bl log_add
    gld r0, ev_out              @ only worth saying when nothing else happened
    gld r1, ev_in
    cmp r0, r1
    bne 9f
    ldr r0, =M_DOCKS
    bl announce
9:  pop {lr}
    bx lr

tell_holds:
    push {lr}
    gld r0, node
    gld r1, now
    gld r2, o_place
    bl tide_why
    mov r1, r4, lsr #8
    setarg 0, r1
    ldr r1, =M_HOLDS
    add r0, r0, r1
    bl announce
    pop {lr}
    bx lr

tell_diverts:
    push {lr}
    gld r0, o_place
    setarg 0, r0
    setarg 1, r6
    mov r1, r6
    ldr r0, =M_LOG_TURN
    bl log_add
    bl trouble
    sfx diverts
    gset mode, MD_TOLD
    ldr r0, =M_TURN1 - 1
    add r0, r0, r7
    bl speak
    pop {lr}
    bx lr

tell_stops:
    push {lr}
    gld r0, o_place
    setarg 0, r0
    ldr r0, =M_LOG_STOP
    bl log_add
    bl trouble
    sfx refuses
    gset face, 4
    gset mode, MD_TOLD
    ldr r0, =M_STOP1 - 1
    add r0, r0, r6
    bl speak
    pop {lr}
    bx lr

@ Remember that the ordered berth turned us away.
trouble:
    gld r0, o_place
    cmp r0, #PLACES
    bxhs lr
    add r1, r11, #g_sv_trouble & 0xff
    add r1, r1, #g_sv_trouble & 0xff00
    ldr r2, [r1, r0, lsl #2]
    add r2, r2, #1
    str r2, [r1, r0, lsl #2]
    bx lr
.ltorg

back_to_roam:
    gset mode, MD_ROAM
    gld r0, left                @ lying idle: time to read before the clock runs
    gld r1, dest
    cmp r0, #0
    cmpeq r1, #NOWHERE
    moveq r0, #READING
    streq r0, [r11, #g_scroll]
    mov r0, #0
    gst r0, face
    gst r0, toast
    gst r0, top
    gst r0, path_n
    mvn r0, #0
    gst r0, shown
    bx lr

@ The order slip: where is set by pointing, then why, then unless.
open_slip:
    push {lr}
    bl ask_from_here
    gld r0, cursor
    gst r0, a_place
    gld r1, a_start
    cmp r0, r1
    bne 1f
    setarg 0, r0
    gset face, 1
    gset mode, MD_TOLD
    sfx no
    gld r1, left
    cmp r1, #0
    ldreq r0, =M_NO5
    ldrne r0, =M_NO7
    bl speak
    b 2f
1:  gld r0, a_place             @ open on a reason that is true
    bl crew_reason
    gst r0, a_why
    bl habit
    gset mode, MD_SLIP
    gset row, 1
    mov r0, #0
    gst r0, face
    sfx yes
    bl show_slip
2:  pop {lr}
    bx lr

@ Put up the exception this player uses most for this reason.
habit:
    gld r0, a_why
    add r1, r11, #g_sv_habit & 0xff
    add r1, r1, #g_sv_habit & 0xff00
    add r1, r1, r0, lsl #4
    mov r0, #0
    mov r2, #0
    mov r3, #0
1:  ldr r12, [r1], #4
    cmp r12, r2
    movhi r2, r12
    movhi r0, r3
    add r3, r3, #1
    cmp r3, #4
    blo 1b
    gst r0, a_unless
    bx lr

show_slip:
    push {lr}
    gld r0, a_place
    setarg 0, r0
    gld r0, a_why
    ldr r1, =M_WHY
    add r0, r0, r1
    setarg 1, r0
    gld r0, a_unless
    ldr r1, =M_UNLESS
    add r0, r0, r1
    setarg 2, r0
    say SLIP
    gset t_speed, 255
    pop {lr}
    bx lr

slip:
    push {r4, lr}
    gld r4, new
    tst r4, #KEY_DOWN | KEY_UP
    beq 1f
    gld r0, row
    eor r0, r0, #3
    gst r0, row
    sfx tick
1:  mov r1, #0
    tst r4, #KEY_RIGHT
    movne r1, #1
    tst r4, #KEY_LEFT
    movne r1, #3
    cmp r1, #0
    beq 3f
    gld r0, row
    cmp r0, #1
    bne 2f
    gld r0, a_why
    add r0, r0, r1
    and r0, r0, #3
    gst r0, a_why
    bl habit
    b 21f
2:  gld r0, a_unless
    add r0, r0, r1
    and r0, r0, #3
    gst r0, a_unless
21: sfx tick
    bl show_slip
3:  tst r4, #KEY_B
    beq 4f
    sfx no
    bl back_to_roam
    b 9f
4:  tst r4, #KEY_A
    beq 9f
    sfx yes
    gset mode, MD_THINK
    gset face, 1
    mov r0, #0
    gst r0, think
9:  pop {r4, lr}
    bx lr

@ The mate works. Each tool is used in turn and goes in the log. B stops it.
think:
    push {r4, r5, lr}
    gld r0, new
    tst r0, #KEY_B
    beq 1f
    sfx no
    bl back_to_roam
    b 9f
1:  gld r4, think
    add r0, r4, #1
    gst r0, think
    gld r0, a_place
    setarg 0, r0
    cmp r4, #0
    bne 2f
    gld r0, now                 @ tool one: the tide table
    bl crew_level
    mov r1, r0
    ldr r0, =M_LOG_TIDE
    bl log_add
    say THINK
    gset t_speed, 3
    b 9f
2:  cmp r4, #18
    bne 3f
    say THINK1                  @ tool two: the channel chart
    gset t_speed, 3
    gld r0, a_start
    gld r1, a_time
    gld r2, a_place
    mov r3, #0
    bl crew_route
    cmn r0, #1
    mov r2, r0
    ldrne r0, =M_LOG_WAY
    bne 21f
    gld r0, a_start
    gld r1, a_time
    gld r2, a_place
    mov r3, #1
    bl crew_route
    cmn r0, #1
    ldreq r0, =M_LOG_WAY1
    ldrne r0, =M_LOG_WAY2
21: gld r1, a_place
    bl log_add
    b 9f
3:  cmp r4, #36
    bne 4f
    say THINK2                  @ tool three: the berth book
    gset t_speed, 3
    gld r0, a_start
    gld r1, a_time
    gld r2, a_place
    gld r3, a_why
    bl crew_check
    cmp r0, #TAKEN
    ldr r5, =M_LOG_BOOK
    addeq r5, r5, #1
    cmp r0, #RESERVED
    addeq r5, r5, #2
    mov r0, r5
    gld r1, a_place
    bl log_add
    b 9f
4:  cmp r4, #54                 @ decide, trace the way, then speak: one frame each
    blo 9f
    bleq crew_ask
    cmp r4, #55
    blo 9f
    bne 5f
    bl draw_path
    gld r0, think               @ keep the fog mark where the count was
    add r0, r0, #56
    gst r0, think
    b 9f
5:  and r0, r4, #1
    gst r0, think
    bl show_plan
9:  pop {r4, r5, lr}
    bx lr
.ltorg

@ Say the plan, and why.
show_plan:
    push {r4, r5, lr}
    gset mode, MD_PLAN
    gld r0, a_place
    setarg 0, r0
    gld r0, p_verdict
    ldr r1, =M_LOG_PLAN
    add r0, r0, r1
    gld r1, p_place
    gld r2, p_verdict
    cmp r2, #REFUSE
    ldreq r1, [r11, #g_a_place]
    bl log_add
    gld r0, p_eta
    setarg 1, r0
    setarg 2, r0
    gld r4, p_verdict
    gld r5, p_cause
    cmp r4, #DIVERT
    blo 1f
    beq 2f
    cmp r4, #HOLD
    beq 3f

    sfx refuses                 @ a refusal
    gset face, 4
    bl ask_trouble
    gld r1, p_place
    setarg 1, r1
    cmp r5, #RESERVED
    bhs 41f
    cmp r1, #NOWHERE
    ldreq r0, =M_NO1 - 1
    ldrne r0, =M_TRY1 - 1
    add r0, r0, r5
    b 8f
41: gld r0, a_why
    ldr r1, =M_WHY
    add r0, r0, r1
    setarg 1, r0
    ldr r0, =M_NO1 - 1
    add r0, r0, r5
    b 8f

1:  sfx yes                     @ go
    gld r0, think               @ the path walker leaves 1 here in fog
    cmp r0, #1
    ldreq r0, =M_GO_SLOW
    beq 8f
    gld r0, a_place
    add r1, r11, #g_sv_trouble & 0xff
    add r1, r1, #g_sv_trouble & 0xff00
    ldr r1, [r1, r0, lsl #2]
    cmp r1, #2
    ldrlo r0, =M_GO
    ldrhs r0, =M_GO_WARY
    b 8f
2:  sfx diverts                 @ another berth, by your leave
    gld r0, p_place
    setarg 1, r0
    ldr r0, =M_DIVERT1 - 1
    add r0, r0, r5
    b 8f
3:  sfx yes                     @ wait for water
    gld r0, a_time
    gld r1, p_wait
    add r0, r0, r1
    setarg 3, r0
    gld r0, a_start
    gld r1, a_time
    gld r2, a_place
    bl tide_why
    ldr r1, =M_WAIT
    add r0, r0, r1
8:  bl speak
    pop {r4, r5, lr}
    bx lr

ask_trouble:
    cmp r5, #RESERVED           @ a wrong word is not the berth's fault
    bxhs lr
    gld r0, a_place
    add r1, r11, #g_sv_trouble & 0xff
    add r1, r1, #g_sv_trouble & 0xff00
    ldr r2, [r1, r0, lsl #2]
    add r2, r2, #1
    str r2, [r1, r0, lsl #2]
    bx lr

@ Yes or no to a plan. Nothing has moved yet.
plan:
    push {r4, lr}
    bl answered
    cmp r0, #0
    beq 9f
    gld r4, new
    gld r0, p_verdict
    cmp r0, #REFUSE
    bne 1f
    bl back_to_roam
    b 9f
1:  tst r4, #KEY_B
    beq 2f
    sfx no
    ldr r0, =M_LOG_NO
    bl log_add
    bl back_to_roam
    gset face, 1
    ldr r0, =M_TURNED
    bl toast
    gset toast, 70
    b 9f
2:  bl crew_validate            @ the harbor may not have changed, but ask
    cmp r0, #0
    bne 3f
    bl show_plan
    b 9f
3:  sfx toot                    @ she answers with her whistle
    gld r1, p_place
    ldr r0, =M_LOG_SAIL
    bl log_add
    gld r0, a_why               @ remember which exception goes with this reason
    gld r1, a_unless
    add r2, r11, #g_sv_habit & 0xff
    add r2, r2, #g_sv_habit & 0xff00
    add r2, r2, r0, lsl #4
    ldr r3, [r2, r1, lsl #2]
    add r3, r3, #1
    str r3, [r2, r1, lsl #2]
    bl accept_plan
    bl back_to_roam
9:  pop {r4, lr}
    bx lr

@ Something the player has to hear. The clock waits for A.
told:
    push {lr}
    bl answered
    cmp r0, #0
    blne back_to_roam
    pop {lr}
    bx lr

@ The mate's log, three lines at a time. g_row is one past the last line shown.
read_log:
    push {r4, lr}
    gld r4, new
    tst r4, #KEY_LEFT | KEY_RIGHT
    beq 11f
    sfx tick
    bl open_list
    b 9f
11: tst r4, #KEY_A | KEY_B | KEY_SELECT | KEY_START
    beq 1f
    sfx no
    bl back_to_roam
    b 9f
1:  gld r0, row
    gld r1, log_n
    mov r2, r0
    tst r4, #KEY_UP
    subne r2, r2, #3
    tst r4, #KEY_DOWN
    addne r2, r2, #3
    cmp r2, r1
    movhi r2, r1
    sub r3, r1, r2
    cmp r3, #29                 @ thirty-two lines are kept
    bgt 9f
    cmp r2, #3
    bge 2f
    cmp r1, #3
    movge r2, #3
    movlt r2, r1
2:  cmp r2, r0
    beq 9f
    gst r2, row
    sfx tick
    bl show_log
9:  pop {r4, lr}
    bx lr

@ Everybody aboard or waiting, the most pressing first.
open_list:
    push {r4-r8, lr}
    gset mode, MD_LIST
    mov r7, #0
    gst r7, row
    gst r7, top
    each_request
1:  ldr r0, [r5]
    cmp r0, #WAITING
    cmpne r0, #ABOARD
    bne 4f
    ldrh r8, [r4, #8]
    add r1, r11, #g_list & 0xff
    add r1, r1, #g_list & 0xff00
    add r1, r1, r7, lsl #2      @ make room from the end
    mov r3, r7
2:  cmp r3, #0
    beq 3f
    ldr r0, [r1, #-4]
    gld r2, night
    add r2, r2, #0x500
    add r2, r2, r0, lsl #4
    ldrh r2, [r2, #8]
    cmp r2, r8
    bls 3f
    str r0, [r1], #-4
    sub r3, r3, #1
    b 2b
3:  str r6, [r1]
    add r7, r7, #1
4:  next_request 1b
    gst r7, list_n
    cmp r7, #0
    moveq r0, #3                @ no pointer
    streq r0, [r11, #g_row]
    bl show_list
    pop {r4-r8, lr}
    bx lr

show_list:
    push {r4-r8, lr}
    mov r0, #0
    gst r0, face
    gld r8, list_n
    cmp r8, #0
    bne 1f
    say LIST_NONE
    b 9f
1:  gld r4, top
    add r5, r4, #3
    cmp r5, r8
    movhi r5, r8
    ldr r1, =words_buf
    mov r7, #1
2:  add r2, r11, #g_list & 0xff
    add r2, r2, #g_list & 0xff00
    ldr r6, [r2, r4, lsl #2]
    gld r2, night
    add r2, r2, #0x500
    add r2, r2, r6, lsl #4
    ldrh r0, [r2, #10]
    setarg 0, r0
    ldr r3, =M_SHORT
    ldrb r0, [r2, #1]
    add r0, r0, r3
    setarg 1, r0
    ldrh r0, [r2, #8]
    setarg 2, r0
    ldrb r0, [r2]
    add r0, r0, r3
    setarg 3, r0
    add r0, r11, #g_seats
    ldr r0, [r0, r6, lsl #2]
    cmp r0, #WAITING
    ldreq r0, =M_LIST_AT
    ldrne r0, =M_LIST_ON
    push {r4, r5}
    bl expand
    pop {r4, r5}
    mov r0, #10
    strb r0, [r1], #1
    add r4, r4, #1
    cmp r4, r5
    blo 2b
    bl speak_buffer
9:  gst r8, list_n
    gset t_speed, 255
    pop {r4-r8, lr}
    bx lr

@ The list. A goes to the berth that matters for the person pointed at.
people:
    push {r4, lr}
    gld r4, new
    tst r4, #KEY_A
    beq 2f
    gld r0, list_n
    cmp r0, #0
    beq 1f
    gld r0, row
    add r2, r11, #g_list & 0xff
    add r2, r2, #g_list & 0xff00
    ldr r0, [r2, r0, lsl #2]
    add r2, r11, #g_seats
    ldr r2, [r2, r0, lsl #2]
    gld r1, night
    add r1, r1, #0x500
    add r1, r1, r0, lsl #4
    cmp r2, #WAITING
    ldrbeq r0, [r1]
    ldrbne r0, [r1, #1]
    gst r0, cursor
    gset scroll, READING
    mov r0, #0
    gst r0, card
    sfx yes
    bl back_to_roam
    b 9f
1:  sfx no
    bl back_to_roam
    b 9f
2:  tst r4, #KEY_B | KEY_SELECT | KEY_START
    bne 1b
    tst r4, #KEY_LEFT | KEY_RIGHT
    beq 3f
    sfx tick
    gset mode, MD_LOG
    gld r0, log_n
    gst r0, row
    mov r0, #0
    gst r0, top
    bl show_log
    b 9f
3:  gld r0, list_n
    cmp r0, #0
    beq 9f
    bl move_row
    bl scroll_rows_to
    cmp r0, #0
    blne show_list
9:  pop {r4, lr}
    bx lr

@ Keep the pointer among the three rows on show. Returns r0 = 1 if they moved.
fn scroll_rows_to
    gld r0, row
    gld r1, top
    mov r2, r1
    cmp r0, r1
    movlo r1, r0
    sub r0, r0, #2
    cmp r0, r1
    movgt r1, r0
    gst r1, top
    cmp r1, r2
    movne r0, #1
    moveq r0, #0
    bx lr

show_log:
    push {r4-r8, lr}
    mov r0, #0
    gst r0, face
    gld r5, row
    cmp r5, #0
    bne 1f
    say LOG_NONE
    b 9f
1:  ldr r1, =words_buf
    mov r7, #1
    subs r4, r5, #3
    movmi r4, #0
2:  and r0, r4, #31
    add r2, r11, #g_log & 0xff
    add r2, r2, #g_log & 0xff00
    add r2, r2, r0, lsl #4
    ldm r2, {r0, r3, r6, r8}
    setarg 0, r3
    setarg 1, r6
    setarg 2, r8
    push {r4}
    bl expand
    pop {r4}
    mov r0, #10
    strb r0, [r1], #1
    add r4, r4, #1
    cmp r4, r5
    blo 2b
    bl speak_buffer
    gset t_speed, 255
9:  pop {r4-r8, lr}
    bx lr

pause_menu:
    push {r4, lr}
    add r4, r11, #g_list & 0xff
    add r4, r4, #g_list & 0xff00
    ldr r0, =M_PAUSE1
    add r1, r0, #1
    add r2, r0, #2
    stm r4, {r0-r2}
    mov r0, #ROW_SCREEN
    bl setting_line
    str r0, [r4, #12]
    mov r0, #ROW_FLASH
    bl setting_line
    str r0, [r4, #16]
    mov r0, #5
    bl show_menu
    pop {r4, lr}
    bx lr

pause:
    push {r4, r5, lr}
    gld r4, new
    gld r0, page
    cmp r0, #0
    bne 7f
    gld r0, list_n
    bl move_row
    bl scroll_rows_to
    cmp r0, #0
    blne pause_menu
    tst r4, #KEY_B | KEY_START
    bne 1f
    gld r5, row
    cmp r5, #ROW_SCREEN
    blo 2f
    tst r4, #KEY_A | KEY_LEFT | KEY_RIGHT
    beq 9f
    sfx tick
    mov r0, r5
    bl change_setting
    bl pause_menu
    b 9f
2:  tst r4, #KEY_A
    beq 9f
    cmp r5, #1
    blo 1f
    beq 6f
    mov r0, #SC_TITLE
5:  bl go_scene
    sfx yes
    b 9f
6:  gset page, 1                @ an evening's work: ask first
    gset row, 1
    mov r0, #0
    gst r0, top
    sfx tick
    say AGAIN
    gset t_speed, 255
    b 9f
7:  bl no_or_yes
    cmp r0, #0
    beq 9f
    mov r1, #0
    gst r1, page
    cmp r0, #2
    moveq r0, #SC_PLAY
    beq 5b
1:  sfx no
    bl back_to_roam
9:  pop {r4, r5, lr}
    bx lr

@ The night is over, and the picture is fading.
wind_up:
    mov r0, #SC_RESULT
    b go_scene
.ltorg
