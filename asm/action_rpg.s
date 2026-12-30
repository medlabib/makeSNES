; makeSNES Flagship Engine 2: 65C816 Mode 1 Multi-Room Action-RPG
; BG1: 4bpp room tilemap | BG2: 4bpp canopy/atmosphere | BG3: 2bpp HUD & translucent dialog | HDMA sky
.p816
.smart

.include "config.inc"
.include "snes_registers.inc"
.include "mechanics.inc"

.segment "CODE"
.include "spc_boot.inc"
.include "snes_runtime.inc"
.include "story_runtime.inc"
BOSS_RPG = 1
.include "boss_runtime.inc"
.include "enemy_runtime.inc"
.if CFG_TACTICS
.include "tactics_runtime.inc"
.endif
.if CFG_JRPG
.include "jrpg_runtime.inc"
.endif

game_boot:
    lda #ST_TITLE
    sta state
    lda #0
    sta cur_level
    stz cur_room
    jsr load_stage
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
    beq @t
    cmp #ST_PLAY
    beq @p
    cmp #ST_CUTSCENE
    beq @c
    cmp #ST_WIN
    beq @w
    jmp do_gameover
@t: jmp do_title
@p: jmp do_play
@c: jmp do_cutscene
@w: jmp do_win

do_title:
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
    bra @begin
@start_new:
    stz cur_level
    stz resume_game
    jsr sram_reset_progress
@begin:
    lda #RULE_LIVES
    sta lives
    lda #RULE_PLAYER_HP
    sta hp
    lda #RULE_PLAYER_MP
    sta mp
    stz items_got
    stz shots_fired
    stz interact_cnt
    stz dash_cnt
    stz dialog_open
.if CFG_JRPG
    jsr jrpg_reset_campaign
.elseif CFG_TACTICS
    jsr tactics_reset_campaign
.endif
    lda #1
    jsr spc_play_sfx
    stz cs_after_win
    lda resume_game
    bne @resume
    jsr try_start_cutscene
    bne @done
@resume:
    jsr start_stage
@done:
    jmp main_loop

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
    bcc @next
    jsr show_win_screen
    jmp main_loop
@next:
    jsr start_stage
@wait:
    jmp main_loop

do_win:
    jsr render_sprites
    rep #$20
    .a16
    lda joy1_new
    and #BTN_START
    sep #$20
    .a8
    beq @done
    jsr advance_dialog_page
    bne @done
    lda #ST_TITLE
    sta state
    jsr draw_title_hud
@done:
    jmp main_loop

do_gameover:
    jsr render_sprites
    rep #$20
    .a16
    lda joy1_new
    and #BTN_START
    sep #$20
    .a8
    beq @done
    lda #ST_TITLE
    sta state
    jsr draw_title_hud
@done:
    jmp main_loop

show_win_screen:
    lda #ST_WIN
    sta state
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
    ldx #.loword(STR_VICTORY)
    stx ptr_lo
    jsr bg3_puts
    lda #2
    jsr spc_play_song
    ldx #.loword(STR_END_DEFAULT)
    stx ptr_lo
.if ENDING_COUNT > 0
    ldx #$0000
@ce:
    lda f:END_FREQ, x
    jsr story_check_flag
    beq @next_end
    lda f:END_MIN_SC, x
    beq @pk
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
    bcs @pk
@next_end:
    inx
    cpx #ENDING_COUNT
    bne @ce
    bra @de
@pk:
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
@de:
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
    ldx #.loword(STR_PRESS_START)
    stx ptr_lo
    jsr bg3_puts_centered
    lda sram_valid
    beq @done
    lda #8
    sta tmp0
    lda #17
    sta tmp1
    lda #4
    sta tmp2
    ldx #.loword(STR_CONTINUE)
    stx ptr_lo
    jsr bg3_puts
@done:
    rts

start_stage:
    lda #ST_PLAY
    sta state
    stz dialog_open
    stz cur_room
    stz dash_t
    stz dash_cd
    stz fire_cd
    stz slash_t
    stz invuln_t
    stz anim_p_cd
    stz anim_p_fr
    stz anim_e_cd
    stz anim_e_fr
.if CFG_MOSAIC
    lda #4
    sta mosaic_t
.endif
.if MECH_PROGRESSION
    lda #RULE_PLAYER_MP
    sta mp
.endif
    jsr load_stage
.if CFG_JRPG
    jsr jrpg_stage_init
.elseif CFG_TACTICS
    jsr tactics_stage_init
.endif
    jsr draw_play_hud
    lda cur_level
    tax8
    lda f:STAGE_SONG, x
    jsr spc_play_song
    jsr sram_save
    rts

do_play:
.if MECH_PROGRESSION
    ; Return to the title/checkpoint without retaining unsaved stage changes.
    rep #$20
    .a16
    lda joy1_cur
    and #(BTN_START | BTN_SELECT)
    cmp #(BTN_START | BTN_SELECT)
    sep #$20
    .a8
    bne @keep_playing
    jsr sram_reset_progress
    jsr sram_load
    stz resume_game
    lda #ST_TITLE
    sta state
    jsr draw_title_hud
    lda #0
    jsr spc_play_song
    jmp main_loop
@keep_playing:
.endif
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
    beq @ni
    dec invuln_t
