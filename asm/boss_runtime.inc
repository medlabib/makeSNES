; Native, authored boss phases shared by all three Mode 1 engines.
; The entity's HP is the total remaining fight HP; phase HP and period are
; independent. No opponent can skip a phase by a single hit. A=8, X/Y=16.
boss_reset:
    stz boss_hp
    stz boss_phase
    stz boss_phase_hp
    stz boss_atk_t
    stz boss_warn
    stz boss_shots
    stz boss_atk_events
    stz boss_phase_mask
    rts

boss_spawn:
    lda #MECH_BOSS_HP
    sta ent_hp, x
    sta boss_hp
    lda #1
    sta boss_phase
    jsr boss_load_phase
    rts

boss_load_phase:
    phx
    lda boss_phase
    dec a
    tax8
    lda f:BOSS_HP_TABLE, x
    sta boss_phase_hp
    lda f:BOSS_TICK_TABLE, x
    sta boss_tick_period
    sta boss_atk_t
    lda f:BOSS_PHASE_BITS, x
    ora boss_phase_mask
    sta boss_phase_mask
    stz boss_warn
    plx
    rts

; X=the boss slot, called after one successful damage point.
boss_sync_hit:
    lda ent_hp, x
    sta boss_hp
    beq @defeated
    dec boss_phase_hp
    bne @done
    inc boss_phase
    jsr boss_load_phase
    rts
@defeated:
    stz boss_phase_hp
    stz boss_atk_t
    stz boss_warn
@done:
    rts

; Count only visible, active boss updates, not title, cutscenes or offscreen
; time. Each authored clock produces a final 12-update warning before fire.
boss_tick:
.if MECH_BOSS_AUTHORED
    lda boss_hp
    beq @done
    dec boss_atk_t
    beq @attack
    lda boss_atk_t
    cmp #13
    bcs @quiet
    lda #1
    sta boss_warn
    rts
@quiet:
    stz boss_warn
    rts
@attack:
    stz boss_warn
    lda boss_tick_period
    sta boss_atk_t
    jsr boss_fire
@done:
.endif
    rts

; Distinct attacks: phase 1 straight bolt along the primary axis,
; phase 2 aimed diagonal bolt, phase 3 bounded three-way spread.
; Reserve slot 0 for player projectiles. X remains the boss slot.
boss_fire:
    lda boss_shots
    sta boss_shots_before
    stz boss_vy
.if BOSS_RPG
    lda px_lo
    cmp ent_x_lo, x
.else
    lda ent_x_lo, x
    sta tmp_w0
    lda ent_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    lda px_lo
    cmp tmp_w0
    sep #$20
    .a8
.endif
    bcc @left
    lda #3
    bra @store_x
@left:
    lda #$FD
@store_x:
    sta boss_vx
.if BOSS_RPG
    ; If the player is in the same column, the straight attack uses Y.
    lda px_lo
    sec
    sbc ent_x_lo, x
    clc
    adc #12
    cmp #24
    bcs @phase
    stz boss_vx
    lda py_lo
    cmp ent_y, x
    bcc @up_axis
    lda #3
    bra @store_y_axis
@up_axis:
    lda #$FD
@store_y_axis:
    sta boss_vy
.endif
@phase:
    lda boss_phase
    cmp #2
    bne @straight_or_spread
    ; Phase 2 adjusts Y toward the player when outside a small dead zone.
    lda py_lo
    sec
    sbc ent_y, x
    clc
    adc #12
    cmp #24
    bcc @straight_or_spread
    lda py_lo
    cmp ent_y, x
    bcc @up
    lda #2
    bra @aim_y
@up:
    lda #$FE
@aim_y:
    sta boss_vy
@straight_or_spread:
    jsr boss_spawn_shot
    lda boss_phase
    cmp #3
    bne @events
    lda boss_vx
    beq @vertical_fan
    lda #$FF
    sta boss_vy
    jsr boss_spawn_shot
    lda #1
    sta boss_vy
    jsr boss_spawn_shot
    bra @events
@vertical_fan:
    lda #$FF
    sta boss_vx
    jsr boss_spawn_shot
    lda #1
    sta boss_vx
    jsr boss_spawn_shot
@events:
    lda boss_shots
    cmp boss_shots_before
    beq @done
    lda boss_atk_events
    cmp #255
    beq @done
    inc boss_atk_events
@done:
    rts

boss_spawn_shot:
    ldy #1
@slot:
    lda proj_act, y
    beq @use
    iny
    cpy #MAX_PROJ
    bne @slot
    rts
@use:
    lda #1
    sta proj_act, y
    sta proj_from_e, y
    lda ent_x_lo, x
    sta proj_x_lo, y
.if BOSS_RPG
    lda cur_room
    sta proj_room, y
    lda #0
    sta proj_x_hi, y
.else
    lda ent_x_hi, x
    sta proj_x_hi, y
.endif
    lda ent_y, x
    sta proj_y, y
    lda boss_vx
    sta proj_vx, y
    lda boss_vy
    sta proj_vy, y
    lda #64
    sta proj_ttl, y
    lda boss_shots
    cmp #255
    beq @done
    inc boss_shots
@done:
    rts

; Palette changes make the phase and incoming attack visible on a CRT.
boss_palette:
    lda boss_warn
    beq @phase
    lda #$2C              ; amber warning
    rts
@phase:
    lda boss_phase
    cmp #2
    beq @two
    cmp #3
    beq @three
    lda #$26
    rts
@two:
    lda #$24
    rts
@three:
    lda #$28
    rts

; HUD fits alongside stage goals and the shmup's life count.
boss_hud:
    lda lvl_has_boss
    beq @done
    lda #2
    sta tmp1
    lda #20
    sta tmp0
    lda #4
    sta tmp2
    lda #'B'
    jsr bg3_putc
    inc tmp0
    lda #':'
    jsr bg3_putc
    inc tmp0
    lda boss_hp
    jsr bg3_put_u8_2d
    inc tmp0
    lda #'P'
    jsr bg3_putc
    inc tmp0
    lda boss_phase
    clc
    adc #'0'
    jsr bg3_putc
    inc tmp0
    lda boss_warn
    beq @clear
    lda #'!'
    bra @put
@clear:
    lda #' '
@put:
    jsr bg3_putc
@done:
    rts

BOSS_HP_TABLE: .byte MECH_BOSS_HP1, MECH_BOSS_HP2, MECH_BOSS_HP3
BOSS_TICK_TABLE: .byte MECH_BOSS_T1, MECH_BOSS_T2, MECH_BOSS_T3
BOSS_PHASE_BITS: .byte 1, 2, 4
