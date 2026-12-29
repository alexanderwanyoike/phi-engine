//! A start from a bone makes only the parts from it down limp. The other bones stay on the clip.

mod support;

use phi_core::{App, Vec3};
use phi_scene::{Body, BodyKind, ClipPose};
use support::figure_scene::{ball, floor, hero};
use support::probes::{probes, Snapshot};
use support::ragdoll_app::{app, named, start_from, stop, Action, Script, DT};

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
