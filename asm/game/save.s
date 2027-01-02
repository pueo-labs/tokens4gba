@ The watch log in cartridge RAM: two copies, written in turn.
@ Each copy is a mark, 49 words, and a check word written last. If the power
@ goes during a save, the older copy is still whole. Older logs have other marks
@ and fewer words: 48 from before anybody in open water remembered a trip, and 37
@ from before the screen setting and the town windows. They are read too, and
@ what they lack starts at zero.

.equ SAVE_MARK, 0x4e464433      @ "NFD3"
.equ SAVE_WORDS, 49
.equ PLAIN_WORDS, 48
.equ OLD_WORDS, 37
.equ EXTRA_MOST, 16             @ windows lit for people carried in open water
.equ SRAM, 0x0e000000

.text
@ r0 = save buffer, r2 = words with the mark. Returns the check word in r0.
save_sum:
    ldr r1, =0x1931
1:  ldr r3, [r0], #4
    add r1, r3, r1, ror #27
    subs r2, r2, #1
    bne 1b
    mov r0, r1
    bx lr

@ Read copy r0 into save_buf. Returns r0 = 1 if whole, 0 if not, 2 if never
@ used, and r1 = its words. Only memory that is all ones or all zeros was never
@ used. A copy that has lost its mark is a damaged one.
save_read:
    push {r4, lr}
    mov r1, #SRAM
    add r1, r1, r0, lsl #8
    ldr r0, =save_buf
    mov r2, #(SAVE_WORDS * 4 + 8)
    bl copy_bytes
    ldr r0, =save_buf
    ldr r1, [r0]
    mov r4, #SAVE_WORDS
    ldr r2, =SAVE_MARK
    subs r2, r2, r1             @ how many versions ago
    beq 2f
    cmp r2, #1
    moveq r4, #PLAIN_WORDS
    beq 2f
    cmp r2, #2
    bne 3f
    mov r4, #OLD_WORDS
2:  add r2, r4, #1
    bl save_sum
    ldr r1, =save_buf + 4
    ldr r1, [r1, r4, lsl #2]
    cmp r0, r1
    moveq r0, #1
    movne r0, #0
1:  mov r1, r4
    pop {r4, lr}
    bx lr
3:  cmp r1, #0
    cmnne r1, #1
    movne r0, #0
    bne 1b
    mov r2, #SAVE_WORDS + 2
4:  ldr r3, [r0], #4
    cmp r3, r1
    movne r0, #0
    bne 1b
    subs r2, r2, #1
    bne 4b
    mov r0, #2
    b 1b

fn save_load
    push {r4-r8, lr}
    mov r5, #0                  @ newest turn seen
    mov r6, #0                  @ copies that were damaged
    mov r4, #0
1:  mov r0, r4
    bl save_read
    mov r3, r1
    cmp r0, #0
    addeq r6, r6, #1
    cmp r0, #1
    bne 2f
    ldr r1, =save_buf + 4
    ldr r0, [r1]
    cmp r0, r5
    blo 2f
    mov r5, r0
    mov r7, r3
    mov r3, #0
    gst r3, sv_screen
    gst r3, sv_flash
    gst r3, sv_extra
    gst r3, sv_past
    add r0, r11, #(g_sv_lit & 0xff)
    add r0, r0, #(g_sv_lit & 0xff00)
    mov r2, #8
3:  str r3, [r0], #4
    subs r2, r2, #1
    bne 3b
    add r0, r11, #(g_sv_turn & 0xff)
    add r0, r0, #(g_sv_turn & 0xff00)
    mov r2, r7, lsl #2
    bl copy_bytes
    cmp r7, #OLD_WORDS          @ an old log knows how many, but not who
    bne 2f
    gld r0, sv_carried
    cmp r0, #EXTRA_MOST
    movhi r0, #EXTRA_MOST
    gst r0, sv_extra
2:  add r4, r4, #1
    cmp r4, #2
    blo 1b
    cmp r6, #0                  @ 1 if nothing could be read, 2 if the other copy
    movne r6, #1                @ could
    cmpne r5, #0
    movne r6, #2
    gst r6, damaged
    pop {r4-r8, lr}
    bx lr

fn save_store
    push {r4, lr}
    gld r0, sv_turn
    add r0, r0, #1
    gst r0, sv_turn
    and r4, r0, #1
    ldr r0, =save_buf
    ldr r1, =SAVE_MARK
    str r1, [r0], #4
    add r1, r11, #(g_sv_turn & 0xff)
    add r1, r1, #(g_sv_turn & 0xff00)
    mov r2, #(SAVE_WORDS * 4)
    bl copy_bytes
    ldr r0, =save_buf
    mov r2, #(SAVE_WORDS + 1)
    bl save_sum
    ldr r1, =save_buf
    str r0, [r1, #(SAVE_WORDS * 4 + 4)]
    mov r0, #SRAM
    add r0, r0, r4, lsl #8
    mov r2, #(SAVE_WORDS * 4 + 8)
    bl copy_bytes
    pop {r4, lr}
    bx lr

@ Forget everything but the settings, and start from the first night.
fn save_clear
    push {r4, r5, lr}
    gld r4, sv_screen
    gld r5, sv_flash
    gld r2, sv_turn
    add r0, r11, #(g_sv_turn & 0xff)
    add r0, r0, #(g_sv_turn & 0xff00)
    mov r1, #SAVE_WORDS
    mov r3, #0
1:  str r3, [r0], #4
    subs r1, r1, #1
    bne 1b
    gst r2, sv_turn
    gst r4, sv_screen
    gst r5, sv_flash
    bl save_store
    pop {r4, r5, lr}
    bx lr
.ltorg
