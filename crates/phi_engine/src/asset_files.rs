use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use phi_asset::ProjectPath;

use crate::ProjectError;

pub(crate) type AssetInventory = BTreeMap<ProjectPath, ProjectPath>;

struct Folder {
    path: String,
    ancestors: Vec<PathBuf>,
}

fn io_error(path: &Path) -> impl FnOnce(io::Error) -> ProjectError {
    let path = path.to_path_buf();
    move |source| ProjectError::Io { path, source }
}

fn is_visible(path: &Path) -> bool {
    path.components()
        .all(|part| !part.as_os_str().to_string_lossy().starts_with('.'))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Visibility {
    Visible,
    All,
}

pub(crate) fn visible_asset_paths(inventory: &AssetInventory) -> BTreeSet<String> {
    inventory
        .iter()
        .filter(|(path, target)| is_visible(path.as_path()) && is_visible(target.as_path()))
        .map(|(path, _)| path.as_str().to_owned())
        .collect()
}

pub(crate) fn read_asset_paths(project_dir: &Path) -> Result<BTreeSet<String>, ProjectError> {
    scan_assets(project_dir, Visibility::Visible).map(|paths| visible_asset_paths(&paths))
}

pub(crate) fn read_asset_inventory(project_dir: &Path) -> Result<AssetInventory, ProjectError> {
    scan_assets(project_dir, Visibility::All)
}

fn scan_assets(project_dir: &Path, visibility: Visibility) -> Result<AssetInventory, ProjectError> {
    let mut paths = AssetInventory::new();
    let root = project_dir.join("assets");
    match fs::symlink_metadata(&root) {
        Ok(metadata) if metadata.file_type().is_symlink() => return Ok(paths),
        Ok(_) => {}
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(paths),
        Err(source) => return Err(io_error(&root)(source)),
    }
    let canonical_root = root.canonicalize().map_err(io_error(&root))?;
    let mut folders = vec![Folder {
        path: "assets".to_owned(),
        ancestors: vec![canonical_root.clone()],
    }];
    while let Some(folder) = folders.pop() {
        let directory = project_dir.join(&folder.path);
        for entry in fs::read_dir(&directory).map_err(io_error(&directory))? {
            let entry = entry.map_err(io_error(&directory))?;
            let file = entry.path();
            let name = entry.file_name();
            if visibility == Visibility::Visible && name.to_string_lossy().starts_with('.') {
                continue;
            }
            let name = name.into_string().map_err(|_| {
                io_error(&file)(io::Error::new(
                    ErrorKind::InvalidData,
                    "asset name is not UTF-8",
                ))
            })?;
            let path = format!("{}/{name}", folder.path);
            let mut kind = entry.file_type().map_err(io_error(&file))?;
            let target = if kind.is_symlink() {
                let target = match file.canonicalize() {
                    Ok(target) => target,
                    Err(error) if error.kind() == ErrorKind::NotFound => continue,
                    Err(error) => return Err(io_error(&file)(error)),
                };
                let Ok(relative) = target.strip_prefix(&canonical_root) else {
                    continue;
                };
                if visibility == Visibility::Visible && !is_visible(relative) {
                    continue;
                }
                kind = fs::metadata(&target)
                    .map_err(io_error(&target))?
                    .file_type();
                target
            } else {
                folder
                    .ancestors
                    .last()
                    .expect("the folder has its canonical path")
                    .join(&name)
            };
            if kind.is_dir() && !folder.ancestors.contains(&target) {
                let mut ancestors = folder.ancestors.clone();
                ancestors.push(target);
                folders.push(Folder { path, ancestors });
            } else if kind.is_file() {
                let relative = target.strip_prefix(&canonical_root).map_err(|_| {
                    io_error(&file)(io::Error::new(
                        ErrorKind::PermissionDenied,
                        "asset is outside assets",
                    ))
                })?;
                let target = Path::new("assets").join(relative);
                paths.insert(
                    project_path(Path::new(&path), &file)?,
                    project_path(&target, &file)?,
                );
            }
        }
    }
    Ok(paths)
}

fn project_path(path: &Path, file: &Path) -> Result<ProjectPath, ProjectError> {
    let text = path.to_str().ok_or_else(|| {
        io_error(file)(io::Error::new(
            ErrorKind::InvalidData,
            "asset name is not UTF-8",
        ))
    })?;
    ProjectPath::new(text)
        .map_err(|source| io_error(file)(io::Error::new(ErrorKind::InvalidData, source)))
}

pub(crate) fn expand_asset_changes(
    previous: &AssetInventory,
    current: &AssetInventory,
    changes: &BTreeSet<ProjectPath>,
) -> BTreeSet<ProjectPath> {
    let mut reload = changes.clone();
    if changes.is_empty() {
        return reload;
    }
    let mut targets = changes.clone();
    targets.extend(
        current
            .iter()
            .filter(|(path, target)| {
                previous.get(*path) == Some(*target)
                    && changes
                        .iter()
                        .any(|change| path.as_path().starts_with(change.as_path()))
            })
            .map(|(_, target)| target.clone()),
    );
    // The watcher can report a file save through an alias to its directory.
    reload.extend(targets.iter().cloned());
    for (inventory, other) in [(previous, current), (current, previous)] {
        reload.extend(
            inventory
                .iter()
                .filter(|(path, target)| {
                    other.get(*path) != Some(*target)
                        || targets
                            .iter()
                            .any(|change| target.as_path().starts_with(change.as_path()))
                })
                .map(|(path, _)| path.clone()),
        );
    }
    reload
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_an_alias_does_not_reload_its_targets_or_other_aliases() {
        let path = |name: &str| ProjectPath::new(name).unwrap();
        let alias = path("assets/alias.png");
        let first = path("assets/first.png");
        let second = path("assets/second.png");
        let sibling = path("assets/sibling.png");
        let previous = AssetInventory::from([
            (alias.clone(), first.clone()),
            (first.clone(), first.clone()),
            (second.clone(), second.clone()),
            (sibling.clone(), first.clone()),
        ]);
        let mut current = previous.clone();
        current.insert(alias.clone(), second);
        let changes = BTreeSet::from([alias.clone()]);
        assert_eq!(expand_asset_changes(&previous, &current, &changes), changes);
        current.remove(&alias);
        assert_eq!(expand_asset_changes(&previous, &current, &changes), changes);
    }
}
