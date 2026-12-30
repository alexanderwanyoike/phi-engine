use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use notify_debouncer_mini::notify::{self, ErrorKind, RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{
    DebounceEventResult, DebouncedEventBatch, DebouncedEventKind, Debouncer,
};
use phi_core::World;
use phi_script::{ScriptChanges, SoundPaths};

use crate::asset_files::{
    expand_asset_changes, read_asset_inventory, read_asset_paths, visible_asset_paths,
    AssetInventory,
};
use crate::model_reload_notices::ModelReloadNotices;
use crate::names_file::{report_names_file_update, write_watched_names};
use crate::project::{ProjectError, MANIFEST_FILE};
use crate::project_sources::ProjectSources;
use crate::rig_files::reload_saved_rigs;
use crate::scene_files::scene_folder;
use crate::script_watch::ScriptWatch;
use crate::NamesFileState;
use phi_asset::{AssetServer, ProjectPath};

const SAVE_DELAY: Duration = Duration::from_millis(100);

pub(crate) struct ProjectWatch {
    project_dir: PathBuf,
    manifest_path: PathBuf,
    scene_dir: PathBuf,
    asset_dir: PathBuf,
    prefab_dir: PathBuf,
    scripts: ScriptWatch,
    folder_watches: Vec<PathBuf>,
    debouncer: Debouncer<RecommendedWatcher>,
    events: Receiver<DebounceEventResult>,
    last_error: Option<String>,
    model_notices: ModelReloadNotices,
    assets: AssetInventory,
}

impl ProjectWatch {
    pub(crate) fn new(
        project_dir: &Path,
        entry_scene: &str,
        scripts_entry: &str,
        last_error: Option<String>,
        world: &mut World,
    ) -> notify::Result<Self> {
        let project_dir = project_dir.canonicalize()?;
        let (sender, events) = mpsc::channel();
        let mut debouncer = notify_debouncer_mini::new_debouncer(SAVE_DELAY, sender)?;
        // An editor can replace phi.toml with a rename. A watch on the file can then end.
        debouncer
            .watcher()
            .watch(&project_dir, RecursiveMode::NonRecursive)?;
        let mut watch = Self {
            manifest_path: project_dir.join(MANIFEST_FILE),
            scene_dir: project_dir.join(scene_folder(entry_scene)),
            asset_dir: project_dir.join("assets"),
            prefab_dir: project_dir.join("prefabs"),
            scripts: ScriptWatch::new(&project_dir, scripts_entry),
            project_dir,
            folder_watches: Vec::new(),
            debouncer,
            events,
            last_error,
            model_notices: ModelReloadNotices::default(),
            assets: AssetInventory::new(),
        };
        watch.watch_dirs();
        // A save after project load can precede the first watch event.
        watch.refresh(world);
        Ok(watch)
    }

    pub(crate) fn check(&mut self, world: &mut World) {
        let mut refresh = false;
        let mut rewatch = false;
        let mut scripts_changed = false;
        let mut scripts_moved = false;
        let mut asset_changes = BTreeSet::new();
        let mut saved_files = BTreeSet::new();
        for batch in self.events.try_iter() {
            match batch {
                Ok(DebouncedEventBatch::Events(events)) => {
                    for event in events {
                        if event.kind != DebouncedEventKind::Any {
                            continue;
                        }
                        let path = event.path.as_path();
                        if path.starts_with(&self.asset_dir) {
                            if let Some(file) = self.project_path(path) {
                                asset_changes.insert(file);
                            }
                        }
                        let is_scene =
                            path.parent() == Some(self.scene_dir.as_path()) && is_scene_path(path);
                        if is_scene || path.starts_with(&self.prefab_dir) {
                            saved_files.extend(self.project_path(path));
                        }
                        scripts_changed |= self.scripts.changes_scripts(path);
                        scripts_moved |= self.scripts.moves_folders(path);
                        rewatch |= path == self.asset_dir
                            || path == self.prefab_dir
                            || (path != self.project_dir && self.scene_dir.starts_with(path));
                        refresh |= path == self.manifest_path
                            || path.starts_with(&self.asset_dir)
                            || path.starts_with(&self.prefab_dir)
                            || is_scene;
                    }
                }
                Ok(DebouncedEventBatch::Rescan) => {
                    rewatch = true;
                    scripts_changed = true;
                    asset_changes.insert(
                        ProjectPath::new("assets").expect("the asset folder is a project path"),
                    );
                }
                Ok(_) => {}
                Err(error) => tracing::warn!(%error, "Could not watch project files"),
            }
        }
        if rewatch || scripts_moved {
            self.watch_dirs();
        }
        // A new watch can miss a script that was saved before it started.
        if scripts_changed || scripts_moved {
            world.resource_or_default::<ScriptChanges>().record();
        }
        let previous = if refresh || rewatch {
            self.refresh(world)
        } else {
            None
        };
        for file in &saved_files {
            reload_saved_rigs(world, &self.project_dir, file);
        }
        // The previous inventory supplies aliases of deleted targets and changed links.
        let reload = expand_asset_changes(
            previous.as_ref().unwrap_or(&self.assets),
            &self.assets,
            &asset_changes,
        );
        if let Some(server) = world.get_resource_mut::<AssetServer>() {
            self.model_notices.report(server);
            if !reload.is_empty() {
                self.model_notices.track(server, &reload);
                server.reload_changed(&reload);
            }
        }
    }

    fn project_path(&self, path: &Path) -> Option<ProjectPath> {
        let relative = path.strip_prefix(&self.project_dir).ok()?.to_str()?;
        ProjectPath::new(relative).ok()
    }

    fn refresh(&mut self, world: &mut World) -> Option<AssetInventory> {
        let (previous, assets) = match read_asset_inventory(&self.project_dir) {
            Ok(assets) => {
                let visible = visible_asset_paths(&assets);
                (
                    Some(std::mem::replace(&mut self.assets, assets)),
                    Ok(visible),
                )
            }
            Err(error) => {
                tracing::warn!(%error, "Could not read the project asset inventory");
                (None, read_asset_paths(&self.project_dir))
            }
        };
        let result = assets.and_then(|assets| {
            world
                .resource_or_default::<SoundPaths>()
                .replace(assets.iter().cloned());
            self.refresh_names(assets)
        });
        report_names_file_update(&self.project_dir, result, &mut self.last_error);
        previous
    }

    fn refresh_names(&mut self, assets: BTreeSet<String>) -> Result<NamesFileState, ProjectError> {
        let (_, manifest) = ProjectSources::read_manifest(&self.project_dir)?;
        let scene_dir = self
            .project_dir
            .join(scene_folder(&manifest.project.entry_scene));
        if scene_dir != self.scene_dir {
            self.scene_dir = scene_dir;
            self.watch_dirs();
        }
        write_watched_names(&self.project_dir, &manifest, assets)
    }

    fn watch_dirs(&mut self) {
        let watcher = self.debouncer.watcher();
        for path in self.folder_watches.drain(..).rev() {
            if let Err(error) = watcher.unwatch(&path) {
                if !matches!(error.kind, ErrorKind::WatchNotFound) {
                    tracing::warn!(%error, folder = %path.display(), "Could not stop the folder watch");
                }
            }
        }

        let mut recursive_watches = Vec::new();
        for folder in [&self.asset_dir, &self.prefab_dir] {
            match folder.symlink_metadata() {
                Ok(metadata) if metadata.is_dir() => {
                    match watcher.watch(folder, RecursiveMode::Recursive) {
                        Ok(()) => {
                            self.folder_watches.push(folder.clone());
                            recursive_watches.push(folder.clone());
                        }
                        Err(error) => {
                            tracing::warn!(%error, folder = %folder.display(), "Could not watch the project folder");
                        }
                    }
                }
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    tracing::warn!(%error, folder = %folder.display(), "Could not read the project folder");
                }
            }
        }

        for (folder, mode) in self.scripts.update_folders() {
            // Notify keeps one watch for each path, so a second watch would replace the first.
            if folder == self.project_dir
                || self.folder_watches.contains(&folder)
                || recursive_watches
                    .iter()
                    .any(|watched| folder.starts_with(watched))
            {
                continue;
            }
            match watcher.watch(&folder, mode) {
                Ok(()) => {
                    if mode == RecursiveMode::Recursive {
                        recursive_watches.push(folder.clone());
                    }
                    self.folder_watches.push(folder);
                }
                Err(error) => {
                    tracing::warn!(%error, folder = %folder.display(), "Could not watch the scripts folder");
                }
            }
        }

        // Watch each parent so that a replaced or newly created scene folder can be found.
        let mut ancestors: Vec<_> = self
            .scene_dir
            .ancestors()
            .take_while(|path| *path != self.project_dir && path.starts_with(&self.project_dir))
            .collect();
        ancestors.reverse();
        for path in ancestors {
            if recursive_watches
                .iter()
                .any(|folder| path.starts_with(folder))
            {
                break;
            }
            if !path.is_dir() {
                break;
            }
            if self
                .folder_watches
                .iter()
                .any(|folder| folder.as_path() == path)
            {
                continue;
            }
            match watcher.watch(path, RecursiveMode::NonRecursive) {
                Ok(()) => self.folder_watches.push(path.to_path_buf()),
                Err(error) => {
                    tracing::warn!(%error, folder = %path.display(), "Could not watch the scene folder");
                    break;
                }
            }
        }
    }
}

fn is_scene_path(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    !matches!(
        phi_scene::check_scene_file(name),
        Err(phi_scene::SceneFileError::NotAScene(_))
    )
}
