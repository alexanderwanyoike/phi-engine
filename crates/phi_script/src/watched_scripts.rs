use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use notify_debouncer_mini::notify::{self, RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{
    DebounceEventResult, DebouncedEventBatch, DebouncedEventKind, Debouncer,
};

use crate::quickjs_host::QuickJsHost;
use crate::transpile::bundle_script;
use crate::{BundleStyle, ScriptError, ScriptSource};

/// The scripts of a project folder. They load again after each change to a script file.
pub(crate) struct WatchedScripts {
    entry_path: PathBuf,
    initial: bool,
    watch: Option<ScriptWatch>,
}

impl WatchedScripts {
    pub(crate) const RELOADS: bool = true;

    pub(crate) fn new(source: ScriptSource) -> Self {
        let ScriptSource::Watched(entry_path) = source;
        let watch = match ScriptWatch::new(&entry_path) {
            Ok(watch) => Some(watch),
            Err(error) => {
                tracing::warn!(%error, path = %entry_path.display(), "Could not watch scripts");
                None
            }
        };
        Self {
            entry_path,
            initial: true,
            watch,
        }
    }

    /// Gives a host with the scripts when they changed since the last call. After a failed
    /// load, it waits for the next change.
    pub(crate) fn new_host(&mut self) -> Option<Result<QuickJsHost, ScriptError>> {
        if !std::mem::take(&mut self.initial) && !self.watch.as_mut()?.changed() {
            return None;
        }
        match self.entry_path.try_exists() {
            Ok(false) => return None,
            Err(error) => {
                return Some(Err(ScriptError::Transpile(format!(
                    "cannot check {}: {error}",
                    self.entry_path.display()
                ))))
            }
            Ok(true) => {}
        }
        let host = bundle_script(&self.entry_path, BundleStyle::Readable)
            .and_then(|js| QuickJsHost::new(&js));
        if host.is_ok() {
            tracing::info!(path = %self.entry_path.display(), "Loaded the scripts");
        }
        Some(host)
    }
}

struct ScriptWatch {
    _debouncer: Debouncer<RecommendedWatcher>,
    entry: PathBuf,
    linked_target: Option<PathBuf>,
    events: Receiver<DebounceEventResult>,
}

impl ScriptWatch {
    fn new(entry: &Path) -> notify::Result<Self> {
        Self::watch(std::path::absolute(entry)?)
    }

    fn watch(entry: PathBuf) -> notify::Result<Self> {
        let folder = entry.parent().unwrap_or(&entry);
        let (tx, events) = mpsc::channel();
        let mut debouncer = notify_debouncer_mini::new_debouncer(Duration::from_millis(100), tx)?;
        let parent_watch = Self::watch_parent(&mut debouncer, folder);
        // A folder watch survives an editor's replacement of the entry file by rename.
        if folder.try_exists()? {
            debouncer
                .watcher()
                .watch(folder, RecursiveMode::Recursive)?;
            if let Err(error) = parent_watch {
                tracing::warn!(%error, "Could not watch for replacement of the scripts folder");
            }
        } else {
            parent_watch?;
        }
        let linked_target = match Self::watch_link(&mut debouncer, &entry) {
            Ok(target) => target,
            Err(error) => {
                tracing::warn!(%error, path = %entry.display(), "Could not watch the linked entry");
                None
            }
        };
        Ok(Self {
            linked_target,
            _debouncer: debouncer,
            entry,
            events,
        })
    }

    fn watch_link(
        debouncer: &mut Debouncer<RecommendedWatcher>,
        entry: &Path,
    ) -> notify::Result<Option<PathBuf>> {
        match entry.symlink_metadata() {
            Ok(info) if !info.is_symlink() => return Ok(None),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
            Ok(_) => {}
        }
        let root = entry.parent().unwrap_or(entry);
        let target = match entry.canonicalize() {
            Ok(path) => path,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let path = root.join(entry.read_link()?);
                Self::resolve_missing_target(&path)?
            }
            Err(error) => return Err(error.into()),
        };
        if !target.starts_with(root) {
            Self::watch_parent(debouncer, &target)?;
        }
        Ok(Some(target))
    }

    fn resolve_missing_target(path: &Path) -> std::io::Result<PathBuf> {
        // A relative link can leave the scripts folder before the missing part starts.
        for parent in path.ancestors().skip(1) {
            if parent.try_exists()? {
                let suffix = path.strip_prefix(parent).expect("an ancestor is a prefix");
                return Ok(parent.canonicalize()?.join(suffix));
            }
        }
        Err(std::io::ErrorKind::NotFound.into())
    }

    fn watch_parent(
        debouncer: &mut Debouncer<RecommendedWatcher>,
        folder: &Path,
    ) -> notify::Result<()> {
        // A project can start before its scripts folder exists.
        for parent in folder.ancestors().skip(1) {
            if parent.try_exists()? {
                return debouncer
                    .watcher()
                    .watch(parent, RecursiveMode::NonRecursive);
            }
        }
        Ok(())
    }

    fn changed(&mut self) -> bool {
        let folder = self.entry.parent().unwrap_or(&self.entry);
        let mut changed = false;
        let mut rewatch = false;
        for batch in self.events.try_iter() {
            match batch {
                Ok(DebouncedEventBatch::Events(events)) => {
                    for event in events {
                        if event.kind != DebouncedEventKind::Any {
                            continue;
                        }
                        // Replacing the entry can also change the target of a link.
                        rewatch |= self.entry.starts_with(&event.path)
                            || self
                                .linked_target
                                .as_ref()
                                .is_some_and(|target| target.starts_with(&event.path));
                        changed |= event.path.starts_with(folder)
                            && event.path.extension().is_some_and(|ext| {
                                ext.eq_ignore_ascii_case("ts") || ext.eq_ignore_ascii_case("js")
                            });
                    }
                }
                Ok(DebouncedEventBatch::Rescan) => rewatch = true,
                Ok(_) => {}
                Err(error) => tracing::warn!(%error, "Could not watch scripts"),
            }
        }
        if rewatch {
            match Self::watch(self.entry.clone()) {
                Ok(watch) => *self = watch,
                Err(error) => tracing::warn!(%error, "Could not restore the script watch"),
            }
        }
        changed || rewatch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::SCRIPT_PROTOCOL_VERSION;
    use std::fs;
    use std::time::Instant;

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

    fn save_entry(entry: &Path, value: &str) {
        fs::write(
            entry,
            format!(
                "globalThis.__phiProtocolVersion = {SCRIPT_PROTOCOL_VERSION}; globalThis.__phiStep = () => '{value}';"
            ),
        )
        .unwrap();
    }

    #[test]
    fn edits_to_the_configured_module_entry_reload_the_scripts() {
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path().join("entry.mjs");
        save_entry(&entry, "[]");
        let mut scripts = WatchedScripts::new(ScriptSource::Watched(entry.clone()));
        scripts.new_host().unwrap().unwrap();
        save_entry(&entry, "[ ]");
        next_load(&mut scripts).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn saving_the_target_of_a_linked_entry_reloads_the_scripts() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("scripts");
        let shared = dir.path().join("shared");
        fs::create_dir(&folder).unwrap();
        fs::create_dir(&shared).unwrap();
        let target = shared.join("main.ts");
        save_entry(&target, "[]");
        let entry = folder.join("index.ts");
        std::os::unix::fs::symlink("../shared/main.ts", &entry).unwrap();
        let mut scripts = WatchedScripts::new(ScriptSource::Watched(entry));
        scripts.new_host().unwrap().unwrap();
        save_entry(&target, "[ ]");
        next_load(&mut scripts).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_entry_loads_when_its_target_appears() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("scripts");
        fs::create_dir(&folder).unwrap();
        let shared = tempfile::tempdir().unwrap();
        let target = shared.path().join("main.ts");
        let entry = folder.join("index.ts");
        std::os::unix::fs::symlink(&target, &entry).unwrap();
        let mut scripts = WatchedScripts::new(ScriptSource::Watched(entry));
        assert!(scripts.new_host().is_none());
        save_entry(&target, "[]");
        next_load(&mut scripts).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_relative_link_loads_when_the_target_folder_appears() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("scripts");
        fs::create_dir(&folder).unwrap();
        let entry = folder.join("index.ts");
        std::os::unix::fs::symlink("../shared/src/main.ts", &entry).unwrap();
        let mut scripts = WatchedScripts::new(ScriptSource::Watched(entry));
        assert!(scripts.new_host().is_none());
        let shared = dir.path().join("shared/src");
        fs::create_dir_all(&shared).unwrap();
        save_entry(&shared.join("main.ts"), "[]");
        next_load(&mut scripts).unwrap();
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
    fn the_script_watch_survives_a_parent_without_read_permission() {
        use std::os::unix::fs::PermissionsExt;

        let parent = tempfile::tempdir().unwrap();
        let folder = parent.path().join("scripts");
        fs::create_dir(&folder).unwrap();
        let entry = folder.join("index.js");
        fs::set_permissions(parent.path(), fs::Permissions::from_mode(0o111)).unwrap();
        let watch = ScriptWatch::new(&entry);
        fs::set_permissions(parent.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let mut watch = watch.unwrap();
        fs::write(entry, "export const value = 1;").unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !watch.changed() {
            assert!(
                Instant::now() < deadline,
                "no event from the scripts folder"
            );
            std::thread::yield_now();
        }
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

    #[test]
    fn a_project_without_scripts_loads_its_first_script_when_the_folder_appears() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("scripts");
        let entry = folder.join("index.js");
        let mut scripts = WatchedScripts::new(ScriptSource::Watched(entry.clone()));
        assert!(scripts.new_host().is_none());
        fs::create_dir(folder).unwrap();
        save_entry(&entry, "[]");
        next_load(&mut scripts).unwrap();
    }
}
