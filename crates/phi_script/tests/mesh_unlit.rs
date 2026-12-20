use std::path::Path;

use phi_core::{App, Name, Transform3D};
use phi_scene::{Material3D, Mesh3D, MeshShape3D, ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn scripts_read_set_and_spawn_the_unlit_flag() {
    let mut app = App::new();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mesh_unlit/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        Mesh3D::new(
            MeshShape3D::Plane,
            Material3D {
                unlit: true,
                ..Default::default()
            },
        ),
    );
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "MeshUnlit".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    for unlit in [true, false] {
        app.step_frames(1, 1.0 / 60.0);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.last_error(), None);
        let mesh = app.world.get_component::<Mesh3D>(entity).unwrap();
        assert_eq!(mesh.material.unlit, unlit);
    }
    let spawned = app
        .world
        .entities()
        .into_iter()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "Glow")
        })
        .unwrap();
    assert!(
        app.world
            .get_component::<Mesh3D>(spawned)
            .unwrap()
            .material
            .unlit
    );
}
