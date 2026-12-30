; Native 65C816 northbound run-and-gun. BG1 32x64 ring, one metatile
; row per VBlank; BG2 translucent floor, BG3 HUD, shared SPC and SRAM.
.p816
.smart
.include "config.inc"
.include "snes_registers.inc"
.include "mechanics.inc"

rg_row       = $B1
rg_grid_idx  = $B2 ; word
rg_next      = $B4
rg_dx        = $B5
rg_dy        = $B6
rg_aim_x     = $B7
rg_aim_y     = $B8
rg_steps     = $B9
rg_scroll_delta = $BA
rg_ey        = $BB
rg_shot_slot = $BD ; word
rg_uploads   = $BF
; P23 independent controller/player state. DP cleared by shared reset.
rg_p2_x      = $C0
rg_p2_y      = $C1
rg_p2_hp     = $C2
rg_p2_lives  = $C3
rg_p2_inv    = $C4
rg_p2_cd     = $C5
rg_p2_aim_x  = $C6
rg_p2_aim_y  = $C7
rg_p2_weapon = $C8
rg_p2_shots  = $C9
rg_weapon    = $CA
rg_active    = $CB
rg_coop      = $CC
rg_input     = $CD ; word
rg_new       = $CF ; word
rg_p1_up     = $D1
rg_p2_up     = $D2
rg_target_x  = $D3
rg_target_y  = $D4
rg_end_slot  = $D5 ; word
rg_hit       = $D7
rg_probe_x   = $D8
rg_probe_y   = $D9
rg_weapon_mask1 = $DA
rg_weapon_mask2 = $DB
rg_p1_shots  = $DC
rg_kills     = $DD
rg_gate_wait = $DE
rg_gate_drawn = $DF
rg_win_pending = $E0
rg_guard_view = $E1
rg_veteran   = $E2 ; selected on the native title; shared difficulty
rg_hp_cap    = $E3 ; computed on start/continue; applied to both players
rg_flux      = $E4 ; shared unlock: first relay core or second zone
rg_flux_drawn = $E5 ; HUD cache, reset during each stage upload
RG_PAUSED    = 5 ; cartridge-local state; title/play/victory IDs unchanged
; Dedicated six-slot projectile pool (4 friendly, 2 hostile); each is 8x8.
RG_PROJS     = 6
rg_proj_act  = $0F00
rg_proj_x    = $0F06
rg_proj_y    = $0F0C
rg_proj_vx   = $0F12
rg_proj_vy   = $0F18
rg_proj_dmg  = $0F1E
rg_proj_type = $0F24
RG_ROW_BUF   = COL_BUF_L

.segment "CODE"
.include "spc_boot.inc"
.include "snes_runtime.inc"
.include "story_runtime.inc"

game_boot:
    stz cur_level
    jsr rg_load_stage
    jsr rg_title
    lda #0
    jsr spc_play_song
main_loop:
    jsr wait_frame
frame_logic_start:
    lda state
    cmp #ST_PLAY
    bne :+
    jmp @play
:
    cmp #ST_TITLE
    bne :+
    jmp @title
:
    cmp #RG_PAUSED
    bne :+
    jmp @pause_wait
:
    cmp #ST_WIN
    bne :+
    lda rg_win_pending
    beq @end_input
    stz rg_win_pending
    jsr rg_win_screen
    jmp main_loop
@end_input:
    lda joy1_new
    ora joy2_new
    and #$80
    beq :+
    jsr advance_dialog_page
:
    lda joy1_new+1
    ora joy2_new+1
    and #$10
    bne :+
    jmp main_loop
:
    jsr rg_title
    jmp main_loop
@title:
    stz rg_coop
    ; Either player's Select switches difficulty; one shared edge per frame.
    lda joy1_new+1
    ora joy2_new+1
    and #$20
    beq :+
    lda rg_veteran
    eor #1
    sta rg_veteran
    jsr rg_mode_caption
    jmp main_loop
:
    lda joy2_new+1
    and #$10
    beq :+
    inc rg_coop
    jmp @new
:
    lda joy1_new+1
    and #$10
    bne :+
    jmp @continue
:
@new:
    stz cur_level
    jsr sram_reset_progress
    jmp @start
@continue:
    lda sram_valid
    bne :+
    jmp main_loop
:
    lda joy2_new+1
    and #$80
    beq :+
    inc rg_coop
    jmp @resume
:
    lda joy1_new+1
    and #$80
    bne :+
    jmp main_loop
:
@resume:
    jsr sram_restore
@start:
    ; A stage-entry checkpoint in zone 2+ restores the weapon license.
    stz rg_flux
    lda cur_level
    beq :+
    inc rg_flux
:
    lda #RULE_LIVES
    sta lives
    lda #RULE_PLAYER_HP
    sta rg_hp_cap
    lda rg_veteran
    beq :+
    ; Veteran: one fewer life and two fewer HP, never less than one.
    lda lives
    cmp #2
    bcc @hp_cap
    dec lives
@hp_cap:
    lda rg_hp_cap
    cmp #3
    bcc @one_hp
    sec
    sbc #2
    bra @set_cap
@one_hp:
    lda #1
@set_cap:
    sta rg_hp_cap
:
    stz rg_p2_lives
    lda rg_coop
    beq :+
    lda lives
    sta rg_p2_lives
:
    stz rg_weapon
    stz rg_p2_weapon
    stz rg_weapon_mask1
    stz rg_weapon_mask2
    stz rg_p1_shots
    stz rg_p2_shots
    stz shots_fired
    jsr rg_start_stage
    jmp main_loop
@pause_wait:
    ; NMI keeps polling controllers and uploading the frozen screen. Offset
    ; its frame increment so gameplay animation/attack cadence does not advance.
    dec frame
    jsr rg_pause_pressed
    bcs :+
    jmp main_loop
:
    lda #ST_PLAY
    sta state
    ldx #.loword(RG_PAUSE_CLEAR)
    lda #13
    jsr rg_center
    jmp main_loop
@play:
    jsr rg_pause_pressed
    bcc @update
    dec frame
    lda #RG_PAUSED
    sta state
    ldx #.loword(RG_PAUSE_MSG)
    lda #13
    jsr rg_center
    jmp main_loop
@update:
    jsr rg_players
    jsr rg_collect
    jsr rg_scroll
    jsr rg_enemies
    jsr rg_projectiles
    lda state
    cmp #ST_PLAY
    beq :+
    jmp main_loop
:
    jsr rg_render
    jsr rg_hud
    jsr rg_extraction
    bcs :+
    jmp main_loop
