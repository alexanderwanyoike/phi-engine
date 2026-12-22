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
    assert_eq!(
        prefab.root().as_entity().unwrap().children[0]
            .as_entity()
            .unwrap()
            .name
            .as_deref(),
        Some("Door")
    );
}

#[test]
fn a_desktop_project_starts_with_a_missing_game_material() {
    const MATERIAL: &str = "assets/materials/missing.mat";
    let manifest = format!("{MANIFEST}scripts_entry = 'scripts/index.js'\n");
    let project = project("missing-game-material", &manifest, &["scenes/main.scn"]);
    fs::create_dir_all(project.join("scripts")).unwrap();
    fs::write(project.join("scripts/index.js"), "").unwrap();
    let mut material = serde_json::to_value(phi_scene::MaterialFile::default()).unwrap();
    material["file"] = serde_json::json!(MATERIAL);
    fs::write(
        project.join("scenes/main.scn"),
        serde_json::json!({
            "version":20,
            "entities":[{"mesh3d":{"shape":"cube","material":material,"visible":true}}]
        })
        .to_string(),
    )
    .unwrap();

    let app = phi_engine::LoadedProject::load(&project)
        .unwrap()
        .build_app(true)
        .unwrap();
    let server = app.world.get_resource::<phi_asset::AssetServer>().unwrap();
    assert!(matches!(
        server.state(&phi_asset::AssetPath::new(MATERIAL).unwrap()),
        Some(phi_asset::LoadState::Failed(phi_asset::AssetError::Missing { path })) if path == MATERIAL
    ));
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

#[test]
fn a_scene_or_prefab_file_with_a_key_two_times_names_the_file_and_the_key() {
    let manifest = format!("{MANIFEST}scripts_entry = 'scripts/index.js'\n");
    let scene_project = project("duplicate-key-scene", &manifest, &[]);
    fs::write(
        scene_project.join("scenes/main.scn"),
        r#"{"version":23,"entities":[{"name":"a","name":"b"}]}"#,
    )
    .unwrap();
    let error = phi_engine::LoadedProject::load(&scene_project)
        .expect_err("a key two times stops startup")
        .to_string();
    assert!(error.contains("scenes/main.scn"), "{error}");
    assert!(
        error.contains("entities[0].name: the object has the key \"name\" two times"),
        "{error}"
    );

    let prefab_project = project("duplicate-key-prefab", &manifest, &["scenes/main.scn"]);
    fs::create_dir(prefab_project.join("prefabs")).unwrap();
    fs::write(
        prefab_project.join("prefabs/lamp.pfb"),
        r#"{"version":23,"root":{"name":"a","name":"b"}}"#,
    )
    .unwrap();
    let error = phi_engine::LoadedProject::load(&prefab_project)
        .expect_err("a key two times stops startup")
        .to_string();
    assert!(error.contains("prefabs/lamp.pfb"), "{error}");
    assert!(
        error.contains("root.name: the object has the key \"name\" two times"),
        "{error}"
    );
}

#[test]
fn the_names_read_the_prefab_files_for_their_markers() {
    let project = project("prefab-markers", MANIFEST, &["scenes/main.scn"]);
    fs::create_dir(project.join("prefabs")).unwrap();
    fs::write(project.join("prefabs/unreadable.pfb"), [0xff]).unwrap();

    let error = phi_engine::write_names_file(&project)
        .unwrap_err()
        .to_string();
    assert!(error.contains("prefabs/unreadable.pfb"), "{error}");
    assert!(!project.join("phi-names.d.ts").exists());
}

#[cfg(unix)]
#[test]
fn discovery_skips_a_symbolic_link_to_the_prefabs_folder() {
    use std::os::unix::fs::symlink;

    let game = project("prefab-link", MANIFEST, &["scenes/main.scn"]);
    let other = project("prefabs-outside-project", MANIFEST, &["scenes/main.scn"]);
    fs::write(other.join("outside.pfb"), r#"{"version":4,"root":{}}"#).unwrap();
    symlink(&other, game.join("prefabs")).unwrap();

    assert!(ProjectSources::read(&game).unwrap().prefabs.is_empty());
}

#[test]
fn supplied_prefabs_use_the_same_path_rules_as_project_files() {
    use std::collections::BTreeMap;

    for (paths, expected) in [
        (vec!["prefabs/room.txt"], "prefabs/room.txt"),
        (vec!["other/room.pfb"], "other/room.pfb"),
        (
            vec!["prefabs/room.pfb", "prefabs//room.pfb"],
            "prefabs/room.pfb",
        ),
    ] {
        let prefabs = paths
            .into_iter()
            .map(|path| (path.to_owned(), r#"{"version":4,"root":{}}"#.to_owned()))
            .collect();
        let error = phi_engine::LoadedProject::from_sources(
            MANIFEST,
            BTreeMap::from([("scenes/main.scn".to_owned(), SCENE.to_owned())]),
            prefabs,
            BTreeMap::new(),
            phi_script::ScriptSource::Watched(PathBuf::from("scripts/index.ts")),
        )
        .expect_err("each source must have a distinct .pfb path under prefabs");
        assert!(error.to_string().contains(expected), "{error}");
    }
}
