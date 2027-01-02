@ Conventions: r11 points at the shared state in every routine outside the
@ interrupt. r0 to r3 and r12 are scratch. r4 to r10 are kept by the callee.

.equ IO, 0x04000000
.equ VRAM, 0x06000000
.equ KEY_A, 1
.equ KEY_B, 2
.equ KEY_SELECT, 4
.equ KEY_START, 8
.equ KEY_RIGHT, 16
.equ KEY_LEFT, 32
.equ KEY_UP, 64
.equ KEY_DOWN, 128
.equ KEY_R, 256
.equ KEY_L, 512

.equ PLACES, 7
.equ TABLE, 320
.equ MINUTES, 300
.equ NOWHERE, 255
.equ FACES, 6                   @ g_face from here on is a passenger
.equ READING, 200               @ frames the clock waits after you point, under way
.equ WORDS, 384                 @ bytes for the words in the panel
.equ TOAST, 220                 @ frames for news that does not stop the clock
.equ FRAMES, 20                 @ frames in one harbor minute

@ Reasons, causes and verdicts, as in src/game/rules.rs.
.equ CLEAR, 0
.equ TIDE, 1
.equ FOG, 2
.equ TAKEN, 3
.equ RESERVED, 4
.equ HERE, 5
.equ UNTRUE, 6
.equ GO, 0
.equ DIVERT, 1
.equ HOLD, 2
.equ REFUSE, 3
.equ EAST, 2
.equ SPRING, 3
.equ LAMP, 1
.equ RAIN, 2
.equ MAKING, 4
.equ EBBING, 8
.equ FOGGY, 2                   @ the song of a night with fog
.equ STORM, 3                   @ the song that comes with lightning

@ Passenger states.
.equ WAITING, 1
.equ ABOARD, 2
.equ LANDED, 3

@ Events for the radio.
.equ EV_CALLS, 1
.equ EV_BOARDS, 2
.equ EV_LANDS, 3
.equ EV_DIVERTS, 4
.equ EV_HOLDS, 5
.equ EV_STOPS, 6
.equ EV_DOCKS, 7
.equ EV_RELIT, 8
.equ EV_STAYS, 9
.equ EV_FULL, 10
.equ EV_DARK, 11
.equ EV_LAST, 12
.equ EV_ASKS, 13
.equ EV_SLIPS, 14
.equ EV_REOPENS, 15
.equ EV_COMES, 16
.equ EV_FREES, 17
.equ EV_MUSES, 18

@ Why somebody cannot land.
.equ ONLY, 1
.equ KIND, 2
.equ KEPT, 3
.equ BACK, 4                    @ it is where they came aboard
.equ NOBODY, 255
.equ NO_BANK, 1                 @ what a way may ignore
.equ NO_BRIDGE, 2
.equ LULL, 8                    @ quiet minutes before the next one calls
.equ MUSING, 2
.equ PATIENCE, 90               @ the longest she will offer to wait
.equ CROWD, 4                   @ in open water nobody else calls then
.equ IN_HAND, 30                @ and whoever calls has this much time to spare
.equ KINDLY, 30                 @ what the kind pace adds to everybody's time
.equ IN_TIME, 1                 @ how somebody's trip went
.equ NEAR, 2
.equ TARDY, 3
.equ LEFT, 4
.equ ODD, 8                     @ not about their usual business
.equ ANCHOR, 10                 @ minutes it costs to stop and ask
.equ LAST_CALL, 270             @ half past twelve

.macro fn name
    .global \name
    .type \name, %function
    .balign 4
\name:
.endm

.macro gld reg, field
    ldr \reg, [r11, #g_\field]
.endm

.macro gst reg, field
    str \reg, [r11, #g_\field]
.endm

.macro gldeq reg, field
    ldreq \reg, [r11, #g_\field]
.endm

.macro gldne reg, field
    ldrne \reg, [r11, #g_\field]
.endm

.macro gstne reg, field
    strne \reg, [r11, #g_\field]
.endm

.macro gsteq reg, field
    streq \reg, [r11, #g_\field]
.endm

.macro gset field, value
    mov r12, #\value
    str r12, [r11, #g_\field]
.endm

@ Every list of colors is stored twice, the second time for a screen with no
@ light behind it. Moves reg on to that one if it is wanted. Changes r12.
.macro for_screen reg, bytes
    ldr r12, [r11, #g_sv_screen]
    cmp r12, #2
    ldreq r12, =\bytes
    addeq \reg, \reg, r12
.endm

@ When person idx has to be ashore.
.macro due_of reg, idx
    add \reg, r11, \idx, lsl #2
    ldr \reg, [\reg, #g_dues]
.endm

.macro setarg n, reg
    str \reg, [r11, #(g_arg + 4 * \n)]
.endm

@ Set one display register in the copy that goes out at the next blank.
.macro display reg, value
    ldr r0, =\value
    ldr r1, =io_copy
    strh r0, [r1, #\reg]
.endm

.macro sfx name
    mov r0, #SND_\name
    bl play_cue
.endm

.macro say name
    ldr r0, =M_\name
    bl speak
.endm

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
