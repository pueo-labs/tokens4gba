@ The harbor clock: one call for each minute. Everything that changes a night
@ happens here. src/game/rules.rs is the same machine in Rust.

.text

@ Queue an event for the radio. r0 = kind | first << 8 | second << 16.
@ Keeps every register but r1, r2 and r12.
fn tell
    gld r1, ev_in
    and r2, r1, #31
    add r2, r11, r2, lsl #2
    str r0, [r2, #g_ev]
    add r1, r1, #1
    gst r1, ev_in
    bx lr

@ Start the night whose table is in g_night.
fn harbor_reset
    push {r4, lr}
    add r0, r11, #g_sub
    mov r1, #((g_ev_out - g_sub) / 4 + 1)
    mov r2, #0
1:  str r2, [r0], #4
    subs r1, r1, #1
    bne 1b
    gst r2, log_n
    gst r2, path_n
    gset dest, NOWHERE
    gset o_place, NOWHERE
    gld r0, night
    ldrb r0, [r0, #0x5a0]
    gst r0, nreq
    bl call_out
    bl come_aboard
    pop {r4, lr}
    bx lr

@ r4 = request record, r5 = its state, r6 = number. Walks every request.
.macro each_request
    gld r4, night
    add r4, r4, #0x500
    add r5, r11, #g_seats
    mov r6, #0
.endm
.macro next_request label
    add r4, r4, #16
    add r5, r5, #4
    add r6, r6, #1
    gld r0, nreq
    cmp r6, r0
    blo \label
.endm

@ Passengers whose time has come start to wait.
call_out:
    push {r4-r6, lr}
    each_request
1:  ldr r0, [r5]
    cmp r0, #0
    bne 2f
    ldrh r0, [r4, #6]
    gld r1, now
    cmp r0, r1
    bhi 2f
    mov r0, #WAITING
    str r0, [r5]
    mov r0, r6, lsl #8
    orr r0, r0, #EV_CALLS
    bl tell
2:  next_request 1b
    pop {r4-r6, lr}
    bx lr

@ Waiting passengers at this berth board while there are seats.
come_aboard:
    push {r4-r6, lr}
    each_request
1:  ldr r0, [r5]
    cmp r0, #WAITING
    bne 2f
    ldrb r0, [r4]
    gld r1, node
    cmp r0, r1
    bne 2f
    mov r0, #0                  @ count those aboard
    add r1, r11, #g_seats
    mov r2, #10
3:  ldr r3, [r1], #4
    cmp r3, #ABOARD
    addeq r0, r0, #1
    subs r2, r2, #1
    bne 3b
    cmp r0, #2
    bhs 2f
    mov r0, #ABOARD
    str r0, [r5]
    mov r0, r6, lsl #8
    orr r0, r0, #EV_BOARDS
    bl tell
2:  next_request 1b
    pop {r4-r6, lr}
    bx lr

@ The ferry has reached its berth.
dock:
    push {r4-r8, lr}
    gld r0, node
    mov r0, r0, lsl #8
    orr r0, r0, #EV_DOCKS
    bl tell
    gld r7, node
    each_request
1:  ldr r0, [r5]
    cmp r0, #ABOARD
    bne 2f
    ldrb r0, [r4, #1]           @ where they asked to go
    mov r8, #3
    cmp r0, r7
    beq 3f
    mov r8, #2                  @ or a fair exchange under your order
    gld r1, dest
    gld r2, o_place
    cmp r1, r2
    beq 2f
    cmp r2, r0
    bne 2f
    ldrb r1, [r4, #3]
    cmp r1, #0
    bne 2f
    ldrb r1, [r4, #2]
    gld r2, o_why
    cmp r1, r2
    bne 2f
    ldr r0, =d_serves
    ldrb r0, [r0, r7]
    mov r0, r0, lsr r1
    tst r0, #1
    beq 2f
3:  ldrh r0, [r4, #8]
    gld r1, now
    cmp r1, r0
    movhi r8, #1                @ late
    mov r0, #LANDED
    str r0, [r5]
    gld r0, points
    add r0, r0, r8
    gst r0, points
    gld r0, landed
    add r0, r0, #1
    gst r0, landed
    mov r0, r6, lsl #8
    orr r0, r0, r8, lsl #16
    orr r0, r0, #EV_LANDS
    bl tell
    ldrb r0, [r4, #4]
    cmp r0, #0
    beq 2f
    mov r0, #1
    gst r0, relit
    mov r0, #EV_RELIT
    bl tell
2:  next_request 1b
    gset dest, NOWHERE
    pop {r4-r8, lr}
    bx lr

@ Observe at a mark or berth, then act: dock, sail on, turn, hold or stop.
decide:
    push {r4-r6, lr}
    gld r0, dest
    cmp r0, #NOWHERE
    beq 9f
    gld r1, now
    gld r2, hold
    cmp r1, r2
    blo 9f
    gld r1, node
    cmp r0, r1
    bne 1f
    bl dock
    b 9f
1:  gld r1, o_place
    cmp r0, r1
    beq 2f
    bl check_ahead              @ already turned: keep on while it is clear
    cmp r0, #CLEAR
    beq 5f
2:  gld r0, node                @ ask again with what is known now
    gst r0, a_start
    gld r0, now
    gst r0, a_time
    gld r0, o_place
    gst r0, a_place
    gld r0, o_why
    gst r0, a_why
    gld r0, o_unless
    gst r0, a_unless
    bl crew_ask
    gld r0, p_verdict
    cmp r0, #REFUSE
    bne 3f
    gset dest, NOWHERE
    gld r0, p_cause
    mov r0, r0, lsl #8
    orr r0, r0, #EV_STOPS
    bl tell
    b 9f
3:  cmp r0, #HOLD
    bne 4f
    gld r0, now
    gld r1, p_wait
    add r0, r0, r1
    gst r0, hold
    mov r0, r0, lsl #8
    orr r0, r0, #EV_HOLDS
    bl tell
    gld r0, p_place
    gst r0, dest
    b 9f
4:  gld r0, p_place
    gld r1, dest
    gst r0, dest
    cmp r0, r1
    beq 5f
    gld r1, p_cause
    mov r0, r0, lsl #8
    orr r0, r0, r1, lsl #16
    orr r0, r0, #EV_DIVERTS
    bl tell
5:  bl check_ahead
    gst r2, next
    gld r1, node
    bl find_channel             @ r0 = record of the channel we are entering
    ldrb r4, [r0, #4]
    ldrb r5, [r0, #5]
    mov r1, #TABLE
    bl night_now
    cmp r5, r0
    movhs r4, r4, lsl #1
    gst r4, left
    gst r4, leg
9:  pop {r4-r6, lr}
    bx lr

check_ahead:
    gld r0, node
    gld r1, now
    gld r2, dest
    gld r3, o_why
    b crew_check

@ The channel between marks r1 and r2. Returns r0 = record, and r3 = 1 if it
@ runs the other way.
fn find_channel
    push {r4, lr}
    ldr r0, =d_channels
    mov r12, #14
1:  ldrb r3, [r0]
    ldrb r4, [r0, #1]
    cmp r3, r1
    cmpeq r4, r2
    moveq r3, #0
    beq 2f
    cmp r4, r1
    cmpeq r3, r2
    moveq r3, #1
    beq 2f
    add r0, r0, #12
    subs r12, r12, #1
    bne 1b
    ldr r0, =d_channels
    mov r3, #0
2:  pop {r4, lr}
    bx lr

@ Where and when a new order would take hold.
fn ask_from_here
    gld r0, left
    cmp r0, #0
    ldreq r1, [r11, #g_node]
    ldrne r1, [r11, #g_next]
    gst r1, a_start
    gld r1, now
    add r1, r1, r0
    gst r1, a_time
    bx lr

@ The player said yes to the plan in the answers.
fn accept_plan
    push {lr}
    gld r0, a_place
    gst r0, o_place
    gld r0, a_why
    gst r0, o_why
    gld r0, a_unless
    gst r0, o_unless
    gld r0, p_place
    gst r0, dest
    gld r0, p_verdict
    cmp r0, #HOLD
    mov r1, #0
    ldreq r1, [r11, #g_a_time]
    ldreq r2, [r11, #g_p_wait]
    addeq r1, r1, r2
    gst r1, hold
    gld r0, left
    cmp r0, #0
    bleq decide
    pop {lr}
    bx lr

@ Let one minute pass.
fn harbor_tick
    push {r4, lr}
    gld r0, now
    add r0, r0, #1
    gst r0, now
    bl call_out
    gld r0, left
    cmp r0, #0
    beq 1f
    subs r0, r0, #1
    gst r0, left
    bne 2f
    gld r0, next
    gst r0, node
1:  bl decide
2:  gld r0, left
    cmp r0, #0
    bne 3f
    gld r0, node
    cmp r0, #PLACES
    bllo come_aboard
3:  gld r0, now
    mov r1, #1
    ldr r2, =MINUTES
    cmp r0, r2
    bhs 5f
    gld r0, landed
    gld r2, nreq
    cmp r0, r2
    movlo r1, #0
5:  gst r1, over
    pop {r4, lr}
    bx lr
.ltorg