@ni:
    lda fire_cd
    beq @nf
    dec fire_cd
@nf:
    lda dash_cd
    beq @nd
    dec dash_cd
@nd:
    lda slash_t
    beq @ns
    dec slash_t
@ns:
    ; If dialog open, dismiss on A/B/Y/Start.
    lda dialog_open
    beq @active
    lda dlg_timer
    cmp #10
    bcs @dialog_ready
    inc dlg_timer
    bra @r
@dialog_ready:
    rep #$20
    .a16
    lda joy1_new
    and #(BTN_A | BTN_B | BTN_Y | BTN_START)
    sep #$20
    .a8
    beq @r
    jsr advance_dialog_page
    bne @r
    stz dialog_open
    stz dlg_timer
    jsr draw_play_hud
@r:
    jsr render_sprites
    jmp main_loop

@active:
.if CFG_JRPG
    lda jrpg_active
    beq :+
    jsr jrpg_battle_tick
    jmp @render
:
    jsr update_player_rpg
    jsr jrpg_find_encounter
    lda jrpg_active
    bne @render
    jsr check_room_tiles
    lda state
    cmp #ST_PLAY
    bne @render
    jsr jrpg_field_hud
.elseif CFG_TACTICS
    jsr tactics_tick
    lda state
    cmp #ST_PLAY
    bne @render
    lda tac_phase
    bne :+
    jsr check_room_tiles
:
    lda state
    cmp #ST_PLAY
    bne @render
    jsr tactics_hud
.else
    jsr update_player_rpg
    jsr update_projectiles
    lda state
    cmp #ST_PLAY
    bne @render
    jsr update_entities_rpg
    lda state
    cmp #ST_PLAY
    bne @render
    jsr check_room_tiles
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
    jsr update_play_hud_dynamic
.endif
@render:
    jsr render_sprites
    jmp main_loop

update_player_rpg:
    lda #RULE_MOVE_SPEED
    sta tmp0
.if CFG_JRPG = 0
    lda dash_t
    beq @chk_d
    dec dash_t
    lda #RULE_DASH_SPEED
    sta tmp0
    bra @mv
@chk_d:
    lda dash_cd
    bne @mv
    rep #$20
    .a16
    lda joy1_new
    and #(BTN_L | BTN_R)
    sep #$20
    .a8
    beq @mv
    lda #8
    sta dash_t
.if MECH_ABILITY = AB_DASH_ROLL
    lda #16
    sta dash_cd
    lda invuln_t
    cmp #10
    bcs :+
    lda #10
    sta invuln_t
:
.else
    lda #24
    sta dash_cd
.endif
    inc dash_cnt
    lda #3
    jsr spc_play_sfx
.endif

@mv:
    ; 4/8-way movement across current 16x14 room.
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_RIGHT
    sep #$20
    .a8
    beq @ml
    stz facing
    lda tmp0
    jsr try_move_dx_pos
@ml:
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_LEFT
    sep #$20
    .a8
    beq @md
    lda #1
    sta facing
    lda tmp0
    jsr try_move_dx_neg
@md:
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_DOWN
    sep #$20
    .a8
    beq @mu
    lda #2
    sta facing
    lda tmp0
    jsr try_move_dy_pos
@mu:
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_UP
    sep #$20
    .a8
    beq @acts
    lda #3
    sta facing
    lda tmp0
    jsr try_move_dy_neg

@acts:
.if CFG_JRPG = 0
    ; B = sword slash
    rep #$20
    .a16
    lda joy1_new
    and #BTN_B
    sep #$20
    .a8
    beq @chk_magic
    lda #10
    sta slash_t
    inc interact_cnt
    lda #3
    jsr spc_play_sfx
    jsr sword_strike

@chk_magic:
    ; A / X = Magic Bolt
    lda fire_cd
    bne @chk_talk
    rep #$20
    .a16
    lda joy1_new
    and #(BTN_A | BTN_X)
    sep #$20
    .a8
    beq @chk_talk
.if MECH_PROGRESSION
    lda relics
    and #RELIC_RUNE
    beq @chk_talk
    lda mp
    cmp #RULE_MAGIC_COST
    bcc @chk_talk
.endif
    jsr spawn_magic_bolt
    bcc @chk_talk
.if MECH_PROGRESSION
    lda mp
    sec
    sbc #RULE_MAGIC_COST
    sta mp
.endif
.if MECH_ABILITY = AB_MAGIC_BOLT
    lda #10
.else
    lda #14
.endif
    sta fire_cd
    inc shots_fired
    lda #1
    jsr spc_play_sfx

@chk_talk:
    ; Y = interact with NPC / chest
    rep #$20
    .a16
    lda joy1_new
    and #BTN_Y
    sep #$20
    .a8
    beq @done
    jsr try_interact_rpg
@done:
.endif
    rts

try_move_dx_pos:
    sta tmp1
@s:
    lda px_lo
    cmp #240
    bcs @edge_r
    inc px_lo
    jsr check_solid_rpg
    beq @n
    dec px_lo
    rts
@n:
    dec tmp1
    bne @s
    rts
@edge_r:
    lda cur_room
    inc a
    cmp room_cols
    bcs @done
    sta cur_room
    lda #16
    sta px_lo
    jsr upload_active_room
    jsr draw_play_hud
