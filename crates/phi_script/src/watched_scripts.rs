use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::SystemTime;

use notify_debouncer_mini::notify::{self, RecommendedWatcher, RecursiveMode, Watcher};

use crate::quickjs_host::QuickJsHost;
use crate::transpile::{bundle_script, latest_script_mtime};
use crate::{BundleStyle, ScriptError, ScriptSource};

/// The scripts of a project folder. They load again after each change to a script file.
pub(crate) struct WatchedScripts {
    entry_path: PathBuf,
    last_modified: Option<SystemTime>,
    last_entry_modified: Option<SystemTime>,
    dir_dirty: Arc<AtomicBool>,
    _watcher: Option<RecommendedWatcher>,
}

impl WatchedScripts {
    pub(crate) const RELOADS: bool = true;

    pub(crate) fn new(source: ScriptSource) -> Self {
        let ScriptSource::Watched(entry_path) = source;
        let dir_dirty = Arc::new(AtomicBool::new(true));
        let watcher = start_dir_watcher(&entry_path, Arc::clone(&dir_dirty));
        Self {
            entry_path,
            last_modified: None,
            last_entry_modified: None,
            dir_dirty,
            _watcher: watcher,
        }
    }

    /// Gives a host with the scripts when they changed since the last call. After a failed
    /// load, it waits for the next change.
    pub(crate) fn new_host(&mut self) -> Option<Result<QuickJsHost, ScriptError>> {
        let entry_modified = std::fs::metadata(&self.entry_path).ok()?.modified().ok()?;
        let entry_changed = self.last_entry_modified != Some(entry_modified);
        let dir_changed = self.dir_dirty.swap(false, Ordering::AcqRel);

        // Fast path: when an OS watcher is active and neither the entry file nor any sibling
        // in the scripts directory changed since the last check, skip `read_dir` + sibling stats.
        if self._watcher.is_some() && self.last_modified.is_some() && !entry_changed && !dir_changed
        {
            return None;
        }

        let modified = latest_script_mtime(&self.entry_path)?;
        self.last_entry_modified = Some(entry_modified);
        if self.last_modified == Some(modified) {
            return None;
        }
        self.last_modified = Some(modified);
        let host = bundle_script(&self.entry_path, BundleStyle::Readable)
            .and_then(|js| QuickJsHost::new(&js));
        if host.is_ok() {
            tracing::info!(path = %self.entry_path.display(), "Loaded the scripts");
        }
        Some(host)
    }
}

fn start_dir_watcher(
    entry_path: &std::path::Path,
    dir_dirty: Arc<AtomicBool>,
) -> Option<RecommendedWatcher> {
    let dir = entry_path.parent()?;
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        if let Ok(event) = res {
            if !matches!(event.kind, notify::EventKind::Access(_)) {
                dir_dirty.store(true, Ordering::Release);
            }
        }
    })
    .ok()?;
    watcher.watch(dir, RecursiveMode::NonRecursive).ok()?;
    Some(watcher)
}
