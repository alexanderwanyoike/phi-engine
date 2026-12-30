//! Plays the project of the website guide "Add ragdolls and joints" without a window, so each
//! code part of the page runs in CI.

use std::path::Path;
use std::sync::Once;

use phi_core::{App, Entity, Name, Transform2D, Transform3D, Vec2, Vec3};
use phi_engine::{check_names_file, LoadedProject, NamesFileState};
use phi_input::GamepadBackend;
use phi_scene::{
    apply_scene_command, ragdoll_state, world_transform_3d, Animator, RagdollState, SceneCommand,
};
use phi_script::ScriptRuntime;

#[path = "../../phi_scene/tests/gltf_fixture/block_character.rs"]
mod block_character;

const PROJECT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/guides/ragdolls");
const DT: f32 = 1.0 / 60.0;

/// The model is made in code, as in the browser fixtures. The tests of this file run at the same
/// time, so only the first one writes it. A runner with one process for each test writes it in
/// each process, so each process writes its own file and renames it, and a test that reads it
/// never sees a part of a file.
fn start() -> App {
    static MODEL: Once = Once::new();
    MODEL.call_once(|| {
        let models = Path::new(PROJECT).join("assets/models");
        std::fs::create_dir_all(&models).unwrap();
        let part = models.join(format!("block.glb.{}.part", std::process::id()));
        std::fs::write(&part, block_character::block_character()).unwrap();
        std::fs::rename(&part, models.join("block.glb")).unwrap();
    });
    // The load writes a stale names file again, so the check comes first.
    assert_eq!(
        check_names_file(Path::new(PROJECT)).unwrap().state,
        NamesFileState::Current,
        "Run `phi types {PROJECT}` and commit the file."
    );
    let mut app = LoadedProject::load(PROJECT)
        .unwrap()
        .build_app(true)
        .unwrap();
    // A real gamepad on the test machine must not change the game.
    app.world.remove_resource::<GamepadBackend>();
    app
}

/// Steps until the fixed step `step` has run, counted from the start.
fn step_to(app: &mut App, done: &mut u32, step: u32) {
    app.step_frames(step - *done, DT);
    *done = step;
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
}

fn named(app: &App, name: &str) -> Entity {
    let names = app.world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

fn world_position(app: &App, name: &str) -> Vec3 {
    let transform = world_transform_3d(&app.world, named(app, name)).unwrap().0;
    transform.translation.into()
}

fn rig(app: &App) -> RagdollState {
    ragdoll_state(&app.world, named(app, "Body"))
}

fn clip_speed(app: &App) -> f32 {
    let animator = app.world.get_component::<Animator>(named(app, "Body"));
    animator.unwrap().base.main.as_ref().unwrap().speed
}

#[test]
fn the_enemy_of_the_guide_takes_a_hit_dies_and_comes_back() {
    let mut app = start();
    let mut done = 0;
    step_to(&mut app, &mut done, 29);
    assert_eq!(rig(&app), RagdollState::Off);
    let walked = world_position(&app, "Enemy").z;
    assert!(walked > 0.3, "the enemy walks {walked} m");

    step_to(&mut app, &mut done, 32);
    assert_eq!(rig(&app), RagdollState::Powered, "the first shot");
    step_to(&mut app, &mut done, 50);
    assert!(
        world_position(&app, "Head").y > 1.4,
        "a hit makes the enemy fall"
    );
    step_to(&mut app, &mut done, 85);
    assert_eq!(rig(&app), RagdollState::Off, "the enemy does not recover");

    step_to(&mut app, &mut done, 92);
    assert_eq!(rig(&app), RagdollState::Limp, "the lethal shot");
    assert_eq!(clip_speed(&app), 0.0, "the clip of a dead enemy plays on");
    step_to(&mut app, &mut done, 200);
    assert_eq!(rig(&app), RagdollState::Limp, "a hit after the death");
    step_to(&mut app, &mut done, 230);
    assert!(
        world_position(&app, "Head").y < 0.6,
        "the dead enemy stands"
    );

    step_to(&mut app, &mut done, 245);
    assert_eq!(
        rig(&app),
        RagdollState::Off,
        "the respawn keeps the ragdoll"
    );
    assert_eq!(clip_speed(&app), 1.0);
    let enemy = world_position(&app, "Enemy");
    let head = world_position(&app, "Head");
    assert!(enemy.z < 0.2, "the enemy is not back at the start: {enemy}");
    assert!(
        Vec2::new(head.x - enemy.x, head.z - enemy.z).length() < 0.3,
        "the parts stay behind: the head is at {head}, the enemy at {enemy}"
    );
}

fn push(app: &mut App, command: SceneCommand) {
    apply_scene_command(&mut app.world, command).unwrap();
}

#[test]
fn the_doors_of_the_guide_turn_on_their_hinges_up_to_their_limits() {
    let mut app = start();
    let mut done = 0;
    step_to(&mut app, &mut done, 2);
    let door = named(&app, "Door").to_u64();
    let door_2d = named(&app, "Door 2D").to_u64();
    push(
        &mut app,
        SceneCommand::ApplyImpulse {
            id: door,
            impulse: Vec3::new(0.0, 0.0, 0.3),
            at: Some(Vec3::new(3.9, 1.0, 0.0)),
        },
    );
    push(
        &mut app,
        SceneCommand::ApplyImpulse2D {
            id: door_2d,
            impulse: Vec2::new(0.1, 0.0),
            at: Some(Vec2::new(0.0, 0.1)),
        },
    );
    let mut largest = [0.0_f32; 2];
    for step in 3..=180 {
        step_to(&mut app, &mut done, step);
        let along = app
            .world
            .get_component::<Transform3D>(named(&app, "Door"))
            .unwrap()
            .rotation
            * Vec3::X;
        let turn = (-along.z).atan2(along.x).to_degrees();
        let door_centre = world_position(&app, "Door");
        let hinge = door_centre - along * 0.5;
        assert!(
            (hinge - Vec3::new(3.0, 1.0, 0.0)).length() < 0.05,
            "the hinge of the door moves to {hinge}"
        );
        let turn_2d = app
            .world
            .get_component::<Transform2D>(named(&app, "Door 2D"))
            .unwrap()
            .rotation
            .to_degrees();
        for (largest, (turn, limit)) in largest.iter_mut().zip([(turn, 100.0), (turn_2d, 90.0)]) {
            assert!(turn.abs() < limit + 2.0, "a door turns {turn} degrees");
            *largest = largest.max(turn.abs());
        }
    }
    assert!(
        largest[0] > 98.0,
        "the 3D door stops at {} degrees, before its limit",
        largest[0]
    );
    assert!(
        largest[1] > 30.0,
        "the 2D door turns only {} degrees",
        largest[1]
    );
}
