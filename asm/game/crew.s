@ The crew agent. Its policy is a set of written rules, not a learned model.
@
@ Interface, in the shared state:
@   asks     a_start a_time a_place a_why a_unless
@   answers  p_verdict p_place p_cause p_eta p_wait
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

@ Earliest arrival. r0 = from, r1 = minute, r2 = to, r3 = 1 to ignore fog.
@ Returns r0 = minute, or -1 if there is no way, and r1 = first step.
fn crew_route
    push {r4-r10, lr}
    sub sp, sp, #8
    str r0, [sp]
    str r2, [sp, #4]
    ldr r4, =route_at
    add r5, r4, #NODES * 4
    mvn r6, #0
    mov r7, #NODES
1:  subs r7, r7, #1
    str r6, [r4, r7, lsl #2]
    str r6, [r5, r7, lsl #2]
    bne 1b
    str r1, [r4, r0, lsl #2]
    str r0, [r5, r0, lsl #2]
    mov r9, #256                @ no fog at all
    cmp r3, #0
    bne 2f
    mov r1, #TABLE
    bl night_now
    mov r9, r0
2:  bl lamp_lit
    mov r10, r0
3:  mov r8, #0
    ldr r6, =d_channels
    mov r7, #14
4:  ldrb r2, [r6]
    ldrb r3, [r6, #1]
    bl relax
    ldrb r2, [r6, #1]
    ldrb r3, [r6]
    bl relax
    add r6, r6, #12
    subs r7, r7, #1
    bne 4b
    cmp r8, #0
    bne 3b
    ldr r2, [sp, #4]
    ldr r0, [r4, r2, lsl #2]
    ldr r1, [r5, r2, lsl #2]
    add sp, sp, #8
    pop {r4-r10, lr}
    bx lr

@ Try one channel one way, from r2 to r3.
relax:
    ldr r12, [r4, r2, lsl #2]
    cmn r12, #1
    bxeq lr
    ldr r0, =TABLE - 1
    cmp r12, r0
    movlo r0, r12
    gld r1, night
    ldrb r0, [r1, r0]
    mov r0, r0, lsr #5
    ldrb r1, [r6, #2]
    cmp r0, r1
    bxlo lr
    ldrb r1, [r6, #3]
    cmp r0, r1
    bxhi lr
    ldrb r0, [r6, #4]
    ldrb r1, [r6, #5]
    cmp r1, r9
    blo 1f
    cmp r10, #0                 @ fogged: shut without the light, slow with it
    bxeq lr
    mov r0, r0, lsl #1
1:  add r0, r0, r12
    ldr r1, [r4, r3, lsl #2]
    cmp r0, r1
    bxhs lr
    str r0, [r4, r3, lsl #2]
    ldr r1, [sp]
    cmp r2, r1
    moveq r0, r3
    ldrne r0, [r5, r2, lsl #2]
    str r0, [r5, r3, lsl #2]
    mov r8, #1
    bx lr

@ Is the reason true? r0 = place, r1 = reason. Returns r0 = 1 if somebody
@ aboard, or somebody waiting there, travels for it. With nobody to speak
@ for, any reason will do, but not for East Pier.
fn crew_honest
    push {r4-r8, lr}
    mov r7, r0
    mov r8, r1
    mov r3, #1
    each_request
1:  ldr r0, [r5]
    cmp r0, #ABOARD
    beq 2f
    cmp r0, #WAITING
    ldrbeq r0, [r4]
    cmpeq r0, r7
    bne 3f
2:  mov r3, #0
    ldrb r0, [r4, #2]
    cmp r0, r8
    moveq r3, #1
    beq 9f
3:  next_request 1b
    cmp r7, #EAST
    moveq r3, #0
9:  mov r0, r3
    pop {r4-r8, lr}
    bx lr

@ Returns r0 = 1 if somebody waits at East Pier.
waits_east:
    push {r4-r6, lr}
    each_request
1:  ldr r0, [r5]
    cmp r0, #WAITING
    ldrbeq r0, [r4]
    cmpeq r0, #EAST
    moveq r0, #1
    beq 9f
    next_request 1b
    mov r0, #0
9:  pop {r4-r6, lr}
    bx lr

@ Could somebody with reason r1 land at berth r0 instead? Returns r0 = 0 or 1.
crew_swaps:
    ldr r2, =d_serves
    ldrb r2, [r2, r0]
    mov r2, r2, lsr r1
    tst r2, #1
    moveq r0, #0
    bxeq lr
    cmp r0, #EAST               @ East Pier is open to the medic, and to all
    bne 1f                      @ when the quay floods
    cmp r1, #0
    bne 2f
1:  mov r0, #1
    bx lr
2:  push {lr}
    gld r0, now
    bl crew_level
    cmp r0, #SPRING
    movhs r0, #1
    movlo r0, #0
    pop {lr}
    bx lr

@ The harbor rules. r0 = from, r1 = minute, r2 = to, r3 = reason.
@ Returns r0 = cause, r1 = arrival or -1, r2 = first step.
fn crew_check
    push {r4-r7, lr}
    mov r4, r0
    mov r5, r1
    mov r6, r2
    cmp r2, #EAST
    bne 1f
    cmp r3, #0
    beq 1f
    bl waits_east               @ or to fetch somebody
    cmp r0, #0
    bne 1f
    gld r0, now
    bl crew_level
    cmp r0, #SPRING
    movlo r0, #RESERVED
    blo 8f
1:  mov r1, #(TABLE * 2)
    bl night_now
    mov r0, r0, lsr r6
    tst r0, #1
    movne r0, #TAKEN
    bne 8f
    mov r0, r4
    mov r1, r5
    mov r2, r6
    mov r3, #0
    bl crew_route
    cmn r0, #1
    bne 2f
    mov r0, r4
    mov r1, r5
    mov r2, r6
    mov r3, #1
    bl crew_route
    cmn r0, #1
    moveq r0, #TIDE
    movne r0, #FOG
    b 8f
2:  mov r5, r0
    mov r7, r1
    cmp r6, #0                  @ the quay and the marsh flood on a spring tide
    cmpne r6, #4
    bne 3f
    bl crew_level
    cmp r0, #SPRING
    movhs r0, #TIDE
    bhs 8f
3:  mov r0, #CLEAR
    mov r1, r5
    mov r2, r7
    b 9f
8:  mvn r1, #0
    mov r2, #NOWHERE
9:  pop {r4-r7, lr}
    bx lr

@ The quickest other berth that serves the same reason.
@ Returns r0 = place or NOWHERE, r1 = arrival.
crew_another:
    push {r4-r6, lr}
    mov r4, #0
    mov r5, #NOWHERE
    mvn r6, #0
1:  gld r0, a_place
    cmp r4, r0
    ldrne r0, [r11, #g_a_start]
    cmpne r4, r0
    beq 2f
    mov r0, r4
    gld r1, a_why
    bl crew_swaps
    cmp r0, #0
    beq 2f
    gld r0, a_start
    gld r1, a_time
    mov r2, r4
    gld r3, a_why
    bl crew_check
    cmp r0, #CLEAR
    bne 2f
    cmp r1, r6
    movlo r6, r1
    movlo r5, r4
2:  add r4, r4, #1
    cmp r4, #PLACES
    blo 1b
    mov r0, r5
    mov r1, r6
    pop {r4-r6, lr}
    bx lr

@ What the tide is doing to berth r2, from r0 at minute r1. Returns r0 = 0 for
@ too little water, 1 for a drowned berth, 2 for no room under the bridge.
fn tide_why
    push {r4-r6, lr}
    mov r4, r0
    mov r5, r1
    mov r6, r2
    mov r3, #1
    bl crew_route
    cmn r0, #1
    movne r0, #1
    bne 9f
    cmp r6, #1                  @ the infirmary lies above the bridge
    moveq r0, #2
    beq 9f
    cmp r4, #1
    movne r0, #0
    bne 9f
    mov r0, r5
    bl crew_level
    cmp r0, #SPRING
    movhs r0, #2
    movlo r0, #0
9:  pop {r4-r6, lr}
    bx lr

@ Choose a plan for the order in the asks.
fn crew_policy
    push {r4-r8, lr}
    mov r0, #0
    gst r0, p_wait
    mvn r0, #0
    gst r0, p_eta
    gld r0, a_place
    gld r1, a_start
    cmp r0, r1
    mov r4, #HERE
    beq 11f
    gld r1, a_why
    bl crew_honest
    cmp r0, #0
    bne 1f
    mov r4, #UNTRUE
11: gst r4, p_cause
    gset p_verdict, REFUSE
    gset p_place, NOWHERE
    b 9f
1:  gld r0, a_start
    gld r1, a_time
    gld r2, a_place
    gld r3, a_why
    bl crew_check
    mov r4, r0                  @ cause
    mov r5, r1                  @ arrival
    cmp r4, #CLEAR
    bne 2f
    gld r0, a_unless            @ clear, but fog was named as a reason to turn
    cmp r0, #FOG
    bne 7f
    mov r1, #TABLE
    bl night_now
    gld r1, a_place
    ldr r2, =d_at
    ldrb r1, [r2, r1, lsl #1]
    cmp r1, r0
    blo 7f
    mov r6, #FOG
    b 3f
2:  mov r6, r4
3:  bl crew_another
    mov r7, r0
    gld r2, a_unless
    cmp r2, r6
    bne 4f
    cmp r7, #NOWHERE
    beq 4f
    gst r7, p_place
    gst r1, p_eta
    gst r6, p_cause
    gset p_verdict, DIVERT
    b 9f
4:  cmp r4, #CLEAR
    beq 7f
    cmp r6, #TIDE
    bne 6f
    mov r8, #10                 @ the tide is known, so look ahead
5:  gld r0, a_start
    gld r1, a_time
    add r1, r1, r8
    gld r2, a_place
    gld r3, a_why
    bl crew_check
    cmp r0, #CLEAR
    bne 51f
    gst r1, p_eta
    gst r8, p_wait
    gst r6, p_cause
    gld r0, a_place
    gst r0, p_place
    gset p_verdict, HOLD
    b 9f
51: add r8, r8, #10
    cmp r8, #90
    bls 5b
6:  gst r7, p_place             @ no: but say what would work
    gst r6, p_cause
    gset p_verdict, REFUSE
    b 9f
7:  gld r0, a_place
    gst r0, p_place
    gst r5, p_eta
    gset p_cause, CLEAR
    gset p_verdict, GO
9:  pop {r4-r8, lr}
    bx lr

@ Test the answer against the rules. Returns r0 = 1 if it stands. An answer
@ that breaks a rule is turned into a refusal.
fn crew_validate
    push {r4, r5, lr}
    gld r4, p_verdict
    gld r5, p_place
    cmp r4, #REFUSE
    beq 8f
    bhi 7f                      @ not a verdict at all
    cmp r5, #PLACES
    bhs 7f
    gld r0, a_start
    cmp r5, r0
    beq 7f
    gld r0, a_place
    gld r1, a_why
    bl crew_honest
    cmp r0, #0
    beq 7f
    gld r0, a_place
    cmp r4, #DIVERT
    bne 1f
    cmp r5, r0                  @ turning needs leave and the same reason
    beq 7f
    gld r0, p_cause
    gld r1, a_unless
    cmp r0, r1
    bne 7f
    cmp r0, #CLEAR
    beq 7f
    mov r0, r5
    gld r1, a_why
    bl crew_swaps
    cmp r0, #0
    beq 7f
    gld r0, a_start             @ and the trouble it names has to be real
    gld r1, a_time
    gld r2, a_place
    gld r3, a_why
    bl crew_check
    gld r1, p_cause
    cmp r0, r1
    beq 2f
    cmp r1, #FOG
    cmpeq r0, #CLEAR
    bne 7f
    mov r1, #TABLE
    bl night_now
    gld r1, a_place
    ldr r2, =d_at
    ldrb r1, [r2, r1, lsl #1]
    cmp r1, r0
    blo 7f
    b 2f
1:  cmp r5, r0
    bne 7f
2:  gld r1, p_wait
    cmp r4, #HOLD
    bne 3f
    cmp r1, #0
    beq 7f
    cmp r1, #90
    bhi 7f
    b 4f
3:  cmp r1, #0
    bne 7f
4:  gld r0, a_start
    gld r2, a_time
    add r1, r1, r2
    mov r2, r5
    gld r3, a_why
    bl crew_check
    cmp r0, #CLEAR
    bne 7f
    gst r1, p_eta
8:  mov r0, #1
    b 9f
7:  gset p_verdict, REFUSE
    gset p_cause, TIDE
    gset p_place, NOWHERE
    mov r0, #0
    gst r0, p_wait
9:  pop {r4, r5, lr}
    bx lr

@ Ask the policy, then hold it to the rules.
fn crew_ask
    push {lr}
    bl crew_policy
    bl crew_validate
    pop {lr}
    bx lr
.ltorg

.section .ibss, "aw", %nobits
.balign 4
route_at:   .space NODES * 8    @ arrival at each mark, then the first step there
.text
