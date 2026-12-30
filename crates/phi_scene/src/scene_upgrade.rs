use phi_core::Color;
use serde_json::{Map, Value};

use crate::scene_nodes::{visit_nodes, visit_nodes_at};
use crate::Environment;

pub(crate) const PHYSICS_SCENE_VERSION: u32 = 7;
pub(crate) const ANIMATOR_SCENE_VERSION: u32 = 23;
const MOTION_MODE_SCENE_VERSION: u32 = 24;
const SHADOW_CASTER_LAYERS_SCENE_VERSION: u32 = 24;
const SKY_TURN_SCENE_VERSION: u32 = 24;
const SHAPE_HALF_SIZE_SCENE_VERSION: u32 = 24;
const JOINT_SCENE_VERSION: u32 = 24;
/// The first scene and prefab version with the `physics_rig` field of a model node.
pub const PHYSICS_RIG_SCENE_VERSION: u32 = 24;
/// The first scene and prefab version with the `cloth` list of a rig, and a rig with no `parts`.
const CLOTH_SCENE_VERSION: u32 = 25;
/// The first scene and prefab version with `hidden` on an entity or a prefab instance. A model
/// node had the field before.
const HIDDEN_SCENE_VERSION: u32 = 26;
/// The half size that each shape sprite drew at before the files had `shape_half_size`.
const OLD_SHAPE_HALF_SIZE: f64 = 0.82;

/// The version of the scene files that this version of Phi reads and writes.
pub const SCENE_VERSION: u32 = 26;

/// The look of each version 1 scene: the sky and the ambient light that a scene with no values
/// got, and the glow and the fog that the shaders added to each scene.
const VERSION_1_ENVIRONMENT: Environment = Environment {
    sky_zenith: Color::rgb(0.03, 0.045, 0.12),
    sky_horizon: Color::rgb(0.11, 0.08, 0.22),
    sky_horizon_glow: Color::rgb(0.108, 0.036, 0.162),
    sky_ambient: Color::rgb(0.16, 0.24, 0.44),
    ground_ambient: Color::rgb(0.09, 0.05, 0.14),
    sky_light_intensity: 0.0,
    sky_light_rotation: 0.0,
    sky_turn: 0.0,
    fog_color: Color::rgba(0.06, 0.05, 0.14, 0.55),
    fog_density: 0.016,
};

/// Changes the JSON of an older scene into the JSON of `SCENE_VERSION`. A scene with no
/// version is a version 1 scene. A value of the wrong type stays, so that the scene type gives
/// the error.
pub(crate) fn upgrade_scene(scene: &mut Value) -> Result<(), String> {
    let Some(scene) = scene.as_object_mut() else {
        return Ok(());
    };
    let Some(version) = scene.get("version").map_or(Some(1), Value::as_u64) else {
        return Ok(());
    };
    if version > u64::from(SCENE_VERSION) {
        return Err(format!(
            "the scene has version {version}, but this version of Phi reads scenes up to version {SCENE_VERSION}"
        ));
    }
    if version < u64::from(PHYSICS_SCENE_VERSION) {
        check_legacy_physics(scene)?;
    }
    if version < u64::from(SKY_TURN_SCENE_VERSION)
        && scene
            .get("environment")
            .and_then(|environment| environment.get("sky_turn"))
            .is_some_and(|turn| !turn.is_null())
    {
        return Err(format!(
            "environment.sky_turn: sky_turn needs scene version {SKY_TURN_SCENE_VERSION}"
        ));
    }
    if let Some(sun) = scene.get("directional_light") {
        check_shadow_caster_layers(sun, "directional_light", "scene", version)?;
    }
    let entities = scene.get("entities").and_then(Value::as_array);
    check_new_fields(
        entities.map_or(&[][..], Vec::as_slice),
        "entities",
        "scene",
        version,
    )?;
    if version < 2 {
        version_1_to_2(scene);
    }
    if version < 3 {
        version_2_to_3(scene);
    }
    if version < 4 {
        version_3_to_4(scene);
    }
    if version < 5 {
        version_4_to_5(scene);
    }
    if version < 6 {
        version_5_to_6(scene);
    }
    if version < 7 {
        version_6_to_7(scene);
    }
    if version < 8 {
        scene.insert("version".to_owned(), Value::from(8_u32));
    }
    if version < 9 {
        scene.insert("version".to_owned(), Value::from(9_u32));
    }
    if version < 10 {
        scene.insert("version".to_owned(), Value::from(10_u32));
    }
    if version < 11 {
        scene.insert("version".to_owned(), Value::from(11_u32));
    }
    if version < 12 {
        scene.insert("version".to_owned(), Value::from(12_u32));
    }
    if version < 13 {
        scene.insert("version".to_owned(), Value::from(13_u32));
    }
    if version < 14 {
        scene.insert("version".to_owned(), Value::from(14_u32));
    }
    if version < 15 {
        scene.insert("version".to_owned(), Value::from(15_u32));
    }
    if version < 16 {
        scene.insert("version".to_owned(), Value::from(16_u32));
    }
    if version < 17 {
        scene.insert("version".to_owned(), Value::from(17_u32));
    }
    if version < 18 {
        scene.insert("version".to_owned(), Value::from(18_u32));
    }
    if version < 19 {
        scene.insert("version".to_owned(), Value::from(19_u32));
    }
    if version < 20 {
        scene.insert("version".to_owned(), Value::from(20_u32));
    }
    if version < 21 {
        scene.insert("version".to_owned(), Value::from(21_u32));
    }
    if version < 22 {
        version_21_to_22(scene);
    }
    if version < 23 {
        scene.insert("version".to_owned(), Value::from(23_u32));
    }
    if version < 24 {
        version_23_to_24(scene);
    }
    // Versions 25 and 26 only add fields.
    if version < 26 {
        scene.insert("version".to_owned(), Value::from(26_u32));
    }
    Ok(())
}

