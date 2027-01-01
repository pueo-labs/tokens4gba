@ The watch log in cartridge RAM: two copies, written in turn.
@ Each copy is a mark, 37 words, and a check word written last. If the power
@ goes during a save, the older copy is still whole.

.equ SAVE_WORDS, 37
.equ SRAM, 0x0e000000

.text
@ r0 = save buffer. Returns the check word in r0.
save_sum:
    ldr r1, =0x1931
    mov r2, #(SAVE_WORDS + 1)
1:  ldr r3, [r0], #4
    add r1, r3, r1, ror #27
    subs r2, r2, #1
    bne 1b
    mov r0, r1
    bx lr

@ Read copy r0 into save_buf. Returns 1 if whole, 0 if not, 2 if never used.
save_read:
    push {lr}
    mov r1, #SRAM
    add r1, r1, r0, lsl #8
    ldr r0, =save_buf
    mov r2, #(SAVE_WORDS * 4 + 8)
    bl copy_bytes
    ldr r0, =save_buf
    ldr r1, [r0]
    ldr r2, =0x4e464431
    cmp r1, r2
    movne r0, #2
    bne 1f
    bl save_sum
    ldr r1, =save_buf
    ldr r1, [r1, #(SAVE_WORDS * 4 + 4)]
    cmp r0, r1
    moveq r0, #1
    movne r0, #0
1:  pop {lr}
    bx lr

fn save_load
    push {r4-r6, lr}
    mov r5, #0                  @ newest turn seen
    mov r6, #0                  @ copies that were damaged
    mov r4, #0
1:  mov r0, r4
    bl save_read
    cmp r0, #0
    addeq r6, r6, #1
    cmp r0, #1
    bne 2f
    ldr r1, =save_buf + 4
    ldr r0, [r1]
    cmp r0, r5
    blo 2f
    mov r5, r0
    add r0, r11, #(g_sv_turn & 0xff)
    add r0, r0, #(g_sv_turn & 0xff00)
    mov r2, #(SAVE_WORDS * 4)
    bl copy_bytes
2:  add r4, r4, #1
    cmp r4, #2
    blo 1b
    cmp r5, #0
    moveq r0, r6
    movne r0, #0
    gst r0, damaged
    pop {r4-r6, lr}
    bx lr

fn save_store
    push {r4, lr}
    gld r0, sv_turn
    add r0, r0, #1
    gst r0, sv_turn
    and r4, r0, #1
    ldr r0, =save_buf
    ldr r1, =0x4e464431
    str r1, [r0], #4
    add r1, r11, #(g_sv_turn & 0xff)
    add r1, r1, #(g_sv_turn & 0xff00)
    mov r2, #(SAVE_WORDS * 4)
    bl copy_bytes
    ldr r0, =save_buf
    bl save_sum
    ldr r1, =save_buf
    str r0, [r1, #(SAVE_WORDS * 4 + 4)]
    mov r0, #SRAM
    add r0, r0, r4, lsl #8
    mov r2, #(SAVE_WORDS * 4 + 8)
    bl copy_bytes
    pop {r4, lr}
    bx lr

@ Forget everything and start from the first night.
fn save_clear
    push {lr}
    gld r2, sv_turn
    add r0, r11, #(g_sv_turn & 0xff)
    add r0, r0, #(g_sv_turn & 0xff00)
    mov r1, #SAVE_WORDS
    mov r3, #0
1:  str r3, [r0], #4
    subs r1, r1, #1
    bne 1b
    gst r2, sv_turn
    bl save_store
    pop {lr}
    bx lr
.ltorg
