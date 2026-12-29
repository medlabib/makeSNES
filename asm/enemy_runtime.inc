; Optional ordinary-enemy combat shared by the platformer and action-RPG.
; X is the entity slot, A=8, X/Y=16. States count active updates only.
ENEMY_IDLE = 0
ENEMY_WINDUP = 1
ENEMY_RECOVERY = 2
ENEMY_STAGGER = 3

.if MECH_ENEMY_COMBAT
enemy_begin_attack:
    lda #ENEMY_WINDUP
    sta ent_action, x
    lda #MECH_ENEMY_WINDUP
    sta ent_action_t, x
    rts

; A surviving non-boss hit interrupts a committed attack. No extra damage,
; displacement into walls, or attack can occur during the stagger.
enemy_stagger:
    lda #ENEMY_STAGGER
    sta ent_action, x
    lda #MECH_ENEMY_STAGGER
    sta ent_action_t, x
    rts

; C clear = idle: caller may move or begin a new attack.
; C set, A=1 = windup expired: resolve exactly one attack this update.
; C set, A=0 = busy: caller must not move, attack or apply contact damage.
enemy_action_tick:
    lda ent_action, x
    beq @idle
    dec ent_action_t, x
    bne @busy
    cmp #ENEMY_WINDUP
    bne @clear
    lda #ENEMY_RECOVERY
    sta ent_action, x
    lda #MECH_ENEMY_RECOVERY
    sta ent_action_t, x
    lda #1
    sec
    rts
@clear:
    stz ent_action, x
@busy:
    lda #0
    sec
    rts
@idle:
    clc
    rts

; Input A = the enemy's ordinary OAM attribute, X = entity slot.
; Amber windup, cool recovery and gold stagger require no extra sprites.
enemy_action_palette:
    pha
    lda ent_action, x
    beq @normal
    cmp #ENEMY_WINDUP
    beq @warn
    cmp #ENEMY_STAGGER
    beq @stunned
    pla
    lda #$24
    rts
@warn:
    pla
    lda #$2C
    rts
@stunned:
    pla
    lda #$28
    rts
@normal:
    pla
    rts
.endif
