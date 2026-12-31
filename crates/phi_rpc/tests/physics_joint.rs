//! An agent adds, changes and removes the joint of a body.

#[path = "physics_tools/agent.rs"]
mod agent;
#[path = "physics_tools/game.rs"]
mod game;
#[path = "physics_tools/project.rs"]
mod project;

use agent::Agent;
use phi_core::World;
use phi_rpc::INVALID_PARAMS;
use phi_scene::{load_scene_into_world, BodyPoses2D, BodyPoses3D, SceneDocument};
use serde_json::{json, Value};

const METHOD: &str = "physics.set_joint";
const DIMENSIONS: [&str; 2] = ["2d", "3d"];

/// A drone and the free panel below it.
struct Game {
    agent: Agent,
    dimension: &'static str,
    drone: u64,
    panel: u64,
}

impl Game {
    fn new(dimension: &'static str) -> Self {
        let mut agent = Agent::with_scene(&format!("drone-{dimension}.scn"));
        let scene = agent.call("scene.list", json!({}));
        let id = |name: &str| {
            let mut entities = scene["entities"].as_array().unwrap().iter();
            let entity = entities.find(|entity| entity["name"] == name);
            entity.unwrap()["id"].as_u64().unwrap()
        };
        Self {
            dimension,
            drone: id("Drone"),
            panel: id("Panel"),
            agent,
        }
    }

    /// The panel in `scene.list`.
    fn panel(&mut self) -> Value {
        let scene = self.agent.call("scene.list", json!({}));
        let entities = scene["entities"].as_array().unwrap();
        let panel = entities.iter().find(|entity| entity["id"] == self.panel);
        panel.unwrap().clone()
    }

    /// The panel is the only dynamic body.
    fn panel_speed(&self) -> f32 {
        let world = &self.agent.app.world;
        match self.dimension {
            "2d" => world.get_resource::<BodyPoses2D>().unwrap().0[0]
                .linear_velocity
                .length(),
            _ => world.get_resource::<BodyPoses3D>().unwrap().0[0]
                .linear_velocity
                .length(),
        }
    }

    /// The joint in the exported file, which must load again.
    fn exported(&mut self) -> Value {
        let scene = self.agent.call("scene.export", json!({}));
        let file: SceneDocument = serde_json::from_value(scene.clone()).unwrap();
        load_scene_into_world(&mut World::new(), &file).expect("the loader takes the export");
        scene["entities"][0]["children"][0]["joint"].clone()
    }

    fn set(&mut self, joint: Value) {
        let answer = self
            .agent
            .call(METHOD, json!({ "id": self.panel, "joint": joint }));
        assert_eq!(answer, json!({ "kind": "updated", "id": self.panel }));
    }

    /// Sets the joint and compares the full field in `scene.list` and in the exported file.
    #[track_caller]
    fn check(&mut self, joint: Value, expected: &Value) {
        self.set(joint);
        assert_eq!(&self.panel()["joint"], expected, "{}", self.dimension);
        assert_eq!(&self.exported(), expected, "{}", self.dimension);
    }

    #[track_caller]
    fn refuse(&mut self, id: u64, joint: Value, message: &str) {
        let before = self.panel();
        let params = json!({ "id": id, "joint": joint });
        let error = self.agent.error(METHOD, params);
        assert_eq!(error.code, INVALID_PARAMS, "{}", error.message);
        assert_eq!(error.message, message);
        assert_eq!(self.panel(), before);
    }

    /// A hinge at the left edge of the panel.
    fn hinge(&self) -> Value {
        match self.dimension {
            "2d" => json!({ "kind": "hinge", "anchor": [-0.5, 0.0] }),
            _ => json!({ "kind": "hinge", "anchor": [-0.5, 0.0, 0.0], "axis": [0.0, 0.0, 1.0] }),
        }
    }
}

fn with(mut joint: Value, field: &str, value: Value) -> Value {
    joint[field] = value;
    joint
}

#[test]
fn a_joint_is_added_changed_and_removed() {
    for dimension in DIMENSIONS {
        let mut game = Game::new(dimension);
        let hinge = game.hinge();
        game.check(hinge.clone(), &hinge);
        // A field that the call does not give keeps its value.
        let limited = with(hinge, "limits_degrees", json!([-80.0, 10.0]));
        game.check(json!({ "limits_degrees": [-80, 10] }), &limited);
        let broken = with(limited.clone(), "enabled", json!(false));
        game.check(json!({ "enabled": false }), &broken);
        game.check(json!({ "enabled": true }), &limited);
        // `null` in an optional field gives the default.
        let hinge = game.hinge();
        game.check(json!({ "limits_degrees": null }), &hinge);
        for _ in 0..2 {
            game.set(Value::Null);
            assert_eq!(game.panel().get("joint"), None, "{dimension}");
            assert_eq!(game.exported(), Value::Null, "{dimension}");
        }
    }
}

