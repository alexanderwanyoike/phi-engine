use std::path::Path;
use std::time::SystemTime;

use crate::ScriptError;

/// Computes the newest modification timestamp across a script entry file and any sibling
/// `.ts`/`.js` modules in the same directory so multi-file edits trigger clean hot-reload.
pub fn latest_script_mtime(entry_path: &Path) -> Option<SystemTime> {
    let mut newest = std::fs::metadata(entry_path).ok()?.modified().ok()?;
    let Some(dir) = entry_path.parent() else {
        return Some(newest);
    };
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Some(newest);
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let is_script = p
            .extension()
            .and_then(|e| e.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("ts") || ext.eq_ignore_ascii_case("js"))
            .unwrap_or(false);
        if is_script {
            if let Ok(m) = entry.metadata().and_then(|md| md.modified()) {
                if m > newest {
                    newest = m;
                }
            }
        }
    }
    Some(newest)
}

/// Compiles and bundles a TypeScript (or multi-file JS) entry module into standard CommonJS
/// (`module.exports.onInit` / `module.exports.onUpdate`) via `bun build --target=browser --format=cjs`.
pub fn bundle_script(entry_path: &Path) -> Result<String, ScriptError> {
    let is_ts = entry_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("ts"))
        .unwrap_or(false);

    if !is_ts {
        return std::fs::read_to_string(entry_path).map_err(|source| ScriptError::Io {
            path: entry_path.to_path_buf(),
            source,
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let output = std::process::Command::new("bun")
            .arg("build")
            .arg(entry_path)
            .arg("--target=browser")
            .arg("--format=cjs")
            .output()
            .map_err(|err| {
                ScriptError::Transpile(format!(
                    "failed to invoke `bun build` for {}: {err}",
                    entry_path.display()
                ))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            return Err(ScriptError::Transpile(stderr));
        }

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    #[cfg(target_arch = "wasm32")]
    {
        std::fs::read_to_string(entry_path).map_err(|source| ScriptError::Io {
            path: entry_path.to_path_buf(),
            source,
        })
    }
}
