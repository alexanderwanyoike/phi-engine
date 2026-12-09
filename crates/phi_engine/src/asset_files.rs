use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use crate::ProjectError;

struct Folder {
    path: String,
    ancestors: Vec<PathBuf>,
}

fn io_error(path: &Path) -> impl FnOnce(io::Error) -> ProjectError {
    let path = path.to_path_buf();
    move |source| ProjectError::Io { path, source }
}

fn visible_target(root: &Path, target: &Path) -> bool {
    target.strip_prefix(root).is_ok_and(|relative| {
        relative
            .components()
            .all(|part| !part.as_os_str().to_string_lossy().starts_with('.'))
    })
}

pub(crate) fn read_asset_paths(project_dir: &Path) -> Result<BTreeSet<String>, ProjectError> {
    let mut paths = BTreeSet::new();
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
            if name.to_string_lossy().starts_with('.') {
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
                if !visible_target(&canonical_root, &target) {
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
                paths.insert(path);
            }
        }
    }
    Ok(paths)
}
