use std::path::Path;

use phi_core::App;
use phi_input::{Cursor, CursorMode, InputPlugin};
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::json;

#[test]
fn playtest_input_reports_the_requested_mode_and_the_actual_cursor_state() {
    let mut app = App::new();
    app.add_plugin(InputPlugin::default());
    let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
    cursor.use_window_host();
    cursor.set_mode(CursorMode::Locked, true);
    let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
    let mut rpc = RpcDispatcher::new(64, 64, folder);
    let result = rpc.dispatch(&mut app, "playtest.input", json!({})).unwrap();
    assert_eq!(result["input"]["cursor_mode"], "locked");
    assert_eq!(result["input"]["cursor_state"], "pending");
}
