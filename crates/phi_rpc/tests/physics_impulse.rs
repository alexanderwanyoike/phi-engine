//! An agent pushes a body with an impulse, in 2D and 3D.

#[path = "physics_tools/agent.rs"]
mod agent;
#[path = "physics_tools/game.rs"]
mod game;
#[path = "physics_tools/project.rs"]
mod project;

use agent::Agent;
use phi_core::{PauseReason, Time};
use phi_rpc::INVALID_PARAMS;
use serde_json::{json, Value};

const METHOD: &str = "physics.apply_impulse";

fn agent_with_crates(dimension: &str) -> Agent {
    Agent::with_scene(&format!("falling-{dimension}.scn"))
}

/// An impulse to the right.
fn push(dimension: &str) -> Value {
    if dimension == "2d" {
        json!([3.0, 0.0])
    } else {
        json!([3.0, 0.0, 0.0])
    }
}

fn entity(agent: &mut Agent, name: &str) -> Value {
    let scene = agent.call("scene.list", json!({}));
    let entities = scene["entities"].as_array().unwrap();
    let entity = entities.iter().find(|entity| entity["name"] == name);
    entity.unwrap().clone()
}

fn id(agent: &mut Agent, name: &str) -> u64 {
    entity(agent, name)["id"].as_u64().unwrap()
}

/// How far the first crate is to the right.
fn right(agent: &mut Agent, dimension: &str) -> f64 {
    let transform = format!("transform{dimension}");
    entity(agent, "Crate 1")[transform]["position"][0]
        .as_f64()
        .unwrap()
}

/// How far the first crate moves to the right in one step.
fn step(agent: &mut Agent, dimension: &str) -> f64 {
    let before = right(agent, dimension);
    agent.app.step_frames(1, 1.0 / 60.0);
    right(agent, dimension) - before
}

#[test]
fn an_impulse_moves_a_body_at_the_next_step() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_with_crates(dimension);
        let id = id(&mut agent, "Crate 1");
        let place = right(&mut agent, dimension);

        let answer = agent.call(METHOD, json!({ "id": id, "impulse": push(dimension) }));
        assert_eq!(answer, json!({ "kind": "updated", "id": id }));
        assert_eq!(right(&mut agent, dimension), place, "{dimension}");
        // The crate has a mass of 1, so its speed is 3 units each second.
        let moved = step(&mut agent, dimension);
        assert!((moved - 0.05).abs() < 0.001, "{dimension}: {moved}");
    }
}

#[test]
fn an_impulse_in_a_paused_game_acts_one_time_after_the_pause() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_with_crates(dimension);
        let id = id(&mut agent, "Crate 1");
        agent.app.world.resource_or_default::<Time>().paused = Some(PauseReason::Game);

        agent.call(METHOD, json!({ "id": id, "impulse": push(dimension) }));
        for _ in 0..3 {
            assert_eq!(step(&mut agent, dimension), 0.0, "{dimension}");
        }
        agent.app.world.resource_or_default::<Time>().paused = None;
        for _ in 0..3 {
            let moved = step(&mut agent, dimension);
            assert!((moved - 0.05).abs() < 0.001, "{dimension}: {moved}");
        }
    }
}

#[test]
fn a_wrong_impulse_names_the_dimension_of_the_entity() {
    for (dimension, impulse, text) in [
        (
            "2d",
            json!([0.0, 1.0, 0.0]),
            "physics.apply_impulse needs impulse with 2 numbers, because entity ID is in 2D physics. It got 3.",
        ),
        (
            "3d",
            json!([0.0, 1.0]),
            "physics.apply_impulse needs impulse with 3 numbers, because entity ID is in 3D physics. It got 2.",
        ),
    ] {
        let mut agent = agent_with_crates(dimension);
        let id = id(&mut agent, "Crate 1");
        let error = agent.error(METHOD, json!({ "id": id, "impulse": impulse }));
        assert_eq!(error.code, INVALID_PARAMS, "{}", error.message);
        assert_eq!(error.message, text.replace("ID", &id.to_string()));
    }
}

#[test]
fn an_entity_that_cannot_take_an_impulse_gives_an_error() {
    for (dimension, body) in [("2d", "2D"), ("3d", "3D")] {
        let mut agent = agent_with_crates(dimension);
        let floor = id(&mut agent, "Floor");
        let error = agent.error(METHOD, json!({ "id": floor, "impulse": push(dimension) }));
        assert_eq!(
            error.message,
            format!("entity {floor} needs a dynamic {body} body to receive an impulse")
        );

        let gone = id(&mut agent, "Crate 1");
        agent.call("scene.despawn", json!({ "id": gone }));
        let error = agent.error(METHOD, json!({ "id": gone, "impulse": push(dimension) }));
        assert_eq!(
            error.message,
            format!("entity {gone} does not exist or was despawned")
        );
    }
}

#[test]
fn an_entity_with_no_physics_gives_an_error() {
    let mut agent = agent_with_crates("2d");
    let sprite = agent.call("scene.spawn", json!({ "name": "Cloud" }))["id"].clone();
    let error = agent.error(METHOD, json!({ "id": sprite, "impulse": [0.0, 1.0] }));
    assert_eq!(
        error.message,
        format!(
            "entity {sprite} is in no physics world. physics.apply_impulse needs a dynamic body."
        )
    );
}
