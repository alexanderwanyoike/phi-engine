//! An agent reads, turns off, tunes and resets the cloth of a live model.

#[path = "../../phi_scene/tests/gltf_fixture/cloth_character.rs"]
mod cloth_character;

use phi_animation::AnimationPlugin;
use phi_asset::{AssetServer, MemoryReader};
use phi_cloth::ClothPlugin;
use phi_core::App;
use phi_physics::{Physics3DPlugin, PhysicsSettings};
use phi_rpc::{ProjectFolder, RpcDispatcher, INVALID_PARAMS};
use phi_scene::{
    load_scene_into_world, CollisionLayerNames, GltfLoader, Model, SceneDocument, ScenePlugin,
    SceneSourcePath,
};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/hero.glb";
const SCENE: &str = "scenes/yard.scn";
const DT: f64 = 1.0 / 60.0;

fn rig() -> Value {
    let tail = |name: &str, tail: char| {
        json!({
            "name": name,
            "bones": cloth_character::tail_bones(tail, cloth_character::TAIL_ROWS),
            "columns": cloth_character::TAIL_COLUMNS,
            "pinned_rows": 3,
        })
    };
    let mut tail_b = tail("tail_b", 'B');
    tail_b["damping"] = json!(2);
    json!({ "layers": ["cloth"], "mask": ["world"], "cloth": [tail("tail_a", 'A'), tail_b] })
}

struct Agent {
    app: App,
    rpc: RpcDispatcher,
}

impl Agent {
    /// A game with the cloth plugin and no ragdoll plugin, and one placement of the test model
    /// in the scene `SCENE`, which plays the clip `walk`.
    fn new() -> (Self, u64) {
        let reader = MemoryReader::default();
        reader
            .insert(
                MODEL,
                cloth_character::cloth_character(cloth_character::TAIL_ROWS),
            )
            .unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(GltfLoader);
        server.load::<Model>(MODEL).unwrap();
        server.poll();
        let mut app = App::new();
        app.insert_resource(PhysicsSettings {
            layers: CollisionLayerNames::new(vec!["world".into(), "cloth".into()]).unwrap(),
            ..PhysicsSettings::default()
        });
        app.add_plugin(ScenePlugin)
            .add_plugin(Physics3DPlugin)
            .add_plugin(AnimationPlugin)
            .add_plugin(ClothPlugin);
        app.world.insert_resource(server);
        let scene: SceneDocument = serde_json::from_value(json!({
            "version": 25,
            "camera3d": {
                "position": [1.7, 1.5, -2.9], "target": [0.0, 1.0, -1.25], "up": [0.0, 1.0, 0.0],
                "fov_y_degrees": 35.0, "near": 0.1, "far": 100.0
            },
            "entities": [{ "name": "Body", "model": MODEL, "animator": {}, "physics_rig": rig() }]
        }))
        .unwrap();
        let roots = load_scene_into_world(&mut app.world, &scene).unwrap();
        app.world.insert_resource(SceneSourcePath(SCENE.to_owned()));
        let rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
        let mut agent = Self { app, rpc };
        let id = roots[0].to_u64();
        agent.call("animation.play", json!({ "id": id, "clip": "walk" }));
        agent.call("playtest.step", json!({ "count": 1, "dt": DT }));
        (agent, id)
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        self.rpc
            .dispatch(&mut self.app, method, params)
            .unwrap_or_else(|error| panic!("{method}: {error}"))
    }

    fn error(&mut self, method: &str, params: Value) -> (i32, String) {
        let error = self
            .rpc
            .dispatch_with_code(&mut self.app, method, params)
            .unwrap_err();
        (error.code, error.message)
    }

    fn step(&mut self, count: u32) {
        self.call("playtest.step", json!({ "count": count, "dt": DT }));
    }

    fn capture(&mut self) -> image::RgbaImage {
        let answer = self.call("render.capture", json!({ "file_name": "cloth.png" }));
        let path = answer["saved_path"].as_str().unwrap();
        let image = image::open(path).unwrap().to_rgba8();
        std::fs::remove_file(path).unwrap();
        image
    }
}

/// The number of pixels that are not the same.
fn changed(before: &image::RgbaImage, after: &image::RgbaImage) -> usize {
    before
        .pixels()
        .zip(after.pixels())
        .filter(|(before, after)| before != after)
        .count()
}

/// The values of a piece in the default of the file, with this damping. They are `f32` in Rust.
fn values(damping: f32) -> Value {
    json!({
        "stretch_stiffness": 1.0_f32,
        "bend_stiffness": 0.1_f32,
        "damping": damping,
        "mass": 0.2_f32,
        "mask": ["world"]
    })
}

/// The values of the piece in the rig file, which gives the piece no mask.
fn file(damping: f32) -> Value {
    let mut file = values(damping);
    file["mask"] = Value::Null;
    file
}