@done:
    rts

try_move_dx_neg:
    sta tmp1
@s:
    lda px_lo
    cmp #16
    bcc @edge_l
    dec px_lo
    jsr check_solid_rpg
    beq @n
    inc px_lo
    rts
@n:
    dec tmp1
    bne @s
    rts
@edge_l:
    lda cur_room
    beq @done
    dec cur_room
    lda #224
    sta px_lo
    jsr upload_active_room
    jsr draw_play_hud
@done:
    rts

try_move_dy_pos:
    sta tmp1
@s:
    lda py_lo
    cmp #200
    bcs @done
    inc py_lo
    jsr check_solid_rpg
    beq @n
    dec py_lo
    rts
@n:
    dec tmp1
    bne @s
@done:
    rts

try_move_dy_neg:
    sta tmp1
@s:
    lda py_lo
    cmp #24
    bcc @done
    dec py_lo
    jsr check_solid_rpg
    beq @n
    inc py_lo
    rts
@n:
    dec tmp1
    bne @s
@done:
    rts

; Compute LEVEL_GRID index for room-local pixel (px_lo+8, py_lo+8).
grid_idx_player:
    lda cur_room
    asl a
    asl a
    asl a
    asl a
    sta tmp2            ; room col base
    lda px_lo
    clc
    adc #8
    lsr a
    lsr a
    lsr a
    lsr a
    clc
    adc tmp2
    sta tmp_w0          ; world col
    stz tmp_w0+1
    lda py_lo
    clc
    adc #8
    lsr a
    lsr a
    lsr a
    lsr a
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
    clc
    adc tmp_w0
    tax
    sep #$20
    .a8
    lda f:LEVEL_GRID, x
    rts

check_solid_rpg:
    jsr grid_idx_player
    cmp #MT_GROUND_TOP
    beq @yes
    cmp #MT_GROUND_FILL
    beq @yes
    cmp #MT_TREE
    beq @yes
    cmp #MT_WATER
    beq @yes
    cmp #MT_SEAL
    beq @yes
    cmp #MT_DOOR
    beq @door
    lda #0
    rts
@door:
    lda keys
    beq @yes
    dec keys
    lda #MT_EMPTY
    sta f:LEVEL_GRID, x
    ; The forced-blank room upload uses every scratch byte. Preserve the
    ; movement speed and pixel-step counter so opening a door cannot lurch.
    lda tmp0
    pha
    lda tmp1
    pha
    jsr upload_active_room
    pla
    sta tmp1
    pla
    sta tmp0
    lda #5
    jsr spc_play_sfx
    lda #0
    rts
@yes:
    lda #1
    rts

sword_strike:
    lda px_lo
    sta tmp0
    lda py_lo
    sta tmp1
    ldx #$0000
@loop:
    lda ent_kind, x
    bne :+
    jmp @next
:
    cmp #ENT_NPC
    bne :+
    jmp @next
:
    cmp #ENT_KEY
    bne :+
    jmp @next
:
    lda ent_room, x
    cmp cur_room
    bne @next_tramp
    lda ent_kind, x
    cmp #ENT_BOSS
    beq @chk_boss
    bra @chk_reg
@next_tramp:
    jmp @next
@chk_reg:
    lda ent_x_lo, x
    sec
    sbc tmp0
.if MECH_ABILITY = AB_SPIN_SLASH
    clc
    adc #32
    cmp #64
.else
    clc
    adc #24
    cmp #48
.endif
    bcs @next_tramp
    lda ent_y, x
    sec
    sbc tmp1
.if MECH_ABILITY = AB_SPIN_SLASH
    clc
    adc #32
    cmp #64
.else
    clc
    adc #24
    cmp #48
.endif
    bcs @next_tramp
    bra @hit
@chk_boss:
    lda ent_x_lo, x
    sec
    sbc tmp0
.if MECH_ABILITY = AB_SPIN_SLASH
    clc
    adc #48
    cmp #80
.else
    clc
    adc #40
    cmp #64
.endif
    bcs @next_tramp
    lda ent_y, x
    sec
    sbc tmp1
.if MECH_ABILITY = AB_SPIN_SLASH
    clc
    adc #48
    cmp #80
.else
    clc
    adc #40
    cmp #64
.endif
    bcs @next_tramp
@hit:
    dec ent_hp, x
    lda ent_kind, x
    cmp #ENT_BOSS
    bne @normal_hit
    jsr boss_sync_hit
    bra @nb
@normal_hit:
.if MECH_ABILITY = AB_SPIN_SLASH
    lda ent_hp, x
    beq @spin_done
    dec ent_hp, x
@spin_done:
.endif
.if MECH_PROGRESSION
    lda relics
    and #RELIC_BLADE
    beq @base_damage
    lda ent_hp, x
    beq @base_damage
    dec ent_hp, x
@base_damage:
.endif
.if MECH_ENEMY_COMBAT
    lda ent_hp, x
    beq @nb
    jsr enemy_stagger
.endif
@nb:
    lda ent_hp, x
    bne @hit_only
    stz ent_kind, x
    jsr add_score_25
.if MECH_DROP_KILL
    jsr add_score_25
    lda hp
    cmp #RULE_PLAYER_HP
    bcs @hit_only
    inc hp
