use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D, Transform3D};
use phi_scene::{ChildOf, ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn start(component: &str) -> (App, Entity) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tree_commands/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(path)));
    let counter = app.world.spawn();
    app.world.insert_component(counter, Transform2D::default());
    app.world.insert_component(
        counter,
        ScriptComponents(vec![ScriptAttachment {
            component: component.into(),
            props: serde_json::Map::new(),
        }]),
    );
    (app, counter)
}

#[test]
fn scripts_build_reparent_and_destroy_a_tree() {
    let (mut app, counter) = start("BuildTree");
    for _ in 0..3 {
        app.tick(0.0);
    }
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    let (child, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "child")
        .unwrap();
    assert!(app.world.get_component::<ChildOf>(child).is_none());
    assert_eq!(
        app.world
            .get_component::<Transform3D>(child)
            .unwrap()
            .position
            .x,
        -13.0
    );
    assert_eq!(
        app.world
            .get_component::<Transform2D>(child)
            .unwrap()
            .position
            .x,
        -13.0
    );
    assert_eq!(
        app.world
            .get_component::<Transform2D>(counter)
            .unwrap()
            .position
            .x,
        123.0
    );
    assert_eq!(app.world.entities().len(), 4);
}

#[test]
fn a_refused_parent_leaves_the_script_link_at_its_accepted_value() {
    let (mut app, counter) = start("RejectParent");
    app.tick(0.0);
    assert!(app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .first_error()
        .unwrap()
        .contains("cannot keep its world transform"));
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(counter).unwrap().z,
        1.0
    );
}

#[test]
fn a_failed_step_retries_the_new_tree() {
    let (mut app, _) = start("RetryTree");
    app.tick(0.0);
    assert_eq!(app.world.entities().len(), 1);
    app.tick(0.0);
    let (child, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "child")
        .unwrap();
    let (parent, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "parent")
        .unwrap();
    assert_eq!(
        app.world.get_component::<ChildOf>(child).unwrap().parent(),
        parent
    );
    assert_eq!(app.world.entities().len(), 3);
}

#[test]
fn an_external_tree_removal_also_removes_the_scripts_children_of_the_tree() {
    let (mut app, counter) = start("ObserveMissing");
    let owner = app.world.spawn();
    app.world.insert_component(
        owner,
        ScriptComponents(vec![ScriptAttachment {
            component: "SpawnUnderOwner".into(),
            props: serde_json::Map::new(),
        }]),
    );
    app.tick(0.0);
    assert_eq!(app.world.entities().len(), 3);
    phi_scene::despawn_tree(&mut app.world, owner);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(counter).unwrap().z,
        1.0
    );
}

#[test]
fn retry_preserves_an_optimistic_parent_of_a_new_scene_entity() {
    let (mut app, child) = start("ReparentAndRetry");
    let first = app.world.spawn();
    let other = app.world.spawn();
    app.world.insert_component(other, Name("other".into()));
    phi_scene::set_parent(
        &mut app.world,
        child,
        Some(first),
        phi_scene::KeepTransform::Local,
    )
    .unwrap();
    app.tick(0.0);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<ChildOf>(child).unwrap().parent(),
        other
    );
    assert_eq!(
        app.world.get_component::<Transform2D>(child).unwrap().z,
        1.0
    );
}

#[test]
fn detaching_a_new_child_before_its_first_snapshot_restores_root_world_reads() {
    let (mut app, counter) = start("SpawnDetach");
    app.tick(0.0);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(counter).unwrap().z,
        1.0
    );
}

#[test]
fn a_rejected_parent_change_cannot_change_which_entities_destruction_removes() {
    let (mut app, counter) = start("RejectAndDestroy");
    app.tick(0.0);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(counter).unwrap().z,
        1.0
    );
    assert!(app
        .world
        .query::<Name>()
        .iter()
        .any(|(_, name)| name.0 == "survivor"));
    assert!(!app
        .world
        .query::<Name>()
        .iter()
        .any(|(_, name)| name.0 == "doomed child"));
}

#[test]
fn a_rejected_parent_change_restores_the_sibling_order() {
    let (mut app, counter) = start("RejectSibling");
    app.tick(0.0);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(counter).unwrap().z,
        1.0
    );
}

#[test]
fn an_external_removal_of_a_script_owned_tree_retires_its_script_copies() {
    let (mut app, counter) = start("ObserveMissing");
    let actor = app.world.spawn();
    app.world.insert_component(
        actor,
        ScriptComponents(vec![ScriptAttachment {
            component: "SpawnOwnTree".into(),
            props: serde_json::Map::new(),
        }]),
    );
    app.tick(0.0);
    let (root, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "script root")
        .unwrap();
    phi_scene::despawn_tree(&mut app.world, root);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(counter).unwrap().z,
        1.0
    );
}

