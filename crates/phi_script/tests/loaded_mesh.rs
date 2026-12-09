use std::path::Path;

use phi_core::{App, Transform3D};
use phi_scene::{
    Material3D, Mesh3D, MeshFileSource, MeshPath, ScenePlugin, ScriptAttachment, ScriptComponents,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn a_script_material_change_keeps_the_mesh_from_a_file() {
    let mut app = App::new();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/loaded_mesh/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let source = MeshFileSource::Asset(
        MeshPath::new("assets/models/triangle.glb#Mesh0/Primitive0").unwrap(),
    )
    .resolve(&mut app.world)
    .unwrap();
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        Mesh3D {
            source,
            material: Material3D::default(),
            visible: true,
        },
    );
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "LoadedMesh".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(2, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime.last_error().is_none(), "{:?}", runtime.last_error());
    let mesh = app.world.get_component::<Mesh3D>(entity).unwrap();
    assert_eq!(mesh.source, source);
    assert_eq!(mesh.material.roughness, 0.75);
}
