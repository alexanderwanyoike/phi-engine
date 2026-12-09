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

pub(crate) fn read_asset_bytes(project_dir: &Path, path: &str) -> Result<Vec<u8>, ProjectError> {
    let root = project_dir.join("assets");
    let canonical_root = root.canonicalize().map_err(io_error(&root))?;
    let canonical_project = project_dir.canonicalize().map_err(io_error(project_dir))?;
    if canonical_root != canonical_project.join("assets") {
        return Err(io_error(&root)(io::Error::new(
            ErrorKind::PermissionDenied,
            "assets must be a project directory",
        )));
    }
    let file = project_dir.join(path);
    let target = file.canonicalize().map_err(io_error(&file))?;
    if !visible_target(&canonical_root, &target) {
        return Err(io_error(&file)(io::Error::new(
            ErrorKind::PermissionDenied,
            "asset is outside the visible asset folder",
        )));
    }
    fs::read(&target).map_err(io_error(&file))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn includes_only_links_that_resolve_inside_the_visible_asset_tree() {
        let folder = std::env::temp_dir().join(format!("phi-assets-links-{}", std::process::id()));
        let assets = folder.join("assets");
        fs::create_dir_all(assets.join("models")).unwrap();
        fs::create_dir_all(assets.join(".hidden")).unwrap();
        fs::write(assets.join("models/test.bin"), b"path").unwrap();
        fs::write(assets.join(".hidden/private.bin"), b"private").unwrap();
        fs::write(folder.join("outside.bin"), b"outside").unwrap();
        symlink("models/test.bin", assets.join("file.bin")).unwrap();
        symlink("models", assets.join("alias")).unwrap();
        symlink("..", assets.join("models/cycle")).unwrap();
        symlink("../outside.bin", assets.join("outside.bin")).unwrap();
        symlink(".hidden/private.bin", assets.join("private.bin")).unwrap();
        let paths = read_asset_paths(&folder).unwrap();
        assert_eq!(
            read_asset_bytes(&folder, "assets/alias/test.bin").unwrap(),
            b"path"
        );
        let error = read_asset_bytes(&folder, "assets/outside.bin").unwrap_err();
        assert!(
            matches!(error, ProjectError::Io { source, .. } if source.kind() == ErrorKind::PermissionDenied)
        );
        fs::rename(&assets, folder.join("moved")).unwrap();
        symlink("moved", &assets).unwrap();
        assert!(read_asset_bytes(&folder, "assets/file.bin").is_err());

        fs::remove_dir_all(folder).unwrap();
        assert_eq!(
            paths,
            BTreeSet::from([
                "assets/alias/test.bin".to_owned(),
                "assets/file.bin".to_owned(),
                "assets/models/test.bin".to_owned(),
            ])
        );
    }
}
