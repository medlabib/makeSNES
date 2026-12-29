; Shared 65C816 SNES Runtime: cold reset, FastROM, NMI/DMA/HDMA, 12-button joypads, OAM, SRAM.
; Convention: A = 8-bit, X/Y = 16-bit, DB = $80 across all routines.

reset_handler:
    sei
    clc
    xce             ; Enter native 65C816 mode
    rep #$10        ; 16-bit X/Y
    sep #$20        ; 8-bit A
    .a8
    .i16
    lda #$01
    sta MEMSEL      ; Enable FastROM (3.58 MHz) in banks $80+
    jml fast_reset

fast_reset:
    lda #$80
    pha
    plb             ; DB = $80 (WRAM + PPU/DMA regs + Bank $80 ROM)
    ldx #$1FFF
    txs

    ; Force blank while initializing hardware.
    lda #$80
    sta INIDISP
    stz NMITIMEN
    stz MDMAEN
    stz HDMAEN
    stz MOSAIC
    stz CGWSEL
    stz CGADSUB
    stz SETINI
    stz BG1HOFS
    stz BG1HOFS
    stz BG1VOFS
    stz BG1VOFS
    stz BG2HOFS
    stz BG2HOFS
    stz BG2VOFS
    stz BG2VOFS
    stz BG3HOFS
    stz BG3HOFS
    stz BG3VOFS
    stz BG3VOFS

    ; Clear direct page ($0000..$00FF) and entity RAM ($0C00..$0EFF).
    ldx #$0000
@clr_dp:
    stz $00, x
    inx
    cpx #$0100
    bne @clr_dp

    ldx #$0C00
@clr_ent:
    stz $0000, x
    inx
    cpx #$0E80
    bne @clr_ent

    ; Clear BG3 tilemap shadow buffer.
    ldx #$0000
@clr_bg3:
    stz BG3_MAP_BUF, x
    inx
    cpx #$0700
    bne @clr_bg3

    jsr oam_clear

    ; Zero entire 64 KB VRAM via DMA fixed-source zero byte.
    lda #$80
    sta VMAIN
    ldx #$0000
    stx VMADDL
    stz tmp0
    lda #$09
    sta DMAP0
    lda #$18
    sta BBAD0
    ldx #tmp0
    stx A1T0L
    lda #$00
    sta A1B0
    ldx #$0000      ; 65536 bytes
    stx DAS0L
    lda #$01
    sta MDMAEN

    ; Upload Bank $81/$82 graphics & CGRAM palettes.
    ldx #VRAM_BG1_CHR
    stx VMADDL
    lda #.bankbyte(BG1_CHR_DATA)
    ldx #.loword(BG1_CHR_DATA)
    ldy #$4000
    jsr dma_vram

    ldx #VRAM_BG2_CHR
    stx VMADDL
    lda #.bankbyte(BG2_CHR_DATA)
    ldx #.loword(BG2_CHR_DATA)
    ldy #$2000
    jsr dma_vram

    ldx #VRAM_BG2_MAP
    stx VMADDL
    lda #.bankbyte(BG2_MAP_DATA)
    ldx #.loword(BG2_MAP_DATA)
    ldy #$1000
    jsr dma_vram

    ldx #VRAM_BG3_CHR
    stx VMADDL
    lda #.bankbyte(BG3_CHR_DATA)
    ldx #.loword(BG3_CHR_DATA)
    ldy #$1000
    jsr dma_vram

    ldx #VRAM_OBJ_CHR
    stx VMADDL
    lda #.bankbyte(OBJ_CHR_DATA)
    ldx #.loword(OBJ_CHR_DATA)
    ldy #$4000
    jsr dma_vram

    ; Upload 512-byte CGRAM palette.
    stz CGADD
    lda #$00
    sta DMAP0
    lda #$22
    sta BBAD0
    ldx #.loword(CGRAM_DATA)
    stx A1T0L
    lda #.bankbyte(CGRAM_DATA)
    sta A1B0
    ldx #$0200
    stx DAS0L
    lda #$01
    sta MDMAEN

    ; Configure Mode 1 triple-layer rendering (BG3 priority on top of BG1/BG2/OBJ!).
    lda #$09
    sta BGMODE
    .if CFG_RUN_GUN
    lda #$42
    .else
    lda #$41
    .endif
    sta BG1SC       ; BG1 64x32 @ $4000
    lda #$51
    sta BG2SC       ; BG2 64x32 @ $5000
    lda #$38
    sta BG3SC       ; BG3 32x32 @ $3800
    lda #$20
    sta BG12NBA     ; BG1 @ $0000, BG2 @ $2000
    lda #$03
    sta BG34NBA     ; BG3 @ $3000
    lda #$03
    sta OBSEL       ; OBJ @ $6000, 8x8 & 16x16
    lda #$17
    sta TM          ; Enable BG1 + BG2 + BG3 + OBJ

    ; Boot SPC700 audio CPU & upload BRR sample pack + 6-channel songs.
    jsr spc_boot_upload

    ; Load checksummed SRAM checkpoint (sets sram_valid=1 when found).
    jsr sram_load

    ; Set up HDMA Channel 7 for per-scanline BGR555 sky gradient.
