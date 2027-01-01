//! A script reads the tree that an agent changes.
#![cfg(feature = "live_tools")]

use std::path::Path;

use phi_core::{App, Entity, Name, Transform2D};
use phi_engine::rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{Hidden, ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use serde_json::{json, Map};

/// The names are digits, because `TreeReporter` puts them in its transform as numbers.
const LAMP: &str = "1";
const CART: &str = "8";

fn add_named(app: &mut App, name: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Name(name.to_owned()));
    app.world.insert_component(entity, Transform2D::default());
    entity
}

#[test]
fn a_lamp_that_an_agent_puts_under_a_hidden_cart_is_not_visible_to_the_scripts() {
    let fixture = "../phi_script/tests/fixtures/tool_changes/index.ts";
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(scripts)));
    let lamp = add_named(&mut app, LAMP);
    let cart = add_named(&mut app, CART);
    app.world.insert_component(cart, Hidden);
    let reporter = add_named(&mut app, "reporter");
    let script = ScriptAttachment {
        component: "TreeReporter".to_owned(),
        props: Map::new(),
    };
    app.world
        .insert_component(reporter, ScriptComponents(vec![script]));
    // The names of the children of the cart and of the parent of the lamp, and if the lamp shows.
    let step = |app: &mut App| {
        app.tick(0.0);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.first_error(), None);
        let seen = app.world.get_component::<Transform2D>(reporter).unwrap();
        (seen.position.x, seen.z, seen.rotation)
    };
    assert_eq!(step(&mut app), (0.0, 0.0, 1.0));

    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    let params = json!({ "id": lamp.to_u64(), "parent": cart.to_u64() });
    RpcDispatcher::new(64, 64, folder)
        .dispatch(&mut app, "scene.set_parent", params)
        .unwrap();
    assert_eq!(step(&mut app), (1.0, 8.0, 0.0));
}
