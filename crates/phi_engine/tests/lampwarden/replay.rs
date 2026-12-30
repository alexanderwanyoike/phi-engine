//! The recording of a careful player who wins Lampwarden: the input and the state of each
//! fixed update. The browser test `tests/web/replay.spec.ts` plays the same input and
//! compares its states with these desktop states.
//!
//! `PHI_RECORD_REPLAY=1 cargo test -p phi_engine --test lampwarden replay` records again.

use std::path::PathBuf;

use phi_core::World;
use phi_engine::{GameState, LoadedProject, ReplayInput};
use serde::{Deserialize, Serialize};

use crate::game::Game;
use crate::project::project_dir;

const POSITIONS: [&str; 10] = [
    "Warden", "Gloom1", "Gloom2", "Gloom3", "Gloom4", "Gloom5", "Barrel1", "Barrel2", "Barrel3",
    "Barrel4",
];
const LIGHTS: [&str; 6] = ["Lantern", "Lamp1", "Lamp2", "Lamp3", "Lamp4", "Lamp5"];
const WON: &str = "You kept the light";

/// The first line of the recording: the entities that it keeps of each state.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct RecordedNames {
    positions: Vec<String>,
    lights: Vec<String>,
}

/// Each other line of the recording.
#[derive(Serialize, Deserialize)]
struct Update {
    input: ReplayInput,
    state: GameState,
}

fn recording_path() -> PathBuf {
    project_dir().join("../../tests/replay/lampwarden.jsonl")
}

fn recorded_state(world: &World) -> GameState {
    let mut state = GameState::of(world);
    state
        .positions
        .retain(|name, _| POSITIONS.contains(&name.as_str()));
    state
        .world_transforms3d
        .retain(|name, _| POSITIONS.contains(&name.as_str()));
    state
        .lights
        .retain(|name, _| LIGHTS.contains(&name.as_str()));
    state
        .duplicates
        .retain(|key, _| POSITIONS.contains(&key.as_str()) || LIGHTS.contains(&key.as_str()));
    state
}

fn names() -> RecordedNames {
    RecordedNames {
        positions: POSITIONS.map(str::to_owned).to_vec(),
        lights: LIGHTS.map(str::to_owned).to_vec(),
    }
}

/// Plays as the careful player until the win, from the first fixed update of the game. The
/// player presses Start on the title first.
fn record() -> Vec<Update> {
    let mut game = Game::from_entry_scene();
    let update = |game: &Game| Update {
        input: game.controls().clone(),
        state: recorded_state(&game.app.world),
    };
    let mut updates = vec![update(&game)];
    // The title has no bar. The game scene starts when its HUD shows the oil.
    while game.screen().bars.is_empty() {
        assert!(updates.len() < 60, "the game did not start");
        game.press_first_button();
        updates.push(update(&game));
    }
    let mut is_refilling = false;
    while !game.message().contains(WON) {
        assert!(
            updates.len() < 60 * 420,
            "the player did not win in 420 seconds"
        );
        assert!(!game.message().contains("went out"), "the player lost");
        game.play_a_frame(&mut is_refilling);
        updates.push(update(&game));
    }
    updates
}

fn write_recording(updates: &[Update]) {
    let lines: Vec<String> = std::iter::once(serde_json::to_string(&names()))
        .chain(updates.iter().map(serde_json::to_string))
        .collect::<Result<_, _>>()
        .unwrap();
    let path = recording_path();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
}

#[test]
fn the_desktop_gives_the_recorded_state_for_each_recorded_input_until_the_win() {
    if std::env::var_os("PHI_RECORD_REPLAY").is_some() {
        write_recording(&record());
    }
    let recording = std::fs::read_to_string(recording_path()).unwrap();
    let mut lines = recording.lines();
    let header: RecordedNames = serde_json::from_str(lines.next().unwrap()).unwrap();
    assert_eq!(header, names());

    let mut app = LoadedProject::load(project_dir())
        .unwrap()
        .build_app(true)
        .unwrap();
    let mut last_texts = Vec::new();
    for (number, line) in lines.enumerate() {
        let recorded: Update = serde_json::from_str(line).unwrap();
        recorded
            .input
            .step_fixed(&mut app)
            .expect("the replay assets finish loading");
        let played = Update {
            input: recorded.input,
            state: recorded_state(&app.world),
        };
        assert_eq!(
            serde_json::to_string(&played).unwrap(),
            line,
            "update {number}"
        );
        last_texts = played.state.texts;
    }
    assert!(
        last_texts.iter().any(|text| text.starts_with(WON)),
        "{last_texts:?}"
    );
}
