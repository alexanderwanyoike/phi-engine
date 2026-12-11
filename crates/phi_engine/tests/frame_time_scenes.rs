//! The frame time bench compares dev with each change, so each of its scenes must run without a
//! script error and give the same result on each run.

#[path = "../benches/frame_time/scenes.rs"]
mod scenes;

use phi_engine::script::ScriptRuntime;
use phi_engine::ReplayInput;

use scenes::{scenes, transform_checksum};

const FRAMES: usize = 30;

fn run(app: fn() -> phi_engine::core::App) -> (u64, usize) {
    let mut app = app();
    let controls = ReplayInput::default();
    for _ in 0..FRAMES {
        controls
            .step_fixed(&mut app)
            .expect("the bench assets finish loading");
    }
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    (transform_checksum(&app.world), app.world.entities().len())
}

#[test]
fn the_bench_has_the_example_games_and_a_stress_scene() {
    let names: Vec<_> = scenes().iter().map(|scene| scene.name).collect();
    assert_eq!(
        names,
        [
            "neon_survivors",
            "crystal_runner_3d",
            "lampwarden",
            "stress_1000"
        ]
    );
}

#[test]
fn each_bench_scene_runs_and_gives_the_same_checksum_on_each_run() {
    for scene in scenes() {
        let (first, entities) = run(scene.app);
        let (second, _) = run(scene.app);
        assert_ne!(first, 0, "{} has no transform checksum", scene.name);
        assert_eq!(first, second, "{} is not deterministic", scene.name);
        assert!(entities > 0, "{} has no entities", scene.name);
    }
}

#[test]
fn the_stress_scene_has_1000_entities_and_few_scripts() {
    let scene = scenes()
        .into_iter()
        .find(|scene| scene.name == "stress_1000")
        .expect("the stress scene");
    let app = (scene.app)();
    let scripted = app
        .world
        .query::<phi_engine::scene::ScriptComponents>()
        .len();
    assert!(app.world.entities().len() >= 1000);
    assert!(
        scripted > 0 && scripted <= 50,
        "{scripted} scripted entities"
    );
}
