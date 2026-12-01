//! Tests how entities move between the Rust world and the scripts.

use std::path::Path;

use phi_core::{App, Entity, Tag, Transform2D, Vec2};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime};

fn start() -> (App, Entity) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/item_counter/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(script));

    let counter = app.world.spawn();
    app.world.insert_component(counter, Transform2D::default());
    app.world.insert_component(
        counter,
        ScriptComponents(vec![ScriptAttachment {
            component: "ItemCounter".to_string(),
            props: serde_json::Map::new(),
        }]),
    );
    (app, counter)
}

fn add_item(app: &mut App) -> Entity {
    let item = app.world.spawn();
    app.world.insert_component(item, Tag("item".to_string()));
    app.world.insert_component(item, Transform2D::default());
    item
}

fn run(app: &mut App) {
    app.step_frames(2, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime.last_error.is_none(), "{:?}", runtime.last_error);
}

fn position(app: &App, entity: Entity) -> Vec2 {
    app.world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
}

#[test]
fn scripts_keep_a_change_from_another_tool() {
    let (mut app, _) = start();
    let item = add_item(&mut app);
    run(&mut app);

    let moved = Vec2::new(3.0, 4.0);
    app.world
        .get_component_mut::<Transform2D>(item)
        .unwrap()
        .position = moved;
    run(&mut app);

    assert_eq!(position(&app, item), moved);
}

#[test]
fn scripts_find_added_and_removed_entities() {
    let (mut app, counter) = start();
    let first = add_item(&mut app);
    run(&mut app);
    assert_eq!(position(&app, counter).x, 1.0);

    add_item(&mut app);
    run(&mut app);
    assert_eq!(position(&app, counter).x, 2.0);

    app.world.despawn(first);
    run(&mut app);
    assert_eq!(position(&app, counter).x, 1.0);
}
