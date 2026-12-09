use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D};
use phi_scene::{
    PhysicsEvent, PhysicsEventKind, PhysicsEvents, ScenePlugin, ScriptAttachment, ScriptComponents,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const DT: f32 = 1.0 / 60.0;

fn named_entity(app: &mut App, name: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Name(name.to_owned()));
    app.world.insert_component(entity, Transform2D::default());
    entity
}

fn fixture(hook: &str, existing_target_first: Option<bool>) -> (App, Entity) {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/component_start_order/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(path)));
    if existing_target_first == Some(true) {
        named_entity(&mut app, "target");
    }
    let spawner = named_entity(&mut app, "spawner");
    app.world.insert_component(
        spawner,
        ScriptComponents(vec![ScriptAttachment {
            component: "Spawner".to_owned(),
            props: [
                ("hook".to_owned(), hook.into()),
                (
                    "existing".to_owned(),
                    existing_target_first.is_some().into(),
                ),
            ]
            .into_iter()
            .collect(),
        }]),
    );
    if existing_target_first == Some(false) {
        named_entity(&mut app, "target");
    }
    (app, spawner)
}

fn assert_counts(app: &App, expected: [f32; 3]) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    let target = app
        .world
        .entities()
        .into_iter()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "target")
        })
        .expect("the target exists");
    let transform = app.world.get_component::<Transform2D>(target).unwrap();
    assert_eq!(
        [
            transform.position.x,
            transform.position.y,
            transform.rotation
        ],
        expected,
        "starts, fixed updates, frame updates"
    );
}

#[test]
fn a_child_spawned_in_on_start_starts_before_its_first_update() {
    let (mut app, _) = fixture("start", None);
    app.tick(DT);
    assert_counts(&app, [1.0, 0.0, 1.0]);
    app.tick(DT);
    assert_counts(&app, [1.0, 1.0, 2.0]);
}

#[test]
fn an_entity_spawned_in_a_fixed_update_starts_in_the_next_phase() {
    let (mut app, _) = fixture("fixed", None);
    app.tick(DT);
    assert_counts(&app, [1.0, 0.0, 1.0]);
    app.tick(DT);
    assert_counts(&app, [1.0, 1.0, 2.0]);
}

#[test]
fn an_entity_spawned_in_a_frame_update_starts_in_the_next_phase() {
    let (mut app, _) = fixture("update", None);
    app.tick(DT);
    assert_counts(&app, [0.0, 0.0, 0.0]);
    app.tick(DT);
    assert_counts(&app, [1.0, 1.0, 1.0]);
}

#[test]
fn an_entity_spawned_in_on_destroy_starts_in_the_next_phase() {
    let (mut app, _) = fixture("destroy", None);
    app.tick(DT);
    assert_counts(&app, [1.0, 0.0, 1.0]);
    app.tick(DT);
    assert_counts(&app, [1.0, 1.0, 2.0]);
}

#[test]
fn a_spawn_during_external_removal_starts_before_the_fixed_update() {
    let (mut app, spawner) = fixture("external", None);
    app.tick(DT);
    app.world.despawn(spawner);
    app.tick(DT);
    assert_counts(&app, [1.0, 1.0, 1.0]);
    app.tick(DT);
    assert_counts(&app, [1.0, 2.0, 2.0]);
}

#[test]
fn on_start_adds_a_component_to_an_existing_entity_in_either_tree_order() {
    for target_first in [true, false] {
        let (mut app, _) = fixture("start", Some(target_first));
        app.tick(DT);
        assert_counts(&app, [1.0, 0.0, 1.0]);
        app.tick(DT);
        assert_counts(&app, [1.0, 1.0, 2.0]);
    }
}

#[test]
fn updates_add_components_to_existing_entities_in_either_tree_order() {
    for target_first in [true, false] {
        for (hook, first, second) in [
            ("fixed", [1.0, 0.0, 1.0], [1.0, 1.0, 2.0]),
            ("update", [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ] {
            let (mut app, _) = fixture(hook, Some(target_first));
            app.tick(DT);
            assert_counts(&app, first);
            app.tick(DT);
            assert_counts(&app, second);
        }
    }
}

#[test]
fn a_component_attached_in_a_trigger_waits_for_the_next_phase() {
    let (mut app, spawner) = fixture("trigger", Some(false));
    let target = app
        .world
        .entities()
        .into_iter()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "target")
        })
        .unwrap();
    app.world.insert_resource(PhysicsEvents(vec![PhysicsEvent {
        kind: PhysicsEventKind::TriggerEnter,
        first: spawner,
        second: target,
    }]));
    app.tick(DT);
    assert_counts(&app, [1.0, 0.0, 1.0]);
    app.tick(DT);
    assert_counts(&app, [11.0, 1.0, 2.0]);
}
