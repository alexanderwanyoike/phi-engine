use phi_core::{Quat, Transform3D, Vec3};
use phi_scene::{PhysicsInterpolationEnabled, PlayAnimationArgs, StopAnimationArgs};

use super::rig::Rig;
use crate::support::assert_position;

const STEP: f32 = 1.0 / 60.0;

fn walking() -> Rig {
    let mut rig = Rig::new();
    rig.play(rig.args("Walk")).unwrap();
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    rig.write();
    rig
}

fn aim(rig: &mut Rig, crossfade: f32) {
    rig.play(PlayAnimationArgs {
        crossfade,
        ..rig.on_layer("Aim", "upperBody")
    })
    .unwrap();
}

fn stop(rig: &mut Rig, crossfade: f32) {
    rig.stop(StopAnimationArgs {
        id: rig.root.to_u64(),
        layer: "upperBody".to_owned(),
        crossfade,
    })
    .unwrap();
}

/// The Walk arm is (2, 0, 0) and the Aim arm is (1, 2, 0).
fn arm_at(aim_weight: f32) -> Vec3 {
    Vec3::new(2.0, 0.0, 0.0).lerp(Vec3::new(1.0, 2.0, 0.0), aim_weight)
}

#[test]
fn the_first_clip_of_a_layer_fades_in_over_the_pose_below() {
    let mut rig = walking();
    aim(&mut rig, 0.2);
    rig.write();
    assert_position(rig.pose("Arm").position, arm_at(0.0));
    for step in 1..=12 {
        rig.app.tick(STEP);
        assert_position(rig.pose("Arm").position, arm_at(step as f32 / 12.0));
    }
}

#[test]
fn a_stop_fades_the_layer_out_to_the_exact_base_pose() {
    let mut walk = walking();
    let mut rig = walking();
    aim(&mut rig, 0.0);
    stop(&mut rig, 0.2);
    assert!(rig.state().layers[0].clip.is_none());
    for step in 1..=12 {
        rig.app.tick(STEP);
        walk.app.tick(STEP);
        assert_position(rig.pose("Arm").position, arm_at(1.0 - step as f32 / 12.0));
    }
    assert_eq!(rig.pose("Arm"), walk.pose("Arm"));
    assert_eq!(rig.pose("Spine"), walk.pose("Spine"));
}

#[test]
fn a_stop_with_no_crossfade_removes_the_clip_at_once() {
    let mut walk = walking();
    let mut rig = walking();
    aim(&mut rig, 0.0);
    stop(&mut rig, 0.0);
    rig.write();
    walk.write();
    assert_eq!(rig.pose("Arm"), walk.pose("Arm"));
}

#[test]
fn a_stop_during_a_fade_in_starts_from_the_current_weight() {
    let mut rig = walking();
    aim(&mut rig, 0.2);
    rig.app.step_frames(6, STEP);
    assert_position(rig.pose("Arm").position, arm_at(0.5));
    stop(&mut rig, 0.2);
    rig.write();
    assert_position(rig.pose("Arm").position, arm_at(0.5));
    rig.app.step_frames(3, STEP);
    assert_position(rig.pose("Arm").position, arm_at(0.25));
}

#[test]
fn a_play_during_a_fade_out_starts_from_the_current_weight() {
    let mut rig = walking();
    aim(&mut rig, 0.0);
    stop(&mut rig, 0.2);
    rig.app.step_frames(6, STEP);
    assert_position(rig.pose("Arm").position, arm_at(0.5));
    aim(&mut rig, 0.2);
    rig.write();
    assert_position(rig.pose("Arm").position, arm_at(0.5));
    rig.app.step_frames(3, STEP);
    assert_position(rig.pose("Arm").position, arm_at(0.75));
}

#[test]
fn the_base_first_clip_still_starts_at_full_weight() {
    let mut rig = Rig::new();
    rig.play(PlayAnimationArgs {
        crossfade: 0.2,
        ..rig.args("Walk")
    })
    .unwrap();
    rig.write();
    assert_position(rig.pose("Arm").position, arm_at(0.0));
}

