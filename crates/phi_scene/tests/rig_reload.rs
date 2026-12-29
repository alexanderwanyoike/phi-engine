//! A saved prefab or scene gives each live rig of the file the `physics_rig` of its node.

mod ragdoll_fixture;

use std::collections::BTreeMap;

use phi_core::{Entity, Name, World};
use phi_scene::{
    descendants, load_scene_into_world, ragdoll_state, reload_prefab_rigs, reload_scene_rigs,
    spawn_prefab, Joint, PhysicsRig, PrefabDocument, PrefabInstanceNode, PrefabLibrary,
    ProjectPath, RagdollState, SceneDocument,
};
use ragdoll_fixture::{full_rig, part, rig_of, start, world, MODEL};
use serde_json::{json, Value};

const PREFAB: &str = "prefabs/enemy.pfb";

fn prefab(rig: Value) -> PrefabDocument {
    serde_json::from_value(json!({
        "version": 24,
        "root": { "name": "Enemy", "children": [
            { "name": "Lamp" },
            { "name": "Body", "model": MODEL, "physics_rig": rig }
        ] }
    }))
    .unwrap()
}

fn scene(rig: Value) -> SceneDocument {
    serde_json::from_value(json!({
        "version": 24,
        "entities": [{ "name": "Hero", "model": MODEL, "physics_rig": rig }]
    }))
    .unwrap()
}

/// Hips and Chest. LeftArm has no part now.
fn new_rig() -> Value {
    rig_of(vec![
        part("Hips", None),
        part("Chest", Some(json!({ "kind": "ball" }))),
    ])
}

/// The library of the world, with the prefab and its first rig.
fn library(world: &mut World) -> PrefabLibrary {
    if world.get_resource::<PrefabLibrary>().is_none() {
        let prefabs = BTreeMap::from([(PREFAB.to_owned(), prefab(full_rig()))]);
        world.insert_resource(PrefabLibrary::new(prefabs).unwrap());
    }
    world.get_resource::<PrefabLibrary>().unwrap().clone()
}

fn spawn(world: &mut World) -> Entity {
    let library = library(world);
    let instance: PrefabInstanceNode = serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
    let enemy = spawn_prefab(world, &library, &instance, None).unwrap();
    child(world, enemy, "Body").unwrap()
}

fn child(world: &World, entity: Entity, name: &str) -> Option<Entity> {
    descendants(world, entity).into_iter().find(|&found| {
        world
            .get_component::<Name>(found)
            .is_some_and(|found| found.0 == name)
    })
}

fn parts(world: &World, model: Entity) -> usize {
    world
        .get_component::<PhysicsRig>(model)
        .unwrap()
        .file
        .parts
        .len()
}

fn path() -> ProjectPath {
    ProjectPath::new(PREFAB).unwrap()
}

#[test]
fn a_saved_prefab_changes_each_live_model_of_the_prefab_and_no_other() {
    let mut world = world(true);
    load_scene_into_world(&mut world, &scene(full_rig())).unwrap();
    let first = spawn(&mut world);
    let second = spawn(&mut world);
    start(&mut world, first).unwrap();
    assert_eq!(
        reload_prefab_rigs(&mut world, &path(), &prefab(new_rig())).ok(),
        Some(2)
    );
    assert_eq!(parts(&world, first), 2);
    assert_eq!(parts(&world, second), 2);
    assert_eq!(ragdoll_state(&world, first), RagdollState::Off);
    let hero = ragdoll_fixture::named(&world, "Hero");
    assert_eq!(parts(&world, hero), 3);
    assert_eq!(reload_scene_rigs(&mut world, &scene(new_rig())).unwrap(), 1);
    assert_eq!(parts(&world, hero), 2);
}

#[test]
fn a_save_with_the_same_rigs_changes_nothing() {
    let mut world = world(true);
    let model = spawn(&mut world);
    start(&mut world, model).unwrap();
    assert_eq!(
        reload_prefab_rigs(&mut world, &path(), &prefab(full_rig())).ok(),
        Some(0)
    );
    assert_eq!(ragdoll_state(&world, model), RagdollState::Limp);
}

#[test]
fn a_wrong_rig_gives_the_path_of_its_field_and_changes_no_model() {
    let mut world = world(true);
    let model = spawn(&mut world);
    let wrong = rig_of(vec![
        part("Hips", None),
        part("Chest", None),
        part("LeftArn", None),
    ]);
    let error = reload_prefab_rigs(&mut world, &path(), &prefab(wrong)).unwrap_err();
    assert_eq!(
        error.to_string(),
        "root.children[1].physics_rig.parts[2].bone: assets/models/rig.glb has no bone LeftArn. \
         Did you mean LeftArm?"
    );
    assert_eq!(parts(&world, model), 3);
    let chest = child(&world, model, "Chest").unwrap();
    assert!(world.get_component::<Joint>(chest).is_some());
}

