#[path = "../../phi_scene/tests/gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod tracks;

use std::collections::BTreeMap;

use phi_animation::AnimationPlugin;
use phi_asset::{AssetServer, MemoryReader};
use phi_core::App;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{
    load_scene_into_world, spawn_prefab, GltfLoader, Model, PrefabDocument, PrefabInstanceNode,
    PrefabLibrary, SceneDocument, ScenePlugin, SceneSourcePath,
};
use serde_json::{json, Value};

const HARROW: &str = "assets/models/harrow.glb";
const MOVES: &str = "assets/models/moves.glb";
const STILL: &str = "assets/models/still.glb";
const PREFAB: &str = "prefabs/harrow.pfb";
const DT: f64 = 1.0 / 60.0;

/// A clip-only file with one clip of 1 second for each name.
fn clips(names: &[&str]) -> Vec<u8> {
    let (mut root, mut bytes) = clip_only::clip_only();
    for &name in names {
        let clip = tracks::add_animation(&mut root, Some(name));
        tracks::add_track(
            &mut root,
            &mut bytes,
            clip,
            tracks::Track {
                node: 0,
                property: "translation",
                interpolation: "LINEAR",
                times: &[0.0, 1.0],
                values: &[[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            },
        );
    }
    glb::glb(root, bytes)
}

struct Agent {
    app: App,
    rpc: RpcDispatcher,
}

impl Agent {
    /// A game with `harrow.glb` ready. `moves.glb` loads only when a command asks for it.
    fn new() -> Self {
        let reader = MemoryReader::default();
        reader
            .insert(HARROW, clips(&["Walk", "Right_Hook"]))
            .unwrap();
        reader.insert(MOVES, clips(&["Crusher"])).unwrap();
        reader.insert(STILL, clips(&[])).unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(GltfLoader);
        server.load::<Model>(HARROW).unwrap();
        server.poll();
        let mut app = App::new();
        app.add_plugin(ScenePlugin).add_plugin(AnimationPlugin);
        app.world.insert_resource(server);
        let rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
        Self { app, rpc }
    }

    /// Loads a scene with one Harrow placement and gives its id.
    fn scene(&mut self, animator: Value, path: Option<&str>) -> u64 {
        let scene: SceneDocument = serde_json::from_value(json!({
            "version": 23,
            "entities": [{ "name": "Harrow", "model": HARROW, "animator": animator }]
        }))
        .unwrap();
        let roots = load_scene_into_world(&mut self.app.world, &scene).unwrap();
        if let Some(path) = path {
            self.app
                .world
                .insert_resource(SceneSourcePath(path.to_owned()));
        }
        roots[0].to_u64()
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

#[test]
fn an_agent_sets_a_contact_marker_steps_one_fixed_step_and_reads_it_in_passed_markers() {
    let mut agent = Agent::new();
    let id = agent.scene(json!({}), Some("scenes/arena.scn"));
    agent.call("animation.play", json!({ "id": id, "clip": "Right_Hook" }));
    let set = agent.call(
        "animation.set_markers",
        json!({ "id": id, "clip": "Right_Hook", "markers": { "contact": 0.0078125 } }),
    );
    assert_eq!(
        set["markers"],
        json!({ "Right_Hook": { "contact": 0.0078125 } })
    );
    agent.call("playtest.step", json!({ "count": 1, "dt": DT }));
    let state = agent.call("animation.state", json!({ "id": id }));
    assert_eq!(
        state["passed_markers"],
        json!([{
            "name": "contact", "clip": "Right_Hook", "from": HARROW, "layer": null,
            "time": 0.0078125, "weight": 1.0
        }])
    );
    agent.call("playtest.step", json!({ "count": 1, "dt": DT }));
    let state = agent.call("animation.state", json!({ "id": id }));
    assert_eq!(state.get("passed_markers"), None, "{state}");
}

#[test]
fn the_state_after_a_scene_load_has_no_passed_markers() {
    let mut agent = Agent::new();
    let id = agent.scene(json!({ "markers": { "Walk": { "step": 0.0 } } }), None);
    let state = agent.call("animation.state", json!({ "id": id }));
    assert_eq!(state.get("passed_markers"), None, "{state}");
}

#[test]
fn animation_markers_gives_the_markers_and_the_scene_file_of_a_scene_placement() {
    let mut agent = Agent::new();
    let animator = json!({ "markers": { "Walk": { "step": [0.125, 0.625] } } });
    let id = agent.scene(animator, Some("scenes/arena.scn"));
    assert_eq!(
        agent.call("animation.markers", json!({ "id": id })),
        json!({
            "markers": { "Walk": { "step": [0.125, 0.625] } },
            "clip_files": {},
            "source": { "file": "scenes/arena.scn", "node": "entities[0]" }
        })
    );
    agent.app.world.remove_resource::<SceneSourcePath>();
    let markers = agent.call("animation.markers", json!({ "id": id }));
    assert_eq!(
        markers["source"],
        json!({ "file": null, "node": "entities[0]" })
    );
}

#[test]
fn a_prefab_member_gives_its_prefab_source_and_an_empty_map_removes_the_markers() {
    let mut agent = Agent::new();
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 23,
        "root": {
            "name": "Harrow",
            "children": [{
                "name": "Body", "model": HARROW,
                "animator": { "markers": { "Walk": { "step": 0.5 }, "Right_Hook": { "hit": 0.375 } } }
            }]
        }
    }))
    .unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
    spawn_prefab(&mut agent.app.world, &library, &instance, None).unwrap();
    let id = agent
        .app
        .world
        .query::<phi_scene::Animator>()
        .first()
        .unwrap()
        .0
        .to_u64();
    let markers = agent.call("animation.markers", json!({ "id": id }));
    assert_eq!(
        markers["source"],
        json!({ "file": PREFAB, "node": "root.children[0]" })
    );
    let set = agent.call(
        "animation.set_markers",
        json!({ "id": id, "clip": "Walk", "markers": {} }),
    );
    assert_eq!(set["markers"], json!({ "Right_Hook": { "hit": 0.375 } }));
    assert_eq!(
        agent.call("animation.markers", json!({ "id": id }))["markers"],
        json!({ "Right_Hook": { "hit": 0.375 } })
    );
}

#[test]
fn set_markers_with_a_clip_file_waits_for_the_file_and_scene_export_keeps_the_markers() {
    let mut agent = Agent::new();
    let id = agent.scene(json!({}), Some("scenes/arena.scn"));
    let set = agent.call(
        "animation.set_markers",
        json!({ "id": id, "clip": "Crusher", "from": MOVES, "markers": { "contact": 0.5 } }),
    );
    assert_eq!(
        set["clip_files"],
        json!({ MOVES: { "Crusher": { "contact": 0.5 } } })
    );
    agent.call(
        "animation.set_markers",
        json!({ "id": id, "clip": "Walk", "from": HARROW, "markers": { "step": [0.25, 0.75] } }),
    );
    let export = agent.call("scene.export", json!({}));
    assert_eq!(
        export["entities"][0]["animator"],
        json!({
            "markers": { "Walk": { "step": [0.25, 0.75] } },
            "clip_files": { MOVES: { "Crusher": { "contact": 0.5 } } }
        })
    );
}

#[test]
fn a_bad_marker_value_is_an_error_and_changes_nothing() {
    let mut agent = Agent::new();
    let id = agent.scene(
        json!({ "markers": { "Walk": { "step": 0.5 } } }),
        Some("scenes/arena.scn"),
    );
    let set = |markers: Value| json!({ "id": id, "clip": "Walk", "markers": markers });
    for (params, message) in [
        (
            set(json!({ "step": 1.5 })),
            "markers.step: needs a time from 0 to 1 seconds, such as 0.5. It is 1.5.",
        ),
        (
            set(json!({ "step": [0.2, 0.2] })),
            "markers.step: has the time 0.2 two times.",
        ),
        (
            set(json!({ "": 0.2 })),
            "markers: a marker needs a name, such as contact.",
        ),
    ] {
        let (code, error) = agent.error("animation.set_markers", params);
        assert_eq!(code, -32602, "{error}");
        assert!(error.ends_with(message), "{error}");
    }
    let (code, error) = agent.error(
        "animation.set_markers",
        json!({ "id": id, "clip": "Run", "markers": { "step": 0.2 } }),
    );
    assert_eq!(code, -32602, "{error}");
    assert_eq!(
        error,
        format!("clip: {HARROW} has no clip Run. It has Walk, Right_Hook.")
    );
    let (code, error) = agent.error(
        "animation.set_markers",
        json!({ "id": id, "clip": "Run", "from": STILL, "markers": { "step": 0.2 } }),
    );
    assert_eq!(code, -32602, "{error}");
    assert_eq!(
        error,
        format!("clip: {STILL} has no clip Run. It has no clips.")
    );
    let (code, error) = agent.error(
        "animation.set_markers",
        json!({ "id": id, "clip": "Walk", "markers": { "step": "late" } }),
    );
    assert_eq!(code, -32602, "{error}");
    let (code, error) = agent.error(
        "animation.set_markers",
        json!({ "id": id, "clip": "Walk", "markers": {}, "typo": 1 }),
    );
    assert_eq!(code, -32602, "{error}");
    let crate_id = agent.app.world.spawn().to_u64();
    for method in ["animation.markers", "animation.set_markers"] {
        let params = json!({ "id": crate_id, "clip": "Walk", "markers": {} });
        let params = if method == "animation.markers" {
            json!({ "id": crate_id })
        } else {
            params
        };
        let (code, error) = agent.error(method, params);
        assert_eq!(code, -32000, "{error}");
        assert!(error.contains("has no Animator"), "{error}");
    }
    assert_eq!(
        agent.call("animation.markers", json!({ "id": id }))["markers"],
        json!({ "Walk": { "step": 0.5 } })
    );
}
