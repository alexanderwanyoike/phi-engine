use std::path::Path;

use phi_core::{App, Transform2D, Vec2};
use phi_input::{InputPlugin, InputState};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn scripts_read_the_normalized_mouse_position() {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mouse_position/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "MouseReader".to_string(),
            props: serde_json::Map::new(),
        }]),
    );

    let pointer = Vec2::new(-0.5, 0.75);
    app.world
        .get_resource_mut::<InputState>()
        .unwrap()
        .set_mouse_ndc(pointer);
    app.tick(1.0 / 60.0);

    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    let transform = app.world.get_component::<Transform2D>(entity).unwrap();
    assert_eq!(transform.position, pointer);
}
