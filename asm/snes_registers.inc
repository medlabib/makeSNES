; Safe 8-bit A -> 16-bit X/Y transfers (zero hidden 65C816 B byte!)
.macro tax8
    xba
    lda #0
    xba
    tax
.endmacro

.macro tay8
    xba
    lda #0
    xba
    tay
.endmacro

; SNES Hardware Register Definitions (S-PPU, S-CPU, DMA, HDMA, APU, Joypad)

INIDISP   = $2100
OBSEL     = $2101
OAMADDL   = $2102
OAMADDH   = $2103
OAMDATA   = $2104
BGMODE    = $2105
MOSAIC    = $2106
BG1SC     = $2107
BG2SC     = $2108
BG3SC     = $2109
BG4SC     = $210A
BG12NBA   = $210B
BG34NBA   = $210C
BG1HOFS   = $210D
BG1VOFS   = $210E
BG2HOFS   = $210F
BG2VOFS   = $2110
BG3HOFS   = $2111
BG3VOFS   = $2112
VMAIN     = $2115
VMADDL    = $2116
VMADDH    = $2117
VMDATAL   = $2118
VMDATAH   = $2119
CGADD     = $2121
CGDATA    = $2122
TM        = $212C
TS        = $212D
CGWSEL    = $2130
CGADSUB   = $2131
COLDATA   = $2132
SETINI    = $2133

APUIO0    = $2140
APUIO1    = $2141
APUIO2    = $2142
APUIO3    = $2143

NMITIMEN  = $4200
WRMPYA    = $4202
WRMPYB    = $4203
WRDIVL    = $4204
RDNMI     = $4210
HVBJOY    = $4212
MDMAEN    = $420B
HDMAEN    = $420C
MEMSEL    = $420D
JOY1L     = $4218
JOY1H     = $4219
JOY2L     = $421A
JOY2H     = $421B

DMAP0     = $4300
BBAD0     = $4301
A1T0L     = $4302
A1T0H     = $4303
A1B0      = $4304
DAS0L     = $4305
DAS0H     = $4306

DMAP7     = $4370
BBAD7     = $4371
A1T7L     = $4372
A1T7H     = $4373
A1B7      = $4374

; 16-bit SNES Joypad masks (auto-joypad format: $4219/$4218)
BTN_R      = $0010
BTN_L      = $0020
BTN_X      = $0040
BTN_A      = $0080
BTN_RIGHT  = $0100
BTN_LEFT   = $0200
BTN_DOWN   = $0400
BTN_UP     = $0800
BTN_START  = $1000
BTN_SELECT = $2000
BTN_Y      = $4000
BTN_B      = $8000

; Canonical VRAM word addresses (matches src/tile.rs)
VRAM_BG1_CHR = $0000
VRAM_BG2_CHR = $2000
VRAM_BG3_CHR = $3000
VRAM_BG3_MAP = $3800
VRAM_BG1_MAP = $4000
VRAM_BG2_MAP = $5000
VRAM_OBJ_CHR = $6000

; Game states
ST_TITLE    = 0
ST_PLAY     = 1
ST_CUTSCENE = 2
ST_WIN      = 3
ST_GAMEOVER = 4

; Shared metatile IDs (matches src/art.rs)
MT_EMPTY       = 0
MT_GROUND_TOP  = 1
MT_GROUND_FILL = 2
MT_BRICK       = 3
MT_ONEWAY      = 4
MT_SPIKE       = 5
MT_SPRING      = 6
MT_QBLOCK      = 7
MT_USED        = 8
MT_CHECKPOINT  = 9
MT_EXIT        = 10
MT_DECOR_ARCH  = 11
MT_DECOR_BUSH  = 12
MT_WATER       = 13
MT_DOOR        = 14
MT_CHEST       = 15
MT_CHEST_OPEN  = 16
MT_TREE        = 17
MT_SWITCH      = 18
MT_ITEM        = 19
MT_MOVING      = 20
MT_RUNE        = 21
MT_BLADE       = 22
MT_WARD        = 23
MT_SHRINE      = 24
MT_SEAL        = 25
MT_SWITCH_ON   = 26
RELIC_RUNE     = 1
RELIC_BLADE    = 2
RELIC_WARD     = 4

; Entity types (matches src/level.rs)
ENT_WALKER = 1
ENT_FLYER  = 2
ENT_JUMPER = 3
ENT_TURRET = 4
ENT_BOSS   = 5
ENT_NPC    = 6
ENT_KEY    = 7
ENT_ITEM   = 8
ENT_MOVING = 9

; Shared Direct Page RAM ($0000..$00FF)
state        = $00
cur_level    = $01
cur_room     = $02
frame        = $03
lag_count    = $04
frame_ready  = $05
lives        = $06
hp           = $07
mp           = $08
keys         = $09
items_got    = $0A
shots_fired  = $0B
interact_cnt = $0C
dash_cnt     = $0D
boss_hp      = $0E
hdma_active  = $0F

