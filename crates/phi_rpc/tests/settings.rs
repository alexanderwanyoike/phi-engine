//! Tests the settings methods of the RPC. The settings are in memory or in a temporary folder.

use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use phi_core::{App, World};
use phi_input::Vibration;
use phi_rpc::{ProjectFolder, RpcDispatcher, INVALID_PARAMS};
use phi_storage::{SettingsActions, SettingsError, Storage, StorageTarget};
use phi_ui::UiViewport;
use serde_json::{json, Value};

/// The JSON-RPC code of a method that failed.
const SERVER_ERROR: i32 = -32000;

/// Small settings in place of the ones that `phi_engine` gives.
const ACTIONS: SettingsActions = SettingsActions { read, save, reset };

fn read(world: &World) -> Value {
    let viewport = world.get_resource::<UiViewport>();
    json!({ "ui": { "text_scale": viewport.copied().unwrap_or_default().text_scale } })
}

fn save(world: &mut World) -> Result<(), SettingsError> {
    let text = read(world).to_string();
    let storage = world.resource_or_default::<Storage>();
    storage.write_settings(text, |_| Ok(()))
}

fn reset(world: &mut World) {
    let viewport = world.resource_or_default::<UiViewport>();
    viewport.set_text_scale(1.0).unwrap();
}

struct SettingsRpc {
    app: App,
    rpc: RpcDispatcher,
}

impl SettingsRpc {
    /// A game that has no `SettingsActions`.
    fn without_actions() -> Self {
        let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
        Self {
            app: App::new(),
            rpc: RpcDispatcher::new(64, 64, folder),
        }
    }

    fn new(storage: Storage) -> Self {
        let mut rpc = Self::without_actions();
        rpc.app.insert_resource(ACTIONS);
        rpc.app.insert_resource(storage);
        rpc
    }

    fn in_memory() -> Self {
        Self::new(Storage::default())
    }

    fn in_folder(user_folder: &Path) -> Self {
        let folder = user_folder.to_owned();
        let target = StorageTarget::Folders {
            config: folder.clone(),
            data: folder,
        };
        Self::new(Storage::open(target, "Game"))
    }

    fn call(&mut self, method: &str, params: Value) -> Value {
        self.rpc
            .dispatch(&mut self.app, method, params)
            .unwrap_or_else(|error| panic!("{method} failed: {error}"))
    }

    /// The code and the message of a call that must fail.
    fn refuse(&mut self, method: &str, params: Value) -> (i32, String) {
        let error = self
            .rpc
            .dispatch_with_code(&mut self.app, method, params)
            .expect_err("the call must fail");
        (error.code, error.message)
    }

    fn vibration(&mut self) -> f32 {
        let vibration = self.app.world.resource_or_default::<Vibration>();
        vibration.strength().get()
    }

    fn text_scale(&mut self) -> f32 {
        self.app
            .world
            .resource_or_default::<UiViewport>()
            .text_scale
    }
}

fn answer(text_scale: f32, save: &str) -> Value {
    json!({ "settings": { "ui": { "text_scale": text_scale } }, "save_state": { "state": save } })
}

#[test]
fn an_agent_reads_changes_saves_and_resets_the_settings() {
    let mut rpc = SettingsRpc::in_memory();
    assert_eq!(rpc.call("settings.state", json!({})), answer(1.0, "none"));

    let set = rpc.call("settings.set", json!({ "text_scale": 2 }));
    assert_eq!(set, answer(2.0, "none"));
    assert_eq!(rpc.call("settings.save", json!({})), answer(2.0, "saved"));

    let reset = rpc.call("settings.reset", json!({}));
    assert_eq!(reset, answer(1.0, "saved"));
    assert_eq!(rpc.call("settings.state", json!({})), reset);
}

#[test]
fn a_game_that_does_not_step_gives_the_end_of_a_save() {
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = SettingsRpc::in_folder(folder.path());
    rpc.call("settings.set", json!({ "text_scale": 1.5 }));
    rpc.call("settings.save", json!({}));

    let end = Instant::now() + Duration::from_secs(10);
    while rpc.call("settings.state", json!({})) != answer(1.5, "saved") {
        assert!(Instant::now() < end, "the save did not end");
        std::thread::sleep(Duration::from_millis(2));
    }

    let file = folder.path().join("phi/games/Game/settings.toml");
    assert_eq!(
        fs::read_to_string(file).unwrap(),
        r#"{"ui":{"text_scale":1.5}}"#
    );
}

