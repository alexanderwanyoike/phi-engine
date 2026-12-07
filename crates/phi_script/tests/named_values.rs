//! Tests the named values of `phi-engine/math`, such as `Vector3.Up` and `Color.White`.

use std::path::Path;

use phi_core::{App, Color, Entity, Transform2D, Transform3D, Vec2, Vec3};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents, Sprite2D};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

/// A value that no named value has, so that the test sees when the script copies a value.
const START: f32 = 0.5;

/// Each named value and its fields.
const NAMED_VALUES: [(&str, &[f32]); 9] = [
    ("Vector2.Zero", &[0.0, 0.0]),
    ("Vector2.One", &[1.0, 1.0]),
    ("Vector2.Right", &[1.0, 0.0]),
    ("Vector2.Up", &[0.0, 1.0]),
    ("Vector3.Zero", &[0.0, 0.0, 0.0]),
    ("Vector3.One", &[1.0, 1.0, 1.0]),
    ("Vector3.Up", &[0.0, 1.0, 0.0]),
    ("Color.White", &[1.0, 1.0, 1.0, 1.0]),
    ("Color.Black", &[0.0, 0.0, 0.0, 1.0]),
];

/// Starts a script component with the name of a named value in its `value` property.
fn start(component: &str, name: &str) -> (App, Entity) {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/named_values/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));

    let entity = app.world.spawn();
    let transform2d = Transform2D {
        position: Vec2::splat(START),
        ..Transform2D::default()
    };
    app.world.insert_component(entity, transform2d);
    let transform3d = Transform3D {
        position: Vec3::splat(START),
        ..Transform3D::default()
    };
    app.world.insert_component(entity, transform3d);
    let sprite = Sprite2D {
        color: Color::rgba(START, START, START, START),
        ..Sprite2D::default()
    };
    app.world.insert_component(entity, sprite);
    let mut props = serde_json::Map::new();
    props.insert("value".to_string(), name.into());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_string(),
            props,
        }]),
    );
    (app, entity)
}

fn last_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.last_error().map(str::to_string)
}

/// Reads the fields that the fixture copied to the entity from the named value.
fn copied(app: &App, entity: Entity, name: &str) -> Vec<f32> {
    let world = &app.world;
    if name.starts_with("Vector2.") {
        let position = world.get_component::<Transform2D>(entity).unwrap().position;
        return position.to_array().to_vec();
    }
    if name.starts_with("Vector3.") {
        let position = world.get_component::<Transform3D>(entity).unwrap().position;
        return position.to_array().to_vec();
    }
    let color = world.get_component::<Sprite2D>(entity).unwrap().color;
    color.to_array().to_vec()
}

#[test]
fn the_named_values_have_their_values() {
    for (name, fields) in NAMED_VALUES {
        let (mut app, entity) = start("CopyNamedValue", name);
        app.step_frames(2, 1.0 / 60.0);
        assert_eq!(last_error(&app), None, "the script could not copy {name}");
        assert_eq!(copied(&app, entity, name), fields, "{name}");
    }
}

#[test]
fn a_change_to_a_named_value_throws_and_keeps_the_value() {
    for (name, fields) in NAMED_VALUES {
        let (mut app, entity) = start("ChangeNamedValue", name);
        app.step_frames(1, 1.0 / 60.0);
        let error =
            last_error(&app).unwrap_or_else(|| panic!("the change to {name} did not throw"));
        assert!(
            error.contains("is read-only"),
            "{name} gave a different error: {error}"
        );

        // The runtime keeps the last error, so only the copied fields show this update.
        app.step_frames(1, 1.0 / 60.0);
        assert_eq!(
            copied(&app, entity, name),
            fields,
            "the change changed {name}"
        );
    }
}

/// `rquickjs` evaluates the bundle in strict mode (`EvalOptions::strict` is true by default), so
/// on the desktop a write outside a class body also throws. A browser loads the same bundle with
/// a classic script, where the write fails with no error until the Bug card "Game scripts run in
/// strict mode on the desktop and in the browser" is done.
#[test]
fn a_write_outside_a_class_body_throws_on_the_desktop_and_keeps_the_value() {
    for (name, fields) in NAMED_VALUES {
        let (mut app, entity) = start("WriteNamedValue", name);
        app.step_frames(1, 1.0 / 60.0);
        let error = last_error(&app).unwrap_or_else(|| panic!("the write to {name} did not throw"));
        assert!(
            error.contains("is read-only"),
            "{name} gave a different error: {error}"
        );

        // The runtime keeps the last error, so only the copied fields show this update.
        app.step_frames(1, 1.0 / 60.0);
        assert_eq!(
            copied(&app, entity, name),
            fields,
            "the write changed {name}"
        );
    }
}
