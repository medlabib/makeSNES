; makeSNES native Mode 7 courier time trial.
; 128x128 interleaved Mode 7 tilemap; direct HDMA perspective A/D per scanline.
; All movement/physics and controller input run on the 65C816, not the host.
.p816
.smart
.include "config.inc"
.include "snes_registers.inc"

M7SEL = $211A
M7A   = $211B
M7B   = $211C
M7C   = $211D
M7D   = $211E
M7X   = $211F
M7Y   = $2120
DMAP4 = $4340
BBAD4 = $4341
A1T4L = $4342
A1B4  = $4344
DMAP5 = $4350
BBAD5 = $4351
A1T5L = $4352
A1B5  = $4354
DMAP6 = $4360
BBAD6 = $4361
A1T6L = $4362
A1B6  = $4364

race_speed = $90
race_time = $91            ; remaining gameplay updates (16-bit)
race_offroad = $93
race_boost_t = $94
race_center_ptr = $95      ; 24-bit ROM pointer
race_flags_ptr = $98
race_finish = $9B          ; 16-bit distance
race_center = $9D
race_flag = $9E
race_surface = $9F
race_nmi_x = $A0           ; NMI-private 16-bit scratch
race_nmi_hofs = $A2
race_nmi_y = $A4

.segment "CODE"
.include "spc_boot.inc"
.include "snes_runtime.inc"

; Title and game states all use Mode 7; HUD and text are native OBJ tiles.
game_boot:
    stz state
    stz cur_level
    ; Mode 7 pixel data lives in the high bytes of VRAM words $0000..$3FFF.
    stz VMADDL
    stz VMADDH
    lda #$80
    sta VMAIN
    stz DMAP0
    lda #$19
    sta BBAD0
    ldx #.loword(RACE_TILE_PIXELS)
    stx A1T0L
    lda #.bankbyte(RACE_TILE_PIXELS)
    sta A1B0
    ldx #512
    stx DAS0L
    lda #1
    sta MDMAEN

    lda #7
    sta BGMODE
    stz M7SEL                ; wrap 1024x1024 map, no screen flip
    stz M7B
    stz M7B
    stz M7C
    stz M7C
    stz CGWSEL
    stz CGADSUB
    stz MOSAIC
    lda #$10
    sta TM

    ; Channel 4 horizon split; 5/6 stream the *same* reciprocal scale into
    ; M7A and M7D using mode 2 (two writes to the one shared latch register).
    stz DMAP4
    lda #$2C
    sta BBAD4
    ldx #.loword(RACE_HORIZON)
    stx A1T4L
    lda #.bankbyte(RACE_HORIZON)
    sta A1B4
    lda #2
    sta DMAP5
    sta DMAP6
    lda #$1B
    sta BBAD5
    lda #$1E
    sta BBAD6
    ldx #.loword(RACE_PERSPECTIVE)
    stx A1T5L
    stx A1T6L
    lda #.bankbyte(RACE_PERSPECTIVE)
    sta A1B5
    sta A1B6

    jsr race_setup

main_loop:
    jsr wait_frame
frame_logic_start:
    lda state
    cmp #ST_PLAY
    bne :+
    jmp @play
:
    cmp #ST_GAMEOVER
    beq @retry
    cmp #ST_WIN
    beq @new
    ; Title: Start always starts fresh, B resumes the checksummed checkpoint.
    rep #$20
    .a16
    lda joy1_new
    and #BTN_START
    sep #$20
    .a8
    bne @new_game
    lda sram_valid
    beq @render
    rep #$20
    .a16
    lda joy1_new
    and #BTN_B
    sep #$20
    .a8
    beq @render
    lda f:SRAM_LONG+2
    cmp #LEVEL_COUNT
    bcs @new_game
    sta cur_level
    lda f:SRAM_LONG+3
    sta score_lo
    lda f:SRAM_LONG+4
    sta score_hi
    bra @start
@new:
    rep #$20
    .a16
    lda joy1_new
    and #BTN_START
    sep #$20
    .a8
    beq @render
@new_game:
    stz score_lo
    stz score_hi
    stz cur_level
    bra @start
@retry:
    rep #$20
    .a16
    lda joy1_new
    and #BTN_START
    sep #$20
    .a8
    beq @render
@start:
    lda #ST_PLAY
    sta state
    jsr race_setup
    jsr sram_save
    bra @render
@play:
    jsr race_update
@render:
    jsr race_render
    jmp main_loop

