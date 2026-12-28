# Getting Started

## Prerequisites

- **Rust** (`1.100.0`, pinned in [`rust-toolchain.toml`](../../rust-toolchain.toml)) with `clippy`, `rustfmt`, and `llvm-tools`
- **`cc65`** (`ca65` with `--cpu 65816` and `ld65`)
- **Mesen 2.1.1**, `xvfb`, and `libsdl2-2.0-0` (optional for compilation; required for `--strict` validation, replays, and PNG/GIF previews)

Install system dependencies and SHA-256-verified Mesen 2.1.1 on Ubuntu/Debian:

```bash
./scripts/setup.sh
```

## Build Your First SNES ROM

```bash
# 1. Draft a deterministic GameSpec from an idea
cargo run -- plan --idea "emerald knight platformer" --seed 7 -o game.json

# 2. Compile, run strict Mesen 2.1.1 validation, and save a screenshot + report
cargo run -- build --spec game.json -o out.sfc \
  --validate --strict --screenshot out.png --report report.md

# 3. Compile a 512 KB HiROM Action-RPG
cargo run -- build --idea "aether crown dungeon rpg" --mapper hirom -o rpg.sfc \
  --validate --strict --screenshot rpg.png --report rpg_report.md

# 4. Capture an animated gameplay GIF
cargo run -- preview out.sfc -o preview.gif --format gif --frames 12
```

## Reproducible Showcase Collections

Rebuild and package all authored showcases (plus HiROM variants) using [`scripts/build_showcases.py`](../../scripts/build_showcases.py):

```bash
cargo build --locked --release

# Build-only bundle (used by GitHub Pages)
python3 scripts/build_showcases.py --output _site/roms

# Full verification: double-build determinism + strict Mesen 2.1.1 campaign replay
python3 scripts/build_showcases.py --output release_dist --verify
```

Each verified bundle produces `manifest.json`, `SHA256SUMS.txt`, per-ROM Markdown validation reports under `reports/`, and a timestamp-free `makeSNES_showcase_roms.zip`. Emulator validation does not establish physical SNES/Super Famicom console compatibility; see [Hardware and Flash Carts](Hardware-and-Flash-Carts.md).

## Running the Test Suite & Coverage Gate

```bash
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

CI enforces **100.00% line and function coverage** across `src/` via `llvm-cov` (see [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml)).
