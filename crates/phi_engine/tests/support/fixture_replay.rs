//! Plays a physics replay project of `tests/fixtures` with no input, and compares it with the
//! recording of the project.

use std::collections::BTreeMap;
use std::path::PathBuf;

use phi_core::App;
use phi_engine::{GameState, LoadedProject, ReplayInput};
use phi_script::{ScriptRuntime, ScriptSource};

pub struct FixtureReplay {
    folder: PathBuf,
    pub app: App,
}

impl FixtureReplay {
    /// Loads `tests/fixtures/<name>`, with its scene `scenes/main.scn`.
    pub fn load(name: &str) -> Self {
        let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name);
        let read = |file: &str| std::fs::read_to_string(folder.join(file)).unwrap();
        let app = LoadedProject::from_sources(
            &read("phi.toml"),
            BTreeMap::from([("scenes/main.scn".to_owned(), read("scenes/main.scn"))]),
            BTreeMap::new(),
            BTreeMap::new(),
            ScriptSource::Watched(folder.join("scripts/index.ts")),
        )
        .unwrap()
        .build_app(true)
        .unwrap();
        Self { folder, app }
    }

    /// Steps one fixed update with no input, and gives the state after it.
    pub fn step(&mut self) -> GameState {
        ReplayInput::default().step_fixed(&mut self.app).unwrap();
        GameState::of(&self.app.world)
    }

    pub fn assert_no_script_error(&self) {
        let runtime = self.app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.first_error(), None);
    }

    /// Compares the states with `recording.jsonl`. With `PHI_RECORD_REPLAY` set, it first writes
    /// the states to that file.
    pub fn assert_recording(&self, states: &[GameState]) {
        let recording = self.folder.join("recording.jsonl");
        if std::env::var_os("PHI_RECORD_REPLAY").is_some() {
            let json = states
                .iter()
                .map(serde_json::to_string)
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
                .join("\n");
            std::fs::write(&recording, format!("{json}\n")).unwrap();
        }
        let expected: Vec<GameState> = std::fs::read_to_string(recording)
            .unwrap()
            .lines()
            .map(serde_json::from_str)
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(states, expected);
    }
}
