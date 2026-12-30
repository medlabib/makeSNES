; makeSNES Flagship Engine 1: 65C816 Mode 1 Triple-Layer Platformer
; BG1: 4bpp scrolling playfield | BG2: 4bpp parallax backdrop | BG3: 2bpp HUD & dialog | HDMA Ch7 sky
.p816
.smart

.include "config.inc"
CFG_ARCADE = CFG_FIGHTING + CFG_BRAWLER + CFG_SPORTS
.include "snes_registers.inc"
.include "mechanics.inc"

.segment "CODE"
.include "spc_boot.inc"
.include "snes_runtime.inc"
.include "story_runtime.inc"
BOSS_RPG = 0
.include "boss_runtime.inc"
.include "enemy_runtime.inc"

; --- Game boot & Title Screen ---
.if CFG_ARCADE
.include "arcade_runtime.inc"
.endif

game_boot:
    lda #ST_TITLE
    sta state
    lda #0
    sta cur_level
    jsr load_level
    jsr draw_title_hud
    lda #0
    jsr spc_play_song
    bit RDNMI
    lda #1
    sta frame_ready
    lda #$81
    sta NMITIMEN

main_loop:
    jsr wait_frame
frame_logic_start:
    lda state
    cmp #ST_TITLE
    beq @st_title
    cmp #ST_PLAY
    beq @st_play
    cmp #ST_CUTSCENE
    beq @st_cutscene
    cmp #ST_WIN
    beq @st_win
    jmp do_gameover
@st_title:
    jmp do_title
@st_play:
    jmp do_play
@st_cutscene:
    jmp do_cutscene
@st_win:
    jmp do_win

; --- Title State ---
do_title:
    ; Slow parallax pan on title screen.
    rep #$20
    .a16
    lda cam_x_lo
    clc
    adc #1
    cmp #256
    bcc @cam_ok
    lda #0
@cam_ok:
    sta cam_x_lo
    sep #$20
    .a8
    jsr oam_clear
    lda #120
    sta tmp0
    lda #152
    sta tmp1
    lda #$00
    sta tmp2
    lda #$20
    sta tmp3
    lda #0
    jsr oam_push_16

    ; START = new campaign; B = continue SRAM if valid.
    rep #$20
    .a16
    lda joy1_new
    and #BTN_START
    sep #$20
    .a8
    bne @start_new

    lda sram_valid
    beq @done
    rep #$20
    .a16
    lda joy1_new
    and #BTN_B
    sep #$20
    .a8
    beq @done
    jsr sram_restore
    lda #1
    sta resume_game
    bra @begin_play
@start_new:
    stz cur_level
    stz resume_game
    jsr sram_reset_progress
@begin_play:
    lda #RULE_LIVES
    sta lives
    lda #RULE_PLAYER_HP
    sta hp
    lda #RULE_PLAYER_MP
    sta mp
    stz items_got
    stz shots_fired
    stz dash_cnt
    stz interact_cnt
.if CFG_ARCADE
    jsr arcade_reset_campaign
.endif
    stz dialog_open
    lda #1
    jsr spc_play_sfx
    ; Check intro cutscene (after_level == 0).
    stz cs_after_win
    lda resume_game
    bne @resume
    jsr try_start_cutscene
    bne @done
@resume:
    jsr start_stage
@done:
    jmp main_loop

; --- Cutscene State ---
do_cutscene:
    jsr render_sprites
    lda dlg_timer
    cmp #12
    bcs @ready
    inc dlg_timer
    bra @wait
@ready:
    rep #$20
    .a16
    lda joy1_new
    and #(BTN_START | BTN_A | BTN_B)
    sep #$20
    .a8
    beq @wait
    jsr advance_dialog_page
    bne @wait
    stz dialog_open
    stz dlg_timer
    lda cs_after_win
    cmp #LEVEL_COUNT
    bcc @next_stage
    jsr show_win_screen
    jmp main_loop
@next_stage:
    jsr start_stage
@wait:
    jmp main_loop

; --- Win & Game Over States ---
do_win:
    jsr render_sprites
    rep #$20
    .a16
    lda joy1_new
    and #BTN_START
    sep #$20
    .a8
    beq @stay
    jsr advance_dialog_page
    bne @stay
    lda #ST_TITLE
    sta state
    jsr draw_title_hud
@stay:
    jmp main_loop

do_gameover:
    jsr render_sprites
    rep #$20
    .a16
    lda joy1_new
    and #BTN_START
    sep #$20
    .a8
    beq @stay
    lda #ST_TITLE
    sta state
    jsr draw_title_hud
@stay:
    jmp main_loop

show_win_screen:
    lda #ST_WIN
    sta state
    stz hdma_active
    lda #1
    sta hdma_active
    jsr bg3_clear
    lda #8
    sta tmp0
    lda #8
    sta tmp1
    lda #4
    sta tmp2
    lda #.bankbyte(STR_TITLE)
    sta ptr_bank
    ldx #.loword(STR_TITLE)
    stx ptr_lo
    jsr bg3_puts_centered
    lda #10
    sta tmp0
    lda #10
    sta tmp1
    lda #0
    sta tmp2
    lda #.bankbyte(STR_VICTORY)
    sta ptr_bank
    ldx #.loword(STR_VICTORY)
    stx ptr_lo
    jsr bg3_puts
    lda #2
    jsr spc_play_song
    ldx #.loword(STR_END_DEFAULT)
    stx ptr_lo
.if ENDING_COUNT > 0
    ldx #$0000
@chk_end:
    lda f:END_FREQ, x
    jsr story_check_flag
    beq @next_end
    lda f:END_MIN_SC, x
    beq @picked
    sta WRMPYA
    lda #250
    sta WRMPYB
    nop
    nop
    nop
    nop
    rep #$20
    .a16
    lda $4216
    asl a
    asl a
    sta tmp_w0
    lda score_lo
    cmp tmp_w0
    sep #$20
    .a8
    bcs @picked
@next_end:
    inx
    cpx #ENDING_COUNT
    bne @chk_end
    bra @draw_end
@picked:
    txa
    asl a
    tax8
    rep #$20
    .a16
    lda f:END_PTR, x
    sta ptr_lo
    sep #$20
    .a8
.endif
@draw_end:
    lda #.bankbyte(STR_TITLE)
    sta ptr_bank
    jsr draw_dialog_box
    stz cur_level
    jsr sram_invalidate
    rts

