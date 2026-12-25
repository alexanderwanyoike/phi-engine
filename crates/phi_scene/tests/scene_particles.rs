//! Tests that scenes and prefabs keep the `particles` field of an entity.

use std::collections::BTreeMap;
use std::time::Duration;

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_scene::{
    export_scene, load_scene_into_world, patched_emitters, Particles, PrefabDocument,
    PrefabLibrary, SceneDocument, ScenePlugin,
};
use serde_json::{json, Value};

const SPARKS: &str = "assets/effects/rift-sparks.vfx";
const GLOW: &str = "assets/images/glow.png";

fn png() -> Vec<u8> {
    let mut bytes = Vec::new();
    PngEncoder::new(&mut bytes)
        .write_image(&[255; 4], 1, 1, ExtendedColorType::Rgba8)
        .unwrap();
    bytes
}

fn app() -> App {
    let reader = MemoryReader::default();
    let effect = json!({ "emitters": [{ "name": "sparks", "lifetime": 1 }] });
    reader
        .insert(SPARKS, effect.to_string().into_bytes())
        .unwrap();
    reader.insert(GLOW, png()).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let paths = [
        AssetPath::new(SPARKS).unwrap(),
        AssetPath::new(GLOW).unwrap(),
    ];
    server.hold(paths.clone());
    server.wait_ready(&paths, Duration::from_secs(2)).unwrap();
    app
}

/// Loads `scene` and gives the exported scene, or the first error as text.
fn export_after_load(scene: Value) -> Result<Value, String> {
    let document: SceneDocument = serde_json::from_value(scene).map_err(|e| e.to_string())?;
    let mut app = app();
    load_scene_into_world(&mut app.world, &document).map_err(|e| e.to_string())?;
    let exported = export_scene(&app.world).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(exported).unwrap())
}

#[test]
fn scene_particles_field_round_trips_through_export() {
    let particles = json!({
        "effect": SPARKS,
        "playing": false,
        "seed": 7,
        "tint": [1.0, 0.5, 0.25, 1.0],
        "despawn_when_done": true,
        "emitters": { "sparks": { "rate": 64.0 } }
    });
    let exported = export_after_load(json!({
        "version": 21,
        "entities": [{ "name": "portal", "particles": particles }]
    }));
    assert_eq!(
        exported.map(|scene| (
            scene["version"].clone(),
            scene["entities"][0]["particles"].clone()
        )),
        Ok((json!(phi_scene::SCENE_VERSION), particles))
    );
}

fn exported_particles(particles: &Value) -> Result<Value, String> {
    export_after_load(json!({
        "version": 21,
        "entities": [{ "particles": particles }]
    }))
    .map(|scene| scene["entities"][0]["particles"].clone())
}

#[test]
fn export_writes_only_the_values_that_the_scene_gave() {
    let particles = json!({ "effect": SPARKS, "emitters": { "sparks": { "speed": [1.0, 2.0] } } });
    assert_eq!(exported_particles(&particles), Ok(particles));
}

#[test]
fn each_patch_field_round_trips_in_its_file_form() {
    let patch = json!({
        "emitting": false,
        "max": 32,
        "rate": 8.0,
        "rate_per_unit": 2.0,
        "bursts": [{ "time": 0.5, "count": 4 }],
        "duration": 2.0,
        "loop": true,
        "prewarm": 1.0,
        "lifetime": [0.5, 1.5],
        "emission_shape": { "kind": "ring", "radius": 2.0, "thickness": 0.5 },
        "axis": [0.0, 0.0, 1.0],
        "direction": [1.0, 0.0, 0.0],
        "spread_degrees": 30.0,
        "speed": 3.0,
        "inherit_velocity": 0.5,
        "gravity": [0.0, -9.5, 0.0],
        "drag": 0.25,
        "radial_acceleration": 1.0,
        "tangential_acceleration": -1.0,
        "size": { "start": [0.25, 0.5], "curve": [[0.0, 1.0], [1.0, 0.0]] },
        "rotation_degrees": [0.0, 90.0],
        "spin_degrees": 45.0,
        "color": [[0.0, [1.0, 0.5, 0.0, 1.0]], [1.0, [1.0, 0.0, 0.0, 0.0]]],
        "alpha": [[0.0, 1.0], [1.0, 0.0]],
        "emissive": 4.0,
        "draw": { "kind": "velocity", "stretch": 2.0 },
        "shape": "diamond",
        "flipbook": { "columns": 4, "rows": 2, "fps": 12.0, "start_frame": 1, "random_start": true },
        "blend": "add",
        "space": "world",
        "soft_distance": 0.5
    });
    let particles = json!({ "effect": SPARKS, "emitters": { "sparks": patch } });
    assert_eq!(exported_particles(&particles), Ok(particles));
}

