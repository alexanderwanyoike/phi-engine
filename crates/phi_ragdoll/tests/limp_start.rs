//! A limp ragdoll starts with the pose of the clip, and its first step moves each part only by the
//! velocity of the clip and by gravity.

mod support;

use phi_core::{App, Quat, Transform3D, Vec3};
use serde_json::Value;
use support::figure_scene::{ball, floor, hero, hinge, model, PARTS};
use support::probes::probes;
use support::ragdoll_app::{app, named, start, start_ragdoll, Script, DT};

/// The step of the start, in the key span from 0.25 to 0.5 seconds of the clip.
const START: u32 = 20;
/// The joints share a part of the momentum of the limbs, and the rotation of the clip in one step
/// is no straight line. Both move a centre of mass of a model at scale 1 by much less than this.
const TOLERANCE: f32 = 3e-4;
/// A turn in `onUpdate()` gives no velocity, so the limbs keep the direction of their swing from
/// before the turn, and their joints turn it in the first step. This moves a part by up to a few
/// millimetres. A start at the pose from before the turn would be 0.2 m away, and a second move
/// of the character 33 mm.
const TURN_TOLERANCE: f32 = 1e-2;
/// Rapier adds gravity in each of its substeps, so a step falls by more than half of `g dt²` and
/// by less than all of it.
const FALL: [f32; 2] = [0.5 * 9.81 * DT * DT, 9.81 * DT * DT];
const WALK: Vec3 = Vec3::new(0.0, 0.0, 2.0);

#[derive(Clone, Copy, PartialEq)]
enum Start {
    /// In the script phase of the fixed step, as `onFixedUpdate()` gives it.
    InScript,
    /// Before the frame, as RPC and `onUpdate()` give it.
    BeforeFrame,
}

fn run(
    entities: &dyn Fn() -> Vec<Value>,
    script: &dyn Fn() -> Script,
    start_at: Option<Start>,
) -> App {
    let mut script = script();
    if start_at == Some(Start::InScript) {
        script.fixed.entry(START).or_default().push(start());
    }
    let mut app = app(entities(), script, "Walk", 0.0);
    app.step_frames(START - 1, DT);
    if start_at == Some(Start::BeforeFrame) {
        start_ragdoll(&mut app.world);
    }
    app.step_frames(1, DT);
    app
}

fn walking() -> Script {
    Script::walking(WALK)
}

/// Walks, and turns by 30 degrees in `onUpdate()` after the step before the start.
fn turning() -> Script {
    let mut script = walking();
    let turn: support::ragdoll_app::Action = Box::new(|world| {
        let hero = named(world, "Hero");
        let mut transform = *world.get_component::<Transform3D>(hero).unwrap();
        transform.rotation = Quat::from_rotation_y(30_f32.to_radians()) * transform.rotation;
        world.insert_component(hero, transform);
    });
    script.update.insert(START - 1, vec![turn]);
    script
}

fn bits(transform: &Transform3D) -> Vec<u32> {
    let [position, scale] = [transform.position, transform.scale].map(|axes| axes.to_array());
    position
        .iter()
        .chain(&transform.rotation.to_array())
        .chain(&scale)
        .map(|value| value.to_bits())
        .collect()
}

/// Checks that `found` is `expected` lower by the fall of one step of gravity.
fn assert_fall(found: Vec3, expected: Vec3, part: &str, tolerance: f32) {
    let error = found - expected;
    let side = Vec3::new(error.x, 0.0, error.z).length();
    assert!(side < tolerance, "{part}: {found} and not {expected}");
    assert!(
        -error.y > FALL[0] - tolerance && -error.y < FALL[1] + tolerance,
        "{part}: {found} falls {} below {expected}",
        -error.y
    );
}

/// The bones at the start have the bits of the run with no start.
fn assert_start_bits(plain: &App, limp: &App) {
    let index = START as usize - 1;
    let (plain, limp) = (
        &probes(plain).after_script[index],
        &probes(limp).after_script[index],
    );
    for (bone, pose) in &plain.bones {
        let found = limp.bones[bone];
        assert_eq!(bits(&found.local), bits(&pose.local), "{bone}");
        assert_eq!(bits(&found.world), bits(&pose.world), "{bone}");
    }
}

/// The first dynamic step moves the centre of mass of each part from its physics pose at the
/// start by its velocity of the last step and by gravity.
fn assert_velocity_and_gravity(limp: &App, tolerance: f32) {
    let index = START as usize - 1;
    let (before, after) = (
        &probes(limp).after_script[index],
        &probes(limp).after_step[index],
    );
    for part in PARTS {
        let expected = before.centres[part] + before.linear[part] * DT;
        assert_fall(after.centres[part], expected, part, tolerance);
    }
}

/// A part does not get the move of the character two times: after the step it is where the clip
/// puts it, and lower by the fall of one step.
fn assert_one_move(plain: &App, limp: &App, tolerance: f32) {
    let index = START as usize - 1;
    let (plain, limp) = (
        &probes(plain).after_step[index],
        &probes(limp).after_step[index],
    );
    for part in PARTS {
        assert_fall(limp.centres[part], plain.centres[part], part, tolerance);
    }
}

fn assert_case(
    entities: &dyn Fn() -> Vec<Value>,
    script: &dyn Fn() -> Script,
    start_at: Start,
    tolerance: f32,
) {
    let plain = run(entities, script, None);
    let limp = run(entities, script, Some(start_at));
    assert_start_bits(&plain, &limp);
    assert_velocity_and_gravity(&limp, tolerance);
    assert_one_move(&plain, &limp, tolerance);
}

#[test]
fn a_model_starts_with_the_pose_and_the_velocity_of_its_clip() {
    for joint in [ball, hinge] {
        let entities = || vec![model([0.0; 3], 1.0, joint())];
        assert_case(&entities, &Script::default, Start::InScript, TOLERANCE);
        assert_case(&entities, &Script::default, Start::BeforeFrame, TOLERANCE);
    }
}

#[test]
fn a_model_on_a_character_that_walks_in_the_step_of_the_start_moves_one_time() {
    let entities = || vec![floor(), hero([0.0, 1.01, 0.0], 1.0, ball())];
    assert_case(&entities, &walking, Start::InScript, TOLERANCE);
    assert_case(&entities, &walking, Start::BeforeFrame, TOLERANCE);
}

#[test]
fn a_model_on_a_character_that_turned_in_on_update_starts_at_the_turned_pose() {
    let entities = || vec![floor(), hero([0.0, 1.01, 0.0], 1.0, hinge())];
    assert_case(&entities, &turning, Start::InScript, TURN_TOLERANCE);
    assert_case(&entities, &turning, Start::BeforeFrame, TURN_TOLERANCE);
}

#[test]
fn a_model_at_scale_two_on_a_walking_character_starts_with_its_clip() {
    let entities = || vec![floor(), hero([0.0, 1.01, 0.0], 2.0, ball())];
    assert_case(&entities, &walking, Start::InScript, 2.0 * TOLERANCE);
    assert_case(&entities, &turning, Start::InScript, 2.0 * TURN_TOLERANCE);
}
