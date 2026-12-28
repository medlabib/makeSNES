; Sony SPC700 IPL Boot Loader and runtime command helper (runs A8, I16, DB=$80)
; Expects SPC_CHUNK_COUNT, SPC_ENTRY_LO, SPC_ENTRY_HI, SPC_CHUNKS_TBL in SPC_DATA bank.

spc_boot_upload:
    .a8
    .i16
    ; Wait for IPL ready signature $AA / $BB on $2140 / $2141.
    ldx #$FFFF
@wait_ipl:
    dex
    bne :+
    jmp @fail
:
    lda APUIO0
    cmp #$AA
    bne @wait_ipl
    lda APUIO1
    cmp #$BB
    bne @wait_ipl

    ; Set up pointer to chunk descriptor table in SPC_DATA bank.
    lda #.bankbyte(SPC_CHUNK_TABLE)
    sta ptr_bank
    ldx #.loword(SPC_CHUNK_TABLE)
    stx ptr_lo

    lda #$CC
    sta tmp0          ; expected kick byte for next chunk
    lda #SPC_CHUNK_COUNT
    sta tmp1

@chunk_loop:
    ; Descriptor format: [addr_lo, addr_hi, len_lo, len_hi, payload...]
    lda [ptr_lo]
    sta APUIO2
    ldy #1
    lda [ptr_lo], y
    sta APUIO3
    ldy #2
    lda [ptr_lo], y
    sta tmp_w0
    iny
    lda [ptr_lo], y
    sta tmp_w0+1

    ; Advance ptr_lo past 4-byte header.
    rep #$20
    .a16
    lda ptr_lo
    clc
    adc #4
    sta ptr_lo
    sep #$20
    .a8

    ; Non-zero $2141 starts transfer, then send kick byte on $2140.
    lda #$01
    sta APUIO1
    lda tmp0
    sta APUIO0
@wait_kick:
    cmp APUIO0
    bne @wait_kick

    ; Stream payload bytes 0..len-1.
    ldy #$0000
@byte_loop:
    lda [ptr_lo], y
    sta APUIO1
    tya
    sta APUIO0
@wait_echo:
    cmp APUIO0
    bne @wait_echo
    iny
    cpy tmp_w0
    bne @byte_loop

    ; Advance ptr_lo by chunk length.
    rep #$20
    .a16
    lda ptr_lo
    clc
    adc tmp_w0
    sta ptr_lo
    sep #$20
    .a8

    ; Compute next kick byte = ((len - 1) + 2) & $FF = (len + 1) & $FF.
    ; Ensure it differs from 0 if IPL edge case arises; (last_idx + 2) guarantees signed positive delta.
    tya
    clc
    adc #1
    sta tmp0

    dec tmp1
    bne @chunk_loop

    ; Send final execute command: $2141 = 0, $2142/$2143 = entry PC, $2140 = kick.
    lda #SPC_ENTRY_LO
    sta APUIO2
    lda #SPC_ENTRY_HI
    sta APUIO3
    stz APUIO1
    lda tmp0
    sta APUIO0
@wait_exec:
    cmp APUIO0
    bne @wait_exec

    ; Wait briefly for our SPC700 driver's "SN" ready handshake ($53/$4E).
    ldx #$8000
@wait_sn:
    dex
    beq @ready_ok
    lda APUIO0
    cmp #$53
    bne @wait_sn
    lda APUIO1
    cmp #$4E
    bne @wait_sn
@ready_ok:
    lda #1
    sta spc_ready
    stz APUIO0
    stz APUIO1
    rts
@fail:
    stz spc_ready
    rts

; Queue a song change (A = song index 0..2).
spc_play_song:
    and #$03
    sta cur_song
    ora #$80
    sta spc_cmd_song
    rts

; Queue a sound effect (A = sfx id 1..5).
spc_play_sfx:
    sta spc_cmd_sfx
    rts