draw_title_hud:
    stz dialog_open
    stz dlg_page_ptr
    stz dlg_page_ptr+1
    jsr bg3_clear
    lda #8
    sta tmp0
    lda #7
    sta tmp1
    lda #4
    sta tmp2
    lda #.bankbyte(STR_TITLE)
    sta ptr_bank
    ldx #.loword(STR_TITLE)
    stx ptr_lo
    jsr bg3_puts_centered

    lda #10
    sta tmp1
    lda #0
    sta tmp2
    ldx #.loword(STR_STORY)
    stx ptr_lo
    jsr bg3_puts_centered

    lda #15
    sta tmp1
    lda #3
    sta tmp2
    lda #.bankbyte(STR_PRESS_START)
    sta ptr_bank
    ldx #.loword(STR_PRESS_START)
    stx ptr_lo
    jsr bg3_puts_centered

    lda sram_valid
    beq @no_cont
    lda #8
    sta tmp0
    lda #17
    sta tmp1
    lda #4
    sta tmp2
    ldx #.loword(STR_CONTINUE)
    stx ptr_lo
    jsr bg3_puts
@no_cont:
    rts

; --- Start Stage ---
start_stage:
    lda #ST_PLAY
    sta state
    stz dialog_open
    stz col_q_dirty
    stz dash_t
    stz dash_cd
    stz fire_cd
    stz invuln_t
    stz slash_t
    stz anim_p_cd
    stz anim_p_fr
    stz anim_e_cd
    stz anim_e_fr
.if CFG_MOSAIC
    lda #4
    sta mosaic_t
.endif
    lda #RULE_PLAYER_HP
    sta hp
    jsr load_level
.if CFG_ARCADE
    jsr arcade_stage_init
.endif
    jsr draw_play_hud
    lda cur_level
    tax8
    lda f:STAGE_SONG, x
    jsr spc_play_song
    jsr sram_save
    rts

; --- Active Gameplay Frame ---
do_play:
    inc anim_t
    inc anim_p_cd
    lda anim_p_cd
    cmp #MECH_ANIM_P
    bcc :+
    stz anim_p_cd
    lda anim_p_fr
    eor #1
    sta anim_p_fr
:
    inc anim_e_cd
    lda anim_e_cd
    cmp #MECH_ANIM_E
    bcc :+
    stz anim_e_cd
    lda anim_e_fr
    eor #1
    sta anim_e_fr
:
    lda invuln_t
    beq @no_inv
    dec invuln_t
@no_inv:
    lda fire_cd
    beq @no_fcd
    dec fire_cd
@no_fcd:
    lda dash_cd
    beq @no_dcd
    dec dash_cd
@no_dcd:
    lda slash_t
    beq @no_sl
    dec slash_t
@no_sl:

.if CFG_ARCADE
    jsr arcade_tick
.elseif CFG_SHMUP
    jsr shmup_scroll
    jsr shmup_player
    jsr update_projectiles
    lda state
    cmp #ST_PLAY
    bne @render
    jsr shmup_enemies
    lda state
    cmp #ST_PLAY
    bne @render
    jsr check_pickups_and_exit
    jsr shmup_finish
.else
    jsr update_player
    jsr update_projectiles
    jsr update_entities
    jsr update_camera
    jsr check_pickups_and_exit
.endif
    lda state
    cmp #ST_PLAY
    bne @render
.if RULE_WIN_THOUS > 0
    rep #$20
    .a16
    lda score_lo
    cmp #(RULE_WIN_THOUS * 1000)
    sep #$20
    .a8
    bcc @no_ew
    jsr show_win_screen
    bra @render
@no_ew:
.endif
.if CFG_ARCADE
    jsr arcade_hud
.else
    jsr update_play_hud_dynamic
.endif
@render:
    jsr render_sprites
    jmp main_loop

; --- Player Physics (momentum, Y sprint, B variable jump + coyote + buffer + air/wall-jump, L/R dash, A/X bolt) ---
update_player:
    ; Dash active override?
    lda dash_t
    beq @normal_move
    dec dash_t
    lda facing
    bne @dash_l
    lda #RULE_DASH_SPEED
    jsr move_player_x_pos
    bra @after_x
@dash_l:
    lda #RULE_DASH_SPEED
    jsr move_player_x_neg
    bra @after_x

@normal_move:
    ; Determine horizontal speed (walk = RULE_MOVE_SPEED, Y sprint = RULE_MOVE_SPEED + 1).
    lda #RULE_MOVE_SPEED
    sta tmp0
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_Y
    sep #$20
    .a8
    beq @no_sprint
    lda #(RULE_MOVE_SPEED + 1)
    sta tmp0
@no_sprint:
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_RIGHT
    sep #$20
    .a8
    beq @chk_left
    stz facing
    lda tmp0
    jsr move_player_x_pos
    bra @chk_dash
@chk_left:
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_LEFT
    sep #$20
    .a8
    beq @chk_dash
    lda #1
    sta facing
    lda tmp0
    jsr move_player_x_neg

@chk_dash:
    lda dash_cd
    bne @after_x
    rep #$20
    .a16
    lda joy1_new
    and #(BTN_L | BTN_R)
    sep #$20
    .a8
    beq @after_x
    lda #10
    sta dash_t
.if MECH_ABILITY = AB_AIR_DASH
    lda #20
.else
    lda #28
.endif
    sta dash_cd
    inc dash_cnt
    lda #3
    jsr spc_play_sfx

@after_x:
    ; Fire Star Bolt with A or X.
    lda fire_cd
    bne @chk_jump
    rep #$20
    .a16
    lda joy1_new
    and #(BTN_A | BTN_X)
    sep #$20
    .a8
    beq @chk_jump
    jsr spawn_player_shot
    lda #12
    sta fire_cd
    lda #8
    sta slash_t
    inc shots_fired
    lda #3
    jsr spc_play_sfx

@chk_jump:
    ; Jump buffer & coyote timers.
    lda on_ground
    beq @in_air
    lda #RULE_COYOTE
    sta coyote_t
    lda #1
    sta air_jumps
    bra @chk_jbtn
@in_air:
    lda coyote_t
    beq @chk_jbtn
    dec coyote_t
@chk_jbtn:
    rep #$20
    .a16
    lda joy1_new
    and #BTN_B
    sep #$20
    .a8
    beq @dec_buf
    lda #RULE_JUMP_BUF
    sta jump_buf_t
    bra @try_jump
@dec_buf:
    lda jump_buf_t
    beq @try_jump
    dec jump_buf_t

@try_jump:
    lda jump_buf_t
    beq @apply_grav
    lda coyote_t
    bne @do_jump
    ; Optional air-jump (double jump) or wall-jump!
.if MECH_ABILITY = AB_AIR_JUMP
    lda air_jumps
    beq @apply_grav
    dec air_jumps
    bra @do_jump
.elseif MECH_ABILITY = AB_WALL_JUMP
    jsr check_solid_side_l
    bne @do_jump
    jsr check_solid_side_r
    bne @do_jump
    bra @apply_grav
