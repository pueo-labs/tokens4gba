@ The crew agent. Its policy is a set of written rules, not a learned model.
@
@ Interface, in the shared state:
@   asks     a_start a_time a_place a_serve a_unless
@   answers  p_verdict p_place p_other p_cause p_eta p_wait
@
@ crew_policy reads the harbor through three tools and fills in the answer:
@   crew_level   the tide table
@   crew_route   the channel chart
@   crew_check   the berth book and every harbor rule
@ crew_validate then checks that answer against the same rules. An answer that
@ breaks one becomes a refusal, so another policy can replace this one without
@ being trusted. Neither routine moves the ferry.

@ This runs from IWRAM: one question can take a few hundred channel tests.
.section .iwram, "ax"

@ Tide level at minute r0.
fn crew_level
    ldr r1, =TABLE - 1
    cmp r0, r1
    movhi r0, r1
    gld r1, night
    ldrb r0, [r1, r0]
    mov r0, r0, lsr #5
    bx lr

@ Table r1 (bytes from the start of the night) at the present minute.
fn night_now
    gld r0, now
    ldr r2, =TABLE - 1
    cmp r0, r2
    movhi r0, r2
    add r0, r0, r1
    gld r2, night
    ldrb r0, [r2, r0]
    bx lr

@ r0 = 1 if the lighthouse is lit.
fn lamp_lit
    gld r0, relit
    cmp r0, #0
    movne r0, #1
    bxne lr
    push {lr}
    mov r1, #(TABLE * 3)
    bl night_now
    and r0, r0, #LAMP
    pop {lr}
    bx lr

