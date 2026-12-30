; P35 native arcade families. Shared Mode 1 rendering, distinct native state.
arc_round_wins   = $B1
arc_round_losses = $B2
arc_remaining    = $B3
arc_clock        = $B4
arc_subclock     = $B5
arc_flight       = $B6
arc_goals        = $B7
arc_misses       = $B8
arc_light        = $B9
arc_heavy        = $BA
arc_blocks       = $BB
arc_kills        = $BC
arc_range        = $BD
arc_damage       = $BE
arc_cursor       = $BF
arc_max          = $C0

arcade_reset_campaign:
    stz arc_light
    stz arc_heavy
    stz arc_blocks
    stz arc_kills
    stz arc_misses
    rts

arcade_stage_init:
    stz arc_round_wins
    stz arc_round_losses
    stz arc_goals
    stz arc_flight
    lda lvl_width
    dec a
    dec a
    rep #$20
    .a16
    and #$00FF
    asl a
    asl a
    asl a
    asl a
.if CFG_SPORTS
    lda #112
.endif
    sta arc_max
    sep #$20
    .a8
    jmp arcade_reset_round

arcade_reset_round:
    lda #RULE_PLAYER_HP
    sta hp
    stz fire_cd
    stz invuln_t
    stz slash_t
    lda #60
    sta arc_clock
    sta arc_subclock
    stz arc_remaining
    ldx #0
@count:
    lda ent_kind,x
    beq :+
    inc arc_remaining
    stz ent_timer,x
:
    inx
    cpx #MAX_ENTS
    bne @count
    rts

arcade_tick:
    jsr arcade_move
.if CFG_SPORTS
    jsr arcade_sports_tick
    lda state
    cmp #ST_PLAY
    bne @done
    jsr arcade_clock_tick
    bne @done
    jmp arcade_fail_stage
.else
    jsr arcade_attack
.if CFG_FIGHTING
    lda arc_remaining
    bne :+
    jmp arcade_round_win
:
.endif
    jsr arcade_enemy_tick
    lda state
    cmp #ST_PLAY
    bne @done
.if CFG_FIGHTING
    lda hp
    bne :+
    jmp arcade_round_loss
:
    jsr arcade_clock_tick
    bne @done
    lda hp
    cmp ent_hp
    bcc :+
    beq :+
    jmp arcade_round_win
:
    jmp arcade_round_loss
.else
    jsr update_camera
    jsr check_pickups_and_exit
.endif
.endif
@done:
    rts

arcade_clock_tick:
    dec arc_subclock
    bne @read
    lda #60
    sta arc_subclock
    dec arc_clock
@read:
    lda arc_clock
    rts

; World-space horizontal movement; belt uses the existing BG1 ring streamer.
arcade_move:
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_RIGHT
    sep #$20
    .a8
    beq @left
    stz facing
    rep #$20
    .a16
    lda px_lo
    clc
    adc #RULE_MOVE_SPEED
    cmp arc_max
    bcc :+
    lda arc_max
:
.if CFG_FIGHTING
    sta tmp_w0
    lda ent_x_lo
    and #$00FF
    sec
    sbc #16
    cmp tmp_w0
    bcc :+
    lda tmp_w0
:
.endif
    sta px_lo
    sep #$20
    .a8
    bra @vertical
@left:
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_LEFT
    sep #$20
    .a8
    beq @vertical
    lda #1
    sta facing
    rep #$20
    .a16
    lda px_lo
    sec
    sbc #RULE_MOVE_SPEED
    cmp #16
    bcs :+
    lda #16
:
    sta px_lo
    sep #$20
    .a8
@vertical:
.if !CFG_FIGHTING
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_UP
    sep #$20
    .a8
    beq @down
    lda py_lo
    sec
    sbc #RULE_MOVE_SPEED
    cmp #64
    bcs :+
    lda #64
:
    sta py_lo
    rts
@down:
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_DOWN
    sep #$20
    .a8
    beq @done
    lda py_lo
    clc
    adc #RULE_MOVE_SPEED
    cmp #160
    bcc :+
    lda #160
:
    sta py_lo
.endif
@done:
    rts