/// Version 22 gives 2D cameras the `clear` field of 3D cameras in place of `clear_color`.
fn version_21_to_22(scene: &mut Map<String, Value>) {
    if let Some(Value::Object(camera)) = scene.get_mut("camera2d") {
        clear_color_to_clear(camera);
    }
    if let Some(Value::Array(entities)) = scene.get_mut("entities") {
        for entity in entities {
            node_version_21_to_22(entity);
        }
    }
    scene.insert("version".to_owned(), Value::from(22_u32));
}

/// Moves the `clear_color` of each 2D texture camera in the node tree into `clear`. Returns
/// whether a camera changed.
pub(crate) fn node_version_21_to_22(node: &mut Value) -> bool {
    let Some(node) = node.as_object_mut() else {
        return false;
    };
    let mut changed = match node.get_mut("texture_camera2d") {
        Some(Value::Object(camera)) => clear_color_to_clear(camera),
        _ => false,
    };
    if let Some(Value::Array(children)) = node.get_mut("children") {
        for child in children {
            changed |= node_version_21_to_22(child);
        }
    }
    changed
}

fn clear_color_to_clear(camera: &mut Map<String, Value>) -> bool {
    let Some(color) = camera.remove("clear_color") else {
        return false;
    };
    camera.insert("clear".to_owned(), serde_json::json!({ "color": color }));
    true
}

/// Version 24 gives each shape sprite the half size that it drew at before.
fn version_23_to_24(scene: &mut Map<String, Value>) {
    if let Some(Value::Array(entities)) = scene.get_mut("entities") {
        for entity in entities {
            node_version_23_to_24(entity);
        }
    }
    scene.insert("version".to_owned(), Value::from(24_u32));
}

/// Writes the old half size into each shape sprite in the node tree, and into each prefab
/// placement that removes the image of its sprite. Returns whether a node changed.
pub(crate) fn node_version_23_to_24(node: &mut Value) -> bool {
    let Some(node) = node.as_object_mut() else {
        return false;
    };
    let mut changed = false;
    if let Some(Value::Object(sprite)) = node.get_mut("sprite2d") {
        if sprite.get("image").is_none_or(Value::is_null) {
            sprite.insert("shape_half_size".to_owned(), OLD_SHAPE_HALF_SIZE.into());
            changed = true;
        }
    }
    if let Some(Value::Object(sprite)) = node
        .get_mut("props")
        .and_then(|props| props.get_mut("Sprite2D"))
    {
        if sprite.get("image").is_some_and(Value::is_null) {
            sprite.insert("shape_half_size".to_owned(), OLD_SHAPE_HALF_SIZE.into());
            changed = true;
        }
    }
    if let Some(Value::Array(children)) = node.get_mut("children") {
        for child in children {
            changed |= node_version_23_to_24(child);
        }
    }
    changed
}

