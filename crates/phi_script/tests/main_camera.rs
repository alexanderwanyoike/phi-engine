use std::path::Path;

use phi_core::{App, Color, Vec2, Vec3};
use phi_scene::{
    Camera2D, Camera3D, CameraClear, LayerMask, ScenePlugin, ScriptAttachment, ScriptComponents,
    ViewLayerNames, ViewLayerSelection,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn scripts_read_main_cameras_and_set_layers_and_keep_unspecified_fields() {
    let mut app = App::new();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/main_camera/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let names = ViewLayerNames::new(vec!["portal".to_owned(), "minimap".to_owned()]).unwrap();
    let mask = |name: &str| {
        names
            .mask(&ViewLayerSelection::Names(vec![name.to_owned()]))
            .unwrap()
    };
    app.insert_resource(names.clone());
    app.insert_resource(Camera2D {
        position: Vec2::new(2.0, 3.0),
        clear: CameraClear::Color(Color::rgb(0.5, 0.25, 0.125)),
        layers: mask("portal"),
        ..Default::default()
    });
    app.insert_resource(Camera3D {
        position: Vec3::new(1.0, 2.0, 3.0),
        target: Vec3::new(0.0, 0.0, -2.0),
        ..Default::default()
    });
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "MainCameraProbe".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );

    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let two = app.world.get_resource::<Camera2D>().unwrap();
    assert_eq!(two.position, Vec2::new(4.0, 5.0));
    assert_eq!(two.half_height, 8.0);
    assert_eq!(two.layers, mask("minimap"));
    let three = app.world.get_resource::<Camera3D>().unwrap();
    assert_eq!(three.position, Vec3::new(10.0, 20.0, 30.0));
    assert_eq!(three.target, Vec3::new(0.0, 0.0, -4.0));
    assert_eq!(three.fov_y_degrees, 80.0);
    assert_eq!(three.layers, mask("portal"));

    app.world.get_resource_mut::<Camera2D>().unwrap().clear =
        CameraClear::Color(Color::rgb(0.5, 0.5, 0.125));
    app.world.get_resource_mut::<Camera3D>().unwrap().up = Vec3::Z;
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let two = app.world.get_resource::<Camera2D>().unwrap();
    assert_eq!(two.position, Vec2::new(6.0, 7.0));
    assert_eq!(two.half_height, 9.0);
    assert_eq!(two.layers, mask("minimap"));
    let three = app.world.get_resource::<Camera3D>().unwrap();
    assert_eq!(three.fov_y_degrees, 55.0);
    assert_eq!(three.layers, mask("portal"));
    assert_eq!(three.up, Vec3::Z);

    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    assert_eq!(
        app.world.get_resource::<Camera2D>().unwrap().layers,
        LayerMask::ALL
    );
}