.else
    bra @apply_grav
.endif
@do_jump:
    stz jump_buf_t
    stz coyote_t
    stz on_ground
    rep #$20
    .a16
    lda #($10000 - RULE_JUMP_VY)
    sta vy_lo
    sep #$20
    .a8
    lda #1
    jsr spc_play_sfx

@apply_grav:
    ; Apply gravity (8.8 signed vy).
    rep #$20
    .a16
    lda vy_lo
    clc
    adc #RULE_GRAVITY
    ; Clamp terminal fall speed to +$0500.
    bmi @vy_ok
    cmp #$0500
    bcc @vy_ok
    lda #$0500
@vy_ok:
    sta vy_lo
    sep #$20
    .a8

    ; Variable jump cut when B released early.
    rep #$20
    .a16
    lda vy_lo
    bpl @move_y
    lda joy1_cur
    and #BTN_B
    bne @move_y
    lda vy_lo
    cmp #($10000 - $0180)
    bcs @move_y
    lda #($10000 - $0180)
    sta vy_lo

@move_y:
    ; Move vertically by high byte of vy_lo (integer pixels).
    sep #$20
    .a8
    lda vy_hi
    bmi @move_up
    sta tmp0
    beq @y_done
@down_step:
    inc py_lo
    lda py_lo
    cmp #224
    bcc @chk_floor
    ; Fell into pit: hurt & respawn at checkpoint.
    jsr hurt_player
    lda check_x
    sta px_lo
    lda check_x_hi
    sta px_hi
    lda check_y
    sta py_lo
    stz vy_lo
    stz vy_hi
    bra @y_done
@chk_floor:
    jsr check_solid_feet
    beq @down_next
    ; Snap to top of metatile.
    lda py_lo
    and #$F0
    sta py_lo
    stz vy_lo
    stz vy_hi
    lda #1
    sta on_ground
    bra @y_done
@down_next:
    stz on_ground
    dec tmp0
    bne @down_step
    bra @y_done

@move_up:
    eor #$FF
    inc a
    sta tmp0
    stz on_ground
@up_step:
    lda py_lo
    cmp #16
    bcc @hit_ceil
    dec py_lo
    jsr check_solid_head
    bne @hit_ceil
    dec tmp0
    bne @up_step
    bra @y_done
@hit_ceil:
    stz vy_lo
    stz vy_hi
    jsr bump_qblock
@y_done:
    rts

move_player_x_pos:
    sta tmp1
@step:
    rep #$20
    .a16
    lda px_lo
    clc
    adc #1
    sta px_lo
    sep #$20
    .a8
    ; Clamp against right edge of level.
    lda lvl_width
    dec a
    sta tmp2
    lda px_lo
    lsr a
    lsr a
    lsr a
    lsr a
    sta tmp3
    lda px_hi
    asl a
    asl a
    asl a
    asl a
    ora tmp3
    cmp tmp2
    bcs @revert
    jsr check_solid_side_r
    bne @revert
    dec tmp1
    bne @step
    rts
@revert:
    rep #$20
    .a16
    dec px_lo
    sep #$20
    .a8
    rts

move_player_x_neg:
    sta tmp1
@step:
    rep #$20
    .a16
    lda px_lo
    cmp #2
    bcc @done
    dec px_lo
    sep #$20
    .a8
    jsr check_solid_side_l
    beq @next
    rep #$20
    .a16
    inc px_lo
    sep #$20
    .a8
    rts
@next:
    dec tmp1
    bne @step
@done:
    sep #$20
    .a8
    rts

; Sample metatile at (tmp_w0 = pixel_x, A = pixel_y). Returns metatile ID in A.
sample_mt:
    lsr a
    lsr a
    lsr a
    lsr a
    sta tmp2            ; row (0..13)
    cmp #14
    bcc @row_ok
    lda #0
    rts
@row_ok:
    rep #$20
    .a16
    lda tmp_w0
    lsr a
    lsr a
    lsr a
    lsr a
    and #$00FF
    sta tmp_w1          ; col
    sep #$20
    .a8
    lda tmp_w1
    cmp lvl_width
    bcc @col_ok
    lda #1
    rts
@col_ok:
    ; offset = row * lvl_width + col
    lda tmp2
    sta WRMPYA
    lda lvl_width
    sta WRMPYB
    nop
    nop
    nop
    nop
    rep #$20
    .a16
    lda $4216           ; RDMPYL/H
    clc
    adc tmp_w1
    tax
    sep #$20
    .a8
    lda f:LEVEL_GRID, x
    rts

is_solid_mt:
    cmp #MT_GROUND_TOP
    beq @yes
    cmp #MT_GROUND_FILL
    beq @yes
    cmp #MT_BRICK
    beq @yes
    cmp #MT_QBLOCK
    beq @yes
    cmp #MT_USED
    beq @yes
    lda #0
    rts
@yes:
    lda #1
    rts

check_solid_feet:
    rep #$20
    .a16
    lda px_lo
    clc
    adc #3
    sta tmp_w0
    sep #$20
    .a8
    lda py_lo
    clc
    adc #15
    jsr sample_mt
    cmp #MT_SPRING
    beq @spring
    cmp #MT_ONEWAY
    beq @oneway
    jsr is_solid_mt
    bne @hit
    rep #$20
    .a16
    lda px_lo
    clc
    adc #12
    sta tmp_w0
    sep #$20
    .a8
    lda py_lo
    clc
    adc #15
    jsr sample_mt
    cmp #MT_SPRING
    beq @spring
    cmp #MT_ONEWAY
    beq @oneway
    jsr is_solid_mt
@hit:
    rts
@oneway:
    lda stage_drop
    beq @land
    lda joy1_cur+1
    and #>(BTN_DOWN)
    bne @pass
@land:
    lda py_lo
    and #$0F
    cmp #1
    beq @ohit
@pass:
    lda #0
    rts
@ohit:
    lda #1
    rts
@spring:
    rep #$20
    .a16
    lda #($10000 - $0580)
    sta vy_lo
    sep #$20
    .a8
    lda #5
    jsr spc_play_sfx
    lda #0
    rts

check_solid_head:
    rep #$20
    .a16
    lda px_lo
    clc
    adc #8
    sta tmp_w0
    sep #$20
    .a8
    lda py_lo
    jsr sample_mt
    jsr is_solid_mt
    rts

check_solid_side_r:
    rep #$20
    .a16
    lda px_lo
    clc
    adc #13
    sta tmp_w0
    sep #$20
    .a8
    lda py_lo
    clc
    adc #8
    jsr sample_mt
    jsr is_solid_mt
    rts

