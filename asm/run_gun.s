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
rg_probe     = $BC
rg_shot_slot = $BD ; word
rg_uploads   = $BF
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
    lda joy1_new+1
    and #$10
    bne :+
    jmp main_loop
:
    jsr rg_title
    jmp main_loop
@title:
    lda joy1_new+1
    and #$10
    bne :+
    jmp @continue
:
    stz cur_level
    jsr sram_reset_progress
    jmp @start
@continue:
    lda sram_valid
    bne :+
    jmp main_loop
:
    lda joy1_new+1
    and #$80
    bne :+
    jmp main_loop
:
    jsr sram_restore
@start:
    lda #RULE_LIVES
    sta lives
    stz shots_fired
    jsr rg_start_stage
    jmp main_loop
@play:
    jsr rg_move
    jsr rg_fire
    jsr rg_enemies
    jsr rg_projectiles
    lda state
    cmp #ST_PLAY
    beq :+
    jmp main_loop
:
    jsr rg_render
    jsr rg_hud
    lda px_lo
    sta tmp0
    lda py_lo
    sta tmp1
    jsr rg_tile
    cmp #MT_EXIT
    beq :+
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
    lda #2
    jsr spc_play_song
    jsr bg3_clear
    ldx #.loword(RG_VICTORY)
    lda #12
    jsr rg_center
    jmp main_loop

rg_title:
    stz state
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
    lda #15
    jsr rg_center
    lda sram_valid
    bne :+
    jmp @done
:
    ldx #.loword(RG_CONTINUE)
    lda #17
    jsr rg_center
@done:
    rts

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
    lda #RULE_PLAYER_HP
    sta hp
    jsr rg_load_stage
    jsr bg3_clear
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
    jsr apply_stage_visuals
    stz col_q_dirty
    stz cam_x_lo
    stz cam_x_hi
    stz px_hi
    stz py_hi
    stz invuln_t
    stz fire_cd
    stz rg_aim_x
    stz rg_uploads
    lda #$FF
    sta rg_aim_y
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
    stz proj_act,x
    inx
    cpx #MAX_PROJ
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
    lda stage_enemy_hp
    sta ent_hp,x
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

rg_move:
    stz rg_dx
    stz rg_dy
    stz rg_scroll_delta
    lda invuln_t
    beq :+
    dec invuln_t
:
    lda joy1_cur+1
    and #$03
    cmp #$01
    bne :+
    inc rg_dx
:
    cmp #$02
    bne :+
    dec rg_dx
:
    lda joy1_cur+1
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
    lda rg_dx
    sta rg_aim_x
    lda rg_dy
    sta rg_aim_y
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
    jmp @scroll
:
    sta tmp1
    jsr rg_solid
    bcc :+
    jmp @scroll
:
    lda tmp1
    sta py_lo
@scroll:
    lda rg_dy
    bmi :+
    jmp @next
:
    lda py_lo
    cmp #96
    bcc :+
    jmp @next
:
    lda cam_y_lo
    ora cam_y_hi
    bne :+
    jmp @next
:
    rep #$20
    .a16
    dec cam_y_lo
    inc cam_x_lo
    sep #$20
    .a8
    inc py_lo
    inc rg_scroll_delta
@next:
    dec rg_steps
    beq :+
    jmp @step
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

; A/X held fires along the eight-way facing. Three player slots, one
; independently reserved enemy projectile slot.
rg_fire:
    lda fire_cd
    bne :+
    jmp @check
:
    dec fire_cd
    rts
@check:
    lda joy1_cur
    and #$C0
    bne :+
    jmp @done
:
    ldx #0
@find:
    lda proj_act,x
    bne :+
    jmp @spawn
:
    inx
    cpx #3
    beq :+
    jmp @find
:
@done:
    rts
@spawn:
    lda #12
    sta fire_cd
    lda #1
    sta proj_act,x
    stz proj_from_e,x
    lda px_lo
    sta proj_x_lo,x
    lda py_lo
    sta proj_y,x
    lda rg_aim_x
    asl a
    asl a
    sta proj_vx,x
    lda rg_aim_y
    asl a
    asl a
    sta proj_vy,x
    inc shots_fired
    lda #2
    jmp spc_play_sfx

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

rg_enemies:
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
    cmp #ENT_WALKER
    beq :+
    jmp @contact
:
    lda frame
    and #3
    beq :+
    jmp @contact
:
    lda ent_x_lo,x
    cmp px_lo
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
    lda rg_ey
    sta tmp1
    jsr rg_solid
    bcc :+
    jmp @contact
