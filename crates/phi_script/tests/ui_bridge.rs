//! Tests the interface elements that components make with phi-engine/ui.

use std::path::Path;

use phi_core::{App, Entity, Transform2D};
use phi_input::{InputPlugin, InputState};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use phi_ui::{ElementProps, UiPlugin, UiTree};

const FRAME: f32 = 1.0 / 60.0;

fn start(fixture: &str) -> App {
    let entry_file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join("index.ts");
    let mut app = App::new();
    app.add_plugin(UiPlugin)
        .add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
    app
}

fn add(app: &mut App, component: &str, props: serde_json::Value) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_string(),
            props: props.as_object().cloned().unwrap_or_default(),
        }]),
    );
    entity
}

fn last_error(app: &App) -> Option<&str> {
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
}

/// Runs the frames and fails on a script error.
fn run(app: &mut App, frames: u32) {
    for _ in 0..frames {
        app.tick(FRAME);
        assert_eq!(last_error(app), None);
    }
}

/// Holds the action for one frame, and then releases it.
fn press(app: &mut App, action: &str) {
    for held in [true, false] {
        let input = app.world.get_resource_mut::<InputState>().unwrap();
        input.set_synthetic_action(action, held);
        run(app, 1);
    }
}

/// The text of each text element in each layer, in the order of the layers.
fn texts(app: &App) -> Vec<String> {
    let tree = app.world.get_resource::<UiTree>().unwrap();
    tree.layers()
        .flat_map(|(layer, _)| tree.children(layer))
        .filter_map(|&id| match &tree.get(id)?.props {
            ElementProps::Text(text) => Some(text.content.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn two_components_own_separate_elements_and_a_change_to_one_does_not_change_the_other() {
    let mut app = start("ui_owners");
    let oil = add(
        &mut app,
        "StatusLine",
        serde_json::json!({ "label": "oil" }),
    );
    add(
        &mut app,
        "StatusLine",
        serde_json::json!({ "label": "lamps" }),
    );
    run(&mut app, 2);
    assert_eq!(texts(&app), ["oil 0", "lamps 0"]);

    press(&mut app, "oil");
    assert_eq!(texts(&app), ["oil 1", "lamps 0"]);

    app.world.despawn(oil);
    run(&mut app, 1);
    assert_eq!(
        texts(&app),
        ["lamps 0"],
        "the elements of a removed component go"
    );
}

#[test]
fn an_element_over_the_limit_is_a_script_error_and_the_other_commands_apply() {
    let mut app = start("ui_limit");
    let entity = add(&mut app, "TooManyElements", serde_json::json!({}));
    app.tick(FRAME);

    let error = last_error(&app).expect("the limit gives a script error");
    assert!(error.contains("limit of 4096 elements"), "{error}");
    let position = app.world.get_component::<Transform2D>(entity).unwrap();
    assert_eq!(position.position.x, 1.0);
    let tree = app.world.get_resource::<UiTree>().unwrap();
    let (layer, _) = tree.layers().next().expect("the layer");
    assert_eq!(tree.children(layer).len(), UiTree::MAX_ELEMENTS - 1);
}
