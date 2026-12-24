//! An agent adds, changes and removes the body and the collider of an entity.

#[path = "physics_tools/agent.rs"]
mod agent;
#[path = "physics_tools/game.rs"]
mod game;
#[path = "physics_tools/project.rs"]
mod project;

use agent::Agent;
use phi_core::Entity;
use phi_rpc::INVALID_PARAMS;
use phi_scene::{render_world_transform_2d, render_world_transform_3d};
use serde_json::{json, Value};

const SET_BODY: &str = "physics.set_body";
const SET_COLLIDER: &str = "physics.set_collider";

fn agent_with_crates(dimension: &str) -> Agent {
    Agent::with_scene(&format!("falling-{dimension}.scn"))
}

fn entity(agent: &mut Agent, name: &str) -> Value {
    named(&agent.call("scene.list", json!({})), name)
}

/// The root entity of the file that `scene.export` writes.
fn exported(agent: &mut Agent, name: &str) -> Value {
    named(&agent.call("scene.export", json!({})), name)
}

fn named(scene: &Value, name: &str) -> Value {
    let entities = scene["entities"].as_array().unwrap();
    let entity = entities.iter().find(|entity| entity["name"] == name);
    entity.unwrap().clone()
}

fn id(agent: &mut Agent, name: &str) -> u64 {
    entity(agent, name)["id"].as_u64().unwrap()
}

fn set_body(agent: &mut Agent, id: u64, body: Value) {
    let answer = agent.call(SET_BODY, json!({ "id": id, "body": body }));
    assert_eq!(answer, json!({ "kind": "updated", "id": id }));
}

fn collider(id: u64, dimension: &str, collider: Value) -> Value {
    json!({ "id": id, "dimension": dimension, "collider": collider })
}

fn set_collider(agent: &mut Agent, id: u64, dimension: &str, value: Value) {
    let answer = agent.call(SET_COLLIDER, collider(id, dimension, value));
    assert_eq!(answer, json!({ "kind": "updated", "id": id }));
}

fn round(dimension: &str, radius: f32) -> Value {
    if dimension == "2d" {
        json!({ "circle": { "radius": radius } })
    } else {
        json!({ "sphere": { "radius": radius } })
    }
}

fn height(agent: &mut Agent, dimension: &str, name: &str) -> f64 {
    let transform = format!("transform{dimension}");
    entity(agent, name)[transform]["position"][1]
        .as_f64()
        .unwrap()
}

/// The height of the entity in the picture.
fn drawn_height(agent: &Agent, dimension: &str, id: u64) -> f64 {
    let world = &agent.app.world;
    let entity = Entity::from_u64(id);
    let height = if dimension == "2d" {
        let transform = render_world_transform_2d(world, entity).unwrap();
        transform.affine.translation.y
    } else {
        let transform = render_world_transform_3d(world, entity).unwrap();
        transform.0.translation.y
    };
    f64::from(height)
}

#[test]
fn a_body_is_added_changed_and_removed() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_with_crates(dimension);
        let floor = id(&mut agent, "Floor");
        for (change, expected) in [
            (
                json!({ "kind": "kinematic", "gravity_scale": 0.5 }),
                json!({ "kind": "kinematic", "gravity_scale": 0.5, "linear_damping": 0.0 }),
            ),
            // A field that the call does not give keeps its value.
            (
                json!({ "linear_damping": 0.25 }),
                json!({ "kind": "kinematic", "gravity_scale": 0.5, "linear_damping": 0.25 }),
            ),
        ] {
            set_body(&mut agent, floor, change);
            for body in [entity(&mut agent, "Floor"), exported(&mut agent, "Floor")] {
                for (field, value) in expected.as_object().unwrap() {
                    assert_eq!(&body["body"][field], value, "{dimension}: {field}");
                }
            }
        }
        // The second call removes a body that is not there.
        for _ in 0..2 {
            set_body(&mut agent, floor, Value::Null);
            assert_eq!(entity(&mut agent, "Floor").get("body"), None);
            assert_eq!(exported(&mut agent, "Floor").get("body"), None);
        }
    }
}

