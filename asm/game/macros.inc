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
.equ FRAMES, 20                 @ frames in one harbor minute

@ Reasons, causes and verdicts, as in src/game/rules.rs.
.equ CLEAR, 0
.equ TIDE, 1
.equ FOG, 2
.equ TAKEN, 3
.equ RESERVED, 4
.equ HERE, 5
.equ GO, 0
.equ DIVERT, 1
.equ HOLD, 2
.equ REFUSE, 3
.equ EAST, 2
.equ SPRING, 3
.equ LAMP, 1
.equ RAIN, 2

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

.macro gset field, value
    mov r12, #\value
    str r12, [r11, #g_\field]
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
