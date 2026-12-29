; Shared BG3 2bpp HUD, 28x4 dialog box, 128-bit story_flags, cutscenes, and conditional endings.

; Clear the BG3 shadow tilemap buffer.
bg3_clear:
    rep #$20
    .a16
    ldx #$0000
    lda #$0000
@loop:
    sta BG3_MAP_BUF, x
    inx
    inx
    cpx #$0700
    bne @loop
    sep #$20
    .a8
    lda #1
    sta bg3_dirty
    rts

; Write a single ASCII character (A) at tile coords (tmp0=col 0..31, tmp1=row 0..27, tmp2=pal 0..7).
bg3_putc:
    pha
    lda tmp1
    rep #$20
    .a16
    and #$00FF
    asl a
    asl a
    asl a
    asl a
    asl a               ; row * 32
    sta tmp_w0
    lda tmp0
    and #$00FF
    clc
    adc tmp_w0
    asl a               ; byte offset in BG3_MAP_BUF
    tax
    sep #$20
    .a8
    pla
    sec
    sbc #$20
    bcs @ok
    lda #0
@ok:
    sta BG3_MAP_BUF, x
    lda tmp2
    asl a
    asl a
    ora #$20            ; priority bit 13!
    sta BG3_MAP_BUF+1, x
    lda #1
    sta bg3_dirty
    rts

; Write a zero-terminated ASCII string from ptr_lo/ptr_hi/ptr_bank at (tmp0=col, tmp1=row, tmp2=pal).
bg3_puts:
    ldy #$0000
@loop:
    lda tmp0
    cmp #32
    bcs @done           ; Never wrap text into the next BG3 row.
    lda [ptr_lo], y
    beq @done
    jsr bg3_putc
    inc tmp0
    iny
    bra @loop
@done:
    rts

; Write a zero-terminated ASCII string centered horizontally across 32 columns at (tmp1=row, tmp2=pal).
bg3_puts_centered:
    ldy #$0000
@len:
    lda [ptr_lo], y
    beq @calc
    iny
    cpy #32
    bcc @len
@calc:
    tya
    sta tmp0
    lda #32
    sec
    sbc tmp0
    lsr a
    sta tmp0
    jmp bg3_puts

; Print an 8-bit unsigned value (A) as 2 decimal digits at (tmp0, tmp1, tmp2).
bg3_put_u8_2d:
    ldx #$0000
@tens:
    cmp #10
    bcc @out
    sec
    sbc #10
    inx
    bra @tens
@out:
    pha
    txa
    clc
    adc #$30
    jsr bg3_putc
    inc tmp0
    pla
    clc
    adc #$30
    jsr bg3_putc
    inc tmp0
    rts

; Print a 16-bit value (tmp_w1) as 4 hex digits at (tmp0, tmp1, tmp2).
bg3_put_hex4:
    lda tmp_w1+1
    jsr @byte
    lda tmp_w1
@byte:
    pha
    lsr a
    lsr a
    lsr a
    lsr a
    jsr @nib
    pla
    and #$0F
@nib:
    cmp #10
    bcc @d
    clc
    adc #('A' - 10)
    bra @emit
@d:
    clc
    adc #$30
@emit:
    jsr bg3_putc
    inc tmp0
    rts

; Draw stage-local progress on HUD row 2. The counter saturates at 99.
draw_stage_goal:
    lda stage_goal
    beq @done
    lda #1
    sta tmp1
    inc tmp1
    lda #1
    sta tmp0
    lda #4
    sta tmp2
    lda #'G'
    jsr bg3_putc
    inc tmp0
    lda #':'
    jsr bg3_putc
    inc tmp0
    lda stage_items
    jsr bg3_put_u8_2d
    lda #'/'
    jsr bg3_putc
    inc tmp0
    lda stage_goal
    jsr bg3_put_u8_2d
@done:
    rts

count_stage_pickup:
    lda stage_items
    cmp #99
    bcs @done
    inc stage_items
@done:
    rts

; Draw a bordered 28x4 BG3 dialog box at rows 21..26 cols 1..30 and render wrapped text from ptr_lo/ptr_hi/ptr_bank.
draw_dialog_box:
    stz dlg_page_ptr
    stz dlg_page_ptr+1
    stz dlg_timer
    lda #1
    sta dialog_open
    ; Fixed 30x6 panel: write the tile and palette as a 16-bit word.
    ; Fill all six rows per column, avoiding 180 coordinate multiplies and
    ; branches on the rendered frame that opens a dialog.
    rep #$20
    .a16
    ldx #0
