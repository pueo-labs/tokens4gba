@ Boot, the vertical blank interrupt and the main loop.

.section .header, "ax"
.global _start
_start:
    b reset
    .space 188                  @ header: filled by the packer, boot area blank

.text
    .ascii "SRAM_V113"          @ tells flash cartridges which save chip to use
    .balign 4

reset:
    mov r0, #0x12               @ interrupt mode
    msr cpsr_c, r0
    ldr sp, =0x03007fa0
    mov r0, #0x1f               @ system mode
    msr cpsr_c, r0
    ldr sp, =0x03007f00
    mov r4, #IO
    mov r0, #0
    strh r0, [r4, #0x08 * 0]
    add r1, r4, #0x200
    strh r0, [r1, #8]           @ interrupts off while we set up
    ldr r0, =0x4317             @ ROM at 3 and 1 waits with prefetch, SRAM at 8
    strh r0, [r1, #4]
    ldr r0, =__iwram_start      @ hot code goes to the fast memory
    ldr r1, =__iwram_load
    ldr r2, =__iwram_code_end
1:  cmp r0, r2
    ldrlo r3, [r1], #4
    strlo r3, [r0], #4
    blo 1b
    ldr r2, =__iwram_end
    mov r3, #0
1:  cmp r0, r2
    strlo r3, [r0], #4
    blo 1b
    mov r0, #0x02000000
    ldr r2, =__ewram_end
1:  cmp r0, r2
    strlo r3, [r0], #4
    blo 1b
    mov r11, #0x02000000
    ldr r0, =0x4e464431         @ "NFD1"
    gst r0, magic

    ldr r0, =VRAM + 0x10000
    ldr r1, =d_obj_tiles
    ldr r2, =N_obj_tiles
    bl copy
    ldr r0, =VRAM + 0xc000 + 150 * 32
    ldr r1, =d_haze
    ldr r2, =N_haze
    bl copy
    ldr r0, =VRAM + 0xe000
    ldr r1, =d_text_map
    mov r2, #0x800
    bl copy
    bl sound_start
    bl save_load
    ldr r0, =loading
    mov r1, #1
    str r1, [r0]

    ldr r0, =0x03007ffc
    ldr r1, =interrupt
    str r1, [r0]
    mov r0, #8                  @ interrupt at each vertical blank
    strh r0, [r4, #4]
    add r1, r4, #0x200
    mov r0, #1
    strh r0, [r1]
    strh r0, [r1, #8]

    mov r0, #SC_TITLE
    gst r0, scene
    bl scene_tiles
    gset fade_dir, 1
    bl enter_scene

main_loop:
    ldr r4, =ready
1:  ldr r0, [r4]
    cmp r0, #0
    beq 2f
    swi 0x020000                @ sleep until the next interrupt
    b 1b
2:  gld r0, frame
    add r0, r0, #1
    gst r0, frame
    gld r1, seed
    add r1, r1, r0
    gst r1, seed
    bl read_keys
    bl sound_frame
    bl fade_step
    gld r0, scene
    ldr r1, =scene_steps
    ldr r0, [r1, r0, lsl #2]
    mov lr, pc
    bx r0
    bl text_step
    bl close_sprites
    bl palette_out
    mov r0, #IO                 @ how many lines of the frame this took
    ldrh r0, [r0, #6]
    subs r0, r0, #160
    addmi r0, r0, #228
    gst r0, spent
    ldr r2, =loading            @ only the very first frame is not counted
    ldr r3, [r2]
    cmp r3, #0
    mov r3, #0
    str r3, [r2]
    bne 3f
    gld r1, busy
    cmp r0, r1
    strgt r0, [r11, #g_busy]
3:
    mov r0, #1
    str r0, [r4]
    b main_loop
.ltorg

@ One frame of sound into the half of the buffer that is not playing.
sound_frame:
    push {lr}
    ldr r0, =half
    ldr r1, [r0]
    ldr r0, =mixed
    str r1, [r0]
    bl song_step
    bl mix
    pop {lr}
    bx lr

@ Called between the parts of a load, so that the music never stalls.
fn breathe
    ldr r0, =half
    ldr r0, [r0]
    ldr r1, =mixed
    ldr r1, [r1]
    cmp r0, r1
    bne sound_frame
    bx lr
.ltorg

.balign 4
scene_steps:
    .word title_step, brief_step, play_step, result_step, ending_step
scene_starts:
    .word title_start, brief_start, play_start, result_start, ending_start

fn read_keys
    mov r0, #IO
    add r0, r0, #0x100
    ldrh r0, [r0, #0x30]
    mvn r0, r0
    mov r0, r0, lsl #22
    mov r0, r0, lsr #22
    gld r1, keys
    gst r0, keys
    bic r2, r0, r1
    @ Direction keys repeat after a third of a second.
    and r3, r0, #0xf0
    and r12, r1, #0xf0
    cmp r3, r12
    movne r12, #0
    ldreq r12, [r11, #g_held]
    addeq r12, r12, #1
    cmp r12, #20
    movge r12, #14
    orrge r2, r2, r3
    gst r12, held
    gst r2, new
    bx lr

@ Colors that every scene shares: sprites, panel and haze.
base_colors:
    push {lr}
    ldr r0, =pal_source + 0x200
    ldr r1, =d_obj_pal
    for_screen r1, 0x200
    mov r2, #0x200
    bl copy
    ldr r0, =pal_source + 15 * 32
    ldr r1, =d_text_pal
    for_screen r1, 32
    mov r2, #32
    bl copy
    ldr r0, =pal_source + 14 * 32
    ldr r1, =0x63bf0000         @ haze tones: warm white over clear
    str r1, [r0], #4
    ldr r1, =0x00005b5d
    str r1, [r0]
    pop {lr}
    bx lr

@ The other screen: load every color again. No tile changes.
fn switch_screen
    push {lr}
    gld r0, sv_screen
    cmp r0, #2
    movne r0, #2
    moveq r0, #1
    gst r0, sv_screen
    b 3f
fn repaint
    push {lr}
3:  bl base_colors
    gld r0, scene
    cmp r0, #SC_PLAY
    bne 1f
    bl play_colors
    b 2f
1:  bl pan_colors
2:  pop {lr}
    bx lr

@ r0 = scene to fade into.
fn go_scene
    gld r1, fade_dir
    cmp r1, #0
    bxmi lr
    gst r0, scene_to
    mvn r0, #0
    gst r0, fade_dir
    bx lr

fn fade_step
    push {r4, lr}
    gld r0, fade
    gld r1, fade_dir
    adds r0, r0, r1
    movmi r0, #0
    cmp r0, #16
    movgt r0, #16
    gst r0, fade
    cmpeq r1, #1
    moveq r1, #0
    streq r1, [r11, #g_fade_dir]
    cmp r0, #0
    bne 1f
    cmp r1, #0
    bpl 1f
    @ Black now. Wait one frame so the screen has gone dark, take one for the
    @ tiles and one for the rest.
    gld r0, scene_to
    ldr r3, =dark
    ldr r2, [r3]
    add r2, r2, #1
    str r2, [r3]
    cmp r2, #2
    blo 1f
    bhi 2f
    bl scene_tiles
    b 1f
2:  mov r2, #0
    str r2, [r3]
    gst r0, scene
    gset fade_dir, 1
    bl enter_scene
1:  pop {r4, lr}
    bx lr

@ Load the background tiles of scene r0.
scene_tiles:
    push {r4, r5, lr}
    cmp r0, #SC_PLAY
    ldreq r1, =d_map_tiles
    ldreq r2, =N_map_tiles
    ldreq r4, =d_fog_tiles
    ldreq r5, =N_fog_tiles
    ldrne r1, =d_pan_tiles
    ldrne r2, =N_pan_tiles
    ldrne r4, =d_water_tiles
    ldrne r5, =N_water_tiles
    ldr r0, =VRAM
    bl copy
    bl breathe
    ldr r0, =VRAM + 0x8000
    mov r1, r4
    mov r2, r5
    bl copy
    bl breathe
    pop {r4, r5, lr}
    bx lr

@ Set every display register for the scene in g_scene and load its art.
fn enter_scene
    push {r4, lr}
    mov r0, #0
    gst r0, timer
    gst r0, page
    gst r0, row
    gst r0, top
    gst r0, face
    gst r0, flash
    gst r0, strike
    ldr r1, =ambient_to
    str r0, [r1]
    bl hide_panel
    bl blank_text
    bl base_colors
    gld r0, scene
    ldr r1, =scene_starts
    ldr r0, [r1, r0, lsl #2]
    mov lr, pc
    bx r0
    pop {r4, lr}
    bx lr

@ Open or close the radio panel one step a frame. r0 = lines wanted.
fn hide_panel
    mov r0, #0
fn panel_to
    ldr r1, =panel_want
    str r0, [r1]
    bx lr

fn panel_step
    ldr r1, =panel_want
    ldr r0, [r1]
    ldr r2, [r1, #4]
    cmp r2, r0
    addlt r2, r2, #5
    subgt r2, r2, #5
    str r2, [r1, #4]
    rsb r2, r2, #160
    mov r0, #160
    orr r0, r0, r2, lsl #8
    ldr r1, =io_copy
    strh r0, [r1, #0x46]        @ second window, lines
    mov r0, #240
    strh r0, [r1, #0x42]        @ second window, columns
    bx lr
.ltorg

.section .ibss, "aw", %nobits
.balign 4
ready:      .space 4
loading:    .space 4
dark:       .space 4
back:       .space 4            @ which line tables are being built
half:       .space 4            @ which half of the sound buffer plays now
mixed:      .space 4            @ which half was filled last
panel_want: .space 4
panel_now:  .space 4
hd_window:  .space 4
hd_sky:     .space 4
hd_to:      .space 4            @ scroll register fed on each line, or 0
hd_control: .space 4
hd_stride:  .space 4
io_copy:    .space 0x58
sprite_n:   .space 4
sprites:    .space 1024
window_rows: .space 2 * 328
scroll_rows: .space 2 * 1960
sky_rows:   .space 324

.section .state, "aw", %nobits
    .space G_SIZE
.section .ewram, "aw", %nobits
.balign 4
pal_source: .space 1024         @ colours before fading
pal_ready:  .space 1024         @ colours for the next blank
panel_tiles: .space 4800
words_buf:  .space WORDS
save_buf:   .space 256
sound_buf:  .space 608 + 32
.text
