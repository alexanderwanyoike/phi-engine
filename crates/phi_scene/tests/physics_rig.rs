//! The `physics_rig` field of a model placement: its checks with the loaded model, and export.

#[path = "gltf_fixture/glb.rs"]
mod glb;

use std::collections::BTreeMap;

use phi_asset::ProjectPath;
use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, World};
use phi_scene::{
    descendants, export_scene, load_scene_into_world, spawn_model, spawn_prefab,
    CollisionLayerNames, GltfLoader, MarkerFile, Model, ModelInstanceNode, PhysicsRig,
    PrefabDocument, PrefabInstanceNode, PrefabLibrary, RagdollsEnabled, SceneDocument,
};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/rig.glb";
const PREFAB: &str = "prefabs/rig.pfb";
const VERSION: u32 = 24;

/// A skeleton with no mesh. Depth-first: Armature, Hips, Spine, Chest, LeftArm, LeftForeArm,
/// Hand, a second Spine, LeftUpLeg.
fn rig_glb() -> Vec<u8> {
    let node = |name: &str, children: &[usize]| json!({ "name": name, "children": children });
    let root = json!({
        "asset": { "version": "2.0" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            node("Armature", &[1]),
            node("Hips", &[2, 8]),
            node("Spine", &[3]),
            node("Chest", &[4]),
            node("LeftArm", &[5]),
            node("LeftForeArm", &[6]),
            node("Hand", &[7]),
            node("Spine", &[]),
            node("LeftUpLeg", &[]),
        ],
        "buffers": [{ "byteLength": 0 }],
        "bufferViews": [],
        "accessors": []
    });
    glb::glb(root, Vec::new())
}

/// A world with the model ready and the layers `parts` and `world`.
fn world(ragdolls: bool) -> World {
    let reader = MemoryReader::default();
    reader.insert(MODEL, rig_glb()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(CollisionLayerNames::new(vec!["parts".into(), "world".into()]).unwrap());
    if ragdolls {
        world.insert_resource(RagdollsEnabled);
    }
    world
}

fn part(bone: &str) -> Value {
    json!({ "bone": bone, "shape": { "sphere": { "radius": 0.1 } }, "mass": 2 })
}

fn ball() -> Value {
    json!({ "kind": "ball", "swing_degrees": 40, "twist_degrees": [-35, 35] })
}

fn jointed(bone: &str) -> Value {
    let mut part = part(bone);
    part["joint"] = ball();
    part
}

fn rig(parts: Value) -> Value {
    json!({ "layers": ["parts"], "mask": ["world", "parts"], "parts": parts })
}

fn prefab(rig: Value) -> Value {
    json!({
        "version": VERSION,
        "root": {
            "name": "Enemy",
            "children": [{ "name": "Body", "model": MODEL, "physics_rig": rig }]
        }
    })
}

fn try_spawn(world: &mut World, prefab: Value) -> Result<Entity, String> {
    let prefab: PrefabDocument =
        serde_json::from_value(prefab).map_err(|error| error.to_string())?;
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
    spawn_prefab(world, &library, &instance, None).map_err(|error| error.to_string())
}

/// The error of a prefab with this rig. The prefab spawns nothing.
fn prefab_error(rig: Value) -> String {
    let mut world = world(true);
    let error = try_spawn(&mut world, prefab(rig)).unwrap_err();
    assert!(world.entities().is_empty(), "the prefab spawned nothing");
    error
}

fn scene(rig: Value) -> SceneDocument {
    serde_json::from_value(json!({
        "version": VERSION,
        "entities": [{ "name": "Body", "model": MODEL, "physics_rig": rig }]
    }))
    .unwrap()
}

/// The error of a scene with this rig. The scene before it stays.
fn scene_error(world: &mut World, rig: Value) -> String {
    let before = world.spawn();
    let error = load_scene_into_world(world, &scene(rig)).unwrap_err();
    assert_eq!(world.entities(), [before]);
    error.to_string()
}

/// The export as the text of a file gives it, so an f32 has its short form.
fn exported(world: &World) -> Value {
    serde_json::from_str(&serde_json::to_string(&export_scene(world).unwrap()).unwrap()).unwrap()
}

#[test]
fn an_unknown_bone_gives_the_path_and_the_nearest_name() {
    assert_eq!(
        prefab_error(rig(json!([part("Hips"), jointed("LeftArn")]))),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.parts[1].bone: {MODEL} has no bone \
             LeftArn. Did you mean LeftArm?"
        )
    );
    assert_eq!(
        scene_error(&mut world(true), rig(json!([part("Tail")]))),
        format!("entities[0].physics_rig.parts[0].bone: {MODEL} has no bone Tail.")
    );
}

#[test]
fn two_parts_on_one_bone_are_an_error() {
    assert_eq!(
        prefab_error(rig(json!([
            part("Hips"),
            jointed("LeftArm"),
            jointed("LeftArm")
        ]))),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.parts[2].bone: LeftArm already has \
             the part parts[1]"
        )
    );
}

