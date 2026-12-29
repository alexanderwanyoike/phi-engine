//! The `cloth` list of a physics rig: its checks with the loaded model, the version and export.

#[path = "gltf_fixture/cloth_character.rs"]
mod cloth_character;

use std::collections::BTreeMap;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, World};
use phi_scene::{
    descendants, export_scene, load_scene_into_world, spawn_prefab, AnimationClip, ClothEnabled,
    CollisionLayerNames, GltfLoader, Model, PhysicsRig, PrefabDocument, PrefabInstanceNode,
    PrefabLibrary, RagdollsEnabled, SceneDocument,
};
use serde_json::{json, Value};

use cloth_character::{cloth_character, tail_bones, TAIL_COLUMNS, TAIL_ROWS};

const MODEL: &str = "assets/models/cloth.glb";
const PREFAB: &str = "prefabs/cloth.pfb";
const VERSION: u32 = 25;

fn server() -> AssetServer {
    let reader = MemoryReader::default();
    reader.insert(MODEL, cloth_character()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server
}

#[test]
fn the_test_model_has_two_tails_below_the_neck_and_four_clips() {
    let mut server = server();
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let models = server.assets::<Model>();
    let model = models.get(handle).unwrap();
    let names: Vec<&str> = model.clips.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["idle", "walk", "turn", "jump"]);
    let neck = model.nodes().iter().position(|node| node.name == "Neck");
    for tail in ['A', 'B'] {
        let bones = tail_bones(tail);
        assert_eq!(bones.len(), TAIL_ROWS * TAIL_COLUMNS);
        for bone in bones {
            let node = model.nodes().iter().find(|node| node.name == bone).unwrap();
            assert_eq!(node.parent, neck, "{bone}");
        }
    }
    let clips: Vec<_> = model
        .clips
        .iter()
        .map(|(_, path)| path.to_string())
        .collect();
    drop(models);
    let lengths: Vec<f32> = clips
        .iter()
        .map(|clip| {
            let handle = server.load::<AnimationClip>(clip.as_str()).unwrap();
            server.poll();
            server.assets::<AnimationClip>().get(handle).unwrap().length
        })
        .collect();
    assert_eq!(lengths, [1.0, 1.0, 0.5, 0.8]);
}

/// A world with the model ready and the layers `parts`, `cloth` and `world`.
fn world(ragdolls: bool, cloth: bool) -> World {
    let mut server = server();
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    let layers = vec!["parts".into(), "cloth".into(), "world".into()];
    world.insert_resource(CollisionLayerNames::new(layers).unwrap());
    if ragdolls {
        world.insert_resource(RagdollsEnabled);
    }
    if cloth {
        world.insert_resource(ClothEnabled);
    }
    world
}

fn tail(name: &str, tail: char) -> Value {
    json!({ "name": name, "bones": tail_bones(tail), "columns": TAIL_COLUMNS, "pinned_rows": 3 })
}

/// A rig with no parts and the two tails.
fn cloth_rig() -> Value {
    json!({ "layers": ["parts"], "mask": ["world"], "cloth": [tail("tail_a", 'A'), tail("tail_b", 'B')] })
}