/// Refuses each field of a prefab that is newer than `version`.
pub(crate) fn check_prefab_fields(root: &Value, version: u64) -> Result<(), String> {
    check_node_fields(root, "root", "prefab", version)?;
    check_new_fields(children(root), "root.children", "prefab", version)
}

/// Refuses each field that is newer than `version`, so that an older file does not get a field
/// that its version does not have. `file` is "scene" or "prefab".
fn check_new_fields(roots: &[Value], prefix: &str, file: &str, version: u64) -> Result<(), String> {
    visit_nodes_at(roots, prefix, children, |node, path| {
        check_node_fields(node, path, file, version)
    })
}

fn check_node_fields(node: &Value, path: &str, file: &str, version: u64) -> Result<(), String> {
    if version < u64::from(ANIMATOR_SCENE_VERSION)
        && node.get("animator").is_some_and(|value| !value.is_null())
    {
        return Err(format!(
            "{path}.animator: animator needs {file} version {ANIMATOR_SCENE_VERSION}"
        ));
    }
    if version < u64::from(MOTION_MODE_SCENE_VERSION) {
        // A prefab instance can set the field in the props of its root.
        for (field, character) in [
            ("character_body", node.get("character_body")),
            (
                "props.CharacterBody",
                node.get("props")
                    .and_then(|props| props.get("CharacterBody")),
            ),
        ] {
            if character
                .and_then(|character| character.get("motion_mode"))
                .is_some_and(|value| !value.is_null())
            {
                return Err(format!(
                    "{path}.{field}.motion_mode: motion_mode needs {file} version {MOTION_MODE_SCENE_VERSION}"
                ));
            }
        }
    }
    let props = node.get("props");
    // The name `Joint` in `props` can also be a script component, so it is no version error.
    if version < u64::from(JOINT_SCENE_VERSION)
        && node.get("joint").is_some_and(|value| !value.is_null())
    {
        return Err(format!(
            "{path}.joint: joint needs {file} version {JOINT_SCENE_VERSION}"
        ));
    }
    if version < u64::from(PHYSICS_RIG_SCENE_VERSION)
        && node
            .get("physics_rig")
            .is_some_and(|value| !value.is_null())
    {
        return Err(format!(
            "{path}.physics_rig: physics_rig needs {file} version {PHYSICS_RIG_SCENE_VERSION}"
        ));
    }
    if version < u64::from(CLOTH_SCENE_VERSION) {
        if let Some(rig) = node.get("physics_rig").and_then(Value::as_object) {
            if rig.get("cloth").is_some_and(|value| !value.is_null()) {
                return Err(format!(
                    "{path}.physics_rig.cloth: cloth needs {file} version {CLOTH_SCENE_VERSION}"
                ));
            }
            if !rig.contains_key("parts") {
                return Err(format!(
                    "{path}.physics_rig.parts: a rig with no parts list needs {file} version {CLOTH_SCENE_VERSION}"
                ));
            }
        }
    }
    if version < u64::from(HIDDEN_SCENE_VERSION)
        && node.get("model").is_none()
        && node.get("hidden").is_some_and(|value| !value.is_null())
    {
        return Err(format!(
            "{path}.hidden: hidden needs {file} version {HIDDEN_SCENE_VERSION}"
        ));
    }
    if version < u64::from(SHAPE_HALF_SIZE_SCENE_VERSION) {
        for (field, sprite) in [
            ("sprite2d", node.get("sprite2d")),
            (
                "props.Sprite2D",
                props.and_then(|props| props.get("Sprite2D")),
            ),
        ] {
            if sprite
                .and_then(|sprite| sprite.get("shape_half_size"))
                .is_some_and(|value| !value.is_null())
            {
                return Err(format!(
                    "{path}.{field}.shape_half_size: shape_half_size needs {file} version {SHAPE_HALF_SIZE_SCENE_VERSION}"
                ));
            }
        }
    }
    for (field, light) in [
        ("point_light", node.get("point_light")),
        ("spot_light", node.get("spot_light")),
        (
            "props.PointLight",
            props.and_then(|props| props.get("PointLight")),
        ),
        (
            "props.SpotLight",
            props.and_then(|props| props.get("SpotLight")),
        ),
    ] {
        if let Some(light) = light {
            check_shadow_caster_layers(light, &format!("{path}.{field}"), file, version)?;
        }
    }
    Ok(())
}

