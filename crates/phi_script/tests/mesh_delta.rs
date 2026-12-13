use std::path::Path;

use phi_core::{App, Name, Transform3D};
use phi_scene::{Mesh3D, ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn movement_only_sends_the_mesh_when_its_material_or_visibility_changes() {
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mesh_delta/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let root = app.world.spawn();
    app.world.insert_component(
        root,
        ScriptComponents(vec![ScriptAttachment {
            component: "MoveMesh".into(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(2, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    let (marker, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, n)| n.0 == "marker")
        .unwrap();
    let pose = app.world.get_component::<Transform3D>(marker).unwrap();
    assert_eq!(pose.position.x, 42.0);
    assert!(app.world.get_component::<Mesh3D>(marker).unwrap().visible);

    app.step_frames(1, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    let pose = app.world.get_component::<Transform3D>(marker).unwrap();
    assert_eq!(pose.position.x, 43.0);
    assert!(!app.world.get_component::<Mesh3D>(marker).unwrap().visible);
}
