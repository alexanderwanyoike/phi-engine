//! A start from a bone makes only the parts from it down limp. The other bones stay on the clip.

mod support;

use phi_core::{App, Vec3};
use phi_scene::{BlendBack, Body, BodyKind, ClipPose};
use support::figure_scene::{ball, floor, hero};
use support::probes::{probes, relative, Snapshot};
use support::ragdoll_app::{app, named, start, start_from, stop, Action, Script, DT};

const START: u32 = 20;
const STOP: u32 = START + 40;
const BLEND_STEPS: u32 = 20;
const STEPS: u32 = STOP + BLEND_STEPS + 5;
const WALK: Vec3 = Vec3::new(0.0, 0.0, 1.5);
/// The bones that the start from Chest leaves on the clip.
const ANIMATED: [&str; 3] = ["Hips", "Spine", "Leg"];

/// The hero walks, and `fixed` runs in `onFixedUpdate()` of its step.
fn run(fixed: Vec<(u32, Action)>, steps: u32) -> App {
    let mut script = Script::walking(WALK);
    for (step, action) in fixed {
        script.fixed.entry(step).or_default().push(action);
    }
    let entities = vec![floor(), hero([0.0, 1.01, 0.0], 1.0, ball())];
    let mut app = app(entities, script, "Walk", 0.0);
    app.step_frames(steps, DT);
    app
}

fn after(app: &App, step: u32) -> &Snapshot {
    &probes(app).after_step[step as usize - 1]
}

/// Each bone in `bones` has the bits of a run with no ragdoll in each step.
fn assert_on_the_clip(app: &App, bones: &[&str], steps: u32) {
    let plain = run(Vec::new(), steps);
    for step in 1..=steps {
        for bone in bones {
            assert_eq!(
                after(app, step).bones[*bone].local,
                after(&plain, step).bones[*bone].local,
                "step {step}: {bone}"
            );
        }
    }
}

fn kind(app: &App, bone: &str) -> Option<BodyKind> {
    let entity = named(&app.world, bone);
    app.world
        .get_component::<Body>(entity)
        .map(|body| body.kind)
}

#[test]
fn a_start_from_a_bone_keeps_the_other_bones_on_the_clip_bit_for_bit() {
    let app = run(vec![(START, start_from("Chest"))], STOP);
    assert_on_the_clip(&app, &ANIMATED, STOP);
    for bone in ["Hips", "Leg"] {
        assert_eq!(kind(&app, bone), Some(BodyKind::Kinematic), "{bone}");
    }
    for bone in ["Chest", "Arm"] {
        assert_eq!(kind(&app, bone), Some(BodyKind::Dynamic), "{bone}");
    }
    // The chest stands on the hips that walk on, and the limp arm no longer follows the clip.
    let plain = run(Vec::new(), STOP);
    let (limp, clip) = (
        after(&app, STOP).bones["Arm"],
        after(&plain, STOP).bones["Arm"],
    );
    let turn = limp.world.rotation.angle_between(clip.world.rotation);
    assert!(turn > 0.1, "the arm stays {turn} rad from its clip");
    // The joint to the kinematic hips holds the chest at its place on them.
    let (_, joined) = relative(after(&app, STOP), "Chest", "Hips");
    let (_, rest) = relative(after(&plain, STOP), "Chest", "Hips");
    assert!(
        joined.distance(rest) < 0.01,
        "the chest is at {joined} on the hips, not {rest}"
    );
}

#[test]
fn a_stop_after_a_start_from_a_bone_blends_only_the_started_parts() {
    let blend = BLEND_STEPS as f32 * DT;
    let app = run(
        vec![(START, start_from("Chest")), (STOP, stop(blend))],
        STEPS,
    );
    assert_on_the_clip(&app, &ANIMATED, STEPS);
    let plain = run(Vec::new(), STEPS);
    for bone in ["Chest", "Arm"] {
        let (blended, clip) = (
            after(&app, STEPS).bones[bone],
            after(&plain, STEPS).bones[bone],
        );
        assert_eq!(blended.local, clip.local, "{bone}");
        let entity = named(&app.world, bone);
        assert!(
            app.world.get_component::<ClipPose>(entity).is_none(),
            "{bone}"
        );
        assert_eq!(kind(&app, bone), Some(BodyKind::Kinematic), "{bone}");
    }
}

