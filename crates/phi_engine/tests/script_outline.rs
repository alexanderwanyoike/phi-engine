//! Scripts set the outline of a text.

use std::collections::BTreeMap;
use std::path::Path;

use phi_core::App;
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use phi_ui::{ElementProps, TextOutline, UiColor, UiTree};
use serde_json::json;

const DT: f32 = 1.0 / 60.0;

/// The game with one entity that has the script `component`.
fn start(component: &str, props: &serde_json::Value) -> App {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/script_outline/scripts/index.ts");
    let scene = json!({
        "version": 22,
        "entities": [{
            "name": "Hud",
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "scripts": [{ "component": component, "props": props }],
        }],
    });
    let mut app = LoadedProject::from_sources(
        "[project]\nname = 'Script outline'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), scene.to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap();
    app.startup();
    tick(&mut app, 1);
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

/// The outline of the first child text of the first layer.
fn outline(app: &App) -> Option<TextOutline> {
    let tree = app.world.get_resource::<UiTree>().unwrap();
    let (layer, _) = tree.layers().next().expect("a layer");
    let text = tree.children(layer)[0];
    let Some(ElementProps::Text(props)) = tree.get(text).map(|element| &element.props) else {
        panic!("the child is a text");
    };
    props.outline
}

fn outline_of(width: f32, [r, g, b]: [f32; 3]) -> Option<TextOutline> {
    Some(TextOutline {
        width,
        color: UiColor::from([r, g, b, 1.0]),
    })
}

#[test]
fn the_outline_of_a_text_comes_from_the_script_and_its_getter_gives_a_frozen_copy() {
    let mut app = start("RunClock", &json!({}));
    assert_eq!(script_error(&app), None);
    assert_eq!(outline(&app), outline_of(4.0, [0.05, 0.06, 0.1]));

    tick(&mut app, 3);
    assert_eq!(script_error(&app), None);
    assert_eq!(outline(&app), outline_of(6.0, [0.86, 0.18, 0.1]));

    tick(&mut app, 3);
    assert_eq!(script_error(&app), None);
    assert_eq!(outline(&app), None);
}

#[test]
fn an_outline_width_of_0_or_17_is_a_range_error_where_the_script_sets_it() {
    for value in ["option", "property"] {
        for width in [0, 17] {
            let app = start("WrongOutline", &json!({ "value": value, "width": width }));
            let error = script_error(&app).expect("the width gives a script error");
            let expected = format!(
                "RangeError: Text.outline width needs a value above 0 and up to 16 UI units, such \
                 as 4. It got {width}."
            );
            assert!(error.contains(&expected), "{value} {width}: {error}");
            assert!(error.contains("at onStart"), "{value} {width}: {error}");
        }
    }
}

#[test]
fn an_outline_with_a_text_width_or_a_null_colour_is_a_range_error_where_the_script_sets_it() {
    let cases = [
        (
            "width",
            "RangeError: Text.outline width needs a value above 0 and up to 16 UI units, such as \
             4. It got \"4\".",
        ),
        (
            "color",
            "RangeError: Text.outline.color needs a Color, such as new Color(0, 0, 0). It got \
             null.",
        ),
    ];
    for value in ["option", "property"] {
        for (odd, expected) in cases {
            let app = start("OddOutline", &json!({ "value": value, "odd": odd }));
            let error = script_error(&app).expect("the outline gives a script error");
            assert!(error.contains(expected), "{value} {odd}: {error}");
            assert!(error.contains("at onStart"), "{value} {odd}: {error}");
        }
    }
}
