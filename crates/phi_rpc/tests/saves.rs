//! Tests the save methods of the RPC. The saves are in memory or in a temporary folder.

use std::fs;
use std::path::Path;

use phi_core::App;
use phi_rpc::{ProjectFolder, RpcDispatcher, INVALID_PARAMS};
use phi_storage::{Storage, StorageTarget};
use serde_json::{json, Value};

/// The JSON-RPC code of a method that failed.
const SERVER_ERROR: i32 = -32000;

struct SavesRpc {
    app: App,
    rpc: RpcDispatcher,
}

impl SavesRpc {
    fn new(storage: Storage) -> Self {
        let mut app = App::new();
        app.insert_resource(storage);
        let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
        Self {
            app,
            rpc: RpcDispatcher::new(64, 64, folder),
        }
    }

    fn in_memory() -> Self {
        Self::new(Storage::default())
    }

    /// The saves of a user, whose files have these paths in `saves` and these texts.
    fn in_folder(user_folder: &Path, files: &[(&str, &str)]) -> Self {
        let saves = user_folder.join("phi/games/Game/saves");
        for (path, text) in files {
            let file = saves.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        let data = user_folder.to_owned();
        Self::new(Storage::open(
            StorageTarget::Folders {
                config: data.clone(),
                data,
            },
            "Game",
        ))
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

    fn write(&mut self, slot: &str, version: u32, data: Value) -> Value {
        let params = json!({ "file": "progress", "slot": slot, "version": version, "data": data });
        self.call("saves.write", params)
    }
}

#[test]
fn an_agent_writes_reads_lists_and_deletes_a_save() {
    let mut rpc = SavesRpc::in_memory();
    let empty = json!({ "saves": [], "unlisted": [] });
    assert_eq!(rpc.call("saves.list", json!({})), empty);

    let main = rpc.write("main", 2, json!({ "level": 7 }));
    let expected = json!({
        "file": "progress", "slot": "main", "version": 2, "size": 11, "state": "saved"
    });
    assert_eq!(main, expected);
    let pip = rpc.write("pip", 1, json!([0.1, 9_007_199_254_740_993_u64]));

    let list = json!({ "saves": [main, pip], "unlisted": [] });
    assert_eq!(rpc.call("saves.list", json!({})), list);
    let read = rpc.call("saves.read", json!({ "file": "progress", "slot": "pip" }));
    assert_eq!(read["data"].to_string(), "[0.1,9007199254740993]");
    // With no slot, a call uses the slot `main`, as `SaveFile` does.
    let read = rpc.call("saves.read", json!({ "file": "progress" }));
    assert_eq!(read["slot"], "main");
    assert_eq!(read["data"], json!({ "level": 7 }));

    let new = json!({
        "file": "progress", "slot": "main", "version": null, "size": null, "state": "new"
    });
    assert_eq!(rpc.call("saves.delete", json!({ "file": "progress" })), new);
    assert_eq!(rpc.call("saves.list", json!({}))["saves"], json!([pip]));
    let read = rpc.call("saves.read", json!({ "file": "progress" }));
    assert_eq!(read["state"], "new");
    assert_eq!(read["data"], Value::Null);
}

#[test]
fn a_call_with_a_bad_name_or_a_bad_version_gives_the_reason() {
    let mut rpc = SavesRpc::in_memory();
    rpc.write("main", 2, json!({ "level": 7 }));
    for (method, params, expected, text) in [
        (
            "saves.write",
            json!({ "file": "../other", "version": 1, "data": {} }),
            INVALID_PARAMS,
            "../other",
        ),
        (
            "saves.read",
            json!({ "file": "progress", "slot": "nul" }),
            INVALID_PARAMS,
            "nul",
        ),
        (
            "saves.write",
            json!({ "file": "progress", "version": 0, "data": {} }),
            INVALID_PARAMS,
            "version",
        ),
        (
            "saves.write",
            json!({ "file": "progress", "version": 3, "data": 7 }),
            INVALID_PARAMS,
            "data",
        ),
        (
            "saves.write",
            json!({ "file": "progress", "version": 1, "data": {} }),
            SERVER_ERROR,
            "the slot has data of version 2",
        ),
        (
            "saves.write",
            json!({ "file": "Progress", "version": 2, "data": {} }),
            SERVER_ERROR,
            "differs from 'progress' only in upper and lower case",
        ),
        (
            "saves.read",
            json!({ "file": "progress", "slot": "Main" }),
            SERVER_ERROR,
            "differs from 'main' only in upper and lower case",
        ),
        (
            "saves.write",
            json!({ "file": "progress", "version": 2, "data": ["x".repeat(1024 * 1024)] }),
            SERVER_ERROR,
            "a slot has at most 1048576",
        ),
    ] {
        let (code, message) = rpc.refuse(method, params);
        assert!(message.contains(text), "{message}");
        assert_eq!(code, expected, "{message}");
    }
    let read = rpc.call("saves.read", json!({ "file": "progress" }));
    assert_eq!(read["data"], json!({ "level": 7 }));
}

#[test]
fn a_save_in_a_file_shows_its_state() {
    let user_folder = tempfile::tempdir().unwrap();
    let good = r#"{ "phi_save": 1, "version": 1, "data": {"level":7} }"#;
    let newer = r#"{ "phi_save": 2, "version": 1, "data": {} }"#;
    let files = [
        ("progress/good.json", good),
        ("progress/newer.json", newer),
        ("progress/damaged.json", "{"),
        // A file in the place of a folder, so Phi cannot list it.
        ("score", ""),
    ];
    let mut rpc = SavesRpc::in_folder(user_folder.path(), &files);

    let list = rpc.call("saves.list", json!({}));

    let states: Vec<_> = list["saves"]
        .as_array()
        .unwrap()
        .iter()
        .map(|save| (save["slot"].as_str(), save["state"].as_str(), &save["size"]))
        .collect();
    let null = Value::Null;
    assert_eq!(
        states,
        [
            (Some("damaged"), Some("recovered"), &null),
            (Some("good"), Some("loaded"), &json!(11)),
            (Some("newer"), Some("newer"), &null),
        ]
    );
    let unlisted = &list["unlisted"][0];
    assert_eq!(unlisted["file"], "score");
    let reason = unlisted["reason"].as_str().unwrap();
    assert!(reason.contains("saves/score"), "{reason}");
    let read = rpc.call("saves.read", json!({ "file": "score" }));
    assert_eq!(read["state"], "failed");
    let reason = read["reason"].as_str().unwrap();
    assert!(reason.contains("saves/score"), "{reason}");

    // The end of the write comes with no step of the game.
    rpc.write("good", 1, json!({ "level": 8 }));
    let storage = rpc.app.world.get_resource_mut::<Storage>().unwrap();
    storage.finish();
    let read = rpc.call("saves.read", json!({ "file": "progress", "slot": "good" }));
    assert_eq!(read["state"], "saved");
    assert_eq!(read["data"], json!({ "level": 8 }));
}
