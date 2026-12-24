//! Tests the vibration methods of the RPC. The apps have no gamepad and no motor device.

use std::path::Path;

use phi_core::App;
use phi_input::Vibration;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::{json, Value};

struct VibrationRpc {
    app: App,
    rpc: RpcDispatcher,
}

impl VibrationRpc {
    fn new() -> Self {
        let mut app = App::new();
        app.insert_resource(Vibration::default());
        let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
        Self {
            app,
            rpc: RpcDispatcher::new(64, 64, folder),
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        self.rpc
            .dispatch(&mut self.app, method, params)
            .unwrap_or_else(|error| panic!("{method} failed: {error}"))
    }
}

#[test]
fn an_agent_plays_a_pulse_and_reads_it_in_the_log() {
    let mut rpc = VibrationRpc::new();

    rpc.call("input.vibrate", json!({ "strength": 0.5, "seconds": 0.25 }));

    let pulse =
        json!({ "step": 0, "low": 0.5, "high": 0.5, "seconds": 0.25, "status": "no-gamepad" });
    let state = json!({
        "status": "no-gamepad",
        "motors": { "low": 0.0, "high": 0.0 },
        "pulses": [pulse],
    });
    assert_eq!(rpc.call("input.vibration", json!({})), state);
}