.if !CFG_SPORTS
; C set when enemy within arc_range horizontally (world coordinates).
arcade_xnear:
    lda ent_x_lo,x
    sta tmp_w0
    lda ent_x_hi,x
    sta tmp_w0+1
    lda arc_range
    sta tmp_w1
    stz tmp_w1+1
    rep #$20
    .a16
    lda tmp_w1
    asl a
    sta tmp_w2
    lda px_lo
    sec
    sbc tmp_w0
    clc
    adc tmp_w1
    cmp tmp_w2
    sep #$20
    .a8
    bcc @yes
    clc
    rts
@yes:
    sec
    rts

arcade_near:
    jsr arcade_xnear
    bcc @no
    lda py_lo
    sec
    sbc ent_y,x
    clc
    adc #16
    cmp #32
    bcs @no
    sec
    rts
@no:
    clc
    rts

; Edge-triggered melee; heavy has greater range/damage but longer recovery.
arcade_attack:
    lda fire_cd
    beq :+
    rts
:
    rep #$20
    .a16
    lda joy1_new
    and #BTN_X
    sep #$20
    .a8
    beq @light
    lda #2
    sta arc_damage
    lda #34
    sta arc_range
    lda #24
    sta fire_cd
    inc arc_heavy
    bra @swing
@light:
    rep #$20
    .a16
    lda joy1_new
    and #BTN_A
    sep #$20
    .a8
    bne :+
    rts
:
    lda #1
    sta arc_damage
    lda #23
    sta arc_range
    lda #11
    sta fire_cd
    inc arc_light
@swing:
    lda #8
    sta slash_t
    inc interact_cnt
    lda #3
    jsr spc_play_sfx
    ldx #0
@scan:
    lda ent_kind,x
    beq @next
    jsr arcade_near
    bcc @next
    lda ent_hp,x
    sec
    sbc arc_damage
    beq @kill
    bcc @kill
    sta ent_hp,x
    bra @next
@kill:
    stz ent_hp,x
    stz ent_kind,x
    dec arc_remaining
    inc arc_kills
    jsr add_score_50
@next:
    inx
    cpx #MAX_ENTS
    bne @scan
    rts

; Proximity activates enemies. An adjacent opponent has a 24-frame
; windup; leaving range cancels it. Block counters are native actions.
arcade_enemy_tick:
    ldx #0
@scan:
    lda ent_kind,x
    bne :+
    jmp @next
:
    lda #21
    sta arc_range
    jsr arcade_near
    bcc @approach
    inc ent_timer,x
    lda ent_timer,x
    cmp #24
    bcs :+
    jmp @next
:
    stz ent_timer,x
    txa
    sta arc_cursor
    rep #$20
    .a16
    lda joy1_cur
    and #BTN_B
    sep #$20
    .a8
    beq @damage
    inc arc_blocks
    bra @restore
@damage:
.if CFG_FIGHTING
    lda invuln_t
    bne @restore
    lda #RULE_INVULN
    sta invuln_t
    dec hp
    beq @finished
.else
    jsr hurt_player
    lda state
    cmp #ST_PLAY
    bne @finished
.endif
@restore:
    lda arc_cursor
    tax8
    bra @next
@finished:
    rts
@approach:
    stz ent_timer,x
    lda anim_t
    and #3
    bne @next
    lda #96
    sta arc_range
    jsr arcade_xnear
    bcc @next
    ; Move toward player on the world X axis, including across screen seams.
    rep #$20
    .a16
    lda px_lo
    cmp tmp_w0
    sep #$20
    .a8
    beq @y
    bcc @left
    inc ent_x_lo,x
    bne @y
    inc ent_x_hi,x
    bra @y
@left:
    lda ent_x_lo,x
    bne :+
    dec ent_x_hi,x
:
    dec ent_x_lo,x
@y:
.if CFG_BRAWLER
    lda ent_y,x
    cmp py_lo
    beq @next
    bcs @up
    inc ent_y,x
    bra @next
@up:
    dec ent_y,x
.endif
@next:
    inx
    cpx #MAX_ENTS
    beq :+
    jmp @scan
:
    rts
.endif