:
    ; The authored exit is in the penultimate world row; contact extracts.
    lda cur_level
    inc a
    cmp #LEVEL_COUNT
    bcc :+
    jmp @win
:
    inc cur_level
    jsr rg_start_stage
    jmp main_loop
@win:
    lda #ST_WIN
    sta state
    jsr sram_invalidate
    lda #1
    sta rg_win_pending
    jsr spc_play_song
    jmp main_loop

; Start is edge-triggered. Either participating controller may toggle the
; shared pause, but an unused P2 port cannot pause a solo cartridge.
rg_pause_pressed:
    lda joy1_new+1
    and #$10
    bne @pressed
    lda rg_coop
    beq @none
    lda joy2_new+1
    and #$10
    bne @pressed
@none:
    clc
    rts
@pressed:
    sec
    rts

; Present the ending on the following rendered frame. It must not compete
; with the final combat frame's collision, scroll, HUD and OAM work.
rg_win_screen:
    jsr bg3_clear
    jsr oam_clear
    ldx #.loword(RG_VICTORY)
    lda #12
    jsr rg_center
    ldx #.loword(STR_END_DEFAULT)
    stx ptr_lo
    lda #.bankbyte(STR_END_DEFAULT)
    sta ptr_bank
    jmp draw_dialog_box

rg_title:
    stz state
    stz dialog_open
    stz rg_win_pending
    jsr oam_clear
    jsr bg3_clear
    lda #.bankbyte(STR_TITLE)
    sta ptr_bank
    ldx #.loword(STR_TITLE)
    stx ptr_lo
    lda #7
    sta tmp1
    lda #4
    sta tmp2
    jsr bg3_puts_centered
    ldx #.loword(STR_STORY)
    stx ptr_lo
    lda #10
    sta tmp1
    jsr bg3_puts_centered
    ldx #.loword(RG_START)
    lda #14
    jsr rg_center
    ldx #.loword(RG_COOP)
    lda #16
    jsr rg_center
    ldx #.loword(RG_CONTROLS)
    lda #18
    jsr rg_center
    lda sram_valid
    bne :+
    jmp @done
:
    ldx #.loword(RG_CONTINUE)
    lda #20
    jsr rg_center
@done:
    jsr rg_mode_caption
    ldx #.loword(RG_STRAFE)
    lda #24
    jsr rg_center
    ldx #.loword(RG_PAUSE_HINT)
    lda #26
    jmp rg_center

; Labels have identical widths so toggling leaves no stale tile.
rg_mode_caption:
    ldx #.loword(RG_STANDARD)
    lda rg_veteran
    beq :+
    ldx #.loword(RG_VETERAN)
:
    lda #22
    jmp rg_center

; Center a string in the CODE bank, X address and A row.
rg_center:
    sta tmp1
    stx ptr_lo
    lda #.bankbyte(RG_START)
    sta ptr_bank
    lda #3
    sta tmp2
    jmp bg3_puts_centered

rg_start_stage:
    lda #ST_PLAY
    sta state
    lda rg_hp_cap
    sta hp
    sta rg_p2_hp
    lda lives
    bne :+
    stz hp
:
    lda rg_p2_lives
    bne :+
    stz rg_p2_hp
:
    jsr rg_load_stage
    jsr bg3_clear
    jsr rg_stage_caption
    jsr rg_hud_static
    jsr rg_hud
    jsr rg_render
    lda cur_level
    tax8
    lda f:STAGE_SONG, x
    jsr spc_play_song
    jmp sram_save

; Forced blank only at stage boundaries. The streaming camera never blanks.
rg_load_stage:
level_force_blank:
    stz NMITIMEN
    stz HDMAEN
    lda #$80
    sta INIDISP
    jsr load_stage_rules
    lda cur_level
    beq :+
    lda #1
    sta rg_flux
:
    lda #$FF
    sta rg_flux_drawn
    stz rg_kills
    stz rg_gate_wait
    stz rg_gate_drawn
    stz patch_count
    stz patch_applied
    stz boss_hp
    stz boss_phase
    stz boss_phase_mask
    stz boss_shots
    stz boss_atk_events
    jsr apply_stage_visuals
    stz col_q_dirty
    stz cam_x_lo
    stz cam_x_hi
    stz px_hi
    stz py_hi
    stz invuln_t
    stz fire_cd
    stz rg_aim_x
    stz rg_p2_aim_x
    stz rg_p2_inv
    stz rg_p2_cd
    stz rg_active
    stz rg_uploads
    lda #$FF
    sta rg_aim_y
    sta rg_p2_aim_y
    ldx #0
@clear:
    stz ent_kind,x
    inx
    cpx #MAX_ENTS
    beq :+
    jmp @clear
:
    ldx #0
@clear_p:
    stz rg_proj_act,x
    inx
    cpx #RG_PROJS
    beq :+
    jmp @clear_p
:

    lda cur_level
    tax8
    lda f:STAGE_WIDTH,x
    sta lvl_width
    sec
    sbc #14
    sta rg_next
    rep #$20
    .a16
    and #$00FF
    asl a
    asl a
    asl a
    asl a
    sta cam_y_lo
    sep #$20
    .a8
    lda f:STAGE_START_Y,x
    inc a
    asl a
    asl a
    asl a
    asl a
    sta px_lo
    lda #13
    sec
    sbc f:STAGE_START_X,x
    asl a
    asl a
    asl a
    asl a
    sta py_lo

    lda cur_level
    asl a
    tax8
    rep #$20
    .a16
    lda f:STAGE_GRID_PTR,x
    sta ptr_lo
    lda lvl_width
    and #$00FF
    asl a
    asl a
    asl a
    asl a
    sta tmp_w0
    sep #$20
    .a8
    lda #.bankbyte(STAGE_GRID_0)
    sta ptr_bank
    ldy #0
@copy:
    lda [ptr_lo],y
    tyx
    sta f:LEVEL_GRID,x
    iny
    cpy tmp_w0
    beq :+
    jmp @copy
:
    lda py_lo
    sta rg_p2_y
    sta tmp1
    lda px_lo
    sta rg_p2_x
    clc
    adc #16
    sta tmp0
    jsr rg_solid
    bcs :+
    jmp @spawn2
:
    lda px_lo
    sec
    sbc #16
    sta tmp0
    jsr rg_solid
    bcc :+
    jmp @spawned2
:
@spawn2:
    lda tmp0
    sta rg_p2_x
@spawned2:
    lda cur_level
    tax8
    lda f:STAGE_ENT_CNT,x
    sta tmp3
    bne :+
    jmp @rows