.endif
@hit_only:
    lda #4
    jsr spc_play_sfx
@next:
    inx
    cpx #MAX_ENTS
    beq @sw_done
    jmp @loop
@sw_done:
    rts

try_interact_rpg:
    inc interact_cnt
.if MECH_PROGRESSION
    jsr grid_idx_player
    cmp #MT_SWITCH
    bne :+
    jmp activate_switch
:
    cmp #MT_SHRINE
    bne :+
    jmp restore_shrine
:
.endif
    ; Check nearby NPC entity first.
    ldx #$0000
@nl:
    lda ent_kind, x
    cmp #ENT_NPC
    bne @nn
    lda ent_room, x
    cmp cur_room
    bne @nn
    lda ent_x_lo, x
    sec
    sbc px_lo
    clc
    adc #24
    cmp #48
    bcs @nn
    lda ent_y, x
    sec
    sbc py_lo
    clc
    adc #24
    cmp #48
    bcs @nn
    jsr open_npc_dialog
    rts
@nn:
    inx
    cpx #MAX_ENTS
    bne @nl
    ; Check chest tile.
    jsr grid_idx_player
    cmp #MT_CHEST
    bne @done
    lda #MT_CHEST_OPEN
    sta f:LEVEL_GRID, x
    inc items_got
    jsr count_stage_pickup
    inc keys
    jsr add_score_25
    jsr upload_active_room
    lda #2
    jsr spc_play_sfx
@done:
    rts

.if MECH_PROGRESSION
activate_switch:
    lda #MT_SWITCH_ON
    sta f:LEVEL_GRID, x
    lda #1
    sta switch_on
    ; One authored switch opens all linked seals, including other rooms.
    lda lvl_width
    sta WRMPYA
    lda #14
    sta WRMPYB
    nop
    nop
    nop
    nop
    ldx $4216
@scan:
    dex
    lda f:LEVEL_GRID, x
    cmp #MT_SEAL
    bne @next
    lda #MT_EMPTY
    sta f:LEVEL_GRID, x
@next:
    cpx #0
    bne @scan
    jsr upload_active_room
    lda #5
    jsr spc_play_sfx
    rts

restore_shrine:
    lda hp
    cmp #RULE_PLAYER_HP
    bne @use
    lda mp
    cmp #RULE_PLAYER_MP
    beq @done
@use:
    lda #RULE_PLAYER_HP
    sta hp
    lda #RULE_PLAYER_MP
    sta mp
    lda #MT_EMPTY
    sta f:LEVEL_GRID, x
    jsr upload_active_room
    lda #2
    jsr spc_play_sfx
@done:
    rts
.endif

open_npc_dialog:
    ldx #.loword(STR_NPC_DEFAULT)
    stx ptr_lo
.if DIALOG_COUNT > 0
    ldx #$0000
@dl:
    lda f:DLG_ROOM, x
    cmp #$FF
    beq @rk
    cmp cur_room
    bne @dn
@rk:
    lda f:DLG_FREQ, x
    jsr story_check_flag
    beq @dn
    lda f:DLG_FSET, x
    cmp #$FF
    beq @selected
    jsr story_check_flag
    bne @dn
@selected:
    lda f:DLG_FSET, x
    jsr story_set_flag
    txa
    asl a
    tax8
    rep #$20
    .a16
    lda f:DLG_PTR, x
    sta ptr_lo
    sep #$20
    .a8
    bra @show
@dn:
    inx
    cpx #DIALOG_COUNT
    bne @dl
.endif
@show:
    lda #.bankbyte(STR_TITLE)
    sta ptr_bank
    stz dlg_timer
    jsr draw_dialog_box
    rts

check_room_tiles:
    jsr grid_idx_player
.if MECH_PROGRESSION
    cmp #MT_RUNE
    bne :+
    lda #RELIC_RUNE
    bra @relic
:
    cmp #MT_BLADE
    bne :+
    lda #RELIC_BLADE
    bra @relic
:
    cmp #MT_WARD
    bne @item
    lda #RELIC_WARD
@relic:
    ora relics
    sta relics
    lda #MT_EMPTY
    sta f:LEVEL_GRID, x
    jsr upload_active_room
    lda #2
    jsr spc_play_sfx
    rts
@item:
.endif
    cmp #MT_ITEM
    bne @chk_exit
    lda #MT_EMPTY
    sta f:LEVEL_GRID, x
    inc items_got
    jsr count_stage_pickup
    jsr add_score_25
.if MECH_HEAL_PICKUP
    lda hp
    cmp #RULE_PLAYER_HP
    bcs @hp_ok
    inc hp
@hp_ok:
.endif
    jsr upload_active_room
    lda #2
    jsr spc_play_sfx
    rts
@chk_exit:
    cmp #MT_EXIT
    bne @done
    lda stage_items
    cmp stage_goal
    bcc @done
.if MECH_PROGRESSION
    lda relics
    and stage_relic_goal
    cmp stage_relic_goal
    bne @done
.endif
.if CFG_JRPG
    lda jrpg_remaining
    bne @done
.elseif CFG_TACTICS
    lda tac_remaining
    bne @done
.endif
    lda lvl_has_boss
    beq @adv
    lda boss_hp
    bne @done
