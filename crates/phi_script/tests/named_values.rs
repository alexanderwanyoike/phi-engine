//! Tests the named values of `phi-engine/math`, such as `Vector3.Up` and `Color.White`.

use std::path::Path;

use phi_core::{App, Color, Entity, Transform2D, Transform3D, Vec2, Vec3};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents, Sprite2D};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

/// A value that no named value has, so that the test sees when the script copies a value.
const START: f32 = 0.5;

fn start(fixture: &str, component: &str, props: serde_json::Value) -> (App, Entity) {
    let entry_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join("index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));

    let entity = app.world.spawn();
    let mut transform2d = Transform2D::default();
    transform2d.position = Vec2::splat(START);
    app.world.insert_component(entity, transform2d);
    let mut transform3d = Transform3D::default();
    transform3d.position = Vec3::splat(START);
    app.world.insert_component(entity, transform3d);
    let sprite = Sprite2D {
        color: Color::rgba(START, START, START, START),
        ..Sprite2D::default()
    };
    app.world.insert_component(entity, sprite);
    let serde_json::Value::Object(props) = props else {
        panic!("the props must be an object");
    };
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

/// Runs a script that copies the named value to the entity, and gives the entity.
fn copy(name: &str) -> (App, Entity) {
    let (mut app, entity) = start(
        "named_values",
        "CopyNamedValue",
        serde_json::json!({ "value": name }),
    );
    app.step_frames(2, 1.0 / 60.0);
    assert_eq!(last_error(&app), None, "the script could not copy {name}");
    (app, entity)
}

fn copied_vector2(name: &str) -> Vec2 {
    let (app, entity) = copy(name);
    app.world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
}

fn copied_vector3(name: &str) -> Vec3 {
    let (app, entity) = copy(name);
    app.world
        .get_component::<Transform3D>(entity)
        .unwrap()
        .position
}

fn copied_color(name: &str) -> Color {
    let (app, entity) = copy(name);
    app.world.get_component::<Sprite2D>(entity).unwrap().color
}

#[test]
fn the_named_values_of_vector2_have_their_values() {
    assert_eq!(copied_vector2("Vector2.Zero"), Vec2::ZERO);
    assert_eq!(copied_vector2("Vector2.One"), Vec2::ONE);
    assert_eq!(copied_vector2("Vector2.Right"), Vec2::X);
    assert_eq!(copied_vector2("Vector2.Up"), Vec2::Y);
}

#[test]
fn the_named_values_of_vector3_have_their_values() {
    assert_eq!(copied_vector3("Vector3.Zero"), Vec3::ZERO);
    assert_eq!(copied_vector3("Vector3.One"), Vec3::ONE);
    assert_eq!(copied_vector3("Vector3.Up"), Vec3::Y);
}

#[test]
fn the_named_values_of_color_have_their_values() {
    assert_eq!(copied_color("Color.White"), Color::WHITE);
    assert_eq!(copied_color("Color.Black"), Color::BLACK);
}
