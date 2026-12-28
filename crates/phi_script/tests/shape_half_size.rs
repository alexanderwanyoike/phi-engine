use std::path::Path;

use phi_core::{App, Name};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents, Shape2D, Sprite2D};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn a_script_reads_and_sets_the_half_size_of_a_shape_and_refuses_a_value_that_is_not_above_0() {
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/shape_half_size/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(fixture)));
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        Sprite2D {
            shape_half_size: 0.5,
            ..Default::default()
        },
    );
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "ShapeHalfSizeProbe".to_owned(),
            props: Default::default(),
        }]),
    );

    app.tick(1.0 / 60.0);

    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
    assert_eq!(sprite.shape_half_size, 2.0);
    let spawned = app
        .world
        .entities()
        .iter()
        .copied()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "NewShape")
        })
        .unwrap();
    let sprite = app.world.get_component::<Sprite2D>(spawned).unwrap();
    assert_eq!(
        (sprite.shape, sprite.shape_half_size),
        (Shape2D::Circle, 0.25)
    );
}
