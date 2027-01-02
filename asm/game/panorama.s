@ Scenes seen from the water: title, briefing, results and the last morning.

.text

@ Show the harbor panorama. r0 = 0 for night.
pan_start:
    push {r4, lr}
    ldr r0, =VRAM + 0xb000
    ldr r1, =d_water_map
    mov r2, #0x800
    bl copy
    bl breathe
    ldr r0, =VRAM + 0xe800
    ldr r1, =d_pan_near
    mov r2, #0x800
    bl copy
    bl breathe
    ldr r0, =VRAM + 0xf000
    ldr r1, =d_pan_far
    gld r2, weather
    cmp r2, #0
    ldrne r1, =d_pan_far_gray
    mov r2, #0x800
    bl copy
    bl breathe
    mov r0, #0                  @ put the lights on for everyone who got home
    gst r0, windows
    bl count_home
    gst r0, windows_to
1:  bl next_window
    cmp r0, #0
    bne 1b
    gld r0, dark
    cmp r0, #0
    ldrne r0, =WINDOWS
    blne change_tiles
    bl pan_colors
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

pan_colors:
    push {r4, lr}
    gld r4, weather
    ldr r1, =d_pan_pal
    for_screen r1, 3 * 256
    add r1, r1, r4, lsl #8
    ldr r0, =pal_source + 32
    mov r2, #(8 * 32)
    bl copy
    ldr r0, =pal_source + 13 * 32
    ldr r1, =d_water_pal
    for_screen r1, 32
    mov r2, #32
    bl copy
    mov r0, #0
    bl sky_mix
    pop {r4, lr}
    bx lr

@ How many people have been brought ashore, as windows. Returns r0.
count_home:
    add r1, r11, #g_sv_lit & 0xff
    add r1, r1, #g_sv_lit & 0xff00
    gld r0, sv_extra
    mov r2, #8
1:  ldr r3, [r1], #4
2:  movs r3, r3, lsr #1
    adc r0, r0, #0
    bne 2b
    subs r2, r2, #1
    bne 1b
    ldr r1, =WINDOWS
    cmp r0, r1
    movhi r0, r1
    bx lr

@ Light the next window if somebody is home who was not. Returns r0 = 1 if so.
next_window:
    gld r0, fade_dir            @ the next scene's tiles may be in already
    cmp r0, #0
    movmi r0, #0
    bxmi lr
    gld r0, windows
    gld r1, windows_to
    cmp r0, r1
    movhs r0, #0
    bxhs lr
    add r1, r0, #1
    gst r1, windows
    push {lr}
    bl change_tiles
    mov r0, #1
    pop {lr}
    bx lr