fn prefab(rig: Value) -> Value {
    json!({
        "version": VERSION,
        "root": {
            "name": "Character",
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

fn scene(rig: Value) -> SceneDocument {
    serde_json::from_value(json!({
        "version": VERSION,
        "entities": [{ "name": "Body", "model": MODEL, "physics_rig": rig }]
    }))
    .unwrap()
}

/// The export as the text of a file gives it, so an f32 has its short form.
fn exported(world: &World) -> Value {
    serde_json::from_str(&serde_json::to_string(&export_scene(world).unwrap()).unwrap()).unwrap()
}

fn model_rig(world: &World, root: Entity) -> PhysicsRig {
    descendants(world, root)
        .into_iter()
        .find_map(|entity| world.get_component::<PhysicsRig>(entity).cloned())
        .expect("the model root has the rig")
}

#[test]
fn a_rig_with_only_cloth_loads_with_the_cloth_plugin_and_no_ragdolls() {
    let mut world = world(false, true);
    let root = try_spawn(&mut world, prefab(cloth_rig())).unwrap();
    let rig = model_rig(&world, root);
    assert!(rig.file.parts.is_empty());
    let names: Vec<&str> = rig
        .file
        .cloth
        .iter()
        .map(|piece| piece.name.as_str())
        .collect();
    assert_eq!(names, ["tail_a", "tail_b"]);
    assert_eq!(rig.file.cloth[0].bones, tail_bones('A'));
    assert_eq!(rig.file.cloth[0].columns, 3);
    assert_eq!(rig.file.cloth[0].pinned_rows, 3);
}

#[test]
fn a_rig_with_cloth_needs_the_cloth_plugin() {
    let mut world = world(true, false);
    assert_eq!(
        try_spawn(&mut world, prefab(cloth_rig())).unwrap_err(),
        format!(
            "prefab {PREFAB}: root.children[0].physics_rig.cloth: cloth is off. Set cloth = true \
             in [plugins] of phi.toml."
        )
    );
    assert_eq!(
        load_scene_into_world(&mut world, &scene(cloth_rig()))
            .unwrap_err()
            .to_string(),
        "entities[0].physics_rig.cloth: cloth is off. Set cloth = true in [plugins] of phi.toml."
    );
    assert!(world.entities().is_empty());
}

#[test]
fn a_piece_has_the_defaults_of_the_design() {
    let mut world = world(false, true);
    let mut rig = cloth_rig();
    rig["cloth"][0] = json!({ "name": "tail_a", "bones": tail_bones('A'), "columns": 3 });
    let root = try_spawn(&mut world, prefab(rig)).unwrap();
    let piece = model_rig(&world, root).file.cloth[0].clone();
    assert_eq!(piece.pinned_rows, 1);
    assert_eq!(piece.stretch_stiffness, 1.0);
    assert_eq!(piece.bend_stiffness, 0.1);
    assert_eq!(piece.damping, 4.0);
    assert_eq!(piece.mass, 0.2);
    assert_eq!(piece.layers, None);
    assert_eq!(piece.mask, None);
}

#[test]
fn cloth_and_a_rig_with_no_parts_need_version_25() {
    let mut old = prefab(cloth_rig());
    old["version"] = json!(24);
    assert_eq!(
        serde_json::from_value::<PrefabDocument>(old.clone())
            .unwrap_err()
            .to_string(),
        "root.children[0].physics_rig.cloth: cloth needs prefab version 25"
    );
    old["root"]["children"][0]["physics_rig"] = json!({ "layers": ["parts"], "mask": [] });
    assert_eq!(
        serde_json::from_value::<PrefabDocument>(old)
            .unwrap_err()
            .to_string(),
        "root.children[0].physics_rig.parts: a rig with no parts list needs prefab version 25"
    );
    let old_scene = json!({
        "version": 24,
        "entities": [{ "name": "Body", "model": MODEL, "physics_rig": cloth_rig() }]
    });
    assert_eq!(
        serde_json::from_value::<SceneDocument>(old_scene)
            .unwrap_err()
            .to_string(),
        "entities[0].physics_rig.cloth: cloth needs scene version 25"
    );
}

#[test]
fn a_prefab_with_cloth_exports_its_list_and_loads_again_with_the_same_list() {
    let mut rig = cloth_rig();
    rig["cloth"][1]["layers"] = json!(["cloth"]);
    rig["cloth"][1]["mask"] = json!(["parts", "cloth"]);
    rig["cloth"][1]["stretch_stiffness"] = json!(0.5);
    let mut world = world(false, true);
    let prefab: PrefabDocument = serde_json::from_value(prefab(rig)).unwrap();
    world.insert_resource(
        PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap(),
    );
    let scene: SceneDocument =
        serde_json::from_value(json!({ "version": VERSION, "entities": [{ "prefab": PREFAB }] }))
            .unwrap();
    let roots = load_scene_into_world(&mut world, &scene).unwrap();
    let loaded = model_rig(&world, roots[0]).file;
    let first = exported(&world);
    let cloth = &first["entities"][0]["children"][0]["physics_rig"]["cloth"];
    assert_eq!(cloth[1]["layers"], json!(["cloth"]));
    assert_eq!(cloth[1]["stretch_stiffness"], json!(0.5));
    assert_eq!(cloth[0]["bend_stiffness"], json!(0.1));

    let again: SceneDocument = serde_json::from_value(first.clone()).unwrap();
    let roots = load_scene_into_world(&mut world, &again).unwrap();
    assert_eq!(model_rig(&world, roots[0]).file, loaded);
    assert_eq!(exported(&world), first);
}

/// The error of a prefab with this rig, from the field of the rig on. The prefab spawns nothing.
fn rig_error(rig: Value) -> String {
    let mut world = world(true, true);
    let error = try_spawn(&mut world, prefab(rig)).unwrap_err();
    assert!(world.entities().is_empty(), "the prefab spawned nothing");
    let prefix = format!("prefab {PREFAB}: root.children[0].");
    error
        .strip_prefix(&prefix)
        .unwrap_or_else(|| panic!("{error}"))
        .to_owned()
}

/// The error of the two tails after a change of the first tail.
fn tail_error(change: impl FnOnce(&mut Value)) -> String {
    let mut rig = cloth_rig();
    change(&mut rig["cloth"][0]);
    rig_error(rig)
}

#[test]
fn each_piece_needs_its_own_name() {
    let mut rig = cloth_rig();
    rig["cloth"][1]["name"] = json!("tail_a");
    assert_eq!(
        rig_error(rig),
        "physics_rig.cloth[1].name: tail_a already names cloth[0]"
    );
    assert_eq!(
        tail_error(|tail| tail["name"] = json!("")),
        "physics_rig.cloth[0].name: needs a name, such as \"tail_a\""
    );
}

#[test]
fn the_bones_are_whole_rows_of_two_or_more_columns() {
    assert_eq!(
        tail_error(|tail| tail["columns"] = json!(1)),
        "physics_rig.cloth[0].columns: needs 2 or more columns. It got 1"
    );
    assert_eq!(
        tail_error(|tail| {
            tail["bones"].as_array_mut().unwrap().pop();
        }),
        "physics_rig.cloth[0].bones: has 92 bones, which is not a whole number of rows of 3 \
         columns"
    );
    assert_eq!(
        tail_error(|tail| tail["bones"] = json!(["TailA_0_0", "TailA_0_1", "TailA_0_2"])),
        "physics_rig.cloth[0].bones: needs 2 or more rows of 3 columns. It has 3 bones"
    );
}

#[test]
fn the_pinned_rows_leave_one_free_row_or_more() {
    for pinned in [31, 0] {
        assert_eq!(
            tail_error(|tail| tail["pinned_rows"] = json!(pinned)),
            format!(
                "physics_rig.cloth[0].pinned_rows: needs from 1 to 30 pinned rows for 31 rows. \
                 It got {pinned}"
            )
        );
    }
}

#[test]
fn the_values_of_a_piece_have_their_ranges() {
    for (field, value, message) in [
        (
            "stretch_stiffness",
            json!(0),
            "needs a value above 0 up to 1. It got 0",
        ),
        (
            "bend_stiffness",
            json!(1.5),
            "needs a value above 0 up to 1. It got 1.5",
        ),
        (
            "mass",
            json!(0),
            "needs a mass above 0 in kilograms. It got 0",
        ),
        (
            "damping",
            json!(-1),
            "needs a damping of 0 or more. It got -1",
        ),
    ] {
        assert_eq!(
            tail_error(|tail| tail[field] = value),
            format!("physics_rig.cloth[0].{field}: {message}")
        );
    }
}

#[test]
fn a_piece_needs_known_layers() {
    assert_eq!(
        tail_error(|tail| tail["layers"] = json!(["lava"])),
        "physics_rig.cloth[0].layers[0]: unknown collision layer \"lava\""
    );
    assert_eq!(
        tail_error(|tail| tail["mask"] = json!(["world", "lava"])),
        "physics_rig.cloth[0].mask[1]: unknown collision layer \"lava\""
    );
}

fn torso() -> Value {
    json!({ "bone": "Torso", "shape": { "capsule": { "radius": 0.13, "height": 0.4 } }, "mass": 8 })
}

#[test]
fn a_piece_that_touches_the_parts_needs_its_layer_in_the_mask_of_the_rig() {
    let mut rig = cloth_rig();
    rig["parts"] = json!([torso()]);
    rig["cloth"][0]["layers"] = json!(["cloth"]);
    rig["cloth"][0]["mask"] = json!(["parts", "cloth"]);
    assert_eq!(
        rig_error(rig.clone()),
        "physics_rig.cloth[0].mask: has parts, a layer of the parts, but the mask of the rig has \
         no layer of this cloth (cloth). Add cloth to physics_rig.mask."
    );
    let mut world = world(true, true);
    rig["mask"] = json!(["world", "cloth"]);
    try_spawn(&mut world, prefab(rig.clone())).unwrap();
    // A rig with only a flag has no parts, so it never meets them.
    rig["parts"] = json!([]);
    rig["mask"] = json!(["world"]);
    try_spawn(&mut world, prefab(rig)).unwrap();
}

#[test]
fn an_unknown_field_of_a_piece_names_the_known_fields() {
    let mut world = world(true, true);
    let mut rig = cloth_rig();
    rig["cloth"][0]["stretch"] = json!(650);
    let error = try_spawn(&mut world, prefab(rig)).unwrap_err();
    assert!(
        error.starts_with(
            "root.children[0].physics_rig.cloth[0].stretch: unknown field `stretch`, expected one \
             of `name`, `bones`, `columns`, `pinned_rows`, `stretch_stiffness`, `bend_stiffness`, \
             `damping`, `mass`, `layers`, `mask`"
        ),
        "{error}"
    );
}

#[test]
fn a_piece_with_its_own_layers_needs_one_or_more() {
    let mut rig = cloth_rig();
    rig["parts"] = json!([torso()]);
    rig["cloth"][0]["layers"] = json!([]);
    rig["cloth"][0]["mask"] = json!(["parts"]);
    assert_eq!(
        rig_error(rig),
        "physics_rig.cloth[0].layers: needs one or more collision layers, such as [\"cloth\"]"
    );
}
