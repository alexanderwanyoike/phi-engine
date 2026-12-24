//! Tests the vibration methods of the RPC. The apps have no gamepad and no motor device.

use std::path::Path;
use std::time::Duration;

use phi_core::App;
use phi_input::{PulseGate, PulseLog, Vibration, VibrationStatus};
use phi_rpc::{ProjectFolder, RpcDispatcher, INVALID_PARAMS};
use serde_json::{json, Value};

/// The JSON-RPC code of a method that failed.
const SERVER_ERROR: i32 = -32000;

struct VibrationRpc {
    app: App,
    rpc: RpcDispatcher,
}

impl VibrationRpc {
    /// An app with no input plugin.
    fn without_vibration() -> Self {
        let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
        Self {
            app: App::new(),
            rpc: RpcDispatcher::new(64, 64, folder),
        }
    }

    fn new() -> Self {
        let mut rpc = Self::without_vibration();
        rpc.app.insert_resource(Vibration::default());
        rpc
    }

    fn vibration(&mut self) -> &mut Vibration {
        self.app.world.resource_or_default::<Vibration>()
    }

    /// The code and the message of a call that must fail.
    fn refuse(&mut self, method: &str, params: Value) -> (i32, String) {
        let error = self
            .rpc
            .dispatch_with_code(&mut self.app, method, params)
            .expect_err("the call must fail");
        (error.code, error.message)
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

#[test]
fn a_wrong_pulse_gives_the_rule_of_the_script_and_plays_nothing() {
    let mut rpc = VibrationRpc::new();
    let both = "needs one strength or a low and a high level, not both, such as \
                { \"strength\": 0.5, \"seconds\": 0.2 } or { \"low\": 0.8, \"high\": 0.2, \"seconds\": 0.2 }";
    for (params, text) in [
        (json!({ "strength": 0.5, "low": 0.5, "seconds": 0.2 }), both),
        (
            json!({ "strength": 0.5, "low": 0.5, "high": 0.5, "seconds": 0.2 }),
            both,
        ),
        (
            json!({ "seconds": 0.2 }),
            "needs a strength from 0 to 1, such as",
        ),
        (
            json!({ "low": 0.5, "seconds": 0.2 }),
            "needs a high level from 0 to 1, such as",
        ),
        (
            json!({ "high": 0.5, "seconds": 0.2 }),
            "needs a low level from 0 to 1, such as",
        ),
        (
            json!({ "strength": 1.5, "seconds": 0.2 }),
            "/strength must be between 0.0 and 1.0",
        ),
        (
            json!({ "low": -0.1, "high": 0.5, "seconds": 0.2 }),
            "/low must be between 0.0 and 1.0",
        ),
        (json!({ "strength": 0.5, "seconds": 0 }), "/seconds"),
        (json!({ "strength": 0.5, "seconds": 6 }), "/seconds"),
        (
            json!({ "strength": 0.5, "seconds": 1e-50 }),
            "a pulse must have more than 0",
        ),
        (
            json!({ "strength": 0.5 }),
            "\"seconds\" is a required property",
        ),
        (
            json!({ "strength": null, "seconds": 0.2 }),
            "/strength: null",
        ),
        (
            json!({ "strength": 2, "low": 0.5, "seconds": 0.2 }),
            "/strength must be between",
        ),
        (
            json!({ "strength": 0.5, "seconds": 0.2, "loop": true }),
            "loop",
        ),
    ] {
        let (code, message) = rpc.refuse("input.vibrate", params.clone());
        assert_eq!(code, INVALID_PARAMS, "{params}: {message}");
        assert!(message.contains(text), "{params}: {message}");
    }
    assert_eq!(rpc.vibration().log().iter().count(), 0);
}

#[test]
fn an_app_with_no_vibration_gives_an_error_for_each_method() {
    let mut rpc = VibrationRpc::without_vibration();
    for (method, params) in [
        ("input.vibration", json!({})),
        ("input.vibrate", json!({ "strength": 0.5, "seconds": 0.2 })),
        ("input.stop_vibration", json!({})),
    ] {
        let (code, message) = rpc.refuse(method, params);
        assert_eq!(code, SERVER_ERROR, "{method}: {message}");
        assert!(message.contains("no input plugin"), "{method}: {message}");
    }
}

#[test]
fn a_stop_ends_the_pulse_that_plays_and_the_motors_are_at_0() {
    let mut rpc = VibrationRpc::new();
    // A pad with no device: the test checks the levels, and no motor moves.
    rpc.vibration().set_pad(VibrationStatus::Ready);
    rpc.call(
        "input.vibrate",
        json!({ "low": 0.5, "high": 0.25, "seconds": 1 }),
    );
    rpc.vibration()
        .advance(Duration::from_millis(16), PulseGate::Open);
    let playing = rpc.call("input.vibration", json!({}));
    assert_eq!(playing["motors"], json!({ "low": 0.5, "high": 0.25 }));

    let stopped = rpc.call("input.stop_vibration", json!({}));

    assert_eq!(stopped["status"], "ready");
    assert_eq!(stopped["motors"], json!({ "low": 0.0, "high": 0.0 }));
    assert_eq!(stopped["pulses"].as_array().unwrap().len(), 1);
}

#[test]
fn the_log_keeps_the_last_256_pulses() {
    let mut rpc = VibrationRpc::new();
    let count = PulseLog::CAPACITY + 44;
    // Each pulse has its own time, so the log shows which pulses stay.
    let seconds = |pulse: usize| (pulse + 1) as f64 / 64.0;
    for pulse in 0..count {
        rpc.call(
            "input.vibrate",
            json!({ "strength": 0.5, "seconds": seconds(pulse) }),
        );
    }

    let state = rpc.call("input.vibration", json!({}));

    let times: Vec<f64> = state["pulses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|pulse| pulse["seconds"].as_f64().unwrap())
        .collect();
    let last: Vec<f64> = (44..count).map(seconds).collect();
    assert_eq!(times, last);
}