#[test]
fn a_joint_needs_a_part_on_a_bone_above() {
    assert_eq!(
        prefab_error(rig(json!([jointed("Hips"), part("Chest")]))),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.parts[0].joint: Hips has no part \
             above it, so it has no joint"
        )
    );
    assert_eq!(
        prefab_error(rig(json!([part("LeftUpLeg"), jointed("Chest")]))),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.parts[1].joint: Chest has no part \
             above it, so it has no joint"
        )
    );
}

#[test]
fn the_part_above_can_be_far_above_and_later_in_the_list() {
    let mut world = world(true);
    try_spawn(
        &mut world,
        prefab(rig(json!([part("Hips"), jointed("Hand")]))),
    )
    .unwrap();
    try_spawn(
        &mut world,
        prefab(rig(json!([jointed("LeftArm"), part("Hips")]))),
    )
    .unwrap();
}

#[test]
fn a_bone_name_of_two_nodes_is_the_first_node_in_depth_first_order() {
    // The first Spine is above Hand, the second one is below it.
    let mut world = world(true);
    try_spawn(
        &mut world,
        prefab(rig(json!([jointed("Hand"), part("Spine")]))),
    )
    .unwrap();
}

#[test]
fn a_part_needs_a_mass_above_zero() {
    let mut zero = part("Hips");
    zero["mass"] = json!(0);
    assert_eq!(
        prefab_error(rig(json!([zero]))),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.parts[0].mass: needs a mass above 0 \
             in kilograms. It got 0"
        )
    );
}

#[test]
fn a_part_has_the_shape_checks_of_a_collider() {
    let mut flat = part("Hips");
    flat["shape"] = json!({ "sphere": { "radius": 0 } });
    assert_eq!(
        prefab_error(rig(json!([flat]))),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.parts[0].shape.sphere.radius: the size \
             must be positive and finite"
        )
    );
}

#[test]
fn the_joint_of_a_part_has_the_3d_joint_checks() {
    let mut wide = jointed("Spine");
    wide["joint"]["swing_degrees"] = json!(200);
    let error = prefab_error(rig(json!([part("Hips"), wide])));
    assert!(
        error.starts_with(&format!(
            "prefab {PREFAB}: root.children[0].physics_rig.parts[1].joint.swing_degrees: needs an \
             angle from 1 to 180."
        )),
        "{error}"
    );
}

#[test]
fn the_joint_of_a_part_has_no_rest_and_is_not_broken() {
    let mut rest = jointed("Spine");
    rest["joint"]["rest"] = json!({ "position": [0, 0, 0], "rotation": [0, 0, 0, 1] });
    assert_eq!(
        prefab_error(rig(json!([part("Hips"), rest]))),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.parts[1].joint.rest: the joint of a \
             part has no rest. The rest pose of the model is its rest."
        )
    );
    let mut broken = jointed("Spine");
    broken["joint"]["enabled"] = json!(false);
    assert_eq!(
        prefab_error(rig(json!([part("Hips"), broken]))),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.parts[1].joint.enabled: the joint of a \
             part is always enabled"
        )
    );
}

#[test]
fn a_rig_needs_known_layers() {
    let mut none = rig(json!([part("Hips")]));
    none["layers"] = json!([]);
    assert_eq!(
        prefab_error(none),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.layers: needs one or more collision \
             layers, such as [\"enemy_parts\"]"
        )
    );
    let mut lava = rig(json!([part("Hips")]));
    lava["layers"] = json!(["lava"]);
    assert_eq!(
        prefab_error(lava),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.layers[0]: unknown collision layer \
             \"lava\""
        )
    );
    let mut lava = rig(json!([part("Hips")]));
    lava["mask"] = json!(["world", "lava"]);
    assert_eq!(
        prefab_error(lava),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.mask[1]: unknown collision layer \
             \"lava\""
        )
    );
}

#[test]
fn a_damping_below_zero_is_an_error() {
    let mut rig = rig(json!([part("Hips")]));
    rig["angular_damping"] = json!(-1);
    assert_eq!(
        prefab_error(rig),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.angular_damping: needs a damping of 0 \
             or more. It got -1"
        )
    );
}

#[test]
fn an_unknown_field_of_a_part_names_the_known_fields() {
    let mut typo = part("Hips");
    typo["masss"] = json!(2);
    let error = prefab_error(rig(json!([typo])));
    assert!(
        error.starts_with(
            "root.children[0].physics_rig.parts[0].masss: unknown field `masss`, expected one of \
             `bone`, `shape`, `offset`, `mass`, `joint` at line 1"
        ),
        "{error}"
    );
}

