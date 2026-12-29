; Native horizontal shoot-'em-up. Shares the Mode 1 shell, tile streamer,
; projectiles, HUD and campaign state, but never invokes platformer physics.
; All coordinates remain in world pixels; the ship is clamped to the viewport.

shmup_scroll:
    rep #$20
    .a16
    lda lvl_width
    and #$00FF
    asl a
    asl a
    asl a
    asl a
    sec
    sbc #256
    cmp cam_x_lo
    beq @end
    inc cam_x_lo
    inc px_lo
@end:
    sep #$20
    .a8
    jmp stream_camera

shmup_player:
    stz facing
    ; RULE_MOVE_SPEED px/frame relative to the scrolling viewport, 4 independent directions.
    rep #$20
    .a16
    lda px_lo
    sec
    sbc cam_x_lo
    sta tmp_w0
    lda joy1_cur
    and #BTN_LEFT
    beq @right
    lda tmp_w0
    sec
    sbc #RULE_MOVE_SPEED
    bpl @store_x
    lda #0
    bra @store_x
@right:
    lda joy1_cur
    and #BTN_RIGHT
    beq @vertical
    lda tmp_w0
    clc
    adc #RULE_MOVE_SPEED
    cmp #241
    bcc @store_x
    lda #240
@store_x:
    clc
    adc cam_x_lo
    sta px_lo
@vertical:
    sep #$20
    .a8
    lda joy1_cur+1
    and #.hibyte(BTN_UP)
    beq @down
    lda py_lo
    cmp #(32 + RULE_MOVE_SPEED)
    bcc @fire
    sec
    sbc #RULE_MOVE_SPEED
    sta py_lo
    bra @fire
@down:
    lda joy1_cur+1
    and #.hibyte(BTN_DOWN)
    beq @fire
    lda py_lo
    cmp #(193 - RULE_MOVE_SPEED)
    bcs @fire
    clc
    adc #RULE_MOVE_SPEED
    sta py_lo
@fire:
    lda fire_cd
    bne @player_done
    lda joy1_cur
    and #.lobyte(BTN_A | BTN_X)
    beq @player_done
    jsr spawn_player_shot
    bcc @player_done
    lda #14
    sta fire_cd
    inc shots_fired
    lda #1
    jsr spc_play_sfx
@player_done:
    rts

; Only visible enemies are active. Drones drift left, skimmers weave,
; sentries fire horizontally and the final boss holds its arena.
shmup_enemies:
    ldx #0
@enemy:
    lda ent_kind, x
    bne :+
    jmp @next
:
    lda ent_x_lo, x
    sta tmp_w0
    lda ent_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    lda tmp_w0
    sec
    sbc cam_x_lo
    bcc @behind
    cmp #256
    sep #$20
    .a8
    bcc @visible
    jmp @next
@behind:
    sep #$20
    .a8
    stz ent_kind, x
    jmp @next
@visible:
    inc ent_timer, x
    lda ent_kind, x
    cmp #ENT_BOSS
    beq @boss
    cmp #ENT_TURRET
    beq @shoot
    ; Move left at one or half a pixel per update; carry across pages.
    lda ent_kind, x
    cmp #ENT_WALKER
    beq @drift
    cmp #ENT_JUMPER
    beq @drift
    lda ent_timer, x
    and #1
    bne @weave
@drift:
    lda ent_x_lo, x
    bne @dec_x
    lda ent_x_hi, x
    beq @collide
    dec ent_x_hi, x
@dec_x:
    dec ent_x_lo, x
@weave:
    lda ent_kind, x
    cmp #ENT_WALKER
    beq @collide
    ; Bounded triangle wave anchored to authored lane (no cumulative drift).
    lda ent_timer, x
    and #$1F
    cmp #16
    bcc @offset
    eor #$1F
@offset:
    sta tmp0
    lda ent_state, x
    sec
    sbc tmp0
    sta ent_y, x
    bra @collide
@boss:
    ; Keep the boss anchored in the final viewport so it cannot scroll away.
    ; A shallow wave keeps it targetable from its original lane.
    lda ent_timer, x
    lsr a
    lsr a
    and #$0F
    cmp #8
    bcc @boss_y
    eor #$0F
@boss_y:
    sta tmp0
    lda ent_state, x
    sec
    sbc tmp0
    sta ent_y, x
.if MECH_BOSS_AUTHORED
    jsr boss_tick
    bra @collide
.endif
@shoot:
    jsr turret_fire
@collide:
    ; Full 16-bit X overlap, including across a $xxFF tile boundary.
    lda ent_kind, x
    cmp #ENT_BOSS
    beq @col_boss
    lda ent_x_lo, x
    sta tmp_w0
    lda ent_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    lda tmp_w0
    sec
    sbc px_lo
    clc
    adc #12
    cmp #24
    sep #$20
    .a8
    bcs @next
    lda ent_y, x
    sec
    sbc py_lo
    clc
    adc #12
    cmp #24
    bcs @next
    bra @hurt
@col_boss:
    lda ent_x_lo, x
    sta tmp_w0
    lda ent_x_hi, x
    sta tmp_w0+1
    rep #$20
    .a16
    lda tmp_w0
    sec
    sbc px_lo
    clc
    adc #28
    cmp #40
    sep #$20
    .a8
    bcs @next
    lda ent_y, x
    sec
    sbc py_lo
    clc
    adc #28
    cmp #40
    bcs @next
@hurt:
    phx
    jsr hurt_player
    plx
    lda state
    cmp #ST_PLAY
    bne @enemy_done
@next:
    inx
    cpx #MAX_ENTS
    beq @enemy_done
    jmp @enemy
@enemy_done:
    rts

shmup_finish:
    lda state
    cmp #ST_PLAY
    bne @done
    lda lvl_width
    sec
    sbc #16
    cmp cam_col_prev
    bne @done
    lda stage_items
    cmp stage_goal
    bcc @done
    lda boss_hp
    bne @done
    jsr advance_stage
@done:
    rts


; Lives and boss HP occupy the second HUD row, separate from the crystal quota.
shmup_hud:
    lda #2
    sta tmp1
    lda #4
    sta tmp2
    lda #11
    sta tmp0
    lda #'L'
    jsr bg3_putc
    inc tmp0
    lda #':'
    jsr bg3_putc
    inc tmp0
    lda lives
    jsr bg3_put_u8_2d
@hud_done:
    rts
