use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::project::ProjectError;

pub(crate) fn read_prefab_files(
    project_dir: &Path,
) -> Result<BTreeMap<String, String>, ProjectError> {
    let io_error = |path: &Path| {
        let path = path.to_path_buf();
        move |source| ProjectError::Io { path, source }
    };
    let mut prefabs = BTreeMap::new();
    let root = project_dir.join("prefabs");
    match fs::symlink_metadata(&root) {
        Ok(metadata) if metadata.file_type().is_symlink() => return Ok(prefabs),
        Ok(_) => {}
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(prefabs),
        Err(source) => return Err(io_error(&root)(source)),
    }
    let mut folders = vec![String::from("prefabs")];
    while let Some(folder) = folders.pop() {
        let folder_path = project_dir.join(&folder);
        let entries = fs::read_dir(&folder_path).map_err(io_error(&folder_path))?;
        for entry in entries {
            let entry = entry.map_err(io_error(&folder_path))?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let path = entry.path();
            let kind = entry.file_type().map_err(io_error(&path))?;
            if kind.is_dir() {
                folders.push(format!("{folder}/{name}"));
            } else if kind.is_file() && path.extension().is_some_and(|ext| ext == "pfb") {
                let text = fs::read_to_string(&path).map_err(io_error(&path))?;
                prefabs.insert(format!("{folder}/{name}"), text);
            }
        }
    }
    Ok(prefabs)
}
