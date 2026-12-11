//! The hooks of a phase run in entity creation order, then component order, also for entities
//! that get their first component after the scene starts.

use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const DT: f32 = 1.0 / 60.0;

fn named_entity(app: &mut App, name: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Name(name.to_owned()));
    app.world.insert_component(entity, Transform2D::default());
    entity
}

fn update_call(app: &App, name: &str) -> f32 {
    let entity = app
        .world
        .entities()
        .into_iter()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|entity_name| entity_name.0 == name)
        })
        .unwrap_or_else(|| panic!("the {name} entity exists"));
    app.world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
        .x
}

#[test]
fn entities_that_get_their_first_component_later_keep_their_creation_order() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/hook_order/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(path)));
    named_entity(&mut app, "older");
    let adder = named_entity(&mut app, "adder");
    app.world.insert_component(
        adder,
        ScriptComponents(
            ["Adder", "Recorder"]
                .into_iter()
                .map(|component| ScriptAttachment {
                    component: component.to_owned(),
                    props: serde_json::Map::new(),
                })
                .collect(),
        ),
    );
    named_entity(&mut app, "newer");

    app.tick(DT);
    app.tick(DT);

    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    let order = ["older", "adder", "newer", "spawned"].map(|name| update_call(&app, name));
    assert!(
        order.windows(2).all(|pair| pair[0] < pair[1]),
        "update calls of older, adder, newer and spawned: {order:?}"
    );
}