:
    lda cur_level
    asl a
    tax8
    rep #$20
    .a16
    lda f:STAGE_ENT_PTR,x
    sta ptr_lo
    sep #$20
    .a8
    ldx #0
    ldy #0
@entity:
    lda [ptr_lo],y
    sta ent_kind,x
    iny
    lda lvl_width
    dec a
    sec
    sbc [ptr_lo],y
    pha
    asl a
    asl a
    asl a
    asl a
    sta ent_y,x
    pla
    lsr a
    lsr a
    lsr a
    lsr a
    sta ent_room,x
    iny
    lda [ptr_lo],y
    inc a
    asl a
    asl a
    asl a
    asl a
    sta ent_x_lo,x
    iny
    lda ent_kind,x
    cmp #ENT_BOSS
    beq :+
    jmp @ordinary
:
    lda cur_level
    clc
    adc #10
    pha
    lda rg_veteran
    beq @regular_boss
    pla
    clc
    adc #4
    bra @boss_health
@regular_boss:
    pla
@boss_health:
    sta boss_hp
    sta ent_hp,x
    lda #1
    sta boss_phase_mask
    jmp @spawn_done
@ordinary:
    lda stage_enemy_hp
    clc
    adc rg_veteran
    sta ent_hp,x
@spawn_done:
    inx
    dec tmp3
    beq :+
    jmp @entity
:
@rows:
    lda #$80
    sta VMAIN
    lda rg_next
    sta cam_col_prev
@row:
    lda rg_next
    jsr rg_build_row
    jsr rg_upload_row
    inc rg_next
    lda rg_next
    cmp lvl_width
    bcs :+
    jmp @row
:
    stz col_q_dirty
    lda cam_y_lo
    sta BG1VOFS
    lda cam_y_hi
    sta BG1VOFS
    lda #$0F
    sta brightness
    sta INIDISP
    bit RDNMI
    lda #1
    sta frame_ready
    lda #$81
    sta NMITIMEN
    rts

; A=world metatile row. Expand into two contiguous 32-word PPU rows.
rg_build_row:
    sta rg_row
    rep #$20
    .a16
    and #$001F
    asl a
    asl a
    asl a
    asl a
    asl a
    asl a
    ora #VRAM_BG1_MAP
    sta col_q_vram
    lda rg_row
    and #$00FF
    asl a
    asl a
    asl a
    asl a
    sta rg_grid_idx
    ldy #0
@expand:
    ldx rg_grid_idx
    lda f:LEVEL_GRID,x
    and #$00FF
    asl a
    asl a
    asl a
    tax
    lda f:MT_TILES,x
    sta RG_ROW_BUF,y
    lda f:MT_TILES+2,x
    sta RG_ROW_BUF+2,y
    lda f:MT_TILES+4,x
    sta RG_ROW_BUF+64,y
    lda f:MT_TILES+6,x
    sta RG_ROW_BUF+66,y
    inc rg_grid_idx
    iny
    iny
    iny
    iny
    cpy #64
    beq :+
    jmp @expand
:
    sep #$20
    .a8
    rts

rg_nmi_row:
    lda col_q_dirty
    bne :+
    jmp @done
:
    stz col_q_dirty
    jsr rg_upload_row
    inc rg_uploads
@done:
    rts

rg_upload_row:
    lda #$80
    sta VMAIN
    ldx col_q_vram
    stx VMADDL
    lda #0
    ldx #RG_ROW_BUF
    ldy #128
    jmp dma_vram

; Center-point collision: tmp0,tmp1 screen top-left. X is preserved.
; Out-of-bounds returns a solid tile, including the physical side rails.
rg_tile:
    phx
    lda tmp0
    cmp #16
    bcs :+
    jmp @wall
:
    cmp #240
    bcc :+
    jmp @wall
:
    lda tmp1
    cmp #208
    bcc :+
    jmp @wall
:
    clc
    adc #8
    rep #$20
    .a16
    and #$00FF
    clc
    adc cam_y_lo
    and #$FFF0
    sta rg_grid_idx
    sep #$20
    .a8
    lda tmp0
    clc
    adc #8
    lsr a
    lsr a
    lsr a
    lsr a
    rep #$20
    .a16
    and #$000F
    ora rg_grid_idx
    sta rg_grid_idx
    tax
    sep #$20
    .a8
    lda f:LEVEL_GRID,x
    plx
    rts
@wall:
    lda #MT_GROUND_TOP
    plx
    rts

; Carry set for a solid tile.
rg_solid:
    jsr rg_tile
    cmp #MT_GROUND_TOP
    bne :+
    jmp @yes
:
    cmp #MT_GROUND_FILL
    bne :+
    jmp @yes
:
    cmp #MT_BRICK
    bne :+
    jmp @yes
:
    cmp #MT_TREE
    bne :+
    jmp @yes
:
    cmp #MT_WATER
    bne :+
    jmp @yes
:
    clc
    rts
@yes:
    sec
    rts

 ; Swap player contexts only inside main-loop game logic; NMI does not
; consume these fields. P1 is always restored before the frame completes.
rg_swap:
    lda px_lo
    pha
    lda rg_p2_x
    sta px_lo
    pla
    sta rg_p2_x
    lda py_lo
    pha
    lda rg_p2_y
    sta py_lo
    pla
    sta rg_p2_y
    lda hp
    pha
    lda rg_p2_hp
    sta hp
    pla
    sta rg_p2_hp
    lda lives
    pha
    lda rg_p2_lives
    sta lives
    pla
    sta rg_p2_lives
    lda invuln_t
    pha
    lda rg_p2_inv
    sta invuln_t
    pla
    sta rg_p2_inv
    lda fire_cd
    pha
    lda rg_p2_cd
    sta fire_cd
    pla
    sta rg_p2_cd
    lda rg_aim_x
    pha
    lda rg_p2_aim_x
    sta rg_aim_x
    pla
    sta rg_p2_aim_x
    lda rg_aim_y
    pha
    lda rg_p2_aim_y
    sta rg_aim_y
    pla
    sta rg_p2_aim_y
    lda rg_weapon
    pha
    lda rg_p2_weapon
    sta rg_weapon
    pla
    sta rg_p2_weapon
    lda rg_active
    eor #1
    sta rg_active
    rts

rg_players:
    stz rg_p1_up
    stz rg_p2_up
    lda lives
    bne :+
    jmp @p2
