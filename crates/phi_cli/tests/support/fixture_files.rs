use std::fs;
use std::path::{Path, PathBuf};

pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Removes a folder of an earlier test run, if there is one.
pub fn remove_old(folder: &Path) {
    match fs::remove_dir_all(folder) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            panic!("cannot remove {}: {err}", folder.display())
        }
        _ => {}
    }
}

/// The paths of all the files in a folder, relative to it, with `/` between the parts.
pub fn files_in(folder: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(current) = folders.pop() {
        for entry in fs::read_dir(&current).expect("a readable folder") {
            let path = entry.expect("a folder entry").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let relative = path.strip_prefix(folder).expect("a path in the folder");
                files.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    files.sort();
    files
}

/// Copies the files of a fixture project to a new folder.
pub fn copy_fixture(name: &str, project: &Path) {
    let source = fixture(name);
    for file in files_in(&source) {
        let target = project.join(&file);
        fs::create_dir_all(target.parent().expect("a folder")).expect("the project folder");
        fs::copy(source.join(&file), &target).expect("a copy of the fixture file");
    }
}
