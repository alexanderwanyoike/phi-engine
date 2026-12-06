//! Reads the project files of a folder, as `phi run` and `phi build --web` do.

use std::fs;
use std::path::{Path, PathBuf};

use phi_engine::ProjectSources;

const SCENE: &str = r#"{"version":3}"#;

fn project(name: &str, scene_files: &[&str]) -> PathBuf {
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if project.exists() {
        fs::remove_dir_all(&project).unwrap();
    }
    fs::create_dir_all(project.join("scenes")).unwrap();
    fs::write(project.join("phi.toml"), "[project]\nname = 'Scenes'\n").unwrap();
    for file in scene_files {
        fs::write(project.join(file), SCENE).unwrap();
    }
    project
}

#[test]
fn a_scene_file_with_the_old_extension_must_get_the_new_name() {
    let project = project(
        "old-scene-extension",
        &["scenes/main.scn", "scenes/title.scene.json"],
    );

    let error = ProjectSources::read(&project)
        .expect_err("Phi does not read the old extension")
        .to_string();

    assert!(error.contains("scenes/title.scene.json"), "{error}");
    assert!(error.contains("Rename it to scenes/title.scn"), "{error}");
}
