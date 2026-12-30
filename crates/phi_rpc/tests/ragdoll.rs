//! An agent starts, stops, reads and changes the physics rig of a live model.

#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/rig.rs"]
mod rig;

use phi_animation::AnimationPlugin;
use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Quat};
use phi_physics::{Physics3DPlugin, PhysicsSettings};
use phi_ragdoll::RagdollPlugin;
use phi_rpc::{ProjectFolder, RpcDispatcher, INVALID_PARAMS};
use phi_scene::{
    load_scene_into_world, CollisionLayerNames, GltfLoader, Model, SceneDocument, ScenePlugin,
    SceneSourcePath,
};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/rig.glb";
const SCENE: &str = "scenes/arena.scn";
const DT: f64 = 1.0 / 60.0;
/// The node of the first Spine, between Hips and Chest.
const SPINE: usize = 2;

/// The rig of the fixture, with the clip `Bow`, which turns Spine 30 degrees around x in 1 second.
fn model() -> Vec<u8> {
    let (mut root, mut bytes) = rig::rig();
    let bow = animation::add_animation(&mut root, Some("Bow"));
    animation::add_track(
        &mut root,
        &mut bytes,
        bow,
        animation::Track {
            node: SPINE,
            property: "rotation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[
                Quat::IDENTITY.to_array(),
                Quat::from_rotation_x(30f32.to_radians()).to_array(),
            ],
        },
    );
    glb::glb(root, bytes)
}

fn part(bone: &str, joint: Option<Value>) -> Value {
    let mut part = json!({ "bone": bone, "shape": { "sphere": { "radius": 0.1 } }, "mass": 2 });
    if let Some(joint) = joint {
        part["joint"] = joint;
    }
    part
}

fn rig_of(parts: Vec<Value>) -> Value {
    json!({ "layers": ["parts"], "mask": ["world"], "parts": parts })
}

/// Hips, Chest on a ball and LeftArm on a hinge.
fn full_rig() -> Value {
    rig_of(vec![
        part("Hips", None),
        part(
            "Chest",
            Some(json!({ "kind": "ball", "swing_degrees": 20 })),
        ),
        part(
            "LeftArm",
            Some(json!({ "kind": "hinge", "axis": [0, 0, 1], "limits_degrees": [-90, 10] })),
        ),
    ])
}

struct Agent {
    app: App,
    rpc: RpcDispatcher,
}

