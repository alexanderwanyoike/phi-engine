//! Tests how old scene files upgrade to the current version.

use phi_core::Color;
use phi_scene::{Environment, PrefabDocument, SceneDocument};

/// The fog that the 3D shader added to each version 1 scene.
fn version_1_fog() -> (Color, f32) {
    (Color::rgba(0.06, 0.05, 0.14, 0.55), 0.016)
}

/// The glow band that the sky shader added to each version 1 scene.
fn version_1_glow() -> Color {
    Color::rgb(0.108, 0.036, 0.162)
}

#[test]
fn a_version_1_scene_moves_its_sky_and_its_ambient_light_into_the_environment() {
    let scene: SceneDocument = serde_json::from_str(
        r#"{
            "version": 1,
            "camera3d": {
                "position": [0.0, 13.0, 12.3],
                "target": [0.0, 0.0, 1.3],
                "up": [0.0, 1.0, 0.0],
                "fov_y_degrees": 38.0,
                "near": 0.1,
                "far": 80.0,
                "sky_zenith": { "r": 0.012, "g": 0.016, "b": 0.026, "a": 1.0 },
                "sky_horizon": { "r": 0.02, "g": 0.022, "b": 0.03, "a": 1.0 }
            },
            "directional_light": {
                "direction": [0.5, -0.75, -0.4],
                "color": { "r": 0.62, "g": 0.7, "b": 0.82, "a": 1.0 },
                "intensity": 1.0,
                "sky_ambient": { "r": 0.17, "g": 0.19, "b": 0.215, "a": 1.0 },
                "ground_ambient": { "r": 0.08, "g": 0.075, "b": 0.07, "a": 1.0 }
            }
        }"#,
    )
    .unwrap();

    let (fog_color, fog_density) = version_1_fog();
    assert_eq!(scene.version, phi_scene::SCENE_VERSION);
    assert_eq!(
        scene.environment,
        Environment {
            sky_zenith: Color::rgb(0.012, 0.016, 0.026),
            sky_horizon: Color::rgb(0.02, 0.022, 0.03),
            sky_horizon_glow: version_1_glow(),
            sky_ambient: Color::rgb(0.17, 0.19, 0.215),
            ground_ambient: Color::rgb(0.08, 0.075, 0.07),
            fog_color,
            fog_density,
            ..Default::default()
        }
    );
    assert_eq!(scene.camera3d.fov_y_degrees, 38.0);
    assert_eq!(scene.directional_light.intensity, 1.0);
}