@adv:
    inc cur_level
    lda cur_level
    sta cs_after_win
    lda #5
    jsr spc_play_sfx
    jsr try_start_cutscene
    bne @done
    lda cur_level
    cmp #LEVEL_COUNT
    bcc @ns
    jsr show_win_screen
    rts
@ns:
    jsr start_stage
@done:
    rts

spawn_magic_bolt:
    ldx #$0000
@f:
    lda proj_act, x
    beq @u
    inx
    cpx #MAX_PROJ
    bne @f
    clc
    rts
@u:
    lda #1
    sta proj_act, x
    stz proj_from_e, x
    lda cur_room
    sta proj_room, x
    lda px_lo
    sta proj_x_lo, x
    lda py_lo
    sta proj_y, x
    stz proj_vx, x
    stz proj_vy, x
    lda facing
    beq @r
    cmp #1
    beq @l
    cmp #2
    beq @d
    lda #$FC
    sta proj_vy, x
    bra @ttl
@r: lda #4
    sta proj_vx, x
    bra @ttl
@l: lda #$FC
    sta proj_vx, x
    bra @ttl
@d: lda #4
    sta proj_vy, x
@ttl:
    lda #40
    sta proj_ttl, x
    sec
    rts

update_projectiles:
    ldx #0
@loop:
    lda proj_act, x
    bne :+
    jmp @next
:
    lda proj_room, x
    cmp cur_room
    beq :+
    jmp @kill
:
    dec proj_ttl, x
    bne :+
    jmp @kill
:
    lda proj_vx, x
    bmi @neg_x
    clc
    adc proj_x_lo, x
    bcc @store_x
    jmp @kill
@neg_x:
    clc
    adc proj_x_lo, x
    bcs @store_x
    jmp @kill
@store_x:
    sta proj_x_lo, x
    lda proj_vy, x
    bmi @neg_y
    clc
    adc proj_y, x
    bcc @store_y
    jmp @kill
@neg_y:
    clc
    adc proj_y, x
    bcs @store_y
    jmp @kill
@store_y:
    cmp #224
    bcc :+
    jmp @kill
:
    sta proj_y, x
    lda proj_from_e, x
    beq @player_shot
    ; Enemy bolts are never tested against NPCs or other enemies.
    lda proj_x_lo, x
    sec
    sbc px_lo
    clc
    adc #10
    cmp #20
    bcc :+
    jmp @next
:
    lda proj_y, x
    sec
    sbc py_lo
    clc
    adc #10
    cmp #20
    bcc :+
    jmp @next
:
    stz proj_act, x
    phx
    jsr hurt_player_rpg
    plx
    jmp @next
@player_shot:
    phx
    stx tmp_w2
    ldx #0
@el:
    lda ent_kind, x
    beq @en_skip
    cmp #ENT_NPC
    beq @en_skip
    cmp #ENT_KEY
    beq @en_skip
    lda ent_room, x
    cmp cur_room
    beq @el_ok
@en_skip:
    jmp @en
@el_ok:
    ldy tmp_w2
    lda ent_kind, x
    cmp #ENT_BOSS
    beq @pb_boss
    lda ent_x_lo, x
    sec
    sbc proj_x_lo, y
    clc
    adc #12
    cmp #24
    bcs @en_skip
    lda ent_y, x
    sec
    sbc proj_y, y
    clc
    adc #12
    cmp #24
    bcs @en_skip
    bra @p_hit
@pb_boss:
    lda ent_x_lo, x
    sec
    sbc proj_x_lo, y
    clc
    adc #28
    cmp #40
    bcs @en_skip
    lda ent_y, x
    sec
    sbc proj_y, y
    clc
    adc #28
    cmp #40
    bcs @en_skip
@p_hit:
    lda #0
    sta proj_act, y
    dec ent_hp, x
    lda ent_kind, x
    cmp #ENT_BOSS
    bne @normal_hit
    jsr boss_sync_hit
    bra @nb
@normal_hit:
.if MECH_ENEMY_COMBAT
    lda ent_hp, x
    beq @nb
    jsr enemy_stagger
.endif
@nb:
    lda ent_hp, x
    bne @hit_done
    stz ent_kind, x
    jsr add_score_25
.if MECH_DROP_KILL
    jsr add_score_25
    lda hp
    cmp #RULE_PLAYER_HP
    bcs @pd_ok
    inc hp
@pd_ok:
.endif
@hit_done:
    lda #4
    jsr spc_play_sfx
    bra @shot_done
@en:
    inx
    cpx #MAX_ENTS
    beq @shot_done
    jmp @el
@shot_done:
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

; Common contact/projectile damage, preserving the original life contract.
hurt_player_rpg:
    lda invuln_t
    bne @done
.if MECH_PROGRESSION
    lda relics
    and #RELIC_WARD
    beq @normal
    lda #72
    bra @shield
@normal:
.endif
    lda #RULE_INVULN
@shield:
    sta invuln_t
    lda #4
    jsr spc_play_sfx
    dec hp
    bne @done
    dec lives
    beq @go
    lda #RULE_PLAYER_HP
    sta hp
.if MECH_PROGRESSION
    lda #RULE_PLAYER_MP
    sta mp
.endif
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

update_entities_rpg:
    ldx #$0000
@loop:
    lda ent_kind, x
    bne :+
    jmp @next
