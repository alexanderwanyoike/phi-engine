//! Tests how a game finds the scenes of its project by their path.

use std::collections::BTreeMap;

use phi_scene::{SceneDocument, SceneLibrary};

fn library() -> SceneLibrary {
    let title: SceneDocument = serde_json::from_str(r#"{"entities":[{"name":"Title"}]}"#).unwrap();
    SceneLibrary::new(BTreeMap::from([("scenes/title.scn".to_owned(), title)]))
}

#[test]
fn a_scene_of_the_project_is_found_by_its_path() {
    let library = library();
    let scene = library.get("scenes/title.scn").unwrap();
    assert_eq!(
        scene.entities[0].as_entity().unwrap().name.as_deref(),
        Some("Title")
    );
}

#[test]
fn a_path_outside_the_project_gives_the_path_error_of_scene_load() {
    for path in ["../title.scn", "/scenes/title.scn", "./scenes/title.scn"] {
        let error = library().get(path).unwrap_err().to_string();
        assert_eq!(
            error,
            format!("'{path}' is not a path in the project. Use a relative path without '..'.")
        );
    }
}

#[test]
fn a_path_without_a_scene_gives_an_error_with_the_path() {
    let error = library().get("scenes/missing.scn").unwrap_err();
    assert_eq!(
        error.to_string(),
        "the project has no scene file scenes/missing.scn"
    );
}

#[test]
fn a_scene_path_with_the_old_extension_gives_the_rename_error() {
    let error = library().get("scenes/title.scene.json").unwrap_err();
    assert_eq!(
        error.to_string(),
        "the scene file scenes/title.scene.json has the old extension .scene.json. Rename it to \
         scenes/title.scn. Phi reads only .scn scene files"
    );
}

#[test]
fn a_path_that_is_not_a_scn_file_gives_the_not_a_scene_error() {
    let error = library().get("scenes/title.json").unwrap_err();
    assert_eq!(
        error.to_string(),
        "'scenes/title.json' is not a scene file. The name of a scene file ends in .scn"
    );
}