#[test]
fn a_scene_with_no_version_and_no_sky_gets_the_sky_of_version_1() {
    let scene: SceneDocument = serde_json::from_str(r#"{ "entities": [] }"#).unwrap();

    let (fog_color, fog_density) = version_1_fog();
    assert_eq!(
        scene.environment,
        Environment {
            sky_zenith: Color::rgb(0.03, 0.045, 0.12),
            sky_horizon: Color::rgb(0.11, 0.08, 0.22),
            sky_horizon_glow: version_1_glow(),
            sky_ambient: Color::rgb(0.16, 0.24, 0.44),
            ground_ambient: Color::rgb(0.09, 0.05, 0.14),
            fog_color,
            fog_density,
            ..Default::default()
        }
    );
}

#[test]
fn a_version_2_scene_gets_the_default_of_each_environment_value_that_it_does_not_have() {
    let scene: SceneDocument =
        serde_json::from_str(r#"{ "version": 2, "environment": { "fog_density": 0.05 } }"#)
            .unwrap();

    assert_eq!(
        scene.environment,
        Environment {
            fog_density: 0.05,
            ..Environment::default()
        }
    );
}

#[test]
fn the_default_environment_has_no_fog_and_no_glow() {
    let environment = Environment::default();

    assert_eq!(environment.fog_density, 0.0);
    assert_eq!(environment.sky_horizon_glow, Color::BLACK);
}

#[test]
fn an_exported_scene_loads_again_with_the_same_environment() {
    let mut scene: SceneDocument = serde_json::from_str(r#"{ "version": 2 }"#).unwrap();
    scene.environment.fog_color = Color::rgba(0.3, 0.4, 0.5, 0.8);
    scene.environment.fog_density = 0.02;

    let text = serde_json::to_string(&scene).unwrap();
    let loaded: SceneDocument = serde_json::from_str(&text).unwrap();

    assert_eq!(loaded.version, phi_scene::SCENE_VERSION);
    assert_eq!(loaded.environment, scene.environment);
}

#[test]
fn a_scene_from_a_later_version_of_phi_is_an_error() {
    let error = serde_json::from_str::<SceneDocument>(r#"{ "version": 26 }"#)
        .unwrap_err()
        .to_string();

    assert_eq!(
        error,
        "the scene has version 26, but this version of Phi reads scenes up to version 25"
    );
}

#[test]
fn a_prefab_reads_up_to_version_25() {
    let prefab = |version: u32| {
        serde_json::from_value::<PrefabDocument>(serde_json::json!({
            "version": version,
            "root": { "name": "hero" }
        }))
    };
    assert_eq!(prefab(24).unwrap().version, 24);
    assert_eq!(prefab(25).unwrap().version, 25);
    assert_eq!(
        prefab(26).unwrap_err().to_string(),
        "the prefab has version 26, but this version of Phi reads prefabs up to version 25"
    );
}

#[test]
fn a_scene_of_each_older_version_loads_as_version_25() {
    for version in [
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
    ] {
        let entity = if version < 4 {
            serde_json::json!({ "id": 7, "name": "hero" })
        } else {
            serde_json::json!({ "name": "hero" })
        };
        let scene: SceneDocument = serde_json::from_value(serde_json::json!({
            "version": version,
            "entities": [entity]
        }))
        .unwrap_or_else(|error| panic!("version {version}: {error}"));

        assert_eq!(scene.version, phi_scene::SCENE_VERSION, "version {version}");
        assert_eq!(
            scene.entities[0].as_entity().unwrap().name.as_deref(),
            Some("hero")
        );
    }
}

#[test]
fn a_value_with_the_wrong_type_gives_its_path_in_the_scene() {
    let error = serde_json::from_str::<SceneDocument>(
        r#"{ "version": 2, "environment": { "fog_density": "thick" } }"#,
    )
    .unwrap_err()
    .to_string();

    assert!(error.contains("environment.fog_density"), "{error}");
}

#[test]
fn a_version_2_scene_with_the_sky_in_its_camera_is_an_error() {
    let error = serde_json::from_str::<SceneDocument>(
        r#"{
            "version": 2,
            "camera3d": {
                "position": [0.0, 13.0, 12.3],
                "target": [0.0, 0.0, 1.3],
                "up": [0.0, 1.0, 0.0],
                "fov_y_degrees": 38.0,
                "near": 0.1,
                "far": 80.0,
                "sky_zenith": { "r": 0.012, "g": 0.016, "b": 0.026, "a": 1.0 }
            }
        }"#,
    )
    .unwrap_err()
    .to_string();

    assert!(error.contains("sky_zenith"), "{error}");
}

#[test]
fn a_version_2_scene_with_the_ambient_light_in_its_sun_is_an_error() {
    let error = serde_json::from_str::<SceneDocument>(
        r#"{
            "version": 2,
            "directional_light": {
                "direction": [0.5, -0.75, -0.4],
                "color": { "r": 0.62, "g": 0.7, "b": 0.82, "a": 1.0 },
                "intensity": 1.0,
                "sky_ambient": { "r": 0.17, "g": 0.19, "b": 0.215, "a": 1.0 }
            }
        }"#,
    )
    .unwrap_err()
    .to_string();

    assert!(error.contains("sky_ambient"), "{error}");
}

fn assert_legacy_grid_is_removed(enabled: bool) {
    let old = serde_json::json!({
        "version": 2,
        "camera2d": {
            "position": [2.0, 3.0],
            "half_height": 8.0,
            "clear_color": {"r": 0.1, "g": 0.2, "b": 0.3, "a": 1.0},
            "show_grid": enabled
        }
    });
    let scene: SceneDocument = serde_json::from_value(old).expect("load the old scene");
    let upgraded = serde_json::to_value(&scene).expect("save the upgraded scene");

    assert!(
        upgraded["camera2d"].get("show_grid").is_none(),
        "the old camera grid field must be removed"
    );
    assert_eq!(scene.version, phi_scene::SCENE_VERSION);
    assert_eq!(
        upgraded["camera2d"]["position"],
        serde_json::json!([2.0, 3.0])
    );
    assert_eq!(scene.camera2d.half_height, 8.0);
    assert_eq!(
        scene.camera2d.clear,
        phi_scene::CameraClear::Color(Color::rgb(0.1, 0.2, 0.3))
    );
}

#[test]
fn a_version_2_scene_removes_the_enabled_grid() {
    assert_legacy_grid_is_removed(true);
}

#[test]
fn a_version_2_scene_removes_the_disabled_grid() {
    assert_legacy_grid_is_removed(false);
}

#[test]
fn an_old_scene_keeps_aces_and_a_new_scene_can_choose_its_tonemap() {
    use phi_scene::PostProcessSettings;
    use serde_json::{json, to_value};

    let mut post = to_value(PostProcessSettings::default()).unwrap();
    post.as_object_mut().unwrap().remove("tonemap");
    let old: SceneDocument = serde_json::from_value(json!({
        "version": 2, "post_process": post
    }))
    .unwrap();
    assert_eq!(old.version, phi_scene::SCENE_VERSION);
    assert_eq!(to_value(&old).unwrap()["post_process"]["tonemap"], "aces");

    for choice in ["aces", "pbr_neutral", "tony_mc_mapface"] {
        post["tonemap"] = json!(choice);
        let scene: SceneDocument = serde_json::from_value(json!({
            "version": 9, "post_process": post
        }))
        .unwrap();
        assert_eq!(to_value(&scene).unwrap()["post_process"]["tonemap"], choice);
    }

    post["tonemap"] = json!("unknown");
    assert!(serde_json::from_value::<SceneDocument>(json!({
        "version": 9, "post_process": post
    }))
    .is_err());
}

#[test]
fn older_scenes_keep_the_default_vignette() {
    use phi_scene::PostProcessSettings;
    use serde_json::{json, to_value};

    let mut post = to_value(PostProcessSettings::default()).unwrap();
    post.as_object_mut().unwrap().remove("vignette");
    let old: SceneDocument = serde_json::from_value(json!({
        "version": 2, "post_process": post
    }))
    .unwrap();
    assert_eq!(old.version, phi_scene::SCENE_VERSION);
    let strength = to_value(&old).unwrap()["post_process"]["vignette"]
        .as_f64()
        .unwrap();
    assert!((strength - 0.14).abs() < 1e-6);

    post["vignette"] = json!(0.0);
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 2, "post_process": post
    }))
    .unwrap();
    assert_eq!(to_value(&scene).unwrap()["post_process"]["vignette"], 0.0);
}