.if CFG_HDMA_GRADIENT
    lda #$03
    sta DMAP7
    lda #$21
    sta BBAD7
    ldx #.loword(HDMA_SKY_DATA)
    stx A1T7L
    lda #.bankbyte(HDMA_SKY_DATA)
    sta A1B7
    lda #1
    sta hdma_active
.else
    stz hdma_active
.endif

    lda #$0F
    sta brightness
    stz frame_ready
    jmp game_boot

; Resolve per-stage rules at the stage boundary, never on room re-entry.
load_stage_rules:
    lda cur_level
    tax8
    stz stage_items
    lda f:STAGE_GOAL, x
    sta stage_goal
    lda f:STAGE_ENEMY_HP, x
    sta stage_enemy_hp
    lda f:STAGE_DROP, x
    sta stage_drop
    lda f:STAGE_RELIC_GOAL, x
    sta stage_relic_goal
    stz switch_on
    rts

; Called only with NMI/HDMA disabled and INIDISP forced blank.
; Stage 0 colors are already loaded by reset. Later stages may select another theme.
apply_stage_visuals:
    lda cur_level
    tax8
    lda f:STAGE_VISUAL, x
    cmp stage_visual
    beq @done
    sta stage_visual
    asl a
    tax8
    rep #$20
    .a16
    lda f:STAGE_CGRAM_PTR, x
    sta A1T0L
    sep #$20
    .a8
    stz CGADD
    stz DMAP0
    lda #$22
    sta BBAD0
    lda #.bankbyte(CGRAM_DATA)
    sta A1B0
    ldy #$0200
    sty DAS0L
    lda #1
    sta MDMAEN
.if CFG_HDMA_GRADIENT
    rep #$20
    .a16
    lda f:STAGE_HDMA_PTR, x
    sta A1T7L
    sep #$20
    .a8
    lda #.bankbyte(HDMA_SKY_DATA)
    sta A1B7
.endif
@done:
    rts

; DMA helper: A = bank, X = addr, Y = len. VMADDL/H must already be set.
dma_vram:
    sta A1B0
    stx A1T0L
    sty DAS0L
    lda #$80
    sta VMAIN
    lda #$01
    sta DMAP0
    lda #$18
    sta BBAD0
    lda #$01
    sta MDMAEN
    rts

; NMI handler: enters in Bank $00 from vector table, jumps to Bank $80 FastROM immediately.
nmi_handler:
    jml nmi_fast
nmi_fast:
    rep #$30
    .a16
    .i16
    pha
    phx
    phy
    phb
    sep #$20
    .a8
    lda #$80
    pha
    plb

    bit RDNMI

    ; OAM DMA (544 bytes every frame).
    stz OAMADDL
    stz OAMADDH
    stz DMAP0
    lda #$04
    sta BBAD0
    ldx #.loword(OAM_BUF)
    stx A1T0L
    stz A1B0
    ldx #$0220
    stx DAS0L
    lda #$01
    sta MDMAEN

