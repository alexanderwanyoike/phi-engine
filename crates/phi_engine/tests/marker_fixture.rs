//! The animation marker fixture of the browser tests. A block character walks with step markers on
//! the base and punches with a contact marker on its upper body layer. QuickJS on the desktop
//! gives the callback log that `tests/web/browserMarkers.spec.ts` compares with the browser host.

use std::path::{Path, PathBuf};

use phi_engine::{check_names_file, GameState, LoadedProject, NamesFileState, ReplayInput};
use phi_script::ScriptRuntime;
use serde::{Deserialize, Serialize};

#[path = "../../phi_scene/tests/gltf_fixture/block_character.rs"]
mod block_character;

/// The fixed steps of the log: the walk passes five steps and the layer passes two contacts.
const STEPS: usize = 100;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct CallbackLog {
    steps: usize,
    log: Vec<String>,
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/web/fixtures/markers")
}

/// The model is made in code, as `scripts/build-markers-test.sh` makes it for the browser test.
fn quickjs_log() -> CallbackLog {
    let folder = fixture();
    let models = folder.join("assets/models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::write(models.join("block.glb"), block_character::block_character()).unwrap();
    // The project load writes a stale names file, so a model change must fail here instead.
    assert_eq!(
        check_names_file(&folder).unwrap().state,
        NamesFileState::Current,
        "Run `phi types tests/web/fixtures/markers` and commit the file."
    );
    let mut app = LoadedProject::load(&folder)
        .unwrap()
        .build_app(true)
        .unwrap();
    app.startup();
    for _ in 0..STEPS {
        ReplayInput::default().step_fixed(&mut app).unwrap();
    }
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .and_then(ScriptRuntime::first_error)
        .map(str::to_owned);
    assert_eq!(error, None);
    let state = GameState::of(&app.world);
    assert!(state.duplicates.is_empty(), "{:?}", state.duplicates);
    let mut log: Vec<String> = state
        .positions
        .into_keys()
        .filter(|name| name.starts_with("log "))
        .collect();
    log.sort();
    CallbackLog { steps: STEPS, log }
}

#[test]
fn quickjs_gives_the_committed_callback_log_of_the_browser_test() {
    let path = fixture().join("callback-log.json");
    let played = quickjs_log();
    if std::env::var_os("PHI_RECORD_MARKERS").is_some() {
        std::fs::write(&path, serde_json::to_string_pretty(&played).unwrap() + "\n").unwrap();
    }
    let committed: CallbackLog =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        played, committed,
        "Run with PHI_RECORD_MARKERS=1 to write the log again."
    );
}
