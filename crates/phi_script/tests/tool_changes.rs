//! Tests how the scripts see changes that other tools make to the Rust world.

use std::path::Path;

use phi_core::{App, Entity, Tag, Transform2D};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn start() -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tool_changes/index.ts"),
        )));
    app
}

fn add_scripted(app: &mut App, component: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_string(),
            props: serde_json::Map::new(),
        }]),
    );
    entity
}

fn run(app: &mut App) {
    app.step_frames(2, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
}

fn x(app: &App, entity: Entity) -> f32 {
    app.world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
        .x
}

fn set_x(app: &mut App, entity: Entity, x: f32) {
    app.world
        .get_component_mut::<Transform2D>(entity)
        .unwrap()
        .position
        .x = x;
}

#[test]
fn a_script_sets_its_old_value_again_after_a_tool_change() {
    let mut app = start();
    let kept = add_scripted(&mut app, "KeepAtZero");
    run(&mut app);

    set_x(&mut app, kept, 3.0);
    run(&mut app);

    assert_eq!(x(&app, kept), 0.0);
}

#[test]
fn scripts_see_a_tool_change_by_the_next_phase() {
    let mut app = start();
    let reporter = add_scripted(&mut app, "TargetReporter");
    let target = app.world.spawn();
    app.world
        .insert_component(target, Tag("target".to_string()));
    app.world.insert_component(target, Transform2D::default());
    run(&mut app);

    set_x(&mut app, target, 3.0);
    run(&mut app);

    assert_eq!(x(&app, reporter), 3.0);
}
