//! Each way a script changes a transform reaches the Rust world, also for an entity that the
//! script found by name and never asked for engine data.

use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D, Transform3D};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

/// The number of changes in `TransformChanger`, one in each frame.
const CHANGES: usize = 21;

fn transforms(app: &App, entities: [Entity; 2]) -> Vec<f32> {
    let mut values = Vec::new();
    for entity in entities {
        let t3 = app.world.get_component::<Transform3D>(entity).unwrap();
        values.extend(t3.position.to_array());
        values.extend(t3.rotation.to_array());
        values.extend(t3.scale.to_array());
        let t2 = app.world.get_component::<Transform2D>(entity).unwrap();
        values.extend(t2.position.to_array());
        values.extend([t2.rotation, t2.z]);
        values.extend(t2.scale.to_array());
    }
    values
}

fn expect_no_error(app: &App) {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
}

#[test]
fn each_transform_change_of_a_script_reaches_the_world() {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/transform_changer/index.ts"),
        )));
    let changer = app.world.spawn();
    let other = app.world.spawn();
    for entity in [changer, other] {
        app.world.insert_component(entity, Transform2D::default());
        app.world.insert_component(entity, Transform3D::default());
    }
    app.world.insert_component(other, Name("Other".to_owned()));
    app.world.insert_component(
        changer,
        ScriptComponents(vec![ScriptAttachment {
            component: "TransformChanger".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(1, 1.0 / 60.0);
    expect_no_error(&app);

    for change in 0..CHANGES {
        let before = transforms(&app, [changer, other]);
        app.step_frames(1, 1.0 / 60.0);
        expect_no_error(&app);
        assert_ne!(
            transforms(&app, [changer, other]),
            before,
            "change {change} did not reach the world"
        );
    }
    let t3 = app.world.get_component::<Transform3D>(changer).unwrap();
    assert_eq!((t3.position.x, t3.position.y), (7.0, 8.0));
    let t2 = app.world.get_component::<Transform2D>(other).unwrap();
    assert_eq!((t2.position.x, t2.position.y), (12.0, 9.0));
}
