//! Tests how the command bus changes the environment of the scene.

use phi_core::{Color, World};
use phi_scene::{
    apply_scene_command, Environment, EnvironmentPatch, SceneCommand, SceneCommandResult,
};

fn set_environment(world: &mut World, patch: EnvironmentPatch) -> Environment {
    match apply_scene_command(world, SceneCommand::SetEnvironment(patch)).unwrap() {
        SceneCommandResult::EnvironmentUpdated(environment) => environment,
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
            procedural_sky: Some(true),
            sky_zenith: Some(colour),
            sky_horizon: Some(colour),
            sky_horizon_glow: Some(colour),
            sky_ambient: Some(colour),
            ground_ambient: Some(colour),
            fog_color: Some(colour),
            fog_density: Some(0.5),
            sky_light_intensity: Some(1.5),
            sky_light_rotation: Some(0.6),
        },
    );

    assert_eq!(
        result,
        Environment {
            procedural_sky: true,
            sky_zenith: colour,
            sky_horizon: colour,
            sky_horizon_glow: colour,
            sky_ambient: colour,
            ground_ambient: colour,
            fog_color: colour,
            fog_density: 0.5,
            sky_light_intensity: 1.5,
            sky_light_rotation: 0.6,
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