check_solid_side_l:
    rep #$20
    .a16
    lda px_lo
    clc
    adc #2
    sta tmp_w0
    sep #$20
    .a8
    lda py_lo
    clc
    adc #8
    jsr sample_mt
    jsr is_solid_mt
    rts

bump_qblock:
    rep #$20
    .a16
    lda px_lo
    clc
    adc #8
    sta tmp_w0
    sep #$20
    .a8
    lda py_lo
    sec
    sbc #2
    jsr sample_mt
    cmp #MT_QBLOCK
    bne @done
    ; Convert ? block to used block and award bonus score!
    lda #MT_USED
    sta f:LEVEL_GRID, x
    jsr queue_metatile_patch
    jsr add_score_50
    lda #2
    jsr spc_play_sfx
@done:
    rts

; --- Camera & seamless horizontal BG1 column streaming ---
update_camera:
    jsr position_camera
    jmp stream_camera

position_camera:
    rep #$20
    .a16
    lda px_lo
    sec
    sbc #112
    bpl @not_neg
    lda #0
@not_neg:
    sta tmp_w0
    ; Max cam_x = lvl_width * 16 - 256.
    sep #$20
    .a8
    lda lvl_width
    sec
    sbc #16
    bcs @w_ok
    lda #0
@w_ok:
    xba
    lda #0
    rep #$20
    .a16
    lsr a
    lsr a
    lsr a
    lsr a               ; (lvl_width - 16) * 16
    cmp tmp_w0
    bcs @clamp_ok
    sta tmp_w0
@clamp_ok:
    lda tmp_w0
    sta cam_x_lo
    sep #$20
    .a8
    rts

stream_camera:
    rep #$20
    .a16
    lda cam_x_lo
    lsr a
    lsr a
    lsr a
    lsr a
    sep #$20
    .a8
    cmp cam_col_prev
    beq @done
    sta tmp0
    bcc @back
    sec
    sbc cam_col_prev
    cmp #2
    bcs @redraw
    lda tmp0
    sta cam_col_prev
    ; Queue the incoming right-edge column.
    clc
    adc #16
    cmp lvl_width
    bcs @done
    jsr queue_bg1_col
    rts
@back:
    lda cam_col_prev
    sec
    sbc tmp0
    cmp #2
    bcs @redraw
    ; Backtracking must refresh the left edge, not the right edge.
    lda tmp0
    sta cam_col_prev
    jsr queue_bg1_col
@done:
    rts
@redraw:
    ; A checkpoint teleport may move more than one metatile. Rebuild the
    ; entire visible ring during a measured forced-blank upload.
    lda tmp0
    sta cam_col_prev
    jmp level_force_blank

; --- Pickups, Checkpoints, Spikes, and Exit Portal ---
check_pickups_and_exit:
    rep #$20
    .a16
    lda px_lo
    clc
    adc #8
    sta tmp_w0
    sep #$20
    .a8
    lda py_lo
    clc
    adc #8
    jsr sample_mt
    cmp #MT_ITEM
    bne @chk_cp
    lda #MT_EMPTY
    sta f:LEVEL_GRID, x
    jsr queue_metatile_patch
    inc items_got
    jsr count_stage_pickup
    jsr add_score_10
    lda #2
    jsr spc_play_sfx
.if MECH_HEAL_PICKUP
    lda hp
    cmp #RULE_PLAYER_HP
    bcs @done
    inc hp
.endif
    rts
@chk_cp:
    cmp #MT_CHECKPOINT
    bne @chk_sp
    ; sample_mt left the metatile col/row in tmp_w1/tmp2. Anchor at its
    ; top-left world pixel so repeated overlaps do not retrigger the SFX.
    rep #$20
    .a16
    lda tmp_w1
    asl a
    asl a
    asl a
    asl a
    sta tmp_w0
    sep #$20
    .a8
    lda tmp2
    asl a
    asl a
    asl a
    asl a
    sta tmp1
    lda tmp_w0
    cmp check_x
    bne @save_cp
    lda tmp_w0+1
    cmp check_x_hi
    bne @save_cp
    lda tmp1
    cmp check_y
    beq @done
@save_cp:
    lda tmp_w0
    sta check_x
    lda tmp_w0+1
    sta check_x_hi
    lda tmp1
    sta check_y
    lda #5
    jsr spc_play_sfx
    rts
@chk_sp:
    cmp #MT_SPIKE
    bne @chk_exit
    jsr hurt_player
    rts
@chk_exit:
.if !CFG_SHMUP
    cmp #MT_EXIT
    bne @done
    lda stage_items
    cmp stage_goal
    bcc @done
.if CFG_BRAWLER
    lda arc_remaining
    bne @done
.endif
    lda lvl_has_boss
    beq @win_stage
    lda boss_hp
    bne @done
@win_stage:
    jsr advance_stage
.endif
@done:
    rts

advance_stage:
    inc cur_level
    lda cur_level
    sta cs_after_win
    lda #5
    jsr spc_play_sfx
    jsr try_start_cutscene
    bne @done
    lda cur_level
    cmp #LEVEL_COUNT
    bcc @next
    jsr show_win_screen
    rts
@next:
    jsr start_stage
@done:
    rts

hurt_player:
    lda invuln_t
    bne @done
    lda #RULE_INVULN
    sta invuln_t
    lda #4
    jsr spc_play_sfx
    dec hp
    bne @done
    dec lives
    beq @go
    lda #RULE_PLAYER_HP
    sta hp
    rts
@go:
    lda #ST_GAMEOVER
    sta state
    jsr bg3_clear
    lda #11
    sta tmp0
    lda #12
    sta tmp1
    lda #1
    sta tmp2
    lda #.bankbyte(STR_GAMEOVER)
    sta ptr_bank
    ldx #.loword(STR_GAMEOVER)
    stx ptr_lo
    jsr bg3_puts
@done:
    rts

add_score_10:
    rep #$20
    .a16
    lda score_lo
    clc
    adc #10
    sta score_lo
    sep #$20
    .a8
    rts

add_score_50:
    rep #$20
    .a16
    lda score_lo
    clc
    adc #50
    sta score_lo
    sep #$20
    .a8
    rts

; --- Projectiles ---
spawn_player_shot:
    ldx #$0000
@find:
    lda proj_act, x
    beq @use
    inx
    cpx #MAX_PROJ
    bne @find
.if CFG_SHMUP
    clc
.endif
    rts
@use:
    lda #1
    sta proj_act, x
    lda px_lo
    sta proj_x_lo, x
    lda px_hi
    sta proj_x_hi, x
    lda py_lo
    sta proj_y, x
    lda facing
    bne @l
.if MECH_ABILITY = AB_CHARGE_SHOT
    lda #6
.else
    lda #4
.endif
    bra @sv
@l:
.if MECH_ABILITY = AB_CHARGE_SHOT
    lda #$FA
