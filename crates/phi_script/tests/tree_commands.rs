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