#[test]
fn a_node_with_another_model_keeps_the_live_rig() {
    let mut world = world(true);
    let model = spawn(&mut world);
    let mut other = prefab(new_rig());
    let mut value = serde_json::to_value(&other).unwrap();
    value["root"]["children"][1]["model"] = json!("assets/models/other.glb");
    other = serde_json::from_value(value).unwrap();
    assert_eq!(reload_prefab_rigs(&mut world, &path(), &other).unwrap(), 0);
    assert_eq!(parts(&world, model), 3);
}

#[test]
fn a_prefab_with_no_live_model_checks_its_rigs_before_the_library_takes_them() {
    let mut world = world(true);
    let revision = library(&mut world).revision();
    let wrong = rig_of(vec![part("Hips", None), part("LeftArn", None)]);
    let error = reload_prefab_rigs(&mut world, &path(), &prefab(wrong)).unwrap_err();
    assert_eq!(
        error.to_string(),
        "root.children[1].physics_rig.parts[1].bone: assets/models/rig.glb has no bone LeftArn. \
         Did you mean LeftArm?"
    );
    assert_eq!(library(&mut world).revision(), revision);
    assert_eq!(
        reload_prefab_rigs(&mut world, &path(), &prefab(new_rig())).ok(),
        Some(0)
    );
    assert_ne!(library(&mut world).revision(), revision);
    let model = spawn(&mut world);
    assert_eq!(parts(&world, model), 2);
}

#[test]
fn a_prefab_with_two_models_changes_only_the_model_of_the_new_rig() {
    let mut world = world(true);
    let two_models = |spare: Value| -> PrefabDocument {
        serde_json::from_value(json!({
            "version": 24,
            "root": { "name": "Enemy", "children": [
                { "name": "Lamp" },
                { "name": "Body", "model": MODEL, "physics_rig": full_rig() },
                { "name": "Spare", "model": MODEL, "physics_rig": spare }
            ] }
        }))
        .unwrap()
    };
    let prefabs = BTreeMap::from([(PREFAB.to_owned(), two_models(full_rig()))]);
    world.insert_resource(PrefabLibrary::new(prefabs).unwrap());
    let enemy = {
        let library = library(&mut world);
        let instance: PrefabInstanceNode =
            serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
        spawn_prefab(&mut world, &library, &instance, None).unwrap()
    };
    let (body, spare) = (
        child(&world, enemy, "Body").unwrap(),
        child(&world, enemy, "Spare").unwrap(),
    );
    assert_eq!(
        reload_prefab_rigs(&mut world, &path(), &two_models(new_rig())).ok(),
        Some(1)
    );
    assert_eq!(parts(&world, body), 3);
    assert_eq!(parts(&world, spare), 2);
}

#[test]
fn the_export_of_an_instance_writes_its_changed_rig_and_the_file_loads_again() {
    let mut world = world(true);
    let model = spawn(&mut world);
    let enemy = phi_scene::ancestors(&world, model).last().unwrap();
    let text = serde_json::to_string(&serde_json::to_value(prefab(full_rig())).unwrap()).unwrap();
    let unchanged =
        phi_scene::export_prefab_instance(&world, &path(), enemy, text.as_bytes()).unwrap();
    assert_eq!(
        unchanged["root"]["children"][1]["physics_rig"],
        serde_json::to_value(prefab(full_rig())).unwrap()["root"]["children"][1]["physics_rig"],
        "a rig with no change keeps the text of the file"
    );
    let command = json!({ "type": "set_physics_rig", "id": model.to_u64(), "rig": new_rig() });
    phi_scene::apply_scene_command(&mut world, serde_json::from_value(command).unwrap()).unwrap();
    let exported =
        phi_scene::export_prefab_instance(&world, &path(), enemy, text.as_bytes()).unwrap();
    let saved = phi_scene::parse_prefab_json(exported.to_string().as_bytes()).unwrap();
    let mut world = ragdoll_fixture::world(true);
    let prefabs = BTreeMap::from([(PREFAB.to_owned(), saved)]);
    world.insert_resource(PrefabLibrary::new(prefabs).unwrap());
    let model = spawn(&mut world);
    assert_eq!(parts(&world, model), 2);
}