.else
    lda #$FC
.endif
@sv:
    sta proj_vx, x
    stz proj_vy, x
    lda #45
    sta proj_ttl, x
    stz proj_from_e, x
.if CFG_SHMUP
    sec
.endif
    rts

update_projectiles:
    ldx #$0000
@loop:
    lda proj_act, x
    bne :+
    jmp @next
:
    dec proj_ttl, x
    bne :+
    jmp @kill
:
    lda proj_vx, x
    bmi @sub
    clc
    adc proj_x_lo, x
    sta proj_x_lo, x
    bcc @chk_e
    inc proj_x_hi, x
    bra @chk_e
@sub:
    clc
    adc proj_x_lo, x
    sta proj_x_lo, x
    bcs @chk_e
    lda proj_x_hi, x
    beq @kill
    dec proj_x_hi, x
@chk_e:
    lda proj_vy, x
    beq @viewport
    bmi @negative_y
    clc
    adc proj_y, x
    bcs @kill
    bra @store_y
@negative_y:
    clc
    adc proj_y, x
    bcc @kill
@store_y:
    cmp #224
    bcs @kill
    sta proj_y, x
@viewport:
.if CFG_SHMUP
    ; Shots beyond the current viewport cannot damage invisible formations.
    lda proj_x_lo, x
    sta tmp_w0
    lda proj_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    lda tmp_w0
    sec
    sbc cam_x_lo
    cmp #256
    sep #$20
    .a8
    bcs @kill
.endif
    phx
    lda proj_from_e, x
    beq @player_shot
    jsr hit_player_with_proj
    bra @checked
@player_shot:
    jsr hit_enemies_with_proj
@checked:
    plx
    bra @next
@kill:
    stz proj_act, x
@next:
    inx
    cpx #MAX_PROJ
    beq :+
    jmp @loop
:
    rts

hit_enemies_with_proj:
    stx tmp_w2
    lda proj_x_lo, x
    sta tmp_w0
    lda proj_x_hi, x
    sta tmp_w0+1
    lda proj_y, x
    sta tmp1
    ldx #$0000
@el:
    lda ent_kind, x
    bne :+
    jmp @en
:
    lda ent_x_lo, x
    sta tmp_w1
    lda ent_x_hi, x
    sta tmp_w1+1
    lda ent_kind, x
    cmp #ENT_BOSS
    beq @el_boss
    rep #$20
    .a16
    lda tmp_w1
    sec
    sbc tmp_w0
    clc
    adc #12
    cmp #24
    sep #$20
    .a8
    bcs @en_skip
    lda ent_y, x
    sec
    sbc tmp1
    clc
    adc #12
    cmp #24
    bcs @en_skip
    bra @hit
@en_skip:
    jmp @en
@el_boss:
    rep #$20
    .a16
    lda tmp_w1
    sec
    sbc tmp_w0
    clc
    adc #28
    cmp #40
    sep #$20
    .a8
    bcs @en_skip
    lda ent_y, x
    sec
    sbc tmp1
    clc
    adc #28
    cmp #40
    bcs @en_skip
@hit:
    ; Hit!
    ldy tmp_w2
    lda #0
    sta proj_act, y
    lda ent_kind, x
    cmp #ENT_BOSS
    bne @normal_hit
    dec ent_hp, x
    jsr boss_sync_hit
    lda #4
    jsr spc_play_sfx
    lda boss_hp
    bne @hit_done
    stz ent_kind, x
    jsr add_score_50
    bra @hit_done
@normal_hit:
    dec ent_hp, x
.if MECH_ABILITY = AB_CHARGE_SHOT
    lda ent_hp, x
    beq @nchg_done
    dec ent_hp, x
@nchg_done:
.endif
    lda ent_hp, x
    beq @normal_kill
.if MECH_ENEMY_COMBAT
    jsr enemy_stagger
    lda #4
    jsr spc_play_sfx
.endif
    bra @hit_done
@normal_kill:
    stz ent_kind, x
    jsr add_score_10
.if MECH_DROP_KILL
    jsr add_score_10
    lda hp
    cmp #RULE_PLAYER_HP
    bcs @drop_done
    inc hp
@drop_done:
.endif
    lda #4
    jsr spc_play_sfx
@hit_done:
    rts                  ; one projectile can hit exactly one enemy
@en:
    inx
    cpx #MAX_ENTS
    beq @el_done
    jmp @el
@el_done:
    rts

; Enemy bullets cannot damage their own side. Use full world coordinates.
hit_player_with_proj:
    lda proj_x_lo, x
    sta tmp_w0
    lda proj_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    lda tmp_w0
    sec
    sbc px_lo
    clc
    adc #10
    cmp #20
    sep #$20
    .a8
    bcs @done
    lda proj_y, x
    sec
    sbc py_lo
    clc
    adc #10
    cmp #20
    bcs @done
    stz proj_act, x
    jsr hurt_player
@done:
    rts

; A turret uses a bounded projectile pool, with slot 0 reserved for the
; player. Legacy turrets fire every 64 updates; authored turrets telegraph.
turret_fire:
.if MECH_ENEMY_COMBAT
    jsr turret_range
    bcs @done
    lda ent_y, x
    sec
    sbc py_lo
    clc
    adc #24
    cmp #48
    bcs @done
    jsr enemy_begin_attack
@done:
    rts
.else
    lda ent_timer, x
    and #$3F
    beq turret_launch
    rts
.endif

; Range is full world X, not an unsigned low-byte wrap.
turret_range:
    lda ent_x_lo, x
    sta tmp_w0
    lda ent_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    lda px_lo
    sec
    sbc tmp_w0
    clc
    adc #192
    cmp #384
    sep #$20
    .a8
    rts

turret_launch:
    jsr turret_range
    bcs @done
    ldy #1
@slot:
    lda proj_act, y
    beq @fire
    iny
    cpy #MAX_PROJ
    bne @slot
    rts
@fire:
    lda #1
    sta proj_act, y
    sta proj_from_e, y
    lda ent_x_lo, x
    sta proj_x_lo, y
    lda ent_x_hi, x
    sta proj_x_hi, y
    lda ent_y, x
    sta proj_y, y
    rep #$20
    .a16
    lda px_lo
    cmp tmp_w0
    sep #$20
    .a8
    bcc @left
    lda #3
    bra @speed
@left:
    lda #$FD
@speed:
    sta proj_vx, y
    lda #0
    sta proj_vy, y
    lda #64
    sta proj_ttl, y
@done:
    rts

; --- Entities (Walkers, Flyers, Jumpers, Turrets, 32x32 Boss) ---
update_entities:
    ldx #$0000
@loop:
    lda ent_kind, x
    bne :+
    jmp @next
