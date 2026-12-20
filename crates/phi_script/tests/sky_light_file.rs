use std::path::Path;

use phi_asset::{AssetPlugin, AssetServer, MemoryReader};
use phi_core::{App, Transform3D};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents, Sky};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const FRAME: f32 = 1.0 / 60.0;

/// The light paths of the script, of the sky light file that `Sky` holds.
fn light_paths(app: &App) -> Option<[String; 2]> {
    let file = app.world.get_resource::<Sky>()?.light_file?;
    let server = app.world.get_resource::<AssetServer>().unwrap();
    Some([file.diffuse, file.specular].map(|cube| server.path(cube).unwrap().to_string()))
}

#[test]
fn a_script_sets_the_sky_light_file_and_removes_it_with_null() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cubes = root.join("../../tests/web/fixtures/sky-light-file");
    let reader = MemoryReader::default();
    for name in ["light-diffuse", "light-specular"] {
        let path = format!("assets/sky/{name}.ktx2");
        reader
            .insert(&path, std::fs::read(cubes.join(&path)).unwrap())
            .unwrap();
    }
    let entry = root.join("tests/fixtures/sky_light_file/index.ts");
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AssetPlugin)
        .add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "SkyLightFileExample".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );

    app.step_frames(1, FRAME);

    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    assert_eq!(
        light_paths(&app),
        Some(
            [
                "assets/sky/light-diffuse.ktx2",
                "assets/sky/light-specular.ktx2"
            ]
            .map(String::from)
        )
    );

    app.step_frames(2, FRAME);

    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    assert_eq!(light_paths(&app), None);
}
