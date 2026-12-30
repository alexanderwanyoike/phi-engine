//! The ragdoll scene of the browser tests: a limp fall, a powered hit, a start from a bone, a
//! blend back, and a 3D and a 2D drone panel. The desktop gives the recording that
//! `tests/web/ragdollReplay.spec.ts` compares with Chromium. The project turns on the cloth plugin
//! with no cloth, so the replay also shows that the plugin changes no step.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use phi_core::Vec3;
use phi_engine::{check_names_file, GameState, LoadedProject, NamesFileState, ReplayInput};
use phi_script::ScriptRuntime;

#[path = "../../phi_scene/tests/gltf_fixture/block_character.rs"]
mod block_character;

/// Three seconds: the ragdolls start at step 30, the blend ends at step 93 and the panels break
/// at step 120.
const STEPS: usize = 180;
/// The recording keeps the state of each 10th step, so it stays small.
const EACH: usize = 10;
/// The step in which the drones break the hinges of their panels.
const BREAK_STEP: usize = 120;

/// The state of `step`, which is a multiple of `EACH`.
fn at(states: &[GameState], step: usize) -> &GameState {
    &states[step / EACH - 1]
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/web/fixtures/ragdolls")
}

/// The two tests share one run with `cargo test`, so the scene plays only once.
fn played() -> &'static [GameState] {
    static STATES: OnceLock<Vec<GameState>> = OnceLock::new();
    STATES.get_or_init(play)
}

/// The model is made in code, as `scripts/build-ragdoll-test.sh` makes it for the browser test.
/// A runner with one process for each test writes it in each process, so each process writes its
/// own file and renames it, and a test that reads it never sees a part of a file.
fn play() -> Vec<GameState> {
    let folder = fixture();
    let models = folder.join("assets/models");
    std::fs::create_dir_all(&models).unwrap();
    let part = models.join(format!("block.glb.{}.part", std::process::id()));
    std::fs::write(&part, block_character::block_character()).unwrap();
    std::fs::rename(&part, models.join("block.glb")).unwrap();
    // The project load writes a stale names file, so a model change must fail here instead.
    assert_eq!(
        check_names_file(&folder).unwrap().state,
        NamesFileState::Current,
        "Run `phi types tests/web/fixtures/ragdolls` and commit the file."
    );
    let mut app = LoadedProject::load(&folder)
        .unwrap()
        .build_app(true)
        .unwrap();
    app.startup();
    let mut states = Vec::new();
    for step in 1..=STEPS {
        ReplayInput::default().step_fixed(&mut app).unwrap();
        if step % EACH == 0 {
            states.push(GameState::of(&app.world));
        }
    }
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .and_then(ScriptRuntime::first_error)
        .map(str::to_owned);
    assert_eq!(error, None);
    states
}

fn position(state: &GameState, key: &str) -> Vec3 {
    let found = state.positions.get(key);
    Vec3::from_array(*found.unwrap_or_else(|| panic!("no {key} in {:?}", state.positions.keys())))
}

fn head(state: &GameState, figure: &str) -> Vec3 {
    position(state, &format!("{figure}/Body/Block/Hips/Spine/Head"))
}

/// The place of a block of a figure from its hips, which follows the clip and the physics.
fn block(state: &GameState, figure: &str, path: &str) -> Vec3 {
    position(state, &format!("{figure}/Body/Block/Hips/{path}"))
        - position(state, &format!("{figure}/Body/Block/Hips"))
}

fn leg(state: &GameState, figure: &str) -> Vec3 {
    block(state, figure, "LegLeft/LegLeftBlock")
}

fn arm(state: &GameState, figure: &str) -> Vec3 {
    block(state, figure, "Spine/ArmLeft/ArmLeftBlock")
}

#[test]
fn each_part_of_the_scene_does_its_move() {
    let states = played();
    let last = states.last().unwrap();
    for state in states {
        assert!(state.duplicates.is_empty(), "{:?}", state.duplicates);
    }
    let standing = head(&states[0], "Blend back").y;
    assert!(head(last, "Limp fall").y < 0.6, "the limp figure stands");
    assert!(
        leg(at(states, 40), "Powered hit").distance(leg(at(states, 40), "From the spine")) > 0.1,
        "the hit does not move the figure from its walk"
    );
    assert!(
        head(last, "Powered hit").y > standing - 0.1,
        "the hit makes the figure fall"
    );
    assert!(
        head(at(states, 70), "Blend back").y < 1.0,
        "the blend figure does not fall"
    );
    assert!(
        (head(last, "Blend back").y - standing).abs() < 0.05,
        "no blend back to the walk"
    );
    assert!(
        arm(last, "From the spine").distance(arm(last, "Blend back")) > 0.3,
        "the upper body stays on the walk"
    );
    // The blend ends in step 93, so the blend figure walks from step 100.
    for state in states.iter().skip(100 / EACH - 1) {
        assert!(
            leg(state, "From the spine").distance(leg(state, "Blend back")) < 1e-4,
            "the legs of a start from the spine leave the walk"
        );
    }
    let from_drone = |state: &GameState, drone: &str, panel: &str| {
        position(state, panel) - position(state, drone)
    };
    for (drone, panel) in [("Drone", "Panel"), ("Drone 2D", "Panel 2D")] {
        let held = from_drone(at(states, BREAK_STEP - 10), drone, panel);
        assert!(held.y > -0.6, "{panel} does not hang on its hinge");
        let swing =
            from_drone(at(states, 50), drone, panel).x - from_drone(at(states, 70), drone, panel).x;
        assert!(swing > 0.1, "{panel} does not swing");
        assert!(
            from_drone(last, drone, panel).y < -1.5,
            "{panel} does not fall"
        );
    }
}

#[test]
fn the_desktop_gives_the_committed_recording_of_the_browser_test() {
    let path = fixture().join("recording.jsonl");
    let states = played();
    if std::env::var_os("PHI_RECORD_RAGDOLLS").is_some() {
        let lines: Vec<String> = states
            .iter()
            .map(|state| serde_json::to_string(state).unwrap())
            .collect();
        std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    }
    let committed: Vec<GameState> = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        states, committed,
        "Run with PHI_RECORD_RAGDOLLS=1 to write the recording again."
    );
}