:
.if MECH_ENEMY_COMBAT
    cmp #ENT_BOSS
    beq @behavior
    jsr enemy_action_tick
    bcc @behavior
    beq :+
    ; The only authored platformer ranged attacker is a turret.
    jsr turret_launch
:
    jmp @next
@behavior:
    lda ent_kind, x
.endif
    inc ent_timer, x
    cmp #ENT_FLYER
    bne :+
    jmp @flyer
:
    cmp #ENT_BOSS
    bne :+
    jmp @boss
:
    cmp #ENT_TURRET
    bne :+
    jsr turret_fire
.if MECH_ENEMY_COMBAT
    jmp @next
.else
    jmp @col_p
.endif
:
    cmp #ENT_JUMPER
    bne @walker
    ; Triangle hop anchored at the authored spawn; never accumulates Y drift.
    lda ent_timer, x
    and #$1F
    cmp #16
    bcc @hop
    eor #$1F
@hop:
    sta tmp0
    lda ent_state, x
    sec
    sbc tmp0
    bcs :+
    lda #0
:
    sta ent_y, x
    jmp @col_p
@walker:
    ; Walk at one pixel per two updates using full world coordinates.
    ; Reverse at level boundaries rather than wrapping across a page.
    lda ent_timer, x
    and #$01
    bne @walk_done
    lda ent_dir, x
    bne @wl
    lda ent_x_lo, x
    sta tmp_w0
    lda ent_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    inc tmp_w0
    lda lvl_width
    and #$00FF
    dec a
    asl a
    asl a
    asl a
    asl a
    cmp tmp_w0
    sep #$20
    .a8
    bcc @turn_left
    lda tmp_w0
    sta ent_x_lo, x
    lda tmp_w0+1
    sta ent_x_hi, x
    lda ent_timer, x
    cmp #64
    bcc @walk_done
@turn_left:
    lda #1
    sta ent_dir, x
    stz ent_timer, x
    bra @walk_done
@wl:
    lda ent_x_lo, x
    ora ent_x_hi, x
    beq @turn_right
    lda ent_x_lo, x
    bne :+
    dec ent_x_hi, x
:
    dec ent_x_lo, x
    lda ent_timer, x
    cmp #64
    bcc @walk_done
@turn_right:
    stz ent_dir, x
    stz ent_timer, x
@walk_done:
    jmp @col_p
@flyer:
    lda ent_timer, x
    and #$20
    beq @fu
    lda ent_timer, x
    and #$03
    bne @col_p
    inc ent_y, x
    bra @col_p
@fu:
    lda ent_timer, x
    and #$03
    bne @col_p
    dec ent_y, x
    bra @col_p
@boss:
    lda ent_x_lo, x
    sta tmp_w0
    lda ent_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    lda tmp_w0
    sec
    sbc cam_x_lo
    cmp #256
    sep #$20
    .a8
    bcs @boss_move
    jsr boss_tick
@boss_move:
    lda ent_timer, x
    and #$01
    bne @col_p
    lda ent_timer, x
    and #$40
    beq @bu
    inc ent_y, x
    bra @col_p
@bu:
    dec ent_y, x
@col_p:
    ; Full world X: adjacent sprites can overlap across a 256px page.
    lda ent_x_lo, x
    sta tmp_w0
    lda ent_x_hi, x
    sta tmp_w0+1
    lda ent_kind, x
    cmp #ENT_BOSS
    beq @cp_boss
    rep #$20
    .a16
    lda tmp_w0
    sec
    sbc px_lo
    clc
    adc #10
    cmp #20
    sep #$20
    .a8
    bcs @next
    lda ent_y, x
    sec
    sbc py_lo
    clc
    adc #10
    cmp #20
    bcs @next
    bra @cp_hurt
@cp_boss:
    rep #$20
    .a16
    lda tmp_w0
    sec
    sbc px_lo
    clc
    adc #26
    cmp #36
    sep #$20
    .a8
    bcs @next
    lda ent_y, x
    sec
    sbc py_lo
    clc
    adc #26
    cmp #36
    bcs @next
@cp_hurt:
    phx
    jsr hurt_player
    plx
    lda state
    cmp #ST_PLAY
    bne @ended
@next:
    inx
    cpx #MAX_ENTS
    beq :+
    jmp @loop
:
@ended:
    rts

; --- Load Level into WRAM and stream initial 32 columns into VRAM ---
load_level:
    jsr boss_reset
    stz patch_count             ; discard mutations to the old stage's tilemap
    jsr load_stage_rules
    ; Clear entities & projectiles.
    ldx #$0000
@ce:
    stz ent_kind, x
    stz ent_action, x
    stz ent_action_t, x
    inx
    cpx #MAX_ENTS
    bne @ce
    ldx #$0000
@cp:
    stz proj_act, x
    inx
    cpx #MAX_PROJ
    bne @cp

    ; Look up stage metadata.
    lda cur_level
    tax8
    lda f:STAGE_WIDTH, x
    sta lvl_width
    lda f:STAGE_START_X, x
    sta tmp0
    asl a
    asl a
    asl a
    asl a
    sta px_lo
    sta check_x
    lda tmp0
    lsr a
    lsr a
    lsr a
    lsr a
    sta px_hi
    sta check_x_hi
    lda f:STAGE_START_Y, x
    asl a
    asl a
    asl a
    asl a
    sta py_lo
    sta check_y
    stz py_hi
    stz vy_lo
    stz vy_hi
    stz cam_x_lo
    stz cam_x_hi
    stz cam_col_prev
    lda f:STAGE_HAS_BOSS, x
    sta lvl_has_boss

    ; Copy stage grid from ROM to LEVEL_GRID ($7E:2000).
    lda cur_level
    asl a
    tax8
    rep #$20
    .a16
    lda f:STAGE_GRID_PTR, x
    sta ptr_lo
    sep #$20
    .a8
    lda #.bankbyte(STAGE_GRID_0)
    sta ptr_bank
    lda lvl_width
    sta WRMPYA
    lda #14
    sta WRMPYB
    nop
    nop
    nop
    nop
    ldy #$0000
@cg:
    lda [ptr_lo], y
    tyx
    sta f:LEVEL_GRID, x
    iny
    cpy $4216
    bne @cg

    ; Load entity spawns.
    lda cur_level
    tax8
    lda f:STAGE_ENT_CNT, x
    sta tmp0
    beq @no_ents
    lda cur_level
    asl a
    tax8
    rep #$20
    .a16
    lda f:STAGE_ENT_PTR, x
    sta ptr_lo
    sep #$20
    .a8
    ldx #$0000
    ldy #$0000
