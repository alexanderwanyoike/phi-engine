use std::path::PathBuf;
use std::time::SystemTime;

use crate::quickjs_host::QuickJsHost;
use crate::transpile::{bundle_script, latest_script_mtime};
use crate::{BundleStyle, ScriptError, ScriptSource};

/// The scripts of a project folder. They load again after each change to a script file.
pub(crate) struct WatchedScripts {
    entry_path: PathBuf,
    last_modified: Option<SystemTime>,
}

impl WatchedScripts {
    pub(crate) const RELOADS: bool = true;

    pub(crate) fn new(source: ScriptSource) -> Self {
        let ScriptSource::Watched(entry_path) = source;
        Self {
            entry_path,
            last_modified: None,
        }
    }

    /// Gives a host with the scripts when they changed since the last call. After a failed
    /// load, it waits for the next change.
    pub(crate) fn new_host(&mut self) -> Option<Result<QuickJsHost, ScriptError>> {
        let modified = latest_script_mtime(&self.entry_path)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::SCRIPT_PROTOCOL_VERSION;
    use std::fs;
    use std::path::Path;
    use std::time::{Duration, Instant};

    fn start(folder: &Path) -> WatchedScripts {
        let entry = folder.join("index.ts");
        fs::create_dir(folder.join("lib")).unwrap();
        fs::write(folder.join("lib/value.ts"), "export const value = 1;").unwrap();
        fs::write(
            &entry,
            format!(
                "import {{ value }} from './lib/value'; globalThis.__phiProtocolVersion = {SCRIPT_PROTOCOL_VERSION}; globalThis.__phiStep = () => value;"
            ),
        ).unwrap();
        let mut scripts = WatchedScripts::new(ScriptSource::Watched(entry));
        scripts.new_host().expect("initial load").unwrap();
        scripts
    }

    fn next_load(scripts: &mut WatchedScripts) -> Result<QuickJsHost, ScriptError> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(result) = scripts.new_host() {
                return result;
            }
            assert!(Instant::now() < deadline, "no script change arrived");
            std::thread::yield_now();
        }
    }

    #[test]
    fn a_replaced_module_reloads_and_a_failed_bundle_waits_for_a_fix() {
        let dir = tempfile::tempdir().unwrap();
        let mut scripts = start(dir.path());
        let module = dir.path().join("lib/value.ts");
        let replacement = dir.path().join("lib/save.tmp");
        fs::write(&replacement, "export const value = ;").unwrap();
        fs::rename(replacement, &module).unwrap();
        assert!(matches!(
            next_load(&mut scripts),
            Err(ScriptError::Transpile(_))
        ));
        assert!(scripts.new_host().is_none());
        fs::write(module, "export const value = 2;").unwrap();
        next_load(&mut scripts).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn idle_frames_do_not_open_the_script_directory() {
        use notify_debouncer_mini::notify::{
            Config, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher,
        };
        let dir = tempfile::tempdir().unwrap();
        let mut scripts = start(dir.path());
        let (tx, rx) = std::sync::mpsc::channel();
        let config = Config::default().with_event_kinds(EventKindMask::ACCESS_OPEN);
        let mut observer = RecommendedWatcher::new(tx, config).unwrap();
        observer
            .watch(dir.path(), RecursiveMode::NonRecursive)
            .unwrap();
        for _ in 0..10 {
            assert!(scripts.new_host().is_none());
        }
        // The first open must be this marker. A directory scan opens the directory first.
        let marker = dir.path().join("index.ts");
        fs::File::open(&marker).unwrap();
        let first = rx.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
        assert_eq!(first.paths, [marker]);
    }
}
