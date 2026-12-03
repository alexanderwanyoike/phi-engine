//! Bun, which bundles the TypeScript scripts of a project.

use std::io::ErrorKind;
use std::process::Command;
use std::sync::OnceLock;

use semver::Version;

use crate::ScriptError;

/// The first Bun with `bun build --format=cjs`.
pub(crate) const MIN_BUN_VERSION: Version = Version::new(1, 1, 30);

/// Fails when `bun` is not on PATH or is older than [`MIN_BUN_VERSION`]. After one check
/// passes, it does not run Bun again.
pub fn require_bun() -> Result<(), ScriptError> {
    static FOUND: OnceLock<()> = OnceLock::new();
    if FOUND.get().is_none() {
        let output = Command::new("bun")
            .arg("--version")
            .output()
            .map_err(start_error)?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            return Err(ScriptError::BunVersionUnknown(stderr));
        }
        check_version(String::from_utf8_lossy(&output.stdout).trim())?;
        FOUND.get_or_init(|| ());
    }
    Ok(())
}

/// Gives the error for a `bun` that did not start.
pub(crate) fn start_error(source: std::io::Error) -> ScriptError {
    match source.kind() {
        ErrorKind::NotFound => ScriptError::BunMissing,
        _ => ScriptError::BunStart(source),
    }
}

fn check_version(text: &str) -> Result<(), ScriptError> {
    let version =
        Version::parse(text).map_err(|_| ScriptError::BunVersionUnknown(text.to_owned()))?;
    if version < MIN_BUN_VERSION {
        return Err(ScriptError::BunTooOld {
            found: text.to_owned(),
        });
    }
    Ok(())
}