#[test]
fn destroying_a_tree_after_a_tool_parent_change_keeps_the_real_survivors() {
    let (mut app, counter) = start("DestroyStaleTree");
    app.tick(0.0);
    let named = |name: &str| {
        app.world
            .query::<Name>()
            .into_iter()
            .find(|(_, n)| n.0 == name)
            .unwrap()
            .0
    };
    let (old, other, survivor, new_child) = (
        named("old"),
        named("other"),
        named("survivor"),
        named("new child"),
    );
    phi_scene::set_parent(
        &mut app.world,
        survivor,
        Some(other),
        phi_scene::KeepTransform::Local,
    )
    .unwrap();
    phi_scene::set_parent(
        &mut app.world,
        new_child,
        Some(old),
        phi_scene::KeepTransform::Local,
    )
    .unwrap();
    app.tick(0.0);
    app.tick(0.0);
    assert!(app.world.is_alive(survivor));
    assert!(!app.world.is_alive(new_child));
    let counter = app.world.get_component::<Transform2D>(counter).unwrap();
    assert_eq!(counter.z, 1.0);
    assert_eq!(counter.position.x, 23.0);
}

fn named_pair(app: &mut App) -> (Entity, Entity) {
    let a = app.world.spawn();
    let b = app.world.spawn();
    for (entity, name) in [(a, "a"), (b, "b")] {
        app.world.insert_component(entity, Name(name.into()));
        app.world.insert_component(entity, Transform2D::default());
    }
    (a, b)
}

#[test]
fn retrying_parent_changes_after_an_external_edit_does_not_make_a_cycle() {
    let (mut app, counter) = start("RetryCycle");
    let (a, b) = named_pair(&mut app);
    app.tick(0.0);
    phi_scene::set_parent(&mut app.world, b, Some(a), phi_scene::KeepTransform::Local).unwrap();
    app.tick(0.0);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(counter).unwrap().z,
        1.0
    );
}

#[test]
fn correction_after_an_external_edit_does_not_make_a_cycle() {
    let (mut app, counter) = start("RejectStaleCycle");
    let (a, b) = named_pair(&mut app);
    phi_scene::set_parent(&mut app.world, a, Some(b), phi_scene::KeepTransform::Local).unwrap();
    app.tick(0.0);
    phi_scene::set_parent(&mut app.world, a, None, phi_scene::KeepTransform::Local).unwrap();
    app.tick(0.0);
    app.tick(0.0);
    assert_eq!(
        app.world.get_component::<Transform2D>(counter).unwrap().z,
        1.0
    );
}

#[test]
fn another_tool_removes_an_accepted_script_entity_from_the_scripts() {
    let (mut app, counter) = start("WatchSpawned");
    for _ in 0..3 {
        app.tick(0.0);
    }
    let (watched, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "watched")
        .expect("Rust accepted the script entity");
    let before = *app.world.get_component::<Transform2D>(counter).unwrap();
    assert_eq!((before.position.x, before.position.y), (1.0, 0.0));
    assert!(before.z > 0.0, "the watched component did not update");

    phi_scene::despawn_tree(&mut app.world, watched);
    for _ in 0..3 {
        app.tick(0.0);
    }
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    let after = *app.world.get_component::<Transform2D>(counter).unwrap();
    assert_eq!((after.position.x, after.position.y), (0.0, 1.0));
    app.tick(0.0);
    let later = app.world.get_component::<Transform2D>(counter).unwrap().z;
    assert_eq!(later, after.z, "the removed component must stop");
}

#[test]
fn a_failed_step_keeps_its_destroy_and_spawn_and_applies_each_once() {
    let (mut app, counter) = start("FailAfterCommands");
    let target = app.world.spawn();
    app.world.insert_component(target, Name("target".into()));
    app.tick(0.0);
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .unwrap()
        .to_owned();
    assert!(error.contains("fail after the commands"), "{error}");
    for _ in 0..3 {
        app.tick(0.0);
    }
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        Some(error.as_str())
    );
    assert!(!app.world.is_alive(target));
    let made = app
        .world
        .query::<Name>()
        .into_iter()
        .filter(|(_, name)| name.0 == "made")
        .count();
    assert_eq!(made, 1);
    let seen = app.world.get_component::<Transform2D>(counter).unwrap();
    assert_eq!((seen.position.x, seen.position.y), (1.0, 1.0));
}