fn check_shadow_caster_layers(
    light: &Value,
    path: &str,
    file: &str,
    version: u64,
) -> Result<(), String> {
    if version < u64::from(SHADOW_CASTER_LAYERS_SCENE_VERSION)
        && light
            .get("shadow_caster_layers")
            .is_some_and(|value| !value.is_null())
    {
        return Err(format!(
            "{path}.shadow_caster_layers: shadow_caster_layers needs {file} version {SHADOW_CASTER_LAYERS_SCENE_VERSION}"
        ));
    }
    Ok(())
}

fn children(node: &Value) -> &[Value] {
    node.get("children")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
}

fn check_legacy_physics(scene: &Map<String, Value>) -> Result<(), String> {
    let Some(entities) = scene.get("entities").and_then(Value::as_array) else {
        return Ok(());
    };
    visit_nodes(
        entities,
        |entity| {
            entity
                .get("children")
                .and_then(Value::as_array)
                .map_or(&[][..], Vec::as_slice)
        },
        |entity, path| {
            for field in ["body", "collider2d", "collider3d", "character_body"] {
                if entity.get(field).is_some_and(|value| !value.is_null()) {
                    return Err(format!(
                        "{path}.{field}: physics fields need scene version {PHYSICS_SCENE_VERSION}"
                    ));
                }
            }
            Ok(())
        },
    )
}

/// Version 2 moves the sky colours out of `camera3d` and the ambient light out of
/// `directional_light` into `environment`.
fn version_1_to_2(scene: &mut Map<String, Value>) {
    let Ok(Value::Object(mut environment)) = serde_json::to_value(VERSION_1_ENVIRONMENT) else {
        unreachable!("an Environment is a JSON object of colours and numbers");
    };
    for (section, names) in [
        ("camera3d", ["sky_zenith", "sky_horizon"]),
        ("directional_light", ["sky_ambient", "ground_ambient"]),
    ] {
        if let Some(Value::Object(section)) = scene.get_mut(section) {
            for name in names {
                if let Some(value) = section.remove(name) {
                    environment.insert(name.to_owned(), value);
                }
            }
        }
    }
    scene.insert("environment".to_owned(), Value::Object(environment));
    scene.insert("version".to_owned(), Value::from(2_u32));
}

/// Version 3 removes the camera's procedural arena grid. Games supply their own grid.
fn version_2_to_3(scene: &mut Map<String, Value>) {
    if let Some(Value::Object(camera)) = scene.get_mut("camera2d") {
        camera.remove("show_grid");
    }
    scene.insert("version".to_owned(), Value::from(3_u32));
}

/// Version 4 can nest entities in `children`. A version 3 scene has a flat list, so only the
/// `id` of each entity goes. The loader never read it, and version 4 has no `id`.
fn version_3_to_4(scene: &mut Map<String, Value>) {
    if let Some(Value::Array(entities)) = scene.get_mut("entities") {
        for entity in entities.iter_mut().filter_map(Value::as_object_mut) {
            entity.remove("id");
        }
    }
    scene.insert("version".to_owned(), Value::from(4_u32));
}

