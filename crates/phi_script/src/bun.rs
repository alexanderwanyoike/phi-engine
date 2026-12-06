//! Bun, which bundles the TypeScript scripts of a project.

use std::io::ErrorKind;
use std::process::Command;
use std::sync::OnceLock;

use semver::Version;

use crate::ScriptError;

/// The first Bun with `bun build --format=cjs` and `--banner`.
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
            return Err(ScriptError::BunVersionUnknown(if stderr.is_empty() {
                output.status.to_string()
            } else {
                stderr
            }));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_minimum_version_and_later_versions_pass() {
        for version in ["1.1.30", "1.2.0", "2.0.0-canary.1+abc"] {
            assert!(check_version(version).is_ok(), "{version}");
        }
    }

    #[test]
    fn an_older_version_gives_both_versions_and_the_upgrade_command() {
        let message = check_version("1.1.29").unwrap_err().to_string();
        for text in ["1.1.30", "gives 1.1.29", "bun upgrade"] {
            assert!(message.contains(text), "{message}");
        }
    }

    #[test]
    fn text_that_is_not_a_version_gives_the_text() {
        let error = check_version("not a version").unwrap_err();
        assert!(
            matches!(&error, ScriptError::BunVersionUnknown(text) if text == "not a version"),
            "{error}"
        );
    }

    #[test]
    fn a_missing_program_gives_the_install_commands() {
        let message = start_error(std::io::ErrorKind::NotFound.into()).to_string();
        for text in [
            "curl -fsSL https://bun.com/install | bash",
            "powershell -c \"irm bun.sh/install.ps1|iex\"",
            "open a new terminal",
        ] {
            assert!(message.contains(text), "{message}");
        }
    }
}
