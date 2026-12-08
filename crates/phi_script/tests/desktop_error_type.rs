use std::path::Path;

use phi_core::App;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn step_error(kind: &str) -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/desktop_error_type/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(path)));
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "ThrowError".to_owned(),
            props: [("kind".to_owned(), kind.into())].into_iter().collect(),
        }]),
    );
    app.tick(1.0 / 60.0);
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .expect("the fixture must throw")
        .to_owned()
}

#[test]
fn the_desktop_reports_the_error_name_message_and_stack() {
    for (kind, message) in [
        ("TypeError", "'speed' is read-only"),
        ("RangeError", "Number out of range."),
        ("ReferenceError", "Missing reference."),
        ("SyntaxError", "Invalid syntax."),
        ("Error", "General error."),
    ] {
        let error = step_error(kind);
        let exception = error
            .strip_prefix("JavaScript runtime error: component step error: ")
            .unwrap_or_else(|| panic!("unexpected step error: {error}"));
        let (heading, stack) = exception
            .split_once('\n')
            .expect("the error has stack text");
        assert_eq!(heading, format!("{kind}: {message}"));
        assert!(stack.contains("at onStart"), "{stack}");
    }
}

#[test]
fn a_custom_error_keeps_its_exact_stack_text() {
    assert_eq!(
        step_error("CustomError"),
        "JavaScript runtime error: component step error: CustomError: Custom error.\n  first frame\n  second frame\n"
    );
}
