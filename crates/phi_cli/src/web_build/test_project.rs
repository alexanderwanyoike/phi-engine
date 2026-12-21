use std::fs;
use std::path::{Path, PathBuf};

use phi_engine::ProjectSources;

/// A new empty folder for one test.
pub fn folder(test: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("phi-web-build-{test}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

/// A project with one scene, the fonts of `[ui] fonts`, and each file of `files` (a path and
/// its text).
pub fn project(folder: &Path, fonts: &[&str], files: &[(&str, &str)]) -> ProjectSources {
    let list: Vec<String> = fonts.iter().map(|font| format!("'{font}'")).collect();
    fs::create_dir_all(folder.join("scenes")).unwrap();
    fs::write(
        folder.join("phi.toml"),
        format!(
            "[project]\nname = 'Fonts'\nentry_scene = 'scenes/main.scn'\n[ui]\nfonts = [{}]\n",
            list.join(", ")
        ),
    )
    .unwrap();
    fs::write(folder.join("scenes/main.scn"), "{}").unwrap();
    for (path, text) in files {
        let file = folder.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    ProjectSources::read(folder).unwrap()
}
