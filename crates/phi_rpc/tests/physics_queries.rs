//! An agent asks the physics world what is at a place. The game has no scripts.

#[path = "physics_tools/agent.rs"]
mod agent;
#[path = "physics_tools/cases.rs"]
mod cases;
#[path = "physics_tools/game.rs"]
mod game;
#[path = "physics_tools/project.rs"]
mod project;

use agent::Agent;
use phi_core::{App, PauseReason, Time};
use phi_rpc::INVALID_PARAMS;
use serde_json::{json, Value};

fn agent_at_the_wall(dimension: &str) -> Agent {
    Agent::with_scene(&format!("scene-{dimension}.scn"))
}

/// A ray to the right from the left side of the Wall.
fn ray(dimension: &str) -> Value {
    json!({
        "dimension": dimension,
        "from": vector(dimension, 0.0, 1.0),
        "direction": vector(dimension, 1.0, 0.0),
        "max_distance": 8.0
    })
}

fn vector(dimension: &str, x: f32, y: f32) -> Value {
    if dimension == "2d" {
        json!([x, y])
    } else {
        json!([x, y, 0.0])
    }
}

/// `value` with the fields of `other` in place of its own.
fn with(mut value: Value, other: Value) -> Value {
    for (field, other) in other.as_object().unwrap() {
        value[field] = other.clone();
    }
    value
}

#[test]
fn a_ray_hits_a_collider_of_a_scene_that_loaded_a_moment_ago() {
    for dimension in ["2d", "3d"] {
        let hit = agent_at_the_wall(dimension).call("physics.ray_cast", ray(dimension));
        assert_eq!(hit["hit"]["name"], "Wall", "{dimension}: {hit}");
    }
}

#[test]
fn a_ray_sees_an_update_and_a_despawn_with_no_frame_between() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_at_the_wall(dimension);
        let only_wall = with(ray(dimension), json!({ "mask": ["walls"] }));
        let wall = agent.call("physics.ray_cast", only_wall.clone())["hit"]["id"].clone();

        agent.call("scene.update", json!({ "id": wall, "x": 5.5, "y": 10.0 }));
        let old_place = agent.call("physics.ray_cast", only_wall.clone());
        assert_eq!(old_place, json!({ "hit": null }), "{dimension}");
        let from = json!({ "from": vector(dimension, 0.0, 10.0) });
        let new_ray = with(only_wall, from);
        let new_place = agent.call("physics.ray_cast", new_ray.clone());
        assert_eq!(new_place["hit"]["id"], wall, "{dimension}");
        assert_eq!(new_place["hit"]["distance"], 5.0, "{dimension}");

        agent.call("scene.despawn", json!({ "id": wall }));
        let gone = agent.call("physics.ray_cast", new_ray);
        assert_eq!(gone, json!({ "hit": null }), "{dimension}");
    }
}

#[test]
fn a_ray_sees_an_update_while_the_game_is_paused() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_at_the_wall(dimension);
        let wall = agent.call("physics.ray_cast", ray(dimension))["hit"]["id"].clone();
        agent.app.world.resource_or_default::<Time>().paused = Some(PauseReason::Game);
        agent.app.step_frames(5, 1.0 / 60.0);

        agent.call("scene.update", json!({ "id": wall, "x": 4.5 }));
        let hit = agent.call("physics.ray_cast", ray(dimension));
        assert_eq!(hit["hit"]["distance"], 4.0, "{dimension}: {hit}");
    }
}

/// Steps the crates of the falling scene onto the floor and gives the scene after each step.
fn falling_crates(dimension: &str, with_queries: bool) -> Vec<Value> {
    let mut agent = Agent::with_scene(&format!("falling-{dimension}.scn"));
    (0..180)
        .map(|_| {
            if with_queries {
                let down = json!({
                    "from": vector(dimension, 0.0, 8.0),
                    "direction": vector(dimension, 0.0, -1.0)
                });
                let hit = agent.call("physics.ray_cast", with(ray(dimension), down));
                assert!(hit["hit"].is_object(), "{dimension}: {hit}");
            }
            agent.call("playtest.step", json!({ "count": 1 }));
            agent.call("scene.list", json!({}))
        })
        .collect()
}

#[test]
fn a_query_between_two_steps_does_not_change_the_simulation() {
    for dimension in ["2d", "3d"] {
        let alone = falling_crates(dimension, false);
        assert_ne!(alone[0], alone[60], "{dimension}: no crate falls");
        assert!(alone == falling_crates(dimension, true), "{dimension}");
    }
}

