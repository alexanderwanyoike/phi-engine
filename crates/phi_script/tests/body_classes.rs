//! Tests that a script gets the body class of the dimension of the entity.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D, Transform3D, Vec2};
use phi_scene::{
    Body, Collider2D, Collider3D, PrefabDocument, PrefabLibrary, ScenePlugin, ScriptAttachment,
    ScriptComponents,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use serde_json::json;

fn start(component: &str) -> (App, Entity) {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/body_classes/index.ts"),
        )));
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 7,
        "root": {"name": "Placed", "body": {"kind": "dynamic"}}
    }))
    .unwrap();
    app.world.insert_resource(
        PrefabLibrary::new(BTreeMap::from([("prefabs/body.pfb".into(), prefab)])).unwrap(),
    );
    let reporter = app.world.spawn();
    app.world.insert_component(reporter, Transform2D::default());
    app.world.insert_component(
        reporter,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    (app, reporter)
}

fn add_subject(app: &mut App) -> Entity {
    let subject = app.world.spawn();
    app.world.insert_component(subject, Name("Subject".into()));
    app.world.insert_component(subject, Body::default());
    subject
}

/// Runs two frames, because Rust gets a script change after the frame, and gives the report.
fn report(app: &mut App, reporter: Entity) -> Vec2 {
    app.step_frames(2, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    let transform = app.world.get_component::<Transform2D>(reporter).unwrap();
    transform.position
}

#[test]
fn a_body_of_the_scene_has_the_class_of_its_dimension() {
    for (flat, deep, collider_2d, collider_3d, class) in [
        (true, false, false, false, 2.0),
        (false, true, false, false, 3.0),
        (true, true, false, false, 3.0),
        (true, true, true, false, 2.0),
        (true, true, false, true, 3.0),
        (false, false, true, false, 2.0),
        (false, false, false, false, 3.0),
    ] {
        let (mut app, reporter) = start("BodyClassReporter");
        let subject = add_subject(&mut app);
        if flat {
            app.world.insert_component(subject, Transform2D::default());
        }
        if deep {
            app.world.insert_component(subject, Transform3D::default());
        }
        if collider_2d {
            app.world.insert_component(subject, Collider2D::default());
        }
        if collider_3d {
            app.world.insert_component(subject, Collider3D::default());
        }
        assert_eq!(
            report(&mut app, reporter).x,
            class,
            "transforms ({flat}, {deep}), colliders ({collider_2d}, {collider_3d})"
        );
    }
}

#[test]
fn a_spawned_body_has_the_class_of_its_dimension() {
    let (mut app, reporter) = start("SpawnBodies");
    assert_eq!(report(&mut app, reporter).x, 1.0);
}

#[test]
fn a_prefab_root_gets_the_class_of_the_transform_of_its_placement() {
    let (mut app, reporter) = start("PlacePrefabs");
    assert_eq!(report(&mut app, reporter).x, 1.0);
}

#[test]
fn a_tool_that_swaps_the_collider_changes_the_class_of_the_body() {
    let (mut app, reporter) = start("BodyClassReporter");
    let subject = add_subject(&mut app);
    app.world.insert_component(subject, Collider3D::default());
    assert_eq!(report(&mut app, reporter).x, 3.0);

    app.world.remove_component::<Collider3D>(subject);
    app.world.insert_component(subject, Collider2D::default());
    assert_eq!(report(&mut app, reporter).x, 2.0);
}

#[test]
fn a_tool_that_changes_only_the_transform_changes_the_class_of_the_body() {
    let (mut app, reporter) = start("BodyClassReporter");
    let subject = add_subject(&mut app);
    app.world.insert_component(subject, Transform2D::default());
    assert_eq!(report(&mut app, reporter).x, 2.0);

    app.world.remove_component::<Transform2D>(subject);
    app.world.insert_component(subject, Transform3D::default());
    assert_eq!(report(&mut app, reporter).x, 3.0);
}

#[test]
fn a_held_body_of_the_old_class_keeps_its_last_values_as_a_removed_body_does() {
    let (mut app, reporter) = start("HeldBody");
    let subject = add_subject(&mut app);
    app.world.insert_component(subject, Collider3D::default());
    let damp = |app: &mut App, damping: f32| {
        let body = app.world.get_component_mut::<Body>(subject).unwrap();
        body.linear_damping = damping;
    };
    damp(&mut app, 0.25);
    assert_eq!(report(&mut app, reporter), Vec2::new(0.25, -1.0));

    app.world.remove_component::<Collider3D>(subject);
    app.world.insert_component(subject, Collider2D::default());
    assert_eq!(report(&mut app, reporter), Vec2::new(0.25, 0.25));

    damp(&mut app, 0.5);
    assert_eq!(report(&mut app, reporter), Vec2::new(0.25, 0.5));

    app.world.remove_component::<Body>(subject);
    assert_eq!(report(&mut app, reporter), Vec2::new(0.25, -1.0));
}

#[test]
fn a_held_body_of_the_old_class_ignores_a_change_that_comes_with_the_new_dimension() {
    let (mut app, reporter) = start("HeldBody");
    let subject = add_subject(&mut app);
    app.world.insert_component(subject, Collider3D::default());
    assert_eq!(report(&mut app, reporter), Vec2::new(0.0, -1.0));

    app.world.remove_component::<Collider3D>(subject);
    app.world.insert_component(subject, Collider2D::default());
    let body = app.world.get_component_mut::<Body>(subject).unwrap();
    body.linear_damping = 0.5;
    assert_eq!(report(&mut app, reporter), Vec2::new(0.0, 0.5));
}

#[test]
fn the_old_name_of_the_3d_body_still_works() {
    let (mut app, reporter) = start("OldBodyName");
    assert_eq!(report(&mut app, reporter).x, 1.0);
}