; Seed the camera and native course table, then expand 128 metatile rows.
; This explicitly measured forced-blank upload allows the 16K map update
; without attempting it in VBlank or concealing ordinary rendered work.
race_setup:
level_force_blank:
    stz NMITIMEN
    stz HDMAEN
    lda #$80
    sta INIDISP
    jsr apply_stage_visuals
    lda cur_level
    tax8
    lda f:STAGE_WIDTH, x
    sta lvl_width
    rep #$20
    .a16
    and #$00FF
    dec a
    asl a
    asl a
    asl a
    sta race_finish
    sep #$20
    .a8
    lda cur_level
    asl a
    tax8
    rep #$20
    .a16
    lda f:RACE_LIMIT, x
    sta race_time
    lda f:RACE_CENTER_PTR, x
    sta race_center_ptr
    lda f:RACE_FLAGS_PTR, x
    sta race_flags_ptr
    sep #$20
    .a8
    lda #.bankbyte(RACE_CENTER_0)
    sta race_center_ptr+2
    sta race_flags_ptr+2
    ldy #0
    lda [race_center_ptr], y
    rep #$20
    .a16
    and #$00FF
    asl a
    asl a
    asl a
    clc
    adc #4
    sta px_lo
    stz cam_x_lo
    sep #$20
    .a8
    lda #184
    sta py_lo
    stz race_speed
    stz race_boost_t
    stz race_offroad
    stz anim_t
    stz items_got
    stz race_surface

    ; Low bytes hold tile indices. Build rows from farthest to nearest.
    stz VMAIN
    stz VMADDL
    stz VMADDH
    ldy #127
@row:
    lda [race_center_ptr], y
    sta race_center
    sec
    sbc #4
    tax8
    lda #1
@left:
    sta VMDATAL
    dex
    bne @left
    lda #3
    sta VMDATAL
    lda [race_flags_ptr], y
    sta race_flag
    cmp #2
    beq @checker
    lda #2
    bra @surface
@checker:
    lda #6
@surface:
    sta race_surface
    sta VMDATAL
    sta VMDATAL
    sta VMDATAL
    lda race_flag
    cmp #1
    beq @boost
    cmp #2
    beq @line
    tya
    and #2
    beq @dash
    lda #2
    bra @center
@dash:
    lda #5
    bra @center
@boost:
    lda #7
    bra @center
@line:
    lda #6
@center:
    sta VMDATAL
    lda race_surface
    sta VMDATAL
    sta VMDATAL
    sta VMDATAL
    lda #4
    sta VMDATAL
    lda #123
    sec
    sbc race_center
    tax8
    lda #1
@right:
    sta VMDATAL
    dex
    bne @right
    dey
    bmi :+
    jmp @row
:
    lda #$80
    sta VMAIN

    lda cur_level
    tax8
    lda f:STAGE_SONG, x
    jsr spc_play_song
    jsr race_render
    ; Publish OAM in NMI before the next display frame.
    jsr race_nmi
    bit RDNMI
    lda #1
    sta frame_ready
    lda #$81
    sta NMITIMEN
    rts

; NMI only: update affine origin and arm the hardware HDMA channels.
; With the car at screen (128,192), the M7 origin tracks that exact point.
race_nmi:
    lda #$10
    sta TM
    rep #$20
    .a16
    lda px_lo
    sta race_nmi_x
    sec
    sbc #128
    sta race_nmi_hofs
    lda #1023                ; floor((1023-distance)/8) = 127-floor(distance/8)
    sec
    sbc cam_x_lo
    sta race_nmi_y
    sep #$20
    .a8
    lda race_nmi_x
    sta M7X
    lda race_nmi_x+1
    sta M7X
    lda race_nmi_hofs
    sta BG1HOFS
    lda race_nmi_hofs+1
    sta BG1HOFS
    lda race_nmi_y
    sta M7Y
    lda race_nmi_y+1
    sta M7Y
    rep #$20
    .a16
    lda race_nmi_y
    sec
    sbc #192
    sep #$20
    .a8
    sta BG1VOFS
    xba
    sta BG1VOFS
    stz M7A
    lda #1
    sta M7A
    stz M7D
    sta M7D
    lda hdma_active
    beq @no_sky
    lda #$F0
    bra @hdma
@no_sky:
    lda #$70
@hdma:
    sta HDMAEN
    lda brightness
    sta INIDISP
    rts

race_update:
    inc anim_t
    ; Throttle and brake use held buttons; no artificial movement when idle.
    lda race_boost_t
    beq @cap
    dec race_boost_t
    bne @brake
@cap:
    lda race_speed
    cmp #7
    bcc @brake
    lda #6
    sta race_speed
