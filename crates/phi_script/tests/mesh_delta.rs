use std::path::Path;

use phi_core::{App, Entity, Transform2D, Transform3D};
use phi_input::InputPlugin;
use phi_scene::{
    Material3D, Mesh3D, MeshShape3D, ScenePlugin, ScriptAttachment, ScriptComponents, Sprite2D,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn scene(script: &str) -> (App, Entity) {
    let mut app = App::new();
    let entry = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/mesh_delta")
        .join(script);
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let id = app.world.spawn();
    app.world.insert_component(id, Transform2D::default());
    app.world.insert_component(id, Transform3D::default());
    app.world.insert_component(id, Sprite2D::default());
    app.world
        .insert_component(id, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
    app.world.insert_component(
        id,
        ScriptComponents(vec![ScriptAttachment {
            component: "Mover".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    (app, id)
}

#[test]
fn a_rejected_step_retries_movement_without_sending_stale_render_data() {
    let (mut app, id) = scene("retry.ts");
    app.tick(0.0);
    app.world.get_component_mut::<Mesh3D>(id).unwrap().visible = false;
    app.tick(0.0);
    assert!(app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .unwrap()
        .contains("Rejected after flush"));
    assert_eq!(
        app.world
            .get_component::<Transform2D>(id)
            .unwrap()
            .position
            .x,
        0.0
    );
    app.tick(0.0);
    assert_eq!(
        app.world
            .get_component::<Transform2D>(id)
            .unwrap()
            .position
            .x,
        4.0
    );
    assert_eq!(
        app.world
            .get_component::<Transform3D>(id)
            .unwrap()
            .position
            .y,
        7.0
    );
    assert!(!app.world.get_component::<Mesh3D>(id).unwrap().visible);
}

#[test]
fn movement_keeps_external_edits_until_the_script_changes_render_data() {
    let (mut app, id) = scene("index.ts");
    let update = |app: &mut App| {
        app.tick(1.0 / 60.0);
        assert_eq!(
            app.world
                .get_resource::<ScriptRuntime>()
                .unwrap()
                .last_error(),
            None
        );
    };
    update(&mut app);
    app.world.get_component_mut::<Sprite2D>(id).unwrap().visible = false;
    app.world.get_component_mut::<Mesh3D>(id).unwrap().visible = false;
    update(&mut app);
    assert_eq!(
        app.world
            .get_component::<Transform2D>(id)
            .unwrap()
            .position
            .x,
        4.0
    );
    assert!(!app.world.get_component::<Sprite2D>(id).unwrap().visible);
    update(&mut app);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(id)
            .unwrap()
            .position
            .y,
        7.0
    );
    assert!(!app.world.get_component::<Mesh3D>(id).unwrap().visible);
    app.world.get_component_mut::<Sprite2D>(id).unwrap().visible = true;
    app.world.get_component_mut::<Mesh3D>(id).unwrap().visible = true;
    update(&mut app);
    assert!(!app.world.get_component::<Sprite2D>(id).unwrap().visible);
    assert!(!app.world.get_component::<Mesh3D>(id).unwrap().visible);
    assert_eq!(
        app.world
            .get_component::<Transform2D>(id)
            .unwrap()
            .position
            .y,
        5.0
    );
    assert_eq!(
        app.world
            .get_component::<Transform3D>(id)
            .unwrap()
            .position
            .z,
        9.0
    );
}

#[test]
fn disabled_interpolation_reads_the_queued_move_on_retry() {
    use phi_scene::{Body, BodyKind, PhysicsInterpolationEnabled};

    let (mut app, id) = scene("retry.ts");
    app.insert_resource(PhysicsInterpolationEnabled(false));
    app.world.insert_component(
        id,
        Body {
            kind: BodyKind::Kinematic,
            ..Body::default()
        },
    );
    app.tick(0.0);
    app.tick(0.0);
    assert!(app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .unwrap()
        .contains("Rejected after flush"));
    app.tick(0.0);
    let position = app.world.get_component::<Transform3D>(id).unwrap().position;
    let seen = app.world.get_component::<Transform2D>(id).unwrap().position;
    assert_eq!(position.x, 7.0);
    assert_eq!(seen.x, 7.0);
}