:
    lda ent_room, x
    cmp cur_room
    beq :+
    jmp @next
:
    lda ent_kind, x
    cmp #ENT_KEY
    bne :+
    jmp @chk_key
:
    cmp #ENT_NPC
    bne :+
    jmp @next
:
.if MECH_ENEMY_COMBAT
    cmp #ENT_BOSS
    beq @behavior
    jsr enemy_action_tick
    bcc @idle
    beq @skip_action
    ; A guard's windup commits it to a position, not guaranteed damage.
    lda #18
    jsr guard_range
    bcs @skip_action
    phx
    jsr hurt_player_rpg
    plx
    lda state
    cmp #ST_PLAY
    beq @skip_action
    rts
@skip_action:
    jmp @next
@idle:
    lda ent_kind, x
    cmp #ENT_JUMPER
    bne @behavior
    lda #18
    jsr guard_range
    bcs @guard_move
    jsr enemy_begin_attack
    jmp @next
@guard_move:
    inc ent_timer, x
    lda ent_timer, x
    and #$03
    bne @skip_action
    jsr move_rpg_enemy
    jmp @next
@behavior:
    lda ent_kind, x
.endif
    inc ent_timer, x
    cmp #ENT_BOSS
    bne :+
    jsr boss_tick
:
    lda ent_timer, x
    and #$03
    bne @chk_hit
    jsr move_rpg_enemy
@chk_hit:
    lda ent_x_lo, x
    sec
    sbc px_lo
    clc
    adc #10
    cmp #20
    bcs @next
    lda ent_y, x
    sec
    sbc py_lo
    clc
    adc #10
    cmp #20
    bcs @next
    phx
    jsr hurt_player_rpg
    plx
    lda state
    cmp #ST_PLAY
    bne @ended
    bra @next
@ended:
    rts
@chk_key:
    lda ent_x_lo, x
    sec
    sbc px_lo
    clc
    adc #12
    cmp #24
    bcs @next
    lda ent_y, x
    sec
    sbc py_lo
    clc
    adc #12
    cmp #24
    bcs @next
    stz ent_kind, x
    inc keys
    jsr add_score_25
    lda #2
    jsr spc_play_sfx
@next:
    inx
    cpx #MAX_ENTS
    beq :+
    jmp @loop
:
    rts

.if MECH_ENEMY_COMBAT
; A = exclusive range in pixels along both axes. C set means outside range.
guard_range:
    sta tmp2
    lda ent_x_lo, x
    sec
    sbc px_lo
    bcs :+
    eor #$FF
    inc a
:
    cmp tmp2
    bcs @done
    lda ent_y, x
    sec
    sbc py_lo
    bcs :+
    eor #$FF
    inc a
:
    cmp tmp2
@done:
    rts
.endif

; Patrols use a bounded horizontal rhythm, wisps move vertically, and guards
; pursue along a free axis. All ordinary enemy moves test the room's solid tile
; map independently of player movement (never open doors or spend keys).
move_rpg_enemy:
    lda ent_x_lo, x
    sta tmp0
    lda ent_y, x
    sta tmp1
    lda ent_kind, x
    cmp #ENT_JUMPER
    beq @guard
    cmp #ENT_FLYER
    beq @wisp
    cmp #ENT_BOSS
    beq @boss
    lda ent_timer, x
    and #$40
    beq @right
    dec tmp0
    bra @commit
@right:
    inc tmp0
    bra @commit
@wisp:
    lda ent_timer, x
    and #$40
    beq @down
    dec tmp1
    bra @commit
@down:
    inc tmp1
    bra @commit
@guard:
    lda px_lo
    cmp tmp0
    beq @vertical
    bcc @left
    inc tmp0
    bra @horizontal_try
@left:
    dec tmp0
@horizontal_try:
    jsr enemy_room_step
    bcc @done
    lda ent_x_lo, x
    sta tmp0
@vertical:
    lda py_lo
    cmp tmp1
    beq @done
    bcc @up
    inc tmp1
    bra @commit
@up:
    dec tmp1
@commit:
    jsr enemy_room_step
@done:
    rts
@boss:
    ; Preserve the native boss's authored movement rhythm.
    lda ent_timer, x
    and #$40
    beq @boss_right
    dec ent_x_lo, x
    rts
@boss_right:
    inc ent_x_lo, x
    rts

; Candidate (tmp0,tmp1), X = entity. C set when blocked. Center-point collision
; matches the player tile contract; unlike player collision, doors stay closed.
enemy_room_step:
    lda tmp0
    cmp #16
    bcc @blocked
    cmp #232
    bcs @blocked
    lda tmp1
    cmp #16
    bcc @blocked
    cmp #200
    bcs @blocked
    phx
    lda cur_room
    asl a
    asl a
    asl a
    asl a
    sta tmp2
    lda tmp0
    clc
    adc #8
    lsr a
    lsr a
    lsr a
    lsr a
    clc
    adc tmp2
    sta tmp_w0
    stz tmp_w0+1
    lda tmp1
    clc
    adc #8
    lsr a
    lsr a
    lsr a
    lsr a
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
    clc
    adc tmp_w0
    tax
    sep #$20
    .a8
    lda f:LEVEL_GRID, x
    plx
    cmp #MT_GROUND_TOP
    beq @blocked
    cmp #MT_GROUND_FILL
    beq @blocked
    cmp #MT_TREE
    beq @blocked
    cmp #MT_WATER
    beq @blocked
    cmp #MT_SEAL
    beq @blocked
    cmp #MT_DOOR
    beq @blocked
    lda tmp0
    sta ent_x_lo, x
    lda tmp1
    sta ent_y, x
    clc
    rts
