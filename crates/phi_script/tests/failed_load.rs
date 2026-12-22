//! Tests that Rust does not load scripts again after a failed load until a script changes.

use std::path::Path;

use phi_core::App;
use phi_scene::ScenePlugin;
use phi_script::{ScriptPlugin, ScriptSource};

#[test]
fn a_failed_load_waits_for_a_script_change() {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/other_protocol/index.js");
    let text = phi_test_log::log_text(|| {
        let mut app = App::new();
        app.add_plugin(ScenePlugin)
            .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
        app.step_frames(3, 1.0 / 60.0);
    });
    assert_eq!(
        text.matches("Script runtime reload failed").count(),
        1,
        "Rust loaded the scripts again without a change: {text}"
    );
}
