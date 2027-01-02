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
    push {r4-r7, lr}
    add r0, r11, #g_sub
    mov r1, #((g_ev_out - g_sub) / 4 + 1)
    mov r2, #0
1:  str r2, [r0], #4
    subs r1, r1, #1
    bne 1b
    gst r2, log_n
    gst r2, path_n
    gset dest, NOWHERE
    bl no_order
    gld r0, night
    ldrb r0, [r0, #0x5a0]
    gst r0, nreq
    gld r0, sv_pace
    cmp r0, #2
    moveq r7, #KINDLY
    movne r7, #0
    each_request
2:  ldrh r0, [r4, #8]
    add r0, r0, r7
    ldr r1, =MINUTES - 1
    cmp r0, r1
    movhi r0, r1
    add r1, r11, r6, lsl #2
    str r0, [r1, #g_dues]
    next_request 2b
    gset docked, 1              @ she begins the night at Town Quay
    gld r0, night
    ldrb r0, [r0, #TABLE * 2]
    bic r0, r0, #1
    gst r0, ships
    bl call_out
    bl come_aboard
    bl lamp_lit
    gst r0, lit
    pop {r4-r7, lr}
    bx lr

no_order:
    gset o_place, NOWHERE
    gset o_serve, NOBODY
    gset o_unless, CLEAR
    bx lr

@ Call the voyage off. She lies at the next mark or berth, and whoever belongs
@ there lands.
fn harbor_cancel
    gset dest, NOWHERE
    b no_order

@ Passengers whose time has come start to wait. When nobody is aboard or
@ waiting, the next one comes early.
call_out:
    gld r0, open
    cmp r0, #0
    bne call_open
    push {r4-r8, lr}
    mov r7, #0                  @ somebody is aboard or waiting
    mvn r8, #0                  @ the next to come: minute and number
    each_request
1:  ldr r0, [r5]
    cmp r0, #0
    bne 3f
    ldrh r0, [r4, #6]
    gld r1, now
    cmp r0, r1
    bhi 2f
    mov r0, r6
    bl calls
    mov r7, #1
    b 4f
2:  orr r0, r6, r0, lsl #8
    cmp r0, r8
    movlo r8, r0
    b 4f
3:  cmp r0, #LANDED
    movne r7, #1
4:  next_request 1b
    cmp r7, #0
    movne r0, #0
    gstne r0, quiet
    bne 9f
    cmn r8, #1
    beq 9f
    gld r4, quiet
    add r4, r4, #1
    gst r4, quiet
    cmp r4, #MUSING
    mov r0, #EV_MUSES
    bleq tell
    cmp r4, #LULL
    bne 9f
    mov r0, #0
    gst r0, quiet
    and r0, r8, #255
    bl calls
9:  pop {r4-r8, lr}
    bx lr

@ Person r0 begins to wait.
calls:
    push {lr}
    add r1, r11, #g_seats
    mov r2, #WAITING
    str r2, [r1, r0, lsl #2]
    gld r1, full                @ tell them if there is no seat
    mov r2, #1
    orr r1, r1, r2, lsl r0
    gst r1, full
    mov r0, r0, lsl #8
    orr r0, r0, #EV_CALLS
    bl tell
    pop {lr}
    bx lr

@ Waiting passengers at this berth board while there are seats: first whoever
@ the voyage was for. While she waits to fetch somebody elsewhere she keeps them
@ a seat.
come_aboard:
    push {r4-r8, lr}
    mov r7, #2                  @ seats to fill
    gld r8, o_serve
    mov r0, r8
    bl crew_fare
    cmp r0, #WAITING
    bne 1f
    ldrb r0, [r4]
    gld r1, node
    cmp r0, r1
    bne 11f
    mov r6, r8
    add r5, r11, #g_seats
    add r5, r5, r6, lsl #2
    bl take_seat
    b 1f
11: gld r0, dest
    cmp r0, #NOWHERE
    movne r7, #1
1:  each_request
2:  cmp r6, r8
    blne take_seat
    next_request 2b
    mov r0, #0
    gst r0, full
    pop {r4-r8, lr}
    bx lr

@ In open water the next one calls as soon as fewer than two are waiting or
@ aboard, and nobody calls who could not be there in time from where she is now.
@ She is asked about three of them each minute.
call_open:
    push {r4-r10, lr}
    mov r7, #0                  @ waiting or aboard
    mov r10, #0                 @ aboard
    each_request
1:  ldr r0, [r5]
    cmp r0, #ABOARD
    addeq r10, r10, #1
    cmpne r0, #WAITING
    addeq r7, r7, #1
    next_request 1b
    mov r8, #3                  @ how many more she looks at
    each_request
2:  ldr r0, [r5]
    cmp r0, #0
    bne 4f
    cmp r7, #2
    blo 3f
    ldrh r0, [r4, #6]
    gld r1, now
    cmp r0, r1
    bhi 5f
3:  cmp r7, #CROWD
    bhs 5f
    cmp r10, #2
    beq 5f
    subs r8, r8, #1
    bmi 5f
    bl can_meet
    cmp r0, #0
    beq 4f
    add r1, r11, r6, lsl #2
    str r0, [r1, #g_dues]
    mov r0, r6
    bl calls
    add r7, r7, #1
4:  next_request 2b
5:  cmp r7, #0
    movne r0, #0
    gstne r0, quiet
    bne 9f
    gld r0, quiet
    add r0, r0, #1
    gst r0, quiet
    cmp r0, #MUSING
    mov r0, #EV_MUSES
    bleq tell
9:  pop {r4-r10, lr}
    bx lr

@ Will a ship have berth r0 at minute r1, by the book? Returns r1, or -1 if so,
@ or if the watch is over by then.
booked:
    ldr r2, =MINUTES
    cmp r1, r2
    mvnhs r1, #0
    bxhs lr
    gld r2, night
    add r2, r2, #TABLE * 2
    ldrb r2, [r2, r1]
    mov r3, #1
    tst r2, r3, lsl r0
    mvnne r1, #0
    bx lr

@ When could person r6, who has not called yet, be ashore if she went for them
@ now? r4 = request, r5 = their state. Returns r0 = when they will say they are
@ due, or 0 if she could not do it.
can_meet:
    push {r7, r8, lr}
    gld r0, left
    gld r1, now
    add r1, r1, r0
    cmp r0, #0
    gldeq r0, node
    gldne r0, next
    mov r2, #WAITING
    str r2, [r5]
    ldrb r2, [r4]
    cmp r0, r2
    beq 2f
    bl crew_check
    ldrb r0, [r4]
    bl booked
2:  mov r8, r1                  @ with them, or -1
    mov r0, #ABOARD
    str r0, [r5]
    cmn r8, #1
    beq 1f
    ldrb r0, [r4]
    mov r1, r8
    ldrb r2, [r4, #1]
    bl crew_check
    ldrb r0, [r4, #1]
    bl booked
1:  mov r8, r1                  @ ashore, or -1
    mov r0, #0
    str r0, [r5]
    ldr r1, =MINUTES - IN_HAND / 2
    cmp r8, r1
    bhs 9f
    ldrb r7, [r4, #1]
    mov r0, r8
    bl crew_lands
    cmp r0, #0
    movne r0, #0
    bne 9f
    add r8, r8, #IN_HAND
    gld r0, sv_pace
    cmp r0, #2
    addeq r8, r8, #KINDLY
    due_of r0, r6
    cmp r0, r8
    movlo r0, r8
    ldr r1, =MINUTES - 5
    cmp r0, r1
    movhi r0, r1
9:  pop {r7, r8, lr}
    bx lr

@ Person r6 boards if they wait here and there is a seat. r4 = request, r5 =
@ their state, r7 = seats.
take_seat:
    push {lr}
    ldr r0, [r5]
    cmp r0, #WAITING
    bne 9f
    ldrb r0, [r4]
    gld r1, node
    cmp r0, r1
    bne 9f
    bl aboard_now
    cmp r0, r7
    blo 4f
    gld r0, full
    mov r0, r0, lsr r6
    tst r0, #1
    beq 9f
    mov r0, r6, lsl #8
    orr r0, r0, #EV_FULL
    bl tell
    b 9f
4:  mov r0, #ABOARD
    str r0, [r5]
    mov r0, r6, lsl #8
    orr r0, r0, #EV_BOARDS
    bl tell
9:  pop {lr}
    bx lr

@ Returns r0 = how many are aboard. Changes r1 to r3.
fn aboard_now
    mov r0, #0
    add r1, r11, #g_seats
    mov r2, #10
1:  ldr r3, [r1], #4
    cmp r3, #ABOARD
    addeq r0, r0, #1
    subs r2, r2, #1
    bne 1b
    bx lr

@ Put person r6 ashore. r4 = request, r5 = their state, r7 = berth, and r0 = 1
@ if their own berth shut on the way, and there was leave to turn.
go_ashore:
    push {r8, lr}
    cmp r0, #1
    ldrbne r0, [r4, #1]
    cmpne r0, r7
    moveq r8, #3                @ where they asked to go, or a turn foreseen
    movne r8, #2                @ near enough
    due_of r0, r6
    gld r1, now
    cmp r1, r0
    bls 1f
    mov r8, #1                  @ late
    gld r0, tardy
    orr r0, r0, r8, lsl r6
    gst r0, tardy
1:  ldrb r0, [r4, #1]           @ another berth than their own?
    cmp r0, r7
    cmpne r8, #1
    beq 2f
    gld r0, second
    mov r1, #1
    orr r0, r0, r1, lsl r6
    gst r0, second
2:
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
    tst r0, #1                  @ the keeper
    beq 9f
    bl lamp_lit                 @ was it dark until now?
    eor r0, r0, #1
    mov r0, r0, lsl #8
    orr r0, r0, #EV_RELIT
    bl tell
    mov r0, #1
    gst r0, relit
9:  pop {r8, lr}
    bx lr

@ A minute at a berth, with an order that ends here (r0 = 1) or without.
@ Whoever belongs here lands. Whoever could land here is asked, once.
lie:
    push {r4-r10, lr}
    mov r8, r0
    mov r3, #0
    gst r3, docking
    gld r0, left
    cmp r0, #0
    bne 9f
    gld r7, node
    cmp r7, #PLACES
    bhs 9f
    gld r0, docked
    cmp r0, #0
    bne 2f
    bl stands_off
    cmp r0, #0
    bne 9f
    gset docked, 1
    gset docking, 1
    mvn r0, #0
    gst r0, full
    mov r0, r7, lsl #8
    orr r0, r0, #EV_DOCKS
    bl tell
2:  each_request
3:  ldr r0, [r5]
    cmp r0, #ABOARD
    bne 7f
    gld r0, now
    bl crew_lands
    cmp r0, #0
    beq 4f
    gld r1, docking             @ no good: say so if she came for their sake
    cmp r1, #0
    cmpne r8, #0
    beq 7f
    gld r1, o_serve
    cmp r1, r6
    bne 7f
    mov r0, r0, lsl #16
    orr r0, r0, r6, lsl #8
    orr r0, r0, #EV_STAYS
    bl tell
    b 7f
4:  mov r9, #0                  @ bound for the berth ordered, and turned here?
    ldrb r10, [r4, #1]
    cmp r8, #0
    beq 5f
    gld r0, o_place
    gld r1, dest
    cmp r0, r1
    beq 5f
    cmp r0, r10
    moveq r9, #1
5:  cmp r10, r7
    cmpne r9, #1
    beq 6f
    cmp r8, #0
    beq 51f
    gld r0, o_serve
    cmp r0, r6
    beq 6f
51: add r1, r11, #g_asked & 0xff
    add r1, r1, #g_asked & 0xff00
    ldr r0, [r1, r6, lsl #2]
    mov r2, #1
    tst r0, r2, lsl r7
    bne 7f
    orr r0, r0, r2, lsl r7
    str r0, [r1, r6, lsl #2]
    gld r0, asks
    orr r0, r0, r2, lsl r6
    gst r0, asks
    mov r0, r6, lsl #8
    orr r0, r0, #EV_ASKS
    bl tell
    b 7f
6:  cmp r9, #0
    gldne r0, turned
    moveq r0, #0
    bl go_ashore
7:  next_request 3b
    cmp r8, #0
    bne 9f
    gld r0, asks
    cmp r0, #0
    bleq come_aboard
9:  pop {r4-r10, lr}
    bx lr

@ Will this berth do for person r0, who asked for another? r1 = 1 for yes.
fn harbor_answer
    push {r4-r7, lr}
    mov r6, r0
    gld r2, asks
    mov r3, #1
    bic r2, r2, r3, lsl r0
    gst r2, asks
    cmp r1, #0
    beq 1f
    bl crew_fare
    add r5, r11, #g_seats
    add r5, r5, r6, lsl #2
    gld r7, node
    mov r0, #0
    bl go_ashore
1:  gld r0, asks
    cmp r0, #0
    bleq come_aboard
    bl is_over
    pop {r4-r7, lr}
    bx lr

@ Observe at a mark or berth, then act: dock, sail on, turn, hold or stop.
decide:
    push {r4-r7, lr}
    gld r0, dest
    cmp r0, #NOWHERE
    beq 9f
    gld r1, now
    gld r2, hold
    cmp r1, r2
    blo 9f
    gld r1, node
    cmp r0, r1
    beq 8f
    gld r0, o_serve             @ whom she sailed for got off on the way
    bl crew_fare
    cmp r0, #LANDED
    bne 1f
    bl harbor_cancel
    b 9f
1:  gld r0, dest
    gld r1, o_place
    cmp r0, r1
    beq 2f
    bl check_ahead              @ already turned: keep on while it is clear
    cmp r0, #CLEAR
    bne 2f
    mov r5, r1
    gld r0, o_serve             @ and while they can still land there
    bl crew_fare
    cmp r0, #ABOARD
    bne 5f
    gld r7, dest
    mov r0, r5
    bl crew_lands
    cmp r0, #0
    beq 5f
2:  gld r0, node                @ ask again with what is known now
    gst r0, a_start
    gld r0, now
    gst r0, a_time
    gld r0, o_place
    gst r0, a_place
    gld r0, o_serve
    gst r0, a_serve
    gld r0, o_unless
    gst r0, a_unless
    bl crew_ask
    gld r0, p_verdict
    cmp r0, #HOLD
    blo 3f
    gld r7, node                @ before she waits or gives up at a berth she
    cmp r7, #PLACES             @ comes alongside, lands who belongs there, and
    bhs 21f                     @ looks again with who is left
    gld r0, docked
    cmp r0, #0
    bne 21f
    bl stands_off
    cmp r0, #0
    beq 9f
21: gld r0, p_verdict
    cmp r0, #REFUSE
    bne 3f
    bl harbor_cancel
    gld r0, p_cause
    mov r0, r0, lsl #8
    orr r0, r0, #EV_STOPS
    bl tell
    gld r0, node                @ at a mark she has to anchor before she can ask
    cmp r0, #PLACES
    blo 9f
    gst r0, next
    mov r0, #ANCHOR
    gst r0, left
    gst r0, leg
    b 9f
3:  gld r1, p_eta
    cmp r0, #HOLD
    bne 4f
    gst r1, eta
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
4:  gld r2, p_place
    gld r3, dest
    cmp r2, r3
    beq 5f
    gst r0, turned              @ GO is 0 and DIVERT 1
    gst r1, eta
    gst r2, dest
    cmp r0, #GO
    mov r0, r2, lsl #8
    orreq r0, r0, #EV_REOPENS
    gldne r1, p_cause
    orrne r0, r0, r1, lsl #16
    orrne r0, r0, #EV_DIVERTS
    bl tell
    gld r0, dest                @ she may have turned for the berth she passes
    gld r1, node
    cmp r0, r1
    beq 8f
5:  bl check_ahead
    gst r2, next
    gld r4, eta
    gst r1, eta
    cmp r1, r4
    beq 6f
    mov r0, #EV_SLIPS           @ not the time she gave
    orrlo r0, r0, #0x100
    bl tell
6:  gld r1, node
    gld r2, next
    bl find_channel             @ r0 = record of the channel we are entering
    ldrb r4, [r0, #4]
    ldrb r5, [r0, #5]
    mov r1, #TABLE
    bl night_now
    cmp r5, r0
    movhs r4, r4, lsl #1
    gst r4, left
    gst r4, leg
    mov r0, #0
    gst r0, docked
    b 9f
8:  mov r0, #1
    bl lie
    gset dest, NOWHERE
9:  pop {r4-r7, lr}
    bx lr

@ She cannot come alongside berth r7 if it is taken or under water. Returns r0.
stands_off:
    push {lr}
    gld r0, ships
    mov r0, r0, lsr r7
    ands r0, r0, #1
    bne 9f
    cmp r7, #0
    cmpne r7, #4
    movne r0, #0
    bne 9f
    gld r0, now
    bl crew_level
    cmp r0, #SPRING
    movlo r0, #0
9:  pop {lr}
    bx lr

check_ahead:
    gld r0, node
    gld r1, now
    gld r2, dest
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
    gld r0, a_serve
    gst r0, o_serve
    gld r0, a_unless
    gst r0, o_unless
    gld r0, p_place
    gst r0, dest
    mov r0, #0
    gst r0, turned
    gld r0, p_eta
    gst r0, eta
    gld r0, p_verdict
    cmp r0, #HOLD
    mov r1, #0
    gldeq r1, a_time
    gldeq r2, p_wait
    addeq r1, r1, r2
    gst r1, hold
    gld r0, left
    cmp r0, #0
    bne 9f
    bl decide
    mov r0, #0
    bl lie
9:  bl is_over
    pop {lr}
    bx lr

@ Ships come and go by the berth book. One that finds the ferry in its berth,
@ or on the last stretch to it, stands off until she has gone.
traffic:
    push {r4-r8, lr}
    mov r1, #TABLE * 2
    bl night_now
    mov r4, r0                  @ who the book says is in
    gld r5, ships
    gld r0, left
    cmp r0, #0
    gldeq r6, node
    gldne r6, next
    mov r7, #0
1:  mov r8, #1
    mov r8, r8, lsl r7
    tst r4, r8
    bne 2f
    tst r5, r8
    beq 3f
    bic r5, r5, r8
    mov r0, r7, lsl #8
    orr r0, r0, #EV_FREES
    bl tell
    b 3f
2:  tst r5, r8
    cmpeq r7, r6
    beq 3f
    tst r5, r8
    bne 3f
    orr r5, r5, r8
    mov r0, r7, lsl #8
    orr r0, r0, #EV_COMES
    bl tell
    b 3f
3:  add r7, r7, #1
    cmp r7, #PLACES
    blo 1b
    gst r5, ships
    pop {r4-r8, lr}
    bx lr

@ Let one minute pass.
fn harbor_tick
    push {r4, lr}
    gld r0, now
    add r0, r0, #1
    gst r0, now
    mov r1, #0
    gst r1, asks
    gld r4, lit
    bl lamp_lit
    gst r0, lit
    cmp r0, r4                  @ it has just gone out
    mov r0, #EV_DARK
    bllo tell
    gld r0, now
    ldr r1, =LAST_CALL
    cmp r0, r1
    mov r0, #EV_LAST
    bleq tell
    bl traffic
    bl call_out
    gld r0, left
    cmp r0, #0
    beq 1f
    subs r0, r0, #1
    gst r0, left
    bne 3f
    gld r0, next
    gst r0, node
1:  bl decide
    mov r0, #0
    bl lie
3:  bl is_over
    pop {r4, lr}
    bx lr

@ The watch ends at one, or when everybody is ashore, or in open water when
@ nobody else is going to call.
is_over:
    gld r0, now
    mov r1, #1
    ldr r2, =MINUTES
    cmp r0, r2
    bhs 5f
    gld r0, landed
    gld r2, nreq
    cmp r0, r2
    movlo r1, #0
    gld r0, open
    cmp r0, #0
    gldne r0, quiet
    cmp r0, #LULL
    movhs r1, #1
5:  gst r1, over
    bx lr
.ltorg