#[test]
fn a_panel_hangs_on_its_joint_and_falls_when_the_joint_breaks() {
    for dimension in DIMENSIONS {
        let mut game = Game::new(dimension);
        let height = |game: &mut Game| {
            let panel = game.panel();
            let place = &panel[format!("transform{dimension}")]["position"];
            place[1].as_f64().unwrap()
        };
        game.set(game.hinge());
        game.agent.app.step_frames(240, 1.0 / 60.0);
        let hanging = height(&mut game);
        assert!((-0.51..-0.1).contains(&hanging), "{dimension}: {hanging}");
        game.set(json!({ "enabled": false }));
        game.agent.app.step_frames(60, 1.0 / 60.0);
        let fallen = height(&mut game);
        assert!(fallen < -3.0, "{dimension}: {fallen}");
        assert_eq!(game.exported()["enabled"], false);
    }
}

/// Without a teleport, the joint pulls the panel over the 100 metres at a high speed. The second
/// jump moves the entity above the drone, which has no body.
#[test]
fn a_panel_goes_with_a_drone_that_jumps_to_a_new_parent() {
    for dimension in DIMENSIONS {
        let mut game = Game::new(dimension);
        game.set(json!({ "kind": "fixed" }));
        game.agent.app.step_frames(10, 1.0 / 60.0);
        let (spawn, far) = match dimension {
            "2d" => ("scene.spawn", json!({ "x": 100 })),
            _ => ("scene.spawn3d", json!({ "position": [100, 0, 0] })),
        };
        let mut moved = json!(game.drone);
        for expected in [100.5, 200.5] {
            let parent = game.agent.call(spawn, far.clone())["id"].clone();
            let params = json!({ "id": moved, "parent": parent, "keep_world": false });
            game.agent.call("scene.set_parent", params);
            for _ in 0..10 {
                game.agent.app.step_frames(1, 1.0 / 60.0);
                let panel = game.panel();
                let x = &panel[format!("world_transform{dimension}")]["position"][0];
                let x = x.as_f64().unwrap();
                assert!((x - expected).abs() < 0.01, "{dimension}: {x}");
                let speed = game.panel_speed();
                assert!(speed < 1.0, "{dimension}: {speed}");
            }
            moved = parent;
        }
    }
}

#[test]
fn a_new_kind_keeps_only_the_fields_that_it_has() {
    let mut game = Game::new("3d");
    let hinge = with(game.hinge(), "limits_degrees", json!([-80, 10]));
    game.set(hinge);
    let anchor = json!([-0.5, 0.0, 0.0]);
    game.check(
        json!({ "kind": "slider", "limits": [0, 1] }),
        &json!({
            "kind": "slider", "anchor": anchor, "axis": [0.0, 0.0, 1.0], "limits": [0.0, 1.0]
        }),
    );
    game.check(
        json!({ "kind": "fixed" }),
        &json!({ "kind": "fixed", "anchor": anchor }),
    );

    // A 2D hinge has no axis, and a 2D slider has one.
    let mut game = Game::new("2d");
    game.set(json!({ "kind": "slider", "axis": [0, 1] }));
    game.check(json!({ "kind": "hinge" }), &json!({ "kind": "hinge" }));
}

#[test]
fn a_refused_joint_leaves_the_entity_as_it_was() {
    let mut game = Game::new("3d");
    let Game { drone, panel, .. } = game;
    game.refuse(
        panel,
        json!({ "axis": [0, 0, 1] }),
        &format!("{METHOD}: missing field `kind`"),
    );
    game.set(game.hinge());
    let field = |field: &str, message: &str| format!("entity {panel}.joint.{field}: {message}");
    for (joint, message) in [
        // The call gives a field that the old kind and the new kind do not have.
        (
            json!({ "swing_degrees": 20 }),
            field("swing_degrees", "a hinge has no swing_degrees"),
        ),
        (
            json!({ "kind": "slider", "limits_degrees": [0, 90] }),
            field("limits_degrees", "a slider has no limits_degrees"),
        ),
        (
            json!({ "axis": null }),
            field("axis", "a hinge needs an axis, such as [0, 0, 1]"),
        ),
        (
            json!({ "limits_degrees": [10, -80] }),
            field(
                "limits_degrees",
                "needs two angles from -180 to 180 with the smaller angle first, such as \
                 [-80, 10]. It got [10, -80]",
            ),
        ),
        (
            json!({ "strength": 1 }),
            format!(
                "{METHOD}: unknown field `strength`, expected one of `kind`, `enabled`, `anchor`, \
                 `axis`, `limits_degrees`, `limits`, `swing_degrees`, `twist_degrees`, `rest`"
            ),
        ),
    ] {
        game.refuse(panel, joint, &message);
    }
    let error = game
        .agent
        .error(METHOD, json!({ "id": 999, "joint": { "enabled": false } }));
    assert_eq!(error.message, "entity 999 does not exist or was despawned");
    game.refuse(
        drone,
        json!({ "kind": "fixed" }),
        &format!("entity {drone}.joint: a joint needs a body on an entity above it"),
    );
}
