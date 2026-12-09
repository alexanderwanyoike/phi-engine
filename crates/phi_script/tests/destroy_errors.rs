use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn spawn(app: &mut App, name: &str, components: &[&str]) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Name(name.to_owned()));
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(
            components
                .iter()
                .map(|name| ScriptAttachment {
                    component: (*name).to_owned(),
                    props: Default::default(),
                })
                .collect(),
        ),
    );
    entity
}

fn fixture(witness_component: &str) -> (App, Entity, Entity) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/destroy_error/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(path)));
    let witness = spawn(&mut app, "witness", &[witness_component]);
    let doomed = spawn(&mut app, "doomed", &["CleanupAlias", "CountOnDestroy"]);
    (app, witness, doomed)
}

fn assert_error(app: &App) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(
        runtime.first_error(),
        None,
        "cleanup errors must not stop the browser"
    );
    let message = runtime.last_error().expect("cleanup error reported");
    assert!(message.contains("CleanupAlias"), "{message}");
    assert!(message.contains("Cleanup failed."), "{message}");
}

#[test]
fn script_destroy_removes_the_world_entity_and_continues_the_same_phase() {
    let (mut app, witness, doomed) = fixture("DestroyFromScript");
    app.tick(1.0 / 60.0);
    assert!(!app.world.is_alive(doomed));
    let transform = app.world.get_component::<Transform2D>(witness).unwrap();
    assert_eq!(transform.position.x, 1.0);
    assert_eq!(transform.position.y, 1.0);
    assert_eq!(transform.rotation, 1.0);
    assert_error(&app);
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_component::<Transform2D>(witness)
            .unwrap()
            .rotation,
        1.0
    );
}

#[test]
fn another_tool_removes_a_throwing_component_and_updates_continue() {
    let (mut app, witness, doomed) = fixture("WatchRemoval");
    app.tick(1.0 / 60.0);
    app.world.despawn(doomed);
    app.tick(1.0 / 60.0);
    let transform = app.world.get_component::<Transform2D>(witness).unwrap();
    assert_eq!(transform.position.x, 1.0);
    assert_eq!(transform.position.y, 1.0);
    assert_eq!(transform.rotation, 1.0);
    assert_error(&app);
    app.tick(1.0 / 60.0);
    let transform = app.world.get_component::<Transform2D>(witness).unwrap();
    assert_eq!(transform.position.x, 2.0);
    assert_eq!(transform.position.y, 1.0);
    assert_eq!(transform.rotation, 1.0);
}

#[test]
fn a_second_script_error_does_not_hide_the_cleanup_error() {
    let (mut app, _, _) = fixture("DestroyThenThrow");
    app.tick(1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    let error = runtime
        .first_error()
        .expect("the independent error was fatal");
    assert!(error.contains("An independent update failed."), "{error}");
    assert!(
        error.contains("CleanupAlias: TypeError: Cleanup failed."),
        "{error}"
    );
}

#[test]
fn a_script_spawn_uses_the_registered_component_name() {
    let (mut app, _, _) = fixture("DestroySpawned");
    app.tick(1.0 / 60.0);
    assert_error(&app);
}