.if CFG_RACER
    jsr race_nmi
.else
    .if CFG_RUN_GUN
    jsr rg_nmi_row
    .else
    ; Optional BG1 scrolling metatile column upload (2 tile columns x 28 rows).
    lda col_q_dirty
    beq @no_col
    stz col_q_dirty
    lda #$81        ; VRAM increment by 32 words (vertical column)
    sta VMAIN
    ldx col_q_vram
    stx VMADDL
    lda #$01
    sta DMAP0
    lda #$18
    sta BBAD0
    ldx #.loword(COL_BUF_L)
    stx A1T0L
    stz A1B0
    ldx #56
    stx DAS0L
    lda #$01
    sta MDMAEN

    ldx col_q_vram2
    stx VMADDL
    ldx #.loword(COL_BUF_R)
    stx A1T0L
    ldx #56
    stx DAS0L
    lda #$01
    sta MDMAEN
    lda #$80
    sta VMAIN
@no_col:
    .endif

    ; Apply bounded BG1 mutations after column DMA. Only VBlank writes VRAM.
    lda patch_count
    beq @no_patch
    lda #$80
    sta VMAIN
    ldy #0
@tile_patch:
    lda patch_addr_lo, y
    sta VMADDL
    lda patch_addr_hi, y
    sta VMADDH
    lda patch_tile, y
    tax8
    rep #$20
    .a16
    lda f:MT_TILES, x
    sta VMDATAL
    lda f:MT_TILES+2, x
    sta VMDATAL
    sep #$20
    .a8
    lda patch_addr_lo, y
    clc
    adc #32
    sta VMADDL
    lda patch_addr_hi, y
    adc #0
    sta VMADDH
    rep #$20
    .a16
    lda f:MT_TILES+4, x
    sta VMDATAL
    lda f:MT_TILES+6, x
    sta VMDATAL
    sep #$20
    .a8
    inc patch_applied
    iny
    tya
    cmp patch_count
    bcc @tile_patch
    stz patch_count
@no_patch:

    ; Optional BG3 HUD / dialog tilemap upload (32x28 = 1792 bytes).
    lda bg3_dirty
    beq @no_bg3
    stz bg3_dirty
    lda #$80
    sta VMAIN
    ldx #VRAM_BG3_MAP
    stx VMADDL
    lda #$01
    sta DMAP0
    lda #$18
    sta BBAD0
    ldx #.loword(BG3_MAP_BUF)
    stx A1T0L
    stz A1B0
    ldx #$0700
    stx DAS0L
    lda #$01
    sta MDMAEN
@no_bg3:

    ; Apply hardware scroll registers (BG2 parallax scrolls at cam_x >> 1!).
    .if CFG_RUN_GUN
    stz BG1HOFS
    stz BG1HOFS
    .else
    lda cam_x_lo
    sta BG1HOFS
    lda cam_x_hi
    sta BG1HOFS
    .endif
    lda cam_y_lo
    sta BG1VOFS
    lda cam_y_hi
    sta BG1VOFS

.if CFG_RUN_GUN
    stz BG2HOFS
    stz BG2HOFS
.elseif CFG_PARALLAX
    rep #$20
    .a16
    lda cam_x_lo
    lsr a
    sep #$20
    .a8
    sta BG2HOFS
    xba
    sta BG2HOFS
.else
    stz BG2HOFS
    stz BG2HOFS
.endif
    .if CFG_RUN_GUN
    lda cam_y_lo
    sta BG2VOFS
    lda cam_y_hi
    sta BG2VOFS
    .else
    stz BG2VOFS
    stz BG2VOFS
    .endif

    ; Apply INIDISP brightness and optional hardware MOSAIC fade (BG1+BG2 only so BG3 stays sharp).
.if CFG_MOSAIC
    lda mosaic_t
    beq @mos_zero
    asl a
    asl a
    asl a
    asl a
    ora #$03
    sta MOSAIC
    dec mosaic_t
    bra @mos_done
@mos_zero:
    lda mosaic_val
    sta MOSAIC
