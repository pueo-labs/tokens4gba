@ Songs, cues and the sound hardware. The mixer itself is in fast.s.

.text
fn sound_start
    push {r4, lr}
    mov r4, #IO
    mov r0, #0x80               @ sound on
    strh r0, [r4, #0x84]
    ldr r0, =0x0b06             @ channel A and the soft voices, both ears, timer 0
    strh r0, [r4, #0x82]
    ldr r0, =0x2477             @ square voice 2 left, wave voice right, both quiet
    strh r0, [r4, #0x80]
    mov r0, #0x40               @ fill bank 0 of the wave while bank 1 is chosen
    strh r0, [r4, #0x70]
    add r1, r4, #0x90
    ldr r0, =0xefdeac89         @ a sine in thirty-two steps
    str r0, [r1, #0]
    ldr r0, =0xa9dceeff
    str r0, [r1, #4]
    ldr r0, =0x10215386
    str r0, [r1, #8]
    ldr r0, =0x56231100
    str r0, [r1, #12]
    mov r0, #0x80
    strh r0, [r4, #0x70]
    ldr r0, =half
    mov r1, #1
    str r1, [r0]
    ldr r0, =song_rows
    mov r1, #0
    str r1, [r0]
    mvn r0, #0
    gst r0, song
    @ 924 cycles a sample: 304 samples in every frame, with none left over.
    add r0, r4, #0x100
    ldr r1, =0x0080fc64
    str r1, [r0]
    pop {r4, lr}
    bx lr

@ r0 = song number. Does nothing if it is already playing.
fn play_song
    gld r1, song
    cmp r0, r1
    bxeq lr
    gst r0, song
    ldr r1, =d_songs
    add r1, r1, r0, lsl #4
    ldr r2, =song_rows
    ldr r3, [r1]
    str r3, [r2]                @ first row
    str r3, [r2, #4]            @ next row
    ldr r12, [r1, #4]
    add r3, r3, r12
    str r3, [r2, #8]            @ end
    ldr r3, [r1, #8]
    str r3, [r2, #12]           @ frames for even and odd rows
    mov r3, #20
    str r3, [r2, #16]           @ frames to wait
    push {lr}
    bl hush
    pop {lr}
    ldr r2, =voices             @ let the old song fade
    mov r1, #6
    mov r3, #2
1:  str r3, [r2, #24]
    add r2, r2, #32
    subs r1, r1, #1
    bne 1b
    bx lr

@ Play one row when its time comes.
fn song_step
    push {r4-r8, lr}
    bl ambient_step
    bl echo_step
    ldr r4, =song_rows
    ldr r0, [r4, #16]
    subs r0, r0, #1
    str r0, [r4, #16]
    bgt 9f
    ldr r5, [r4, #8]
    cmp r5, #0
    beq 9f
    ldr r5, [r4, #4]
    add r0, r5, #1
    ldr r1, [r4, #8]
    cmp r0, r1
    ldrhs r0, [r4]
    str r0, [r4, #4]
    ldr r0, [r4, #12]
    tst r5, #1
    moveq r0, r0, lsl #24
    moveq r0, r0, lsr #24
    movne r0, r0, lsr #8
    str r0, [r4, #16]
    ldr r6, =d_rows
    add r5, r5, r5, lsl #3
    add r6, r6, r5, lsl #1      @ eighteen bytes a row
    ldr r7, =voices
    mov r8, #6
1:  ldrb r0, [r6], #1
    ldrb r1, [r6], #1
    ldrb r2, [r6], #1
    cmp r0, #1
    blo 2f
    moveq r0, #2
    streq r0, [r7, #24]
    bne 3f
    cmp r8, #2                  @ the tune rests, and so does its echo
    bleq hush
    b 2f
3:  push {r0, r1}
    mov r3, r7
    bl strike
    pop {r0, r1}
    bl spread
2:  add r7, r7, #32
    subs r8, r8, #1
    bne 1b
9:  pop {r4-r8, lr}
    bx lr

@ The sampled voices are in the middle. Two quiet ones of the console's own give
@ the music some width: the keys glint on the left, and the tune comes back late
@ on the right. On one speaker they only add a little air.
@ r0 = note, r1 = instrument, r8 = 6 for the bass down to 1 for the drums.
spread:
    cmp r8, #2
    bne 1f
    ldr r2, =echo
    mov r3, #11                 @ frames until the tune comes back
    stm r2, {r0, r3}
    bx lr
1:  cmp r1, #SND_keys
    bxne lr
    ldr r2, =d_divider
    add r2, r2, r0, lsl #1
    ldrh r2, [r2]
    mov r3, #IO
    ldr r0, =0x3280             @ soft, and gone in a third of a second
    strh r0, [r3, #0x68]
    orr r2, r2, #0x8000
    strh r2, [r3, #0x6c]
    bx lr

echo_step:
    ldr r2, =echo
    ldm r2, {r0, r1}
    cmp r1, #0
    bxeq lr
    subs r1, r1, #1
    str r1, [r2, #4]
    mov r3, #IO
    bne 1f
    ldr r1, =d_divider + 24     @ the wave voice sounds an octave lower
    add r1, r1, r0, lsl #1
    ldrh r1, [r1]
    mov r0, #0x6000             @ a quarter of full level
    strh r0, [r3, #0x72]
    orr r1, r1, #0x8000
    strh r1, [r3, #0x74]
    mov r1, #0
    str r1, [r2, #4]
1:  bx lr

@ Silence the console's own voices.
fn hush
    ldr r2, =echo
    mov r1, #0
    str r1, [r2, #4]
    mov r3, #IO
    strh r1, [r3, #0x72]
    bx lr

@ A cue from far off. r0 = sound, r2 = volume.
fn play_far
    push {r4, lr}
    mov r1, r0
    b cue_voice

@ Start a voice. r0 = note, 0 for its own pitch. r1 = sound, r2 = volume,
@ r3 = voice.
fn strike
    push {r4-r6, lr}
    ldr r4, =d_sounds
    add r4, r4, r1, lsl #4
    ldm r4, {r4-r6, r12}        @ offset, length, loop, step at middle C
    ldr lr, =d_sound_data
    add r4, r4, lr
    str r4, [r3]
    mov r4, #0
    str r4, [r3, #4]
    str r4, [r3, #24]
    mov r5, r5, lsl #12
    str r5, [r3, #12]
    mov r6, r6, lsl #12
    str r6, [r3, #16]
    str r2, [r3, #20]
    cmp r0, #0
    ldrne lr, =d_pitch
    ldrne lr, [lr, r0, lsl #2]
    mulne r0, lr, r12
    movne r12, r0, lsr #12
    str r12, [r3, #8]
    pop {r4-r6, lr}
    bx lr

@ Play a cue over the music. r0 = sound.
fn play_cue
    push {r4, lr}
    mov r1, r0
    mov r2, #76
cue_voice:
    ldr r4, =cue_turn
    ldr r0, [r4]
    eor r0, r0, #1
    str r0, [r4]
    ldr r3, =voices + 6 * 32
    add r3, r3, r0, lsl #5
    mov r0, #0
    bl strike
    pop {r4, lr}
    bx lr

@ The sea bed. ambient_to holds 0 for none, or a sound number plus one.
fn ambient_step
    ldr r1, =ambient_to
    ldr r0, [r1]
    ldr r2, [r1, #4]
    cmp r0, r2
    bxeq lr
    str r0, [r1, #4]
    ldr r3, =voices + 8 * 32
    cmp r0, #0
    moveq r0, #1
    streq r0, [r3, #24]
    bxeq lr
    sub r1, r0, #1
    mov r0, #0
    mov r2, #26
    b strike
.ltorg

.section .ibss, "aw", %nobits
.balign 4
song_rows:  .space 20
cue_turn:   .space 4
echo:       .space 8            @ note, and frames to wait
ambient_to: .space 8
.text
