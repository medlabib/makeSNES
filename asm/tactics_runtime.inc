; P34 native tactical grid engine. Coordinates are aligned 16-pixel cells.
; One player unit, 2 moves + 1 directed strike, then explicit End Turn.
; Opponents own one legal movement or attack each per enemy phase.
tac_phase       = $B1
tac_moves       = $B2
tac_attacks     = $B3
tac_cursor      = $B4
tac_wait        = $B5
tac_x           = $B6
tac_y           = $B7
tac_remaining   = $B8
tac_turns       = $B9
tac_enemy_moves = $BA
tac_enemy_hits  = $BB
tac_kills       = $BC
tac_steps       = $BD
tac_strikes     = $BE

tactics_reset_campaign:
    stz tac_turns
    stz tac_enemy_moves
    stz tac_enemy_hits
    stz tac_kills
    stz tac_steps
    stz tac_strikes
    rts

tactics_stage_init:
    lda #RULE_PLAYER_HP
    sta hp
    stz facing
    stz tac_remaining
    ldx #0
@count:
    lda ent_kind,x
    beq :+
    inc tac_remaining
:
    inx
    cpx #MAX_ENTS
    bne @count
    jmp tactics_player_phase

tactics_player_phase:
    stz tac_phase
    lda #2
    sta tac_moves
    lda #1
    sta tac_attacks
    rts

tactics_tick:
    lda tac_phase
    beq :+
    jmp tactics_enemy_tick
:
    rep #$20
    .a16
    lda joy1_new
    and #BTN_B
    sep #$20
    .a8
    beq @attack
    inc tac_turns
    lda #1
    sta tac_phase
    stz tac_cursor
    lda #8
    sta tac_wait
    inc interact_cnt
    rts
@attack:
    rep #$20
    .a16
    lda joy1_new
    and #BTN_A
    sep #$20
    .a8
    beq @right
    jmp tactics_strike
@right:
    lda joy1_new+1
    and #>BTN_RIGHT
    beq @left
    stz facing
    bra @move
@left:
    lda joy1_new+1
    and #>BTN_LEFT
    beq @down
    lda #1
    sta facing
    bra @move
@down:
    lda joy1_new+1
    and #>BTN_DOWN
    beq @up
    lda #2
    sta facing
    bra @move
@up:
    lda joy1_new+1
    and #>BTN_UP
    beq @done
    lda #3
    sta facing
@move:
    lda tac_moves
    beq @done
    jsr tactics_adjacent
    jsr tactics_free
    bcc @done
    lda tac_x
    sta px_lo
    lda tac_y
    sta py_lo
    dec tac_moves
    inc tac_steps
@done:
    rts

; Adjacent position in the player's currently selected direction.
tactics_adjacent:
    lda px_lo
    sta tac_x
    lda py_lo
    sta tac_y
    lda facing
    beq @right
    cmp #1
    beq @left
    cmp #2
    beq @down
    lda tac_y
    sec
    sbc #16
    sta tac_y
    rts
@right:
    lda tac_x
    clc
    adc #16
    sta tac_x
    rts
@left:
    lda tac_x
    sec
    sbc #16
    sta tac_x
    rts
@down:
    lda tac_y
    clc
    adc #16
    sta tac_y
    rts

tactics_strike:
    lda tac_attacks
    bne :+
    rts
:
    jsr tactics_adjacent
    ldx #0
@scan:
    lda ent_kind,x
    beq @next
    lda ent_x_lo,x
    cmp tac_x
    bne @next
    lda ent_y,x
    cmp tac_y
    bne @next
    dec tac_attacks
    inc tac_strikes
    inc interact_cnt
    dec ent_hp,x
    lda ent_kind,x
    cmp #ENT_BOSS
    bne :+
    lda ent_hp,x
    sta boss_hp
:
    lda ent_hp,x
    bne @hit
    stz ent_kind,x
    dec tac_remaining
    inc tac_kills
    jsr add_score_25
@hit:
    lda #4
    jmp spc_play_sfx
@next:
    inx
    cpx #MAX_ENTS
    bne @scan
    rts

; C=1 iff candidate is an interior, traversable, unoccupied grid cell.
tactics_free:
    lda tac_x
    cmp #16
    bcc @no
    cmp #225
    bcs @no
    lda tac_y
    cmp #32
    bcc @no
    cmp #193
    bcs @no
    cmp py_lo
    bne @tile
    lda tac_x
    cmp px_lo
    beq @no
