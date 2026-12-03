//! Tests how a game finds the scenes of its project by their path.

use std::collections::BTreeMap;

use phi_scene::{SceneDocument, SceneLibrary};

fn library() -> SceneLibrary {
    let title: SceneDocument = serde_json::from_str(r#"{"entities":[{"name":"Title"}]}"#).unwrap();
    SceneLibrary::new(BTreeMap::from([(
        "scenes/title.scene.json".to_owned(),
        title,
    )]))
}

#[test]
fn a_scene_of_the_project_is_found_by_its_path() {
    let library = library();
    let scene = library.get("scenes/title.scene.json").unwrap();
    assert_eq!(scene.entities[0].name.as_deref(), Some("Title"));
}

#[test]
fn a_path_outside_the_project_gives_the_path_error_of_scene_load() {
    for path in [
        "../title.scene.json",
        "/scenes/title.scene.json",
        "./scenes/title.scene.json",
    ] {
        let error = library().get(path).unwrap_err().to_string();
        assert_eq!(
            error,
            format!("'{path}' is not a path in the project. Use a relative path without '..'.")
        );
    }
}

#[test]
fn a_path_without_a_scene_gives_an_error_with_the_path() {
    let error = library().get("scenes/missing.scene.json").unwrap_err();
    assert_eq!(
        error.to_string(),
        "the project has no scene file scenes/missing.scene.json"
    );
}