#[test]
fn a_collider_is_added_changed_and_removed() {
    for dimension in ["2d", "3d"] {
        let field = format!("collider{dimension}");
        let mut agent = agent_with_crates(dimension);
        let floor = id(&mut agent, "Floor");
        set_collider(&mut agent, floor, dimension, Value::Null);
        assert_eq!(entity(&mut agent, "Floor").get(&field), None);
        assert_eq!(exported(&mut agent, "Floor").get(&field), None);

        let shape = round(dimension, 0.75);
        for change in [
            json!({ "shape": shape, "layers": ["walls"] }),
            json!({ "sensor": true }),
        ] {
            set_collider(&mut agent, floor, dimension, change);
        }
        for floor in [entity(&mut agent, "Floor"), exported(&mut agent, "Floor")] {
            assert_eq!(floor[&field]["shape"], shape);
            assert_eq!(floor[&field]["layers"], json!(["walls"]));
            assert_eq!(floor[&field]["sensor"], true);
            assert_eq!(floor[&field]["friction"], 0.5);
        }
    }
}

#[test]
fn a_ray_finds_a_new_collider_with_no_frame_between() {
    for (dimension, position, from, direction) in [
        (
            "2d",
            json!({ "x": 20.0 }),
            json!([20.0, 5.0]),
            json!([0.0, -1.0]),
        ),
        (
            "3d",
            json!({ "x": 20.0 }),
            json!([20.0, 5.0, 0.0]),
            json!([0.0, -1.0, 0.0]),
        ),
    ] {
        let mut agent = agent_with_crates(dimension);
        let ray = json!({
            "dimension": dimension, "from": from, "direction": direction, "max_distance": 10.0
        });
        let spawn = if dimension == "2d" {
            "scene.spawn"
        } else {
            "scene.spawn3d"
        };
        let ball = agent.call(spawn, json!({ "name": "Ball" }))["id"]
            .as_u64()
            .unwrap();
        let mut change = position;
        change["id"] = json!(ball);
        agent.call("scene.update", change);
        assert_eq!(
            agent.call("physics.ray_cast", ray.clone())["hit"],
            Value::Null
        );

        set_collider(
            &mut agent,
            ball,
            dimension,
            json!({ "shape": round(dimension, 0.5) }),
        );
        let hit = agent.call("physics.ray_cast", ray.clone())["hit"].clone();
        assert_eq!(hit["id"], ball, "{dimension}");

        set_collider(&mut agent, ball, dimension, Value::Null);
        assert_eq!(agent.call("physics.ray_cast", ray)["hit"], Value::Null);
    }
}

#[test]
fn a_refused_change_leaves_the_entity_as_it_was() {
    for (dimension, other, wrong_dimension) in [
        (
            "2d",
            "3d",
            "collider3d: a 2D entity cannot use a 3D collider",
        ),
        (
            "3d",
            "2d",
            "collider2d: a 3D entity cannot use a 2D collider",
        ),
    ] {
        let shape = if dimension == "2d" {
            "circle"
        } else {
            "sphere"
        };
        let mut agent = agent_with_crates(dimension);
        let crate_1 = id(&mut agent, "Crate 1");
        let before = entity(&mut agent, "Crate 1");
        for (method, params, text) in [
            (
                SET_BODY,
                json!({ "id": crate_1, "body": { "linear_damping": -1.0 } }),
                format!("entity {crate_1}.body.linear_damping: the value must be finite and at least zero"),
            ),
            (
                SET_BODY,
                json!({ "id": crate_1, "body": { "mass": 2.0 } }),
                "physics.set_body: unknown field `mass`".to_owned(),
            ),
            (
                SET_COLLIDER,
                collider(crate_1, dimension, json!({ "shape": round(dimension, 0.0) })),
                format!("entity {crate_1}.collider{dimension}.shape.{shape}.radius: the size must be positive and finite"),
            ),
            (
                SET_COLLIDER,
                collider(crate_1, dimension, json!({ "shape": { shape: { "raduis": 0.5 } } })),
                "physics.set_collider: unknown field `raduis`".to_owned(),
            ),
            (
                SET_COLLIDER,
                collider(crate_1, dimension, json!({ "layers": ["lava"] })),
                format!("entity {crate_1}.collider{dimension}.layers[0]: unknown collision layer \"lava\""),
            ),
        ] {
            let error = agent.error(method, params);
            assert_eq!(error.code, INVALID_PARAMS, "{}", error.message);
            assert!(error.message.starts_with(&text), "{}", error.message);
            assert_eq!(entity(&mut agent, "Crate 1"), before);
        }

        set_collider(&mut agent, crate_1, dimension, Value::Null);
        let error = agent.error(SET_COLLIDER, collider(crate_1, other, json!({})));
        assert_eq!(error.message, format!("entity {crate_1}.{wrong_dimension}"));
    }
}

