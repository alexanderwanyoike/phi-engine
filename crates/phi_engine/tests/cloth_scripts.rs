//! Scripts turn the pieces of cloth of a rig off and on, change their values and reset them.

#[path = "../../phi_scene/tests/gltf_fixture/cloth_character.rs"]
mod cloth_character;

use std::collections::BTreeMap;
use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity, Name, Transform3D, Vec3, World};
use phi_engine::LoadedProject;
use phi_scene::{ClothBody, ClothBodyPiece, ClothPatch, RigCloth, RigClothPiece};
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/hero.glb";
const DT: f32 = 1.0 / 60.0;
const CLOTH_ONLY: &str = "[project]\nname = 'Cloth scripts'\n[plugins]\ncloth = true\n[physics]\n\
                          layers = ['world', 'cloth']\n";
const BOTH_PLUGINS: &str = "[project]\nname = 'Cloth scripts'\n[plugins]\nragdoll = true\n\
                            cloth = true\n[physics]\nlayers = ['world', 'parts']\n";
const RAGDOLL_ONLY: &str = "[project]\nname = 'Cloth scripts'\n[plugins]\nragdoll = true\n\
                            [physics]\nlayers = ['world', 'parts']\n";

fn cloth_rig() -> Value {
    let tail = |name: &str, tail: char| {
        json!({
            "name": name,
            "bones": cloth_character::tail_bones(tail, cloth_character::TAIL_ROWS),
            "columns": cloth_character::TAIL_COLUMNS,
            "pinned_rows": 3,
        })
    };
    json!({ "layers": ["cloth"], "mask": [], "cloth": [tail("tail_a", 'A'), tail("tail_b", 'B')] })
}

/// A rig with one part and no cloth, for a project with the ragdoll plugin and no cloth plugin.
fn part_rig() -> Value {
    let torso = json!({ "capsule": { "radius": 0.13, "height": 0.66 } });
    json!({
        "layers": ["parts"],
        "mask": ["world"],
        "parts": [{ "bone": "Torso", "shape": torso, "mass": 8 }]
    })
}