@mos_done:
.else
    lda mosaic_val
    sta MOSAIC
.endif
    lda brightness
    sta INIDISP

    ; Enable HDMA Channel 7 per-scanline sky gradient.
    lda hdma_active
    beq @no_hdma
    lda #$80
    sta HDMAEN
    bra @hdma_done
@no_hdma:
    stz HDMAEN
@hdma_done:

    ; Color-math translucent dialog dimming when dialog_open != 0.
.if CFG_COLOR_MATH
    lda dialog_open
    beq @no_cm
    lda #$02
    sta CGWSEL
    lda #$63        ; Subtract/half BG1+BG2 behind dialog
    sta CGADSUB
    lda #$E4
    sta COLDATA
    bra @cm_done
@no_cm:
    stz CGWSEL
    stz CGADSUB
@cm_done:
.endif

.endif ; CFG_RACER

    ; Dispatch pending SPC700 song/SFX port commands.
    lda spc_cmd_song
    beq @no_song
    sta APUIO0
    stz spc_cmd_song
@no_song:
    lda spc_cmd_sfx
    beq @no_sfx
    sta APUIO1
    inc spc_sfx_seq
    stz spc_cmd_sfx
@no_sfx:

    ; Poll 16-bit auto-joypad registers.
@wait_joy:
    lda HVBJOY
    and #$01
    bne @wait_joy

    rep #$20
    .a16
    lda joy1_cur
    sta joy1_prev
    lda JOY1L
    sta joy1_cur
    eor joy1_prev
    and joy1_cur
    sta joy1_new

    lda joy2_cur
    sta joy2_prev
    lda JOY2L
    sta joy2_cur
    eor joy2_prev
    and joy2_cur
    sta joy2_new
    sep #$20
    .a8

    lda joy1_cur+1
    ora joy1_cur
    beq @j1_done
    lda #1
    sta joy1_seen
@j1_done:
    lda joy2_cur+1
    ora joy2_cur
    beq @j2_done
    lda #1
    sta joy2_seen
@j2_done:

    ; Frame & lag accounting: if main loop wasn't waiting, increment lag_count.
    inc frame
    lda frame_ready
    beq @lag
    stz frame_ready
    bra @nmi_end
@lag:
    inc lag_count
@nmi_end:
    plb
    rep #$30
    .a16
    .i16
    ply
    plx
    pla
nmi_return:
    rti
    .a8
    .i16

irq_handler:
    rti

; Wait for next NMI. `frame_wait_ready` is a debug-only measurement label (zero ROM cost).
wait_frame:
    lda #1
    sta frame_ready
frame_wait_ready:
    wai
    lda frame_ready
    bne frame_wait_ready
    rts

; Clear all 128 hardware OAM entries off-screen (Y=$E0).
oam_clear:
    ldx #$0000
@loop:
    stz OAM_BUF, x
    lda #$E0
    sta OAM_BUF+1, x
    stz OAM_BUF+2, x
    stz OAM_BUF+3, x
    inx
    inx
    inx
    inx
    cpx #$0200
    bne @loop
    ldx #$0000
@hi:
    stz OAM_BUF+$0200, x
    inx
    cpx #$0020
    bne @hi
    stz oam_count
    ldx #$0000
    stx oam_slot
    rts

; Push a 16x16 hardware sprite.
; Inputs: tmp0=screen_x (signed/0..255), tmp1=screen_y, tmp2=tile_idx, tmp3=attr (vhooppp0), A=x_hi_bit (0/1)
oam_push_16:
    sta tmp_w2          ; save x_msb
    lda oam_count
    cmp #CFG_SPRITE_BUDGET
    bcc @ok
    rts
@ok:
    ldx oam_slot
    lda tmp0
    sta OAM_BUF, x
    lda tmp1
    sta OAM_BUF+1, x
    lda tmp2
    sta OAM_BUF+2, x
    lda tmp3
    sta OAM_BUF+3, x
    inx
    inx
    inx
    inx
    stx oam_slot

    ; Set OAM high table 2-bit entry (bit0 = X_msb, bit1 = large 16x16 size!).
    lda oam_count
    lsr a
    lsr a
    tax8
    stx tmp_w0          ; high byte offset (0..31)
    lda oam_count
    and #$03
    asl a               ; shift = (idx & 3) * 2
    tay8
    lda #$02            ; large=1 (16x16)
    ora tmp_w2          ; | x_msb
    cpy #0
    beq @shifted