#[test]
fn a_second_start_from_a_bone_further_up_keeps_the_limp_parts_moving() {
    let second = START + 20;
    let app = run(
        vec![(START, start_from("Arm")), (second, start_from("Chest"))],
        second + 5,
    );
    assert_on_the_clip(&app, &ANIMATED, second + 5);
    assert_eq!(kind(&app, "Chest"), Some(BodyKind::Dynamic));
    // The limp arm goes on with its speed. Gravity changes it by g * dt in a step.
    let (before, now) = (after(&app, second - 1), after(&app, second));
    let change = now.linear["Arm"].distance(before.linear["Arm"]);
    assert!(change < 0.5, "the arm changes its speed by {change} m/s");
}

#[test]
fn the_first_started_part_blends_from_the_pose_of_physics_in_the_part_above() {
    // A blend of two steps is half way after its first step.
    let app = run(
        vec![(START, start_from("Chest")), (STOP, stop(2.0 * DT))],
        STOP,
    );
    let plain = run(Vec::new(), STOP);
    let (kept_turn, kept_place) = relative(after(&app, STOP - 1), "Chest", "Hips");
    let (clip_turn, clip_place) = relative(after(&plain, STOP), "Chest", "Hips");
    let (turn, place) = relative(after(&app, STOP), "Chest", "Hips");
    let half_place = kept_place.lerp(clip_place, 0.5);
    assert!(
        place.distance(half_place) < 1e-4,
        "Chest is at {place}, not {half_place}"
    );
    let angle = turn.angle_between(kept_turn.slerp(clip_turn, 0.5));
    assert!(angle < 1e-3, "Chest is {angle} rad from the half turn");
    let hips = named(&app.world, "Hips");
    assert!(app.world.get_component::<ClipPose>(hips).is_none());
    assert!(app.world.get_component::<BlendBack>(hips).is_none());
}

#[test]
fn a_start_from_a_bone_in_a_blend_makes_its_parts_limp_while_the_others_blend_on() {
    let blend = BLEND_STEPS as f32 * DT;
    let (restart, second_stop) = (STOP + 5, STOP + 25);
    let end = second_stop + BLEND_STEPS + 2;
    let actions = || {
        vec![
            (START, start()),
            (STOP, stop(blend)),
            (restart, start_from("Chest")),
            (second_stop, stop(blend)),
        ]
    };
    let limp = run(actions(), restart + 10);
    for bone in ["Chest", "Arm"] {
        assert_eq!(kind(&limp, bone), Some(BodyKind::Dynamic), "{bone}");
    }
    for bone in ["Hips", "Leg"] {
        let entity = named(&limp.world, bone);
        assert!(
            limp.world.get_component::<BlendBack>(entity).is_some(),
            "{bone}"
        );
    }

    let app = run(actions(), end);
    let plain = run(Vec::new(), end);
    // The blend of the hips and the leg ends `BLEND_STEPS` steps after the first stop.
    for step in STOP + BLEND_STEPS + 1..=end {
        for bone in ANIMATED {
            assert_eq!(
                after(&app, step).bones[bone].local,
                after(&plain, step).bones[bone].local,
                "step {step}: {bone}"
            );
        }
    }
    // The first step of the second blend starts at the pose of physics in the moving hips.
    let (kept_turn, kept_place) = relative(after(&app, second_stop - 1), "Chest", "Hips");
    let (clip_turn, clip_place) = relative(after(&plain, second_stop), "Chest", "Hips");
    let (turn, place) = relative(after(&app, second_stop), "Chest", "Hips");
    let weight = 1.0 / BLEND_STEPS as f32;
    let first = kept_place.lerp(clip_place, weight);
    assert!(
        place.distance(first) < 1e-4,
        "Chest is at {place}, not {first}"
    );
    let angle = turn.angle_between(kept_turn.slerp(clip_turn, weight));
    assert!(
        angle < 1e-3,
        "Chest is {angle} rad from the first blend step"
    );
    let lying = after(&app, second_stop - 1);
    let way = ["Chest", "Arm"]
        .iter()
        .map(|bone| {
            let clip = after(&plain, end).bones[*bone].world.position;
            lying.bones[*bone].world.position.distance(clip)
        })
        .fold(0.0, f32::max);
    let limit = 2.0 * way / BLEND_STEPS as f32 + 0.03;
    for step in second_stop..=end {
        let (before, now) = (after(&app, step - 1), after(&app, step));
        for bone in ["Chest", "Arm"] {
            let moved = before.bones[bone]
                .world
                .position
                .distance(now.bones[bone].world.position);
            assert!(moved < limit, "step {step}: {bone} moves {moved} m");
        }
    }
    for bone in ["Chest", "Arm"] {
        assert_eq!(
            after(&app, end).bones[bone].local,
            after(&plain, end).bones[bone].local,
            "{bone}"
        );
    }
}
