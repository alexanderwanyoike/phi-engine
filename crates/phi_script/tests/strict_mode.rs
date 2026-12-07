//! Tests that the scripts run in strict mode.

use std::path::{Path, PathBuf};

use phi_core::{App, Transform2D};
use phi_input::InputPlugin;
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{bundle_script, BundleStyle, ScriptPlugin, ScriptRuntime, ScriptSource};

fn fixture(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(path)
}

/// Fails unless the bundle starts with the strict directive, after a hashbang line if it has one.
fn assert_strict_bundle(entry_file: &Path, style: BundleStyle) {
    let bundle = bundle_script(entry_file, style).expect("the bundle");
    let code = match bundle.strip_prefix("#!") {
        Some(hashbang) => hashbang.split_once('\n').map_or("", |(_, rest)| rest),
        None => &bundle,
    };
    assert!(
        code.starts_with("\"use strict\";"),
        "the {style:?} bundle of {} does not start with the strict directive",
        entry_file.display()
    );
}

#[test]
fn a_typescript_bundle_starts_with_the_strict_directive() {
    for style in [BundleStyle::Readable, BundleStyle::Minified] {
        assert_strict_bundle(&fixture("strict_mode/index.ts"), style);
    }
}

#[test]
fn a_javascript_bundle_starts_with_the_strict_directive() {
    for style in [BundleStyle::Readable, BundleStyle::Minified] {
        assert_strict_bundle(&fixture("throwing_step/index.js"), style);
    }
}

#[test]
fn a_module_level_function_that_writes_to_a_frozen_value_throws_a_type_error() {
    let entry_file = fixture("strict_mode/index.ts");
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "WriteFrozenValue".to_string(),
            props: serde_json::Map::new(),
        }]),
    );

    app.step_frames(1, 1.0 / 60.0);

    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    let x = app
        .world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
        .x;
    assert_eq!(
        x, 1.0,
        "the write to the frozen value did not throw a TypeError"
    );
}
