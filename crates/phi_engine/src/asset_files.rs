use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use crate::ProjectError;

pub(crate) fn read_asset_paths(project_dir: &Path) -> Result<BTreeSet<String>, ProjectError> {
    let io_error = |path: &Path| {
        let path = path.to_path_buf();
        move |source| ProjectError::Io { path, source }
    };
    let mut paths = BTreeSet::new();
    let root = project_dir.join("assets");
    match fs::symlink_metadata(&root) {
        Ok(metadata) if metadata.file_type().is_symlink() => return Ok(paths),
        Ok(_) => {}
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(paths),
        Err(source) => return Err(io_error(&root)(source)),
    }
    let mut folders = vec!["assets".to_owned()];
    while let Some(folder) = folders.pop() {
        let directory = project_dir.join(&folder);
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
            let path = format!("{folder}/{name}");
            let kind = entry.file_type().map_err(io_error(&file))?;
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() {
                paths.insert(path);
            }
        }
    }
    Ok(paths)
}
