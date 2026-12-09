use std::path::Path;

use phi_core::{App, Entity, Transform2D, Vec2};
use phi_input::{InputPlugin, InputState};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const FIXED_DT: f32 = 1.0 / 60.0;

fn recorder(app: &mut App, fixed: bool) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "MouseRecorder".to_owned(),
            props: [("fixed".to_owned(), serde_json::json!(fixed))]
                .into_iter()
                .collect(),
        }]),
    );
    entity
}

fn read(app: &App, entity: Entity) -> (Vec2, Vec2) {
    let transform = app.world.get_component::<Transform2D>(entity).unwrap();
    (
        transform.position,
        Vec2::new(transform.rotation, transform.z),
    )
}

fn frame(app: &mut App, movement: Vec2, dt: f32) {
    app.world
        .get_resource_mut::<InputState>()
        .unwrap()
        .add_mouse_motion(movement);
    app.tick(dt);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
}

#[test]
fn scripts_read_the_mouse_movement_of_their_phase() {
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mouse_delta/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let fixed = recorder(&mut app, true);
    let update = recorder(&mut app, false);
    frame(&mut app, Vec2::ZERO, FIXED_DT);

    let first = Vec2::new(5.0, -3.0);
    frame(&mut app, first, 2.0 * FIXED_DT);
    assert_eq!(read(&app, fixed), (first, Vec2::ZERO));
    assert_eq!(read(&app, update), (first, first));

    let second = Vec2::new(4.0, 2.0);
    frame(&mut app, second, FIXED_DT / 2.0);
    assert_eq!(read(&app, fixed), (first, Vec2::ZERO));
    assert_eq!(read(&app, update), (first + second, second));

    let third = Vec2::new(1.0, -1.0);
    frame(&mut app, third, FIXED_DT / 2.0);
    assert_eq!(read(&app, fixed), (first + second + third, second + third));
    assert_eq!(read(&app, update), (first + second + third, third));
}
