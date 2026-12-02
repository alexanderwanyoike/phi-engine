use std::path::PathBuf;
use std::time::SystemTime;

use crate::quickjs_host::QuickJsHost;
use crate::transpile::{bundle_script, latest_script_mtime};
use crate::{ScriptError, ScriptSource};

/// The scripts of a project folder. They load again after each change to a script file.
pub(crate) struct WatchedScripts {
    entry_path: PathBuf,
    last_modified: Option<SystemTime>,
    has_loaded: bool,
}

impl WatchedScripts {
    pub(crate) fn new(source: ScriptSource) -> Self {
        let ScriptSource::Watched(entry_path) = source;
        Self {
            entry_path,
            last_modified: None,
            has_loaded: false,
        }
    }

    /// Gives a host with the scripts when they changed since the last call.
    /// Until a load succeeds, each call loads them again.
    pub(crate) fn new_host(&mut self) -> Option<Result<QuickJsHost, ScriptError>> {
        let modified = latest_script_mtime(&self.entry_path)?;
        if self.last_modified == Some(modified) && self.has_loaded {
            return None;
        }
        self.last_modified = Some(modified);
        let host = bundle_script(&self.entry_path).and_then(|js| QuickJsHost::new(&js));
        if host.is_ok() {
            self.has_loaded = true;
            tracing::info!(path = %self.entry_path.display(), "Loaded the scripts");
        }
        Some(host)
    }
}
