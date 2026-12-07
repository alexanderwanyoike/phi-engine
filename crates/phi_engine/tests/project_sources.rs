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

#[test]
fn a_desktop_project_loads_prefabs_from_subfolders_by_project_path() {
    let manifest = format!("{MANIFEST}scripts_entry = 'scripts/index.js'\n");
    let project = project("prefab-subfolders", &manifest, &["scenes/main.scn"]);
    fs::create_dir_all(project.join("scripts")).unwrap();
    fs::write(project.join("scripts/index.js"), "").unwrap();
    fs::create_dir_all(project.join("prefabs/rooms")).unwrap();
    fs::write(
        project.join("prefabs/rooms/entrance.pfb"),
        r#"{"version":4,"root":{"name":"Entrance","children":[{"name":"Door"}]}}"#,
    )
    .unwrap();
    fs::write(project.join("prefabs/notes.txt"), "notes").unwrap();
    fs::write(project.join("outside.pfb"), "this file is outside prefabs").unwrap();

    let sources = ProjectSources::read(&project).unwrap();
    assert_eq!(
        sources
            .prefabs
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["prefabs/rooms/entrance.pfb"],
    );
    let app = phi_engine::LoadedProject::load(&project)
        .unwrap()
        .build_app(true)
        .unwrap();
    let library = app
        .world
        .get_resource::<phi_scene::PrefabLibrary>()
        .expect("the project puts its prefabs in the world");
    let prefab = library.get("prefabs/rooms/entrance.pfb").unwrap();
    assert_eq!(prefab.root.children[0].name.as_deref(), Some("Door"));
}

#[test]
fn a_project_without_a_prefabs_folder_has_an_empty_library() {
    let manifest = format!("{MANIFEST}scripts_entry = 'scripts/index.js'\n");
    let project = project("no-prefab-folder", &manifest, &["scenes/main.scn"]);
    assert!(ProjectSources::read(&project).unwrap().prefabs.is_empty());

    let app = phi_engine::LoadedProject::load(&project)
        .unwrap()
        .build_app(true)
        .unwrap();
    let library = app
        .world
        .get_resource::<phi_scene::PrefabLibrary>()
        .unwrap();
    let error = library.get("prefabs/missing.pfb").unwrap_err();
    assert!(
        matches!(error, phi_scene::PrefabLibraryError::Missing(path) if path == "prefabs/missing.pfb")
    );
}

#[test]
fn a_bad_prefab_names_its_file_when_the_project_loads() {
    let manifest = format!("{MANIFEST}scripts_entry = 'scripts/index.js'\n");
    let project = project("invalid-prefab", &manifest, &["scenes/main.scn"]);
    fs::create_dir(project.join("prefabs")).unwrap();
    fs::write(
        project.join("prefabs/bad.pfb"),
        r#"{"version":4,"root":{"children":[{"prefab":"prefabs/other.pfb"}]}}"#,
    )
    .unwrap();

    let error = phi_engine::LoadedProject::load(&project)
        .expect_err("a reference inside a prefab stops startup")
        .to_string();
    assert!(error.contains("prefabs/bad.pfb"), "{error}");
    assert!(
        error.contains("Prefabs inside prefabs are not in this version"),
        "{error}"
    );
}