@blocked:
    sec
    rts

add_score_25:
    rep #$20
    .a16
    lda score_lo
    clc
    adc #25
    sta score_lo
    sep #$20
    .a8
    rts

load_stage:
    jsr load_stage_rules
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

    lda cur_level
    tax8
    lda f:STAGE_WIDTH, x
    sta lvl_width
    lsr a
    lsr a
    lsr a
    lsr a
    sta room_cols
    lda f:STAGE_START_X, x
    sta tmp0
    asl a
    asl a
    asl a
    asl a
    sta px_lo
    stz px_hi
    lda tmp0
    lsr a
    lsr a
    lsr a
    lsr a
    sta cur_room
    lda f:STAGE_START_Y, x
    asl a
    asl a
    asl a
    asl a
    sta py_lo
    stz py_hi
    stz cam_x_lo
    stz cam_x_hi
    lda f:STAGE_HAS_BOSS, x
    sta lvl_has_boss
    jsr boss_reset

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

    lda cur_level
    tax8
    lda f:STAGE_ENT_CNT, x
    sta tmp0
    beq @no_e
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
    sta tmp1
    and #$0F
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
    sta ent_room, x
    iny
    lda [ptr_lo], y
    asl a
    asl a
    asl a
    asl a
    sta ent_y, x
    iny
    lda ent_kind, x
    cmp #ENT_BOSS
    bne @n1
    jsr boss_spawn
    bra @en
@n1:
    lda stage_enemy_hp
    sta ent_hp, x
@en:
    stz ent_timer, x
    inx
    cpx #MAX_ENTS
    beq @no_e
    dec tmp0
    bne @le
@no_e:
    jsr upload_active_room
    rts

; Upload the active 16x14 metatile room (cur_room) directly to BG1 VRAM ($4000).
upload_active_room:
    stz NMITIMEN
    stz HDMAEN
    lda #$80
    sta INIDISP
    jsr apply_stage_visuals
    lda #$80
    sta VMAIN
    lda cur_room
    asl a
    asl a
    asl a
    asl a
    sta tmp3            ; start col in LEVEL_GRID
    stz tmp1            ; metatile row 0..13
@row:
    ; Top half (8x8 tile row = tmp1 * 2) and bottom half (tmp1 * 2 + 1).
    stz tmp2            ; 0 = top half, 1 = bottom half
@half:
    lda tmp1
    asl a
    clc
    adc tmp2
    rep #$20
    .a16
    and #$00FF
    asl a
    asl a
    asl a
    asl a
    asl a               ; * 32 words
    clc
    adc #VRAM_BG1_MAP
    sta VMADDL
    sep #$20
    .a8
    stz tmp0            ; col 0..15
@col:
    lda tmp1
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
    lda tmp3
    clc
    adc tmp0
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
    lda tmp2
    and #$00FF
    beq @top
    lda f:MT_TILES+4, x
    sta tmp_w0
    lda f:MT_TILES+6, x
    sta tmp_w1
    bra @emit
@top:
    lda f:MT_TILES, x
    sta tmp_w0
    lda f:MT_TILES+2, x
    sta tmp_w1
@emit:
    sep #$20
    .a8
    lda tmp_w0
    sta VMDATAL
    lda tmp_w0+1
    sta VMDATAH
    lda tmp_w1
    sta VMDATAL
    lda tmp_w1+1
    sta VMDATAH
    inc tmp0
    lda tmp0
    cmp #16
    bne @col
    inc tmp2
    lda tmp2
    cmp #2
    beq :+
    jmp @half
:
    inc tmp1
    lda tmp1
    cmp #14
    beq :+
    jmp @row
:
    lda brightness
    sta INIDISP
    bit RDNMI
    lda #1
    sta frame_ready
    lda #$81
    sta NMITIMEN
    rts

draw_play_hud:
.if CFG_JRPG
    jsr bg3_clear
    jmp jrpg_field_hud
.elseif CFG_TACTICS
    jsr bg3_clear
    jmp tactics_hud
.else
    jsr bg3_clear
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
    lda #1
    sta tmp1
    lda #0
    sta tmp3
@h:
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
    bcc @hf
    lda #97
    bra @hp
@hf:
    lda #96
@hp:
    sta BG3_MAP_BUF, x
    lda #$24
    sta BG3_MAP_BUF+1, x
    inc tmp3
    lda tmp3
    cmp #RULE_PLAYER_HP
    bne @h

    lda #14
    sta tmp0
    lda #1
    sta tmp1
    lda #4
    sta tmp2
    lda keys
    jsr bg3_put_u8_2d

    lda #20
    sta tmp0
    lda #1
    sta tmp1
    lda #0
    sta tmp2
    lda cur_room
    inc a
    jsr bg3_put_u8_2d

    lda #26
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
    jsr boss_hud
.if MECH_PROGRESSION
    jsr draw_progression_hud
.endif
    rts

