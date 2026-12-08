use std::path::Path;

use phi_core::{App, Name, Transform2D};
use phi_scene::{ChildOf, ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn scripts_build_reparent_and_destroy_a_tree() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/tree_commands/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(path)));
    let counter = app.world.spawn();
    app.world.insert_component(counter, Transform2D::default());
    app.world.insert_component(
        counter,
        ScriptComponents(vec![ScriptAttachment {
            component: "BuildTree".into(),
            props: serde_json::Map::new(),
        }]),
    );
    for _ in 0..3 {
        app.tick(0.0);
    }
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    let (child, _) = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "child")
        .unwrap();
    assert!(app.world.get_component::<ChildOf>(child).is_none());
    assert_eq!(
        app.world
            .get_component::<Transform2D>(child)
            .unwrap()
            .position
            .x,
        -13.0
    );
    assert_eq!(
        app.world
            .get_component::<Transform2D>(counter)
            .unwrap()
            .position
            .x,
        123.0
    );
    assert_eq!(app.world.entities().len(), 4);
}
