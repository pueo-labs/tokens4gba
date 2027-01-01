@ Scenes seen from the water: title, briefing, results and the last morning.

.text

@ Show the harbor panorama. r0 = 0 for night.
pan_start:
    push {r4, lr}
    ldr r0, =VRAM
    ldr r1, =d_pan_tiles
    ldr r2, =N_pan_tiles
    bl copy
    ldr r0, =VRAM + 0x8000
    ldr r1, =d_water_tiles
    ldr r2, =N_water_tiles
    bl copy
    ldr r0, =VRAM + 0xb000
    ldr r1, =d_water_map
    mov r2, #0x800
    bl copy
    ldr r0, =VRAM + 0xe800
    ldr r1, =d_pan_near
    mov r2, #0x800
    bl copy
    ldr r0, =VRAM + 0xf000
    ldr r1, =d_pan_far
    mov r2, #0x800
    bl copy
    ldr r0, =pal_source + 32
    ldr r1, =d_pan_pal
    mov r2, #(8 * 32)
    bl copy
    ldr r0, =pal_source + 13 * 32
    ldr r1, =d_water_pal
    mov r2, #16
    bl copy
    mov r0, #0
    bl sky_mix
    display 0x08, 0x1c0c        @ panel and beam
    display 0x0a, 0x1609        @ water
    display 0x0c, 0x1d02        @ town
    display 0x0e, 0x1e03        @ sky
    display 0x10, 0
    display 0x12, 0
    display 0x14, 0
    display 0x16, 4
    display 0x44, 0x00a0        @ first window, every line
    display 0x48, 0x1f3d        @ beam shows haze, panel shows text
    display 0x4a, 0x003e
    display 0x50, 0x3c43
    display 0x52, 0x0c06
    ldr r0, =hd_window
    mov r1, #1
    str r1, [r0]
    ldr r0, =hd_sky
    ldr r1, =sky_now
    str r1, [r0]
    ldr r0, =hd_to
    ldr r1, =0x04000018
    ldr r2, =0xa6600002
    mov r3, #8
    stm r0, {r1-r3}
    mov r0, #SND_lapping + 1
    ldr r1, =ambient_to
    str r0, [r1]
    gset beam, 90
    bl pan_frame
    display 0x00, 0x7f40
    pop {r4, lr}
    bx lr

@ Blend the night sky toward dawn. r0 = 0 to 16.
sky_mix:
    push {r4-r9, lr}
    mov r9, r0
    ldr r4, =d_sky
    ldr r5, =sky_now
    add r6, r4, #320
    mov r7, #160
    ldr r8, =0x7c1f
1:  ldrh r0, [r4], #2
    ldrh r1, [r6], #2
    and r2, r0, r8
    and r3, r1, r8
    rsb r12, r9, #16
    mul r2, r12, r2
    mla r2, r9, r3, r2
    and r2, r8, r2, lsr #4
    and r0, r0, #0x3e0
    and r1, r1, #0x3e0
    mul r0, r12, r0
    mla r0, r9, r1, r0
    mov r0, r0, lsr #4
    and r0, r0, #0x3e0
    orr r0, r0, r2
    strh r0, [r5], #2
    subs r7, r7, #1
    bne 1b
    pop {r4-r9, lr}
    bx lr

