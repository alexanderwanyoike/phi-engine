//! Scripts make a layer glow with bloom, and set the emissive value of a text.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::App;
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use phi_ui::{ElementProps, UiTree};
use serde_json::json;

const DT: f32 = 1.0 / 60.0;

/// The game with one entity that has the script `component`.
fn start(component: &str, props: &serde_json::Value) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_glow/scripts/index.ts");
    let scene = json!({
        "version": 22,
        "entities": [{
            "name": "Hud",
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "scripts": [{ "component": component, "props": props }],
        }],
    });
    let mut app = LoadedProject::from_sources(
        "[project]\nname = 'Script glow'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap();
    app.startup();
    tick(&mut app, 3);
    app
}

fn tick(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.tick(DT);
    }
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

/// The bloom of the first layer and the emissive value of its first child text.
fn glow(app: &App) -> (bool, f32) {
    let tree = app.world.get_resource::<UiTree>().unwrap();
    let (layer, _) = tree.layers().next().expect("a layer");
    let Some(ElementProps::Layer(layer_props)) = tree.get(layer).map(|element| &element.props)
    else {
        panic!("the root is a layer");
    };
    let text = tree.children(layer)[0];
    let Some(ElementProps::Text(text_props)) = tree.get(text).map(|element| &element.props)
    else {
        panic!("the child is a text");
    };
    (layer_props.bloom, text_props.emissive)
}

#[test]
fn the_bloom_of_a_layer_and_the_emissive_of_a_text_come_from_the_script() {
    let mut app = start("GlowingTitle", &json!({}));
    assert_eq!(script_error(&app), None);
    assert_eq!(glow(&app), (true, 4.0));

    tick(&mut app, 5);
    assert_eq!(script_error(&app), None);
    assert_eq!(glow(&app), (false, 0.5));
}

#[test]
fn a_negative_or_infinite_emissive_is_a_range_error_where_the_script_sets_it() {
    for (value, got) in [("option", "-1"), ("property", "Infinity")] {
        let app = start("WrongEmissive", &json!({ "value": value }));
        let error = script_error(&app).expect("the value gives a script error");
        let expected =
            format!("Text.emissive needs a finite number of 0 or more, such as 4. It got {got}.");
        assert!(error.contains(&expected), "{value}: {error}");
        assert!(error.contains("at onStart"), "{value}: {error}");
    }
}
