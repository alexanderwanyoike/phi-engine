use std::path::Path;

use phi_core::{App, Name};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn a_blueprint_with_a_bad_child_leaves_no_part_of_the_tree() {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/spawn_rollback/index.ts"),
        )));
    let actor = app.world.spawn();
    app.world.insert_component(
        actor,
        ScriptComponents(vec![ScriptAttachment {
            component: "SpawnBadChild".to_owned(),
            props: Default::default(),
        }]),
    );
    app.tick(1.0 / 60.0);
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    let names: Vec<String> = app
        .world
        .query::<Name>()
        .into_iter()
        .map(|(_, name)| name.0.clone())
        .collect();
    assert_eq!(names, vec!["marker".to_owned(), "after".to_owned()]);
}
