use std::path::Path;

use phi_core::{App, Entity, Transform2D};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn app() -> App {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/reserved_component_props/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(path)));
    app
}

fn fixture_with_key(operation: &str, key: &str) -> (App, Entity) {
    let mut app = app();
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "AttachReserved".to_owned(),
            props: [
                ("operation".to_owned(), operation.into()),
                ("key".to_owned(), key.into()),
            ]
            .into_iter()
            .collect(),
        }]),
    );
    (app, entity)
}

fn fixture(operation: &str) -> (App, Entity) {
    fixture_with_key(operation, "")
}

fn assert_diagnostic(app: &App, key: &str) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    let error = runtime.last_error().expect("the reserved prop must fail");
    assert!(
        error.contains(&format!(
            "Component 'Target' cannot set engine member '{key}'"
        )),
        "{error}"
    );
}

#[test]
fn a_variable_props_object_cannot_replace_an_engine_member() {
    for (operation, key) in [
        ("addEntity", "entity"),
        ("addScene", "scene"),
        ("addHook", "onStart"),
    ] {
        let (mut app, _) = fixture(operation);
        app.tick(1.0 / 60.0);
        assert_diagnostic(&app, key);
    }
}

#[test]
fn a_blueprint_uses_the_same_reserved_props_check() {
    for (operation, key) in [("spawnEntity", "entity"), ("spawnHook", "onDestroy")] {
        let (mut app, _) = fixture(operation);
        app.tick(1.0 / 60.0);
        assert_diagnostic(&app, key);
    }
}

#[test]
fn a_game_setting_in_a_variable_props_object_still_works() {
    let (mut app, entity) = fixture("valid");
    app.tick(1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    assert_eq!(
        app.world
            .get_component::<Transform2D>(entity)
            .unwrap()
            .position
            .x,
        7.0
    );
}

#[test]
fn an_attachment_from_the_world_cannot_replace_an_engine_member() {
    let mut app = app();
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "Target".to_owned(),
            props: [("scene".to_owned(), 1.into())].into_iter().collect(),
        }]),
    );
    app.tick(1.0 / 60.0);
    assert_diagnostic(&app, "scene");
}

#[test]
fn all_reserved_engine_members_are_rejected_by_the_runtime() {
    for key in [
        "constructor",
        "__proto__",
        "entity",
        "scene",
        "interfaceElements",
        "ui",
        "transform2d",
        "transform3d",
        "sprite2d",
        "mesh3d",
        "pointLight",
        "spotLight",
        "removeUi",
        "getComponent",
        "destroySelf",
        "log",
        "onStart",
        "onFixedUpdate",
        "onUpdate",
        "onDestroy",
    ] {
        let (mut app, _) = fixture_with_key("dynamic", key);
        app.tick(1.0 / 60.0);
        assert_diagnostic(&app, key);
    }
}
