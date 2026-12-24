//! An agent saves the markers of a prefab member with `prefab.export`, as it saves a scene
//! placement with `scene.export`.

#[path = "../../phi_scene/tests/gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod tracks;

use std::collections::BTreeMap;

use phi_animation::AnimationPlugin;
use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{
    spawn_prefab, Animator, CollisionLayerNames, GltfLoader, Model, PrefabDocument, PrefabInstance,
    PrefabInstanceNode, PrefabLibrary, ProjectPath, ScenePlugin,
};
use serde_json::{json, Value};
use tempfile::TempDir;

const HARROW: &str = "assets/models/harrow.glb";
const PREFAB: &str = "prefabs/harrow.pfb";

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

/// The Harrow prefab file, with a model member that has markers and fields that are not markers.
fn harrow_prefab() -> Value {
    json!({
        "version": phi_scene::SCENE_VERSION,
        "root": {
            "name": "Harrow",
            "tag": "enemy",
            "transform3d": { "position": [0.0, 1.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "scale": [1.0, 1.0, 1.0] },
            "children": [
                {
                    "name": "Body", "model": HARROW,
                    "animator": { "markers": { "Walk": { "step": 0.5 }, "Right_Hook": { "contact": 0.375 } } }
                },
                { "name": "Shadow", "tag": "decal" }
            ]
        }
    })
}

/// The Harrow prefab with physics, particles, a material and collision layers, and with values
/// that a typed export would write in another form: a default written out and a short number.
fn prefab_with_other_fields() -> Value {
    json!({
        "version": phi_scene::SCENE_VERSION,
        "root": {
            "name": "Harrow",
            "body": { "kind": "dynamic" },
            "collider3d": { "sensor": false, "layers": ["enemies"], "friction": 0.5 },
            "children": [
                {
                    "name": "Body", "model": HARROW, "hidden": false,
                    "animator": { "markers": { "Walk": { "step": 0.5 }, "Right_Hook": { "contact": 0.375 } } }
                },
                { "name": "Sparks", "particles": { "effect": "assets/effects/sparks.vfx", "playing": true } },
                {
                    "name": "Shield",
                    "mesh3d": {
                        "shape": "cube", "visible": true,
                        "material": {
                            "albedo": { "r": 0.2, "g": 0.4, "b": 0.9, "a": 1.0 }, "metallic": 0.0, "roughness": 0.1,
                            "emissive": { "r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0 }, "emissive_strength": 0.0
                        }
                    }
                }
            ]
        }
    })
}

struct Agent {
    app: App,
    rpc: RpcDispatcher,
    project: TempDir,
}

impl Agent {
    /// A game whose project folder has `prefab` as `prefabs/harrow.pfb`, with no instance yet.
    fn new(prefab: &Value) -> Self {
        let project = tempfile::tempdir().unwrap();
        std::fs::create_dir(project.path().join("prefabs")).unwrap();
        std::fs::write(project.path().join(PREFAB), prefab.to_string()).unwrap();
        let reader = MemoryReader::default();
        reader
            .insert(HARROW, clips(&["Walk", "Right_Hook"]))
            .unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(GltfLoader);
        server.load::<Model>(HARROW).unwrap();
        server.poll();
        let mut app = App::new();
        app.add_plugin(ScenePlugin).add_plugin(AnimationPlugin);
        app.world.insert_resource(server);
        app.world.insert_resource(
            CollisionLayerNames::new(vec!["default".to_owned(), "enemies".to_owned()]).unwrap(),
        );
        let rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(project.path()));
        Self { app, rpc, project }
    }

    /// Spawns one instance of `prefab` and gives the ids of its root and of its model member.
    fn spawn(&mut self, prefab: &Value) -> (u64, u64) {
        self.spawn_under(prefab, None)
    }

    /// Spawns one instance of `prefab` under `parent`, and gives the ids of its root and of its
    /// model member.
    fn spawn_under(&mut self, prefab: &Value, parent: Option<u64>) -> (u64, u64) {
        let document: PrefabDocument = serde_json::from_value(prefab.clone()).unwrap();
        let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), document)])).unwrap();
        let instance: PrefabInstanceNode =
            serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
        let parent = parent.map(Entity::from_u64);
        let root = spawn_prefab(&mut self.app.world, &library, &instance, parent).unwrap();
        let body = self
            .app
            .world
            .query::<Animator>()
            .into_iter()
            .map(|(entity, _)| entity)
            .find(|&entity| {
                let members = phi_scene::descendants(&self.app.world, root);
                members.contains(&entity)
                    && !phi_scene::ancestors(&self.app.world, entity)
                        .take_while(|&ancestor| ancestor != root)
                        .any(|ancestor| {
                            self.app
                                .world
                                .get_component::<PrefabInstance>(ancestor)
                                .is_some()
                        })
            })
            .unwrap();
        (root.to_u64(), body.to_u64())
    }

    /// Writes the prefab file again, as an editor does while the game runs.
    fn write_prefab(&self, prefab: &Value) {
        std::fs::write(self.project.path().join(PREFAB), prefab.to_string()).unwrap();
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
fn an_agent_moves_a_prefab_marker_by_one_frame_exports_the_prefab_and_loads_the_new_time() {
    let mut agent = Agent::new(&harrow_prefab());
    let (harrow, body) = agent.spawn(&harrow_prefab());
    agent.call(
        "animation.set_markers",
        json!({ "id": body, "clip": "Right_Hook", "markers": { "contact": 0.390625 } }),
    );
    let exported = agent.call("prefab.export", json!({ "path": PREFAB, "id": harrow }));

    let mut loaded = Agent::new(&exported);
    let (_, body) = loaded.spawn(&exported);
    assert_eq!(
        loaded.call("animation.markers", json!({ "id": body }))["markers"],
        json!({ "Walk": { "step": 0.5 }, "Right_Hook": { "contact": 0.390625 } })
    );
}

#[test]
fn an_id_that_is_not_an_instance_of_the_prefab_is_an_error() {
    let mut agent = Agent::new(&harrow_prefab());
    let (_, body) = agent.spawn(&harrow_prefab());
    let other = agent.app.world.spawn().to_u64();
    for id in [body, other, u64::from(u32::MAX)] {
        assert_eq!(
            agent.error("prefab.export", json!({ "path": PREFAB, "id": id })),
            (
                -32602,
                format!("entity {id} is not an instance of prefab {PREFAB}")
            ),
        );
    }
}

#[test]
fn the_export_changes_only_the_markers_of_the_prefab_file() {
    let mut agent = Agent::new(&prefab_with_other_fields());
    let (harrow, body) = agent.spawn(&prefab_with_other_fields());
    agent.call(
        "animation.set_markers",
        json!({ "id": body, "clip": "Walk", "markers": {} }),
    );
    let mut exported = agent.call("prefab.export", json!({ "path": PREFAB, "id": harrow }));
    let mut file = prefab_with_other_fields();
    assert_eq!(
        exported["root"]["children"][0]["animator"],
        json!({ "markers": { "Right_Hook": { "contact": 0.375 } } })
    );
    exported["root"]["children"][0]["animator"].take();
    file["root"]["children"][0]["animator"].take();
    assert_eq!(exported, file);
}

#[test]
fn a_version_22_prefab_exports_at_the_current_version_and_loads_again_with_the_markers() {
    let mut old = harrow_prefab();
    old["version"] = json!(22);
    old["root"]["children"][0]
        .as_object_mut()
        .unwrap()
        .remove("animator");
    let mut agent = Agent::new(&old);
    let (harrow, body) = agent.spawn(&old);
    agent.call(
        "animation.set_markers",
        json!({ "id": body, "clip": "Walk", "markers": { "step": 0.25 } }),
    );
    let exported = agent.call("prefab.export", json!({ "path": PREFAB, "id": harrow }));
    assert_eq!(exported["version"], phi_scene::SCENE_VERSION);

    let mut loaded = Agent::new(&exported);
    let (_, body) = loaded.spawn(&exported);
    assert_eq!(
        loaded.call("animation.markers", json!({ "id": body }))["markers"],
        json!({ "Walk": { "step": 0.25 } })
    );
}

#[test]
fn a_prefab_file_that_changed_after_the_load_is_an_error() {
    let mut entity_there = harrow_prefab();
    entity_there["root"]["children"][0] = json!({ "name": "Body" });
    let mut other_model_there = harrow_prefab();
    other_model_there["root"]["children"][0] =
        json!({ "name": "Body", "model": "assets/models/still.glb" });
    for changed in [entity_there, other_model_there] {
        let mut agent = Agent::new(&harrow_prefab());
        let (harrow, _) = agent.spawn(&harrow_prefab());
        agent.write_prefab(&changed);
        assert_eq!(
            agent.error("prefab.export", json!({ "path": PREFAB, "id": harrow })),
            (
                -32000,
                format!(
                    "{PREFAB} changed after load: root.children[0] is not model {HARROW}. Load the scene again."
                )
            ),
            "{changed}"
        );
    }
}

#[test]
fn an_instance_of_the_prefab_under_the_instance_keeps_its_own_markers_out_of_the_export() {
    let mut agent = Agent::new(&harrow_prefab());
    let (harrow, _) = agent.spawn(&harrow_prefab());
    let (_, nested_body) = agent.spawn_under(&harrow_prefab(), Some(harrow));
    agent.call(
        "animation.set_markers",
        json!({ "id": nested_body, "clip": "Walk", "markers": {} }),
    );
    let exported = agent.call("prefab.export", json!({ "path": PREFAB, "id": harrow }));
    assert_eq!(exported, harrow_prefab());
}

#[test]
fn read_prefab_reads_only_a_prefab_file() {
    let project = tempfile::tempdir().unwrap();
    std::fs::create_dir(project.path().join("scenes")).unwrap();
    std::fs::write(project.path().join("scenes/arena.scn"), "{}").unwrap();
    let error = ProjectFolder::new(project.path())
        .read_prefab(&ProjectPath::new("scenes/arena.scn").unwrap())
        .unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    assert_eq!(
        error.to_string(),
        "'scenes/arena.scn' is not a prefab path. Use a .pfb file in prefabs/"
    );
}

#[test]
fn a_member_with_no_markers_left_has_no_animator_field_in_the_export() {
    let mut agent = Agent::new(&harrow_prefab());
    let (harrow, body) = agent.spawn(&harrow_prefab());
    for clip in ["Walk", "Right_Hook"] {
        agent.call(
            "animation.set_markers",
            json!({ "id": body, "clip": clip, "markers": {} }),
        );
    }
    let exported = agent.call("prefab.export", json!({ "path": PREFAB, "id": harrow }));
    let mut expected = harrow_prefab();
    expected["root"]["children"][0]
        .as_object_mut()
        .unwrap()
        .remove("animator");
    assert_eq!(exported, expected);
}
