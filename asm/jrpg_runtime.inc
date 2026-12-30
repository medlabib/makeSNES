; Native JRPG party battle core. A=8, X/Y=16, DB=$80.
; Independent DP allocation; only assembled for CFG_JRPG.
jrpg_active      = $B1
jrpg_target      = $B2
jrpg_choice      = $B3
jrpg_actor       = $B4
jrpg_wait        = $B5
jrpg_ally_hp     = $B6
jrpg_guard_mask  = $B7
jrpg_remaining   = $B8
jrpg_turns       = $B9
jrpg_enemy_turns = $BA
jrpg_wins        = $BB
jrpg_guard_actions = $BC
jrpg_mend_actions  = $BD
jrpg_ally_turns    = $BE

jrpg_reset_campaign:
    stz jrpg_turns
    stz jrpg_enemy_turns
    stz jrpg_wins
    stz jrpg_guard_actions
    stz jrpg_mend_actions
    stz jrpg_ally_turns
    rts

jrpg_stage_init:
    stz jrpg_active
    stz jrpg_choice
    stz jrpg_actor
    stz jrpg_wait
    stz jrpg_guard_mask
    stz jrpg_remaining
    lda #RULE_PLAYER_HP
    sta hp
    sta jrpg_ally_hp
    lda #RULE_PLAYER_MP
    sta mp
    ldx #0
@scan:
    lda ent_kind,x
    beq :+
    inc jrpg_remaining
:
    inx
    cpx #MAX_ENTS
    bne @scan
    rts

; Enemies are encounter markers, not contact-damage actors.
jrpg_find_encounter:
    ldx #0
@scan:
    lda ent_kind,x
    beq @next
    lda ent_x_lo,x
    sec
    sbc px_lo
    clc
    adc #12
    cmp #24
    bcs @next
    lda ent_y,x
    sec
    sbc py_lo
    clc
    adc #12
    cmp #24
    bcs @next
    txa
    sta jrpg_target
    lda #1
    sta jrpg_active
    stz jrpg_actor
    stz jrpg_choice
    stz jrpg_guard_mask
    lda hp
    bne :+
    inc jrpg_actor
:
    jsr jrpg_draw_battle
    rts
@next:
    inx
    cpx #MAX_ENTS
    bne @scan
    rts

; Edge-triggered menu selection; no enemy timer runs while selecting.
jrpg_battle_tick:
    lda jrpg_actor
    cmp #2
    bne @menu
    dec jrpg_wait
    beq :+
    rts
:
    jmp jrpg_foe_turn
@menu:
    rep #$20
    .a16
    lda joy1_new
    and #BTN_DOWN
    sep #$20
    .a8
    beq @up
    inc jrpg_choice
    lda jrpg_choice
    cmp #3
    bcc :+
    stz jrpg_choice
:
    jmp jrpg_draw_battle
@up:
    rep #$20
    .a16
    lda joy1_new
    and #BTN_UP
    sep #$20
    .a8
    beq @confirm
    lda jrpg_choice
    bne :+
    lda #3
    sta jrpg_choice
:
    dec jrpg_choice
    jmp jrpg_draw_battle
@confirm:
    rep #$20
    .a16
    lda joy1_new
    and #BTN_A
    sep #$20
    .a8
    bne :+
    rts
:
    lda jrpg_choice
    cmp #1
    beq @guard
    cmp #2
    beq @mend
    ; Strike: two members both deliver one actual point of damage.
    lda jrpg_target
    tax8
    dec ent_hp,x
    lda ent_kind,x
    cmp #ENT_BOSS
    bne :+
    lda ent_hp,x
    sta boss_hp
:
    lda ent_hp,x
    beq :+
    jmp @done
:
    stz ent_kind,x
    dec jrpg_remaining
    inc jrpg_wins
    inc jrpg_turns
    inc interact_cnt
    lda jrpg_actor
    beq :+
    inc jrpg_ally_turns
:
    stz jrpg_active
    jsr add_score_25
    lda #5
    jsr spc_play_sfx
    jmp draw_play_hud
@guard:
    lda jrpg_actor
    beq :+
    lda #2
    bra @guard_store
:
    lda #1
@guard_store:
    ora jrpg_guard_mask
    sta jrpg_guard_mask
    inc jrpg_guard_actions
    bra @done
@mend:
    lda mp
    cmp #RULE_MAGIC_COST
    bcs :+
    rts                       ; no cost, no turn if MP insufficient
:
    lda jrpg_actor
    beq @mend_hero
    lda jrpg_ally_hp
    cmp #RULE_PLAYER_HP
    bcc :+
    rts
:
    inc jrpg_ally_hp
    lda jrpg_ally_hp
    cmp #RULE_PLAYER_HP
    bcs @paid
    inc jrpg_ally_hp
    bra @paid
@mend_hero:
    lda hp
    cmp #RULE_PLAYER_HP
    bcc :+
    rts
