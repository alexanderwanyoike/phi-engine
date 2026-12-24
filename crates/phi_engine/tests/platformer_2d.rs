//! The platformer of the HLDD of the 2D physics. A script player lands, jumps onto a platform,
//! gets a coin, goes through a gem and jumps against a wall. Chromium replays the recording.

use std::path::{Path, PathBuf};

use phi_core::App;
use phi_engine::{GameState, LoadedProject, ReplayInput};
use phi_script::ScriptRuntime;
use serde::{Deserialize, Serialize};

const STEPS: usize = 240;
const WALK_FROM: usize = 31;
const FIRST_JUMP: usize = 49;
const WALL_JUMP: usize = 180;
/// The center of the capsule is 0.9 above the floor, plus the safe margin.
const STANDING: f32 = 0.91;
const ON_THE_PLATFORM: f32 = 1.5 + STANDING;
const AT_THE_WALL: f32 = 14.0 - 0.41;
const FLOOR: f32 = 1.0;
const WALL: f32 = 2.0;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Update {
    input: ReplayInput,
    state: GameState,
}

fn replay_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/replay")
}

fn input(step: usize) -> ReplayInput {
    let walk = if step >= WALK_FROM { 1.0 } else { 0.0 };
    ReplayInput {
        axes: [("move_x".to_owned(), walk)].into(),
        actions: [("jump".to_owned(), step == FIRST_JUMP || step == WALL_JUMP)].into(),
        ..Default::default()
    }
}

fn step(app: &mut App, step: usize) -> Update {
    let input = input(step);
    input.step_fixed(app).unwrap();
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None, "step {step}");
    Update {
        input,
        state: GameState::of(&app.world),
    }
}

fn play() -> Vec<Update> {
    let mut app = LoadedProject::load(replay_dir().join("platformer-2d"))
        .unwrap()
        .build_app(true)
        .unwrap();
    (1..=STEPS).map(|index| step(&mut app, index)).collect()
}

fn value(updates: &[Update], step: usize, name: &str) -> [f32; 2] {
    updates[step - 1].state.positions2d[name]
}

fn close(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 0.02
}

#[test]
fn a_script_player_lands_jumps_onto_a_platform_and_slides_along_a_wall() {
    let updates = play();
    let player = |step| value(&updates, step, "Player");
    let contacts = |step| value(&updates, step, "Contacts")[0];

    assert!(
        close(player(WALK_FROM - 1)[1], STANDING),
        "{:?}",
        player(WALK_FROM - 1)
    );
    assert_eq!(contacts(WALK_FROM - 1), FLOOR);
    assert!(player(FIRST_JUMP + 18)[1] > ON_THE_PLATFORM);

    let on_platform = (FIRST_JUMP + 20..FIRST_JUMP + 60)
        .find(|&step| contacts(step) == FLOOR && close(player(step)[1], ON_THE_PLATFORM))
        .expect("the player lands on the platform");
    assert!((4.0..8.0).contains(&player(on_platform)[0]));

    let before_jump = player(WALL_JUMP - 1);
    assert!(close(before_jump[0], AT_THE_WALL), "{before_jump:?}");
    assert!(close(before_jump[1], STANDING), "{before_jump:?}");
    assert_eq!(contacts(WALL_JUMP - 1), FLOOR + WALL);

    let climb = WALL_JUMP + 10;
    assert!(player(climb)[1] > STANDING + 1.0, "{:?}", player(climb));
    assert!(close(player(climb)[0], AT_THE_WALL), "{:?}", player(climb));
    assert_eq!(
        contacts(climb),
        WALL,
        "the player slides along the wall in the air"
    );
    assert!(close(player(STEPS)[1], STANDING), "{:?}", player(STEPS));
    assert_eq!(contacts(STEPS), FLOOR + WALL);
}

#[test]
fn the_gem_gives_enter_and_exit_to_both_entities_and_the_destroyed_coin_gives_no_exit() {
    let updates = play();
    let last = &updates[STEPS - 1].state;
    assert_eq!(last.positions2d["Coins"][0], 1.0);
    assert!(
        !last.positions2d.contains_key("Coin"),
        "the player destroys the coin"
    );
    assert_eq!(
        last.positions2d["PlayerEvents"],
        [2.0, 1.0],
        "the coin and the gem enter, and only the gem exits"
    );
    assert_eq!(last.positions2d["GemEvents"], [1.0, 1.0]);
}

#[test]
fn the_platformer_replays_its_recording_exactly() {
    let updates = play();
    let path = replay_dir().join("platformer-2d.jsonl");
    let header = serde_json::json!({"positions": [], "lights": []});
    if std::env::var_os("PHI_RECORD_PLATFORMER_2D").is_some() {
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
    let recorded: Vec<Update> = lines
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(recorded.len(), updates.len());
    for (index, (recorded, played)) in recorded.iter().zip(&updates).enumerate() {
        assert_eq!(recorded, played, "step {}", index + 1);
    }
}
