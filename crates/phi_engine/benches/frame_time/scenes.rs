//! The scenes of the frame time bench. The test `frame_time_scenes` also uses this module, so
//! it does not depend on the other test modules.

use std::collections::BTreeMap;
use std::hash::Hasher;
use std::path::{Path, PathBuf};

use phi_core::{App, Transform2D, Transform3D, World};
use phi_engine::script::ScriptRuntime;
use phi_engine::{LoadedProject, ReplayInput};
use phi_input::GamepadBackend;
use phi_scene::{GlobalTransform2D, GlobalTransform3D};
use phi_script::ScriptSource;
use serde_json::{json, Value};

/// A scene of the bench, with a name for the report.
pub struct BenchScene {
    pub name: &'static str,
    pub app: fn() -> App,
}

/// The entities of the stress scene. Most of them are level geometry with no script, as in
/// Lukos Path 2, where 909 entities have few scripts.
const STRESS_ENTITIES: usize = 1000;
const STRESS_MOVERS: usize = 40;

/// The scenes in the order of the report.
pub fn scenes() -> Vec<BenchScene> {
    vec![
        BenchScene {
            name: "neon_survivors",
            app: || example("neon_survivors", None),
        },
        BenchScene {
            name: "crystal_runner_3d",
            app: || example("crystal_runner_3d", None),
        },
        BenchScene {
            name: "lampwarden",
            app: || example("lampwarden", Some("scenes/main.scn")),
        },
        BenchScene {
            name: "stress_1000",
            app: stress,
        },
    ]
}

/// A checksum of the local and global 2D and 3D transforms of all entities. The global ones
/// show a change of the transform propagation, which the local ones cannot show.
pub fn transform_checksum(world: &World) -> u64 {
    let mut entities = world.entities();
    // The hash must not depend on the order that `World::entities` gives.
    entities.sort_unstable_by_key(|entity| (entity.index, entity.generation));
    // FNV-1a is stable across Rust versions, unlike the hasher of the standard library. It is
    // a few lines, so the bench does not add a crate for it.
    let mut hash = Fnv1a::default();
    let mut write = |values: &[f32]| values.iter().for_each(|v| hash.write_u32(v.to_bits()));
    for entity in entities {
        if let Some(t) = world.get_component::<Transform3D>(entity) {
            write(&t.position.to_array());
            write(&t.rotation.to_array());
            write(&t.scale.to_array());
        }
        if let Some(t) = world.get_component::<Transform2D>(entity) {
            write(&t.position.to_array());
            write(&[t.rotation, t.z]);
            write(&t.scale.to_array());
        }
        if let Some(global) = world.get_component::<GlobalTransform3D>(entity) {
            write(&global.0.to_cols_array());
        }
        if let Some(global) = world.get_component::<GlobalTransform2D>(entity) {
            write(&global.affine.to_cols_array());
            write(&[global.z]);
        }
    }
    hash.finish()
}

/// Runs one fixed frame and fails on a script error, so a broken scene cannot give a fast time.
pub fn step(app: &mut App, controls: &ReplayInput) {
    controls
        .step_fixed(app)
        .expect("the bench assets finish loading");
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// An example game that starts in `scene`, or in the entry scene of its `phi.toml`.
fn example(name: &str, scene: Option<&str>) -> App {
    let mut project =
        LoadedProject::load(root().join("examples").join(name)).expect("the example loads");
    if let Some(scene) = scene {
        project.manifest.project.entry_scene = scene.to_owned();
    }
    started(project)
}

fn stress() -> App {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("benches/frame_time/stress");
    let project = LoadedProject::from_sources(
        &std::fs::read_to_string(dir.join("phi.toml")).expect("the stress manifest"),
        BTreeMap::from([("scenes/main.scn".to_owned(), stress_scene())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(dir.join("scripts/index.ts")),
    )
    .expect("the stress project loads");
    started(project)
}

/// The app reads no gamepad of the computer, so each run gets the same input.
fn started(project: LoadedProject) -> App {
    let mut app = project.build_app(true).expect("the scene loads");
    app.world.remove_resource::<GamepadBackend>();
    app.startup();
    app
}

/// A grid of static boxes with colliders, and a few scripted movers above them.
fn stress_scene() -> String {
    let side = (STRESS_ENTITIES as f64).sqrt().ceil() as usize;
    let entities: Vec<Value> = (0..STRESS_ENTITIES)
        .map(|i| {
            let (x, z) = ((i % side) as f32 * 2.0, (i / side) as f32 * 2.0);
            let mover = i % (STRESS_ENTITIES / STRESS_MOVERS) == 0;
            let mut entity = json!({
                "name": format!("Box {i}"),
                "transform3d": {
                    "position": [x, if mover { 1.0 } else { 0.0 }, z],
                    "rotation": [0.0, 0.0, 0.0, 1.0],
                    "scale": [1.0, 1.0, 1.0]
                },
                "mesh3d": {
                    "shape": "cube",
                    "material": {
                        "albedo": { "r": 0.4, "g": 0.4, "b": 0.45, "a": 1.0 },
                        "metallic": 0.0,
                        "roughness": 0.8,
                        "emissive": { "r": 0.0, "g": 0.0, "b": 0.0, "a": 1.0 },
                        "emissive_strength": 0.0
                    },
                    "visible": true
                },
            });
            if mover {
                entity["scripts"] = json!([{ "component": "Mover", "props": { "phase": i } }]);
            } else {
                entity["collider3d"] = json!({});
            }
            entity
        })
        .collect();
    json!({ "version": 18, "entities": entities }).to_string()
}

/// The 64-bit FNV-1a hash.
struct Fnv1a(u64);

impl Default for Fnv1a {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Hasher for Fnv1a {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}