@brake:
    lda joy1_cur+1
    and #.hibyte(BTN_Y)
    beq @throttle
    stz race_boost_t
    lda race_speed
    beq @steer
    dec race_speed
    bra @steer
@throttle:
    lda anim_t
    and #3
    bne @steer
    rep #$20
    .a16
    lda joy1_cur
    and #(BTN_A | BTN_B)
    sep #$20
    .a8
    beq @coast
    lda race_speed
    cmp #6
    bcs @steer
    inc race_speed
    inc interact_cnt        ; diagnostic: actual acceleration actions
    bra @steer
@coast:
    lda race_speed
    beq @steer
    dec race_speed
@steer:
    lda race_speed
    beq @contact
    lda joy1_cur+1
    and #.hibyte(BTN_LEFT)
    beq @right
    rep #$20
    .a16
    lda px_lo
    cmp #402
    bcc @steer_done
    dec px_lo
    dec px_lo
    bra @steer_done
@right:
    .a8                      ; branch from 8-bit steering test, not the 16-bit left path
    lda joy1_cur+1
    and #.hibyte(BTN_RIGHT)
    beq @contact
    rep #$20
    .a16
    lda px_lo
    cmp #623
    bcs @steer_done
    inc px_lo
    inc px_lo
@steer_done:
    sep #$20
    .a8
@contact:
    ; Sample the same row data that produced the rendered road.
    rep #$20
    .a16
    lda cam_x_lo
    lsr a
    lsr a
    lsr a
    tay
    sep #$20
    .a8
    lda [race_center_ptr], y
    rep #$20
    .a16
    and #$00FF
    asl a
    asl a
    asl a
    clc
    adc #4
    sec
    sbc px_lo
    bpl @abs
    eor #$FFFF
    inc a
@abs:
    cmp #36
    bcs @offroad
    cmp #8
    sep #$20
    .a8
    stz race_offroad
    bcs @move
    lda [race_flags_ptr], y
    cmp #1
    bne @move
    lda race_speed
    beq @move
    lda race_boost_t
    bne @move
    lda #16
    sta race_boost_t
    lda #8
    sta race_speed
    inc items_got
    lda #2
    jsr spc_play_sfx
    bra @move
@offroad:
    sep #$20
    .a8
    lda #1
    sta race_offroad
    stz race_boost_t
    lda race_speed
    cmp #3
    bcc @move
    lda #2
    sta race_speed
@move:
    rep #$20
    .a16
    lda race_speed
    and #$00FF
    clc
    adc cam_x_lo
    cmp race_finish
    bcs @finish
    sta cam_x_lo
    lda race_time
    beq @timeout
    dec race_time
    bne @done
@timeout:
    sep #$20
    .a8
    lda #ST_GAMEOVER
    sta state
    lda #4
    jsr spc_play_sfx
    rts
@finish:
    .a16                     ; branch from the 16-bit distance comparison
    lda race_finish
    sta cam_x_lo
    lda race_time
    clc
    adc score_lo
    sta score_lo
    sep #$20
    .a8
    lda #5
    jsr spc_play_sfx
    lda cur_level
    inc a
    cmp #LEVEL_COUNT
    bcs @win
    sta cur_level
    jsr race_setup
    jsr sram_save
    rts
@win:
    lda #ST_WIN
    sta state
    lda #2
    jsr spc_play_song
    ; Preserve final telemetry; next Continue begins a new campaign.
    lda cur_level
    pha
    rep #$20
    .a16
    lda score_lo
    pha
    stz score_lo
    sep #$20
    .a8
    stz cur_level
    jsr sram_save
    rep #$20
    .a16
    pla
    sta score_lo
    sep #$20
    .a8
    pla
    sta cur_level
    rts
@done:
    sep #$20
    .a8
    rts

; 8x8 sprite font uses tiles $80..$DE. All positions are in visible positive X.
race_putc:
    cmp #32
    beq @advance
    clc
    adc #96
    sta tmp2
    lda oam_count
    cmp #120
    bcs @advance
    ldx oam_slot
    lda tmp0
    sta OAM_BUF, x
    lda tmp1
    sta OAM_BUF+1, x
    lda tmp2
    sta OAM_BUF+2, x
    lda #$3E
    sta OAM_BUF+3, x
    inx
    inx
    inx
    inx
    stx oam_slot
    inc oam_count
@advance:
    lda tmp0
    clc
    adc #8
    sta tmp0
    rts

race_text:
    ldy #0
