## Summary

<!-- Describe what this PR changes and why. -->

## Type of Change

- [ ] Bug fix
- [ ] New feature / engine enhancement
- [ ] Art pipeline / example game
- [ ] Documentation / wiki update
- [ ] Refactor / CI / tests

## Checklist

- [ ] `cargo clippy --locked --all-targets -- -D warnings` passes with 0 warnings
- [ ] `cargo test --locked` passes (including live headless Mesen 2.1.1 runs)
- [ ] LLVM coverage stays 100.00% lines and 100.00% functions across `src/`
- [ ] All CGRAM entries are valid 15-bit BGR555 (bit 15 cleared) and no `*.sfc` / `*.smc` / `*.dbg` binaries are committed
- [ ] Updated `docs/wiki/` or `CHANGELOG.md` if behavior, flags, or schemas changed
