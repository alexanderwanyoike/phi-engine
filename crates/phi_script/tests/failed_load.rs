//! Tests that Rust does not load scripts again after a failed load until a script changes.
//!
//! This test has its own file, because the tracing subscriber of one test thread does not see
//! the log lines reliably while other test threads run in the same process.

use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};

use phi_core::App;
use phi_scene::ScenePlugin;
use phi_script::{ScriptPlugin, ScriptSource};

/// Keeps the log text of the test, so the test can count the log lines.
#[derive(Clone, Default)]
struct LogText(Arc<Mutex<Vec<u8>>>);

impl Write for LogText {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .expect("the log text")
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_failed_load_waits_for_a_script_change() {
    let entry_file =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/other_protocol/index.js");
    let log = LogText::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let mut app = App::new();
        app.add_plugin(ScenePlugin)
            .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
        app.step_frames(3, 1.0 / 60.0);
    });
    let text = String::from_utf8(log.0.lock().expect("the log text").clone()).expect("UTF-8");
    assert_eq!(
        text.matches("Script runtime reload failed").count(),
        1,
        "Rust loaded the scripts again without a change: {text}"
    );
}
