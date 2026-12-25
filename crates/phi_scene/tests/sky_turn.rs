//! Tests the turn of the sky about the vertical axis in scene files.

use phi_scene::SceneDocument;

fn read(text: &str) -> Result<SceneDocument, String> {
    serde_json::from_str(text).map_err(|error| error.to_string())
}

#[test]
fn a_scene_document_keeps_its_sky_turn_when_it_is_written_again() {
    let scene = read(r#"{ "version": 24, "environment": { "sky_turn": 1.25 } }"#).unwrap();

    let saved = serde_json::to_value(&scene).unwrap();
    assert_eq!(saved["environment"]["sky_turn"], 1.25);
}

#[test]
fn a_scene_with_no_sky_turn_exports_no_turn() {
    let scene =
        read(r#"{ "version": 24, "environment": { "sky_light_intensity": 1.0 } }"#).unwrap();

    let saved = serde_json::to_value(&scene).unwrap();
    assert!(
        saved["environment"].get("sky_turn").is_none(),
        "{}",
        saved["environment"]
    );
}

#[test]
fn a_sky_turn_that_is_not_a_finite_number_is_an_error() {
    // JSON has no infinity, but a number past the range of an f32 reads as one.
    let error = read(r#"{ "version": 24, "environment": { "sky_turn": 1e39 } }"#).unwrap_err();

    assert!(
        error.contains("environment.sky_turn: sky_turn must be a finite number of radians"),
        "{error}"
    );
}

#[test]
fn a_sky_turn_needs_scene_version_24() {
    let error = read(r#"{ "version": 23, "environment": { "sky_turn": 1.0 } }"#).unwrap_err();

    assert_eq!(
        error,
        "environment.sky_turn: sky_turn needs scene version 24"
    );
}
