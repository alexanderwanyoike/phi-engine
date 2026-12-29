//! A teleport of the character and a start in one phase work in both orders: the parts start at
//! the new place with no speed.

mod support;

use phi_core::{App, Transform3D, Vec3, World};
use phi_scene::InterpolatedPose3D;
use serde_json::json;
use support::figure_scene::{ball, floor, hero, offset, PARTS};
use support::probes::probes;
use support::ragdoll_app::{app, command, named, start, start_ragdoll, Action, Script, DT};

const START: u32 = 20;
const STEPS: u32 = START + 10;
const JUMP: f32 = 5.0;

/// Moves the character by `JUMP` to the side and resets its interpolation, as a respawn does.
fn teleport(world: &mut World) {
    move_hero(world);
    reset_hero(world);
}

fn move_hero(world: &mut World) {
    let hero = named(world, "Hero");
    let mut transform = *world.get_component::<Transform3D>(hero).unwrap();
    transform.position.x += JUMP;
    world.insert_component(hero, transform);
}

fn reset_hero(world: &mut World) {
    let id = named(world, "Hero").to_u64();
    command(
        world,
        json!({ "type": "reset_physics_interpolation", "id": id }),
    );
}

const WALK: Vec3 = Vec3::new(0.0, 0.0, 2.0);

fn walking() -> Script {
    Script::walking(WALK)
}

fn in_script(teleport_first: bool) -> App {
    let mut script = walking();
    let jump: Action = Box::new(teleport);
    let actions = if teleport_first {
        vec![jump, start()]
    } else {
        vec![start(), jump]
    };
    script.fixed.insert(START, actions);
    let mut app = app(
        vec![floor(), hero([0.0, 1.01, 0.0], 1.0, ball())],
        script,
        "Walk",
        0.0,
    );
    app.step_frames(STEPS, DT);
    app
}

fn before_frame(teleport_first: bool) -> App {
    let mut app = app(
        vec![floor(), hero([0.0, 1.01, 0.0], 1.0, ball())],
        walking(),
        "Walk",
        0.0,
    );
    app.step_frames(START - 1, DT);
    if teleport_first {
        teleport(&mut app.world);
        start_ragdoll(&mut app.world);
    } else {
        start_ragdoll(&mut app.world);
        teleport(&mut app.world);
    }
    app.step_frames(STEPS - START + 1, DT);
    app
}

/// The parts start at the new place and have only the speed of one step of gravity.
fn assert_jump(app: &App) {
    let probes = probes(app);
    let index = START as usize - 1;
    let (before, after) = (&probes.after_clip[index - 1], &probes.after_step[index]);
    for part in PARTS {
        let old = before.bones[part].world;
        let new = after.bones[part].world;
        let moved = (new.position + new.rotation * offset(part))
            - (old.position + old.rotation * offset(part));
        // The character walks one step in the frame of the teleport. A part starts with no
        // speed, and Rapier adds gravity in each of its substeps, so the part falls by more than
        // half of `g dt²` and by less than all of it.
        let fall = -moved.y / (9.81 * DT * DT);
        assert!(
            (moved.x - JUMP).abs() < 1e-3
                && (moved.z - WALK.z * DT).abs() < 1e-3
                && fall > 0.5
                && fall < 1.0,
            "{part} moved {moved}"
        );
        let speed = after.linear[part];
        assert!(
            speed.distance(Vec3::new(0.0, -9.81 * DT, 0.0)) < 1e-3,
            "{part}: {speed}"
        );
    }
}

fn assert_same_steps(first: &App, second: &App) {
    let (first, second) = (probes(first), probes(second));
    for (index, (first, second)) in first.after_step.iter().zip(&second.after_step).enumerate() {
        assert_eq!(first.bones, second.bones, "step {}", index + 1);
    }
}

#[test]
fn a_teleport_and_a_start_in_one_script_phase_work_in_both_orders() {
    let (first, second) = (in_script(true), in_script(false));
    assert_jump(&first);
    assert_same_steps(&first, &second);
}

#[test]
fn a_teleport_and_a_start_before_a_frame_work_in_both_orders() {
    let (first, second) = (before_frame(true), before_frame(false));
    assert_jump(&first);
    assert_same_steps(&first, &second);
}

/// Starts the ragdoll, and teleports the character 5 steps later if `jump`. Runs `steps` steps.
fn limp_then(jump: bool, steps: u32) -> App {
    let mut script = walking();
    script.fixed.insert(START, vec![start()]);
    if jump {
        let later: Action = Box::new(teleport);
        script.fixed.insert(START + 5, vec![later]);
    }
    let mut app = app(
        vec![floor(), hero([0.0, 1.01, 0.0], 1.0, ball())],
        script,
        "Walk",
        0.0,
    );
    app.step_frames(steps, DT);
    app
}

#[test]
fn a_teleport_of_the_character_after_the_start_leaves_the_limp_rig_where_it_falls() {
    let (jumped, stayed) = (limp_then(true, STEPS), limp_then(false, STEPS));
    let hero = named(&jumped.world, "Hero");
    let x = jumped
        .world
        .get_component::<Transform3D>(hero)
        .unwrap()
        .position
        .x;
    assert!((x - JUMP).abs() < 1e-4, "the character jumps to {x}");
    let (jumped, stayed) = (probes(&jumped), probes(&stayed));
    for index in START as usize..STEPS as usize {
        let (jumped, stayed) = (&jumped.after_step[index], &stayed.after_step[index]);
        assert_eq!(jumped.centres, stayed.centres, "step {}", index + 1);
        assert_eq!(jumped.linear, stayed.linear, "step {}", index + 1);
    }
}

/// The limbs keep their pose history, because their parents stay with the hips.
fn assert_smooth_picture(app: &App) {
    for part in PARTS {
        let history = app
            .world
            .get_component::<InterpolatedPose3D>(named(&app.world, part))
            .copied()
            .unwrap();
        let jump = history.current_position - history.previous_position;
        assert!(jump.length() < 0.1, "{part} jumps {jump} in the picture");
        // Only the hips have a parent that goes with the character.
        if part != "Hips" {
            let swing = history
                .current_rotation
                .angle_between(history.previous_rotation);
            assert!(swing > 1e-4, "the history of {part} starts again");
        }
    }
}

#[test]
fn the_picture_of_a_limp_rig_does_not_jump_with_a_teleport_of_the_character() {
    assert_smooth_picture(&limp_then(true, START + 5));
}

/// A script can move the character in `onUpdate()` and reset it in the next `onFixedUpdate()`,
/// so the physics prepare syncs the move before the reset. The character does not walk.
#[test]
fn the_picture_of_a_limp_rig_does_not_jump_with_a_reset_after_the_move() {
    let mut script = Script::default();
    script.fixed.insert(START, vec![start()]);
    script.update.insert(START + 4, vec![Box::new(move_hero)]);
    script.fixed.insert(START + 5, vec![Box::new(reset_hero)]);
    let mut app = app(
        vec![floor(), hero([0.0, 1.01, 0.0], 1.0, ball())],
        script,
        "Walk",
        0.0,
    );
    app.step_frames(START + 5, DT);
    assert_smooth_picture(&app);
}
