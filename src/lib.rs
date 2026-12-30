pub mod arcade;
pub mod art;
pub mod art_gen;
pub mod build;
pub mod campaign;
pub mod cli;
pub mod engine;
pub mod hardware;
pub mod iteration;
pub mod jrpg;
pub mod level;
pub mod mcp;
pub mod mechanics;
pub mod music;
pub mod palette;
pub mod png_import;
pub mod preview;
pub mod quality;
pub mod race;
pub mod rules;
pub mod run_gun;
pub mod spc;
pub mod spec;
pub mod stage;
pub mod story;
pub mod tactics;
pub mod tile;
pub mod validate;

pub const MAX_TEXT_FILE_BYTES: u64 = 4 * 1024 * 1024;
pub const MAX_ROM_FILE_BYTES: u64 = 8 * 1024 * 1024;

static PRIVATE_TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Convert a `std::io::Error` into a `String` without duplicating inline closures.
pub fn io_err(e: std::io::Error) -> String {
    e.to_string()
}

/// Convert any `Display` error into a `String` without duplicating inline closures.
pub fn err_str<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Create parent directories for `path` when it has a non-empty parent component.
pub fn ensure_parent(path: &std::path::Path) -> Result<(), String> {
    if let Some(p) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(p).map_err(io_err)?;
    }
    Ok(())
}

/// Escape a string for safe inclusion inside a double-quoted Lua string literal.
pub fn lua_escape(s: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => {
                let mut buf = [0u8; 4];
                for &b in c.encode_utf8(&mut buf).as_bytes() {
                    let _ = write!(out, "\\{b:03}");
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// Create an exclusive, private (0700 on Unix) temporary directory with 128-bit entropy.
pub fn make_private_temp_dir(prefix: &str) -> Result<std::path::PathBuf, String> {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::Ordering;

    let seq = PRIVATE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let mut h1 = RandomState::new().build_hasher();
    h1.write_u64(seq);
    h1.write_u32(pid);
    let r1 = h1.finish();
    let mut h2 = RandomState::new().build_hasher();
    h2.write_u32(pid);
    h2.write_u64(seq.rotate_left(17));
    let r2 = h2.finish();

    let dir = std::env::temp_dir().join(format!("{prefix}_{r1:016x}{r2:016x}"));
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&dir).map_err(io_err)?;
    Ok(dir)
}

/// Derive a sibling `.dbg` path for a ROM path, preserving dotfiles like `.sfc` -> `.sfc.dbg`.
pub fn dbg_path_for(rom_path: &std::path::Path) -> Option<std::path::PathBuf> {
    let name = rom_path.file_name()?;
    let stem = std::path::Path::new(name).file_stem().unwrap_or(name);
    let mut dbg_name = stem.to_os_string();
    dbg_name.push(".dbg");
    let mut p = rom_path.to_path_buf();
    p.set_file_name(dbg_name);
    Some(p)
}

/// Read a UTF-8 text file enforcing an upper size limit in bytes.
pub fn read_text_bounded(path: &std::path::Path, max_bytes: u64) -> Result<String, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(io_err)?;
    let mut buf = String::new();
    file.take(max_bytes + 1).read_to_string(&mut buf).map_err(io_err)?;
    if buf.len() as u64 > max_bytes {
        return Err(format!("file {} exceeds size limit of {max_bytes} bytes", path.display()));
    }
    Ok(buf)
}

/// Read a binary file enforcing an upper size limit in bytes.
pub fn read_bytes_bounded(path: &std::path::Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(io_err)?;
    let mut buf = Vec::new();
    file.take(max_bytes + 1).read_to_end(&mut buf).map_err(io_err)?;
    if buf.len() as u64 > max_bytes {
        return Err(format!("file {} exceeds size limit of {max_bytes} bytes", path.display()));
    }
    Ok(buf)
}
