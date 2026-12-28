# Contributing to makeSNES

Contributions are welcome — from Rust and 65C816/SPC700 fixes to showcase games, Mode 7 engines, art tooling, documentation, and bug reports. Keep changes within authentic SNES hardware constraints and preserve deterministic builds.

## Development Setup

1. Install the Rust toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml), with Clippy and LLVM tools:
   ```bash
   rustup component add clippy llvm-tools
   ```
2. Install `cc65` (`ca65` and `ld65`), `xvfb`, SDL2 (`libsdl2-2.0-0`), and Mesen 2.1.1:
   ```bash
   sudo apt-get install -y cc65 xvfb libsdl2-2.0-0 curl unzip jq
   ./scripts/setup.sh
   ```
   > Reference toolchain for reproducible ROM hashes: `rustc 1.100.0` (pinned by `rust-toolchain.toml`), `cc65` (`ca65 V2.18` / `ld65 V2.18`), and Mesen 2.1.1 (SHA-256 `7a9947575cc198209f743fef83fb2b702b786ea705506bdf3f2aea01ab7c1ce9`).
3. Run the checks before opening a PR:
   ```bash
   cargo clippy --locked --all-targets -- -D warnings
   cargo test --locked
   ```

## Quality Gates

Every pull request must pass CI (`.github/workflows/ci.yml`):

- Zero Clippy warnings: `cargo clippy --locked --all-targets -- -D warnings`
- All unit, integration, and live Mesen 2.1.1 tests pass: `cargo test --locked`
- **100.00% Rust line and function coverage** via `llvm-cov` across `src/` (exact command is in `.github/workflows/ci.yml`)
- Deterministic ROM builds: identical inputs produce byte-identical headerless `.sfc` SHA-256 hashes and valid internal checksums (`checksum ^ comp == $FFFF`)
- Legal 15-bit BGR555 palettes only (bit 15 cleared)
- No committed ROM binaries: `*.sfc`, `*.smc`, and `*.dbg` are gitignored; the release workflow publishes verified builds on explicit version tags

## Making Changes

1. Fork [medlabib/makeSNES](https://github.com/medlabib/makeSNES) and create a focused branch (`feat/...`, `fix/...`, `docs/...`).
2. Keep commits short and scoped with Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`).
3. If you edit `asm/*.s` or `asm/*.inc`:
   - Maintain the `A=8, X/Y=16, DB=$80` subroutine boundary contract; always use `tax8`/`tay8` when transferring 8-bit `A` to 16-bit `X`/`Y` so the hidden `B` byte never leaks.
   - Avoid illegal 65C816 addressing modes (`long, Y`, `DEC/STZ abs, Y`).
   - Confirm `emu_lag` stays `0`, `emu_sprite_limit` stays `<= 32` sprites / `<= 34` tiles per scanline, `emu_spc_audio` proves `heartbeat > 0` and `kon > 0`, and master-cycle budgets pass in headless Mesen 2.1.1.
4. If you edit `src/spc.rs`: preserve SPC700 RAM layout isolation (`$0200..$04FF` driver, `$0500` BRR directory, `$0600` song tables, `$2000+` BRR samples, `$E000..$EFFF` 4 KB echo buffer).
5. If you add or edit sprite PNGs, follow [`skills/snes-pixel-art/SKILL.md`](skills/snes-pixel-art/SKILL.md) and audit every PNG with `cargo run -- art <file.png> --audit-only`.
6. Update `docs/wiki/` whenever CLI flags, GameSpec fields, or level symbols change.

## Syncing the Wiki

Wiki source files live in [`docs/wiki/`](docs/wiki/). After creating the first page once in the GitHub Wiki tab, sync changes with:

```bash
git clone https://github.com/medlabib/makeSNES.wiki.git /tmp/makeSNES.wiki
cp docs/wiki/*.md /tmp/makeSNES.wiki/
cd /tmp/makeSNES.wiki && git add . && git commit -m "docs: sync wiki from docs/wiki" && git push
```

Convert relative links inside copied wiki files (`(Page.md)` to `(Page)` and `(../...)` to `https://github.com/medlabib/makeSNES/blob/main/...`) when pushing to GitHub Wiki.

## Reporting Bugs and Requesting Features

Use the issue templates under `.github/ISSUE_TEMPLATE/`. Report security issues privately via [`SECURITY.md`](SECURITY.md).
