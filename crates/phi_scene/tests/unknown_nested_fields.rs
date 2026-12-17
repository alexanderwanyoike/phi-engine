//! Tests that a misspelt or removed field inside a part of a scene file is an error, as it is at
//! the top level, so that a game author sees that the engine ignores the value.

use phi_core::{Transform2D, Transform3D};
use phi_scene::SceneDocument;
use serde_json::{json, Value};

/// A part of the default scene, so that the test adds only the unknown field to valid values.
fn default_part(part: &str) -> Value {
    let scene: SceneDocument = serde_json::from_value(json!({ "version": 20 })).unwrap();
    serde_json::to_value(scene).unwrap()[part].clone()
}

fn with_field(mut value: Value, field: &str) -> Value {
    value[field] = json!(1.0);
    value
}

fn scene_with(part: &str, value: Value) -> Value {
    let mut scene = json!({ "version": 20 });
    scene[part] = value;
    scene
}

fn scene_with_entity(entity: Value) -> Value {
    scene_with("entities", json!([entity]))
}

fn assert_refused(scene: Value, field: &str) {
    let error = serde_json::from_value::<SceneDocument>(scene)
        .expect_err(&format!("`{field}` must be an error"))
        .to_string();
    assert!(
        error.contains(field),
        "the error must name `{field}`: {error}"
    );
}

#[test]
fn an_unknown_environment_field_is_an_error() {
    assert_refused(
        scene_with(
            "environment",
            with_field(default_part("environment"), "procedural_sky"),
        ),
        "procedural_sky",
    );
}

#[test]
fn an_unknown_post_process_field_is_an_error() {
    assert_refused(
        scene_with(
            "post_process",
            with_field(default_part("post_process"), "bloom_strenght"),
        ),
        "bloom_strenght",
    );
}

#[test]
fn an_unknown_camera_field_is_an_error() {
    assert_refused(
        scene_with("camera2d", with_field(default_part("camera2d"), "zom")),
        "zom",
    );
    assert_refused(
        scene_with("camera3d", with_field(default_part("camera3d"), "fov")),
        "fov",
    );
}

#[test]
fn an_unknown_light_field_is_an_error() {
    assert_refused(
        scene_with_entity(json!({ "point_light": {
            "color": { "r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0 },
            "intensity": 1.0,
            "radius": 4.0,
            "shadow": true
        } })),
        "shadow",
    );
    assert_refused(
        scene_with_entity(json!({ "spot_light": {
            "color": { "r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0 },
            "intensity": 1.0,
            "range": 10.0,
            "inner_angle": 0.3,
            "outer_angle": 0.7,
            "shadows": false,
            "cone": 0.5
        } })),
        "cone",
    );
}

#[test]
fn an_unknown_transform_field_is_an_error() {
    assert_refused(
        scene_with_entity(
            json!({ "transform3d": with_field(serde_json::to_value(Transform3D::default()).unwrap(), "scal") }),
        ),
        "scal",
    );
    assert_refused(
        scene_with_entity(
            json!({ "transform2d": with_field(serde_json::to_value(Transform2D::default()).unwrap(), "rotaton") }),
        ),
        "rotaton",
    );
}

#[test]
fn an_unknown_script_field_is_an_error() {
    assert_refused(
        scene_with_entity(json!({ "scripts": [{ "component": "Hud", "prop": {} }] })),
        "prop",
    );
}

#[test]
fn an_unknown_mesh_material_field_is_an_error() {
    assert_refused(
        scene_with_entity(json!({ "mesh3d": { "shape": "cube", "material": {
            "albedo": { "r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0 },
            "metallic": 0.0,
            "roughness": 0.5,
            "emissive": { "r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0 },
            "emissive_strength": 0.0,
            "metalic": 0.5
        }, "visible": true } })),
        "metalic",
    );
}

#[test]
fn an_unknown_mesh_field_is_an_error() {
    assert_refused(
        scene_with_entity(json!({ "mesh3d": { "shape": "cube", "material": {
            "albedo": { "r": 1.0, "g": 1.0, "b": 1.0, "a": 1.0 },
            "metallic": 0.0,
            "roughness": 0.5,
            "emissive": { "r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0 },
            "emissive_strength": 0.0
        }, "visible": true, "cast_shadows": false } })),
        "cast_shadows",
    );
}

#[test]
fn an_unknown_color_field_is_an_error() {
    let mut environment = default_part("environment");
    environment["fog_color"] = json!({ "r": 0.1, "g": 0.1, "b": 0.2, "a": 1.0, "alpah": 0.5 });
    assert_refused(scene_with("environment", environment), "alpah");
}
