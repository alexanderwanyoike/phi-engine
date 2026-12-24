//! An agent reads and changes the physics settings of a game that runs.

#[path = "physics_tools/agent.rs"]
mod agent;
#[path = "physics_tools/game.rs"]
mod game;
#[path = "physics_tools/project.rs"]
mod project;

use agent::Agent;
use phi_core::{App, Entity, Transform2D, Transform3D};
use phi_rpc::INVALID_PARAMS;
use phi_scene::{render_world_transform_2d, render_world_transform_3d};
use serde_json::{json, Value};

const HALF_STEP: f32 = 1.0 / 120.0;

fn agent_with_crates(dimension: &str) -> Agent {
    Agent::with_scene(&format!("falling-{dimension}.scn"))
}

fn crate_1(agent: &mut Agent) -> Entity {
    let scene = agent.call("scene.list", json!({}));
    let entities = scene["entities"].as_array().unwrap();
    let entity = entities.iter().find(|entity| entity["name"] == "Crate 1");
    Entity::from_u64(entity.unwrap()["id"].as_u64().unwrap())
}

/// The height of the crate after the last step.
fn simulated_height(agent: &Agent, dimension: &str, entity: Entity) -> f32 {
    let world = &agent.app.world;
    if dimension == "2d" {
        let transform = world.get_component::<Transform2D>(entity).unwrap();
        transform.position.y
    } else {
        let transform = world.get_component::<Transform3D>(entity).unwrap();
        transform.position.y
    }
}

/// The height of the crate in the picture.
fn drawn_height(agent: &Agent, dimension: &str, entity: Entity) -> f32 {
    let world = &agent.app.world;
    if dimension == "2d" {
        let transform = render_world_transform_2d(world, entity).unwrap();
        transform.affine.translation.y
    } else {
        let transform = render_world_transform_3d(world, entity).unwrap();
        transform.0.translation.y
    }
}

#[test]
fn a_change_gives_all_settings_and_keeps_the_other_values() {
    let mut agent = agent_with_crates("2d");
    let before = agent.call("physics.settings", json!({}));
    assert_eq!(before["debug_view"], false);
    assert_eq!(before["interpolation"], true);
    assert_eq!(before["layers"], json!(["default", "walls"]));

    let after = agent.call(
        "physics.set_settings",
        json!({ "gravity_2d": [0.5, -20.0], "interpolation": false }),
    );
    let mut expected = before;
    expected["gravity_2d"] = json!([0.5, -20.0]);
    expected["interpolation"] = json!(false);
    assert_eq!(after, expected);
    assert_eq!(agent.call("physics.settings", json!({})), expected);
}

#[test]
fn a_new_gravity_changes_the_fall_in_its_own_dimension() {
    for (dimension, own, other) in [
        (
            "2d",
            json!({ "gravity_2d": [0.0, 5.0] }),
            json!({ "gravity": [0.0, 5.0, 0.0] }),
        ),
        (
            "3d",
            json!({ "gravity": [0.0, 5.0, 0.0] }),
            json!({ "gravity_2d": [0.0, 5.0] }),
        ),
    ] {
        for (change, goes_up) in [(own, true), (other, false)] {
            let mut agent = agent_with_crates(dimension);
            let entity = crate_1(&mut agent);
            let start = drawn_height(&agent, dimension, entity);
            agent.call("physics.set_settings", change);
            agent.app.step_frames(10, 1.0 / 60.0);
            let height = drawn_height(&agent, dimension, entity);
            assert_eq!(height > start, goes_up, "{dimension}: {start} to {height}");
        }
    }
}

#[test]
fn a_new_gravity_moves_a_crate_that_sleeps() {
    for (dimension, up) in [
        ("2d", json!({ "gravity_2d": [0.0, 5.0] })),
        ("3d", json!({ "gravity": [0.0, 5.0, 0.0] })),
    ] {
        let mut agent = agent_with_crates(dimension);
        let entity = crate_1(&mut agent);
        agent.app.step_frames(600, 1.0 / 60.0);
        let rest = simulated_height(&agent, dimension, entity);
        agent.call("physics.set_settings", up);
        agent.app.step_frames(60, 1.0 / 60.0);
        let height = simulated_height(&agent, dimension, entity);
        assert!(height > rest + 1.0, "{dimension}: {rest} to {height}");
    }
}

#[test]
fn a_wrong_value_changes_nothing() {
    let mut agent = agent_with_crates("3d");
    let before = agent.call("physics.settings", json!({}));
    for (wrong, text) in [
        (
            json!({}),
            "physics.set_settings needs gravity, gravity_2d, interpolation or debug_view, such as { \"debug_view\": true }.",
        ),
        (
            json!({ "debug_view": true, "gravity": [0.0, 1e300, 0.0] }),
            "physics.set_settings: gravity must be finite",
        ),
        (
            json!({ "debug_view": true, "gravity_2d": [0.0, 1.0, 0.0] }),
            "invalid physics.set_settings params: /gravity_2d",
        ),
        (
            json!({ "debug_view": true, "layers": ["default"] }),
            "invalid physics.set_settings params: arguments contains unlisted argument(s): layers.",
        ),
    ] {
        let error = agent.error("physics.set_settings", wrong);
        assert_eq!(error.code, INVALID_PARAMS, "{}", error.message);
        assert!(error.message.starts_with(text), "{}", error.message);
        assert_eq!(agent.call("physics.settings", json!({})), before);
    }
}

#[test]
fn a_game_without_physics_gives_an_error() {
    let mut agent = Agent::new(App::new());
    for (method, params) in [
        ("physics.settings", json!({})),
        ("physics.set_settings", json!({ "debug_view": true })),
    ] {
        assert_eq!(
            agent.error(method, params).message,
            format!("{method} needs physics, but this game has none.")
        );
    }
}

#[test]
fn a_body_does_not_jump_when_the_interpolation_goes_off_and_on() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_with_crates(dimension);
        let entity = crate_1(&mut agent);
        let mut height = drawn_height(&agent, dimension, entity);
        // The crate does not reach the floor in these frames.
        for frame in 0..44 {
            let interpolation: Option<Value> = match frame {
                10 => Some(json!(false)),
                25 => Some(json!(true)),
                _ => None,
            };
            if let Some(on) = interpolation {
                agent.call("physics.set_settings", json!({ "interpolation": on }));
            }
            agent.app.step_frames(1, HALF_STEP);
            let next = drawn_height(&agent, dimension, entity);
            assert!(
                next <= height,
                "{dimension} goes back in frame {frame}: {height} to {next}"
            );
            assert!(
                height - next < 0.08,
                "{dimension} jumps in frame {frame}: {height} to {next}"
            );
            // The picture is behind the falling body after a step with the interpolation on.
            let is_behind = next > simulated_height(&agent, dimension, entity);
            match frame {
                2..10 | 27.. => assert!(is_behind, "{dimension}: frame {frame} is not blended"),
                10..25 => assert!(!is_behind, "{dimension}: frame {frame} is blended"),
                _ => {}
            }
            height = next;
        }
    }
}
