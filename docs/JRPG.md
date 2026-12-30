# Native JRPG (P33)

Use `makesnes plan --idea "Starwell travelers" --genre jrpg -o starwell.json` or
`makesnes_plan` with `genre: "jrpg"`. The engine is a real 65C816 room and
menu-command game, not a descriptive action-RPG preset.

- D-pad walks the room; approach an encounter to enter battle.
- Up/Down moves the command cursor; A confirms. Strike damages a foe; Guard
  negates that party member's next enemy strike; Mend restores up to two HP to
  the acting traveler using shared MP, if injured and enough MP remains.
- Hero and ally each act, then the foe acts once. A defeated traveler skips
  turns. Defeating both costs a life; retry resets the stage.
- Defeat every encounter, collect the optional authored quota, then reach X.
  Stage checkpoints use the existing SRAM format; battles themselves are not saved.
- Each stage is exactly 16 columns × 14 rows; `screens: 2` is the existing
  GameSpec minimum, `room_cols: 1`. Up to eight stages and eight distinct
  interior E/G enemies; one optional guardian. Maps support walls, trees,
  water, pickup and decorative tiles. No action-RPG relics, NPC encounters,
  movement behaviors or score-only victory.
- Configure `rules.player_hp`, `player_mp`, `magic_cost`, `lives`, difficulty,
  speed and stage enemy HP, pickup quotas, themes and music cues. The starter
  uses existing original project assets and score.
- Replay samples and assertions expose native party/foe turns, defeated
  encounters, guard and mend actions; use `jrpg_turns`, `jrpg_ally_turns`,
  `jrpg_enemy_turns`, `jrpg_wins`, `jrpg_guard_actions`, `jrpg_mend_actions`.

**Verified:** both-mapper controller tests, strict emulator timing and P31
cartridge hash regressions passed. See [acceptance evidence](P33-P35-VERIFICATION.md).
