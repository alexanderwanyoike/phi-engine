//! The ragdoll scene of the browser tests: a limp fall, a powered hit, a start from a bone, a
//! blend back, and a 3D and a 2D drone panel. The desktop gives the recording that
//! `tests/web/ragdollReplay.spec.ts` compares with Chromium.

use std::path::{Path, PathBuf};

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

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/web/fixtures/ragdolls")
}

/// The model is made in code, as `scripts/build-ragdoll-test.sh` makes it for the browser test.
fn play() -> Vec<GameState> {
    let folder = fixture();
    let models = folder.join("assets/models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::write(models.join("block.glb"), block_character::block_character()).unwrap();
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

#[test]
fn each_part_of_the_scene_does_its_move() {
    let states = play();
    let first = &states[0];
    let last = states.last().unwrap();
    for state in &states {
        assert!(state.duplicates.is_empty(), "{:?}", state.duplicates);
    }
    let standing = head(first, "Blend back").y;
    assert!(head(last, "Limp fall").y < 0.6, "the limp figure stands");
    assert!(
        head(last, "Powered hit").y > standing - 0.1,
        "the hit makes the figure fall"
    );
    assert!(
        head(last, "From the spine").y < standing - 0.05,
        "the upper body stands"
    );
    assert!(
        (head(last, "Blend back").y - standing).abs() < 0.05,
        "no blend back to the walk"
    );
    let legs = |figure: &str, state: &GameState| {
        position(state, &format!("{figure}/Body/Block/Hips/LegLeft"))
            - position(state, &format!("{figure}/Body/Block/Hips"))
    };
    assert!(
        legs("From the spine", last).distance(legs("Blend back", last)) < 1e-4,
        "the legs of a start from the spine leave the walk"
    );
    let below_drone = |state: &GameState, drone: &str, panel: &str| {
        position(state, drone).y - position(state, panel).y
    };
    let held = &states[11];
    assert!(below_drone(held, "Drone", "Panel") < 0.6);
    assert!(below_drone(last, "Drone", "Panel") > 1.5);
    assert!(below_drone(held, "Drone 2D", "Panel 2D") < 0.6);
    assert!(below_drone(last, "Drone 2D", "Panel 2D") > 1.5);
}

#[test]
fn the_desktop_gives_the_committed_recording_of_the_browser_test() {
    let path = fixture().join("recording.jsonl");
    let played = play();
    if std::env::var_os("PHI_RECORD_RAGDOLLS").is_some() {
        let lines: Vec<String> = played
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
        played, committed,
        "Run with PHI_RECORD_RAGDOLLS=1 to write the recording again."
    );
}
