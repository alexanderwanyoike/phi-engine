use std::path::{Path, PathBuf};

use phi_core::{App, Name};
use phi_engine::{GameState, LoadedProject, ReplayInput};
use phi_scene::ScriptComponents;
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

fn step_jump(app: &mut App, pressed: bool) -> ReplayInput {
    let input = ReplayInput {
        actions: [("jump".to_owned(), pressed)].into(),
        ..Default::default()
    };
    input.step_fixed(app).unwrap();
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(
        runtime.last_error().is_none(),
        "{:?}",
        runtime.first_error()
    );
    input
}

fn play() -> Vec<Update> {
    let mut app = LoadedProject::load(replay_dir().join("jump-buffer"))
        .unwrap()
        .build_app(true)
        .unwrap();
    (1..=24)
        .map(|step| Update {
            input: step_jump(&mut app, matches!(step, 1 | 2 | 11 | 12 | 18 | 19)),
            state: GameState::of(&app.world),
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
    if std::env::var_os("PHI_RECORD_JUMP_BUFFER").is_some() {
        let mut lines = vec![header.to_string()];
        lines.extend(
            updates
                .iter()
                .map(|update| serde_json::to_string(update).unwrap()),
        );
        std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    }
    let recorded = std::fs::read_to_string(&path).unwrap();
    let mut lines = recorded.lines();
    let recorded_header: serde_json::Value = serde_json::from_str(lines.next().unwrap()).unwrap();
    assert_eq!(recorded_header, header);
    let recorded_updates: Vec<Update> = lines
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(recorded_updates.len(), updates.len());
    for (index, (recorded, played)) in recorded_updates.iter().zip(&updates).enumerate() {
        assert_eq!(recorded, played, "step {}", index + 1);
    }
}

fn template_landing(buffered_press: usize) -> [f32; 2] {
    let mut app = LoadedProject::load(replay_dir().join("../../templates/3d"))
        .unwrap()
        .build_app(true)
        .unwrap();
    let mut heights = [0.0; 2];
    for step in 1..=48 {
        step_jump(
            &mut app,
            step == 1 || step == buffered_press || step == buffered_press + 1,
        );
        if step >= 47 {
            heights[step - 47] = GameState::of(&app.world).positions["Player"][1];
        }
    }
    heights
}

#[test]
fn the_3d_template_jumps_from_a_press_before_landing() {
    assert_eq!(template_landing(38), [0.8, 0.8], "the old press expires");
    let [landing, next] = template_landing(42);
    assert!(landing > 0.8, "the buffered press jumps on landing");
    assert!(next > landing, "the second jump continues");
}

fn short_jump_heights(force: f32) -> Vec<f32> {
    let mut app = LoadedProject::load(replay_dir().join("../../templates/3d"))
        .unwrap()
        .build_app(true)
        .unwrap();
    let player = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, Name(name))| name == "Player")
        .unwrap()
        .0;
    app.world
        .get_component_mut::<ScriptComponents>(player)
        .unwrap()
        .0[0]
        .props
        .insert("jumpForce".to_owned(), serde_json::json!(force));
    (1..=10)
        .map(|step| {
            step_jump(&mut app, step == 1);
            GameState::of(&app.world).positions["Player"][1]
        })
        .collect()
}

#[test]
fn a_weak_jump_stays_on_the_floor() {
    assert_eq!(short_jump_heights(0.2), vec![0.8; 10]);
}

#[test]
fn a_short_jump_does_not_use_the_same_press_twice() {
    let heights = short_jump_heights(1.0);
    assert!(heights[0] > 0.8);
    assert_eq!(&heights[3..], &[0.8; 7]);
}
