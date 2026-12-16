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
    use crate::ScriptChanges;
    use phi_core::World;
    use std::fs;
    use std::path::Path;

    fn save(file: &Path, body: &str) {
        fs::write(
            file,
            format!(
                "{body}\nglobalThis.__phiProtocolVersion = {SCRIPT_PROTOCOL_VERSION}; globalThis.__phiStep = () => '[]';"
            ),
        )
        .unwrap();
    }

    fn record(world: &mut World) {
        world.resource_or_default::<ScriptChanges>().record();
    }

    fn start(entry: &Path, world: &World) -> WatchedScripts {
        let mut scripts = WatchedScripts::new(ScriptSource::Watched(entry.to_path_buf()));
        scripts.new_host(world).expect("a first load").unwrap();
        scripts
    }

    #[test]
    fn a_save_without_a_recorded_change_does_not_load_the_scripts_again() {
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path().join("index.js");
        save(&entry, "");
        let world = World::new();
        let mut scripts = start(&entry, &world);
        save(&entry, "globalThis.__value = 2;");
        assert!(scripts.new_host(&world).is_none());
    }

    #[test]
    fn a_recorded_change_loads_the_scripts_once() {
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path().join("index.js");
        save(&entry, "");
        let mut world = World::new();
        let mut scripts = start(&entry, &world);
        record(&mut world);
        scripts.new_host(&world).expect("a load").unwrap();
        assert!(scripts.new_host(&world).is_none());
    }

    #[test]
    fn a_failed_bundle_waits_for_the_next_recorded_change() {
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path().join("index.ts");
        let module = dir.path().join("value.ts");
        fs::write(&module, "export const value = 1;").unwrap();
        save(
            &entry,
            "import { value } from './value'; globalThis.__value = value;",
        );
        let mut world = World::new();
        let mut scripts = start(&entry, &world);
        fs::write(&module, "export const value = ;").unwrap();
        record(&mut world);
        assert!(matches!(
            scripts.new_host(&world),
            Some(Err(ScriptError::Transpile(_)))
        ));
        assert!(scripts.new_host(&world).is_none());
        fs::write(&module, "export const value = 2;").unwrap();
        record(&mut world);
        scripts.new_host(&world).expect("a load").unwrap();
    }

    #[test]
    fn a_missing_entry_loads_after_the_recorded_change_that_adds_it() {
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path().join("index.js");
        let mut world = World::new();
        let mut scripts = WatchedScripts::new(ScriptSource::Watched(entry.clone()));
        assert!(scripts.new_host(&world).is_none());
        save(&entry, "");
        assert!(scripts.new_host(&world).is_none());
        record(&mut world);
        scripts.new_host(&world).expect("a load").unwrap();
    }
}