@le:
    lda [ptr_lo], y
    sta ent_kind, x
    iny
    lda [ptr_lo], y
    ; pixel_x = col * 16
    sta tmp1
    asl a
    asl a
    asl a
    asl a
    sta ent_x_lo, x
    lda tmp1
    lsr a
    lsr a
    lsr a
    lsr a
    sta ent_x_hi, x
    iny
    lda [ptr_lo], y
    asl a
    asl a
    asl a
    asl a
    sta ent_y, x
    sta ent_state, x
    iny
    lda ent_kind, x
    cmp #ENT_BOSS
    bne @nhp
    jsr boss_spawn
    bra @ent_n
@nhp:
    lda stage_enemy_hp
    sta ent_hp, x
@ent_n:
    stz ent_dir, x
    stz ent_timer, x
    inx
    cpx #MAX_ENTS
    beq @no_ents
    dec tmp0
    bne @le
@no_ents:
.if !CFG_SHMUP
    lda state
    cmp #ST_PLAY
    bne :+
    jsr position_camera
    rep #$20
    .a16
    lda cam_x_lo
    lsr a
    lsr a
    lsr a
    lsr a
    sep #$20
    .a8
    sta cam_col_prev
:
.endif
    ; Disable NMI/HDMA during forced-blank VRAM upload so lag_count stays 0.
level_force_blank:
    stz NMITIMEN
    stz HDMAEN
    lda #$80
    sta INIDISP
    jsr apply_stage_visuals
    stz col_q_dirty
    stz patch_count
    lda cam_col_prev
    sta tmp3
@init_col:
    lda tmp3
    cmp lvl_width
    bcs @init_done
    jsr write_bg1_col_now
    inc tmp3
    lda tmp3
    cmp #32
    bne @init_col
@init_done:
    lda brightness
    sta INIDISP
    bit RDNMI
    lda #1
    sta frame_ready
    lda #$81
    sta NMITIMEN
    rts

; Write metatile column (A = col) into COL_BUF_L/R, set col_q_vram/col_q_vram2.
build_col_buf:
    sta tmp0            ; metatile col
    ; tx = (col * 2) & 63
    asl a
    and #63
    sta tmp1
    cmp #32
    bcc @left_nt
    sec
    sbc #32
    rep #$20
    .a16
    and #$00FF
    clc
    adc #(VRAM_BG1_MAP + $0400)
    sta col_q_vram
    inc a
    sta col_q_vram2
    sep #$20
    .a8
    bra @fill
@left_nt:
    rep #$20
    .a16
    and #$00FF
    clc
    adc #VRAM_BG1_MAP
    sta col_q_vram
    inc a
    sta col_q_vram2
    sep #$20
    .a8
@fill:
    ldy #$0000          ; row (0..13)
    ldx #$0000          ; byte offset into COL_BUF_L/R
@rloop:
    tya
    sta WRMPYA
    lda lvl_width
    sta WRMPYB
    nop
    nop
    nop
    nop
    rep #$20
    .a16
    lda $4216
    sta tmp_w0
    lda tmp0
    and #$00FF
    clc
    adc tmp_w0
    stx tmp_w2
    tax
    sep #$20
    .a8
    lda f:LEVEL_GRID, x
    rep #$20
    .a16
    and #$00FF
    asl a
    asl a
    asl a
    tax
    lda f:MT_TILES, x
    sta tmp_w0
    lda f:MT_TILES+2, x
    sta tmp_w1
    lda f:MT_TILES+4, x
    ldx tmp_w2
    sta COL_BUF_L+2, x
    lda tmp_w0
    sta COL_BUF_L, x
    lda tmp_w1
    sta COL_BUF_R, x
    ; Fetch BR cleanly.
    sep #$20
    .a8
    tya
    sta WRMPYA
    lda lvl_width
    sta WRMPYB
    nop
    nop
    nop
    nop
    rep #$20
    .a16
    lda $4216
    sta tmp_w0
    lda tmp0
    and #$00FF
    clc
    adc tmp_w0
    tax
    sep #$20
    .a8
    lda f:LEVEL_GRID, x
    rep #$20
    .a16
    and #$00FF
    asl a
    asl a
    asl a
    tax
    lda f:MT_TILES+6, x
    ldx tmp_w2
    sta COL_BUF_R+2, x
    inx
    inx
    inx
    inx
    sep #$20
    .a8
    iny
    cpy #14
    beq :+
    jmp @rloop
:
    rts

; Queue a single changed metatile in the 32-column ring map. At most one
; ceiling bump and one item pickup can occur in each gameplay update, so two
; slots suffice. Unlike a whole-column refresh this never replaces the camera
; streaming upload at a column boundary. A=new tile, tmp_w1=col, tmp2=row.
queue_metatile_patch:
    pha
    lda patch_count
    cmp #2
    bcc @slot
    pla
    rts
@slot:
    tax8
    pla
    asl a
    asl a
    asl a
    sta patch_tile, x
    lda tmp_w1
    and #$1F
    asl a
    cmp #32
    bcc @left
    sec
    sbc #32
    sta tmp_w0
    lda #>(VRAM_BG1_MAP+$0400)
    bra @bank
@left:
    sta tmp_w0
    lda #>VRAM_BG1_MAP
@bank:
    sta tmp_w0+1
    lda tmp2
    rep #$20
    .a16
    and #$00FF
    asl a
    asl a
    asl a
    asl a
    asl a
    asl a                       ; metatile row * 64 tilemap words
    clc
    adc tmp_w0
    sep #$20
    .a8
    sta patch_addr_lo, x
    xba
    sta patch_addr_hi, x
    inc patch_count             ; publish only after all fields are initialized
    rts

queue_bg1_col:
    jsr build_col_buf
    lda #1
    sta col_q_dirty
    rts

write_bg1_col_now:
    jsr build_col_buf
    lda #$81
    sta VMAIN
    ldx col_q_vram
    stx VMADDL
    ldx #$0000
@wl:
    lda COL_BUF_L, x
    sta VMDATAL
    lda COL_BUF_L+1, x
    sta VMDATAH
    inx
    inx
    cpx #56
    bne @wl
    ldx col_q_vram2
    stx VMADDL
    ldx #$0000
@wr:
    lda COL_BUF_R, x
    sta VMDATAL
    lda COL_BUF_R+1, x
    sta VMDATAH
    inx
    inx
    cpx #56
    bne @wr
    lda #$80
    sta VMAIN
    rts

; --- HUD ---
draw_play_hud:
    jsr bg3_clear
.if CFG_ARCADE
    jmp arcade_hud
.else
    lda #1
    sta tmp0
    lda #1
    sta tmp1
    lda #4
    sta tmp2
    lda #.bankbyte(STR_HUD_LBL)
    sta ptr_bank
    ldx #.loword(STR_HUD_LBL)
    stx ptr_lo
    jsr bg3_puts
    rts