#[test]
fn a_patch_colour_and_a_draw_kind_with_no_fields_keep_their_short_forms() {
    let patch = json!({ "color": [1.0, 0.5, 0.0, 1.0], "draw": { "kind": "ribbon" } });
    let particles = json!({ "effect": SPARKS, "emitters": { "sparks": patch } });
    assert_eq!(exported_particles(&particles), Ok(particles));
}

#[test]
fn a_patch_image_is_an_asset_of_the_scene_and_round_trips() {
    let particles = json!({
        "effect": SPARKS,
        "emitters": { "sparks": { "image": GLOW, "filter": "pixelated" } }
    });
    let scene = json!({ "version": 21, "entities": [{ "particles": particles }] });
    let document: SceneDocument = serde_json::from_value(scene).unwrap();
    assert_eq!(
        document
            .asset_paths(
                &PrefabLibrary::default(),
                &phi_scene::CollisionLayerNames::default()
            )
            .unwrap(),
        [
            AssetPath::new(GLOW).unwrap(),
            AssetPath::new(SPARKS).unwrap()
        ]
        .into_iter()
        .collect()
    );
    assert_eq!(exported_particles(&particles), Ok(particles));
}

fn read_error(particles: Value) -> String {
    serde_json::from_value::<SceneDocument>(json!({
        "version": 21,
        "entities": [{ "particles": particles }]
    }))
    .expect_err("the particles field must be an error")
    .to_string()
}

#[test]
fn an_unknown_particles_field_gives_its_json_path() {
    let error = read_error(json!({ "effect": SPARKS, "seeds": 3 }));
    assert!(
        error.contains(r#"entities[0].particles: unknown field "seeds". Did you mean "seed"?"#),
        "{error}"
    );
}

#[test]
fn an_unknown_patch_field_gives_its_json_path() {
    let error = read_error(json!({
        "effect": SPARKS,
        "emitters": { "sparks": { "spred_degrees": 3 } }
    }));
    assert!(
        error.contains(
            r#"entities[0].particles.emitters.sparks: unknown field "spred_degrees". Did you mean "spread_degrees"?"#
        ),
        "{error}"
    );
}

#[test]
fn a_patch_value_of_the_wrong_form_gives_the_effect_file_message() {
    let error = read_error(json!({
        "effect": SPARKS,
        "emitters": { "sparks": { "lifetime": "long" } }
    }));
    assert!(
        error.contains(
            "entities[0].particles.emitters.sparks.lifetime: needs a number or [min, max], such as [1.5, 2.5]."
        ),
        "{error}"
    );
}

#[test]
fn the_effect_must_be_an_effect_file() {
    let error = read_error(json!({ "effect": "assets/materials/stone.mat" }));
    assert!(error.contains("entities[0].particles.effect"), "{error}");
    assert!(error.contains("assets/materials/stone.mat"), "{error}");
}

#[test]
fn a_patch_image_draws_with_the_image_of_the_scene() {
    let document: SceneDocument = serde_json::from_value(json!({
        "version": 21,
        "entities": [{ "particles": {
            "effect": SPARKS,
            "emitters": { "sparks": { "image": GLOW } }
        } }]
    }))
    .unwrap();
    let mut app = app();
    let entity = load_scene_into_world(&mut app.world, &document).unwrap()[0];
    let particles = app.world.get_component::<Particles>(entity).unwrap();
    let server = app.world.get_resource::<AssetServer>().unwrap();
    let effect = server.get(particles.effect).unwrap();
    let (emitters, error) = patched_emitters(&app.world, entity, &effect);
    assert_eq!(error, None);
    let image = emitters[0].image_handle().unwrap();
    assert_eq!(server.path(image).unwrap().to_string(), GLOW);
}

#[test]
fn a_version_20_scene_loads_and_exports_with_no_change() {
    let entities = json!([{ "name": "lamp", "transform3d": {
        "position": [1.0, 2.0, 3.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0]
    } }]);
    let exported = export_after_load(json!({ "version": 20, "entities": entities }));
    assert_eq!(
        exported.map(|scene| (scene["version"].clone(), scene["entities"].clone())),
        Ok((json!(phi_scene::SCENE_VERSION), entities))
    );
}

const PORTAL: &str = "prefabs/portal.pfb";

/// Loads a scene with one instance of a prefab whose root plays the sparks effect.
fn export_prefab_instance(props: Value) -> Result<Value, String> {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 21,
        "root": { "particles": {
            "effect": SPARKS,
            "emitters": { "sparks": { "rate": 8.0, "speed": 1.0 } }
        } }
    }))
    .unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PORTAL.to_owned(), prefab)])).unwrap();
    let document: SceneDocument = serde_json::from_value(json!({
        "version": 21,
        "entities": [{ "prefab": PORTAL, "props": props }]
    }))
    .map_err(|e| e.to_string())?;
    let mut app = app();
    app.insert_resource(library);
    load_scene_into_world(&mut app.world, &document).map_err(|e| e.to_string())?;
    let exported = export_scene(&app.world).map_err(|e| e.to_string())?;
    Ok(serde_json::to_value(exported).unwrap()["entities"][0]["particles"].clone())
}