@char:
    lda [ptr_lo], y
    beq @done
    cmp #$FE
    beq @newline
    cmp #$FD
    beq @newline
    jsr race_putc
    lda tmp0
    cmp #240
    bcc @next
@newline:
    lda #16
    sta tmp0
    lda tmp1
    clc
    adc #10
    sta tmp1
    cmp #90
    bcs @done
@next:
    iny
    bra @char
@done:
    rts

race_number:
    ldx #0
@tens:
    cmp #10
    bcc @digit
    sec
    sbc #10
    inx
    bra @tens
@digit:
    pha
    txa
    clc
    adc #'0'
    jsr race_putc
    pla
    clc
    adc #'0'
    jmp race_putc

.macro race_score_digit divisor
    .local subtract, digit
    rep #$20
    .a16
    lda tmp_w1
    ldx #0
subtract:
    cmp #divisor
    bcc digit
    sec
    sbc #divisor
    inx
    bra subtract
digit:
    sta tmp_w1
    txa
    sep #$20
    .a8
    clc
    adc #'0'
    jsr race_putc
.endmacro

; A campaign may accumulate 32 leg clocks, so preserve all five digits.
race_score:
    rep #$20
    .a16
    lda score_lo
    sta tmp_w1
    sep #$20
    .a8
    race_score_digit 10000
    race_score_digit 1000
    race_score_digit 100
    race_score_digit 10
    race_score_digit 1
    rts

.macro race_label label, xx, yy
    lda #xx
    sta tmp0
    lda #yy
    sta tmp1
    ldx #.loword(label)
    stx ptr_lo
    lda #.bankbyte(label)
    sta ptr_bank
    jsr race_text
.endmacro

race_render:
    jsr oam_clear
    lda #120
    sta tmp0
    lda #184
    sta tmp1
    lda #0
    sta tmp2
    lda joy1_cur+1
    and #.hibyte(BTN_Y)
    beq @car
    lda #4
    sta tmp2
@car:
    lda #$30
    sta tmp3
    lda #0
    jsr oam_push_16
    lda state
    cmp #ST_PLAY
    bne :+
    jmp @hud
:
    cmp #ST_WIN
    bne :+
    jmp @win
:
    cmp #ST_GAMEOVER
    bne :+
    jmp @lost
:
    race_label STR_TITLE, 16, 8
    race_label STR_STORY, 16, 20
    race_label RACE_CONTROLS, 16, 44
    race_label RACE_START, 16, 54
    lda sram_valid
    bne :+
    jmp @done
:
    race_label RACE_CONTINUE, 16, 64
    jmp @done
@lost:
    race_label RACE_LOST, 16, 12
    race_label RACE_RETRY, 16, 24
    jmp @done
@win:
    race_label RACE_WIN, 16, 8
    race_label RACE_SCORE, 168, 8
    jsr race_score
    race_label STR_END_DEFAULT, 16, 20
    race_label RACE_NEW, 16, 82
    jmp @done
@hud:
    race_label RACE_LEG, 16, 8
    lda cur_level
    inc a
    jsr race_number
    race_label RACE_TIME, 80, 8
    ; Display whole seconds rounded up, NTSC 60 updates per second.
    rep #$20
    .a16
    lda race_time
    clc
    adc #59
    ldx #0
@seconds:
    cmp #60
    bcc @seconds_done
    sec
    sbc #60
    inx
    bra @seconds
@seconds_done:
    txa
    sep #$20
    .a8
    jsr race_number
    race_label RACE_SPEED, 176, 8
    lda race_speed
    jsr race_number
    lda race_offroad
    beq @onroad
    race_label RACE_OFFROAD, 88, 24
    jmp @done
@onroad:
    lda race_boost_t
    bne :+
    jmp @done
:
    race_label RACE_BOOST, 96, 24
@done:
    rts

.segment "RODATA"
RACE_CONTROLS: .byte "A/B GAS  Y BRAKE", 0
RACE_START: .byte "START: RACE", 0
RACE_CONTINUE: .byte "B: CONTINUE", 0
RACE_LOST: .byte "TIME OUT", 0
RACE_RETRY: .byte "START: RETRY LEG", 0
RACE_WIN: .byte "RELAY DELIVERED", 0
RACE_SCORE: .byte "S:", 0
RACE_NEW: .byte "START: NEW RUN", 0
RACE_LEG: .byte "LEG:", 0
RACE_TIME: .byte "TIME:", 0
RACE_SPEED: .byte "SPD:", 0
RACE_OFFROAD: .byte "OFF ROAD", 0
RACE_BOOST: .byte "BOOST!", 0

.include "data.inc"