:
    rep #$20
    .a16
    lda joy1_cur
    sta rg_input
    lda joy1_new
    sta rg_new
    sep #$20
    .a8
    jsr rg_move
    lda rg_dy
    sta rg_p1_up
    jsr rg_select_weapon
    jsr rg_fire
@p2:
    lda rg_p2_lives
    bne :+
    jmp @done
:
    jsr rg_swap
    rep #$20
    .a16
    lda joy2_cur
    sta rg_input
    lda joy2_new
    sta rg_new
    sep #$20
    .a8
    jsr rg_move
    lda rg_dy
    sta rg_p2_up
    jsr rg_select_weapon
    jsr rg_fire
    jsr rg_swap
@done:
    rts

 ; Core collection mutates the authoritative WRAM map and queues at most
; two BG1 metatile patches. A pickup restores one HP to its collector.
rg_collect:
    lda lives
    bne :+
    jmp @p2
:
    jsr rg_collect_one
@p2:
    lda rg_p2_lives
    bne :+
    jmp @done
:
    jsr rg_swap
    jsr rg_collect_one
    jsr rg_swap
@done:
    rts

rg_collect_one:
    lda px_lo
    sta tmp0
    lda py_lo
    sta tmp1
    jsr rg_tile
    cmp #MT_ITEM
    beq :+
    jmp @done
:
    lda patch_count
    cmp #2
    bcc :+
    jmp @done
:
    ldx rg_grid_idx
    lda #MT_EMPTY
    sta f:LEVEL_GRID,x
    ; row*16 in WRAM -> row&31 *64 words + lane*2.
    rep #$20
    .a16
    lda rg_grid_idx
    and #$01F0
    asl a
    asl a
    sta tmp_w0
    lda rg_grid_idx
    and #$000F
    asl a
    ora tmp_w0
    ora #VRAM_BG1_MAP
    sta tmp_w0
    sep #$20
    .a8
    lda patch_count
    tax8
    lda tmp_w0
    sta patch_addr_lo,x
    lda tmp_w0+1
    sta patch_addr_hi,x
    stz patch_tile,x
    inc patch_count
    inc stage_items
    lda #1
    sta rg_flux
    lda hp
    cmp rg_hp_cap
    bcs :+
    inc hp
:
    rep #$20
    .a16
    lda score_lo
    clc
    adc #100
    sta score_lo
    sep #$20
    .a8
    lda #1
    jsr spc_play_sfx
@done:
    rts

; Do not pan a required core behind the team. At a metatile boundary,
; inspect the row about to pass below the safe pickup region (screen y192).
rg_core_gate:
    stz rg_gate_wait
    lda stage_items
    cmp stage_goal
    bcc :+
    jmp @clear
:
    lda cam_y_lo
    and #$0F
    beq :+
    jmp @clear
:
    rep #$20
    .a16
    lda cam_y_lo
    clc
    adc #192
    tax
    sep #$20
    .a8
    ldy #16
@cell:
    lda f:LEVEL_GRID,x
    cmp #MT_ITEM
    bne :+
    jmp @blocked
:
    inx
    dey
    beq :+
    jmp @cell
:
@clear:
    clc
    rts
@blocked:
    inc rg_gate_wait
    sec
    rts

rg_select_weapon:
    lda rg_new+1
    and #$40
    bne :+
    jmp @done
:
    inc rg_weapon
    lda rg_weapon
    cmp #3
    bcc @done
    bne @wrap
    lda rg_flux
    bne @done
@wrap:
    stz rg_weapon
@done:
    rts

rg_move:
    stz rg_dx
    stz rg_dy
    lda invuln_t
    beq :+
    dec invuln_t
:
    lda rg_input+1
    and #$03
    cmp #$01
    bne :+
    inc rg_dx
:
    cmp #$02
    bne :+
    dec rg_dx
:
    lda rg_input+1
    and #$0C
    cmp #$04
    bne :+
    inc rg_dy
:
    cmp #$08
    bne :+
    dec rg_dy
:
    lda rg_dx
    ora rg_dy
    bne :+
    jmp @done
:
    ; Holding either shoulder button preserves the last aim while moving.
    ; rg_swap keeps each courier's facing independent in simultaneous co-op.
    lda rg_input
    and #$30
    bne :+
    lda rg_dx
    sta rg_aim_x
    lda rg_dy
    sta rg_aim_y
:
    lda #RULE_MOVE_SPEED
    sta rg_steps
@step:
    lda px_lo
    clc
    adc rg_dx
    sta tmp0
    lda py_lo
    sta tmp1
    jsr rg_solid
    bcs :+
    lda tmp0
    sta px_lo
:
    lda px_lo
    sta tmp0
    lda py_lo
    clc
    adc rg_dy
    cmp #16
    bcs :+
    jmp @next
:
    sta tmp1
    jsr rg_solid
    bcc :+
    jmp @next
:
    lda tmp1
    sta py_lo
@next:
    dec rg_steps
    beq :+
    jmp @step
:
@done:
    rts

; Follow the leading living player while preserving space for the trailing
; player. Apply the same coordinate change to both players and all shots.
rg_scroll:
    stz rg_scroll_delta
    stz rg_gate_wait
    lda #RULE_MOVE_SPEED
    sta rg_steps
@step:
    lda cam_y_lo
    ora cam_y_hi
    bne :+
    jmp @row
:
    lda lives
    bne :+
    jmp @lead2
:
    lda py_lo
    cmp #200
    bcc :+
    jmp @row
:
    lda rg_p1_up
    bmi :+
    jmp @lead2
:
    lda py_lo
    cmp #96
    bcs :+
    jmp @check2
:
@lead2:
    lda rg_p2_lives
    bne :+
    jmp @row
:
    lda rg_p2_up
    bmi :+
    jmp @row
:
    lda rg_p2_y
    cmp #96
    bcc :+
    jmp @row
:
@check2:
    lda rg_p2_lives
    bne :+
    jmp @advance
:
    lda rg_p2_y
    cmp #200
    bcc :+
    jmp @row
:
@advance:
    jsr rg_core_gate
    bcc :+
    jmp @row
:
    rep #$20
    .a16
    dec cam_y_lo
    inc cam_x_lo
    sep #$20
    .a8
    lda lives
    beq :+
    inc py_lo
:
    lda rg_p2_lives
    beq :+
    inc rg_p2_y
:
    inc rg_scroll_delta
    dec rg_steps
    beq :+
    jmp @step
:
@row:
    ldx #0
@shots:
    lda rg_proj_act,x
    bne :+
    jmp @next
:
    lda rg_proj_y,x
    clc
    adc rg_scroll_delta
    cmp #208
    bcc :+
    stz rg_proj_act,x
    jmp @next
