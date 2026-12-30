//! A powered part holds its clip pose under its weight.

mod support;

use phi_core::{App, Quat};
use phi_scene::world_transform_3d;
use support::figure_scene::{ball, model};
use support::ragdoll_app::{app, hold_clip, named, start_powered, Script, DT};

const START: u32 = 10;
/// Three seconds, so the slowest drive of the test settles.
const STEPS: u32 = START + 180;
/// The time of `Sway` with Spine turned 20 degrees forward, so the weight of Chest and Arm is in
/// front of the joint of Chest.
const BENT: f32 = 0.25;

/// A force-based motor of Rapier is an implicit spring. Its static error has a second term, about
/// 2 * torque * dt / (w * own inertia of the body), which no target removes. The arm below also
/// hangs, so it sags and moves its weight.
const REST_DEGREES: f32 = 2.0;

/// The model in the air with no floor, so only the drives hold its weight.
fn held(strength: Option<f32>) -> App {
    let mut script = Script::default();
    if let Some(strength) = strength {
        script
            .fixed
            .entry(START)
            .or_default()
            .push(start_powered(strength));
    }
    let mut app = app(
        vec![model([0.0, 2.0, 0.0], 1.0, ball())],
        script,
        "Sway",
        BENT,
    );
    hold_clip(&mut app.world, "Sway", BENT);
    app.step_frames(STEPS, DT);
    app
}

/// The world rotation of Chest in the space of Hips, so the lean of the hips does not count.
fn chest_in_hips(app: &App) -> Quat {
    let rotation = |bone: &str| {
        let transform = world_transform_3d(&app.world, named(&app.world, bone))
            .unwrap()
            .0;
        transform.to_scale_rotation_translation().1
    };
    rotation("Hips").inverse() * rotation("Chest")
}

#[test]
fn a_powered_spine_in_a_still_bent_pose_holds_the_clip_under_its_weight() {
    let clip = chest_in_hips(&held(None));
    for strength in [0.25, 1.0] {
        let sag = chest_in_hips(&held(Some(strength)))
            .angle_between(clip)
            .to_degrees();
        assert!(sag < REST_DEGREES, "{strength}: Chest sags {sag} degrees");
    }
}