.if CFG_FIGHTING
arcade_round_win:
    inc arc_round_wins
    lda arc_round_wins
    cmp #2
    bcc @reset
    jmp advance_stage
@reset:
    jsr load_level
    jmp arcade_reset_round

arcade_round_loss:
    inc arc_round_losses
    lda arc_round_losses
    cmp #2
    bcs arcade_fail_stage
    jsr load_level
    jmp arcade_reset_round
.endif

.if CFG_SPORTS
; The ball occupies OBJ projectile slot zero but is governed only by this
; sports state machine. Goalie starts centered and tracks with a slow step.
arcade_sports_tick:
    lda #1
    sta proj_act
    stz proj_x_hi
    stz proj_from_e
    lda arc_flight
    bne @flight
    lda px_lo
    clc
    adc #12
    sta proj_x_lo
    lda py_lo
    sta proj_y
    rep #$20
    .a16
    lda joy1_new
    and #BTN_A
    sep #$20
    .a8
    beq @done
    lda #1
    sta arc_flight
    inc shots_fired
    lda #3
    jmp spc_play_sfx
@flight:
    lda anim_t
.if RULE_DIFFICULTY = 2
    and #3
.elseif RULE_DIFFICULTY = 0
    and #15
.else
    and #7
.endif
    bne @move
    lda ent_y
    cmp proj_y
    beq @move
    bcs @keeper_up
    inc ent_y
    bra @move
@keeper_up:
    dec ent_y
@move:
    lda proj_x_lo
    clc
    adc #8
    sta proj_x_lo
    cmp #204
    bcc @done
    cmp #216
    bcs @goal_test
    lda proj_y
    sec
    sbc ent_y
    clc
    adc #12
    cmp #24
    bcc @miss
    rts
@goal_test:
    lda proj_y
    cmp #80
    bcc @miss
    cmp #145
    bcs @miss
    inc arc_goals
    jsr add_score_50
    lda #5
    jsr spc_play_sfx
    lda arc_goals
    cmp #3
    bcc @reset
    stz arc_flight
    jmp advance_stage
@miss:
    inc arc_misses
    lda #4
    jsr spc_play_sfx
@reset:
    stz arc_flight
    lda #112
    sta ent_y
@done:
    rts
.endif

arcade_fail_stage:
    dec lives
    beq @over
    jmp start_stage
@over:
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
    jmp bg3_puts

arcade_hud:
    lda #1
    sta tmp0
    sta tmp1
    lda #4
    sta tmp2
    lda #.bankbyte(ARC_LABEL)
    sta ptr_bank
    ldx #.loword(ARC_LABEL)
    stx ptr_lo
    jsr bg3_puts
.if CFG_FIGHTING
    lda #4
    sta tmp0
    lda hp
    jsr bg3_put_u8_2d
    lda #11
    sta tmp0
    lda ent_hp
    jsr bg3_put_u8_2d
    lda #16
    sta tmp0
    lda arc_round_wins
    clc
    adc #'0'
    jsr bg3_putc
    lda #20
    sta tmp0
    lda arc_round_losses
    clc
    adc #'0'
    jsr bg3_putc
    lda #24
    sta tmp0
    lda arc_clock
    jsr bg3_put_u8_2d
.elseif CFG_SPORTS
    lda #7
    sta tmp0
    lda arc_goals
    clc
    adc #'0'
    jsr bg3_putc
    lda #16
    sta tmp0
    lda arc_misses
    jsr bg3_put_u8_2d
    lda #24
    sta tmp0
    lda arc_clock
    jsr bg3_put_u8_2d
.else
    lda #4
    sta tmp0
    lda hp
    jsr bg3_put_u8_2d
    lda #12
    sta tmp0
    lda arc_remaining
    jsr bg3_put_u8_2d
    jmp draw_stage_goal
.endif
    rts

.if CFG_FIGHTING
ARC_LABEL: .byte "HP:00 CPU:00 W:0 L:0 T:00",0
.elseif CFG_SPORTS
ARC_LABEL: .byte "GOALS:0/3 MISS:00 TIME:00",0
.else
ARC_LABEL: .byte "HP:00 FOES:00 A/X HIT B BLOCK",0
.endif