@fill:
    lda #$2869          ; horizontal top tile 105
    sta BG3_MAP_BUF+(21*64+4), x
    lda #$286A          ; horizontal bottom tile 106
    sta BG3_MAP_BUF+(26*64+4), x
    lda #$2800          ; blank interior, BG3 palette 2 + priority
    sta BG3_MAP_BUF+(22*64+4), x
    sta BG3_MAP_BUF+(23*64+4), x
    sta BG3_MAP_BUF+(24*64+4), x
    sta BG3_MAP_BUF+(25*64+4), x
    inx
    inx
    cpx #56             ; interior columns 2..29
    bne @fill
    lda #$2865          ; top left
    sta BG3_MAP_BUF+(21*64+2)
    lda #$2866          ; top right
    sta BG3_MAP_BUF+(21*64+60)
    lda #$2867          ; bottom left
    sta BG3_MAP_BUF+(26*64+2)
    lda #$2868          ; bottom right
    sta BG3_MAP_BUF+(26*64+60)
    lda #$286B          ; left border
    sta BG3_MAP_BUF+(22*64+2)
    sta BG3_MAP_BUF+(23*64+2)
    sta BG3_MAP_BUF+(24*64+2)
    sta BG3_MAP_BUF+(25*64+2)
    lda #$286C          ; right border
    sta BG3_MAP_BUF+(22*64+60)
    sta BG3_MAP_BUF+(23*64+60)
    sta BG3_MAP_BUF+(24*64+60)
    sta BG3_MAP_BUF+(25*64+60)
    sep #$20
    .a8

    ; Render text starting at (2, 22), handling $FE=newline, $FD=page break stop, $00=end.
    lda #2
    sta tmp0
    lda #22
    sta tmp1
    lda #0              ; White text palette
    sta tmp2
    ldy #$0000
@txt:
    lda [ptr_lo], y
    beq @done
    cmp #$FD
    beq @page
    cmp #$FE
    bne @ch
    lda #2
    sta tmp0
    inc tmp1
    iny
    bra @txt
@ch:
    jsr bg3_putc
    inc tmp0
    iny
    bra @txt
@page:
    ; Save a pointer to the next encoded page; all story data resides in ROM0.
    iny
    rep #$20
    .a16
    tya
    clc
    adc ptr_lo
    sta dlg_page_ptr
    sep #$20
    .a8
    lda ptr_bank
    sta dlg_page_bnk
@done:
    lda #1
    sta bg3_dirty
    rts

; Show the next dialog page, if present. A=1 if advanced, A=0 at end.
advance_dialog_page:
    lda dlg_page_ptr
    ora dlg_page_ptr+1
    beq @done
    ldx dlg_page_ptr
    stx ptr_lo
    lda dlg_page_bnk
    sta ptr_bank
    jsr draw_dialog_box
    lda #1
    rts
@done:
    lda #0
    rts

; Set story flag A (0..127), preserving table indices in X/Y.
story_set_flag:
    cmp #$80
    bcs @done
    phx
    phy
    pha
    lsr a
    lsr a
    lsr a
    tax8
    pla
    and #$07
    tay8
    lda #1
    cpy #0
    beq @s
@sh:
    asl a
    dey
    bne @sh
@s:
    ora story_flags, x
    sta story_flags, x
    ply
    plx
@done:
    rts

; Check story flag A (0..127). Returns Z=0 if set, Z=1 if clear.
story_check_flag:
    cmp #$80
    bcs @set
    phx
    phy
    pha
    lsr a
    lsr a
    lsr a
    tax8
    pla
    and #$07
    tay8
    lda #1
    cpy #0
    beq @s
@sh:
    asl a
    dey
    bne @sh
@s:
    and story_flags, x
    ply
    plx
    cmp #0              ; Restore result flags after restoring the indices.
    rts
@set:
    lda #1
    rts

; Try starting a cutscene matching cs_after_win (0 = intro, 1..levels = post-stage).
; Returns A=1 if cutscene started, A=0 otherwise.
try_start_cutscene:
.if CUTSCENE_COUNT > 0
    ldx #$0000
@scan:
    lda f:CS_AFTER, x
    cmp cs_after_win
    bne @next
    lda f:CS_FREQ, x
    jsr story_check_flag
    bne @found
@next:
    inx
    cpx #CUTSCENE_COUNT
    bne @scan
    lda #0
    rts
@found:
    stx tmp0
    lda tmp0
    sta cs_idx
    lda f:CS_FSET, x
    jsr story_set_flag
    lda f:CS_SONG, x
    cmp #$FF
    beq @no_s
    jsr spc_play_song
@no_s:
    lda tmp0
    asl a
    tax8
    rep #$20
    .a16
    lda f:CS_PTR, x
    sta ptr_lo
    sep #$20
    .a8
    lda #.bankbyte(STR_TITLE)
    sta ptr_bank
    jsr bg3_clear       ; Remove title/HUD from the new cutscene screen.
    jsr draw_dialog_box
    lda #ST_CUTSCENE
    sta state
    lda #1
    rts
.else
    lda #0
    rts
.endif
