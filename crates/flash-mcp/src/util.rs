//! Shared utility helpers for `flash-mcp`.

use std::fmt::Write as _;
use std::path::{Component, PathBuf};

use directories::BaseDirs;
use sha2::{Digest, Sha256};

/// Hex-encoded lowercase SHA-256 digest of `bytes`.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// True when `id` is a valid Flash memory identifier (`mem-<16 hex>` or canonical UUID).
#[must_use]
pub fn is_memory_id(id: &str) -> bool {
    if let Some(hex) = id.strip_prefix("mem-") {
        return hex.len() == 16 && hex.bytes().all(|b| b.is_ascii_hexdigit());
    }
    uuid::Uuid::parse_str(id).is_ok()
}

/// Expand a leading `~` path component against the current user's home directory.
/// Paths like `~other/foo` are returned unchanged.
#[must_use]
pub fn expand_tilde(path: PathBuf) -> PathBuf {
    let rest = {
        let mut components = path.components();
        match components.next() {
            Some(Component::Normal(first)) if first == "~" => {
                Some(components.as_path().to_path_buf())
            }
            _ => None,
        }
    };

    match rest {
        Some(rest) => BaseDirs::new()
            .map(|dirs| dirs.home_dir().join(rest))
            .unwrap_or(path),
        None => path,
    }
}