#[test]
fn cloth_state_gives_each_piece_with_its_live_and_file_values_the_source_and_no_file_error() {
    let (mut agent, id) = Agent::new();
    let state = agent.call("cloth.state", json!({ "id": id }));
    assert_eq!(
        state,
        json!({
            "pieces": [
                { "name": "tail_a", "enabled": true, "values": values(4.0), "file": file(4.0) },
                { "name": "tail_b", "enabled": true, "values": values(2.0), "file": file(2.0) }
            ],
            "source": { "file": SCENE, "node": "entities[0]" },
            "file_error": null
        })
    );
}

#[test]
fn an_agent_turns_a_piece_off_tunes_it_resets_it_and_sees_it_in_a_capture() {
    let (mut agent, id) = Agent::new();
    // The same game with no cloth call. The steps are the same, so only the calls change pixels.
    let (mut control, _) = Agent::new();
    agent.step(60);
    control.step(60);
    assert_eq!(changed(&agent.capture(), &control.capture()), 0);
    let off = agent.call(
        "cloth.set",
        json!({ "id": id, "cloth": "tail_a", "enabled": false }),
    );
    assert_eq!(off["pieces"][0]["enabled"], false);
    agent.step(1);
    control.step(1);
    assert!(
        changed(&agent.capture(), &control.capture()) > 0,
        "the piece that is off follows the clip"
    );
    let tuned = agent.call(
        "cloth.set",
        json!({ "id": id, "cloth": "tail_a", "set": { "damping": 8 }, "enabled": true }),
    );
    assert_eq!(tuned["pieces"][0]["enabled"], true);
    assert_eq!(tuned["pieces"][0]["values"]["damping"], 8.0);
    assert_eq!(tuned["pieces"][0]["file"]["damping"], 4.0);
    agent.step(30);
    control.step(30);
    assert!(
        changed(&agent.capture(), &control.capture()) > 0,
        "the piece starts again from its rest shape with the new damping"
    );
    let reset = agent.call(
        "cloth.set",
        json!({ "id": id, "cloth": "tail_a", "reset": true }),
    );
    assert_eq!(reset["pieces"][0]["values"], values(4.0));
}

#[test]
fn a_wrong_call_gives_invalid_params_or_a_server_error_with_the_text_of_the_engine() {
    let (mut agent, id) = Agent::new();
    let (code, message) = agent.error(
        "cloth.set",
        json!({ "id": id, "cloth": "tail_c", "reset": true }),
    );
    assert_eq!(code, INVALID_PARAMS);
    assert_eq!(
        message,
        "The rig of assets/models/hero.glb has no cloth tail_c. Did you mean tail_a?"
    );
    let set = json!({ "id": id, "cloth": "tail_a", "set": { "stretch_stiffness": 0 } });
    let (code, message) = agent.error("cloth.set", set);
    assert_eq!(code, INVALID_PARAMS);
    assert!(message.contains("stretch_stiffness"), "{message}");
    let set = json!({ "id": id, "cloth": "tail_a", "set": { "stiffness": 1 } });
    let (code, message) = agent.error("cloth.set", set);
    assert_eq!(code, INVALID_PARAMS);
    assert!(
        message.contains("unlisted argument(s): stiffness. Accepted names: stretch_stiffness"),
        "{message}"
    );
    let (code, _) = agent.error("cloth.state", json!({ "id": 999_999 }));
    assert_ne!(code, INVALID_PARAMS);
    let (code, _) = agent.error("cloth.state", json!({ "id": id, "extra": 1 }));
    assert_eq!(code, INVALID_PARAMS);
    let state = agent.call("cloth.state", json!({ "id": id }));
    assert_eq!(
        state["pieces"][0]["values"],
        values(4.0),
        "no call changed the cloth"
    );
}

#[test]
fn ragdoll_set_rig_changes_the_cloth_in_a_game_with_no_ragdoll_plugin() {
    let (mut agent, id) = Agent::new();
    agent.call(
        "cloth.set",
        json!({ "id": id, "cloth": "tail_a", "set": { "damping": 8 } }),
    );
    let mut rig = rig();
    rig["cloth"][1]["damping"] = json!(3);
    let report = agent.call("ragdoll.set_rig", json!({ "id": id, "rig": rig }));
    assert_eq!(report["ragdoll"], "off");
    let state = agent.call("cloth.state", json!({ "id": id }));
    assert_eq!(state["pieces"][0]["values"], values(8.0), "tail_a stays");
    assert_eq!(state["pieces"][1]["file"], file(3.0));

    let torso = json!({ "capsule": { "radius": 0.13, "height": 0.66 } });
    rig["parts"] = json!([{ "bone": "Torso", "shape": torso, "mass": 8 }]);
    let (code, message) = agent.error("ragdoll.set_rig", json!({ "id": id, "rig": rig }));
    assert_eq!(code, INVALID_PARAMS);
    assert!(message.contains("ragdolls are off"), "{message}");
}
