//! The committed recording of a replay test.

use std::path::Path;

use phi_engine::GameState;

/// Compares the states with the recording at `path`, one JSON state on each line. With the
/// environment variable `record_variable` set, it first writes the states to that file.
pub fn assert_recording(path: &Path, record_variable: &str, states: &[GameState]) {
    if std::env::var_os(record_variable).is_some() {
        let lines: Vec<String> = states
            .iter()
            .map(|state| serde_json::to_string(state).unwrap())
            .collect();
        std::fs::write(path, lines.join("\n") + "\n").unwrap();
    }
    let committed: Vec<GameState> = std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        states,
        committed.as_slice(),
        "Run with {record_variable}=1 to write the recording again."
    );
}
