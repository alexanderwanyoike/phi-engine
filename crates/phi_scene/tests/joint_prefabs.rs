//! A prefab can hold a joint, also on its root. The root then joins the body above the placement.

use std::collections::BTreeMap;

use phi_core::{Entity, World};
use phi_scene::{
    export_scene, load_scene_into_world, spawn_prefab, PrefabDocument, PrefabInstanceNode,
    PrefabLibrary, SceneDocument,
};
use serde_json::{json, Value};

const PREFAB: &str = "prefabs/panel.pfb";

fn transform() -> Value {
    json!({ "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] })
}

fn panel() -> Value {
    json!({
        "transform3d": transform(),
        "body": { "kind": "dynamic" },
        "joint": { "kind": "hinge", "axis": [0, 0, 1], "limits_degrees": [-80, 10] }
    })
}

fn drone(children: Value) -> Value {
    json!({ "transform3d": transform(), "body": {}, "children": children })
}

fn load(entities: Value, prefab_root: Value) -> Result<(World, Vec<Entity>), String> {
    let prefab = json!({ "version": 24, "root": prefab_root });
    let prefab =
        serde_json::from_value::<PrefabDocument>(prefab).map_err(|error| error.to_string())?;
    let mut world = World::new();
    let prefabs = BTreeMap::from([(PREFAB.to_owned(), prefab)]);
    world.insert_resource(PrefabLibrary::new(prefabs).unwrap());
    let scene = json!({ "version": 24, "entities": entities });
    let scene = serde_json::from_value::<SceneDocument>(scene).map_err(|e| e.to_string())?;
    let entities = load_scene_into_world(&mut world, &scene).map_err(|error| error.to_string())?;
    Ok((world, entities))
}

fn spawn(world: &mut World, parent: Option<Entity>) -> Result<Entity, String> {
    let library = world.get_resource::<PrefabLibrary>().unwrap().clone();
    let instance = PrefabInstanceNode {
        prefab: PREFAB.to_owned(),
        name: None,
        tag: None,
        hidden: None,
        transform2d: None,
        transform3d: None,
        props: BTreeMap::default(),
    };
    spawn_prefab(world, &library, &instance, parent).map_err(|error| error.to_string())
}

fn exported(world: &World) -> Value {
    serde_json::to_value(export_scene(world).unwrap()).unwrap()["entities"].clone()
}

#[test]
fn the_joint_of_a_prefab_root_joins_the_body_above_the_placement() {
    let (world, _) = load(json!([drone(json!([{ "prefab": PREFAB }]))]), panel()).unwrap();
    let joint = &exported(&world)[0]["children"][0]["joint"];
    assert_eq!(joint["kind"], "hinge", "{joint}");
}

#[test]
fn a_placement_with_no_body_above_the_joint_is_refused() {
    let error = load(json!([{ "prefab": PREFAB }]), panel()).err().unwrap();
    assert_eq!(
        error,
        "prefab prefabs/panel.pfb has invalid physics: root.joint: a joint needs a body on an \
         entity above it"
    );
}

#[test]
fn an_error_names_the_joint_inside_the_prefab() {
    let root = json!({ "transform3d": transform(), "children": [panel()] });
    let error = load(json!([{ "prefab": PREFAB }]), root).err().unwrap();
    assert_eq!(
        error,
        "prefab prefabs/panel.pfb has invalid physics: root.children[0].joint: a joint needs a \
         body on an entity above it"
    );
}

#[test]
fn a_root_with_a_joint_can_get_its_transform_from_the_placement() {
    let root = json!({ "body": {}, "joint": { "kind": "fixed" } });
    let placement = json!({ "prefab": PREFAB, "transform3d": { "position": [1, 0, 0] } });
    let (world, _) = load(json!([drone(json!([placement]))]), root.clone()).unwrap();
    let joint = &exported(&world)[0]["children"][0]["joint"];
    assert_eq!(joint, &json!({ "kind": "fixed" }));

    let error = load(json!([drone(json!([{ "prefab": PREFAB }]))]), root)
        .err()
        .unwrap();
    assert_eq!(
        error,
        "prefab prefabs/panel.pfb has invalid physics: root.joint: a joint needs a body in 2D or \
         3D physics. Give the entity a transform2d or a transform3d"
    );
}

#[test]
fn a_spawn_checks_the_bodies_above_the_joint() {
    let (mut world, entities) = load(json!([drone(json!([]))]), panel()).unwrap();
    let count = world.entities().len();
    let error = spawn(&mut world, None).unwrap_err();
    assert_eq!(
        error,
        "prefab prefabs/panel.pfb has invalid physics: root.joint: a joint needs a body on an \
         entity above it"
    );
    assert_eq!(world.entities().len(), count);

    spawn(&mut world, Some(entities[0])).unwrap();
    let joint = &exported(&world)[0]["children"][0]["joint"];
    assert_eq!(joint["limits_degrees"], json!([-80.0, 10.0]), "{joint}");
    assert_eq!(joint.get("rest"), None);
}

#[test]
fn the_props_of_a_placement_change_the_joint_of_the_root() {
    let place = |props: Value| json!([drone(json!([{ "prefab": PREFAB, "props": props }]))]);
    let props = json!({ "Joint": { "limits_degrees": [-20, 0], "enabled": false } });
    let (world, _) = load(place(props), panel()).unwrap();
    let joint = &exported(&world)[0]["children"][0]["joint"];
    assert_eq!(joint["limits_degrees"], json!([-20.0, 0.0]), "{joint}");
    assert_eq!(joint["enabled"], false);

    let props = json!({ "Joint": { "swing_degrees": 20 } });
    let error = load(place(props), panel()).err().unwrap();
    assert_eq!(
        error,
        "prefab prefabs/panel.pfb has invalid physics: root.joint.swing_degrees: a hinge has no \
         swing_degrees"
    );
}
