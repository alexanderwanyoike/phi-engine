//! Tests `"hidden"` in scene and prefab files, in their export and in `update_entity`.

mod gltf_fixture;

use std::collections::BTreeMap;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, Name, Transform3D, World};
use phi_scene::{
    apply_scene_command, export_scene, load_scene_into_world, propagate_transforms,
    visible_in_tree, GltfLoader, Hidden, Mesh3D, Model, PrefabDocument, PrefabLibrary,
    SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/crate.glb";
const PREFAB: &str = "prefabs/lamp.pfb";

fn origin() -> Value {
    json!({ "position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1] })
}

fn scene(entities: Value) -> SceneDocument {
    serde_json::from_value(json!({ "version": 26, "entities": entities })).unwrap()
}

fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

fn hidden(world: &World, name: &str) -> bool {
    world.get_component::<Hidden>(named(world, name)).is_some()
}

/// A world with a model of one mesh node, `Lid`.
fn model_world() -> World {
    let (mut root, bin) = gltf_fixture::indexed_mesh(3, &[0, 1, 2]);
    root["nodes"] = json!([{ "name": "Lid", "mesh": 0 }]);
    root["scenes"] = json!([{ "nodes": [0] }]);
    let reader = MemoryReader::default();
    reader.insert(MODEL, gltf_fixture::glb(root, bin)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world
}

#[test]
fn hidden_goes_through_a_scene_file_and_its_export_on_its_entity_only() {
    let mut world = World::new();
    load_scene_into_world(
        &mut world,
        &scene(json!([
            { "name": "Lamp", "hidden": true, "transform3d": origin(), "children": [
                { "name": "Bulb", "transform3d": origin() }
            ] },
            { "name": "Floor", "transform3d": origin() }
        ])),
    )
    .unwrap();
    assert!(hidden(&world, "Lamp"));
    assert!(!hidden(&world, "Bulb"));
    assert!(!visible_in_tree(&world, named(&world, "Bulb")));
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    let lamp = &exported["entities"][0];
    assert_eq!(lamp["hidden"], true);
    assert!(lamp["children"][0].get("hidden").is_none());
    assert!(exported["entities"][1].get("hidden").is_none());
}

#[test]
fn a_scene_with_no_hidden_has_no_hidden_entity() {
    let mut world = World::new();
    load_scene_into_world(
        &mut world,
        &scene(json!([{ "name": "Lamp", "transform3d": origin(), "children": [{ "transform3d": origin() }] }])),
    )
    .unwrap();
    propagate_transforms(&mut world);
    assert!(world
        .components::<Hidden>()
        .is_none_or(|map| map.is_empty()));
    assert!(world
        .query::<Transform3D>()
        .into_iter()
        .all(|(entity, _)| visible_in_tree(&world, entity)));
}

/// The bones of a model and each mesh on them go with their root. The meshes keep `visible`.
#[test]
fn a_hidden_model_node_hides_its_bones_and_keeps_hidden_in_the_export() {
    let mut world = model_world();
    load_scene_into_world(
        &mut world,
        &scene(json!([{ "model": MODEL, "name": "Crate", "hidden": true }])),
    )
    .unwrap();
    propagate_transforms(&mut world);
    let lid = named(&world, "Lid");
    assert!(hidden(&world, "Crate"));
    assert!(world.get_component::<Mesh3D>(lid).unwrap().visible);
    assert!(!visible_in_tree(&world, lid));
    let crate_root = named(&world, "Crate");
    world.remove_component::<Hidden>(crate_root);
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert!(exported["entities"][0].get("hidden").is_none());
    world.insert_component(crate_root, Hidden);
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert_eq!(exported["entities"][0]["hidden"], true);
}

fn library(root_hidden: bool) -> PrefabLibrary {
    let mut root = json!({ "name": "Lamp", "transform3d": origin(), "children": [{ "name": "Bulb", "transform3d": origin() }] });
    if root_hidden {
        root["hidden"] = json!(true);
    }
    let prefab: PrefabDocument =
        serde_json::from_value(json!({ "version": 26, "root": root })).unwrap();
    PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap()
}

/// An instance gives `hidden` to the root of its prefab, as it gives `name`. With no `hidden`, the
/// root keeps the value of the prefab file.
#[test]
fn a_prefab_instance_gives_hidden_to_its_root() {
    for (root_hidden, instance_hidden, expected) in [
        (false, None, false),
        (true, None, true),
        (false, Some(true), true),
        (true, Some(false), false),
    ] {
        let mut world = World::new();
        world.insert_resource(library(root_hidden));
        let mut instance = json!({ "prefab": PREFAB });
        if let Some(value) = instance_hidden {
            instance["hidden"] = json!(value);
        }
        load_scene_into_world(&mut world, &scene(json!([instance]))).unwrap();
        assert_eq!(
            hidden(&world, "Lamp"),
            expected,
            "a prefab root with hidden {root_hidden} and an instance with {instance_hidden:?}"
        );
        assert!(!hidden(&world, "Bulb"));
    }
}

#[test]
fn update_entity_adds_and_removes_hidden() {
    let mut world = World::new();
    load_scene_into_world(
        &mut world,
        &scene(json!([{ "name": "Lamp", "transform3d": origin() }])),
    )
    .unwrap();
    let id = named(&world, "Lamp").to_u64();
    let update = |world: &mut World, hidden: bool| {
        let command: SceneCommand =
            serde_json::from_value(json!({ "type": "update_entity", "id": id, "hidden": hidden }))
                .unwrap();
        apply_scene_command(world, command).unwrap();
    };
    update(&mut world, true);
    assert!(hidden(&world, "Lamp"));
    update(&mut world, false);
    assert!(!hidden(&world, "Lamp"));
}

/// An agent reads why an entity is not in the picture. The listing has only the field of the
/// file, not the result of the walk.
#[test]
fn the_listing_shows_hidden_on_the_hidden_entity() {
    let mut world = World::new();
    load_scene_into_world(
        &mut world,
        &scene(
            json!([{ "name": "Lamp", "hidden": true, "transform3d": origin(), "children": [
            { "name": "Bulb", "transform3d": origin() }
        ] }]),
        ),
    )
    .unwrap();
    propagate_transforms(&mut world);
    let listing = serde_json::to_value(phi_scene::snapshot_entities(&world).unwrap()).unwrap();
    let entry = |name: &str| {
        listing
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["name"] == name)
            .unwrap()
            .clone()
    };
    assert_eq!(entry("Lamp")["hidden"], true);
    assert!(entry("Bulb").get("hidden").is_none());
}

/// The visible state of each named entity, and the own `visible` of each mesh.
fn picture(world: &World) -> BTreeMap<String, (bool, Option<bool>)> {
    world
        .query::<Name>()
        .into_iter()
        .map(|(entity, name)| {
            let mesh = world
                .get_component::<Mesh3D>(entity)
                .map(|mesh| mesh.visible);
            (name.0.clone(), (visible_in_tree(world, entity), mesh))
        })
        .collect()
}

#[test]
fn the_export_of_a_hidden_prefab_instance_and_a_hidden_model_loads_with_the_same_picture() {
    let load = |document: &SceneDocument| {
        let mut world = model_world();
        world.insert_resource(library(false));
        load_scene_into_world(&mut world, document).unwrap();
        propagate_transforms(&mut world);
        world
    };
    let world = load(&scene(json!([
        { "prefab": PREFAB, "hidden": true },
        { "model": MODEL, "name": "Crate", "hidden": true }
    ])));
    let before = picture(&world);
    assert!(!before["Bulb"].0);
    assert_eq!(before["Lid"], (false, Some(true)));
    let exported: SceneDocument =
        serde_json::from_value(serde_json::to_value(export_scene(&world).unwrap()).unwrap())
            .unwrap();
    assert_eq!(picture(&load(&exported)), before);
}

/// A model node had the field before version 26, so its older files stay valid.
#[test]
fn hidden_on_an_entity_or_a_prefab_instance_needs_version_26() {
    let old_scene = |entity: Value| {
        serde_json::from_value::<SceneDocument>(json!({ "version": 25, "entities": [entity] }))
            .map_err(|error| error.to_string())
    };
    let error = "entities[0].hidden: hidden needs scene version 26";
    for entity in [
        json!({ "name": "Lamp", "hidden": true }),
        json!({ "prefab": PREFAB, "hidden": false }),
    ] {
        assert_eq!(old_scene(entity).unwrap_err(), error);
    }
    assert!(old_scene(json!({ "model": MODEL, "hidden": true })).is_ok());
    let old_prefab = json!({ "version": 25, "root": { "name": "Lamp", "hidden": true } });
    assert_eq!(
        serde_json::from_value::<PrefabDocument>(old_prefab)
            .unwrap_err()
            .to_string(),
        "root.hidden: hidden needs prefab version 26"
    );
}