.if MECH_PROGRESSION
draw_progression_hud:
    lda #3
    sta tmp1
    lda #1
    sta tmp0
    lda #4
    sta tmp2
    lda #'M'
    jsr bg3_putc
    inc tmp0
    lda #'P'
    jsr bg3_putc
    inc tmp0
    lda #':'
    jsr bg3_putc
    inc tmp0
    lda mp
    jsr bg3_put_u8_2d
    lda #8
    sta tmp0
    lda #RELIC_RUNE
    ldy #'R'
    jsr relic_hud_glyph
    lda #RELIC_BLADE
    ldy #'A'
    jsr relic_hud_glyph
    lda #RELIC_WARD
    ldy #'V'
    jsr relic_hud_glyph
    lda #14
    sta tmp0
    lda switch_on
    beq :+
    lda #'S'
    bra @draw_switch
:
    lda #'-'
@draw_switch:
    jsr bg3_putc
    rts

; Owned glyph bright; required-but-missing glyph alternate palette;
; optional missing relic displayed as a dash.
relic_hud_glyph:
    pha
    and relics
    bne @owned
    pla
    and stage_relic_goal
    beq @missing
    lda #1
    sta tmp2
    tya
    bra @put
@owned:
    pla
    lda #4
    sta tmp2
    tya
    bra @put
@missing:
    lda #0
    sta tmp2
    lda #'-'
@put:
    jsr bg3_putc
    inc tmp0
    rts
.endif

render_sprites:
    jsr oam_clear
    lda invuln_t
    and #$04
    bne @sp
    lda px_lo
    sta tmp0
    lda py_lo
    sta tmp1
    lda slash_t
    beq @pf
    lda #$04
    bra @pt
@pf:
    lda anim_p_fr
    beq @p0
    lda #$02
    bra @pt
@p0:
    lda #$00
@pt:
    sta tmp2
    lda #$20
    ldx facing
    cpx #1
    bne @nh
    ora #$40
@nh:
    sta tmp3
    lda #0
    jsr oam_push_16
@sp:
    lda slash_t
    beq @nsl
    lda px_lo
    clc
    adc #14
    sta tmp0
    lda py_lo
    sta tmp1
    lda #$26
    sta tmp2
    lda #$2A
    sta tmp3
    lda #0
    jsr oam_push_16
@nsl:
.if CFG_JRPG
    lda jrpg_ally_hp
    beq :+
    lda px_lo
    sec
    sbc #12
    sta tmp0
    lda py_lo
    clc
    adc #8
    sta tmp1
    lda #$00
    sta tmp2
    lda #$2C
    sta tmp3
    lda #0
    jsr oam_push_16
:
.endif
    ldx #$0000
@el:
    lda ent_kind, x
    bne :+
    jmp @en
:
    lda ent_room, x
    cmp cur_room
    beq :+
    jmp @en
:
    stx tmp_w1
    lda ent_x_lo, x
    sta tmp0
    lda ent_y, x
    sta tmp1
    lda ent_kind, x
    cmp #ENT_NPC
    beq @enpc
    cmp #ENT_KEY
    beq @ekey
    cmp #ENT_FLYER
    beq @efly
    cmp #ENT_BOSS
    beq @eboss
    lda anim_e_fr
    beq @ew0
    lda #$08
    bra @ewt
@ew0:
    lda #$06
@ewt:
    sta tmp2
    lda #$22
.if MECH_ENEMY_COMBAT
    jsr enemy_action_palette
.endif
    sta tmp3
    lda #0
    jsr oam_push_16
    bra @edone
@enpc:
    lda #$00
    sta tmp2
    lda #$2C            ; pal 6 (amber NPC)
    sta tmp3
    lda #0
    jsr oam_push_16
    bra @edone
@ekey:
    lda #$0C
    sta tmp2
    lda #$28            ; pal 4 (gold key)
    sta tmp3
    lda #0
    jsr oam_push_16
    bra @edone
@efly:
    lda #$20
    sta tmp2
    lda #$24
.if MECH_ENEMY_COMBAT
    jsr enemy_action_palette
.endif
    sta tmp3
    lda #0
    jsr oam_push_16
    bra @edone
@eboss:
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
@edone:
    ldx tmp_w1
@en:
    inx
    cpx #MAX_ENTS
    beq :+
    jmp @el
:

    ldx #$0000
@pl:
    lda proj_act, x
    beq @pn
    stx tmp_w1
    lda proj_x_lo, x
    sta tmp0
    lda proj_y, x
    sta tmp1
    lda #$0E
    sta tmp2
    lda proj_from_e, x
    beq @friendly
    lda #$24
    bra @color
@friendly:
    lda #$2A
@color:
    sta tmp3
    lda #0
    jsr oam_push_16
    ldx tmp_w1
@pn:
    inx
    cpx #MAX_PROJ
    bne @pl
    rts

.segment "RODATA"
STR_PRESS_START: .byte "PRESS START TO QUEST", 0
STR_CONTINUE:    .byte "B: CONTINUE SAVE", 0
STR_HUD_LBL:     .byte "HP:", "        ", "K:", "   ", "RM:", "   ", "SC:", 0
STR_VICTORY:     .byte "VICTORY!", 0
STR_GAMEOVER:    .byte "GAME OVER", 0

.include "data.inc"