#[test]
fn only_null_removes_a_component() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_with_crates(dimension);
        let crate_1 = id(&mut agent, "Crate 1");
        let before = entity(&mut agent, "Crate 1");
        for (method, field, object) in [
            (SET_BODY, "body", r#"{"kind":"static"}"#),
            (SET_COLLIDER, "collider", r#"{"sensor":true}"#),
        ] {
            let mut params = json!({ "id": crate_1 });
            if method == SET_COLLIDER {
                params["dimension"] = json!(dimension);
            }
            let wrong = [
                json!("dynamic"),
                json!(5),
                json!([]),
                json!(true),
                json!(object),
            ];
            for value in wrong.into_iter().map(Some).chain([None]) {
                let mut params = params.clone();
                if let Some(value) = &value {
                    params[field] = value.clone();
                }
                let error = agent.error(method, params);
                assert_eq!(error.code, INVALID_PARAMS, "{value:?}: {}", error.message);
                for name in [method, field] {
                    assert!(error.message.contains(name), "{value:?}: {}", error.message);
                }
                assert_eq!(entity(&mut agent, "Crate 1"), before, "{value:?}");
            }
        }
    }
}

#[test]
fn an_entity_that_a_despawn_removed_gives_an_error() {
    let mut agent = agent_with_crates("2d");
    let gone = id(&mut agent, "Crate 1");
    agent.call("scene.despawn", json!({ "id": gone }));
    for (method, params) in [
        (SET_BODY, json!({ "id": gone, "body": {} })),
        (SET_COLLIDER, collider(gone, "2d", json!({}))),
    ] {
        assert_eq!(
            agent.error(method, params).message,
            format!("entity {gone} does not exist or was despawned")
        );
    }
}

#[test]
fn a_body_can_go_away_while_an_impulse_waits_for_it() {
    for (dimension, impulse) in [("2d", json!([0.0, 9.0])), ("3d", json!([0.0, 9.0, 0.0]))] {
        let mut agent = agent_with_crates(dimension);
        let crate_1 = id(&mut agent, "Crate 1");
        let start = height(&mut agent, dimension, "Crate 1");
        let params = json!({ "id": crate_1, "impulse": impulse });
        agent.call("physics.apply_impulse", params);
        set_body(&mut agent, crate_1, Value::Null);
        agent.app.step_frames(10, 1.0 / 60.0);
        assert_eq!(height(&mut agent, dimension, "Crate 1"), start);
    }
}

#[test]
fn a_crate_stays_where_it_is_when_its_body_goes_away() {
    for dimension in ["2d", "3d"] {
        for change in [Value::Null, json!({ "kind": "static" })] {
            let mut agent = agent_with_crates(dimension);
            let crate_1 = id(&mut agent, "Crate 1");
            // The last frame is between two steps.
            agent.app.step_frames(21, 1.0 / 120.0);
            let place = height(&mut agent, dimension, "Crate 1");
            let drawn = drawn_height(&agent, dimension, crate_1);
            assert!(
                drawn > place && drawn < place + 0.05,
                "{dimension}: {drawn}, {place}"
            );

            set_body(&mut agent, crate_1, change);
            for _ in 0..5 {
                assert_eq!(
                    drawn_height(&agent, dimension, crate_1),
                    place,
                    "{dimension}"
                );
                assert_eq!(
                    height(&mut agent, dimension, "Crate 1"),
                    place,
                    "{dimension}"
                );
                agent.app.step_frames(1, 1.0 / 120.0);
            }
        }
    }
}

#[test]
fn a_crate_that_sleeps_falls_when_the_collider_of_its_floor_goes_away() {
    for dimension in ["2d", "3d"] {
        let mut agent = agent_with_crates(dimension);
        agent.app.step_frames(600, 1.0 / 60.0);
        let rest = height(&mut agent, dimension, "Crate 1");
        let floor = id(&mut agent, "Floor");
        set_collider(&mut agent, floor, dimension, Value::Null);
        agent.app.step_frames(60, 1.0 / 60.0);
        let fallen = height(&mut agent, dimension, "Crate 1");
        assert!(fallen < rest - 1.0, "{dimension}: {rest} to {fallen}");
    }
}
