@ What the mate says about the harbor. She gathers what she knows as facts, one
@ bit each, and takes the first line of a topic whose facts fit. The lines, the
@ facts they need and the proof of each are in src/game/says.rs.

.text

@ Add to what she knows.
.macro know bit
    gld r0, facts
    orr r0, r0, #\bit
    gst r0, facts
.endm

@ The line of topic r0 that fits the facts, after passing over r1 that do.
@ Returns r0 = message or -1, and r1 = how many fitted before it.
pick_line:
    push {r4-r6, lr}
    gld r2, facts
    ldr r3, =d_says
    mov r4, r1
    mov r1, #0
1:  ldm r3!, {r5, r6, r12}      @ need, never, topic and message
    cmn r12, #1
    mvneq r0, #0
    beq 9f
    and lr, r12, #255
    cmp lr, r0
    bne 1b
    and lr, r2, r5
    cmp lr, r5
    bne 1b
    tst r2, r6
    bne 1b
    cmp r1, r4
    add r1, r1, #1
    blo 1b
    mov r0, r12, lsr #16
9:  pop {r4-r6, lr}
    bx lr

@ Start to put a speech together.
say_start:
    ldr r0, =words_buf
    ldr r1, =said_to
    str r0, [r1]
    bx lr

@ Add the line of topic r0, if one fits.
say_on:
    mov r1, #0
say_nth:
    push {r7, lr}
    bl pick_line
    cmn r0, #1
    beq 9f
    ldr r2, =said_to
    ldr r1, [r2]
    ldr r3, =words_buf
    cmp r1, r3
    movne r3, #' '
    strbne r3, [r1], #1
    mov r7, #1
    bl expand
    ldr r2, =said_to
    str r1, [r2]
9:  pop {r7, lr}
    bx lr

@ Show it in the panel.
say_end:
    ldr r1, =said_to
    ldr r1, [r1]
    b speak_buffer

@ Say one line about topic r0, and nothing else.
say_line:
    push {r4, lr}
    mov r4, r0
    bl say_start
    mov r0, r4
    bl say_on
    bl say_end
    pop {r4, lr}
    bx lr

