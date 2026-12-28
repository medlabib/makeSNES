# Security Policy

## Supported Versions

Only the latest commit on `main` receives security updates.

## Reporting a Vulnerability

Do not report security vulnerabilities in public GitHub issues.

Submit reports privately through GitHub Security Advisories on [medlabib/makeSNES](https://github.com/medlabib/makeSNES/security/advisories/new). Include:

- The affected component (`src/mcp.rs`, `src/png_import.rs`, `src/validate.rs`, CLI, `web/`, or a 65C816 template).
- Minimal reproduction steps or input fixture.
- Potential impact (path traversal, symlink escape, oversized input DoS, XSS, or Lua script injection).

## Security Design Notes

- **MCP server sandboxing**: `resolve_in_root` blocks path escapes, NUL bytes, and symlink writes, and caps JSON-RPC input lines (`MAX_MCP_LINE_BYTES = 1 MiB`).
- **Bounded input parsing**: text reads are capped (`MAX_TEXT_FILE_BYTES = 4 MiB`), ROM and `.dbg` reads are capped (`MAX_ROM_FILE_BYTES = 8 MiB`), replay button names are validated against the 12 SNES buttons, PNG dimensions are capped (`MAX_PNG_DIM = 2048`), and level dimensions and entity counts are checked before code generation.
- **Isolated Mesen 2.1.1 runs**: emulator invocations use private `0700` temp directories, isolated `XDG_CONFIG_HOME`, and Lua string escaping (`lua_escape`).
- **Static browser player**: `web/` executes ROMs strictly client-side in WebAssembly, validates filename patterns and ROM sizes, checks SHA-256 digests in secure contexts, and avoids untrusted `innerHTML` sinks.