#[test]
fn a_failed_save_gives_its_reason_and_the_state_keeps_it() {
    let folder = tempfile::tempdir().unwrap();
    // Phi cannot read a folder as a file on each system.
    fs::create_dir_all(folder.path().join("phi/games/Game/settings.toml")).unwrap();
    let mut rpc = SettingsRpc::in_folder(folder.path());

    let (code, message) = rpc.refuse("settings.save", json!({}));

    assert_eq!(code, SERVER_ERROR);
    assert!(message.contains("settings.toml"), "{message}");
    let state = &rpc.call("settings.state", json!({}))["save_state"];
    assert_eq!(state["state"], "failed");
    assert_eq!(state["reason"], message);
}

#[test]
fn an_agent_sets_the_vibration_strength_the_text_scale_or_both() {
    let mut rpc = SettingsRpc::in_memory();

    rpc.call("settings.set", json!({ "vibration": 0.5 }));
    assert_eq!((rpc.text_scale(), rpc.vibration()), (1.0, 0.5));

    rpc.call("settings.set", json!({ "text_scale": 1.5, "vibration": 0 }));
    assert_eq!((rpc.text_scale(), rpc.vibration()), (1.5, 0.0));
}

#[test]
fn a_wrong_name_or_value_changes_nothing_and_the_error_names_the_field() {
    let mut rpc = SettingsRpc::in_memory();
    rpc.call(
        "settings.set",
        json!({ "text_scale": 1.5, "vibration": 0.3 }),
    );
    let limits = "/text_scale must be between 1.0 and 2.0";
    for (params, text) in [
        (json!({ "text_scale": 0.99 }), limits),
        (json!({ "text_scale": 2.01 }), limits),
        (json!({ "text_scale": 1e300 }), limits),
        (json!({ "text_scale": "2" }), "/text_scale"),
        (json!({ "text_scale": null }), "/text_scale"),
        (json!({}), "needs text_scale or vibration"),
        (
            json!({ "vibration": 1.01 }),
            "/vibration must be between 0.0 and 1.0",
        ),
        (json!({ "vibration": -0.1 }), "/vibration"),
        (json!({ "text_scale": 2, "vibration": 2 }), "/vibration"),
        (json!({ "text_scale": 3, "vibration": 0.5 }), limits),
        (json!({ "text_size": 2 }), "Accepted names: text_scale"),
        (
            json!({ "text_scale": 2, "vsync": true }),
            "unlisted argument(s): vsync",
        ),
    ] {
        let (code, message) = rpc.refuse("settings.set", params);
        assert_eq!(code, INVALID_PARAMS, "{message}");
        assert!(message.contains(text), "{message}");
        assert_eq!(rpc.text_scale(), 1.5, "{message}");
        assert_eq!(rpc.vibration(), 0.3, "{message}");
    }
}

#[test]
fn the_other_methods_take_no_parameters() {
    let mut rpc = SettingsRpc::in_memory();
    rpc.call("settings.set", json!({ "text_scale": 1.5 }));
    for method in ["settings.state", "settings.save", "settings.reset"] {
        let (code, message) = rpc.refuse(method, json!({ "text_scale": 2 }));
        assert_eq!(code, INVALID_PARAMS, "{message}");
        assert!(message.contains("Accepted names: none"), "{message}");
    }
    assert_eq!(rpc.call("settings.state", json!({})), answer(1.5, "none"));
}

#[test]
fn a_game_with_no_settings_actions_gives_an_error_and_changes_nothing() {
    let mut rpc = SettingsRpc::without_actions();
    for (method, params) in [
        ("settings.state", json!({})),
        ("settings.set", json!({ "text_scale": 1.5 })),
        ("settings.save", json!({})),
        ("settings.reset", json!({})),
    ] {
        let (code, message) = rpc.refuse(method, params);
        assert_eq!(code, SERVER_ERROR, "{message}");
        assert!(message.contains("SettingsActions"), "{method}: {message}");
    }
    let (code, message) = rpc.refuse("settings.set", json!({}));
    assert_eq!(code, INVALID_PARAMS, "{message}");
    assert_eq!(rpc.text_scale(), 1.0);
}