impl Agent {
    /// A game with the ragdoll plugin and one placement of the rig in the scene `SCENE`.
    fn new() -> (Self, u64) {
        let reader = MemoryReader::default();
        reader.insert(MODEL, model()).unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(GltfLoader);
        server.load::<Model>(MODEL).unwrap();
        server.poll();
        let mut app = App::new();
        app.insert_resource(PhysicsSettings {
            layers: CollisionLayerNames::new(vec!["world".into(), "parts".into()]).unwrap(),
            ..PhysicsSettings::default()
        });
        app.add_plugin(ScenePlugin)
            .add_plugin(Physics3DPlugin)
            .add_plugin(AnimationPlugin)
            .add_plugin(RagdollPlugin);
        app.world.insert_resource(server);
        let scene: SceneDocument = serde_json::from_value(json!({
            "version": 24,
            "camera3d": {
                "position": [0.0, 1.2, 4.0], "target": [0.0, 1.2, 0.0], "up": [0.0, 1.0, 0.0],
                "fov_y_degrees": 50.0, "near": 0.1, "far": 100.0
            },
            "entities": [{
                "name": "Body", "model": MODEL, "animator": {}, "physics_rig": full_rig()
            }]
        }))
        .unwrap();
        let roots = load_scene_into_world(&mut app.world, &scene).unwrap();
        app.world.insert_resource(SceneSourcePath(SCENE.to_owned()));
        let rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
        let mut agent = Self { app, rpc };
        agent.call("playtest.step", json!({ "count": 1, "dt": DT }));
        (agent, roots[0].to_u64())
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
}

impl Agent {
    fn capture(&mut self) -> image::RgbaImage {
        let answer = self.call("render.capture", json!({ "file_name": "ragdoll.png" }));
        let path = answer["saved_path"].as_str().unwrap();
        let image = image::open(path).unwrap().to_rgba8();
        std::fs::remove_file(path).unwrap();
        image
    }
}

fn changed(before: &image::RgbaImage, after: &image::RgbaImage) -> usize {
    before
        .pixels()
        .zip(after.pixels())
        .filter(|(before, after)| before != after)
        .count()
}

fn kinds(state: &Value) -> Vec<&str> {
    state["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|part| part["kind"].as_str().unwrap())
        .collect()
}

#[test]
fn ragdoll_state_gives_the_parts_their_angles_the_source_and_no_file_error() {
    let (mut agent, id) = Agent::new();
    let state = agent.call("ragdoll.state", json!({ "id": id }));
    let parts = state["parts"].as_array().unwrap();
    assert_eq!(
        (&state["ragdoll"], &state["settled"], &state["strength"]),
        (&json!("off"), &json!(false), &Value::Null)
    );
    assert_eq!(
        state["source"],
        json!({ "file": SCENE, "node": "entities[0]" })
    );
    assert_eq!(state["file_error"], Value::Null);
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[0]["bone"], "Hips");
    assert!(parts[0]["id"].is_u64());
    assert_eq!(parts[0].get("angles"), None, "a part with no joint");
    assert_eq!(parts[1]["angles"], json!({ "swing": 0.0, "twist": 0.0 }));
    assert_eq!(parts[1]["outside_limits"], false);
    assert_eq!(parts[2]["angles"], json!({ "angle": 0.0 }));
    assert_eq!(kinds(&state), ["kinematic"; 3]);
}

#[test]
fn an_animated_part_has_the_angles_of_its_clip_pose() {
    let (mut agent, id) = Agent::new();
    agent.call(
        "animation.play",
        json!({ "id": id, "clip": "Bow", "time": 1.0, "speed": 0.0 }),
    );
    let state = agent.call("ragdoll.state", json!({ "id": id }));
    assert_eq!(
        state["parts"][1]["angles"],
        json!({ "swing": 30.0, "twist": 0.0 })
    );
    assert_eq!(state["parts"][1]["outside_limits"], true, "{state}");
}

#[test]
fn an_agent_starts_and_stops_a_ragdoll() {
    let (mut agent, id) = Agent::new();
    let started = agent.call(
        "ragdoll.start",
        json!({ "id": id, "strength": 0.5, "from": "Chest" }),
    );
    assert_eq!(started["ragdoll"], "powered");
    assert_eq!(started["strength"], 0.5);
    assert_eq!(kinds(&started), ["kinematic", "dynamic", "dynamic"]);
    agent.call("playtest.step", json!({ "count": 5, "dt": DT }));
    let stopped = agent.call("ragdoll.stop", json!({ "id": id, "blend": 0.0 }));
    assert_eq!(kinds(&stopped), ["kinematic"; 3]);
    agent.call("playtest.step", json!({ "count": 1, "dt": DT }));
    let state = agent.call("ragdoll.state", json!({ "id": id }));
    assert_eq!(
        (&state["ragdoll"], &state["strength"]),
        (&json!("off"), &Value::Null)
    );
}

#[test]
fn a_stop_with_no_blend_blends_as_the_scripts_do() {
    let (mut agent, id) = Agent::new();
    agent.call("ragdoll.start", json!({ "id": id }));
    let stopped = agent.call("ragdoll.stop", json!({ "id": id }));
    assert_eq!(stopped["ragdoll"], "blending");
}

#[test]
fn ragdoll_set_rig_changes_the_live_rig_and_scene_export_writes_a_scene_that_loads() {
    let (mut agent, id) = Agent::new();
    agent.call("ragdoll.start", json!({ "id": id }));
    let two = rig_of(vec![
        part("Hips", None),
        part("Chest", Some(json!({ "kind": "ball" }))),
    ]);
    let state = agent.call("ragdoll.set_rig", json!({ "id": id, "rig": two }));
    assert_eq!(state["ragdoll"], "off");
    assert_eq!(state["parts"].as_array().unwrap().len(), 2);
    let exported = agent.call("scene.export", json!({}));
    let scene = exported.get("scene").unwrap_or(&exported);
    let bones: Vec<&Value> = scene["entities"][0]["physics_rig"]["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|part| &part["bone"])
        .collect();
    assert_eq!(bones, [&json!("Hips"), &json!("Chest")]);
    let scene: SceneDocument = serde_json::from_value(scene.clone()).unwrap();
    let (mut again, _) = Agent::new();
    load_scene_into_world(&mut again.app.world, &scene).unwrap();
}

#[test]
fn a_wrong_call_gives_invalid_params_or_a_server_error_with_the_text_of_the_engine() {
    let (mut agent, id) = Agent::new();
    let (code, message) = agent.error("ragdoll.start", json!({ "id": id, "strength": 2 }));
    assert_eq!(code, INVALID_PARAMS);
    assert_eq!(
        message,
        "StartRagdoll needs a finite strength from 0 to 1. It got 2."
    );
    let (code, message) = agent.error("ragdoll.start", json!({ "id": id, "from": "Spine" }));
    assert_eq!(code, INVALID_PARAMS);
    assert!(message.contains("has no part on Spine"), "{message}");
    let (code, _) = agent.error("ragdoll.stop", json!({ "id": id, "blend": -1 }));
    assert_eq!(code, INVALID_PARAMS);
    let wrong = rig_of(vec![part("Hips", None), part("LeftArn", None)]);
    let (code, message) = agent.error("ragdoll.set_rig", json!({ "id": id, "rig": wrong }));
    assert_eq!(code, INVALID_PARAMS);
    assert_eq!(
        message,
        "model.physics_rig.parts[1].bone: assets/models/rig.glb has no bone LeftArn. Did you mean \
         LeftArm?"
    );
    let (code, _) = agent.error("ragdoll.state", json!({ "id": 999_999 }));
    assert_ne!(code, INVALID_PARAMS);
    let (code, _) = agent.error("ragdoll.state", json!({ "id": id, "extra": 1 }));
    assert_eq!(code, INVALID_PARAMS);
}

#[test]
fn an_agent_changes_a_rig_starts_and_stops_a_ragdoll_and_sees_it_in_a_capture() {
    let (mut agent, id) = Agent::new();
    agent.call("physics.set_settings", json!({ "debug_view": true }));
    let mut large = part("Chest", Some(json!({ "kind": "ball" })));
    large["shape"] = json!({ "sphere": { "radius": 0.25 } });
    let rig = rig_of(vec![part("Hips", None), large]);
    agent.call("ragdoll.set_rig", json!({ "id": id, "rig": rig }));
    agent.call("playtest.step", json!({ "count": 1, "dt": DT }));
    let standing = agent.capture();
    agent.call("ragdoll.start", json!({ "id": id }));
    agent.call("playtest.step", json!({ "count": 30, "dt": DT }));
    let fallen = agent.capture();
    let fall = changed(&standing, &fallen);
    assert!(fall > 30, "{fall} pixels changed in the fall");
    agent.call("ragdoll.stop", json!({ "id": id, "blend": 0.0 }));
    agent.call("playtest.step", json!({ "count": 1, "dt": DT }));
    let back = changed(&standing, &agent.capture());
    assert_eq!(back, 0, "the stop with no blend puts the clip pose back");
}

#[test]
fn the_angles_of_a_limp_ragdoll_stay_in_the_limits_that_the_physics_keeps() {
    let (mut agent, id) = Agent::new();
    let state = agent.call("ragdoll.start", json!({ "id": id }));
    // Hits that turn Chest forward around x and LeftArm up around z, past their limits.
    let hits = [
        (1, [0.0, 0.0, 3.0], [0.0, 1.7, 0.0]),
        (2, [0.0, 3.0, 0.0], [0.5, 1.6, 0.0]),
    ];
    for (part, impulse, at) in hits {
        let part = &state["parts"][part]["id"];
        let hit = json!({ "id": part, "impulse": impulse, "at": at });
        agent.call("physics.apply_impulse", hit);
    }
    // The joint solver lets a part go a little past its limit.
    let solver_degrees = 1.0;
    let (mut swing, mut arm_up) = (0.0_f64, 0.0_f64);
    for _ in 0..6 {
        agent.call("playtest.step", json!({ "count": 10, "dt": DT }));
        let state = agent.call("ragdoll.state", json!({ "id": id }));
        let chest = state["parts"][1]["angles"]["swing"].as_f64().unwrap();
        let arm = state["parts"][2]["angles"]["angle"].as_f64().unwrap();
        assert!(chest <= 20.0 + solver_degrees, "{state}");
        assert!(
            (-90.0 - solver_degrees..=10.0 + solver_degrees).contains(&arm),
            "{state}"
        );
        swing = swing.max(chest);
        arm_up = arm_up.max(arm);
    }
    assert!(
        swing > 15.0 && arm_up > 5.0,
        "the hits turn the parts to their limits: {swing} {arm_up}"
    );
}

#[test]
fn a_rig_field_of_a_wrong_type_gives_its_path() {
    let (mut agent, id) = Agent::new();
    let mut rig = full_rig();
    rig["parts"][0]["mass"] = json!("heavy");
    let (code, message) = agent.error("ragdoll.set_rig", json!({ "id": id, "rig": rig }));
    assert_eq!(code, INVALID_PARAMS);
    assert!(message.starts_with("rig.parts[0].mass: "), "{message}");
}
