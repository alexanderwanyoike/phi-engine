//! Reads the project files of a folder, as `phi run` and `phi build --web` do.

use std::fs;
use std::path::{Path, PathBuf};

use phi_engine::ProjectSources;

const SCENE: &str = r#"{"version":3}"#;

const MANIFEST: &str = "[project]\nname = 'Scenes'\n";

fn project(name: &str, manifest: &str, scene_files: &[&str]) -> PathBuf {
    let project = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if project.exists() {
        fs::remove_dir_all(&project).unwrap();
    }
    fs::create_dir_all(project.join("scenes")).unwrap();
    fs::write(project.join("phi.toml"), manifest).unwrap();
    for file in scene_files {
        fs::write(project.join(file), SCENE).unwrap();
    }
    project
}

#[test]
fn a_scene_file_with_the_old_extension_must_get_the_new_name() {
    let project = project(
        "old-scene-extension",
        MANIFEST,
        &["scenes/main.scn", "scenes/title.scene.json"],
    );

    let error = ProjectSources::read(&project)
        .expect_err("Phi does not read the old extension")
        .to_string();

    assert!(error.contains("scenes/title.scene.json"), "{error}");
    assert!(error.contains("Rename it to scenes/title.scn"), "{error}");
}

#[test]
fn an_entry_scene_with_the_old_extension_must_get_the_new_name() {
    let manifest = format!("{MANIFEST}entry_scene = 'scenes/main.scene.json'\n");
    let project = project("old-entry-scene-extension", &manifest, &["scenes/main.scn"]);

    let error = ProjectSources::read(&project)
        .expect_err("Phi does not read the old extension")
        .to_string();

    assert!(error.contains("scenes/main.scene.json"), "{error}");
    assert!(error.contains("Rename it to scenes/main.scn"), "{error}");
}

#[test]
fn an_entry_scene_that_is_not_a_scn_file_is_an_error() {
    let manifest = format!("{MANIFEST}entry_scene = 'scenes/main.json'\n");
    let project = project("entry-scene-not-scn", &manifest, &["scenes/main.scn"]);

    let error = ProjectSources::read(&project)
        .expect_err("the entry scene must be a .scn file")
        .to_string();

    assert_eq!(
        error,
        "the entry scene in phi.toml is not valid: 'scenes/main.json' is not a scene file. The \
         name of a scene file ends in .scn"
    );
}