:
    sta rg_proj_y,x
@next:
    inx
    cpx #RG_PROJS
    beq :+
    jmp @shots
:
    rep #$20
    .a16
    lda cam_y_lo
    lsr a
    lsr a
    lsr a
    lsr a
    sep #$20
    .a8
    cmp cam_col_prev
    bne :+
    jmp @done
:
    sta cam_col_prev
    jsr rg_build_row
    lda #1
    sta col_q_dirty
@done:
    rts

; Stage advances when a living player touches extraction and a living
; teammate is nearby. A fallen teammate does not softlock the survivor.
rg_extraction:
    lda stage_items
    cmp stage_goal
    bcs :+
    jmp @no
:
    lda boss_hp
    beq :+
    jmp @no
:
    lda lives
    bne :+
    jmp @check2
:
    lda px_lo
    sta tmp0
    lda py_lo
    sta tmp1
    jsr rg_tile
    cmp #MT_EXIT
    bne :+
    jmp @near
:
@check2:
    lda rg_p2_lives
    bne :+
    jmp @no
:
    lda rg_p2_x
    sta tmp0
    lda rg_p2_y
    sta tmp1
    jsr rg_tile
    cmp #MT_EXIT
    beq :+
    jmp @no
:
@near:
    lda lives
    bne :+
    jmp @yes
:
    lda rg_p2_lives
    bne :+
    jmp @yes
:
    lda px_lo
    sec
    sbc rg_p2_x
    clc
    adc #24
    cmp #49
    bcc :+
    jmp @no
:
    lda py_lo
    sec
    sbc rg_p2_y
    clc
    adc #24
    cmp #49
    bcc :+
    jmp @no
:
@yes:
    sec
    rts
@no:
    clc
    rts

; Y cycles Pulse (single), Twin (two divergent bolts) and Lance (fast,
; two damage), then unlocked Flux (slow, three damage). Each player owns
; two slots; enemies can never starve them.
rg_fire:
    lda fire_cd
    bne :+
    jmp @check
:
    dec fire_cd
    rts
@check:
    lda rg_input
    and #$C0
    bne :+
    jmp @done
:
    ldx #0
    lda rg_active
    beq :+
    ldx #2
:
    lda rg_weapon
    cmp #1
    beq :+
    jmp @find
:
    lda rg_proj_act,x
    ora rg_proj_act+1,x
    beq :+
    jmp @done
:
    jsr rg_spawn_shot
    lda rg_aim_y
    bne :+
    jmp @fan_y
:
    dec rg_proj_vx,x
    dec rg_proj_vx,x
    inx
    jsr rg_spawn_shot
    inc rg_proj_vx,x
    inc rg_proj_vx,x
    jmp @fired
@fan_y:
    dec rg_proj_vy,x
    dec rg_proj_vy,x
    inx
    jsr rg_spawn_shot
    inc rg_proj_vy,x
    inc rg_proj_vy,x
    jmp @fired
@find:
    lda rg_proj_act,x
    bne :+
    jmp @single
:
    inx
    lda rg_proj_act,x
    beq :+
    jmp @done
:
@single:
    jsr rg_spawn_shot
@fired:
    lda rg_weapon
    tax8
    lda f:RG_COOLDOWN,x
    sta fire_cd
    lda f:RG_BIT,x
    pha
    lda rg_active
    beq :+
    jmp @mask2
:
    pla
    ora rg_weapon_mask1
    sta rg_weapon_mask1
    jmp @sound
@mask2:
    pla
    ora rg_weapon_mask2
    sta rg_weapon_mask2
@sound:
    lda #2
    jmp spc_play_sfx
@done:
    rts

rg_spawn_shot:
    lda #1
    sta rg_proj_act,x
    sta rg_proj_dmg,x
    lda rg_weapon
    cmp #3
    bne :+
    ; Tile/type 3 belongs to hostile shots; Flux has its own tile 4.
    lda #4
:
    sta rg_proj_type,x
    lda px_lo
    sta rg_proj_x,x
    lda py_lo
    sta rg_proj_y,x
    lda rg_aim_x
    asl a
    asl a
    sta rg_proj_vx,x
    lda rg_aim_y
    asl a
    asl a
    sta rg_proj_vy,x
    lda rg_weapon
    cmp #3
    bne @lance
    ; Heavy Flux: three damage at three pixels per axis per update.
    lda #3
    sta rg_proj_dmg,x
    lda rg_aim_x
    asl a
    clc
    adc rg_aim_x
    sta rg_proj_vx,x
    lda rg_aim_y
    asl a
    clc
    adc rg_aim_y
    sta rg_proj_vy,x
    bra @count
@lance:
    cmp #2
    bne @count
    lda #2
    sta rg_proj_dmg,x
    lda rg_aim_x
    asl a
    clc
    adc rg_aim_x
    asl a
    sta rg_proj_vx,x
    lda rg_aim_y
    asl a
    clc
    adc rg_aim_y
    asl a
    sta rg_proj_vy,x
@count:
    inc shots_fired
    lda rg_active
    beq :+
    jmp @p2
:
    inc rg_p1_shots
    rts
@p2:
    inc rg_p2_shots
    rts

RG_COOLDOWN: .byte 12,20,18,28
RG_BIT: .byte 1,2,4,8

; Convert enemy world Y (hi:lo) to screen Y. Carry set if outside viewport.
rg_visible:
    lda ent_room,x
    xba
    lda ent_y,x
    rep #$20
    .a16
    sec
    sbc cam_y_lo
    cmp #208
    sep #$20
    .a8
    sta rg_ey
    rts

 ; Target either living player, alternating when both are alive.
rg_target:
    lda lives
    bne :+
    jmp @p2
:
    lda rg_p2_lives
    bne :+
    jmp @p1
:
    lda frame
    and #$20
    beq :+
    jmp @p2
:
@p1:
    lda px_lo
    sta rg_target_x
    lda py_lo
    sta rg_target_y
    rts
@p2:
    lda rg_p2_x
    sta rg_target_x
    lda rg_p2_y
    sta rg_target_y
    rts

; Check probe against both living players. P1 and P2 each take independent
; contact damage. Carry records overlap, even during invulnerability.
rg_probe_players:
    stz rg_hit
    lda lives
    bne :+
    jmp @p2
:
    lda rg_probe_x
    sec
    sbc px_lo
    clc
    adc #12
    cmp #24
    bcc :+
    jmp @p2
