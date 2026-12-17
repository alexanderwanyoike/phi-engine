use std::path::Path;

use crate::bun::{require_bun, start_error};
use crate::{BundleStyle, ScriptError};

/// Reports whether Phi generates a names file for this script entry.
pub fn is_typescript(entry_path: &Path) -> bool {
    entry_path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("ts"))
}

/// Bundles the entry file, TypeScript or JavaScript, and the modules that it imports into one
/// CommonJS file with `bun build --target=browser --format=cjs`. The bundle starts with a
/// `"use strict"` directive, so all of it runs in strict mode on each target.
pub fn bundle_script(entry_path: &Path, style: BundleStyle) -> Result<String, ScriptError> {
    require_bun()?;
    let output = std::process::Command::new("bun")
        .arg("build")
        .arg(entry_path)
        .arg("--target=browser")
        .arg("--format=cjs")
        // docs/SCRIPTING.md ("Strict mode") gives the reason for this directive.
        .arg("--banner=\"use strict\";")
        .args((style == BundleStyle::Minified).then_some("--minify"))
        .output()
        .map_err(start_error)?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        return Err(ScriptError::Transpile(stderr));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