@ Make one set of changes to the town's tiles. r0 = set.
change_tiles:
    push {r4, lr}
    ldr r1, =d_window_at
    add r1, r1, r0, lsl #1
    ldrh r2, [r1]
    ldrh r3, [r1, #2]
    sub r3, r3, r2
    ldr r1, =d_window_ops
    add r2, r2, r2, lsl #1
    add r1, r1, r2, lsl #1
1:  ldrh r0, [r1], #2
    mov r0, r0, lsl #1
    add r0, r0, #VRAM
    ldrh r2, [r1], #2
    ldrh r4, [r0]
    bic r4, r4, r2
    ldrh r2, [r1], #2
    orr r4, r4, r2
    strh r4, [r0]
    subs r3, r3, #1
    bne 1b
    pop {r4, lr}
    bx lr

@ Blend the night sky toward dawn. r0 = 0 to 16.
sky_mix:
    push {r4-r9, lr}
    mov r9, r0
    ldr r4, =d_sky
    for_screen r4, 4 * 320
    ldr r5, =sky_now
    add r6, r4, #960
    gld r0, weather
    add r0, r0, r0, lsl #2
    add r4, r4, r0, lsl #6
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
    gld r0, weather
    cmp r0, #2
    moveq r0, #108              @ it rains as far down as the panel
    bleq rain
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
    ldrsh r5, [r1, r0]          @ how far sideways the beam points
    bl back_window
    mov r6, #0
    gld r0, dark
    cmp r0, #0
    movne r5, #0
    movs r0, r5
    rsbmi r0, r0, #0            @ it is faint when it points at you or away
    add r0, r0, r0, lsl #1
    add r0, r0, #64
    mov r0, r0, lsr #7          @ 0 to 6 sixteenths
    rsb r1, r0, #18
    cmp r1, #16
    movhi r1, #16
    orr r0, r0, r1, lsl #8
    ldr r1, =io_copy
    strh r0, [r1, #0x52]
    cmp r0, #0x1000
    bhi 1f
    tst r0, #15
    moveq r5, #0
1:  subs r1, r6, #30
    rsbmi r1, r1, #0
    add r1, r1, r1, lsl #2      @ five pixels out for each line up or down
    cmp r5, #0
    mov r0, #0
    beq 11f
    rsblt r1, r1, #204
    movlt r0, #0
    addgt r0, r1, #204
    movgt r1, #240
    cmp r1, #0
    movlt r1, #0
    cmp r0, r1
    movge r0, #0
    orrlt r0, r1, r0, lsl #8
11: strh r0, [r12], #2
    add r6, r6, #1
    cmp r6, #80
    blo 1b
    mov r0, #0
2:  strh r0, [r12], #2
    add r6, r6, #1
    cmp r6, #162
    blo 2b
    @ The lamp flares as it swings past the viewer.
    gld r0, dark
    cmp r0, #0
    bne 3f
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
    add r3, r3, r3
    ldr r12, =T_smoke | 0x800
    add r3, r12, r3, lsl #1
    sub r0, r0, #4
    sub r1, r1, #4
    ldr r2, =S_smoke
    bl sprite
    add r6, r6, #1
    cmp r6, #4
    blo 1b
    pop {r4-r6, lr}
    bx lr

@ Title: the sign drops in, the ferry crosses, START opens the menu.
title_start:
    push {lr}
    mov r0, #0
    gst r0, weather
    gst r0, dark
    bl pan_start
    bl keep_read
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
    ldr r1, =title_pages
    ldr r0, [r1, r0, lsl #2]
    mov lr, pc
    bx r0
    pop {r4, lr}
    bx lr
title_pages:
    .word page_start, page_menu, page_over, page_damaged, page_screen
    .word page_pace

@ r4 = new keys in each page below.
page_start:
    tst r4, #KEY_START | KEY_A
    bxeq lr
    push {lr}
    sfx yes
    mov r0, #40
    bl panel_to
    gld r0, sv_night
    ldr r1, =NIGHTS - 1
    cmp r0, r1
    movhi r0, r1
    gst r0, night_no
    bl bad_news
    pop {lr}
    bx lr

@ What could not be read from the save, each told once: first the watch that was
@ put away, then the log. Then on to the menu.
bad_news:
    push {lr}
    gld r0, kept
    cmp r0, #2
    bne 2f
    bl keep_clear
    ldr r0, =M_DAMAGED2
    b 3f
2:  gld r0, damaged
    cmp r0, #0
    beq 1f
    mov r1, #0
    gst r1, damaged
    ldr r1, =M_DAMAGED - 1
    add r0, r0, r1
3:  gset page, 3
    gset row, 3
    bl speak
    b 9f
1:  bl settle
9:  pop {lr}
    bx lr

@ To the menu, by way of the two questions a new player is asked.
settle:
    push {lr}
    mov r0, #0
    gst r0, row
    gst r0, top
    gld r0, sv_screen
    cmp r0, #0
    bne 1f
    gset page, 4
    gset row, 1
    gset sv_screen, 1
    say ASK_SCREEN
    gset t_speed, 255
    b 9f
1:  gld r0, sv_pace
    gld r1, sv_carried
    orrs r0, r0, r1
    bne 2f
    gset page, 5
    gset row, 1
    say ASK_PACE
    gset t_speed, 255
    b 9f
2:  gset page, 1
    gld r0, sv_done             @ the rota is done, so the next shift is next
    gld r1, kept
    cmp r1, #0
    movne r0, #0
    gst r0, row
    bl title_menu
9:  pop {lr}
    bx lr

page_damaged:
    tst r4, #KEY_A | KEY_START
    bne bad_news
    bx lr

@ The picture changes as you move, so you choose with your eyes.
page_screen:
    push {lr}
    mov r0, #3
    bl move_row
    gld r0, row
    cmp r0, #0
    moveq r0, #1
    gst r0, row
    gld r1, sv_screen
    cmp r0, r1
    blne switch_screen
    tst r4, #KEY_A | KEY_START
    beq 9f
    sfx yes
    bl save_store
    bl settle
9:  pop {lr}
    bx lr

@ By the card or kind. Neither is the lesser way, and the menu can change it.
page_pace:
    push {lr}
    mov r0, #3
    bl move_row
    gld r0, row
    cmp r0, #0
    moveq r0, #1
    gst r0, row
    tst r4, #KEY_A | KEY_START
    beq 9f
    gst r0, sv_pace
    sfx yes
    bl save_store
    bl settle
9:  pop {lr}
    bx lr

page_menu:
    push {r5, r6, lr}
    tst r4, #KEY_B
    beq 3f
    sfx no
    bl hide_panel
    mov r0, #0
    gst r0, page
    b 9f
3:  gld r6, top
    gld r0, list_n
    bl move_row
    bl scroll_rows_to
    cmp r0, #0
    blne title_menu
    gld r0, row                 @ which line of the whole menu is this?
    ldr r1, =menu_rows
    ldrb r5, [r1, r0]
    mov r1, #0                  @ change it with left and right
    tst r4, #KEY_RIGHT
    movne r1, #1
    tst r4, #KEY_LEFT
    mvnne r1, #0
    cmp r5, #ROW_SCREEN
    blo 4f
    cmp r5, #ROW_ON
    beq 5f
    tst r4, #KEY_A | KEY_START
    movne r1, #1
    cmp r1, #0
    beq 9f
    sfx tick
    mov r0, r5
    bl change_setting
    bl title_menu
    b 9f
4:  cmp r1, #0
    beq 5f
    cmp r5, #ROW_WATCH
    bne 5f
    gld r0, night_no
    adds r0, r0, r1
    bmi 9f
    gld r1, sv_night
    cmp r0, r1
    bhi 9f
    cmp r0, #NIGHTS
    bhs 9f
    gst r0, night_no
    sfx tick
    bl title_menu
    b 9f
5:  tst r4, #KEY_A | KEY_START
    beq 9f
    cmp r5, #ROW_ON
    beq 75f
    cmp r5, #ROW_OVER
    beq 6f
    bhi 7f
    mov r0, #0
    gst r0, open
    b 8f
6:  gset page, 2
    gset row, 1
    mov r0, #0
    gst r0, top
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
8:  sfx yes
    mov r0, #SC_BRIEF
    bl go_scene
    b 9f
71: sfx no
    b 9f
75: ldr r1, =keep_buf + 8       @ go on with the watch that was put away
    ldr r0, [r1]
    gst r0, night_no
    ldr r0, [r1, #g_open - g_night_no]
    gst r0, open
    ldr r0, =resume
    mov r1, #1
    str r1, [r0]
    sfx yes
    mov r0, #SC_PLAY
    bl go_scene
9:  pop {r5, r6, lr}
    bx lr

page_over:                      @ start over? row 1 is no, row 2 is yes
    push {lr}
    bl no_or_yes
    cmp r0, #0
    beq 9f
    cmp r0, #2
    bne 1f
    bl save_clear
    mov r0, #0
    gst r0, night_no
1:  bl settle
9:  pop {lr}
    bx lr

@ A page with a question on row 0. Returns r0 = 0 for nothing yet, 1 for no and
@ 2 for yes. r4 = new keys.
fn no_or_yes
    push {lr}
    mov r0, #3
    bl move_row
    gld r0, row
    cmp r0, #0
    moveq r0, #1
    gst r0, row
    tst r4, #KEY_B
    movne r0, #1
    bne 1f
    tst r4, #KEY_A | KEY_START
    moveq r0, #0
    beq 9f
1:  push {r0}
    sfx yes
    pop {r0}
9:  pop {lr}
    bx lr

@ r0 = ROW_SCREEN, ROW_FLASH or ROW_PACE: the other choice, for good.
fn change_setting
    push {lr}
    cmp r0, #ROW_SCREEN
    bne 1f
    bl switch_screen
    b 2f
1:  cmp r0, #ROW_PACE
    bne 3f
    gld r0, sv_pace
    cmp r0, #2
    moveq r0, #1
    movne r0, #2
    gst r0, sv_pace
    b 2f
3:  gld r0, sv_flash
    eor r0, r0, #1
    gst r0, sv_flash
2:  bl save_store
    pop {lr}
    bx lr

@ r0 = ROW_SCREEN, ROW_FLASH or ROW_PACE. Returns r0 = the message that shows
@ it.
fn setting_line
    cmp r0, #ROW_PACE
    bne 1f
    gld r1, sv_pace
    ldr r0, =M_PACE
    cmp r1, #2
    addeq r0, r0, #1
    bx lr
1:      cmp r0, #ROW_SCREEN
    ldrne r0, =M_FLASH
    ldrne r1, [r11, #g_sv_flash]
    ldreq r0, =M_SCREEN1 - 1
    ldreq r1, [r11, #g_sv_screen]
    add r0, r0, r1
    bx lr

.equ ROW_WATCH, 0
.equ ROW_OVER, 1
.equ ROW_OPEN, 2
.equ ROW_SCREEN, 3
.equ ROW_FLASH, 4
.equ ROW_PACE, 5
.equ ROW_ON, 6

@ Has anything been played yet? Nights can be behind us with nobody carried.
@ Returns r2 = 0 if not.
begun:
    gld r2, sv_carried
    gld r0, sv_night
    orr r2, r2, r0
    gld r0, sv_done
    orr r2, r2, r0
    bx lr

@ Which lines the menu has today. Returns r0 = how many, in menu_rows.
menu_build:
    push {r4, lr}
    ldr r1, =menu_rows
    mov r4, r1
    bl begun
    gld r0, kept
    cmp r0, #0
    movne r0, #ROW_ON
    strbne r0, [r1], #1
    mov r0, #ROW_WATCH
    strb r0, [r1], #1
    cmp r2, #0
    movne r0, #ROW_OPEN
    strbne r0, [r1], #1
    mov r0, #ROW_PACE
    strb r0, [r1], #1
    mov r0, #ROW_SCREEN
    strb r0, [r1], #1
    mov r0, #ROW_FLASH
    strb r0, [r1], #1
    cmp r2, #0
    movne r0, #ROW_OVER
    strbne r0, [r1], #1
    sub r0, r1, r4
    pop {r4, lr}
    bx lr

title_menu:
    push {r4-r6, lr}
    gld r0, night_no
    cmp r0, #NIGHTS
    movhs r0, #0
    mov r4, r0
    bl night_at
    ldr r1, =1444
    ldrh r1, [r0, r1]
    setarg 0, r1
    add r1, r11, #g_sv_stars & 0xff
    add r1, r1, #g_sv_stars & 0xff00
    ldr r1, [r1, r4, lsl #2]
    ldr r0, =M_STARS
    add r0, r0, r1
    setarg 1, r0
    gld r0, sv_open
    add r0, r0, #1
    setarg 2, r0
    gld r0, sv_best
    setarg 3, r0
    ldr r0, =keep_buf + 8 + g_now - g_night_no
    ldr r0, [r0]
    setarg 4, r0
    bl begun
    mov r4, r2
    bl menu_build
    mov r6, r0
    push {r0}
    ldr r5, =menu_rows
    add r3, r11, #g_list & 0xff
    add r3, r3, #g_list & 0xff00
1:  ldrb r0, [r5], #1
    cmp r0, #ROW_ON
    ldreq r0, =M_RESUME
    beq 3f
    cmp r0, #ROW_SCREEN
    blo 2f
    push {r3}
    bl setting_line
    pop {r3}
    b 3f
2:  cmp r0, #ROW_OVER
    ldreq r0, =M_MENU_OVER
    beq 3f
    bhi 4f
    cmp r4, #0
    ldreq r0, =M_MENU_NEW
    ldrne r0, =M_MENU
    b 3f
4:  gld r0, sv_done
    cmp r0, #0
    ldreq r0, =M_OPEN_SHUT
    beq 3f
    gld r0, sv_best             @ no card yet, so none to boast of
    cmp r0, #0
    ldreq r0, =M_OPEN_FIRST
    ldrne r0, =M_OPEN_MENU
3:  str r0, [r3], #4
    subs r6, r6, #1
    bne 1b
    pop {r0}
    bl show_menu
    pop {r4-r6, lr}
    bx lr

@ Show three rows of a menu from g_top on. r0 = rows, and g_list holds their
@ messages.
fn show_menu
    push {r4-r8, lr}
    mov r8, r0
    mov r0, #0
    gst r0, face
    ldr r1, =words_buf
    gld r4, top
    add r5, r4, #3
    cmp r5, r8
    movhi r5, r8
1:  mov r0, #32
    strb r0, [r1], #1
    strb r0, [r1], #1
    mov r7, #1
    add r0, r11, #g_list & 0xff
    add r0, r0, #g_list & 0xff00
    ldr r0, [r0, r4, lsl #2]
    push {r4, r5}
    bl expand
    pop {r4, r5}
    mov r0, #10
    strb r0, [r1], #1
    add r4, r4, #1
    cmp r4, r5
    blo 1b
    bl speak_buffer
    gst r8, list_n
    gset t_speed, 255
    pop {r4-r8, lr}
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
    gld r0, night_no
    bl night_at
    gst r0, night
    bl look_out
    and r0, r0, #4
    gst r0, dark
    bl pan_start
    mov r0, #40
    bl panel_to
    gld r0, night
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

@ Tonight's weather over the town. Returns r0 = the night's sky word.
look_out:
    gld r0, night
    ldr r1, =1458
    ldrh r0, [r0, r1]
    and r1, r0, #3
    gst r1, weather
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
    gld r0, open
    cmp r0, #0
    gldeq r0, night_no
    cmpeq r0, #DARK_NIGHT + 1
    bne 14f
    mov r0, #DARK_NIGHT         @ who lit the lamp, if it was not us?
    bl never_out
    gld r1, page
    cmp r0, #0
    beq 14f
    subs r1, r1, #1
    bpl 1f
    ldr r0, =M_RELIT
    mov r1, #1
    b 12f
14: gld r2, sv_fate             @ how it went on, for the two of the spring tide
    gld r0, open
    cmp r0, #0
    gldeq r0, night_no
    cmpeq r0, #SPRING_NIGHT + 1
    movne r2, #0
    cmp r2, #0
    beq 1f
    cmp r1, #1
    bhi 11f
    ldrlo r0, =M_FATE_LUND - 1
    andlo r2, r2, #15
    ldreq r0, =M_FATE_BRANDT - 1
    moveq r2, r2, lsr #4
    add r0, r0, r2
    ldr r3, =fate_faces - M_FATE_LUND
    ldrb r3, [r3, r0]
    gst r3, face
    add r1, r1, #1
    b 13f
11: sub r1, r1, #2
1:  gld r2, night
    ldr r3, =1448
    ldrh r0, [r2, r3]
    cmp r1, r0
    bhs 2f
    sub r3, r3, #2
    ldrh r0, [r2, r3]
    add r0, r0, r1
    gld r1, page
    add r1, r1, #1
12: gset face, 1
13: gst r1, page
    bl speak
    sfx tick
    b 9f
2:  sfx yes
    mov r0, #SC_PLAY
    bl go_scene
9:  pop {r4, lr}
    bx lr

@ Did the keeper never get out to the light, on any try of night r0? An old log
@ has stars and no names, and then nothing is known. Returns r0 = 1 if so.
never_out:
    add r1, r11, r0, lsl #2
    add r2, r1, #g_sv_lit & 0xff
    add r2, r2, #g_sv_lit & 0xff00
    ldr r2, [r2]
    add r1, r1, #g_sv_stars & 0xff
    add r1, r1, #g_sv_stars & 0xff00
    ldr r1, [r1]
    mov r0, #0
    tst r2, #1
    bxne lr
    cmp r2, #0
    movne r0, #1
    bxne lr
    cmp r1, #0
    moveq r0, #1
    bx lr

fate_faces:                     @ for the eight lines from M_FATE_LUND on
    .byte 5, 5, 5, 4, 5, 1, 4, 4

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
    bl look_out
    bl lamp_lit                 @ as she left it
    eor r0, r0, #1
    gst r0, dark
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
    bl keep_clear
    mov r0, #0
    gst r0, card
    bl count_tries
    bl remember_home
    gld r0, sv_carried
    gld r1, landed
    add r0, r0, r1
    gst r0, sv_carried
    gld r4, night
    mov r1, #0                  @ nothing special to say so far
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
    gset card, 1                @ the names come after it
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
    bl pass_night
    mov r1, #0
4:
5:  bl who_called               @ no grin over somebody left behind
    mov r2, r0
    gld r0, landed
    cmp r0, r2
    movne r0, #1
    moveq r0, #5
    cmp r5, #0
    moveq r0, #4
    gst r0, face
    bl card_text
    bl save_store
    mov r0, #0
    bl play_song
    pop {r4, r5, lr}
    bx lr

@ The night is behind us: the next one is open.
pass_night:
    gld r0, night_no
    gld r2, sv_night
    cmp r0, r2
    addeq r2, r2, #1
    gsteq r2, sv_night
    cmp r2, #NIGHTS
    movhs r2, #1
    strhs r2, [r11, #g_sv_done]
    bx lr

@ How often in a row this night has ended without a star. r5 = stars.
count_tries:
    gld r0, open
    cmp r0, #0
    bxne lr
    gld r1, sv_tries
    gld r0, night_no
    cmp r0, r1, lsr #4
    movne r1, r0, lsl #4
    cmp r5, #0
    movne r1, #0
    bne 1f
    and r0, r1, #15
    cmp r0, #15
    addlo r1, r1, #1
1:  gst r1, sv_tries
    bx lr

@ How tonight went for person r6, whose state is r5. Returns r0, and 0 if they
@ never called.
how_it_went:
    ldr r0, [r5]
    cmp r0, #0
    bxeq lr
    cmp r0, #LANDED
    movne r0, #LEFT
    bxne lr
    mov r2, #1
    gld r0, tardy
    tst r0, r2, lsl r6
    movne r0, #TARDY
    bxne lr
    gld r0, second
    tst r0, r2, lsl r6
    movne r0, #NEAR
    moveq r0, #IN_TIME
    bx lr

@ Remember tonight for person r4, state r5, number r6, if they are somebody from
@ open water or one of the two of the spring tide. Whoever never called has
@ nothing new to remember.
remember_trip:
    push {r8, lr}
    bl how_it_went
    movs r8, r0
    beq 9f
    gld r0, open
    cmp r0, #0
    gldeq r0, night_no
    cmpeq r0, #SPRING_NIGHT
    bne 1f
    gld r0, sv_fate
    cmp r6, #LUND
    biceq r0, r0, #15
    orreq r0, r0, r8
    cmp r6, #BRANDT
    biceq r0, r0, #0xf0
    orreq r0, r0, r8, lsl #4
    gst r0, sv_fate
1:  mov r1, r4
    bl trip_kept
    cmp r0, #0
    beq 9f
    ldrb r0, [r4, #4]
    tst r0, #0x80
    orrne r8, r8, #ODD
    ldr r0, [r1]
    mov r2, #15
    bic r0, r0, r2, lsl r3
    orr r0, r0, r8, lsl r3
    str r0, [r1]
9:  pop {r8, lr}
    bx lr

@ Keep who got ashore tonight. Their windows light up while the card is read.
remember_home:
    push {r4-r7, lr}
    mov r7, #0
    each_request
1:  bl remember_trip
    ldr r0, [r5]
    cmp r0, #LANDED
    moveq r0, #1
    orreq r7, r7, r0, lsl r6
    next_request 1b
    gld r0, open
    cmp r0, #0
    bne 2f
    gld r0, night_no
    add r1, r11, #g_sv_lit & 0xff
    add r1, r1, #g_sv_lit & 0xff00
    ldr r2, [r1, r0, lsl #2]
    orr r2, r2, r7
    str r2, [r1, r0, lsl #2]
    b 3f
2:  gld r0, sv_extra
    gld r1, landed
    add r0, r0, r1
    cmp r0, #EXTRA_MOST
    movhi r0, #EXTRA_MOST
    gst r0, sv_extra
3:  bl count_home
    gst r0, windows_to
    pop {r4-r7, lr}
    bx lr

@ Returns r0 = how many people called tonight. On the rota that is everybody.
who_called:
    push {r4-r6, lr}
    mov r3, #0
    each_request
1:  ldr r0, [r5]
    cmp r0, #0
    addne r3, r3, #1
    next_request 1b
    mov r0, r3
    pop {r4-r6, lr}
    bx lr

@ Write the card from what happened tonight. r1 = a line to end on, or 0 to
@ choose one. r5 = stars.
card_text:
    push {r4-r8, lr}
    mov r8, r1
    gld r0, landed
    setarg 0, r0
    bl who_called
    setarg 1, r0
    gld r0, points
    setarg 2, r0
    ldr r1, =words_buf
    mov r7, #1
    cmp r5, #3                  @ say how far off the next star is
    blo 10f
    gld r0, landed              @ a word of praise, if nobody was left
    ldr r2, [r11, #g_arg + 4]
    cmp r0, r2
    ldr r0, =M_CARD
    addeq r0, r0, #1
    b 9f
10:
    gld r0, night
    add r0, r0, r5
    ldr r2, =1441
    ldrb r0, [r0, r2]
    setarg 3, r0
    ldr r0, =M_CARD_NEXT
9:  bl expand
    mov r7, #1
    cmp r8, #0                  @ the best card in open water
    movne r0, r8
    bne 8f
    gld r0, landed
    ldr r2, [r11, #g_arg + 4]
    cmp r0, r2
    bne 1f
    gld r4, night
    cmp r5, #0                  @ everybody got there
    ldrne r2, =1450
    ldrhne r0, [r4, r2]
    ldreq r0, =M_TOO_LATE
    b 8f
1:  bl name_left
    b 7f
8:  bl expand
7:  bl speak_buffer
    pop {r4-r8, lr}
    bx lr

@ Write at r1 who did not get there. Returns r1 at the end.
name_left:
    push {r4-r8, lr}
    mov r7, #1
    mov r8, #0
    push {r1}
    each_request
2:  ldr r0, [r5]
    cmp r0, #LANDED
    cmpne r0, #0                @ they never called
    beq 3f
    cmp r8, #2
    bhs 3f
    add r3, r11, #g_arg & 0xff
    add r3, r3, #g_arg & 0xff00
    ldrh r0, [r4, #10]
    ldr r2, [r3]
    cmp r8, #1                  @ one name is enough for two trips
    cmpeq r0, r2
    beq 3f
    str r0, [r3, r8, lsl #2]
    add r8, r8, #1
3:  next_request 2b
    bl who_called
    pop {r1}
    gld r2, landed
    sub r0, r0, r2
    subs r0, r0, #2
    setarg 2, r0
    movgt r8, #3
    ldr r0, =M_LEFT - 1
    add r0, r0, r8
    bl expand
    pop {r4-r8, lr}
    bx lr

@ After a best card in open water, a page for the names it had no room for.
@ Returns r0 = 0 if there is nothing to say.
best_but:
    push {r7, lr}
    gld r0, card
    cmp r0, #1
    movne r0, #0
    bne 9f
    gset card, 2
    bl who_called
    gld r1, landed
    subs r0, r0, r1
    beq 9f
    gset face, 4
    ldr r1, =words_buf
    bl name_left
    bl speak_buffer
    mov r0, #1
9:  pop {r7, lr}
    bx lr

@ What Wren says after a card with no star. She knows if the light is back.
say_again:
    gset face, 1
    gld r0, night
    gld r1, relit
    cmp r1, #0
    ldreq r2, =1452
    ldrne r2, =1456
    ldrh r0, [r0, r2]
    b speak

.equ LAST_WORD, 20              @ pages after the card. Below: who comes next
.equ WHAT_NOW, 21

@ May the player go on to the next night without a star? After two tries, or at
@ the kind pace. Returns r0 = 1 if so.
way_on:
    gld r0, sv_pace
    cmp r0, #2
    gldne r0, sv_tries
    andne r0, r0, #15
    cmp r0, #2
    movhs r0, #1
    movlo r0, #0
    bx lr

@ A word about the next one who did not get there, three at most. Returns r0 = 0
@ if there is nothing left to say.
one_left:
    push {r6, lr}
    gld r6, page
1:  gld r0, nreq
    gld r1, card
    cmp r6, r0
    cmplo r1, #3
    movhs r0, #0
    bhs 9f
    add r1, r11, #g_seats
    ldr r0, [r1, r6, lsl #2]
    add r6, r6, #1
    cmp r0, #LANDED
    beq 1b
    sub r0, r6, #1
    mov r3, #LEFT
    bl echo_of
    cmp r0, #0
    beq 1b
    gst r6, page
    bl speak
    gld r0, card
    add r0, r0, #1
    gst r0, card
    mov r0, #1
9:  pop {r6, lr}
    bx lr

result_step:
    push {r4-r6, lr}
    gld r0, page                @ the choice has a pointer
    cmp r0, #WHAT_NOW
    moveq r0, #2
    movne r0, #1
    bl panel_sprites
    gld r0, timer
    add r0, r0, #1
    gst r0, timer
    sub r0, r0, #90             @ one window after another, once the stars are up
    cmp r0, #0
    blt 11f
    tst r0, #15
    bleq next_window
11: gld r5, leg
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
    gld r0, page
    cmp r0, #WHAT_NOW
    beq 6f
    bl answered
    cmp r0, #0
    beq 9f
    sfx yes
    gld r0, open
    cmp r0, #0
    beq 12f
    bl best_but
    cmp r0, #0
    bne 9f
    mov r0, #SC_TITLE
    b 8f
12: bl one_left                 @ first a word about whoever did not get there
    cmp r0, #0
    bne 9f
    gld r0, leg
    cmp r0, #0
    bne 7f
    gld r0, page                @ no star: what she makes of it, and then ask
    gld r1, landed
    gld r2, nreq
    cmp r0, #LAST_WORD
    cmplo r1, r2
    bhs 5f
    gset page, LAST_WORD
    bl say_again
    b 9f
5:  gset page, WHAT_NOW
    gset row, 1
    mov r0, #0
    gst r0, face
    gst r0, top
    bl way_on
    cmp r0, #0
    ldreq r0, =M_AFTER
    ldrne r0, =M_AFTER_ON
    bl speak
    gset t_speed, 255
    b 9f
6:  gld r4, new
    bl no_or_yes
    cmp r0, #0
    beq 9f
    cmp r0, #2
    movne r0, #SC_PLAY          @ the same night again
    bne 8f
    bl way_on
    cmp r0, #0
    moveq r0, #SC_TITLE
    beq 8f
    bl pass_night
    bl save_store
7:  gld r0, night_no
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
    mov r0, #0
    gst r0, weather
    gst r0, dark
    bl pan_start
    mov r0, #4
    bl play_song
    mov r0, #40
    bl panel_to
    gset face, 1
    bl star_count
    add r0, r1, r1, lsl #1      @ 5 with no stars, 16 with 22 and more
    add r0, r0, #30
    mov r0, r0, lsr #2
    sub r0, r0, #7
    cmp r0, #16
    movhi r0, #16
    gst r0, dark
    bl ending_page
    pop {lr}
    bx lr

@ Returns r1 = stars on the campaign.
star_count:
    mov r1, #0
    add r2, r11, #g_sv_stars & 0xff
    add r2, r2, #g_sv_stars & 0xff00
    mov r3, #8
1:  ldr r0, [r2], #4
    add r1, r1, r0
    subs r3, r3, #1
    bne 1b
    bx lr

ending_page:
    push {r4, lr}
    bl star_count
    setarg 1, r1
    push {r1}
    gld r4, sv_extra            @ of the names on the rota, who got there?
    mov r0, #0
    gst r0, sv_extra
    bl count_home
    gst r4, sv_extra
    setarg 0, r0
    mov r4, r0
    mov r0, #ROTA
    setarg 2, r0
    cmp r4, r0
    ldreq r0, =M_HOME
    ldrne r0, =M_HOME1
    gld r1, sv_extra            @ an old log has no names, so say no number
    cmp r1, #0
    ldrne r0, =M_HOME2
    ldr r1, =ending_all
    str r0, [r1]
    pop {r1}
    gld r4, page
    ldr r0, =M_GOLD
    cmp r1, #22
    addlo r0, r0, #1
    cmp r1, #14
    addlo r0, r0, #1
    ldr r2, =ending_lines
    ldr r1, [r2, r4, lsl #2]
    cmp r1, #1
    ldreq r1, =ending_all
    ldreq r1, [r1]
    cmp r1, #0
    movne r0, r1
    cmp r4, #LIGHT_PAGE
    movhs r1, #5
    movlo r1, #1
    cmp r4, #CREDIT_PAGE
    moveq r1, #0
    gst r1, face
    bl speak
    pop {r4, lr}
    bx lr

.equ END_PAGES, 9
.equ LIGHT_PAGE, 3
.equ BABY_PAGE, 4
.equ CREDIT_PAGE, 6
ending_lines:
    .word M_END1, 1, M_END3, M_RELIT1, M_BABY, 0, M_CREDIT, M_CREDIT1, M_CREDIT2

ending_step:
    push {r4, r5, lr}
    mov r0, #1
    bl panel_sprites
    gld r0, timer
    add r0, r0, #1
    gst r0, timer
    mov r4, r0, lsr #6          @ dawn takes about seventeen seconds
    gld r1, dark                @ and is as bright as the work was good
    cmp r4, r1
    movhi r4, r1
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
    add r4, r0, #1
    cmp r4, #LIGHT_PAGE         @ only if we never took the keeper out
    bne 5f
    mov r0, #NIGHTS - 1
    bl never_out
    cmp r0, #0
    addeq r4, r4, #1
5:  mov r0, r4
    cmp r0, #BABY_PAGE          @ an old log does not know about her
    gldeq r1, sv_fate
    cmpeq r1, #0
    moveq r0, #BABY_PAGE + 1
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
ending_all: .space 4
menu_rows:  .space 8            @ which line of the title menu each row is
.text