@tile:
    lda tac_x
    lsr a
    lsr a
    lsr a
    lsr a
    clc
    adc tac_y
    tax8
    lda f:LEVEL_GRID,x
    cmp #MT_GROUND_TOP
    beq @no
    cmp #MT_GROUND_FILL
    beq @no
    cmp #MT_TREE
    beq @no
    cmp #MT_WATER
    beq @no
    ldx #0
@scan:
    lda ent_kind,x
    beq @next
    lda ent_x_lo,x
    cmp tac_x
    bne @next
    lda ent_y,x
    cmp tac_y
    beq @no
@next:
    inx
    cpx #MAX_ENTS
    bne @scan
    sec
    rts
@no:
    clc
    rts

; One opponent acts per paced tick. Empty slots do not take turns.
tactics_enemy_tick:
    dec tac_wait
    beq :+
    rts
:
    lda tac_cursor
    tax8
@scan:
    cpx #MAX_ENTS
    bcc :+
    jmp tactics_player_phase
:
    lda ent_kind,x
    bne @act
    inx
    bra @scan
@act:
    txa
    sta tac_cursor
    jsr tactics_enemy_action
    lda state
    cmp #ST_PLAY
    bne @done
    lda tac_phase
    beq @done                     ; retry may already have reset the phase
    inc tac_cursor
    lda #8
    sta tac_wait
@done:
    rts

tactics_enemy_action:
    lda ent_x_lo,x
    sta tac_x
    lda ent_y,x
    sta tac_y
    cmp py_lo
    bne @same_x
    lda tac_x
    sec
    sbc px_lo
    cmp #16
    bne :+
    jmp @hit
:
    cmp #$F0
    bne :+
    jmp @hit
:
    bra @try_x
@same_x:
    lda tac_x
    cmp px_lo
    bne @try_x
    lda tac_y
    sec
    sbc py_lo
    cmp #16
    bne :+
    jmp @hit
:
    cmp #$F0
    bne :+
    jmp @hit
:
    bra @try_y
@try_x:
    lda tac_x
    cmp px_lo
    beq @try_y
    bcc @x_plus
    sec
    sbc #16
    bra @x_store
@x_plus:
    clc
    adc #16
@x_store:
    sta tac_x
    jsr tactics_free
    bcs @commit
    lda tac_cursor
    tax8
    lda ent_x_lo,x
    sta tac_x
@try_y:
    lda tac_y
    cmp py_lo
    beq @done
    bcc @y_plus
    sec
    sbc #16
    bra @y_store
@y_plus:
    clc
    adc #16
@y_store:
    sta tac_y
    jsr tactics_free
    bcc @done
@commit:
    lda tac_cursor
    tax8
    lda tac_x
    sta ent_x_lo,x
    lda tac_y
    sta ent_y,x
    inc tac_enemy_moves
@done:
    rts
@hit:
    inc tac_enemy_hits
    dec hp
    beq @defeat
.if RULE_DIFFICULTY = 2
    dec hp
    beq @defeat
.endif
    lda #4
    jmp spc_play_sfx
@defeat:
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

tactics_hud:
    lda #1
    sta tmp0
    sta tmp1
    lda #4
    sta tmp2
    lda #.bankbyte(TAC_HUD)
    sta ptr_bank
    ldx #.loword(TAC_HUD)
    stx ptr_lo
    jsr bg3_puts
    lda #4
    sta tmp0
    lda hp
    jsr bg3_put_u8_2d
    lda #12
    sta tmp0
    lda tac_moves
    clc
    adc #'0'
    jsr bg3_putc
    lda #18
    sta tmp0
    lda tac_attacks
    clc
    adc #'0'
    jsr bg3_putc
    lda #25
    sta tmp0
    lda tac_remaining
    jsr bg3_put_u8_2d
    lda #1
    sta tmp0
    lda #3
    sta tmp1
    lda tac_phase
    beq @player
    ldx #.loword(TAC_ENEMY)
    bra @draw
@player:
    ldx #.loword(TAC_PLAYER)
@draw:
    stx ptr_lo
    jsr bg3_puts
    jmp draw_stage_goal

TAC_HUD: .byte "HP:00 MOVE:0 HIT:0 FOES:00",0
TAC_PLAYER: .byte "YOUR TURN  A HIT  B END TURN",0
TAC_ENEMY: .byte "ENEMY TURN - WAIT           ",0
