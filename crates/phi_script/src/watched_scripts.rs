use std::path::PathBuf;

use phi_core::World;

use crate::quickjs_host::QuickJsHost;
use crate::transpile::bundle_script;
use crate::{BundleStyle, ScriptChanges, ScriptError, ScriptSource};

/// The scripts of a project folder. They load again after each recorded change.
pub(crate) struct WatchedScripts {
    entry_path: PathBuf,
    loaded_revision: Option<u64>,
}

impl WatchedScripts {
    pub(crate) const RELOADS: bool = true;

    pub(crate) fn new(source: ScriptSource) -> Self {
        let ScriptSource::Watched(entry_path) = source;
        Self {
            entry_path,
            loaded_revision: None,
        }
    }

    /// Gives a host with the scripts on the first call, and after each new record in
    /// `ScriptChanges`. After a failed load, it waits for the next record.
    pub(crate) fn new_host(&mut self, world: &World) -> Option<Result<QuickJsHost, ScriptError>> {
        let revision = world
            .get_resource::<ScriptChanges>()
            .map_or(0, |changes| changes.revision());
        if self.loaded_revision.replace(revision) == Some(revision) {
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