/// A character `Hero` with the scripts, and its model `Body` one metre below it.
fn hero(scripts: &[&str], rig: Value) -> Value {
    let scripts: Vec<Value> = scripts
        .iter()
        .map(|script| json!({ "component": script, "props": {} }))
        .collect();
    json!({
        "name": "Hero",
        "transform3d": { "position": [0, 1, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
        "character_body": {},
        "collider3d": { "shape": { "capsule": { "radius": 0.3, "height": 2 } }, "layers": ["world"] },
        "scripts": scripts,
        "children": [{
            "name": "Body",
            "transform3d": { "position": [0, -1, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] },
            "model": MODEL,
            "physics_rig": rig
        }]
    })
}

fn build(toml: &str, entities: Value) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cloth_scripts/scripts/index.ts");
    let prefab = json!({ "version": 25, "root": hero(&[], cloth_rig()) });
    let scene = json!({ "version": 25, "entities": entities });
    let reader = MemoryReader::default();
    reader
        .insert(
            MODEL,
            cloth_character::cloth_character(cloth_character::TAIL_ROWS),
        )
        .unwrap();
    LoadedProject::from_sources(
        toml,
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::from([("prefabs/hero.pfb".to_owned(), prefab.to_string())]),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app_with_assets(true, AssetServer::new(reader))
    .unwrap()
}

fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    names
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

fn step(app: &mut App, steps: u32) {
    app.step_frames(steps, DT);
    assert_eq!(script_error(app), None);
}

/// The reports of the scripts with the test name, in spawn order.
fn reports(app: &App, test: &str) -> Vec<Value> {
    let mut found: Vec<(u64, Value)> = app
        .world
        .query::<Name>()
        .into_iter()
        .filter_map(|(entity, name)| {
            let report: Value = serde_json::from_str(&name.0).ok()?;
            (report["test"] == test).then_some((entity.to_u64(), report))
        })
        .collect();
    found.sort_unstable_by_key(|(id, _)| *id);
    found.into_iter().map(|(_, report)| report).collect()
}

fn rig_piece(world: &World, name: &str) -> RigClothPiece {
    let cloth = world
        .get_component::<RigCloth>(named(world, "Body"))
        .unwrap();
    let piece = cloth.pieces.iter().find(|piece| piece.file.name == name);
    piece.unwrap().clone()
}

fn body_piece(world: &World, name: &str) -> ClothBodyPiece {
    let body = world
        .get_component::<ClothBody>(named(world, "Body"))
        .unwrap();
    let piece = body.pieces.iter().find(|piece| piece.name == name);
    piece.unwrap().clone()
}

#[test]
fn the_cutscene_turns_the_tail_off_and_on_and_the_getter_reads_the_start_of_the_phase() {
    let mut app = build(
        CLOTH_ONLY,
        json!([hero(&["Director", "Cutscene", "Respawn"], cloth_rig())]),
    );
    step(&mut app, 30);
    assert!(!rig_piece(&app.world, "tail_a").enabled);
    assert!(rig_piece(&app.world, "tail_b").enabled);
    step(&mut app, 20);
    assert!(rig_piece(&app.world, "tail_a").enabled);
    let enabled = |step: u64| {
        let reports = reports(&app, "director");
        let report = reports.iter().find(|report| report["step"] == step);
        report.unwrap()["enabled"].clone()
    };
    assert_eq!(
        enabled(20),
        json!(true),
        "the getter reads the start of the phase"
    );
    assert_eq!(enabled(21), json!(false));
    assert_eq!(enabled(40), json!(false));
    assert_eq!(enabled(41), json!(true));
}

#[test]
fn the_respawn_takes_the_tails_to_the_new_place_with_their_shape() {
    let mut app = build(
        CLOTH_ONLY,
        json!([hero(&["Director", "Cutscene", "Respawn"], cloth_rig())]),
    );
    let hero = named(&app.world, "Hero");
    step(&mut app, 2);
    for _ in 0..80 {
        let before = body_piece(&app.world, "tail_b").positions;
        step(&mut app, 1);
        let at = app
            .world
            .get_component::<Transform3D>(hero)
            .unwrap()
            .position;
        if at.x < 40.0 {
            continue;
        }
        let after = body_piece(&app.world, "tail_b").positions;
        let by = Vec3::new(50.0, 0.0, 0.0);
        let largest = before
            .iter()
            .zip(&after)
            .map(|(old, new)| (*old + by).distance(*new))
            .fold(0.0, f32::max);
        assert!(largest < 0.1, "the tail lost its shape by {largest} m");
        return;
    }
    panic!("the hero did not respawn");
}

#[test]
fn a_write_of_true_after_a_write_of_false_in_one_phase_restarts_the_piece() {
    let mut app = build(CLOTH_ONLY, json!([hero(&["OffAndOn"], cloth_rig())]));
    step(&mut app, 20);
    let first = body_piece(&app.world, "tail_a").build;
    step(&mut app, 20);
    let tail_a = body_piece(&app.world, "tail_a");
    assert!(tail_a.build > first, "the piece did not restart");
    assert!(!tail_a.keeps_particles);
    assert!(rig_piece(&app.world, "tail_a").enabled);
    assert_eq!(rig_piece(&app.world, "tail_a").restart, 1);
}

#[test]
fn each_bad_call_of_a_piece_gives_its_error_and_sends_no_command() {
    let mut app = build(CLOTH_ONLY, json!([hero(&["ClothErrors"], cloth_rig())]));
    step(&mut app, 3);
    let errors = reports(&app, "errors");
    assert_eq!(
        errors,
        [json!({
            "test": "errors",
            "name": "tail_a",
            "enabled": true,
            "unknown": "RangeError: The rig of assets/models/hero.glb has no cloth tail_c. \
                        Did you mean tail_a?",
            "far": "RangeError: The rig of assets/models/hero.glb has no cloth cape. \
                    It has tail_a, tail_b.",
            "stiffness": "RangeError: ClothPiece.set needs a stretchStiffness above 0 up to 1. \
                          It got 0.",
            "bend": "RangeError: ClothPiece.set needs a bendStiffness above 0 up to 1. It got 1.5.",
            "damping": "RangeError: ClothPiece.set needs a damping of 0 or more. It got NaN.",
            "massZero": "RangeError: ClothPiece.set needs a mass above 0 in kilograms. It got 0.",
            "option": "TypeError: ClothPiece.set does not know the option 'stiffnes'. \
                       Did you mean 'stretchStiffness'?",
            "massString": "TypeError: ClothPiece.set needs mass as a number. It got string.",
            "massNull": "TypeError: ClothPiece.set needs mass as a number. It got null.",
            "mask": "RangeError: ClothPiece.set has an unknown layer wrold. Did you mean world?",
            "maskString": "TypeError: ClothPiece.set needs mask as an array of layer names. \
                           It got string.",
            "patch": "TypeError: ClothPiece.set needs options, such as \
                      { stretchStiffness: 0.5 }. It got null.",
            "enabledNumber": "TypeError: ClothPiece.enabled needs a boolean. It got number.",
            "empty": "no error",
            "good": "no error",
            "reset": "no error",
        })]
    );
    let tail_a = rig_piece(&app.world, "tail_a");
    assert_eq!(tail_a.patch, ClothPatch::default());
    assert_eq!(tail_a.tune, 1, "only the reset changed tail_a");
    let tail_b = rig_piece(&app.world, "tail_b");
    let set = ClothPatch {
        stretch_stiffness: Some(0.5),
        damping: Some(2.0),
        mask: Some(vec!["world".to_owned()]),
        ..ClothPatch::default()
    };
    assert_eq!(tail_b.patch, set);
}

#[test]
fn a_rig_with_cloth_and_no_ragdoll_plugin_gives_the_error_of_that_plugin_at_a_start() {
    let mut app = build(CLOTH_ONLY, json!([hero(&["PluginErrors"], cloth_rig())]));
    app.step_frames(3, DT);
    let plugins = reports(&app, "plugins");
    assert_eq!(
        plugins,
        [json!({ "test": "plugins", "rig": true, "cloth": "no error" })]
    );
    let error = script_error(&app).unwrap();
    assert!(
        error.contains(
            "PhysicsRig needs the ragdoll plugin. Set ragdoll = true in [plugins] of phi.toml."
        ),
        "{error}"
    );
}

#[test]
fn a_piece_of_a_rig_with_no_cloth_plugin_gives_the_error_of_that_plugin() {
    let mut app = build(RAGDOLL_ONLY, json!([hero(&["PluginErrors"], part_rig())]));
    step(&mut app, 3);
    let plugins = reports(&app, "plugins");
    assert_eq!(
        plugins,
        [json!({
            "test": "plugins",
            "rig": true,
            "cloth": "Error: PhysicsRig.cloth needs the cloth plugin. \
                      Set cloth = true in [plugins] of phi.toml.",
        })]
    );
}

#[test]
fn a_piece_of_a_rig_with_no_cloth_list_gives_the_hint_of_rust() {
    let mut app = build(BOTH_PLUGINS, json!([hero(&["PluginErrors"], part_rig())]));
    step(&mut app, 3);
    let plugins = reports(&app, "plugins");
    assert_eq!(
        plugins,
        [json!({
            "test": "plugins",
            "rig": true,
            "cloth": "RangeError: The rig of assets/models/hero.glb has no cloth tail_a. \
                      Give its model placement a physics_rig with a cloth list.",
        })]
    );
}

#[test]
fn a_script_turns_off_the_tail_of_a_new_prefab_in_the_same_phase() {
    let spawner =
        json!({ "name": "Spawner", "scripts": [{ "component": "SpawnCloth", "props": {} }] });
    let mut app = build(CLOTH_ONLY, json!([spawner]));
    step(&mut app, 5);
    assert_eq!(
        reports(&app, "spawn"),
        [json!({ "test": "spawn", "rig": true, "off": "no error" })]
    );
    assert!(!rig_piece(&app.world, "tail_a").enabled);
    assert!(rig_piece(&app.world, "tail_b").enabled);
}

/// The places of the bones of both tails after each step.
#[cfg(feature = "live_tools")]
fn steps(app: &mut App, count: u32) -> Vec<Vec<Vec3>> {
    use phi_scene::world_transform_3d;

    let bones: Vec<Entity> = ['A', 'B']
        .iter()
        .flat_map(|&tail| cloth_character::tail_bones(tail, cloth_character::TAIL_ROWS))
        .map(|bone| named(&app.world, &bone))
        .collect();
    (0..count)
        .map(|_| {
            step(app, 1);
            bones
                .iter()
                .map(|&bone| {
                    world_transform_3d(&app.world, bone)
                        .unwrap()
                        .0
                        .translation
                        .into()
                })
                .collect()
        })
        .collect()
}

#[cfg(feature = "live_tools")]
#[test]
fn a_script_and_an_agent_with_the_same_actions_give_the_same_steps() {
    use phi_engine::rpc::{ProjectFolder, RpcDispatcher};

    let mut by_script = build(
        CLOTH_ONLY,
        json!([hero(&["Swing", "ClothSteps"], cloth_rig())]),
    );
    let script_steps = steps(&mut by_script, 80);

    let mut by_agent = build(CLOTH_ONLY, json!([hero(&["Swing"], cloth_rig())]));
    let id = named(&by_agent.world, "Body").to_u64();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    let mut agent_steps = Vec::new();
    for (count, params) in [
        (19, json!({ "id": id, "cloth": "tail_a", "enabled": false })),
        (
            20,
            json!({ "id": id, "cloth": "tail_a", "set": { "damping": 8 }, "enabled": true }),
        ),
        (20, json!({ "id": id, "cloth": "tail_a", "reset": true })),
    ] {
        agent_steps.extend(steps(&mut by_agent, count));
        rpc.dispatch(&mut by_agent, "cloth.set", params).unwrap();
    }
    agent_steps.extend(steps(&mut by_agent, 21));

    for (index, (script, agent)) in script_steps.iter().zip(&agent_steps).enumerate() {
        assert_eq!(script, agent, "step {}", index + 1);
    }
}

/// The bones of `BoneReads.ts`.
const READ_BONES: [&str; 4] = ["TailA_3_0", "TailA_15_1", "TailA_30_2", "TailB_30_0"];

/// The local transform of each bone of `READ_BONES` that is alive.
fn read_poses(world: &World) -> Vec<Option<Vec<f32>>> {
    let names = world.query::<Name>();
    READ_BONES
        .iter()
        .map(|&bone| {
            let (entity, _) = names.iter().find(|(_, name)| name.0 == bone)?;
            let local = world.get_component::<Transform3D>(*entity)?;
            let mut values = local.position.to_array().to_vec();
            values.extend(local.rotation.to_array());
            Some(values)
        })
        .collect()
}

/// The numbers of a report as the f32 values that Rust sent. The step data has the shortest text
/// of each f32, and JSON has no NaN.
fn reported(value: &Value) -> Option<Vec<f32>> {
    let numbers = value.as_array()?.iter();
    Some(
        numbers
            .map(|number| number.as_f64().map_or(f32::NAN, |number| number as f32))
            .collect(),
    )
}

/// Compares the bits, so NaN equals NaN.
fn same(read: Option<Vec<f32>>, rust: &[f32]) -> bool {
    read.is_some_and(|read| {
        read.iter()
            .map(|v| v.to_bits())
            .eq(rust.iter().map(|v| v.to_bits()))
    })
}

fn command(world: &mut World, command: Value) {
    let command: phi_scene::SceneCommand = serde_json::from_value(command).unwrap();
    phi_scene::apply_scene_command(world, command).unwrap();
}

/// A tail goes off and on, stops on a value that is not finite, starts again, gets a new rig and
/// loses its model, while the character moves. In each fixed step, the scripts read the local pose
/// of the step start. A transform that a script kept keeps the last pose of its bone, which the
/// update of the frame read.
#[test]
fn the_scripts_read_the_pose_of_the_free_bones_when_a_piece_changes() {
    let scripts = ["Swing", "Director", "Cutscene", "BoneReads"];
    let mut app = build(CLOTH_ONLY, json!([hero(&scripts, cloth_rig())]));
    let mut rig = cloth_rig();
    rig["cloth"][0]["pinned_rows"] = json!(4);
    let mut last_alive = read_poses(&app.world);
    let body = named(&app.world, "Body").to_u64();
    let mut broken = None;
    let mut stopped = Vec::new();
    for frame in 1..=90 {
        match frame {
            50 => {
                let collar = named(&app.world, "TailA_0_1");
                let good = *app.world.get_component::<Transform3D>(collar).unwrap();
                let mut nan = good;
                nan.position = Vec3::NAN;
                app.world.insert_component(collar, nan);
                broken = Some((collar, good));
            }
            51 => {
                let (collar, good) = broken.take().unwrap();
                app.world.insert_component(collar, good);
            }
            60 => command(
                &mut app.world,
                json!({ "type": "set_cloth", "id": body, "cloth": "tail_a", "reset": true }),
            ),
            70 => command(
                &mut app.world,
                json!({ "type": "set_physics_rig", "id": body, "rig": rig }),
            ),
            80 => command(
                &mut app.world,
                json!({ "type": "despawn_entity", "id": body }),
            ),
            _ => {}
        }
        let before = read_poses(&app.world);
        step(&mut app, 1);
        let reports = reports(&app, "bones");
        let report = reports
            .iter()
            .find(|report| report["step"] == frame)
            .unwrap();
        for (index, read) in report["bones"].as_array().unwrap().iter().enumerate() {
            let place = format!("{} in step {frame}", READ_BONES[index]);
            match &before[index] {
                Some(local) => {
                    assert!(same(reported(&read["local"]), local), "{place}: {read}");
                    assert!(same(reported(&read["kept"]), local), "{place}: {read}");
                }
                None => {
                    assert_eq!(read["local"], Value::Null, "{place}");
                    let kept = last_alive[index].as_ref().unwrap();
                    assert!(same(reported(&read["kept"]), kept), "{place}: {read}");
                }
            }
        }
        match frame {
            21 => assert!(!rig_piece(&app.world, "tail_a").enabled),
            52 => stopped = body_piece(&app.world, "tail_a").positions,
            59 => assert_eq!(body_piece(&app.world, "tail_a").positions, stopped),
            70 => assert_eq!(rig_piece(&app.world, "tail_a").file.pinned_rows, 4),
            _ => {}
        }
        let after = read_poses(&app.world);
        if after.iter().all(Option::is_some) {
            last_alive = after;
        }
    }
    assert!(read_poses(&app.world).iter().all(Option::is_none));
}
