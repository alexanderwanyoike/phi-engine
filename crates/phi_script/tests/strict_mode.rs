//! Tests that the scripts run in strict mode on the desktop.

use std::path::Path;

use phi_core::{App, Transform2D};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn a_module_level_function_that_writes_to_a_frozen_value_throws_a_type_error() {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/strict_mode/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "WriteFrozenValue".to_string(),
            props: serde_json::Map::new(),
        }]),
    );

    app.step_frames(1, 1.0 / 60.0);

    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    let x = app
        .world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
        .x;
    assert_eq!(
        x, 1.0,
        "the write to the frozen value did not throw a TypeError"
    );
}