@ The name of person r0, as a message.
name_of:
    cmp r0, #10
    movhs r0, #0
    bxhs lr
    gld r1, night
    add r1, r1, #0x500
    add r1, r1, r0, lsl #4
    ldrh r0, [r1, #10]
    bx lr

@ Start from what the sky shows.
sky_facts:
    push {r4, lr}
    mov r4, #0
    bl lamp_lit
    cmp r0, #0
    orrne r4, r4, #F_LIT
    mov r1, #TABLE * 3
    bl night_now
    tst r0, #RAIN
    orrne r4, r4, #F_RAIN
    mov r1, #TABLE
    bl night_now
    ldr r1, =d_at + 5 * 2       @ as far as the lighthouse
    ldrb r1, [r1]
    cmp r0, r1
    orrls r4, r4, #F_BANK
    gst r4, facts
    pop {r4, lr}
    bx lr

@ Would person r4, number r6, get off at berth r7, and late, if she came at
@ minute r8?
late_there:
    push {lr}
    due_of r0, r6
    cmp r8, r0
    movls r0, #0
    bls 9f
    mov r0, r8
    bl crew_lands
    cmp r0, #0
    moveq r0, #1
    movne r0, #0
9:  pop {lr}
    bx lr

@ Who would be late at a berth? r0 = person served, r1 = berth ordered, r2 = the
@ berth, r3 = arrival. Adds the facts, sets when they were due in argument 5 and
@ their name in argument 7. Returns r0 = person or NOBODY.
warnings:
    push {r4-r10, lr}
    mov r9, r0
    mov r10, r1
    mov r7, r2
    mov r8, r3
    cmp r8, #MINUTES
    blo 1f
    know F_OVER
1:  mov r6, r9
    mov r0, r9
    bl crew_fare
    cmp r0, #ABOARD
    bne 2f
    bl late_there
    cmp r0, #0
    bne 7f
    b 3f
2:  cmp r0, #WAITING
    ldrbeq r0, [r4]
    cmpeq r0, r7
    bne 3f
    due_of r0, r6
    cmp r8, r0
    bhi 7f
3:  each_request
4:  ldr r0, [r5]
    cmp r0, #ABOARD
    bne 5f
    ldrb r0, [r4, #1]
    cmp r0, r7
    cmpne r0, r10
    bne 5f
    bl late_there
    cmp r0, #0
    bne 7f
5:  next_request 4b
    mov r0, #0
    setarg 5, r0
    setarg 7, r0
    mov r0, #NOBODY
    b 9f
7:  know F_LATE
    cmp r6, r9
    beq 8f
    know F_LATE_TOO
8:  due_of r0, r6
    setarg 5, r0
    ldrh r0, [r4, #10]
    setarg 7, r0
    mov r0, r6
9:  pop {r4-r10, lr}
    bx lr

@ A way from where the order takes hold. r3 = what to ignore.
way:
    gld r0, a_start
    gld r1, a_time
    gld r2, a_place
    b crew_route

@ All there is to know about the last question put to the crew, and what fills
@ the blanks. draw_path has to come first: it finds fog on the way.
plan_facts:
    push {r4-r9, lr}
    bl sky_facts
    gld r4, facts
    gld r5, p_cause
    gld r6, p_verdict
    cmp r5, #TIDE
    orreq r4, r4, #F_TIDE
    cmp r5, #TAKEN
    orreq r4, r4, #F_TAKEN
    cmp r5, #RESERVED
    orreq r4, r4, #F_EAST
    cmp r5, #HERE
    orreq r4, r4, #F_HERE
    mov r0, #F_GO
    orr r4, r4, r0, lsl r6
    cmp r5, #TIDE               @ what does the tide do?
    bne 1f
    mov r3, #NO_BANK
    bl way
    cmn r0, #1
    bne 2f
    mov r3, #NO_BANK | NO_BRIDGE
    bl way
    cmn r0, #1
    orreq r4, r4, #F_LOW
    orrne r4, r4, #F_HIGH
    b 2f
1:  cmp r5, #FOG                @ is it over the berth, or on the way?
    bne 2f
    mov r3, #0
    bl way
    cmn r0, #1
    orreq r4, r4, #F_FOG
    orreq r4, r4, #F_LOW
    gld r0, a_place
    bl fogged
    cmp r0, #0
    orrne r4, r4, #F_FOG
2:  gld r7, a_place
    gld r0, docked
    cmp r0, #0
    gldne r0, node
    cmpne r0, r7
    bne 21f
    gld r0, docked
    cmp r0, #0
    orrne r4, r4, #F_HERE
21: gld r0, p_other
    cmp r0, #NOWHERE
    orrne r4, r4, #F_OTHER
    gld r0, a_unless
    cmp r0, #CLEAR
    orrne r4, r4, #F_LEAVE
    gld r0, ships
    mov r0, r0, lsr r7
    tst r0, #1
    orrne r4, r4, #F_SHIP
    add r1, r11, #g_sv_trouble & 0xff
    add r1, r1, #g_sv_trouble & 0xff00
    ldr r0, [r1, r7, lsl #2]
    gld r1, wary                @ once in a watch is enough
    mov r1, r1, lsr r7
    tst r1, #1
    movne r0, #0
    cmp r0, #2
    orrhs r4, r4, #F_WARY
    gld r0, a_start
    cmp r0, #PLACES
    orrhs r4, r4, #F_MARK
    mov r9, r4                  @ the facts, while r4 is a person
    gld r0, a_serve
    bl crew_fare
    mov r8, r0                  @ where the person served is
    cmp r8, #ABOARD
    orreq r9, r9, #F_ABOARD
    cmp r8, #WAITING
    orreq r9, r9, #F_FETCH
    setarg 0, r7
    gld r0, p_other
    cmp r0, #NOWHERE            @ no name for it, and no line that needs one
    moveq r0, #0
    setarg 1, r0
    gld r0, p_eta
    setarg 2, r0
    gld r0, a_time
    gld r1, p_wait
    add r0, r0, r1
    setarg 3, r0
    gld r0, a_serve
    bl name_of
    setarg 4, r0
    bl elsewhere
    mov r0, r7
    bl crew_sails
    setarg 6, r0
    mov r0, #0
    setarg 5, r0
    setarg 7, r0
    cmp r6, #REFUSE
    beq 8f
    gld r7, p_place             @ where the plan goes
    cmp r8, #WAITING            @ for somebody aboard, only if nothing else needs
    beq 23f                     @ argument 1
    cmp r6, #HOLD
    gldeq r0, a_unless
    cmpeq r0, #CLEAR
    cmpne r6, #GO
    bne 24f
23: bl left_behind
24: cmp r8, #ABOARD
    bne 3f
    ldrb r0, [r4, #1]
    cmp r0, r7
    orreq r9, r9, #F_BEST
    gld r0, p_eta
    bl crew_lands
    cmp r0, #0
    orreq r9, r9, #F_ASHORE
3:  gld r0, slow
    cmp r0, #0
    orrne r9, r9, #F_SLOW
    cmp r8, #WAITING            @ somebody to fetch: is there a seat?
    bne 5f
    bl aboard_now
    cmp r0, #2
    blo 5f
    each_request
4:  ldr r0, [r5]
    cmp r0, #ABOARD
    bne 41f
    gld r0, p_eta
    bl crew_lands
    cmp r0, #0
    bne 41f
    ldrb r0, [r4, #1]
    cmp r0, r7
    biceq r9, r9, #F_K4         @ bound for it, so there is one
    beq 5f
    orr r9, r9, #F_K4           @ or they could step off
41: next_request 4b
    orr r9, r9, #F_FULL
    bic r9, r9, #F_LEAVE        @ that comes before whether I may turn
5:  gst r9, facts
    gld r0, a_serve
    gld r1, a_place
    mov r2, r7
    gld r3, p_eta
    bl warnings
    b 9f
8:  gst r9, facts
9:  pop {r4-r9, lr}
    bx lr

@ Somebody aboard (r4, where they are in r8) and no berth to turn to: could they
@ step off where she lies, or land somewhere in the fog? Adds to the facts in r9
@ and sets argument 1.
elsewhere:
    push {r4-r7, lr}
    gld r0, p_other
    cmp r0, #NOWHERE
    bne 9f
    cmp r8, #ABOARD
    bne 9f
    gld r0, docked
    cmp r0, #0
    beq 1f
    gld r7, node
    gld r0, a_place
    cmp r0, r7
    beq 1f
    gld r0, a_time
    bl crew_lands
    cmp r0, #0
    orreq r9, r9, #F_K2
    moveq r0, r7
    beq 2f
1:  gld r0, p_cause
    cmp r0, #CLEAR
    gldeq r0, a_unless
    cmp r0, #FOG
    bne 9f
    mov r0, #CLEAR
    bl another
    cmp r0, #NOWHERE
    beq 9f
    orr r9, r9, #F_K3
2:  setarg 1, r0
9:  pop {r4-r7, lr}
    bx lr

@ Who would still be waiting at berth r7 once the person served has come aboard,
@ or has got off? r8 = where that person is. Of the others only those bound for
@ it are sure to get off. Adds to the facts in r9 and sets argument 1. That news
@ comes before what else would do.
left_behind:
    push {r4-r6, r8, lr}
    cmp r8, #WAITING
    moveq r8, #1                @ seats left
    movne r8, #2
    each_request
1:  ldr r0, [r5]
    cmp r0, #ABOARD
    bne 2f
    gld r0, a_serve
    cmp r0, r6
    ldrbne r0, [r4, #1]
    cmpne r0, r7
    subne r8, r8, #1
    bne 2f
    gld r0, p_eta
    bl crew_lands
    cmp r0, #0
    subne r8, r8, #1
2:  next_request 1b
    cmp r8, #0
    blt 9f                      @ not even for the person served
    each_request
3:  ldr r0, [r5]
    cmp r0, #WAITING
    bne 4f
    ldrb r0, [r4]
    cmp r0, r7
    bne 4f
    gld r0, a_serve
    cmp r0, r6
    beq 4f
    subs r8, r8, #1
    bpl 4f
    cmn r8, #1
    orrne r9, r9, #F_K2         @ and not the only one
    bne 9f
    bic r9, r9, #F_LEAVE
    bic r9, r9, #F_OTHER
    bic r9, r9, #F_K2 | F_K3
    orr r9, r9, #F_K1
    ldrh r0, [r4, #10]
    setarg 1, r0
4:  next_request 3b
9:  pop {r4-r6, r8, lr}
    bx lr

@ When the tide will let her through, for an answer that is no.
opens:
    push {lr}
    gld r0, p_verdict
    cmp r0, #REFUSE
    bne 9f
    gld r0, p_cause
    cmp r0, #TIDE
    cmpne r0, #TAKEN
    cmpne r0, #RESERVED
    bne 9f
    ldr r0, =MINUTES
    mov r1, #0
    bl soonest
    movs r3, r0
    mov r2, #F_K1
    bne 1f
    ldr r0, =MINUTES
    mov r1, #NO_BANK
    bl soonest
    movs r3, r0
    mov r2, #F_K1 | F_K4
    bne 1f
    gld r0, p_cause             @ a patient may call yet, and open East Pier
    cmp r0, #RESERVED
    beq 9f
    mov r2, #F_K4
    b 2f
1:  gld r0, p_cause             @ for a ship, she has said when it sails
    cmp r0, #TAKEN
    beq 9f
    gld r0, a_time
    add r0, r0, r3
    setarg 3, r0
2:  gld r0, facts
    orr r0, r0, r2
    gst r0, facts
9:  pop {lr}
    bx lr

@ Is the berth ordered no landing for the person served, whatever the way there
@ is like? Returns r0 = 0 if there is nothing to say, and sets the facts if
@ there is.
no_landing:
    push {r4, r7, lr}
    gld r0, a_serve
    bl crew_fare
    cmp r0, #ABOARD
    bne 8f
    gld r1, p_verdict
    cmp r1, #DIVERT
    beq 8f
    gld r7, a_place
    cmp r1, #REFUSE
    gldne r0, p_eta
    gldeq r0, a_time
    bl crew_lands
    cmp r0, #0
    beq 9f
    cmp r0, #KEPT               @ East Pier has its own word for no
    gldeq r1, p_verdict
    cmpeq r1, #REFUSE
    beq 8f
    cmp r0, #ONLY
    ldrbeq r1, [r4, #1]
    streq r1, [r11, #g_arg + 4]
    gld r1, facts
    bic r1, r1, #F_K1 | F_K2 | F_K3 | F_K4
    mov r2, #F_K1 >> 1
    orr r1, r1, r2, lsl r0
    gst r1, facts
    b 9f
8:  mov r0, #0
9:  pop {r4, r7, lr}
    bx lr

@ Remember that the berth asked for turned us away.
trouble:
    gld r0, a_place
    add r1, r11, #g_sv_trouble & 0xff
    add r1, r1, #g_sv_trouble & 0xff00
    ldr r2, [r1, r0, lsl #2]
    add r2, r2, #1
    str r2, [r1, r0, lsl #2]
    bx lr

@ Her answer to an order, in words.
fn say_plan
    push {lr}
    gld r0, p_cause             @ lying there already is not the berth's fault
    sub r0, r0, #TIDE
    gld r1, p_verdict
    cmp r1, #REFUSE
    bne 1f
    cmp r0, #TAKEN - TIDE
    blls trouble
1:  bl plan_facts
    bl say_start
    bl no_landing               @ that comes before the way there
    cmp r0, #0
    beq 3f
    mov r0, #T_NOLAND
    bl say_on
    mov r0, #T_WARN
    b 2f
3:  bl opens
    gld r0, facts               @ late, and somebody left: no room for why she
    tst r0, #F_K1 | F_FULL      @ waits
    tstne r0, #F_WAIT
    tstne r0, #F_LATE
    bne 4f
    mov r0, #T_CAUSE
    bl say_on
4:
    mov r0, #T_OPENS
    bl say_on
    mov r0, #T_PLAN
    bl say_on
    mov r0, #T_NOTE
    bl say_on
    gld r0, facts
    tst r0, #F_GO
    tstne r0, #F_WARY
    beq 1f
    gld r0, wary
    gld r1, a_place
    mov r2, #1
    orr r0, r0, r2, lsl r1
    gst r0, wary
1:  mov r0, #T_SEATS
2:  bl say_on
    bl say_end
    pop {lr}
    bx lr

@ Write down what a tool found. r0 = topic, r1 = a time for the line.
log_tool:
    push {r4, lr}
    mov r4, r1
    mov r1, #0
    bl pick_line
    gld r1, a_place
    mov r2, r4
    bl log_add
    pop {r4, lr}
    bx lr

fn log_way
    gld r1, p_eta
    mov r0, #T_LOGWAY
    b log_tool

fn log_book
    push {lr}
    gld r0, a_place
    bl crew_sails
    mov r1, r0
    mov r0, #T_LOGBOOK
    pop {lr}
    b log_tool

@ Her answer when an order is called off. Call it after harbor_cancel.
fn say_halt
    push {r4, r5, lr}
    bl ask_from_here
    gld r4, a_start
    gld r5, a_time
    mov r0, #0
    gst r0, facts
    setarg 0, r4
    setarg 2, r5
    gld r0, left
    cmp r0, #0
    beq 1f
    gld r0, node
    cmp r0, r4
    beq 1f
    cmp r4, #PLACES
    bhs 9f
    mov r0, r4                  @ can she lie there?
    mov r1, r5
    bl crew_taken
    cmp r0, #0
    bne 3f
    cmp r4, #0
    cmpne r4, #4
    bne 2f
    mov r0, r5
    bl crew_level
    cmp r0, #SPRING
    bhs 3f
2:  know F_K2
    b 9f
3:  know F_K3
    b 9f
1:  know F_K1
9:  mov r0, #T_HALT
    bl say_line
    pop {r4, r5, lr}
    bx lr
.ltorg

@ Is there news of berth r0 for its card? Shows it and returns r0 = 1 if so.
fn say_berth
    push {r4, lr}
    mov r4, r0
    setarg 0, r0
    bl crew_sails
    setarg 6, r0
    mov r0, #0
    gst r0, facts
    gld r0, ships
    mov r0, r0, lsr r4
    tst r0, #1
    beq 1f
    know F_SHIP
1:  mov r0, r4
    bl awaited
    cmp r0, #0
    beq 2f
    know F_WAIT
    gld r0, hold
    setarg 3, r0
2:  gld r0, facts
    cmp r0, #0
    beq 9f
    mov r0, #T_BERTH
    bl say_line
    mov r0, #1
9:  pop {r4, lr}
    bx lr

@ Is she lying still until the time comes to sail for berth r0? Returns r0 = 1.
fn awaited
    gld r1, dest
    cmp r0, r1
    gldeq r1, left
    cmpeq r1, #0
    movne r0, #0
    bxne lr
    gld r0, now
    gld r1, hold
    cmp r0, r1
    movhs r0, #0
    movlo r0, #1
    bx lr

@ Tell the player what the clock has done, one thing at a time.
fn radio
    push {r4-r8, lr}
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
    mov r0, #0
    gst r0, facts
    ldr r1, =radio_kinds
    ldr r1, [r1, r5, lsl #2]
    mov lr, pc
    bx r1
    pop {r4-r8, lr}
    bx lr

radio_kinds:
    .word 0, tell_calls, tell_boards, tell_lands, tell_diverts
    .word tell_holds, tell_stops, tell_docks, tell_relit
    .word tell_stays, tell_full, tell_dark, tell_last
    .word tell_asks, tell_slips, tell_reopens, tell_comes, tell_frees
    .word tell_muses

@ Say a line about topic r0 that the player has to hear. Time waits for A.
announce:
    push {lr}
    bl say_line
    gset mode, MD_TOLD
    pop {lr}
    bx lr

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
    bl say_start
    mov r0, #T_CALLS
    bl say_on
    gld r0, open                @ in open water they remember the last time
    cmp r0, #0
    beq 1f
    gld r1, night
    add r1, r1, #0x500
    add r1, r1, r6, lsl #4
    bl trip_kept
    cmp r0, #0
    beq 1f
    ldr r2, [r1]                @ r1 = its word, r3 = its place there
    mov r2, r2, lsr r3
    ands r2, r2, #15
    beq 1f
    tst r2, #ODD
    movne r0, #17               @ not about their usual business
    and r2, r2, #7
    add r2, r2, r0, lsl #2
    ldr r0, =M_KNOW - 5         @ people count from 1, and so do the ways it went
    add r0, r0, r2
    setarg 2, r0
    mov r0, #T_KNOWS
    bl say_on
1:  bl say_end
    gset mode, MD_TOLD
9:  pop {lr}
    bx lr

@ Where the save keeps the last trip of the person whose request is r1. Returns
@ r0 = their number from 1, or 0 for somebody it does not know, r1 = the word
@ and r3 = how far up it.
fn trip_kept
    ldrb r0, [r1, #4]
    and r0, r0, #0x7e
    movs r0, r0, lsr #1
    bxeq lr
    sub r3, r0, #1
    add r1, r11, #g_sv_past & 0xff
    add r1, r1, #g_sv_past & 0xff00
    cmp r3, #8
    addhs r1, r1, #4
    and r3, r3, #7
    mov r3, r3, lsl #2
    bx lr

tell_boards:
    push {r8, lr}
    bl who
    ldrb r8, [r0, #1]
    mov r2, r8
    setarg 1, r2
    ldr r0, =M_LOG_BOARD
    bl log_add
    gld r0, dest                @ aboard a voyage too slow for them already?
    cmp r0, #NOWHERE
    beq 1f
    cmp r0, r8
    gldne r1, o_place
    cmpne r1, r8
    bne 1f
    mov r2, r0
    mov r0, r6
    gld r1, o_place
    gld r3, eta
    setarg 2, r3
    bl warnings
    cmp r0, r6
    mov r0, #0
    moveq r0, #F_LATE
    gst r0, facts
    mov r0, r6
    bl name_of
    setarg 4, r0
1:  bl say_start
    mov r0, #T_BOARDS
    bl say_on
    mov r0, #T_WARN
    bl say_on
    bl say_end
    gset mode, MD_TOLD
    mov r0, #1
    bl set_off
    pop {r8, lr}
    bx lr

tell_lands:
    push {r4, r8, lr}
    bl who
    mov r4, r0
    mov r2, #0
    ldr r0, =M_LOG_LAND
    bl log_add
    gld r1, node
    setarg 1, r1
    gset face, 5
    ldrb r0, [r4, #1]
    mov r2, #0
    mov r3, #NEAR
    cmp r7, #3
    bne 1f
    cmp r0, r1
    moveq r2, #F_BEST
    moveq r3, #IN_TIME
    movne r2, #F_LEAVE
1:  cmp r7, #1                  @ late is nothing to grin about
    moveq r2, #F_LATE
    moveq r3, #TARDY
    moveq r0, #1
    gsteq r0, face
    gst r2, facts
    mov r0, r6
    bl echo_of
    mov r8, r1
    cmp r0, #0
    beq 2f
    setarg 2, r0
    know F_K1
2:  sfx lands
    bl say_start
    cmp r8, #0                  @ some words stand alone
    bne 3f
    mov r0, #T_LANDS
    bl say_on
3:  gld r0, facts
    tst r0, #F_K1
    movne r0, #T_ECHO
    blne say_on
    bl say_end
    gset mode, MD_TOLD
    mov r0, #2
    bl set_off
    pop {r4, r8, lr}
    bx lr

@ What Wren has to say about how it went for person r0. r3 = how it went.
@ Returns r0 = message, or 0 for nobody in particular, and r1 = 1 if it stands
@ alone, and sets her face to go with it.
fn echo_of
    gld r1, night
    add r1, r1, r0
    ldr r2, =ECHO_AT
    ldrb r1, [r1, r2]
    and r0, r1, #127
    cmp r0, #127
    moveq r0, #0
    moveq r1, #0
    bxeq lr
    mov r1, r1, lsr #7
    ldr r2, =M_ECHO - 1
    add r2, r2, r3
    add r0, r2, r0, lsl #2
    ldr r2, =M_ECHO
    sub r2, r0, r2
    ldr r3, =d_faces
    ldrb r2, [r3, r2]
    gst r2, face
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
    cmp r6, #0
    beq 1f
    know F_K1
1:  mov r0, #T_RELIT
    bl announce
    pop {lr}
    bx lr

tell_stays:
    push {r8, lr}
    bl who
    mov r8, r1
    ldrb r2, [r0, #1]
    cmp r7, #ONLY
    gldne r2, node
    setarg 1, r2
    ldrb r2, [r0, #2]
    ldr r3, =M_WHY
    add r2, r2, r3
    setarg 2, r2
    mov r0, #F_K1 >> 1
    mov r0, r0, lsl r7
    gst r0, facts
    mov r1, r8
    ldr r0, =M_LOG_STAY
    bl log_add
    mov r0, #T_STAYS
    bl announce
    pop {r8, lr}
    bx lr

tell_full:
    push {lr}
    bl who
    ldr r0, =M_LOG_FULL
    bl log_add
    bl aboard_now
    cmp r0, #2
    bhs 1f
    know F_K1                   @ she keeps the other seat for somebody
    gld r0, o_serve
    bl name_of
    setarg 1, r0
1:
    mov r0, #T_FULL
    bl announce
    pop {lr}
    bx lr

@ They could get off here, but it is not what they asked for.
tell_asks:
    push {lr}
    bl who
    ldrb r0, [r0, #1]
    setarg 1, r0
    sfx calls
    mov r0, #0
    gst r0, face
    gst r0, top
    gst r0, ask_kind
    gst r6, ask_who
    mov r0, #T_ASKS
    bl say_line
    gset t_speed, 255
    gset mode, MD_ASK
    gset row, 1
    pop {lr}
    bx lr

tell_dark:
    push {lr}
    bl lamp_lit                 @ the keeper may have got there just now
    cmp r0, #0
    bne 9f
    gset face, 4
    sfx refuses
    ldr r0, =M_LOG_DARK
    bl log_add
    mov r0, #T_DARK
    bl announce
9:  pop {lr}
    bx lr

tell_last:
    push {lr}
    sfx calls
    mov r0, #T_LAST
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
    mov r0, #T_DOCKS
    bl announce
9:  pop {lr}
    bx lr

@ A ship took berth r6, or left it. Time waits for every one that comes, and for
@ one that leaves if that matters to somebody.
tell_comes:
    push {r8, lr}
    mov r8, #T_COMES
    ldr r0, =M_LOG_COME
    bl ship_news
    b 2f
tell_frees:
    push {r8, lr}
    mov r8, #T_FREES
    ldr r0, =M_LOG_FREE
    bl ship_news
    mov r0, r6
    bl matters
    cmp r0, #0
    bne 2f
    mov r0, r8
    bl say_line
    gset toast, TOAST
    b 9f
2:  sfx calls
    mov r0, r8
    bl announce
9:  pop {r8, lr}
    bx lr

ship_news:
    push {lr}
    mov r1, r6
    bl log_add
    setarg 1, r6
    mov r0, r6
    bl crew_sails
    setarg 6, r0
    pop {lr}
    bx lr

@ Is anybody bound for berth r0, or waiting there, or is she? Returns r0 = 1.
matters:
    push {r4-r7, lr}
    mov r7, r0
    gld r0, o_place
    cmp r0, r7
    gldne r0, dest
    cmpne r0, r7
    beq 8f
    each_request
1:  ldr r0, [r5]
    cmp r0, #WAITING
    ldrbeq r0, [r4]
    beq 2f
    cmp r0, #ABOARD
    ldrbeq r0, [r4, #1]
    movne r0, #NOWHERE
2:  cmp r0, r7
    beq 8f
    next_request 1b
    mov r0, #0
    b 9f
8:  mov r0, #1
9:  pop {r4-r7, lr}
    bx lr

@ Something to pass the time. The clock runs on.
tell_muses:
    push {lr}
    bl sky_facts
    mov r0, #T_MUSE             @ how many would do?
    mvn r1, #0
    bl pick_line
    gld r0, now
    gld r2, night
    add r2, r2, #0x500
    ldrh r2, [r2, #8]
    add r0, r0, r2
    bl divide
    push {r1}
    bl say_start
    pop {r1}
    mov r0, #T_MUSE
    bl say_nth
    bl say_end
    gset toast, TOAST
    pop {lr}
    bx lr

@ News of a plan: her reason, then topic r8, then topic r5 if there is one.
say_news:
    push {lr}
    bl draw_path
    bl plan_facts
    bl opens
    bl say_start
    mov r0, #T_CAUSE
    bl say_on
    mov r0, #T_OPENS
    bl say_on
    mov r0, r8
    bl say_on
    movs r0, r5
    blpl say_on
    bl say_end
    gset mode, MD_TOLD
    pop {lr}
    bx lr

tell_holds:
    push {lr}
    mov r8, #T_HOLDS
    mov r5, #T_WARN
    bl say_news
    pop {lr}
    bx lr

tell_diverts:
    push {lr}
    mov r1, r6
    ldr r0, =M_LOG_TURN
    bl log_add
    bl trouble
    sfx diverts
    mov r8, #T_PLAN
    mov r5, #T_NOTE
    bl say_news
    pop {lr}
    bx lr

tell_stops:
    push {lr}
    ldr r0, =M_LOG_STOP
    bl log_add
    bl trouble
    sfx refuses
    gset face, 4
    mov r8, #T_STOP
    mvn r5, #0
    bl say_news
    pop {lr}
    bx lr

@ Another arrival than the one she gave. r6 = 1 if it is sooner.
tell_slips:
    push {lr}
    cmp r6, #0
    mov r8, #T_SLIPS
    gld r6, dest
    beq 1f
    know F_K1
1:  bl say_time
    pop {lr}
    bx lr

tell_reopens:
    push {lr}
    mov r8, #T_REOPEN
    bl say_time
    pop {lr}
    bx lr

say_time:
    push {lr}
    setarg 0, r6
    setarg 1, r6
    gld r0, o_serve
    bl name_of
    setarg 4, r0
    gld r0, o_serve
    gld r1, o_place
    mov r2, r6
    gld r3, eta
    setarg 2, r3
    bl warnings
    bl say_start
    mov r0, r8
    bl say_on
    mov r0, #T_WARN
    bl say_on
    bl say_end
    gset mode, MD_TOLD
    pop {lr}
    bx lr
.ltorg

.section .ewram, "aw", %nobits
.balign 4
said_to:    .space 4            @ where the next line goes in words_buf
.text