:
    lda rg_probe_y
    sec
    sbc py_lo
    clc
    adc #12
    cmp #24
    bcc :+
    jmp @p2
:
    inc rg_hit
    phx
    jsr rg_hurt
    plx
@p2:
    lda rg_p2_lives
    bne :+
    jmp @done
:
    lda rg_probe_x
    sec
    sbc rg_p2_x
    clc
    adc #12
    cmp #24
    bcc :+
    jmp @done
:
    lda rg_probe_y
    sec
    sbc rg_p2_y
    clc
    adc #12
    cmp #24
    bcc :+
    jmp @done
:
    inc rg_hit
    phx
    jsr rg_swap
    jsr rg_hurt
    jsr rg_swap
    plx
@done:
    lda rg_hit
    bne :+
    jmp @no
:
    sec
    rts
@no:
    clc
    rts

rg_enemies:
    jsr rg_target
    ldx #0
@loop:
    lda ent_kind,x
    bne :+
    jmp @next
:
    jsr rg_visible
    bcc :+
    jmp @next
:
    lda ent_kind,x
    cmp #ENT_BOSS
    bne :+
    jmp @guard_move
:
    cmp #ENT_WALKER
    beq @common_move
    ; F-marked interceptors use the sentry behavior in Standard.
    ; Veteran interceptors close horizontally while still firing.
    cmp #ENT_FLYER
    bne @fixed_sentry
    lda rg_veteran
    beq @fixed_sentry
    lda frame
    and #1
    jmp @move_test
@fixed_sentry:
    jmp @contact
@guard_move:
    lda cur_song
    cmp #2
    beq :+
    lda #2
    jsr spc_play_song
:
    lda boss_phase
    bne :+
    jmp @common_move
:
    lda frame
    and #1
    jmp @move_test
@common_move:
    lda frame
    and #3
@move_test:
    beq :+
    jmp @contact
:
    lda ent_x_lo,x
    cmp rg_target_x
    bne :+
    jmp @contact
:
    bcs :+
    jmp @right
:
    dec a
    jmp @candidate
@right:
    inc a
@candidate:
    sta tmp0
    lda ent_kind,x
    cmp #ENT_BOSS
    bne :+
    lda tmp0
    cmp #209
    bcc :+
    jmp @contact
:
:
    lda rg_ey
    sta tmp1
    jsr rg_solid
    bcc :+
    jmp @contact
:
    lda tmp0
    sta ent_x_lo,x
@contact:
    lda rg_veteran
    beq :+
    lda ent_kind,x
    cmp #ENT_WALKER
    bne :+
    jsr rg_pursue_y
:
    lda ent_x_lo,x
    sta rg_probe_x
    lda rg_ey
    sta rg_probe_y
    jsr rg_probe_players
    lda ent_kind,x
    cmp #ENT_BOSS
    beq :+
    jmp @sentry
:
    ; Guardian occupies two by two 16x16 sprite cells.
    lda rg_probe_x
    clc
    adc #16
    sta rg_probe_x
    jsr rg_probe_players
    lda rg_probe_y
    clc
    adc #16
    sta rg_probe_y
    jsr rg_probe_players
    lda rg_probe_x
    sec
    sbc #16
    sta rg_probe_x
    jsr rg_probe_players
    lda boss_phase
    bne :+
    jmp @slow_boss
:
    lda rg_veteran
    beq :+
    lda frame
    and #$07
    jmp @shoot_test
:
    lda frame
    and #$0F
    jmp @shoot_test
@slow_boss:
    lda rg_veteran
    beq :+
    lda frame
    and #$0F
    jmp @shoot_test
:
    lda frame
    and #$1F
    jmp @shoot_test
@sentry:
    lda ent_kind,x
    cmp #ENT_TURRET
    beq :+
    cmp #ENT_FLYER
    beq :+
    jmp @next
:
    lda rg_veteran
    beq :+
    ; Stagger Veteran sentries so they don't all request one slot together.
    txa
    clc
    adc frame
    and #$1F
    jmp @shoot_test
:
    lda frame
    and #$3F
@shoot_test:
    beq :+
    jmp @next
:
    ldy #4
    lda rg_proj_act,y
    bne :+
    jmp @shoot
:
    iny
    lda rg_proj_act,y
    beq :+
    jmp @next
:
@shoot:
    lda ent_kind,x
    cmp #ENT_BOSS
    bne :+
    lda boss_shots
    cmp #$FF
    beq :+
    inc boss_shots
    inc boss_atk_events
:
    lda #1
    sta rg_proj_act,y
    lda #3
    sta rg_proj_type,y
    lda ent_x_lo,x
    sta rg_proj_x,y
    cmp rg_target_x
    bne :+
    jmp @still
:
    bcs :+
    jmp @eright
:
    lda #$FE
    jmp @evx
@eright:
    lda #2
    jmp @evx
@still:
    lda #0
@evx:
    sta rg_proj_vx,y
    lda rg_ey
    sta rg_proj_y,y
    cmp rg_target_y
    bcs :+
    jmp @edown
:
    lda #$FE
    jmp @evy
@edown:
    lda #2
@evy:
    sta rg_proj_vy,y
@next:
    inx
    cpx #MAX_ENTS
    beq :+
    jmp @loop
:
    rts

; Veteran walkers hunt along both axes at bounded intervals; only move into
; passable terrain, keeping viewport and world coordinates in agreement.
; X=entity index, rg_ey=screen Y from rg_visible. No extra sprite slots.
rg_pursue_y:
    lda frame
    and #7
    bne @done
    lda rg_ey
    cmp rg_target_y
    beq @done
    bcc @south
    cmp #17
    bcc @done
    dec a
    sta tmp1
    lda ent_x_lo,x
    sta tmp0
    jsr rg_solid
    bcs @done
    dec rg_ey
    lda ent_y,x
    bne :+
    dec ent_room,x
:
    dec ent_y,x
    rts
@south:
    cmp #191
    bcs @done
    inc a
    sta tmp1
    lda ent_x_lo,x
    sta tmp0
    jsr rg_solid
    bcs @done
    inc rg_ey
    inc ent_y,x
    bne @done
    inc ent_room,x
@done:
    rts

rg_projectiles:
    ldx #0
@loop:
    lda rg_proj_act,x
    bne :+
    jmp @next
:
    lda rg_proj_x,x
    clc
    adc rg_proj_vx,x
    sta rg_proj_x,x
    sta tmp0
    lda rg_proj_y,x
    clc
    adc rg_proj_vy,x
    sta rg_proj_y,x
    sta tmp1
    jsr rg_solid
    bcc :+
    jmp @remove
