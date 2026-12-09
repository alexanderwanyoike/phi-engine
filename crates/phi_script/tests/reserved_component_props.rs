use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use phi_core::{App, Entity, Transform2D};
use phi_scene::{SceneDocument, ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use serde_json::json;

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

fn assert_diagnostic(app: &App, key: &str, call: &str) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    let error = runtime.last_error().expect("the reserved prop must fail");
    assert!(
        error.contains(&format!(
            "{call}: Component 'Target' cannot set engine member '{key}'"
        )),
        "{error}"
    );
    assert!(error.contains("such as { speed: 2 }"), "{error}");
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
        assert_diagnostic(&app, key, "entity.addComponent()");
    }
}

#[test]
fn a_blueprint_uses_the_same_reserved_props_check() {
    for (operation, key) in [("spawnEntity", "entity"), ("spawnHook", "onDestroy")] {
        let (mut app, _) = fixture(operation);
        app.tick(1.0 / 60.0);
        assert_diagnostic(&app, key, "scene.spawn()");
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
    assert_diagnostic(&app, "scene", "scene load");
}

#[test]
fn file_and_runtime_reserved_members_match_the_component_declaration() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/reserved_component_props/member_names.ts");
    let output = Command::new("bun").arg(path).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let members: BTreeSet<String> = serde_json::from_slice(&output.stdout).unwrap();

    // Also check the old names after a future API change, so a removed member becomes legal.
    let candidates: BTreeSet<&str> = members
        .iter()
        .map(String::as_str)
        .chain([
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
        ])
        .collect();
    for key in candidates {
        let is_member = members.contains(key);
        let scene = serde_json::from_value::<SceneDocument>(json!({
            "version": 8,
            "entities": [{
                "name": "lamp",
                "scripts": [{ "component": "Target", "props": { (key): 1 } }]
            }]
        }));
        assert_eq!(scene.is_err(), is_member, "scene prop {key}");

        let (mut app, _) = fixture_with_key("dynamic", key);
        app.tick(1.0 / 60.0);
        if is_member {
            assert_diagnostic(&app, key, "entity.addComponent()");
        } else {
            assert_eq!(
                app.world
                    .get_resource::<ScriptRuntime>()
                    .unwrap()
                    .last_error(),
                None
            );
        }
    }
}

#[test]
fn unlisted_runtime_props_name_the_entity_and_nearest_field() {
    for operation in ["dynamic", "spawnUnknown"] {
        let (mut app, entity) = fixture_with_key(operation, "speeed");
        app.world
            .insert_component(entity, phi_core::Name("probe".to_owned()));
        app.tick(1.0 / 60.0);
        let error = app
            .world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error()
            .expect("an unknown field must give a script error");
        let name = if operation == "dynamic" {
            "probe"
        } else {
            "child"
        };
        assert!(
            error.contains(&format!("Entity '{name}', component 'Target'")),
            "{error}"
        );
        assert!(error.contains("speeed"), "{error}");
        assert!(error.contains("Did you mean 'speed'?"), "{error}");
    }
}

#[test]
fn a_shadowed_setter_is_not_a_writable_field() {
    let (mut app, entity) = fixture("shadowed");
    app.world
        .insert_component(entity, phi_core::Name("probe".to_owned()));
    app.tick(1.0 / 60.0);
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .unwrap();
    assert!(
        error.contains("Entity 'probe', component 'ShadowedSettings' has no field 'setting'"),
        "{error}"
    );
    assert!(error.contains("{}"), "{error}");
}

#[test]
fn an_unrelated_prop_name_gives_an_example_instead_of_a_guess() {
    let (mut app, entity) = fixture_with_key("dynamic", "completelyUnrelated");
    app.world
        .insert_component(entity, phi_core::Name("probe".to_owned()));
    app.tick(1.0 / 60.0);
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .unwrap();
    assert!(error.contains("completelyUnrelated"), "{error}");
    assert!(error.contains("Use a declared field, such as"), "{error}");
    assert!(!error.contains("Did you mean"), "{error}");
}