:
    inc hp
    lda hp
    cmp #RULE_PLAYER_HP
    bcs @paid
    inc hp
@paid:
    lda mp
    sec
    sbc #RULE_MAGIC_COST
    sta mp
    inc jrpg_mend_actions
@done:
    inc jrpg_turns
    inc interact_cnt
    lda jrpg_actor
    beq @next_actor
    inc jrpg_ally_turns
    bra @start_foe
@next_actor:
    lda jrpg_ally_hp
    beq @start_foe
    lda #1
    sta jrpg_actor
    stz jrpg_choice
    jmp jrpg_draw_battle
@start_foe:
    lda #2
    sta jrpg_actor
    lda #12
    sta jrpg_wait
    jmp jrpg_draw_battle

; The opponent takes exactly one action after both surviving party members.
; Alternating targets are deterministic; guard negates the next strike.
jrpg_foe_turn:
    inc jrpg_enemy_turns
.if RULE_DIFFICULTY = 0
    lda jrpg_enemy_turns
    and #1
    beq @after
.endif
    lda hp
    beq @ally
    lda jrpg_enemy_turns
    and #1
    bne @hero
    lda jrpg_ally_hp
    bne @ally
@hero:
    lda jrpg_guard_mask
    and #1
    bne @after
    dec hp
.if RULE_DIFFICULTY = 2
    beq @after
    dec hp
.endif
    bra @after
@ally:
    lda jrpg_guard_mask
    and #2
    bne @after
    dec jrpg_ally_hp
.if RULE_DIFFICULTY = 2
    beq @after
    dec jrpg_ally_hp
.endif
@after:
    stz jrpg_guard_mask
    stz jrpg_choice
    stz jrpg_actor
    lda hp
    bne @next
    lda jrpg_ally_hp
    beq @defeat
    inc jrpg_actor
@next:
    jmp jrpg_draw_battle
@defeat:
    stz jrpg_active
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

; HUD primitives: keep the exploration stats readable; in battle show the
; current target health, whose turn it is and the actual selectable commands.
jrpg_field_hud:
    lda #1
    sta tmp0
    sta tmp1
    lda #4
    sta tmp2
    lda #.bankbyte(JRPG_FIELD)
    sta ptr_bank
    ldx #.loword(JRPG_FIELD)
    stx ptr_lo
    jsr bg3_puts
    lda #6
    sta tmp0
    lda hp
    jsr bg3_put_u8_2d
    lda #14
    sta tmp0
    lda jrpg_ally_hp
    jsr bg3_put_u8_2d
    lda #20
    sta tmp0
    lda mp
    jsr bg3_put_u8_2d
    lda #28
    sta tmp0
    lda jrpg_remaining
    jsr bg3_put_u8_2d
    jmp draw_stage_goal

jrpg_draw_battle:
    jsr bg3_clear
    jsr jrpg_field_hud
    lda #1
    sta tmp0
    lda #20
    sta tmp1
    lda #4
    sta tmp2
    lda #.bankbyte(JRPG_FOE)
    sta ptr_bank
    ldx #.loword(JRPG_FOE)
    stx ptr_lo
    jsr bg3_puts
    lda jrpg_target
    tax8
    lda ent_hp,x
    jsr bg3_put_u8_2d
    lda #1
    sta tmp0
    lda #21
    sta tmp1
    lda jrpg_actor
    beq @hero
    cmp #1
    beq @ally
    ldx #.loword(JRPG_FOE_TURN)
    bra @label
@hero:
    ldx #.loword(JRPG_HERO_TURN)
    bra @label
@ally:
    ldx #.loword(JRPG_ALLY_TURN)
@label:
    stx ptr_lo
    jsr bg3_puts
    lda #1
    sta tmp0
    lda #23
    sta tmp1
    ldx #.loword(JRPG_STRIKE)
    stx ptr_lo
    jsr bg3_puts
    lda #1
    sta tmp0
    inc tmp1
    ldx #.loword(JRPG_GUARD)
    stx ptr_lo
    jsr bg3_puts
    lda #1
    sta tmp0
    inc tmp1
    ldx #.loword(JRPG_MEND)
    stx ptr_lo
    jsr bg3_puts
    lda jrpg_actor
    cmp #2
    beq @done
    lda jrpg_choice
    clc
    adc #23
    sta tmp1
    stz tmp0
    lda #'>'
    jsr bg3_putc
@done:
    rts

JRPG_FIELD: .byte "HERO:00 ALLY:00 MP:00 FOES:00",0
JRPG_FOE: .byte "FOE HP ",0
JRPG_HERO_TURN: .byte "HERO TURN - A CONFIRMS",0
JRPG_ALLY_TURN: .byte "ALLY TURN - A CONFIRMS",0
JRPG_FOE_TURN: .byte "FOE TURN - WAIT",0
JRPG_STRIKE: .byte " STRIKE",0
JRPG_GUARD: .byte " GUARD",0
JRPG_MEND: .byte " MEND (MP)",0