px_lo        = $10
px_hi        = $11
py_lo        = $12
py_hi        = $13
vx_lo        = $14
vx_hi        = $15
vy_lo        = $16
vy_hi        = $17
cam_x_lo     = $18
cam_x_hi     = $19
cam_y_lo     = $1A
cam_y_hi     = $1B
joy1_cur     = $1C ; 2 bytes ($1C-$1D)
joy1_prev    = $1E ; 2 bytes ($1E-$1F)
joy1_new     = $20 ; 2 bytes ($20-$21)
joy2_cur     = $22 ; 2 bytes ($22-$23)
joy2_prev    = $24 ; 2 bytes ($24-$25)
joy2_new     = $26 ; 2 bytes ($26-$27)
score_lo     = $28
score_hi     = $29
facing       = $2A ; 0=right, 1=left, 2=down, 3=up
on_ground    = $2B
coyote_t     = $2C
jump_buf_t   = $2D
air_jumps    = $2E
dash_t       = $2F
invuln_t     = $30
anim_t       = $31
slash_t      = $32
dialog_open  = $33
sram_valid   = $34
brightness   = $35
mosaic_val   = $36
spc_cmd_song = $37
spc_cmd_sfx  = $38
spc_ready    = $39
cur_song     = $3A
cs_idx       = $3B
cs_after_win = $3C
lvl_width    = $3D
cam_col_prev = $3E
oam_slot     = $40 ; 2 bytes ($40-$41)
oam_count    = $42
tmp0         = $44
tmp1         = $45
tmp2         = $46
tmp3         = $47
tmp_w0       = $48 ; 2 bytes
tmp_w1       = $4A ; 2 bytes
tmp_w2       = $4C ; 2 bytes
ptr_lo       = $50
ptr_hi       = $51
ptr_bank     = $52
ptr2_lo      = $53
ptr2_hi      = $54
ptr2_bank    = $55
col_q_dirty  = $58 ; 1=pending BG1 column upload
col_q_vram   = $5A ; 2 bytes VRAM word addr
col_q_vram2  = $5C ; 2 bytes VRAM word addr (right half of metatile)
bg3_dirty    = $5E ; 1=pending BG3 32x32 map upload
story_flags  = $60 ; 16 bytes ($60..$6F) = 128 story flags
dlg_page_ptr = $70 ; 2 bytes
dlg_page_bnk = $72
dlg_timer    = $73
check_x      = $74
check_y      = $75
dash_cd      = $76
fire_cd      = $77
wall_slide   = $78
room_cols    = $79
boss_phase   = $7A
boss_atk_t   = $7B
spc_song_seq = $7C
spc_sfx_seq  = $7D
lvl_has_boss = $7E
end_selected = $7F
nmi_skip_hud = $80
joy1_seen    = $81
joy2_seen    = $82
stage_items  = $83
stage_goal   = $84
stage_enemy_hp = $85
stage_drop   = $86
stage_visual = $87 ; currently uploaded 0-based palette/sky index
patch_count  = $88 ; up to two platformer metatile changes per gameplay update
patch_addr_lo = $89 ; 2 bytes
patch_addr_hi = $8B ; 2 bytes
patch_tile   = $8D ; 2 bytes, MT_TILES byte offsets
patch_applied = $8F ; diagnostic count (wrapping) of VBlank tile patches
; Mode 1 boss runtime; the independent Mode 7 racer reuses this space.
boss_phase_hp = $90
boss_warn     = $91
boss_shots    = $92 ; actual spawned projectiles (saturating)
boss_atk_events = $93 ; attacks that successfully spawned at least one projectile
boss_tick_period = $94
boss_vx = $95
boss_vy = $96
boss_shots_before = $97
boss_phase_mask = $98 ; bit per entered phase
check_x_hi = $99 ; platformer checkpoint world X high byte
relics = $A8
stage_relic_goal = $A9
switch_on = $AA
resume_game = $AB
anim_p_cd    = $AC
anim_p_fr    = $AD
anim_e_cd    = $AE
anim_e_fr    = $AF
mosaic_t     = $B0


; Low WRAM buffers ($0200..$1EFF)
OAM_BUF      = $0200 ; 544 bytes ($0200..$041F)
BG3_MAP_BUF  = $0420 ; 2048 bytes? Actually 32x28=896 entries=1792 bytes ($0420..$0B1F)
COL_BUF_L    = $0C20 ; 56 bytes (28 rows * 2B, left tile col)
COL_BUF_R    = $0C60 ; 56 bytes (28 rows * 2B, right tile col)

; Entity arrays (16 slots, $0D00..$0E7F)
MAX_ENTS     = 16
ent_kind     = $0D00 ; 16B
ent_x_lo     = $0D10 ; 16B
ent_x_hi     = $0D20 ; 16B
ent_y        = $0D30 ; 16B
ent_hp       = $0D40 ; 16B
ent_dir      = $0D50 ; 16B
ent_timer    = $0D60 ; 16B
ent_state    = $0D70 ; 16B
ent_room     = $0D80 ; 16B
ent_action   = $0E00 ; 16B, ordinary enemy idle/windup/recovery/stagger
ent_action_t = $0E10 ; 16B, remaining active gameplay updates

; Projectiles (4 slots)
MAX_PROJ     = 4
proj_act     = $0DA0 ; 4B
proj_x_lo    = $0DA4 ; 4B
proj_x_hi    = $0DA8 ; 4B
proj_y       = $0DAC ; 4B
proj_vx      = $0DB0 ; 4B (signed)
proj_vy      = $0DB4 ; 4B (signed)
proj_ttl     = $0DB8 ; 4B
proj_from_e  = $0DBC ; 4B
proj_room    = $0DC0 ; 4B (action RPG room ownership)

; Active level grid in WRAM bank $7E (128x14 for other genres; run-and-gun 192x16 = 3072 bytes, $2000..$2BFF).
LEVEL_GRID   = $7E2000

; SRAM address (LoROM: $70:0000, HiROM: $20:6000)
.ifdef HIROM
SRAM_BANK = $20
SRAM_ADDR = $6000
.else
SRAM_BANK = $70
SRAM_ADDR = $0000
.endif