#[test]
fn an_unknown_top_level_field_is_an_error_in_every_scene_version() {
    for version in 1..=13 {
        let error = serde_json::from_value::<SceneDocument>(serde_json::json!({
            "version": version,
            "entites": []
        }))
        .unwrap_err()
        .to_string();
        assert!(error.contains("entites"), "version {version}: {error}");
    }
}

#[test]
fn all_known_top_level_fields_load_in_every_scene_version() {
    let scene: SceneDocument = serde_json::from_str(r#"{"version":4}"#).unwrap();
    let mut document = serde_json::to_value(&scene).unwrap();
    for version in 1..=13 {
        document["version"] = serde_json::json!(version);
        let decoded: SceneDocument = serde_json::from_value(document.clone())
            .unwrap_or_else(|error| panic!("version {version}: {error}"));
        assert_eq!(decoded.version, phi_scene::SCENE_VERSION);
    }
}

#[test]
fn sky_light_fields_round_trip_and_old_scenes_keep_their_look() {
    let old: SceneDocument = serde_json::from_str(r#"{"version":11}"#).unwrap();
    let old = serde_json::to_value(old).unwrap();
    assert_eq!(old["environment"]["sky_light_intensity"], 0.0);
    assert_eq!(old["environment"]["sky_light_rotation"], 0.0);
    let scene: SceneDocument = serde_json::from_str(
        r#"{"version":12,"environment":{"sky_light_intensity":2.0,"sky_light_rotation":1.5}}"#,
    )
    .unwrap();
    let saved = serde_json::to_value(scene).unwrap();
    assert_eq!(saved["environment"]["sky_light_intensity"], 2.0);
    assert_eq!(saved["environment"]["sky_light_rotation"], 1.5);
}

#[test]
fn environment_errors_name_the_field_or_effect_index() {
    for (field, path) in [
        (r#""fog_color":{"r":true,"g":0,"b":0,"a":1}"#, "fog_color.r"),
        (
            r#""screen_effects":["assets/a.mat","assets/b.png"]"#,
            "screen_effects[1]",
        ),
    ] {
        let text = format!(r#"{{"version":20,"environment":{{{field}}}}}"#);
        let error = serde_json::from_str::<SceneDocument>(&text)
            .unwrap_err()
            .to_string();
        assert!(error.contains(&format!("environment.{path}")), "{error}");
    }
}

const CLEAR: &str = r#"{ "r": 0.5, "g": 0.25, "b": 0.125, "a": 1.0 }"#;

#[test]
fn a_version_21_main_2d_camera_gets_its_clear_colour_in_clear() {
    let scene: SceneDocument = serde_json::from_str(&format!(
        r#"{{ "version": 21, "camera2d": {{ "position": [0.0, 0.0], "half_height": 8.0, "clear_color": {CLEAR} }} }}"#
    ))
    .unwrap();

    let exported = serde_json::to_value(&scene).unwrap();

    assert_eq!(exported["version"], phi_scene::SCENE_VERSION);
    assert_eq!(
        exported["camera2d"]["clear"],
        serde_json::json!({ "color": serde_json::from_str::<serde_json::Value>(CLEAR).unwrap() })
    );
    assert!(
        exported["camera2d"].get("clear_color").is_none(),
        "{exported}"
    );
}

#[test]
fn a_version_22_main_2d_camera_needs_clear_as_it_needed_clear_color() {
    let error = serde_json::from_str::<SceneDocument>(
        r#"{ "version": 22, "camera2d": { "position": [0.0, 0.0], "half_height": 8.0 } }"#,
    )
    .err()
    .map(|error| error.to_string());

    assert!(
        error
            .as_deref()
            .is_some_and(|error| error.contains("missing field `clear`")),
        "{error:?}"
    );
}

#[test]
fn a_version_22_main_2d_camera_with_a_clear_colour_is_an_unknown_field() {
    let error = serde_json::from_str::<SceneDocument>(&format!(
        r#"{{ "version": 22, "camera2d": {{ "position": [0.0, 0.0], "half_height": 8.0, "clear_color": {CLEAR} }} }}"#
    ))
    .unwrap_err()
    .to_string();

    assert_eq!(
        error,
        "camera2d.clear_color: unknown field `clear_color`, \
         expected one of `position`, `half_height`, `clear`, `layers`"
    );
}

/// A version 21 entity with a 2D texture camera, and a child with one more.
fn texture_camera_nodes() -> String {
    let camera = format!(r#""texture_camera2d": {{ "target": "map", "clear_color": {CLEAR} }}"#);
    format!(r#"{{ "name": "map", {camera}, "children": [{{ "name": "inset", {camera} }}] }}"#)
}

#[test]
fn version_21_2d_texture_cameras_get_their_clear_colour_in_clear_in_scenes_and_prefabs() {
    let nodes = texture_camera_nodes();
    let scene: SceneDocument =
        serde_json::from_str(&format!(r#"{{ "version": 21, "entities": [{nodes}] }}"#)).unwrap();
    let prefab: PrefabDocument =
        serde_json::from_str(&format!(r#"{{ "version": 21, "root": {nodes} }}"#)).unwrap();

    let scene = serde_json::to_value(&scene).unwrap();
    let prefab = serde_json::to_value(&prefab).unwrap();
    let clear =
        serde_json::json!({ "color": serde_json::from_str::<serde_json::Value>(CLEAR).unwrap() });
    for root in [&scene["entities"][0], &prefab["root"]] {
        for node in [root, &root["children"][0]] {
            assert_eq!(node["texture_camera2d"]["clear"], clear, "{node}");
            assert!(
                node["texture_camera2d"].get("clear_color").is_none(),
                "{node}"
            );
        }
    }
}

#[test]
fn a_version_22_2d_texture_camera_with_a_clear_colour_is_an_unknown_field() {
    let nodes = texture_camera_nodes();
    let scene = serde_json::from_str::<SceneDocument>(&format!(
        r#"{{ "version": 22, "entities": [{nodes}] }}"#
    ));
    let prefab =
        serde_json::from_str::<PrefabDocument>(&format!(r#"{{ "version": 22, "root": {nodes} }}"#));

    let fields = "unknown field `clear_color`, \
                  expected one of `target`, `order`, `active`, `half_height`, `clear`, `layers`";
    assert_eq!(
        scene.err().map(|error| error.to_string()),
        Some(format!(
            "entities[0].texture_camera2d.clear_color: {fields}"
        ))
    );
    assert_eq!(
        prefab.err().map(|error| error.to_string()),
        Some(format!(
            "root.texture_camera2d.clear_color: {fields} at line 1 column 69"
        ))
    );
}

#[test]
fn export_writes_the_main_2d_background_of_a_version_21_scene_in_clear() {
    let scene: SceneDocument = serde_json::from_str(&format!(
        r#"{{ "version": 21, "camera2d": {{ "position": [0.0, 0.0], "half_height": 8.0, "clear_color": {CLEAR} }} }}"#
    ))
    .unwrap();
    let mut world = phi_core::World::new();
    phi_scene::load_scene_into_world(&mut world, &scene).unwrap();

    let exported = serde_json::to_value(phi_scene::export_scene(&world).unwrap()).unwrap();

    assert_eq!(
        exported["camera2d"]["clear"],
        serde_json::json!({ "color": serde_json::from_str::<serde_json::Value>(CLEAR).unwrap() })
    );
    assert!(exported["camera2d"].get("clear_color").is_none());
}

/// The half size that each shape sprite drew at before `shape_half_size`.
const OLD_SHAPE_HALF_SIZE: f32 = 0.82;

#[test]
fn the_shape_sprites_of_a_version_23_scene_keep_their_size_and_its_image_sprite_does_not_change() {
    let file = include_str!("fixtures/template_2d_version_23.scn");
    let scene: SceneDocument = serde_json::from_str(file).unwrap();

    let scene = serde_json::to_value(&scene).unwrap();
    let entities = scene["entities"].as_array().unwrap();
    let (images, shapes): (Vec<_>, Vec<_>) = entities
        .iter()
        .map(|entity| &entity["sprite2d"])
        .partition(|sprite| sprite.get("image").is_some());
    assert_eq!((images.len(), shapes.len()), (1, 122));
    assert!(images[0].get("shape_half_size").is_none(), "{}", images[0]);
    for sprite in shapes {
        assert_eq!(
            sprite["shape_half_size"],
            f64::from(OLD_SHAPE_HALF_SIZE),
            "{sprite}"
        );
    }
}

#[test]
fn the_shape_sprites_of_a_version_23_prefab_keep_their_size() {
    let prefab: PrefabDocument = serde_json::from_str(
        r#"{ "version": 23, "root": {
            "name": "hero",
            "sprite2d": { "color": { "r": 1, "g": 1, "b": 1, "a": 1 }, "emissive": 1, "shape": "quad", "visible": true,
                "image": "assets/images/hero.png" },
            "children": [{ "name": "glow",
                "sprite2d": { "color": { "r": 1, "g": 1, "b": 1, "a": 1 }, "emissive": 2, "shape": "circle", "visible": true } }]
        } }"#,
    )
    .unwrap();

    let prefab = serde_json::to_value(&prefab).unwrap();
    assert!(prefab["root"]["sprite2d"].get("shape_half_size").is_none());
    assert_eq!(
        prefab["root"]["children"][0]["sprite2d"]["shape_half_size"],
        f64::from(OLD_SHAPE_HALF_SIZE)
    );
}

#[test]
fn a_version_23_prefab_placement_that_removes_the_image_keeps_the_old_shape_size() {
    let scene: SceneDocument = serde_json::from_str(
        r#"{ "version": 23, "entities": [
            { "prefab": "prefabs/hero.pfb", "props": { "Sprite2D": { "image": null } } },
            { "prefab": "prefabs/hero.pfb", "props": { "Sprite2D": { "emissive": 2 } } }
        ] }"#,
    )
    .unwrap();

    let scene = serde_json::to_value(&scene).unwrap();
    // A placement keeps its props as JSON, so the file gets the number that the step writes.
    assert_eq!(
        scene["entities"][0]["props"]["Sprite2D"]["shape_half_size"],
        0.82
    );
    assert!(scene["entities"][1]["props"]["Sprite2D"]
        .get("shape_half_size")
        .is_none());
}

#[test]
fn a_version_23_file_with_a_shape_half_size_is_an_error() {
    let sprite = r#"{ "color": { "r": 1, "g": 1, "b": 1, "a": 1 }, "emissive": 1, "shape": "quad", "visible": true, "shape_half_size": 1 }"#;
    let scene = serde_json::from_str::<SceneDocument>(&format!(
        r#"{{ "version": 23, "entities": [{{ "sprite2d": {sprite} }}] }}"#
    ));
    let placement = serde_json::from_str::<SceneDocument>(
        r#"{ "version": 23, "entities": [{ "prefab": "prefabs/hero.pfb", "props": { "Sprite2D": { "shape_half_size": 1 } } }] }"#,
    );
    let prefab = serde_json::from_str::<PrefabDocument>(&format!(
        r#"{{ "version": 23, "root": {{ "sprite2d": {sprite} }} }}"#
    ));

    let needs = "shape_half_size needs";
    assert_eq!(
        scene.err().map(|error| error.to_string()),
        Some(format!(
            "entities[0].sprite2d.shape_half_size: {needs} scene version 24"
        ))
    );
    assert_eq!(
        placement.err().map(|error| error.to_string()),
        Some(format!(
            "entities[0].props.Sprite2D.shape_half_size: {needs} scene version 24"
        ))
    );
    assert_eq!(
        prefab.err().map(|error| error.to_string()),
        Some(format!(
            "root.sprite2d.shape_half_size: {needs} prefab version 24"
        ))
    );
}