#[test]
fn a_rig_with_parts_needs_the_ragdoll_plugin() {
    let mut world = world(false);
    let error = try_spawn(&mut world, prefab(rig(json!([part("Hips")])))).unwrap_err();
    assert_eq!(
        error,
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig: ragdolls are off. Set ragdoll = true \
             in [plugins] of phi.toml."
        )
    );
    assert_eq!(
        scene_error(&mut world, rig(json!([part("Hips")]))),
        "entities[0].physics_rig: ragdolls are off. Set ragdoll = true in [plugins] of phi.toml."
    );
    try_spawn(&mut world, prefab(rig(json!([])))).unwrap();
}

#[test]
fn a_rig_below_version_24_is_a_version_error() {
    let mut old = prefab(rig(json!([])));
    old["version"] = json!(23);
    let error = serde_json::from_value::<PrefabDocument>(old).unwrap_err();
    assert_eq!(
        error.to_string(),
        "root.children[0].physics_rig: physics_rig needs prefab version 24"
    );
}

#[test]
fn a_scene_keeps_its_rig_in_the_export() {
    let rig = json!({
        "layers": ["parts"],
        "mask": [],
        "linear_damping": 0.5,
        "angular_damping": 2.0,
        "parts": [
            { "bone": "Hips", "shape": { "capsule": { "radius": 0.16, "height": 0.44 } }, "mass": 14.0 },
            {
                "bone": "LeftArm",
                "shape": { "capsule": { "radius": 0.06, "height": 0.4 } },
                "offset": [0.0, 0.2, 0.0],
                "mass": 2.5,
                "joint": { "kind": "ball", "swing_degrees": 105.0, "twist_degrees": [-125.0, 15.0] }
            }
        ]
    });
    let mut world = world(true);
    load_scene_into_world(&mut world, &scene(rig.clone())).unwrap();
    let exported = exported(&world);
    assert_eq!(exported["entities"][0]["physics_rig"], rig);
}

#[test]
fn a_rig_with_the_default_damping_exports_the_default_values() {
    let mut world = world(true);
    load_scene_into_world(&mut world, &scene(rig(json!([part("Hips")])))).unwrap();
    let exported = exported(&world);
    let rig = &exported["entities"][0]["physics_rig"];
    assert_eq!(rig["linear_damping"], json!(0.4));
    assert_eq!(rig["angular_damping"], json!(1.7));
    assert_eq!(rig["parts"][0]["offset"], Value::Null);
}

#[test]
fn the_model_root_keeps_the_rig_with_the_file_and_the_path_of_its_placement() {
    let mut world = world(true);
    let roots = load_scene_into_world(&mut world, &scene(rig(json!([part("Hips")])))).unwrap();
    let source = world
        .get_component::<PhysicsRig>(roots[0])
        .unwrap()
        .source
        .clone()
        .unwrap();
    assert_eq!(source.file, MarkerFile::Scene);
    assert_eq!(source.node, "entities[0]");

    let root = try_spawn(&mut world, prefab(rig(json!([part("Hips")])))).unwrap();
    let body = descendants(&world, root)
        .into_iter()
        .find(|&entity| world.get_component::<PhysicsRig>(entity).is_some())
        .expect("the model root has the rig");
    let source = world
        .get_component::<PhysicsRig>(body)
        .unwrap()
        .source
        .clone()
        .unwrap();
    assert_eq!(
        source.file,
        MarkerFile::Prefab(ProjectPath::new(PREFAB).unwrap())
    );
    assert_eq!(source.node, "root.children[0]");
}

#[test]
fn an_exported_rig_loads_again_and_a_prefab_instance_exports_its_rig() {
    let mut world = world(true);
    load_scene_into_world(
        &mut world,
        &scene(rig(json!([part("Hips"), jointed("Chest")]))),
    )
    .unwrap();
    let first = exported(&world);
    let again: SceneDocument = serde_json::from_value(first.clone()).unwrap();
    load_scene_into_world(&mut world, &again).unwrap();
    assert_eq!(exported(&world), first);

    let rig = rig(json!([part("Hips")]));
    let prefab: PrefabDocument = serde_json::from_value(prefab(rig.clone())).unwrap();
    world.insert_resource(
        PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap(),
    );
    let scene: SceneDocument =
        serde_json::from_value(json!({ "version": VERSION, "entities": [{ "prefab": PREFAB }] }))
            .unwrap();
    load_scene_into_world(&mut world, &scene).unwrap();
    let exported = exported(&world);
    let mut expected = rig;
    expected["linear_damping"] = json!(0.4);
    expected["angular_damping"] = json!(1.7);
    expected["parts"][0]["mass"] = json!(2.0);
    assert_eq!(
        exported["entities"][0]["children"][0]["physics_rig"],
        expected
    );
}

#[test]
fn spawn_model_checks_the_rig_of_the_model() {
    let mut world = world(true);
    let instance: ModelInstanceNode = serde_json::from_value(
        json!({ "model": MODEL, "physics_rig": rig(json!([part("Hipz")])) }),
    )
    .unwrap();
    let error = spawn_model(&mut world, &instance, None).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("model.physics_rig.parts[0].bone: {MODEL} has no bone Hipz. Did you mean Hips?")
    );
    assert!(world.entities().is_empty());
}