#[test]
fn frame_times_of_1_30_1_60_and_1_144_give_the_same_simulation_poses() {
    let mut poses = Vec::new();
    for (frames, dt) in [(15, 1.0 / 30.0), (30, 1.0 / 60.0), (72, 1.0 / 144.0)] {
        let mut rig = walking();
        aim(&mut rig, 0.3);
        rig.app.step_frames(frames, dt);
        // Half a second in, the one-second fade out is in its middle.
        stop(&mut rig, 1.0);
        rig.app.step_frames(frames, dt);
        poses.push(rig.pose("Arm"));
    }
    assert_position(poses[0].position, arm_at(0.5));
    assert_eq!(poses[0], poses[1]);
    assert_eq!(poses[1], poses[2]);
}

#[test]
fn the_shown_pose_mixes_the_fade_between_two_fixed_steps() {
    let mut rig = walking();
    rig.app
        .world
        .insert_resource(PhysicsInterpolationEnabled(true));
    aim(&mut rig, 0.2);
    rig.app.step_frames(6, STEP);
    rig.app.tick(STEP / 2.0);
    // The simulation pose is at step 6 of 12. The shown pose is half way from step 5 to step 6.
    assert_position(rig.pose("Arm").position, arm_at(0.5));
    assert_position(rig.shown("Arm"), arm_at(5.5 / 12.0));
}

#[test]
fn the_shown_pose_mixes_the_layer_weight_between_two_fixed_steps() {
    let mut rig = walking();
    rig.app
        .world
        .insert_resource(PhysicsInterpolationEnabled(true));
    rig.set_layer(rig.layer("upperBody", &["Spine"], Some(0.0)))
        .unwrap();
    aim(&mut rig, 0.0);
    rig.app.tick(STEP);
    rig.set_layer(rig.layer("upperBody", &["Spine"], Some(1.0)))
        .unwrap();
    rig.app.tick(STEP);
    rig.app.tick(STEP / 2.0);
    assert_position(rig.pose("Arm").position, arm_at(1.0));
    assert_position(rig.shown("Arm"), arm_at(0.5));
}

#[test]
fn a_stop_on_an_unknown_layer_names_the_layers() {
    let mut rig = walking();
    let error = rig
        .stop(StopAnimationArgs {
            id: rig.root.to_u64(),
            layer: "uperBody".to_owned(),
            crossfade: 0.0,
        })
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "The Animator has no layer uperBody. It has upperBody."
    );
}

#[test]
fn a_stop_needs_a_crossfade_of_zero_or_more() {
    let mut rig = walking();
    aim(&mut rig, 0.0);
    for crossfade in [-0.1, f32::NAN] {
        let error = rig
            .stop(StopAnimationArgs {
                id: rig.root.to_u64(),
                layer: "upperBody".to_owned(),
                crossfade,
            })
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("Animator.stop needs a crossfade of 0 seconds or more for the layer upperBody, such as 0.15. It got {crossfade}.")
        );
        assert_eq!(rig.state().layers[0].clip.as_deref(), Some("Aim"));
    }
}

#[test]
fn another_clip_during_a_fade_out_shares_the_weight_with_nothing() {
    let mut rig = walking();
    aim(&mut rig, 0.0);
    stop(&mut rig, 0.2);
    rig.app.step_frames(6, STEP);
    rig.play(PlayAnimationArgs {
        crossfade: 0.2,
        ..rig.on_layer("Bend", "upperBody")
    })
    .unwrap();
    rig.write();
    // Nothing takes 0.5, Aim 0.25 and Bend 0.25. Bend has no arm position track.
    let arm = rig.pose("Arm");
    assert_position(arm.position, arm_at(0.25));
    assert!(!arm.rotation.abs_diff_eq(Quat::IDENTITY, 0.01));
}

#[test]
fn a_stop_on_an_empty_layer_changes_nothing() {
    let mut walk = walking();
    let mut rig = walking();
    let before = rig.state();
    stop(&mut rig, 0.2);
    assert_eq!(rig.state(), before);
    rig.app.tick(STEP);
    walk.app.tick(STEP);
    assert_eq!(rig.pose("Arm"), walk.pose("Arm"));
}