:
    lda tmp0
    sta ent_x_lo,x
@contact:
    lda ent_x_lo,x
    sec
    sbc px_lo
    clc
    adc #12
    cmp #24
    bcc :+
    jmp @shoot
:
    lda rg_ey
    sec
    sbc py_lo
    clc
    adc #12
    cmp #24
    bcc :+
    jmp @shoot
:
    phx
    jsr rg_hurt
    plx
@shoot:
    lda ent_kind,x
    cmp #ENT_TURRET
    beq :+
    jmp @next
:
    lda frame
    and #$3F
    beq :+
    jmp @next
:
    lda proj_act+3
    beq :+
    jmp @next
:
    lda #1
    sta proj_act+3
    sta proj_from_e+3
    lda ent_x_lo,x
    sta proj_x_lo+3
    cmp px_lo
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
    sta proj_vx+3
    lda rg_ey
    sta proj_y+3
    cmp py_lo
    bcs :+
    jmp @edown
:
    lda #$FE
    jmp @evy
@edown:
    lda #2
@evy:
    sta proj_vy+3
@next:
    inx
    cpx #MAX_ENTS
    beq :+
    jmp @loop
:
    rts

rg_projectiles:
    ldx #0
@loop:
    lda proj_act,x
    bne :+
    jmp @next
:
    lda proj_x_lo,x
    clc
    adc proj_vx,x
    sta proj_x_lo,x
    sta tmp0
    lda proj_y,x
    clc
    adc rg_scroll_delta
    clc
    adc proj_vy,x
    sta proj_y,x
    sta tmp1
    jsr rg_solid
    bcc :+
    jmp @remove
:
    cpx #3
    beq :+
    jmp @hit_enemy
:
    lda proj_x_lo,x
    sec
    sbc px_lo
    clc
    adc #12
    cmp #24
    bcc :+
    jmp @next
:
    lda proj_y,x
    sec
    sbc py_lo
    clc
    adc #12
    cmp #24
    bcc :+
    jmp @next
:
    phx
    jsr rg_hurt
    plx
    jmp @remove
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
    lda ent_x_lo,x
    sec
    sbc proj_x_lo,y
    clc
    adc #12
    cmp #24
    bcc :+
    jmp @other
:
    lda rg_ey
    sec
    sbc proj_y,y
    clc
    adc #12
    cmp #24
    bcc :+
    jmp @other
:
    dec ent_hp,x
    beq :+
    jmp @hit
:
    stz ent_kind,x
    inc stage_items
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
    stz proj_act,x
@next:
    inx
    cpx #MAX_PROJ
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
    lda #RULE_PLAYER_HP
    sta hp
    rts
@over:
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
    lda invuln_t
    and #4
    beq :+
    jmp @enemies
:
    lda px_lo
    sta tmp0
    lda py_lo
    sta tmp1
    lda #0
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
    cmp #ENT_TURRET
    beq :+
    jmp @walker
:
    lda #$20
    sta tmp2
    lda #$24
    jmp @enemy_draw
@walker:
    lda #$06
    sta tmp2
    lda #$22
@enemy_draw:
    sta tmp3
    phx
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
    lda proj_act,x
    bne :+
    jmp @bnext
:
    lda proj_x_lo,x
    sta tmp0
    lda proj_y,x
    sta tmp1
    lda #$0E
    sta tmp2
    lda #$28
    cpx #3
    bne :+
    lda #$2A
:
    sta tmp3
    phx
    lda #0
    jsr oam_push_16
    plx
@bnext:
    inx
    cpx #MAX_PROJ
    beq :+
    jmp @bullet
:
    rts

rg_hud:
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
    lda #4
    sta tmp0
    lda hp
    jsr bg3_put_u8_2d
    lda #11
    sta tmp0
    lda lives
    jsr bg3_put_u8_2d
    lda #20
    sta tmp0
    lda cur_level
    inc a
    jsr bg3_put_u8_2d
    lda #27
    sta tmp0
    lda stage_items
    jmp bg3_put_u8_2d

RG_HUD: .byte "HP    LIFE    STG    K.O.",0
RG_START: .byte "START: DEPLOY  A/X: FIRE",0
RG_CONTINUE: .byte "B: CONTINUE SAVE",0
RG_VICTORY: .byte "RELAY SECURED - START: TITLE",0
RG_OVER: .byte "SIGNAL LOST - START: TITLE",0

.include "data.inc"