:
    cpx #4
    bcs :+
    jmp @hit_enemy
:
    lda rg_proj_x,x
    sta rg_probe_x
    lda rg_proj_y,x
    sta rg_probe_y
    jsr rg_probe_players
    bcc :+
    jmp @remove
:
    jmp @next
@hit_enemy:
    stx rg_shot_slot
    ldx #0
@target:
    lda ent_kind,x
    bne :+
    jmp @other
:
    jsr rg_visible
    bcc :+
    jmp @other
:
    ldy rg_shot_slot
    lda ent_kind,x
    cmp #ENT_BOSS
    beq :+
    jmp @ordinary_hitbox
:
    lda #40
    jmp @hitbox
@ordinary_hitbox:
    lda #24
@hitbox:
    sta rg_guard_view
    lda rg_proj_x,y
    sec
    sbc ent_x_lo,x
    clc
    adc #12
    cmp rg_guard_view
    bcc :+
    jmp @other
:
    lda rg_proj_y,y
    sec
    sbc rg_ey
    clc
    adc #12
    cmp rg_guard_view
    bcc :+
    jmp @other
:
    lda ent_hp,x
    sec
    sbc rg_proj_dmg,y
    bcs :+
    jmp @killed
:
    bne :+
    jmp @killed
:
    sta ent_hp,x
    lda ent_kind,x
    cmp #ENT_BOSS
    beq :+
    jmp @hit
:
    lda ent_hp,x
    sta boss_hp
    lda rg_veteran
    beq @normal_phase
    lda boss_hp
    cmp #9             ; Veteran enrages at eight HP or less.
    bcs @hit
    bra @enrage
@normal_phase:
    lda boss_hp
    cmp #6             ; Preserve the original Standard campaign behavior.
    bcs @hit
@enrage:
    lda #1
    sta boss_phase
    lda #3
    sta boss_phase_mask
    jmp @hit
@killed:
    lda ent_kind,x
    cmp #ENT_BOSS
    bne :+
    stz boss_hp
:
    stz ent_hp,x
    stz ent_kind,x
    inc rg_kills
    rep #$20
    .a16
    lda score_lo
    clc
    adc #25
    sta score_lo
    sep #$20
    .a8
@hit:
    lda #1
    jsr spc_play_sfx
    ldx rg_shot_slot
    jmp @remove
@other:
    inx
    cpx #MAX_ENTS
    beq :+
    jmp @target
:
    ldx rg_shot_slot
    jmp @next
@remove:
    stz rg_proj_act,x
@next:
    inx
    cpx #RG_PROJS
    beq :+
    jmp @loop
:
    rts

rg_hurt:
    lda state
    cmp #ST_PLAY
    beq :+
    jmp @done
:
    lda lives
    bne :+
    jmp @done
:
    lda invuln_t
    beq :+
    jmp @done
:
    lda #RULE_INVULN
    sta invuln_t
    lda #3
    jsr spc_play_sfx
    dec hp
    beq :+
    jmp @done
:
    dec lives
    bne :+
    jmp @over
:
    lda rg_hp_cap
    sta hp
    rts
@over:
    lda rg_p2_lives
    beq :+
    jmp @done
:
    lda #ST_GAMEOVER
    sta state
    jsr bg3_clear
    ldx #.loword(RG_OVER)
    lda #12
    jsr rg_center
@done:
    rts

rg_render:
    jsr oam_clear
    lda lives
    bne :+
    jmp @p2
:
    lda invuln_t
    and #4
    beq :+
    jmp @p2
:
    lda px_lo
    sta tmp0
    lda py_lo
    sta tmp1
    lda joy1_cur
    and #$C0
    beq :+
    lda #4
    bra @p1_frame
:
    lda joy1_cur+1
    and #$0F
    beq :+
    lda frame
    and #8
    lsr a
    lsr a
    bra @p1_frame
:
    lda #0
@p1_frame:
    sta tmp2
    lda #$20
    sta tmp3
    lda rg_aim_x
    bpl :+
    lda #$60
    sta tmp3
:
    lda #0
    jsr oam_push_16
@p2:
    lda rg_p2_lives
    bne :+
    jmp @enemies
:
    lda rg_p2_inv
    and #4
    beq :+
    jmp @enemies
:
    lda rg_p2_x
    sta tmp0
    lda rg_p2_y
    sta tmp1
    lda joy2_cur
    and #$C0
    beq :+
    lda #4
    bra @p2_frame
:
    lda joy2_cur+1
    and #$0F
    beq :+
    lda frame
    and #8
    lsr a
    lsr a
    bra @p2_frame
:
    lda #0
@p2_frame:
    sta tmp2
    lda #$2C
    sta tmp3
    lda rg_p2_aim_x
    bpl :+
    lda #$6C
    sta tmp3
:
    lda #0
    jsr oam_push_16
@enemies:
    ldx #0
@enemy:
    lda ent_kind,x
    bne :+
    jmp @enext
:
    jsr rg_visible
    bcc :+
    jmp @enext
:
    lda ent_x_lo,x
    sta tmp0
    lda rg_ey
    sta tmp1
    lda ent_kind,x
    cmp #ENT_BOSS
    bne :+
    jmp @guardian
:
    cmp #ENT_TURRET
    beq @sentry_draw
    cmp #ENT_FLYER
    bne @walker
@sentry_draw:
    lda frame
    and #8
    lsr a
    lsr a
    ora #$20
    sta tmp2
    lda ent_kind,x
    cmp #ENT_FLYER
    bne @regular_sentry
    lda rg_veteran
    beq @regular_sentry
    lda #$2E
    bra @enemy_draw
@regular_sentry:
    lda #$24
    jmp @enemy_draw
@walker:
    lda frame
    and #8
    lsr a
    lsr a
    clc
    adc #$06
    sta tmp2
    lda #$22
@enemy_draw:
    sta tmp3
    phx
    lda #0
    jsr oam_push_16
    plx
    jmp @enext
@guardian:
    ; Only fully visible 32x32 guardians occupy four large OBJ slots.
    ; They enter at the top and remain north of extraction.
    lda rg_ey
    cmp #192
    bcc :+
    jmp @enext
:
    phx
    lda #$28
    sta tmp2
    lda #$26
    sta tmp3
    lda boss_phase
    beq :+
    lda #$2E
    sta tmp3
:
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
    plx
@enext:
    inx
    cpx #MAX_ENTS
    beq :+
    jmp @enemy
:
    ldx #0
@bullet:
    lda rg_proj_act,x
    bne :+
    jmp @bnext
