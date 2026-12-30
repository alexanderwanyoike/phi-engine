//! An agent adds, changes and removes the character body of an entity.

#[path = "physics_tools/agent.rs"]
mod agent;
#[path = "physics_tools/game.rs"]
mod game;
#[path = "physics_tools/project.rs"]
mod project;

use agent::Agent;
use phi_rpc::INVALID_PARAMS;
use serde_json::{json, Value};

const METHOD: &str = "physics.set_character_body";

fn agent_with_crates(dimension: &str) -> Agent {
    Agent::with_scene(&format!("falling-{dimension}.scn"))
}

fn named(agent: &mut Agent, method: &str, name: &str) -> Value {
    let scene = agent.call(method, json!({}));
    let entities = scene["entities"].as_array().unwrap();
    let entity = entities.iter().find(|entity| entity["name"] == name);
    entity.unwrap().clone()
}

fn id(agent: &mut Agent, name: &str) -> u64 {
    named(agent, "scene.list", name)["id"].as_u64().unwrap()
}

fn set(agent: &mut Agent, id: u64, character: Value) {
    let answer = agent.call(METHOD, json!({ "id": id, "character_body": character }));
    assert_eq!(answer, json!({ "kind": "updated", "id": id }));
}

#[test]
fn a_character_body_is_added_changed_and_removed() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_with_crates(dimension);
        let floor = id(&mut agent, "Floor");
        set(&mut agent, floor, json!({ "max_step_height": 0.5 }));
        // A field that the call does not give keeps its value.
        set(&mut agent, floor, json!({ "floor_snap_length": 0.25 }));
        for method in ["scene.list", "scene.export"] {
            let character = &named(&mut agent, method, "Floor")["character_body"];
            assert_eq!(character["max_step_height"], 0.5, "{dimension}");
            assert_eq!(character["floor_snap_length"], 0.25, "{dimension}");
            assert_eq!(character["min_step_width"], json!(0.1_f32), "{dimension}");
        }
        for _ in 0..2 {
            set(&mut agent, floor, Value::Null);
            for method in ["scene.list", "scene.export"] {
                let floor = named(&mut agent, method, "Floor");
                assert_eq!(floor.get("character_body"), None, "{dimension}");
            }
        }
    }
}

#[test]
fn a_body_becomes_a_character_body_in_two_calls() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_with_crates(dimension);
        let crate_1 = id(&mut agent, "Crate 1");
        let params = json!({ "id": crate_1, "character_body": {} });
        let error = agent.error(METHOD, params.clone());
        assert_eq!(error.code, INVALID_PARAMS);
        assert_eq!(
            error.message,
            format!("entity {crate_1}.character_body: a character body cannot share an entity with a body")
        );
        agent.app.step_frames(10, 1.0 / 60.0);
        let transform = format!("transform{dimension}");
        let place = named(&mut agent, "scene.list", "Crate 1")[&transform].clone();
        agent.call("physics.set_body", json!({ "id": crate_1, "body": null }));
        agent.call(METHOD, params);
        // Physics does not move a character body.
        agent.app.step_frames(10, 1.0 / 60.0);
        let crate_now = named(&mut agent, "scene.list", "Crate 1");
        assert_eq!(crate_now[&transform], place, "{dimension}");

        let collider = json!({ "id": crate_1, "dimension": dimension, "collider": null });
        let error = agent.error("physics.set_collider", collider);
        assert_eq!(
            error.message,
            format!("entity {crate_1}.character_body: a character body needs a collider")
        );
    }
}

#[test]
fn a_refused_character_body_leaves_the_entity_as_it_was() {
    let mut agent = agent_with_crates("2d");
    let floor = id(&mut agent, "Floor");
    set(&mut agent, floor, json!({}));
    let before = named(&mut agent, "scene.list", "Floor");
    for (character, text) in [
        (
            json!({ "safe_margin": 0.0 }),
            format!("entity {floor}.character_body.safe_margin: "),
        ),
        (
            json!({ "step_height": 0.5 }),
            format!("{METHOD}: unknown field `step_height`"),
        ),
    ] {
        let params = json!({ "id": floor, "character_body": character });
        let error = agent.error(METHOD, params);
        assert_eq!(error.code, INVALID_PARAMS, "{}", error.message);
        assert!(error.message.starts_with(&text), "{}", error.message);
        assert_eq!(named(&mut agent, "scene.list", "Floor"), before);
    }
}

#[test]
fn only_null_removes_a_character_body() {
    let mut agent = agent_with_crates("3d");
    let floor = id(&mut agent, "Floor");
    set(&mut agent, floor, json!({}));
    let before = named(&mut agent, "scene.list", "Floor");
    let wrong = [json!("on"), json!(5), json!([]), json!(true), json!("{}")];
    let calls = wrong
        .into_iter()
        .map(|value| json!({ "id": floor, "character_body": value }))
        .chain([json!({ "id": floor })]);
    for params in calls {
        let error = agent.error(METHOD, params.clone());
        assert_eq!(error.code, INVALID_PARAMS, "{params}: {}", error.message);
        assert_eq!(named(&mut agent, "scene.list", "Floor"), before, "{params}");
    }
}

#[test]
fn a_character_floats_and_keeps_its_other_fields() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_with_crates(dimension);
        let floor = id(&mut agent, "Floor");
        set(&mut agent, floor, json!({ "max_step_height": 0.5 }));
        let character = &named(&mut agent, "scene.list", "Floor")["character_body"];
        assert_eq!(character["motion_mode"], "grounded", "{dimension}");
        set(&mut agent, floor, json!({ "motion_mode": "floating" }));
        set(&mut agent, floor, json!({ "floor_snap_length": 0.25 }));
        for method in ["scene.list", "scene.export"] {
            let character = &named(&mut agent, method, "Floor")["character_body"];
            assert_eq!(character["motion_mode"], "floating", "{dimension}");
            assert_eq!(character["max_step_height"], 0.5, "{dimension}");
            assert_eq!(character["floor_snap_length"], 0.25, "{dimension}");
        }
    }
}

#[test]
fn a_wrong_motion_mode_names_the_two_modes_and_changes_nothing() {
    let mut agent = agent_with_crates("2d");
    let floor = id(&mut agent, "Floor");
    set(&mut agent, floor, json!({}));
    let before = named(&mut agent, "scene.list", "Floor");
    let params = json!({ "id": floor, "character_body": { "motion_mode": "flying" } });
    let error = agent.error(METHOD, params);
    assert_eq!(error.code, INVALID_PARAMS, "{}", error.message);
    assert!(
        error
            .message
            .contains("unknown variant `flying`, expected `grounded` or `floating`"),
        "{}",
        error.message
    );
    assert_eq!(named(&mut agent, "scene.list", "Floor"), before);
}