/// Version 5 adds the tone map choice without changing the look of older scenes.
fn version_4_to_5(scene: &mut Map<String, Value>) {
    let post = scene
        .entry("post_process".to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    if let Value::Object(post) = post {
        post.entry("tonemap").or_insert_with(|| Value::from("aces"));
    }
    scene.insert("version".to_owned(), Value::from(5_u32));
}

/// Version 6 preserves the edge darkening that older shaders applied.
fn version_5_to_6(scene: &mut Map<String, Value>) {
    let post = scene
        .entry("post_process".to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    if let Value::Object(post) = post {
        post.entry("vignette").or_insert_with(|| Value::from(0.14));
    }
    scene.insert("version".to_owned(), Value::from(6_u32));
}

fn version_6_to_7(scene: &mut Map<String, Value>) {
    scene.insert("version".to_owned(), Value::from(7_u32));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_upgrade_writes_aces_if_post_process_is_absent() {
        for version in [1, 2, 3, 4] {
            let mut scene = serde_json::json!({"version": version});
            upgrade_scene(&mut scene).unwrap();
            assert_eq!(
                scene["post_process"],
                serde_json::json!({"tonemap": "aces", "vignette": 0.14})
            );
        }
    }

    #[test]
    fn version_4_upgrades_by_adding_only_the_new_post_process_fields() {
        let mut scene = serde_json::json!({
            "version": 4,
            "entities": [{"name": "parent", "children": [{"name": "child"}]}],
            "post_process": {"saturation": 0.5}
        });
        let mut expected = scene.clone();
        expected["version"] = serde_json::json!(SCENE_VERSION);
        expected["post_process"]["tonemap"] = serde_json::json!("aces");
        expected["post_process"]["vignette"] = serde_json::json!(0.14);

        upgrade_scene(&mut scene).unwrap();

        assert_eq!(scene, expected);
    }

    #[test]
    fn version_5_upgrades_without_changing_the_tonemap() {
        let mut scene = serde_json::json!({
            "version": 5,
            "post_process": {"tonemap": "pbr_neutral", "saturation": 0.5}
        });
        let mut expected = scene.clone();
        expected["version"] = serde_json::json!(SCENE_VERSION);
        expected["post_process"]["vignette"] = serde_json::json!(0.14);
        upgrade_scene(&mut scene).unwrap();
        assert_eq!(scene, expected);
    }

    #[test]
    fn upgrading_the_scene_json_removes_only_the_old_grid_field() {
        for version in [1, 2] {
            for enabled in [true, false] {
                let mut scene = serde_json::json!({
                    "version": version,
                    "camera2d": {"half_height": 8.0, "show_grid": enabled}
                });
                upgrade_scene(&mut scene).expect("upgrade old scene");
                assert_eq!(
                    scene["camera2d"],
                    serde_json::json!({"half_height": 8.0}),
                    "version {version}, grid enabled {enabled}"
                );
                assert_eq!(scene["version"], SCENE_VERSION);
            }
        }
    }

    #[test]
    fn the_upgrade_from_version_3_removes_the_id_of_each_entity() {
        let mut scene = serde_json::json!({
            "version": 3,
            "entities": [{ "id": 4, "name": "hero" }, { "id": 9 }]
        });

        upgrade_scene(&mut scene).expect("upgrade a version 3 scene");

        assert_eq!(
            scene,
            serde_json::json!({ "version": SCENE_VERSION, "entities": [{ "name": "hero" }, {}], "post_process": {"tonemap": "aces", "vignette": 0.14} })
        );
    }

    #[test]
    fn the_upgrade_from_version_6_only_changes_the_version() {
        let mut scene = serde_json::json!({
            "version": 6,
            "entities": [{"name": "Parent", "children": [{"name": "Child"}]}]
        });
        let mut expected = scene.clone();
        expected["version"] = Value::from(SCENE_VERSION);

        upgrade_scene(&mut scene).expect("upgrade a version 6 scene");

        assert_eq!(scene, expected);
    }
    #[test]
    fn version_18_upgrades_without_adding_a_texture_camera() {
        let mut scene = serde_json::json!({
            "version": 18,
            "entities": [{"name": "Hero", "children": [{"name": "Mesh"}]}]
        });
        let mut expected = scene.clone();
        expected["version"] = serde_json::json!(SCENE_VERSION);
        upgrade_scene(&mut scene).unwrap();
        assert_eq!(scene, expected);
    }
}