:
    lda rg_proj_x,x
    clc
    adc #4
    sta tmp0
    lda rg_proj_y,x
    clc
    adc #4
    sta tmp1
    lda rg_proj_type,x
    clc
    adc #$60
    sta tmp2
    lda #$2A
    cpx #4
    bcc :+
    lda #$24
:
    sta tmp3
    phx
    jsr rg_oam_8
    plx
@bnext:
    inx
    cpx #RG_PROJS
    beq :+
    jmp @bullet
:
    rts

; OAM high table was zeroed by oam_clear; low coordinate and small-size
; flags remain 0. 14 large + 6 small = at most 34 tiles on any scanline.
rg_oam_8:
    lda oam_count
    cmp #CFG_SPRITE_BUDGET
    bcc :+
    jmp @done
:
    ldx oam_slot
    lda tmp0
    sta OAM_BUF,x
    lda tmp1
    sta OAM_BUF+1,x
    lda tmp2
    sta OAM_BUF+2,x
    lda tmp3
    sta OAM_BUF+3,x
    inx
    inx
    inx
    inx
    stx oam_slot
    inc oam_count
@done:
    rts

rg_stage_caption:
    lda cur_level
    asl a
    tax8
    rep #$20
    .a16
    lda f:RG_STAGE_NAME_PTR,x
    sta ptr_lo
    sep #$20
    .a8
    lda #.bankbyte(RG_STAGE_NAME_0)
    sta ptr_bank
    stz tmp1
    lda #3
    sta tmp2
    jmp bg3_puts_centered

 ; Fixed labels only need to be written after the stage clears BG3.
rg_hud_static:
    lda #.bankbyte(RG_HUD)
    sta ptr_bank
    ldx #.loword(RG_HUD)
    stx ptr_lo
    lda #1
    sta tmp0
    sta tmp1
    lda #4
    sta tmp2
    jsr bg3_puts
    lda #16
    sta tmp0
    lda cur_level
    inc a
    jsr bg3_put_u8_2d
    lda #24
    sta tmp0
    lda stage_goal
    jsr bg3_put_u8_2d
    lda boss_phase_mask
    beq :+
    ldx #.loword(RG_BOSS_HUD)
    stx ptr_lo
    lda #23
    sta tmp0
    lda #3
    sta tmp1
    jsr bg3_puts
:
    lda rg_veteran
    beq :+
    ldx #.loword(RG_VETERAN_HUD)
    stx ptr_lo
    lda #2
    sta tmp1
    lda #23
    sta tmp0
    jsr bg3_puts
:
    lda rg_coop
    beq @done
    ldx #.loword(RG_HUD2)
    stx ptr_lo
    lda #2
    sta tmp1
    lda #1
    sta tmp0
    jsr bg3_puts
@done:
    rts

rg_hud:
    lda #1
    sta tmp1
    lda #4
    sta tmp2
    lda #5
    sta tmp0
    lda hp
    jsr bg3_put_u8_2d
    lda #9
    sta tmp0
    lda lives
    jsr bg3_put_u8_2d
    lda #13
    sta tmp0
    lda rg_weapon
    jsr rg_hud_weapon
    lda #21
    sta tmp0
    lda stage_items
    jsr bg3_put_u8_2d
    lda #28
    sta tmp0
    lda rg_kills
    jsr bg3_put_u8_2d
    lda boss_phase_mask
    beq @team_hud
    lda #28
    sta tmp0
    lda #3
    sta tmp1
    lda boss_hp
    jsr bg3_put_u8_2d
@team_hud:
    lda rg_coop
    beq @lock
    lda #2
    sta tmp1
    lda #5
    sta tmp0
    lda rg_p2_hp
    jsr bg3_put_u8_2d
    lda #9
    sta tmp0
    lda rg_p2_lives
    jsr bg3_put_u8_2d
    lda #13
    sta tmp0
    lda rg_p2_weapon
    jsr rg_hud_weapon
@lock:
    lda rg_gate_wait
    cmp rg_gate_drawn
    beq @done
    sta rg_gate_drawn
    ldx #.loword(RG_LOCK_CLEAR)
    cmp #0
    beq :+
    ldx #.loword(RG_LOCK)
:
    lda #.bankbyte(RG_LOCK)
    sta ptr_bank
    stx ptr_lo
    lda #1
    sta tmp0
    lda #3
    sta tmp1
    lda #4
    sta tmp2
    jsr bg3_puts
@done:
    lda rg_flux
    cmp rg_flux_drawn
    beq @return
    sta rg_flux_drawn
    ldx #.loword(RG_FLUX_LOCK)
    cmp #0
    beq :+
    ldx #.loword(RG_FLUX_READY)
:
    lda #.bankbyte(RG_FLUX_READY)
    sta ptr_bank
    stx ptr_lo
    lda #16
    sta tmp0
    lda #2
    sta tmp1
    lda #4
    sta tmp2
    jmp bg3_puts
@return:
    rts
rg_hud_weapon:
    tax8
    lda f:RG_WEAPON_GLYPH,x
    jmp bg3_putc

RG_LOCK: .byte "CORE LOCK",0
RG_LOCK_CLEAR: .byte "         ",0
RG_WEAPON_GLYPH: .byte "PTLF"
RG_FLUX_LOCK: .byte "F LOCK ",0
RG_FLUX_READY: .byte "F READY",0
RG_HUD: .byte "P1 H00 L00 W0 S00  C00/00 K00",0
RG_HUD2: .byte "P2 H00 L00 W0",0
RG_BOSS_HUD: .byte "BOSS 00",0
RG_START: .byte "P1 START: SOLO",0
RG_COOP: .byte "P2 START: CO-OP",0
RG_CONTROLS: .byte "A/X FIRE  Y: P/T/L+F",0
RG_CONTINUE: .byte "B: CONTINUE SAVE",0
RG_STANDARD: .byte "SELECT: STANDARD",0
RG_VETERAN: .byte "SELECT: VETERAN ",0
RG_STRAFE: .byte "L/R AIM   CORE UNLOCKS F",0
RG_PAUSE_HINT: .byte "START: PAUSE IN GAME",0
RG_PAUSE_MSG: .byte "PAUSED - START TO RESUME",0
RG_PAUSE_CLEAR: .byte "                        ",0
RG_VETERAN_HUD: .byte "VETERAN",0
RG_VICTORY: .byte "RELAY SECURED - START: TITLE",0
RG_OVER: .byte "SIGNAL LOST - START: TITLE",0

.include "data.inc"