#[test]
fn prefab_props_change_playing_seed_tint_and_emitters() {
    let exported = export_prefab_instance(json!({ "Particles": {
        "playing": false,
        "seed": 3,
        "tint": [1.0, 0.0, 0.0, 1.0],
        "emitters": { "sparks": { "speed": 2.0 }, "smoke": { "rate": 4.0 } }
    } }));
    assert_eq!(
        exported,
        Ok(json!({
            "effect": SPARKS,
            "playing": false,
            "seed": 3,
            "tint": [1.0, 0.0, 0.0, 1.0],
            "emitters": {
                "smoke": { "rate": 4.0 },
                "sparks": { "rate": 8.0, "speed": 2.0 }
            }
        }))
    );
}

#[test]
fn prefab_props_cannot_change_the_effect() {
    let error = export_prefab_instance(json!({ "Particles": {
        "effect": "assets/effects/other.vfx"
    } }))
    .unwrap_err();
    assert!(
        error.contains(".effect is not a property of this component"),
        "{error}"
    );
}

#[test]
fn a_version_20_prefab_loads_with_no_change() {
    let root = json!({ "name": "lamp", "tag": "light", "children": [{ "name": "glow" }] });
    let prefab: PrefabDocument =
        serde_json::from_value(json!({ "version": 20, "root": root.clone() })).unwrap();
    assert_eq!(serde_json::to_value(&prefab).unwrap()["root"], root);
}

#[test]
fn a_bad_prefab_emitter_prop_gives_its_path() {
    let error = export_prefab_instance(json!({ "Particles": {
        "emitters": { "sparks": { "sped": 2.0 } }
    } }))
    .unwrap_err();
    assert!(
        error.contains(r#"emitters.sparks: unknown field "sped". Did you mean "speed"?"#),
        "{error}"
    );
}

#[test]
fn a_patch_number_past_the_f32_range_is_an_error() {
    let error = read_error(json!({
        "effect": SPARKS,
        "emitters": { "sparks": { "gravity": [0.0, -1e39, 0.0] } }
    }));
    assert!(
        error.contains(
            "entities[0].particles.emitters.sparks.gravity[1]: needs a number from -3.4e38 to 3.4e38. It got -1e39."
        ),
        "{error}"
    );
}

#[test]
fn a_prefab_emitter_prop_past_the_f32_range_is_an_error() {
    let error = export_prefab_instance(json!({ "Particles": {
        "emitters": { "sparks": { "rate": 1e39 } }
    } }))
    .unwrap_err();
    assert!(
        error.contains("emitters.sparks.rate: needs a number from -3.4e38 to 3.4e38. It got 1e39."),
        "{error}"
    );
}

#[test]
fn a_bad_tint_is_an_error() {
    for (tint, message) in [
        (
            json!([-1.0, 0.0, 0.0, 1.0]),
            "entities[0].particles.tint: needs colour values of 0 or more. It got -1.",
        ),
        (
            json!([1.0, 1.0, 1.0, 2.0]),
            "entities[0].particles.tint: needs an alpha from 0 to 1. It got 2.",
        ),
        (
            json!([1e39, 0.0, 0.0, 1.0]),
            "entities[0].particles.tint[0]: needs a number from -3.4e38 to 3.4e38. It got 1e39.",
        ),
    ] {
        let error = read_error(json!({ "effect": SPARKS, "tint": tint }));
        assert!(error.contains(message), "{error}");
    }
}

#[test]
fn a_bad_prefab_tint_prop_is_an_error() {
    let error = export_prefab_instance(json!({ "Particles": { "tint": [0.0, -2.0, 0.0, 1.0] } }))
        .unwrap_err();
    assert!(
        error.contains("tint: needs colour values of 0 or more. It got -2."),
        "{error}"
    );
}

#[test]
fn a_bad_patch_in_a_prefab_file_gives_one_path() {
    let error = serde_json::from_value::<PrefabDocument>(json!({
        "version": 21,
        "root": { "particles": {
            "effect": SPARKS,
            "emitters": { "sparks": { "gravity": [0.0, -1e39, 0.0] } }
        } }
    }))
    .unwrap_err()
    .to_string();
    assert!(
        error.contains(
            "root.particles.emitters.sparks.gravity[1]: needs a number from -3.4e38 to 3.4e38. It got -1e39."
        ),
        "{error}"
    );
}

#[test]
fn prefab_props_quote_a_key_with_a_dot_in_the_path_of_an_error() {
    let error = export_prefab_instance(json!({ "Particles": {
        "emitters": { "spark.trail": { "rate": "fast" } }
    } }))
    .unwrap_err();
    assert!(
        error.contains(r#".emitters["spark.trail"].rate: invalid type"#),
        "{error}"
    );
}
