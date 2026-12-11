//! The frame time bench compares dev with each change, so each of its scenes must run without a
//! script error and give the same result on each run.

#[path = "../benches/frame_time/scenes.rs"]
mod scenes;

use phi_engine::scene::GlobalTransform3D;
use phi_engine::ReplayInput;

use scenes::{scenes, step, transform_checksum};

const FRAMES: usize = 30;

/// The checksum after the first frame and after the others, and the entity count. The first
/// frame starts the scripts and makes the global transforms, so only the game systems can change
/// the checksum after it.
fn run(app: fn() -> phi_engine::core::App) -> (u64, u64, usize) {
    let mut app = app();
    let controls = ReplayInput::default();
    step(&mut app, &controls);
    let start = transform_checksum(&app.world);
    for _ in 1..FRAMES {
        step(&mut app, &controls);
    }
    let end = transform_checksum(&app.world);
    (start, end, app.world.entities().len())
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
fn each_bench_scene_moves_and_gives_the_same_checksum_on_each_run() {
    for scene in scenes() {
        let (start, first, entities) = run(scene.app);
        let (_, second, _) = run(scene.app);
        assert_ne!(start, first, "nothing moved in {}", scene.name);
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

#[test]
fn the_checksum_shows_a_change_of_a_global_transform() {
    let scene = scenes()
        .into_iter()
        .find(|scene| scene.name == "stress_1000")
        .expect("the stress scene");
    let mut app = (scene.app)();
    step(&mut app, &ReplayInput::default());
    let before = transform_checksum(&app.world);
    let entity = app
        .world
        .entities()
        .into_iter()
        .find(|&entity| {
            app.world
                .get_component::<GlobalTransform3D>(entity)
                .is_some()
        })
        .expect("an entity with a global transform");
    let global = app
        .world
        .get_component_mut::<GlobalTransform3D>(entity)
        .unwrap();
    global.0.translation.x += 1.0;
    assert_ne!(transform_checksum(&app.world), before);
}
