use std::path::Path;

use phi_core::{App, Transform3D};
use phi_input::InputPlugin;
use phi_scene::{Environment, ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn a_script_changes_sky_light_through_the_environment_command() {
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sky_light/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "SkyLightExample".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(1, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    let environment = app.world.get_resource::<Environment>().unwrap();
    assert_eq!(environment.sky_light_intensity, 1.25);
    assert_eq!(environment.sky_light_rotation, 0.75);
    assert_eq!(environment.sky_turn, 0.5);
}
