use std::path::{Path, PathBuf};

use phi_engine::{GameState, LoadedProject, ReplayInput};
use phi_script::ScriptRuntime;
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Update {
    input: ReplayInput,
    state: GameState,
}

fn replay_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/replay")
}

fn play() -> Vec<Update> {
    let mut app = LoadedProject::load(replay_dir().join("jump-buffer"))
        .unwrap()
        .build_app(true)
        .unwrap();
    (1..=24)
        .map(|step| {
            let input = ReplayInput {
                actions: [("jump".to_owned(), matches!(step, 1 | 2 | 11 | 12 | 18 | 19))].into(),
                ..Default::default()
            };
            input.step_fixed(&mut app);
            let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
            assert!(
                runtime.last_error().is_none(),
                "{:?}",
                runtime.first_error()
            );
            Update {
                input,
                state: GameState::of(&app.world),
            }
        })
        .collect()
}

#[test]
fn a_buffered_jump_starts_on_landing_and_replays_exactly() {
    let updates = play();
    let height = |step: usize| updates[step - 1].state.positions["Player"][1];
    assert_eq!(height(10), 0.0, "the press nine steps ago expires");
    assert_eq!(height(11), 6.0, "a press on the ground jumps");
    assert_eq!(height(22), 6.0, "the player is still falling");
    assert_eq!(height(23), 6.0, "the press five steps ago jumps on landing");
    assert_eq!(height(24), 11.0, "the second jump continues");

    let path = replay_dir().join("jump-buffer.jsonl");
    let header = serde_json::json!({"positions":["Player"], "lights":[]});
    let mut lines = vec![header.to_string()];
    lines.extend(
        updates
            .iter()
            .map(|update| serde_json::to_string(update).unwrap()),
    );
    let recorded = lines.join("\n") + "\n";
    if std::env::var_os("PHI_RECORD_JUMP_BUFFER").is_some() {
        std::fs::write(&path, &recorded).unwrap();
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap(), recorded);
}