#[test]
fn each_case_gives_its_answer() {
    for case in cases::all() {
        let mut agent = Agent::with_scene(case["scene"].as_str().unwrap());
        let method = case["method"].as_str().unwrap();
        let answer = agent.call(method, case["params"].clone());
        cases::assert_same(&answer, &case["answer"], &case["params"]);
    }
}

#[test]
fn a_wrong_vector_of_a_ray_gives_an_error_that_names_the_method() {
    let cases = [
        (
            "2d",
            json!({ "from": [0.0, 1.0, 0.0] }),
            "physics.ray_cast with dimension 2d needs from with 2 numbers. It got 3.",
        ),
        (
            "3d",
            json!({ "direction": [1.0, 0.0] }),
            "physics.ray_cast with dimension 3d needs direction with 3 numbers. It got 2.",
        ),
        (
            "2d",
            json!({ "from": [0.0] }),
            "invalid physics.ray_cast params: /from",
        ),
        (
            "2d",
            json!({ "direction": [0.0, 0.0] }),
            "physics.ray_cast needs a finite nonzero direction, such as",
        ),
        (
            "3d",
            json!({ "from": [1e300, 0.0, 0.0] }),
            "physics.ray_cast needs a finite origin, such as",
        ),
        (
            "2d",
            json!({ "max_distance": 1e300 }),
            "physics.ray_cast needs a finite distance of 0 or more, such as 10.",
        ),
        (
            "3d",
            json!({ "mask": ["lava"] }),
            "physics.ray_cast mask has an unknown layer \"lava\".",
        ),
    ];
    for (dimension, wrong, text) in cases {
        let error =
            agent_at_the_wall(dimension).error("physics.ray_cast", with(ray(dimension), wrong));
        assert_eq!(error.code, INVALID_PARAMS, "{}", error.message);
        assert!(error.message.starts_with(text), "{}", error.message);
    }
}

#[test]
fn a_wrong_position_of_an_overlap_gives_an_error_that_names_the_method() {
    let cases = [
        (
            json!([0.0, 1.0]),
            "physics.overlap with dimension 3d needs position with 3 numbers. It got 2.",
        ),
        (
            json!([1e300, 0.0, 0.0]),
            "physics.overlap needs a finite origin, such as",
        ),
    ];
    for (position, text) in cases {
        let params = json!({ "dimension": "3d", "shape": { "box": {} }, "position": position });
        let error = agent_at_the_wall("3d").error("physics.overlap", params);
        assert_eq!(error.code, INVALID_PARAMS, "{}", error.message);
        assert!(error.message.starts_with(text), "{}", error.message);
    }
}

#[test]
fn a_wrong_shape_gives_an_error_that_names_the_method() {
    let cases = [
        (
            "2d",
            json!({ "sphere": { "radius": 1.0 } }),
            "physics.shape_cast with dimension 2d got a wrong shape: unknown variant `sphere`, expected one of `rectangle`, `circle`, `capsule`, `polygon`",
        ),
        (
            "3d",
            json!({ "sphere": { "radius": -1.0 } }),
            "physics.shape_cast.collider3d.shape.sphere.radius: ",
        ),
    ];
    for (dimension, shape, text) in cases {
        let wrong = with(ray(dimension), json!({ "shape": shape }));
        let error = agent_at_the_wall(dimension).error("physics.shape_cast", wrong);
        assert_eq!(error.code, INVALID_PARAMS, "{}", error.message);
        assert!(error.message.starts_with(text), "{}", error.message);
    }
}

#[test]
fn an_excluded_entity_must_exist() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_at_the_wall(dimension);
        let wall = agent.call("physics.ray_cast", ray(dimension))["hit"]["id"].clone();
        let wrong = with(ray(dimension), json!({ "exclude": [wall, 4000] }));
        let error = agent.error("physics.ray_cast", wrong);
        assert_eq!(error.message, "entity 4000 does not exist or was despawned");
    }
}

#[test]
fn a_game_without_the_physics_of_a_dimension_gives_an_error() {
    let mut agent = Agent::new(App::new());
    for dimension in ["2d", "3d"] {
        assert_eq!(
            agent.error("physics.ray_cast", ray(dimension)).message,
            format!("physics.ray_cast needs {dimension} physics, but this game has none.")
        );
    }
}