@ Turn the beam, move the water and the mirror.
pan_frame:
    push {r4-r8, lr}
    bl panel_step
    gld r0, frame
    bl mirror_rows
    gld r0, frame
    mov r0, r0, lsr #2
    ldr r1, =io_copy
    strh r0, [r1, #0x14]
    gld r0, frame
    tst r0, #1
    gld r0, beam
    addne r0, r0, #1
    and r0, r0, #255
    gst r0, beam
    ldr r1, =d_sine
    add r0, r0, #64
    and r0, r0, #255
    mov r0, r0, lsl #1
    ldrsh r4, [r1, r0]          @ how far sideways the beam points
    ldr r5, =420
    mul r5, r4, r5
    mov r5, r5, asr #8
    bl back_window
    mov r6, #0
1:  subs r1, r6, #30
    rsbmi r1, r1, #0
    mul r2, r1, r1              @ the far end is round
    add r1, r1, r1, lsl #2      @ five pixels out for each line up or down
    cmp r5, #0
    subge r2, r5, r2, asr #4
    addlt r2, r5, r2, asr #4
    movge r0, #204
    addge r0, r0, r1
    addge r1, r2, #204
    rsblt r1, r1, #204
    addlt r0, r2, #204
    cmp r0, #0
    movlt r0, #0
    cmp r1, #240
    movgt r1, #240
    cmp r0, r1
    movge r0, #0
    orrlt r0, r1, r0, lsl #8
    strh r0, [r12], #2
    add r6, r6, #1
    cmp r6, #80
    blo 1b
    mov r0, #0
2:  strh r0, [r12], #2
    add r6, r6, #1
    cmp r6, #162
    blo 2b
    @ The lamp flares as it swings past the viewer.
    gld r0, beam
    sub r0, r0, #40
    cmp r0, #48
    bhs 3f
    mov r0, #188
    mov r1, #14
    ldr r2, =S_glow | 0x04000000
    ldr r3, =T_glow | 0x800
    bl sprite
3:  pop {r4-r8, lr}
    bx lr

@ The ferry and its reflection. r0 = x.
pan_ferry:
    push {r4-r6, lr}
    mov r4, r0
    gld r1, frame
    mov r1, r1, lsl #1
    and r1, r1, #255
    ldr r2, =d_sine
    mov r1, r1, lsl #1
    ldrsh r5, [r2, r1]
    mov r5, r5, asr #7
    add r1, r5, #60
    mov r0, r4
    ldr r2, =S_side
    ldr r3, =T_side | 0x800
    bl sprite
    rsb r1, r5, #87
    mov r0, r4
    ldr r2, =S_side | 0x04002000
    ldr r3, =(T_side & 0x3ff) | 0x5800
    bl sprite
    @ Three puffs of smoke in turn.
    mov r6, #0
1:  gld r0, frame
    add r0, r0, r6, lsl #4
    and r0, r0, #63
    add r1, r0, r0, lsr #1
    sub r0, r4, r1, lsr #1
    add r0, r0, #19
    rsb r1, r1, #56
    add r1, r1, r5
    mov r2, r1, lsl #0
    gld r3, frame
    add r3, r3, r6, lsl #4
    and r3, r3, #48
    mov r3, r3, lsr #4
    ldr r12, =T_puff | 0x800
    add r3, r3, r12
    ldr r2, =S_puff
    bl sprite
    add r6, r6, #1
    cmp r6, #4
    blo 1b
    pop {r4-r6, lr}
    bx lr

@ Title: the sign drops in, the ferry crosses, START opens the menu.
title_start:
    push {lr}
    bl pan_start
    mov r0, #0
    bl play_song
    pop {lr}
    bx lr

title_step:
    push {r4-r6, lr}
    gld r0, timer
    add r0, r0, #1
    gst r0, timer
    rsbs r4, r0, #30
    movmi r4, #0
    mul r5, r4, r4
    mov r5, r5, asr #4
    rsb r5, r5, #8
    mov r4, #0
1:  add r0, r4, r4, lsl #6      @ three boards, 64 wide
    sub r0, r0, r4
    add r0, r0, #18
    mov r1, r5
    ldr r2, =S_title
    ldr r3, =T_title
    add r3, r3, r4, lsl #5
    bl sprite
    add r4, r4, #1
    cmp r4, #3
    blo 1b
    mov r4, #0
2:  mov r0, r4, lsl #5
    add r0, r0, #20
    add r1, r5, #38
    ldr r2, =S_subtitle
    ldr r3, =T_subtitle
    add r3, r3, r4, lsl #3
    bl sprite
    add r4, r4, #1
    cmp r4, #3
    blo 2b
    gld r0, timer
    mov r0, r0, lsr #2
    ldr r1, =340
    bl divide
    sub r0, r1, #70
    bl pan_ferry

    gld r0, page
    cmp r0, #0
    bne 3f
    gld r0, frame
    tst r0, #32
    bne 9f
    mov r4, #0
4:  mov r0, r4, lsl #5
    add r0, r0, #90
    mov r1, #124
    ldr r2, =S_press
    ldr r3, =T_press
    add r3, r3, r4, lsl #3
    bl sprite
    add r4, r4, #1
    cmp r4, #2
    blo 4b
    b 9f
3:  mov r0, #2
    bl panel_sprites
9:  bl pan_frame
    gld r0, fade_dir
    cmp r0, #0
    bne 8f
    bl title_keys
8:  pop {r4-r6, lr}
    bx lr

title_keys:
    push {r4, lr}
    gld r4, new
    gld r0, page
    cmp r0, #1
    beq 2f
    bhi 5f
    tst r4, #KEY_START | KEY_A
    beq 9f
    sfx yes
    mov r0, #40
    bl panel_to
    gset page, 1
    gld r0, sv_night
    ldr r1, =NIGHTS - 1
    cmp r0, r1
    movhi r0, r1
    gst r0, night_no
    gld r0, damaged
    cmp r0, #0
    beq 1f
    mov r0, #0
    gst r0, damaged
    gset page, 3
    gset row, 3
    say DAMAGED
    b 9f
1:  bl title_menu
    b 9f

2:  tst r4, #KEY_B              @ the main menu
    beq 3f
    sfx no
    bl hide_panel
    mov r0, #0
    gst r0, page
    b 9f
3:  gld r0, sv_carried
    cmp r0, #0
    moveq r0, #1
    movne r0, #3
    bl move_row
    gld r0, row
    cmp r0, #0
    bne 4f
    mov r1, #0                  @ choose an open night with left and right
    tst r4, #KEY_RIGHT
    movne r1, #1
    tst r4, #KEY_LEFT
    mvnne r1, #0
    cmp r1, #0
    beq 4f
    gld r0, night_no
    adds r0, r0, r1
    bmi 4f
    gld r1, sv_night
    cmp r0, r1
    bhi 4f
    cmp r0, #NIGHTS
    bhs 4f
    gst r0, night_no
    sfx tick
    bl title_menu
    b 9f
4:  tst r4, #KEY_A | KEY_START
    beq 9f
    gld r0, row
    cmp r0, #1
    beq 6f
    bhi 7f
    mov r0, #0
    gst r0, open
    b begin
6:  gset page, 2
    gset row, 1
    say OVER
    gset t_speed, 255
    b 9f
7:  gld r0, sv_done
    cmp r0, #0
    beq 71f
    mov r0, #1
    gst r0, open
    gld r0, sv_open
    add r0, r0, #NIGHTS
    gst r0, night_no
begin:
    sfx yes
    mov r0, #SC_BRIEF
    bl go_scene
    b 9f
71: sfx no
    b 9f

5:  cmp r0, #3
    beq 52f
    mov r0, #3                  @ start over? row 1 is no, row 2 is yes
    bl move_row
    gld r0, row
    cmp r0, #0
    moveq r0, #1
    gst r0, row
    tst r4, #KEY_B
    bne 51f
    tst r4, #KEY_A | KEY_START
    beq 9f
    gld r0, row
    cmp r0, #2
    bne 51f
    bl save_clear
    mov r0, #0
    gst r0, night_no
51: sfx yes
    mov r0, #0
    gst r0, row
    gset page, 1
    bl title_menu
    b 9f
52: tst r4, #KEY_A | KEY_START
    bne 51b
9:  pop {r4, lr}
    bx lr

title_menu:
    push {lr}
    gld r0, sv_carried
    cmp r0, #0
    bne 1f
    ldr r0, =M_MENU_NEW
    b 3f
1:  gld r0, night_no
    bl night_at
    ldr r1, =1444
    ldrh r1, [r0, r1]
    setarg 0, r1
    gld r0, sv_open
    add r0, r0, #1
    setarg 2, r0
    gld r0, sv_best
    setarg 3, r0
    gld r0, sv_done
    cmp r0, #0
    ldreq r0, =M_OPEN_SHUT
    ldrne r0, =M_OPEN_MENU
    setarg 1, r0
    ldr r0, =M_MENU
3:  bl speak
    gset t_speed, 255
    pop {lr}
    bx lr

@ r0 = night number. Returns its table.
fn night_at
    ldr r1, =NIGHT_SIZE
    ldr r2, =d_nights
    mla r0, r1, r0, r2
    bx lr

@ Move g_row up or down among r0 rows.
fn move_row
    push {r4, lr}
    mov r4, r0
    gld r1, new
    gld r0, row
    tst r1, #KEY_DOWN
    addne r0, r0, #1
    tst r1, #KEY_UP
    subne r0, r0, #1
    cmp r0, r4
    bhs 1f
    gld r1, row
    cmp r0, r1
    beq 1f
    gst r0, row
    sfx tick
1:  pop {r4, lr}
    bx lr
.ltorg

@ Briefing: the night's name, then Wren's pages.
brief_start:
    push {lr}
    bl pan_start
    mov r0, #40
    bl panel_to
    gld r0, night_no
    bl night_at
    gst r0, night
    ldr r1, =1444
    ldrh r1, [r0, r1]
    setarg 0, r1
    gld r0, open
    cmp r0, #0
    gld r1, night_no
    add r1, r1, #1
    subne r1, r1, #NIGHTS
    setarg 1, r1
    ldreq r0, =M_NIGHT
    ldrne r0, =M_SHIFT
    bl speak
    mov r0, #0
    bl play_song
    pop {lr}
    bx lr

brief_step:
    push {r4, lr}
    mov r0, #1
    bl panel_sprites
    gld r0, timer
    add r0, r0, #1
    gst r0, timer
    mov r0, r0, lsr #2
    sub r0, r0, #70
    cmp r0, #240
    bllt pan_ferry
    bl pan_frame
    gld r0, fade_dir
    cmp r0, #0
    bne 9f
    gld r4, new
    tst r4, #KEY_START
    bne 2f
    bl answered
    cmp r0, #0
    beq 9f
    gld r1, page
    gld r2, night
    ldr r3, =1448
    ldrh r0, [r2, r3]
    cmp r1, r0
    bhs 2f
    sub r3, r3, #2
    ldrh r0, [r2, r3]
    add r0, r0, r1
    add r1, r1, #1
    gst r1, page
    gset face, 1
    bl speak
    sfx tick
    b 9f
2:  sfx yes
    mov r0, #SC_PLAY
    bl go_scene
9:  pop {r4, lr}
    bx lr

@ Returns r0 = 1 when A or B was pressed on a finished message. Pressed
@ early, it finishes the message instead.
fn answered
    gld r0, new
    tst r0, #KEY_A | KEY_B
    moveq r0, #0
    bxeq lr
    gld r0, t_done
    cmp r0, #0
    bxne lr
    push {lr}
    bl hurry_text
    mov r0, #0
    pop {lr}
    bx lr
.ltorg

@ Results: count the points, keep the best card, and save.
result_start:
    push {r4, r5, lr}
    bl pan_start
    mov r0, #40
    bl panel_to
    gld r4, night
    ldr r0, =1441
    add r4, r4, r0
    gld r1, points
    mov r5, #0
    mov r2, #3
1:  ldrb r0, [r4], #1
    cmp r1, r0
    addhs r5, r5, #1
    subs r2, r2, #1
    bne 1b
    gst r5, leg                 @ stars earned tonight
    gld r0, sv_carried
    gld r1, landed
    add r0, r0, r1
    gst r0, sv_carried
    gld r4, night
    ldr r1, =1450
    ldrh r1, [r4, r1]
    gld r0, open
    cmp r0, #0
    beq 3f
    gld r0, sv_open             @ an open-water shift
    add r0, r0, #1
    cmp r0, #SHIFTS
    moveq r0, #0
    gst r0, sv_open
    gld r0, points
    gld r2, sv_best
    cmp r0, r2
    bls 4f
    gst r0, sv_best
    ldr r1, =M_RECORD
    b 5f
3:  cmp r5, #0
    beq 4f
    gld r0, night_no
    add r2, r11, #g_sv_stars & 0xff
    add r2, r2, #g_sv_stars & 0xff00
    ldr r3, [r2, r0, lsl #2]
    cmp r5, r3
    strhi r5, [r2, r0, lsl #2]
    gld r2, sv_night
    cmp r0, r2
    addeq r2, r2, #1
    streq r2, [r11, #g_sv_night]
    cmp r2, #NIGHTS
    movhs r2, #1
    strhs r2, [r11, #g_sv_done]
4:  cmp r5, #0
    bne 5f
    ldr r1, =1452
    ldrh r1, [r4, r1]
5:  setarg 3, r1
    gld r0, landed
    setarg 0, r0
    gld r0, nreq
    setarg 1, r0
    gld r0, points
    setarg 2, r0
    cmp r5, #0
    movne r0, #5
    moveq r0, #4
    gst r0, face
    say CARD
    bl save_store
    mov r0, #0
    bl play_song
    pop {r4, r5, lr}
    bx lr

result_step:
    push {r4-r6, lr}
    mov r0, #1
    bl panel_sprites
    gld r0, timer
    add r0, r0, #1
    gst r0, timer
    gld r5, leg
    mov r4, #0
1:  mov r6, r4, lsl #4
    add r6, r6, r4, lsl #3
    add r0, r4, r4, lsl #1
    mov r0, r0, lsl #3
    add r0, r0, #24
    gld r1, timer
    subs r1, r1, r0             @ each star lands in turn
    cmp r4, r5
    bhs 2f
    cmp r1, #0
    bne 2f
    push {r1}
    sfx starlit
    pop {r1}
2:  cmp r4, r5
    movhs r1, #0
    cmp r1, #0
    movlt r1, #0
    ldr r3, =T_star
    movgt r0, #1
    movle r0, #0
    add r3, r3, r0, lsl #2
    cmp r1, #8
    rsbs r1, r1, #8
    movmi r1, #0
    cmp r0, #0
    moveq r1, #0
    rsb r1, r1, #20
    add r0, r6, #88
    ldr r2, =S_star
    bl sprite
    add r4, r4, #1
    cmp r4, #3
    blo 1b
    bl pan_frame
    gld r0, fade_dir
    cmp r0, #0
    bne 9f
    bl answered
    cmp r0, #0
    beq 9f
    sfx yes
    gld r0, open
    cmp r0, #0
    movne r0, #SC_TITLE
    bne 8f
    gld r5, leg
    cmp r5, #0
    moveq r0, #SC_PLAY          @ not enough: the same night again
    beq 8f
    gld r0, night_no
    add r0, r0, #1
    cmp r0, #NIGHTS
    movhs r0, #SC_ENDING
    bhs 8f
    gst r0, night_no
    mov r0, #SC_BRIEF
8:  bl go_scene
9:  pop {r4-r6, lr}
    bx lr

@ The last morning: the sky turns while Wren signs off.
ending_start:
    push {lr}
    bl pan_start
    mov r0, #4
    bl play_song
    mov r0, #40
    bl panel_to
    gset face, 1
    bl ending_page
    pop {lr}
    bx lr

ending_page:
    push {r4, lr}
    mov r1, #0
    add r2, r11, #g_sv_stars & 0xff
    add r2, r2, #g_sv_stars & 0xff00
    mov r3, #8
1:  ldr r0, [r2], #4
    add r1, r1, r0
    subs r3, r3, #1
    bne 1b
    setarg 1, r1
    gld r4, page
    ldr r0, =M_GOLD
    cmp r1, #22
    addlo r0, r0, #1
    cmp r1, #14
    addlo r0, r0, #1
    ldr r2, =ending_lines
    ldr r1, [r2, r4, lsl #2]
    cmp r1, #0
    movne r0, r1
    cmp r4, #3
    movhs r1, #5
    movlo r1, #1
    cmp r4, #4
    moveq r1, #0
    gst r1, face
    bl speak
    pop {r4, lr}
    bx lr

.equ END_PAGES, 7
ending_lines:
    .word M_END1, M_END2, M_END3, 0, M_CREDIT, M_CREDIT1, M_CREDIT2

ending_step:
    push {r4, r5, lr}
    mov r0, #1
    bl panel_sprites
    gld r0, timer
    add r0, r0, #1
    gst r0, timer
    mov r4, r0, lsr #6          @ dawn takes about seventeen seconds
    cmp r4, #16
    movhi r4, #16
    tst r0, #63
    bne 1f
    mov r0, r4
    bl sky_mix
1:  mov r5, #0                  @ gulls come out with the light
2:  cmp r4, #8
    blo 3f
    gld r0, timer
    add r0, r0, r0, lsr #2
    add r1, r5, r5, lsl #1
    add r0, r0, r1, lsl #5
    mov r0, r0, lsr #1
    ldr r1, =300
    bl divide
    push {r1}
    sub r0, r1, #30
    ldr r2, =d_sine
    and r1, r1, #127
    mov r1, r1, lsl #2
    ldrsh r1, [r2, r1]
    add r2, r5, r5, lsl #3
    add r1, r2, r1, asr #5
    add r1, r1, #30
    pop {r3}
    add r3, r3, r5, lsl #2
    and r3, r3, #24
    ldr r2, =T_gull | 0x400
    add r3, r2, r3, lsr #2
    ldr r2, =S_gull
    bl sprite
    add r5, r5, #1
    cmp r5, #4
    blo 2b
3:  gld r0, timer
    mov r0, r0, lsr #2
    ldr r1, =340
    bl divide
    sub r0, r1, #70
    bl pan_ferry
    bl pan_frame
    gld r0, fade_dir
    cmp r0, #0
    bne 9f
    bl answered
    cmp r0, #0
    beq 9f
    sfx tick
    gld r0, page
    add r0, r0, #1
    gst r0, page
    cmp r0, #END_PAGES
    bhs 4f
    bl ending_page
    b 9f
4:  mov r0, #SC_TITLE
    bl go_scene
9:  pop {r4, r5, lr}
    bx lr
.ltorg

.section .ewram, "aw", %nobits
.balign 4
sky_now:    .space 324
.text