@ Earliest arrival. r0 = from, r1 = minute, r2 = to, r3 = what to ignore:
@ NO_BANK for fog, NO_BRIDGE for the bridge. Marks are settled in the order she
@ would reach them. Returns r0 = minute, or -1 if there is no way, and r1 = the
@ first step.
fn crew_route
    push {r4-r10, lr}
    sub sp, sp, #12
    str r0, [sp]
    str r2, [sp, #4]
    str r3, [sp, #8]
    ldr r4, =route_at
    add r5, r4, #NODES * 4
    mvn r6, #0
    mov r7, #NODES
1:  subs r7, r7, #1
    str r6, [r4, r7, lsl #2]
    bne 1b
    str r1, [r4, r0, lsl #2]
    str r0, [r5, r0, lsl #2]
    mov r9, #256                @ no fog at all
    tst r3, #NO_BANK
    bne 2f
    mov r1, #TABLE
    bl night_now
    mov r9, r0
2:  bl lamp_lit
    mov r10, r0
    mov r8, #0                  @ marks that are settled, one bit each
3:  mvn r7, #0                  @ r7 = the soonest minute of the others, r12 = where
    mov r6, #0
    mov r3, #1
4:  ldr r0, [r4, r6, lsl #2]
    tst r8, r3, lsl r6
    bne 41f
    cmp r0, r7
    movlo r7, r0
    movlo r12, r6
41: add r6, r6, #1
    cmp r6, #NODES
    blo 4b
    cmn r7, #1
    mvneq r0, #0
    moveq r1, #NOWHERE
    beq 9f
    ldr r0, [sp, #4]
    cmp r0, r12
    moveq r0, r7
    ldreq r1, [r5, r12, lsl #2]
    beq 9f
    orr r8, r8, r3, lsl r12
    ldr r0, =TABLE - 1          @ the tide when she is there
    cmp r7, r0
    movlo r0, r7
    gld r1, night
    ldrb r0, [r1, r0]
    mov r3, r0, lsr #5
    ldr r6, =d_channels
    mov lr, #14
5:  ldrb r0, [r6]
    ldrb r2, [r6, #1]
    cmp r0, r12
    beq 6f
    cmp r2, r12
    moveq r2, r0
    bne 8f
6:  ldrb r0, [r6, #2]           @ r2 = the mark at the other end
    cmp r3, r0
    blo 8f
    ldrb r0, [r6, #3]
    cmp r3, r0
    bls 7f
    ldr r0, [sp, #8]
    tst r0, #NO_BRIDGE
    beq 8f
7:  ldrb r0, [r6, #4]
    ldrb r1, [r6, #5]
    cmp r1, r9
    blo 71f
    cmp r10, #0                 @ fogged: shut without the light, slow with it
    beq 8f
    mov r0, r0, lsl #1
71: add r0, r0, r7
    ldr r1, [r4, r2, lsl #2]
    cmp r0, r1
    bhs 8f
    str r0, [r4, r2, lsl #2]
    ldr r1, [sp]
    cmp r12, r1
    moveq r0, r2
    ldrne r0, [r5, r12, lsl #2]
    str r0, [r5, r2, lsl #2]
8:  add r6, r6, #12
    subs lr, lr, #1
    bne 5b
    b 3b
9:  add sp, sp, #12
    pop {r4-r10, lr}
    bx lr

@ r0 = a person, or NOBODY. Returns r4 = their record and r0 = where they are.
fn crew_fare
    cmp r0, #10
    movhs r0, #0
    bxhs lr
    gld r4, night
    add r4, r4, #0x500
    add r4, r4, r0, lsl #4
    add r0, r11, r0, lsl #2
    ldr r0, [r0, #g_seats]
    bx lr

@ The one landing rule, for direct orders and for turns alike.
@ r4 = request, r7 = berth, r0 = minute. Returns r0 = 0, or why not.
fn crew_lands
    push {lr}
    mov r3, r0
    ldrb r0, [r4, #1]           @ the berth on the card
    cmp r0, r7
    beq 1f
    ldrb r1, [r4, #3]
    cmp r1, #0
    movne r0, #ONLY
    bne 9f
    ldr r0, =d_serves           @ or another for the same need
    ldrb r0, [r0, r7]
    ldrb r1, [r4, #2]
    mov r0, r0, lsr r1
    tst r0, #1
    moveq r0, #KIND
    beq 9f
    ldrb r0, [r4]               @ but not where they came aboard
    cmp r0, r7
    moveq r0, #BACK
    beq 9f
1:  ldrb r1, [r4, #2]           @ East Pier is the medic's until the quay floods
    cmp r7, #EAST
    cmpeq r1, #1
    blo 8f
    cmp r7, #EAST
    bne 8f
    mov r0, r3
    bl crew_level
    cmp r0, #SPRING
    movlo r0, #KEPT
    blo 9f
8:  mov r0, #0
9:  pop {lr}
    bx lr

@ Returns r0 = 1 with a patient or a doctor aboard, or somebody waiting at
@ East Pier.
medic:
    push {r4-r6, lr}
    each_request
1:  ldr r0, [r5]
    cmp r0, #ABOARD
    ldrbeq r0, [r4, #2]
    cmpeq r0, #0
    beq 2f
    ldr r0, [r5]
    cmp r0, #WAITING
    ldrbeq r0, [r4]
    cmpeq r0, #EAST
2:  moveq r0, #1
    beq 9f
    next_request 1b
    mov r0, #0
9:  pop {r4-r6, lr}
    bx lr

@ The berth book: when the ship in berth r0 sails. Returns r0 = minute.
fn crew_sails
    gld r1, night
    add r1, r1, #TABLE * 2
    gld r2, now
    mov r3, #1
    mov r3, r3, lsl r0
1:  add r2, r2, #1
    cmp r2, #TABLE
    movhs r0, #TABLE
    bxhs lr
    ldrb r0, [r1, r2]
    tst r0, r3
    bne 1b
    mov r0, r2
    bx lr

@ Will the ship in berth r0 still be there at minute r1? One that has no hour in
@ the book stays. Returns r0 = 1 if so.
fn crew_taken
    push {r4, lr}
    mov r4, r1
    gld r1, ships
    mov r1, r1, lsr r0
    ands r1, r1, #1
    moveq r0, #0
    beq 9f
    bl crew_sails
    cmp r0, #TABLE
    bhs 1f
    cmp r0, r4
    movls r0, #0
    bls 9f
1:  mov r0, #1
9:  pop {r4, lr}
    bx lr

@ For looking ahead: the same rules, but any trouble on the way is called the
@ tide. To tell it from fog takes a second search.
fn crew_open
    push {r4-r8, lr}
    mov r8, #1
    b 1f

@ The harbor rules. r0 = from, r1 = minute, r2 = to.
@ Returns r0 = cause, r1 = arrival or -1, r2 = first step.
fn crew_check
    push {r4-r8, lr}
    mov r8, #0
1:  mov r4, r0
    mov r5, r1
    mov r6, r2
    mov r3, #0
    bl crew_route
    cmn r0, #1
    bne 2f
    cmp r8, #0
    movne r0, #TIDE
    bne 8f
    mov r0, r4
    mov r1, r5
    mov r2, r6
    mov r3, #NO_BANK
    bl crew_route
    cmn r0, #1
    moveq r0, #TIDE
    movne r0, #FOG
    b 8f
2:  mov r5, r0
    mov r7, r1
    bl crew_level               @ the tide when she gets there
    mov r8, r0
    cmp r6, #0                  @ the quay and the marsh flood on a spring tide
    cmpne r6, #4
    bne 3f
    cmp r8, #SPRING
    movhs r0, #TIDE
    bhs 8f
3:  mov r0, r6
    mov r1, r5
    bl crew_taken
    cmp r0, #0
    movne r0, #TAKEN
    bne 8f
4:  cmp r6, #EAST
    bne 5f
    cmp r8, #SPRING
    bhs 5f
    bl medic
    cmp r0, #0
    moveq r0, #RESERVED
    beq 8f
5:  mov r0, #CLEAR
    mov r1, r5
    mov r2, r7
    b 9f
8:  mvn r1, #0
    mov r2, #NOWHERE
9:  pop {r4-r8, lr}
    bx lr

@ Can a voyage to berth r0 serve person r1? Somebody aboard, or waiting there.
@ NOBODY is right only when there is nobody. Returns r0 = 1 if so.
fn crew_serves
    push {r4-r7, lr}
    mov r7, r0
    cmp r1, #NOBODY
    beq 2f
    mov r0, r1
    bl crew_fare
    cmp r0, #ABOARD
    beq 8f
    cmp r0, #WAITING
    ldrbeq r0, [r4]
    cmpeq r0, r7
    beq 8f
1:  mov r0, #0
    b 9f
2:  each_request
3:  ldr r0, [r5]
    cmp r0, #ABOARD
    beq 1b
    cmp r0, #WAITING
    ldrbeq r0, [r4]
    cmpeq r0, r7
    beq 1b
    next_request 3b
8:  mov r0, #1
9:  pop {r4-r7, lr}
    bx lr

@ Would another berth do for the person served? r0 = berth, r1 = the trouble
@ she turns from. Where she lies already is no turn, and to turn from fog into
@ fog is no help. Returns r0 = arrival, or -1.
helps:
    push {r4-r7, lr}
    mov r7, r0
    mov r6, r1
    gld r0, a_place
    cmp r7, r0
    beq 8f
    gld r0, docked
    cmp r0, #0
    ldrne r0, [r11, #g_node]
    cmpne r0, r7
    beq 7f
1:  cmp r6, #FOG
    bne 2f
    mov r1, #TABLE
    bl night_now
    ldr r1, =d_at
    ldrb r1, [r1, r7, lsl #1]
    cmp r1, r0
    bhs 8f
2:  gld r0, a_serve
    bl crew_fare
    cmp r0, #ABOARD
    bne 8f
    gld r0, a_start
    gld r1, a_time
    mov r2, r7
    bl crew_open
    cmp r0, #CLEAR
    bne 8f
    mov r5, r1
    cmp r5, #MINUTES
    bhs 8f
    mov r0, r5
    bl crew_lands
    cmp r0, #0
    moveq r0, r5
    beq 9f
8:  mvn r0, #0
9:  pop {r4-r7, lr}
    bx lr
7:  gld r0, docked              @ not docked at all, or docked right there
    cmp r0, #0
    beq 1b
    b 8b

@ The quickest berth other than the one ordered where the person served can
@ land. r0 = the trouble. Returns r0 = place or NOWHERE, r1 = arrival.
fn another
    push {r4-r8, lr}
    mov r8, r0
    mov r5, #NOWHERE
    mvn r6, #0
    gld r0, a_serve
    bl crew_fare
    cmp r0, #ABOARD
    bne 3f
    mov r7, #0
1:  mov r0, r7
    mov r1, r8
    bl helps
    cmp r0, r6
    movlo r6, r0
    movlo r5, r7
    add r7, r7, #1
    cmp r7, #PLACES
    blo 1b
3:  mov r0, r5
    mov r1, r6
    pop {r4-r8, lr}
    bx lr

@ Is the order for the berth she lies at? Returns r0 = 0 if not, 1 if the
@ person served can step ashore, and 2 if they cannot.
fn at_hand
    push {r4, r7, lr}
    gld r0, docked
    cmp r0, #0
    beq 9f
    gld r7, a_place
    gld r0, node
    cmp r0, r7
    movne r0, #0
    bne 9f
    gld r0, a_serve
    bl crew_fare
    cmp r0, #ABOARD
    movne r0, #2
    bne 9f
    gld r0, a_time
    bl crew_lands
    cmp r0, #0
    moveq r0, #1
    movne r0, #2
9:  pop {r4, r7, lr}
    bx lr

@ The channels that open and shut with the tide, by the marks at their ends and
@ the level each turns on.
gates_at:
    .byte 0, 1, 9, 1, 9, 2, 4, 2, 7, 3, 1, 3

@ How the tide stands at each of them if she sails the way in route_at, but r0
@ minutes later. Returns one bit for each.
gates:
    push {r4-r6, lr}
    mov r4, r0
    mov r0, #0
    adr r5, gates_at
    mov r6, #6
    ldr r12, =route_at
    gld lr, night
1:  ldrb r1, [r5], #1
    ldrb r2, [r5], #1
    mov r0, r0, lsl #1
    ldr r1, [r12, r1, lsl #2]
    cmn r1, #1
    beq 2f
    add r1, r1, r4
    ldr r3, =TABLE - 1
    cmp r1, r3
    movhi r1, r3
    ldrb r1, [lr, r1]
    cmp r2, r1, lsr #5
    orrls r0, r0, #1
2:  subs r6, r6, #1
    bne 1b
    pop {r4-r6, lr}
    bx lr

@ The wait, minute by minute, that brings her to the berth ordered soonest. The
@ way she found stays the way until the tide turns one of its gates, so few of
@ the minutes need a search. r0 = the longest wait, r1 = what to ignore on the
@ way. Returns r0 = wait, or 0 if none will do, and r1 = arrival.
fn soonest
    push {r4-r10, lr}
    sub sp, sp, #24
    str r0, [sp, #12]
    str r1, [sp, #16]
    mov r0, #0
    str r0, [sp]                @ when the ship in the berth sails
    str r0, [sp, #4]            @ 1 if only a flood opens the berth to her
    str r0, [sp, #8]            @ the best wait so far
    gld r0, a_place
    gld r1, ships
    mov r1, r1, lsr r0
    tst r1, #1
    beq 1f
    bl crew_sails
    cmp r0, #TABLE
    bhs 7f
    str r0, [sp]
1:  gld r0, a_place
    cmp r0, #EAST
    bne 2f
    bl medic
    eor r0, r0, #1
    str r0, [sp, #4]
2:  mov r4, #1                  @ the wait
    ldr r5, =MINUTES            @ the best arrival so far
    mvn r9, #0
3:  gld r0, a_time
    add r0, r0, r4
    cmp r0, r5
    bhs 7f
    cmn r9, #1
    beq 4f
    sub r0, r4, r10
    bl gates
    cmp r0, r9
    beq 5f
4:  gld r0, a_start
    gld r1, a_time
    add r1, r1, r4
    gld r2, a_place
    ldr r3, [sp, #16]
    bl crew_route
    mov r6, r0                  @ arrival, if she sails at r10
    mov r10, r4
    mov r0, #0
    bl gates
    mov r9, r0
5:  cmn r6, #1
    beq 6f
    add r7, r6, r4
    sub r7, r7, r10
    cmp r7, r5
    bhs 6f
    ldr r0, [sp]
    cmp r7, r0
    blo 6f
    mov r0, r7
    bl crew_level
    cmp r0, #SPRING
    bhs 51f
    ldr r0, [sp, #4]
    cmp r0, #0
    bne 6f                      @ not without a flood
    b 52f
51: gld r0, a_place
    cmp r0, #0
    cmpne r0, #4
    beq 6f                      @ not in one
52: mov r5, r7
    str r4, [sp, #8]
6:  add r4, r4, #1
    ldr r0, [sp, #12]
    cmp r4, r0
    bls 3b
7:  ldr r0, [sp, #8]
    mov r1, r5
    add sp, sp, #24
    pop {r4-r10, lr}
    bx lr
.ltorg

@ Choose a plan for the order in the asks.
fn crew_policy
    push {r4-r8, lr}
    mov r0, #0
    gst r0, p_wait
    mvn r0, #0
    gst r0, p_eta
    gset p_verdict, REFUSE
    gset p_place, NOWHERE
    gset p_other, NOWHERE
    gld r0, a_place
    gld r1, a_serve
    bl crew_serves
    cmp r0, #0
    mov r5, #UNTRUE
    beq 8f
    bl at_hand
    cmp r0, #2
    mov r5, #HERE
    beq 8f
    gld r0, a_start
    gld r1, a_time
    gld r2, a_place
    bl crew_check
    mov r4, r0                  @ what the harbor says
    mov r5, r0                  @ what she turns from
    mov r6, r1                  @ arrival
    cmp r4, #CLEAR
    bne 2f
    gld r0, a_unless            @ clear, but fog was named as a reason to turn
    cmp r0, #FOG
    bne 2f
    gld r0, a_place
    bl fogged
    cmp r0, #0
    movne r5, #FOG
2:  cmp r5, #CLEAR
    movne r0, r5
    ldreq r0, [r11, #g_a_unless] @ nothing is wrong yet: look at what might be
    bl another
    gst r0, p_other
    mov r7, r0
    mov r8, r1
    cmp r5, #CLEAR
    beq 7f
    gld r0, a_unless
    cmp r0, r5
    bne 4f
    cmp r7, #NOWHERE
    beq 4f
    gst r7, p_place
    gst r8, p_eta
    gset p_verdict, DIVERT
    b 8f
4:  cmp r4, #CLEAR
    moveq r5, #CLEAR
    beq 7f
    cmp r5, #TIDE               @ the tide and the berth book are known, so
    cmpne r5, #TAKEN            @ look ahead
    bne 8f
    mov r0, #PATIENCE
    mov r1, #0
    bl soonest
    cmp r0, #0
    beq 8f
    gst r0, p_wait
    gst r1, p_eta
    gld r0, a_place
    gst r0, p_place
    gset p_verdict, HOLD
    b 8f
7:  gld r0, a_place
    gst r0, p_place
    gst r6, p_eta
    gset p_verdict, GO
8:  gst r5, p_cause
    pop {r4-r8, lr}
    bx lr

@ Returns r0 = 1 if berth r0 is in the fog bank.
fn fogged
    push {r4, lr}
    ldr r1, =d_at
    ldrb r4, [r1, r0, lsl #1]
    mov r1, #TABLE
    bl night_now
    cmp r4, r0
    movhs r0, #1
    movlo r0, #0
    pop {r4, lr}
    bx lr

@ Test the answer against the rules. Returns r0 = 1 if it stands. An answer
@ that breaks a rule is turned into a refusal that says nothing. A berth she
@ offers that would not do is struck out.
fn crew_validate
    push {r4-r7, lr}
    gld r0, a_place
    gld r1, a_serve
    bl crew_serves
    cmp r0, #0
    beq 7f
    gld r4, p_verdict
    cmp r4, #REFUSE
    bhi 7f                      @ not a verdict at all
    bl at_hand
    mov r7, r0
    gld r0, a_start
    gld r1, a_time
    gld r2, a_place
    bl crew_check
    mov r6, r0                  @ the trouble, if any
    gld r5, p_cause
    cmp r7, #2
    bne 1f
    cmp r4, #REFUSE             @ lying there already, and they cannot land
    cmpeq r5, #HERE
    bne 7f
    b 6f
1:  cmp r4, #REFUSE
    bne 2f
    cmp r5, #CLEAR              @ the trouble she names has to be real
    beq 7f
    cmp r5, r6
    bne 7f
    b 6f
2:  cmp r4, #DIVERT
    beq 4f
    gld r0, p_place
    gld r1, a_place
    cmp r0, r1
    bne 7f
    gld r1, p_wait
    cmp r4, #HOLD
    beq 3f
    cmp r1, #0
    cmpeq r5, #CLEAR
    bne 7f
    b 5f
3:  cmp r1, #0
    beq 7f
    cmp r1, #PATIENCE
    bhi 7f
    cmp r5, #TIDE
    cmpne r5, #TAKEN
    cmpeq r5, r6
    bne 7f
    b 5f
4:  gld r0, a_unless            @ turning needs leave, for a trouble that is real
    cmp r0, r5
    bne 7f
    cmp r5, #CLEAR
    beq 7f
    gld r0, p_wait
    cmp r0, #0
    bne 7f
    cmp r5, r6
    beq 41f
    cmp r5, #FOG
    cmpeq r6, #CLEAR
    bne 7f
    gld r0, a_place
    bl fogged
    cmp r0, #0
    beq 7f
41: gld r0, p_place
    cmp r0, #PLACES
    bhs 7f
    mov r1, r5
    bl helps                    @ and a berth that will do for them
    cmn r0, #1
    beq 7f
    gst r0, p_eta
    gld r0, p_place
    gst r0, p_other
    b 69f
5:  gld r0, a_start
    gld r1, a_time
    gld r2, p_wait
    add r1, r1, r2
    gld r2, p_place
    bl crew_check
    cmp r0, #CLEAR
    bne 7f
    gst r1, p_eta
    cmp r4, #HOLD
    bne 6f
    cmp r1, #MINUTES
    bhs 7f
6:  gld r0, p_other             @ is the other berth any good?
    cmp r0, #PLACES
    bhs 61f
    cmp r5, #CLEAR
    movne r1, r5
    ldreq r1, [r11, #g_a_unless]
    bl helps
    cmn r0, #1
    bne 69f
61: gset p_other, NOWHERE
69: mov r0, #1
    b 9f
7:  gset p_verdict, REFUSE
    gset p_cause, UNTRUE
    gset p_place, NOWHERE
    gset p_other, NOWHERE
    mov r0, #0
    gst r0, p_wait
9:  pop {r4-r7, lr}
    bx lr

@ Ask the policy, then hold it to the rules.
fn crew_ask
    push {lr}
    bl crew_policy
    bl crew_validate
    pop {lr}
    bx lr

@ Whom the order slip opens on. r0 = berth. Returns r0 = person or NOBODY.
@ Best first: aboard for that berth, aboard and could land there, waiting
@ there, aboard at all.
fn crew_serve_for
    push {r4-r9, lr}
    mov r7, r0
    mov r8, #0                  @ how good the best so far is
    mov r9, #NOBODY
    each_request
1:  ldr r0, [r5]
    cmp r0, #WAITING
    bne 2f
    ldrb r0, [r4]
    cmp r0, r7
    moveq r1, #2
    beq 4f
    b 5f
2:  cmp r0, #ABOARD
    bne 5f
    ldrb r0, [r4, #1]
    cmp r0, r7
    moveq r1, #4
    beq 4f
    gld r0, now
    bl crew_lands
    cmp r0, #0
    moveq r1, #3
    movne r1, #1
4:  cmp r1, r8
    movhi r8, r1
    movhi r9, r6
5:  next_request 1b
    mov r0, r9
    pop {r4-r9, lr}
    bx lr

@ The next person the slip offers for berth r0 after r1. r2 = 1, or 9 to go
@ back. Returns r0 = person.
fn crew_next_serve
    push {r4-r8, lr}
    mov r5, r0
    mov r6, r1
    mov r7, r2
    mov r8, r1
    cmp r1, #NOBODY
    beq 9f
    mov r4, #10
1:  add r6, r6, r7
    cmp r6, #10
    subhs r6, r6, #10
    mov r0, r5
    mov r1, r6
    bl crew_serves
    cmp r0, #0
    movne r8, r6
    bne 9f
    subs r4, r4, #1
    bne 1b
9:  mov r0, r8
    pop {r4-r8, lr}
    bx lr
.ltorg

.section .ibss, "aw", %nobits
.balign 4
route_at:   .space NODES * 8    @ arrival at each mark, then the first step there
.text
