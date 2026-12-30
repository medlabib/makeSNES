# Native grid tactics (P34)

Select `tactics` explicitly through CLI or MCP. Ember Watch is an original
one-room showcase with up to four opponents, discrete movement and explicit
turn order. Each player turn allows two legal grid steps, one adjacent
directional strike, and B to end. Face an enemy with the D-pad, then press A;
a blocked step does not consume a move. Enemies act once each, approaching
the player without entering walls or occupied cells, or attacking if adjacent.
The player cannot move during the opponent phase. Kill every opponent,
collect the stage quota, and reach X. HP and lives are native; stage checkpoints
use the existing cartridge SRAM system. Realtime speed and action-RPG mechanics
are intentionally unsupported.

Use replay assertions `tactics_turns`, `tactics_enemy_moves`,
`tactics_enemy_hits`, `tactics_kills`, `tactics_steps`, `tactics_strikes`.
Both-mapper controller and strict emulator timing gates passed; see
[acceptance evidence](P33-P35-VERIFICATION.md).