@sh:
    asl a
    dey
    bne @sh
@shifted:
    ldx tmp_w0
    ora OAM_BUF+$0200, x
    sta OAM_BUF+$0200, x
    inc oam_count
    rts

SRAM_LONG = (SRAM_BANK << 16) + SRAM_ADDR

; Version 2 stage-entry checkpoint. Commit magic last; CRC covers every
; payload byte. Accept legacy SN saves, which contain only stage and score.
sram_save:
.if CFG_SRAM
    lda #0
    sta f:SRAM_LONG
    lda cur_level
    sta f:SRAM_LONG+2
    lda score_lo
    sta f:SRAM_LONG+3
    lda score_hi
    sta f:SRAM_LONG+4
    ldx #0
@flags:
    lda story_flags, x
    sta f:SRAM_LONG+5, x
    inx
    cpx #16
    bne @flags
    lda relics
    sta f:SRAM_LONG+21
    lda keys
    sta f:SRAM_LONG+22
    jsr sram_crc
    rep #$20
    .a16
    lda tmp_w0
    sta f:SRAM_LONG+23
    sep #$20
    .a8
    lda #$32
    sta f:SRAM_LONG+1
    lda #$53
    sta f:SRAM_LONG
    lda #1
    sta sram_valid
.endif
    rts

sram_load:
    stz sram_valid
.if CFG_SRAM
    lda f:SRAM_LONG
    cmp #$53
    bne @done
    lda f:SRAM_LONG+2
    cmp #LEVEL_COUNT
    bcs @done
    lda f:SRAM_LONG+1
    cmp #$32
    beq @v2
    cmp #$4E
    bne @done
    lda #$A5
    clc
    adc f:SRAM_LONG+2
    adc f:SRAM_LONG+3
    adc f:SRAM_LONG+4
    cmp f:SRAM_LONG+5
    bne @done
    bra @valid
@v2:
    jsr sram_crc
    rep #$20
    .a16
    lda tmp_w0
    cmp f:SRAM_LONG+23
    sep #$20
    .a8
    bne @done
@valid:
    lda #1
    sta sram_valid
@done:
.endif
    rts

.if CFG_SRAM
; CRC-16/CCITT-FALSE, initial FFFF, polynomial 1021, 21 payload bytes.
sram_crc:
    rep #$20
    .a16
    lda #$FFFF
    sta tmp_w0
    ldx #2
@byte:
    lda f:SRAM_LONG, x
    and #$00FF
    xba
    eor tmp_w0
    ldy #8
@bit:
    asl a
    bcc :+
    eor #$1021
:
    dey
    bne @bit
    sta tmp_w0
    inx
    cpx #23
    bne @byte
    sep #$20
    .a8
    rts
.endif

sram_reset_progress:
    stz score_lo
    stz score_hi
    stz relics
    stz keys
    ldx #0
@flags:
    stz story_flags, x
    inx
    cpx #16
    bne @flags
    rts

sram_restore:
    jsr sram_reset_progress
.if CFG_SRAM
    lda f:SRAM_LONG+2
    sta cur_level
    lda f:SRAM_LONG+3
    sta score_lo
    lda f:SRAM_LONG+4
    sta score_hi
    lda f:SRAM_LONG+1
    cmp #$32
    bne @done
    ldx #0
@flags:
    lda f:SRAM_LONG+5, x
    sta story_flags, x
    inx
    cpx #16
    bne @flags
    lda f:SRAM_LONG+21
    and #7
    sta relics
    lda f:SRAM_LONG+22
    sta keys
@done:
.endif
    rts

sram_invalidate:
    stz sram_valid
.if CFG_SRAM
    lda #0
    sta f:SRAM_LONG
.endif
    rts
