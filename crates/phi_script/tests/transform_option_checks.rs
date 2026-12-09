use std::path::Path;

use phi_core::App;
use phi_scene::{PrefabDocument, PrefabLibrary, ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn check_options(operation: &str, entity_count: usize) {
    let prefab: PrefabDocument = serde_json::from_value(serde_json::json!({
        "version":16,
        "root":{"name":"room","transform3d":{"position":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]}}
    })).unwrap();
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .insert_resource(
            PrefabLibrary::new([("prefabs/room.pfb".to_owned(), prefab)].into()).unwrap(),
        )
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/transform_option_checks/index.ts"),
        )));
    let actor = app.world.spawn();
    app.world.insert_component(
        actor,
        ScriptComponents(vec![ScriptAttachment {
            component: "CheckOptions".to_owned(),
            props: [("operation".to_owned(), operation.into())]
                .into_iter()
                .collect(),
        }]),
    );
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert_eq!(app.world.entity_count(), entity_count);
}

#[test]
fn invalid_child_transform_refuses_the_tree_before_spawning() {
    check_options("tree", 1);
}

#[test]
fn transform_options_are_read_once_and_then_checked() {
    check_options("snapshot", 1);
}

#[test]
fn invalid_vector_scale_leaves_the_transform_unchanged() {
    check_options("scale", 1);
}

#[test]
fn prefab_options_are_read_once() {
    check_options("prefab", 2);
}

#[test]
fn a_prepared_child_uses_the_quaternion_it_validated() {
    check_options("quaternion", 3);
}

#[test]
fn malformed_transform_options_name_the_call_value_and_example() {
    check_options("diagnostics", 1);
}
