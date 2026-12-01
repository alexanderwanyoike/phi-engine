//! Tests how entities move between the Rust world and the scripts.

use std::path::Path;

use phi_core::{App, Color, Entity, Tag, Transform2D, Transform3D, Vec2};
use phi_input::InputPlugin;
use phi_scene::{
    Material3D, Mesh3D, MeshShape3D, PointLight, ScenePlugin, ScriptAttachment, ScriptComponents,
    Shape2D, Sprite2D,
};
use phi_script::{ScriptPlugin, ScriptRuntime};

fn start() -> (App, Entity) {
    start_with("item_counter", "ItemCounter")
}

/// Starts the scripts in a fixture folder, with the component on one entity.
fn start_with(fixture: &str, component: &str) -> (App, Entity) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join("index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(script));

    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_string(),
            props: serde_json::Map::new(),
        }]),
    );
    (app, entity)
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

#[test]
fn scripts_send_each_type_of_change() {
    let (mut app, entity) = start_with("entity_changer", "EntityChanger");
    let world = &mut app.world;
    world.insert_component(entity, Sprite2D::default());
    world.insert_component(entity, Transform3D::default());
    world.insert_component(
        entity,
        Mesh3D::new(MeshShape3D::Cube, Material3D::default()),
    );
    world.insert_component(entity, PointLight::new(Color::WHITE, 1.0, 1.0));
    run(&mut app);

    let world = &app.world;
    let sprite = world.get_component::<Sprite2D>(entity).unwrap();
    let mesh = world.get_component::<Mesh3D>(entity).unwrap();
    let light = world.get_component::<PointLight>(entity).unwrap();
    let transform = world.get_component::<Transform3D>(entity).unwrap();
    assert_eq!(
        world
            .get_component::<Transform2D>(entity)
            .unwrap()
            .rotation,
        1.0
    );
    assert_eq!(sprite.shape, Shape2D::Ring);
    assert_eq!(transform.scale.z, 2.0);
    assert_eq!(mesh.material.albedo.g, 0.25);
    assert_eq!(light.color.b, 0.5);
}
