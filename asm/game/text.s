@ The radio panel: messages with blanks to fill, word wrap and typed letters.

.text

@ Clear the panel and start a message. r0 = message. Arguments are in g_arg.
fn speak
    push {r4-r8, lr}
    mov r4, r0
    bl blank_text
    ldr r6, =words_buf
    mov r1, r6
    mov r7, #1                  @ a sentence is starting
    mov r0, r4
    bl expand
    b 4f
.global speak_buffer
speak_buffer:                   @ show words_buf, which ends at r1
    push {r4-r8, lr}
    push {r1}
    bl blank_text
    pop {r1}
    ldr r6, =words_buf
4:  mov r0, #0
    strb r0, [r1]
    gst r6, t_ptr
    gld r0, face
    cmp r0, #0
    moveq r0, #10
    movne r0, #45
    gst r0, t_left
    gst r0, t_x
    rsb r5, r0, #234            @ room on a line
    mov r0, #5
    gst r0, t_y
    mov r0, #4
    gst r0, t_color
    mov r0, #0
    gst r0, t_done
    mov r0, #1
    gst r0, t_speed
    @ Turn the last space before an overflow into a new line.
    ldr r8, =d_font
    mov r0, #0                  @ width so far
    mov r1, #0                  @ last space
    mov r2, #0                  @ width up to it
1:  ldrb r3, [r6], #1
    cmp r3, #0
    beq 3f
    cmp r3, #10
    moveq r0, #0
    moveq r1, #0
    beq 1b
    cmp r3, #32
    blo 1b
    sub r12, r3, #32
    add r12, r12, r12, lsl #1
    add r12, r8, r12, lsl #2
    ldrb r12, [r12, #9]
    add r0, r0, r12
    cmp r3, #32
    subeq r1, r6, #1
    moveq r2, r0
    beq 1b
    cmp r0, r5
    ble 1b
    cmp r1, #0
    beq 1b
    mov r3, #10
    strb r3, [r1]
    sub r0, r0, r2
    mov r1, #0
    b 1b
3:  pop {r4-r8, lr}
    bx lr

@ Wipe the panel back to its frame.
fn blank_text
    push {lr}
    ldr r0, =panel_tiles
    ldr r1, =d_panel
    gld r2, face
    cmp r2, #0
    ldreq r2, =4800
    addeq r1, r1, r2
    ldr r2, =4800
    bl copy
    mov r0, #0                  @ nothing to scroll unless a list says so
    gst r0, list_n
    mov r0, #1
    gst r0, t_dirty
    gst r0, t_done
    pop {lr}
    bx lr

@ Copy message r0 to r1, filling in blanks. r7 tracks sentence starts.
@ Returns r1 at the end.
expand:
    push {r4, r5, lr}
    ldr r2, =d_text_at
    ldr r2, [r2, r0, lsl #2]
    ldr r4, =d_text
    add r4, r4, r2
1:  ldrb r0, [r4], #1
    cmp r0, #0
    beq 9f
    cmp r0, #0x20
    bhs 2f
    cmp r0, #0x10
    andhs r2, r0, #3            @ r2 = which argument, r0 = what it is
    andhs r0, r0, #0x0c
    bhs 13f
    cmp r0, #3                  @ 1 and 2 color the words, 10 is a new line
    blo 11f
    cmp r0, #10
    beq 11f
    cmp r0, #7                  @ 3 to 6: messages 4 to 7
    addlo r2, r0, #1
    movlo r0, #0x0c
    blo 13f
    sub r2, r0, #3              @ 7, 8, 9 and 11: times 4 to 7
    cmp r2, #8
    moveq r2, #7
    mov r0, #4
    b 13f
11: strb r0, [r1], #1
    b 1b
13: add r2, r11, r2, lsl #2
    ldr r5, [r2, #g_arg]
    add pc, pc, r0, lsl #1
    nop
    mov r0, r5                  @ 0x10: a place, which is message 0 to 6
    b 3f
    bl put_time                 @ 0x14
    b 1b
    bl put_number               @ 0x18
    b 1b
    mov r0, r5                  @ 0x1c: another message
    b 3f
3:  bl expand
    b 1b
2:  cmp r0, #'a'                @ places start with a small letter
    blo 4f
    cmp r0, #'z'
    bhi 4f
    cmp r7, #0
    subne r0, r0, #32
4:  strb r0, [r1], #1
    cmp r0, #'.'
    cmpne r0, #'?'
    moveq r7, #1
    cmpne r0, #' '
    movne r7, #0
    b 1b
9:  pop {r4, r5, lr}
    bx lr

@ Write r5 as a decimal number at r1.
put_number:
    push {r4, lr}
    mov r4, r1
    mov r0, r5
    mov r1, #100
    bl divide
    cmp r0, #0
    addne r0, r0, #'0'
    strbne r0, [r4], #1
    mov r7, r0
    mov r0, r1
    mov r1, #10
    bl divide
    orrs r7, r7, r0
    addne r0, r0, #'0'
    strbne r0, [r4], #1
    add r1, r1, #'0'
    strb r1, [r4], #1
    mov r1, r4
    mov r7, #0
    pop {r4, lr}
    bx lr

@ Write r5, minutes after eight in the evening, as a clock time at r1.
put_time:
    push {r4, r6, lr}
    mov r4, r1
    mov r0, r5
    mov r1, #60
    bl divide
    mov r6, r1
    add r0, r0, #20
    cmp r0, #24
    subhs r0, r0, #24
    bl 1f
    mov r0, #':'
    strb r0, [r4], #1
    mov r0, r6
    bl 1f
    mov r1, r4
    mov r7, #0
    pop {r4, r6, lr}
    bx lr
1:  push {lr}
    mov r1, #10
    bl divide
    add r0, r0, #'0'
    strb r0, [r4], #1
    add r1, r1, #'0'
    strb r1, [r4], #1
    pop {lr}
    bx lr

@ Type the next letters. Pressing A or B fills the panel at once.
fn text_step
    push {r4-r6, lr}
    gld r0, t_done
    cmp r0, #0
    bne 7f
    gld r5, t_speed
    gld r4, t_ptr
1:  ldrb r0, [r4], #1
    cmp r0, #0
    beq 8f
    cmp r0, #3
    bhs 2f
    cmp r0, #1
    moveq r0, #5
    movne r0, #4
    gst r0, t_color
    b 1b
2:  cmp r0, #10
    bne 3f
    gld r0, t_left
    gst r0, t_x
    gld r0, t_y
    add r0, r0, #11
    gst r0, t_y
    b 1b
3:  bl letter
    mov r0, #1
    gst r0, t_dirty
    subs r5, r5, #1
    bne 1b
    b 9f
8:  mov r0, #1
    gst r0, t_done
    gst r0, t_dirty
    sub r4, r4, #1
9:  gst r4, t_ptr
7:  pop {r4-r6, lr}
    bx lr

fn hurry_text
    mov r0, #255
    gst r0, t_speed
    bx lr
.ltorg