.endif

update_play_hud_dynamic:
    ; HP hearts at col 4..8 row 1.
    lda #1
    sta tmp1
    lda #0
    sta tmp3
@hloop:
    lda tmp3
    clc
    adc #4
    sta tmp0
    rep #$20
    .a16
    lda tmp0
    and #$00FF
    clc
    adc #32
    asl a
    tax
    sep #$20
    .a8
    lda tmp3
    cmp hp
    bcc @hfull
    lda #97
    bra @hput
@hfull:
    lda #96
@hput:
    sta BG3_MAP_BUF, x
    lda #$24            ; BG3 Pal 1 (crimson heart) + priority
    sta BG3_MAP_BUF+1, x
    inc tmp3
    lda tmp3
    cmp #RULE_PLAYER_HP
    bne @hloop

    ; Stage number at col 16, row 1.
    lda #16
    sta tmp0
    lda #1
    sta tmp1
    lda #0
    sta tmp2
    lda cur_level
    inc a
    jsr bg3_put_u8_2d

    ; Score hex at col 24, row 1.
    lda #24
    sta tmp0
    lda #1
    sta tmp1
    lda #4
    sta tmp2
    lda score_lo
    sta tmp_w1
    lda score_hi
    sta tmp_w1+1
    jsr bg3_put_hex4
    jsr draw_stage_goal
.if CFG_SHMUP
    jsr shmup_hud
.endif
    jsr boss_hud
    rts

; --- Render all sprites via OAM shadow buffer ---
render_sprites:
    jsr oam_clear
    ; Player sprite (16x16). Blink when invulnerable.
    lda invuln_t
    and #$04
    bne @skip_p
    rep #$20
    .a16
    lda px_lo
    sec
    sbc cam_x_lo
    sep #$20
    .a8
    sta tmp0
    xba
    and #$01
    pha
    lda py_lo
    sta tmp1
    ; Pick animation frame (0/2/4).
    lda slash_t
    beq @walk_f
    lda #$04
    bra @p_tile
@walk_f:
    lda anim_p_fr
    beq @f0
    lda #$02
    bra @p_tile
@f0:
    lda #$00
@p_tile:
    sta tmp2
    lda #$20            ; priority 2, pal 0
    ldx facing
    cpx #1
    bne @no_hf
    ora #$40            ; H-flip
@no_hf:
    sta tmp3
    pla
    jsr oam_push_16
@skip_p:

    ; Slash/spark VFX when slashing.
    lda slash_t
    beq @no_vfx
    rep #$20
    .a16
    lda px_lo
    sec
    sbc cam_x_lo
    ldx facing
    cpx #1
    bne @vr
    sec
    sbc #14
    bra @vok
@vr:
    clc
    adc #14
@vok:
    sep #$20
    .a8
    sta tmp0
    xba
    and #$01
    pha
    lda py_lo
    sta tmp1
    lda #$26
    sta tmp2
    lda #$2A            ; pal 5, priority 2
    sta tmp3
    pla
    jsr oam_push_16
@no_vfx:

    ; Render active enemies & 32x32 boss.
    ldx #$0000
@eloop:
    lda ent_kind, x
    bne :+
    jmp @enext
:
    stx tmp_w1
    lda ent_x_lo, x
    sta tmp_w0
    lda ent_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    lda tmp_w0
    sec
    sbc cam_x_lo
    cmp #256
    bcc :+
    jmp @eskip
:
    sep #$20
    .a8
    sta tmp0
    lda ent_y, x
    sta tmp1
    lda ent_kind, x
    cmp #ENT_BOSS
    beq @eboss
    cmp #ENT_FLYER
    beq @efly
    lda anim_e_fr
    beq @w0
    lda #$08
    bra @wt
@w0:
    lda #$06
@wt:
    sta tmp2
    lda #$22            ; pal 1
.if MECH_ENEMY_COMBAT
    jsr enemy_action_palette
.endif
    sta tmp3
    lda #0
    jsr oam_push_16
    bra @eskip8
@efly:
    lda #$20
    sta tmp2
    lda #$24            ; pal 2
.if MECH_ENEMY_COMBAT
    jsr enemy_action_palette
.endif
    sta tmp3
    lda #0
    jsr oam_push_16
    bra @eskip8
@eboss:
    ; Render 32x32 boss as four 16x16 hardware sprites ($28, $2A, $48, $4A).
    lda #$28
    sta tmp2
    jsr boss_palette
    sta tmp3
    lda #0
    jsr oam_push_16
    lda tmp0
    clc
    adc #16
    sta tmp0
    lda #$2A
    sta tmp2
    lda #0
    jsr oam_push_16
    lda tmp0
    sec
    sbc #16
    sta tmp0
    lda tmp1
    clc
    adc #16
    sta tmp1
    lda #$48
    sta tmp2
    lda #0
    jsr oam_push_16
    lda tmp0
    clc
    adc #16
    sta tmp0
    lda #$4A
    sta tmp2
    lda #0
    jsr oam_push_16
    bra @eskip8
@eskip:
    sep #$20
    .a8
@eskip8:
    ldx tmp_w1
@enext:
    inx
    cpx #MAX_ENTS
    beq :+
    jmp @eloop
:

    ; Render active projectiles.
    ldx #$0000
@ploop:
    lda proj_act, x
    beq @pnext
    stx tmp_w1
    lda proj_x_lo, x
    sta tmp_w0
    lda proj_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    lda tmp_w0
    sec
    sbc cam_x_lo
    cmp #256
    bcs @pskip
    sep #$20
    .a8
    sta tmp0
    lda proj_y, x
    sta tmp1
    lda #$0E
    sta tmp2
    lda proj_from_e, x
    beq @friendly
    lda #$24            ; enemy palette
    bra @shot_color
@friendly:
    lda #$2A
@shot_color:
    sta tmp3
    lda #0
    jsr oam_push_16
    bra @pskip8
@pskip:
    sep #$20
    .a8
@pskip8:
    ldx tmp_w1
@pnext:
    inx
    cpx #MAX_PROJ
    bne @ploop
    rts

.if CFG_SHMUP
.include "shmup.inc"
.endif

; --- Static UI strings (Bank $80 RODATA) ---
.segment "RODATA"
STR_PRESS_START: .byte "PRESS START TO PLAY", 0
STR_CONTINUE:    .byte "B: CONTINUE SAVE", 0
STR_HUD_LBL:     .byte "HP:", "        ", "STG:", "    ", "SC:", 0
STR_VICTORY:     .byte "VICTORY!", 0
STR_GAMEOVER:    .byte "GAME OVER", 0

; --- External ROM data banks generated by src/build.rs ---
.include "data.inc"
