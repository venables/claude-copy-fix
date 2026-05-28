//! Thin wrappers around the macOS `pbpaste` / `pbcopy` clipboard utilities.
//!
//! Shelling out keeps the crate dependency-free. These are only used by the
//! `-c/--clipboard` path; the core [`crate::fix`] works on plain strings.

use std::io::Write;
use std::process::{Command, Stdio};

/// Read the current clipboard contents via `pbpaste`.
pub fn paste() -> std::io::Result<String> {
    let output = Command::new("pbpaste").output()?;
    if !output.status.success() {
        return Err(std::io::Error::other("pbpaste failed"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Write `text` to the clipboard via `pbcopy`.
pub fn copy(text: &str) -> std::io::Result<()> {
    let mut child = Command::new("pbcopy").stdin(Stdio::piped()).spawn()?;
    child
        .stdin
        .take()
        .ok_or_else(|| std::io::Error::other("pbcopy stdin unavailable"))?
        .write_all(text.as_bytes())?;
    if !child.wait()?.success() {
        return Err(std::io::Error::other("pbcopy failed"));
    }
    Ok(())
}
