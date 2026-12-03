//! Tests that the scripts get the device of the last input, to show the matching control help.

use std::path::Path;

use phi_core::{App, Transform2D, Vec2};
use phi_input::{InputPlugin, InputState, KeyCode};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn the_scripts_get_the_device_of_the_last_input() {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/device_reader/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "DeviceReader".to_string(),
            props: serde_json::Map::new(),
        }]),
    );
    let mut device_after = |change: &dyn Fn(&mut InputState)| {
        change(app.world.get_resource_mut::<InputState>().unwrap());
        app.tick(1.0 / 60.0);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.last_error(), None);
        let transform = app.world.get_component::<Transform2D>(entity).unwrap();
        transform.position.x
    };

    assert_eq!(device_after(&|_| {}), 0.0, "the keyboard before any input");
    assert_eq!(device_after(&|input| input.set_mouse_ndc(Vec2::X)), 1.0);
    assert_eq!(device_after(&|input| input.set_key(KeyCode::A, true)), 0.0);
}
