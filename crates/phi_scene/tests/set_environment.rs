//! Tests how the command bus changes the environment of the scene.

use phi_asset::{AssetPath, AssetServer};
use phi_core::{Color, World};
use phi_scene::{
    apply_scene_command, Environment, EnvironmentPatch, SceneCommand, SceneCommandResult,
    SceneError, Sky,
};

fn set_environment(world: &mut World, patch: EnvironmentPatch) -> Environment {
    match apply_scene_command(world, SceneCommand::SetEnvironment(patch)).unwrap() {
        SceneCommandResult::EnvironmentUpdated(environment) => environment.lighting,
        other => panic!("expected EnvironmentUpdated, got {other:?}"),
    }
}

#[test]
fn a_patch_changes_its_values_and_keeps_the_others() {
    let mut world = World::new();
    world.insert_resource(Environment {
        sky_zenith: Color::rgb(0.1, 0.2, 0.3),
        ..Default::default()
    });

    let result = set_environment(
        &mut world,
        EnvironmentPatch {
            fog_color: Some(Color::rgba(0.5, 0.4, 0.3, 0.9)),
            fog_density: Some(0.04),
            ..Default::default()
        },
    );

    let expected = Environment {
        sky_zenith: Color::rgb(0.1, 0.2, 0.3),
        fog_color: Color::rgba(0.5, 0.4, 0.3, 0.9),
        fog_density: 0.04,
        ..Default::default()
    };
    assert_eq!(result, expected);
    assert_eq!(world.get_resource::<Environment>(), Some(&expected));
}

#[test]
fn each_value_of_the_environment_can_change() {
    let mut world = World::new();
    let colour = Color::rgb(0.25, 0.5, 0.75);

    let result = set_environment(
        &mut world,
        EnvironmentPatch {
            sky_zenith: Some(colour),
            sky_horizon: Some(colour),
            sky_horizon_glow: Some(colour),
            sky_ambient: Some(colour),
            ground_ambient: Some(colour),
            fog_color: Some(colour),
            fog_density: Some(0.5),
            sky_light_intensity: Some(1.5),
            sky_light_rotation: Some(0.6),
            sky_turn: Some(0.4),
            sky: None,
            sky_light_file: None,
        },
    );

    assert_eq!(
        result,
        Environment {
            sky_zenith: colour,
            sky_horizon: colour,
            sky_horizon_glow: colour,
            sky_ambient: colour,
            ground_ambient: colour,
            fog_color: colour,
            fog_density: 0.5,
            sky_light_intensity: 1.5,
            sky_light_rotation: 0.6,
            sky_turn: 0.4,
        }
    );
}

#[test]
fn a_negative_fog_density_gives_no_fog() {
    let mut world = World::new();

    let result = set_environment(
        &mut world,
        EnvironmentPatch {
            fog_density: Some(-1.0),
            ..Default::default()
        },
    );

    assert_eq!(result.fog_density, 0.0);
}

#[test]
fn a_patch_with_an_unknown_name_is_an_error() {
    let error = serde_json::from_str::<EnvironmentPatch>(r#"{ "fog_densty": 0.1 }"#)
        .unwrap_err()
        .to_string();

    assert!(error.contains("fog_densty"), "{error}");
}

/// A world with a sky material and a mesh material. It holds their loads.
fn world_with_materials() -> World {
    let reader = phi_asset::MemoryReader::default();
    for (path, kind) in [(SKY, "sky"), (STONE, "mesh")] {
        let file = serde_json::json!({ "kind": kind, "shader": SHADER });
        reader.insert(path, file.to_string().into_bytes()).unwrap();
    }
    reader
        .insert(SHADER, b"// A test shader.".to_vec())
        .unwrap();
    let mut app = phi_core::App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(phi_scene::ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold([AssetPath::new(SKY).unwrap(), AssetPath::new(STONE).unwrap()]);
    app.world
}

fn sky_patch(material: &str) -> EnvironmentPatch {
    serde_json::from_value(serde_json::json!({ "sky": { "material": material } })).unwrap()
}

const SKY: &str = "assets/materials/space-sky.mat";
const STONE: &str = "assets/materials/stone.mat";
const SHADER: &str = "assets/shaders/space.wesl";

#[test]
fn a_sky_material_that_still_loads_becomes_the_sky() {
    let mut world = world_with_materials();

    let result = apply_scene_command(&mut world, SceneCommand::SetEnvironment(sky_patch(SKY)));

    let Ok(SceneCommandResult::EnvironmentUpdated(environment)) = result else {
        panic!("expected EnvironmentUpdated, got {result:?}");
    };
    assert_eq!(
        serde_json::to_value(&*environment).unwrap()["sky"],
        serde_json::json!({ "material": SKY })
    );
    let server = world.get_resource::<AssetServer>().unwrap();
    let sky = world.get_resource::<Sky>().unwrap();
    assert_eq!(server.path(sky.material.unwrap()).unwrap().to_string(), SKY);
}

#[test]
fn a_loaded_mesh_material_as_the_sky_gives_expected_sky_and_keeps_the_environment() {
    let mut world = world_with_materials();
    let server = world.get_resource_mut::<AssetServer>().unwrap();
    server.complete_held().unwrap();
    let mut patch = sky_patch(STONE);
    patch.fog_density = Some(0.5);

    let result = apply_scene_command(&mut world, SceneCommand::SetEnvironment(patch));

    assert!(
        matches!(&result, Err(SceneError::ExpectedSky { path, .. }) if path == STONE),
        "{result:?}"
    );
    assert_eq!(
        world
            .get_resource::<Environment>()
            .copied()
            .unwrap_or_default(),
        Environment::default()
    );
    assert_eq!(
        world.get_resource::<Sky>().cloned().unwrap_or_default(),
        Sky::default()
    );
}

fn patch(value: serde_json::Value) -> Result<EnvironmentPatch, String> {
    serde_json::from_value(value).map_err(|error| error.to_string())
}

#[test]
fn a_patch_turns_the_sky_and_a_patch_with_no_turn_keeps_it() {
    let mut world = World::new();

    set_environment(
        &mut world,
        patch(serde_json::json!({ "sky_turn": 1.5 })).unwrap(),
    );
    let result = set_environment(&mut world, EnvironmentPatch::default());

    assert_eq!(result.sky_turn, 1.5);
}

#[test]
fn a_patch_with_a_turn_that_is_not_a_finite_number_is_an_error() {
    // JSON has no infinity, but a number past the range of an f32 reads as one.
    let error = patch(serde_json::json!({ "sky_turn": 1e39 })).unwrap_err();

    assert!(
        error.contains("sky_turn must be a finite number of radians"),
        "{error}"
    );
}

#[test]
fn a_command_with_a_turn_that_is_not_a_finite_number_is_an_error_and_changes_nothing() {
    let mut world = World::new();
    let patch = EnvironmentPatch {
        sky_turn: Some(f32::NAN),
        fog_density: Some(0.5),
        ..Default::default()
    };

    let error = apply_scene_command(&mut world, SceneCommand::SetEnvironment(patch)).unwrap_err();

    assert_eq!(
        error.to_string(),
        "sky_turn must be a finite number of radians, such as 1.5. It got NaN."
    );
    assert_eq!(world.get_resource::<Environment>(), None);
}
