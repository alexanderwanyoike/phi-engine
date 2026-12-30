//! A script and an agent change the physics data of the same entity.
#![cfg(feature = "live_tools")]

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::App;
use phi_engine::rpc::{ProjectFolder, RpcDispatcher};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;

/// One tool, with the field that the agent changes and the field that the script changes.
struct Tool {
    /// The component in the props of the script.
    data: &'static str,
    method: &'static str,
    param: &'static str,
    agent_field: &'static str,
    script_field: &'static str,
}

const BODY: Tool = Tool {
    data: "body",
    method: "physics.set_body",
    param: "body",
    agent_field: "gravity_scale",
    script_field: "linear_damping",
};

const COLLIDER: Tool = Tool {
    data: "collider",
    method: "physics.set_collider",
    param: "collider",
    agent_field: "restitution",
    script_field: "friction",
};

const CHARACTER: Tool = Tool {
    data: "character",
    method: "physics.set_character_body",
    param: "character_body",
    agent_field: "floor_snap_length",
    script_field: "max_step_height",
};

struct Game {
    app: App,
    tool: Tool,
    dimension: &'static str,
}

impl Game {
    fn new(tool: Tool, dimension: &'static str) -> Self {
        let transform3d =
            json!({ "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] });
        let transform = match dimension {
            "2d" => json!({ "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 }),
            _ => transform3d.clone(),
        };
        let mut subject = json!({
            "name": "Subject",
            "scripts": [{ "component": "PhysicsDataReader", "props": { "data": tool.data } }],
        });
        subject[format!("transform{dimension}")] = transform;
        subject[format!("collider{dimension}")] = json!({});
        if tool.data == "character" {
            subject["character_body"] = json!({});
        } else {
            subject["body"] = json!({ "kind": "dynamic" });
        }
        let witness = json!({ "name": "Witness", "transform3d": transform3d });
        let scene = json!({ "version": 22, "entities": [subject, witness] });
        let scripts =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/agent_physics/index.ts");
        let app = LoadedProject::from_sources(
            "[project]\nname = 'Agent physics'\n",
            BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
            BTreeMap::new(),
            BTreeMap::new(),
            ScriptSource::Watched(scripts),
        )
        .unwrap()
        .build_app(true)
        .unwrap();
        Self {
            app,
            tool,
            dimension,
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
        RpcDispatcher::new(64, 64, folder)
            .dispatch(&mut self.app, method, params)
            .unwrap_or_else(|error| panic!("{method} failed: {error}"))
    }

    fn entity(&mut self, name: &str) -> Value {
        let scene = self.call("scene.list", json!({}));
        let entities = scene["entities"].as_array().unwrap();
        let entity = entities.iter().find(|entity| entity["name"] == name);
        entity.unwrap().clone()
    }

    /// The component in the world, and null when the entity does not have it.
    fn component(&mut self) -> Value {
        let key = match self.tool.data {
            "collider" => format!("collider{}", self.dimension),
            _ => self.tool.param.to_owned(),
        };
        self.entity("Subject")[&key].clone()
    }

    fn set(&mut self, component: Value) {
        let mut params = json!({ "id": self.entity("Subject")["id"] });
        params[self.tool.param] = component;
        if self.tool.data == "collider" {
            params["dimension"] = json!(self.dimension);
        }
        self.call(self.tool.method, params);
    }

    fn step(&mut self, steps: u32) {
        self.app.step_frames(steps, DT);
        let runtime = self.app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.first_error(), None);
    }

    /// The field of the agent that the script read in the last fixed step, and -1 for null.
    fn seen(&mut self) -> Value {
        self.entity("Witness")["transform3d"]["position"][0].clone()
    }
}

fn a_script_follows_the_agent(tool: Tool, dimension: &'static str) {
    let (agent_field, script_field) = (tool.agent_field, tool.script_field);
    let mut game = Game::new(tool, dimension);
    game.step(2);
    assert_eq!(game.component()[script_field], 0.25);

    game.set(json!({ agent_field: 0.5 }));
    game.step(1);
    assert_eq!(game.seen(), 0.5);
    game.step(10);
    let component = game.component();
    assert_eq!(component[agent_field], 0.5);
    assert_eq!(component[script_field], 0.25);

    // After the removal, the script writes to its old object in each step.
    game.set(Value::Null);
    game.step(1);
    assert_eq!(game.seen(), -1.0);
    game.step(10);
    assert_eq!(game.component(), Value::Null);

    // A new component does not get the values of the old object.
    game.set(json!({ agent_field: 0.75 }));
    let new = game.component();
    game.step(1);
    assert_eq!(game.seen(), 0.75);
    game.step(10);
    assert_eq!(game.component(), new);
    assert_ne!(new[script_field], 0.75);
}

#[test]
fn a_script_follows_the_body_of_an_agent() {
    a_script_follows_the_agent(BODY, "2d");
    a_script_follows_the_agent(BODY, "3d");
}

#[test]
fn a_script_follows_the_collider_of_an_agent() {
    a_script_follows_the_agent(COLLIDER, "2d");
    a_script_follows_the_agent(COLLIDER, "3d");
}

#[test]
fn a_script_follows_the_character_body_of_an_agent() {
    a_script_follows_the_agent(CHARACTER, "2d");
    a_script_follows_the_agent(CHARACTER, "3d");
}