#[test]
fn a_second_stop_during_a_fade_out_keeps_the_fade() {
    let mut rig = walking();
    aim(&mut rig, 0.0);
    stop(&mut rig, 0.2);
    rig.app.step_frames(6, STEP);
    stop(&mut rig, 0.2);
    rig.write();
    assert_position(rig.pose("Arm").position, arm_at(0.5));
    rig.app.step_frames(3, STEP);
    assert_position(rig.pose("Arm").position, arm_at(0.25));
}

#[test]
fn a_stop_with_no_crossfade_during_a_fade_out_removes_the_clip_at_once() {
    let mut walk = walking();
    let mut rig = walking();
    aim(&mut rig, 0.0);
    stop(&mut rig, 0.2);
    rig.app.step_frames(6, STEP);
    stop(&mut rig, 0.0);
    rig.write();
    walk.write();
    assert_eq!(rig.pose("Arm"), walk.pose("Arm"));
}

#[test]
fn the_shown_pose_has_no_clip_of_the_layer_after_the_fade_out() {
    let mut rig = walking();
    rig.app
        .world
        .insert_resource(PhysicsInterpolationEnabled(true));
    aim(&mut rig, 0.0);
    stop(&mut rig, 0.2);
    rig.app.step_frames(13, STEP);
    rig.app.tick(STEP / 2.0);
    assert_position(rig.shown("Arm"), arm_at(0.0));
}

#[test]
fn the_shown_pose_returns_to_rest_after_a_fade_out_with_no_base_clip() {
    let mut rig = Rig::new();
    rig.app
        .world
        .insert_resource(PhysicsInterpolationEnabled(true));
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    aim(&mut rig, 0.0);
    stop(&mut rig, 0.2);
    rig.app.step_frames(13, STEP);
    rig.app.tick(STEP / 2.0);
    assert_position(rig.shown("Arm"), Vec3::X);
}

#[test]
fn a_stop_with_no_crossfade_and_no_base_clip_puts_the_bones_back_at_rest() {
    let mut rig = Rig::new();
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    aim(&mut rig, 0.0);
    rig.write();
    assert_position(rig.pose("Arm").position, Vec3::new(1.0, 2.0, 0.0));
    stop(&mut rig, 0.0);
    rig.write();
    assert_position(rig.pose("Arm").position, Vec3::X);
}

#[test]
fn the_last_fade_out_step_with_no_base_clip_puts_the_bones_back_at_rest() {
    let mut rig = Rig::new();
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    aim(&mut rig, 0.0);
    stop(&mut rig, 0.2);
    rig.app.step_frames(12, STEP);
    assert_eq!(rig.pose("Arm"), Transform3D::from_xyz(1.0, 0.0, 0.0));
    rig.app.step_frames(1, STEP);
    assert_eq!(rig.pose("Arm"), Transform3D::from_xyz(1.0, 0.0, 0.0));
}

#[test]
fn a_weight_of_zero_with_no_base_clip_puts_the_bones_back_at_rest() {
    let mut rig = Rig::new();
    rig.app
        .world
        .insert_resource(PhysicsInterpolationEnabled(true));
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    aim(&mut rig, 0.0);
    rig.app.tick(STEP);
    rig.set_layer(rig.layer("upperBody", &["Spine"], Some(0.0)))
        .unwrap();
    rig.app.tick(STEP);
    assert_position(rig.pose("Arm").position, Vec3::X);
    rig.app.tick(STEP);
    rig.app.tick(STEP / 2.0);
    assert_position(rig.pose("Arm").position, Vec3::X);
    assert_position(rig.shown("Arm"), Vec3::X);
}

#[test]
fn the_shown_pose_is_at_rest_between_a_zero_stop_and_the_next_step_with_no_base_clip() {
    let mut rig = Rig::new();
    rig.app
        .world
        .insert_resource(PhysicsInterpolationEnabled(true));
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    aim(&mut rig, 0.0);
    rig.app.tick(STEP);
    stop(&mut rig, 0.0);
    rig.app.tick(STEP / 2.0);
    assert_position(rig.shown("Arm"), Vec3::X);
}
