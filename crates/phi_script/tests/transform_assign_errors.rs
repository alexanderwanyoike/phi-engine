//! A script that sets a transform to `undefined` or `null` gets an error, not an identity transform.

use std::path::Path;

use phi_core::{App, Entity, Transform2D, Transform3D};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn spawn(app: &mut App, component: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    entity
}

#[test]
fn setting_a_transform_to_undefined_or_null_throws_an_error_that_names_it() {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/transform_assign_errors/index.ts"),
        )));
    let components = [
        "ClearTransform3D",
        "NullTransform3D",
        "ClearTransform2D",
        "NullTransform2D",
    ];
    let entities = components.map(|component| spawn(&mut app, component));
    app.step_frames(2, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    for (entity, component) in entities.into_iter().zip(components) {
        let x = app
            .world
            .get_component::<Transform2D>(entity)
            .unwrap()
            .position
            .x;
        assert_eq!(
            x, 1.0,
            "{component}: the set did not throw a TypeError that names the call and value"
        );
    }
}
