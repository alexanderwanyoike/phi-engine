use phi_core::{Quat, Vec3};
use phi_scene::{PlayAnimationArgs, SetAnimationLayerArgs};

use super::rig::Rig;
use crate::support::assert_position;

fn walk_and_aim(weight: Option<f32>) -> Rig {
    let mut rig = Rig::new();
    rig.play(rig.args("Walk")).unwrap();
    rig.set_layer(rig.layer("upperBody", &["Spine"], weight))
        .unwrap();
    rig.play(rig.on_layer("Aim", "upperBody")).unwrap();
    rig.write();
    rig
}

#[test]
fn the_bones_of_a_layer_follow_its_clip_and_the_other_bones_keep_the_base_bits() {
    let mut walk = Rig::new();
    walk.play(walk.args("Walk")).unwrap();
    walk.write();
    let rig = walk_and_aim(None);

    assert_position(rig.pose("Arm").position, Vec3::new(1.0, 2.0, 0.0));
    assert_eq!(rig.pose("Tip"), walk.pose("Tip"));
    assert_eq!(rig.pose("Root"), walk.pose("Root"));
}

#[test]
fn a_bone_of_the_layer_with_no_track_keeps_the_pose_below() {
    let mut walk = Rig::new();
    walk.play(walk.args("Walk")).unwrap();
    walk.write();
    let rig = walk_and_aim(None);

    assert_position(rig.pose("Spine").position, Vec3::new(0.0, 2.0, 0.0));
    assert_eq!(rig.pose("Spine"), walk.pose("Spine"));
}

#[test]
fn the_layer_weight_mixes_the_layer_clip_with_the_pose_below() {
    for (weight, arm) in [
        (0.0, Vec3::new(2.0, 0.0, 0.0)),
        (0.5, Vec3::new(1.5, 1.0, 0.0)),
        (1.0, Vec3::new(1.0, 2.0, 0.0)),
    ] {
        let rig = walk_and_aim(Some(weight));
        assert_position(rig.pose("Arm").position, arm);
        assert_position(rig.pose("Tip").position, Vec3::new(1.0, 1.0, 0.0));
    }
}

#[test]
fn a_weight_change_keeps_the_clip_and_changes_the_pose_at_the_next_write() {
    let mut rig = walk_and_aim(None);
    let state = rig
        .set_layer(SetAnimationLayerArgs {
            bones: None,
            ..rig.layer("upperBody", &[], Some(0.5))
        })
        .unwrap();
    assert_eq!(state.layers[0].clip.as_deref(), Some("Aim"));
    assert_eq!(state.layers[0].weight, 0.5);
    rig.write();
    assert_position(rig.pose("Arm").position, Vec3::new(1.5, 1.0, 0.0));
}

#[test]
fn a_layer_with_no_base_clip_starts_its_bones_from_rest_and_keeps_the_others() {
    let mut rig = Rig::new();
    rig.set_layer(rig.layer("upperBody", &["Spine"], Some(0.5)))
        .unwrap();
    rig.play(rig.on_layer("Aim", "upperBody")).unwrap();
    rig.write();

    assert_position(rig.pose("Arm").position, Vec3::new(1.0, 1.0, 0.0));
    assert_position(rig.pose("Spine").position, Vec3::Y);
    assert_position(rig.pose("Tip").position, Vec3::Y);
}

#[test]
fn layers_apply_in_the_order_that_they_were_added() {
    let mut rig = Rig::new();
    rig.play(rig.args("Walk")).unwrap();
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    rig.set_layer(rig.layer("arm", &["Arm"], Some(0.5)))
        .unwrap();
    rig.play(rig.on_layer("Aim", "upperBody")).unwrap();
    rig.play(PlayAnimationArgs {
        time: Some(1.0),
        ..rig.on_layer("Walk", "arm")
    })
    .unwrap();
    rig.write();

    // 0.5 of the Aim arm (1, 2, 0) and 0.5 of the Walk arm at its end (3, 0, 0).
    assert_position(rig.pose("Arm").position, Vec3::new(2.0, 1.0, 0.0));
    let state = rig.play(rig.args("Walk")).unwrap();
    let names: Vec<_> = state
        .layers
        .iter()
        .map(|layer| layer.name.as_str())
        .collect();
    assert_eq!(names, ["upperBody", "arm"]);
}

#[test]
fn a_flat_character_stays_in_its_plane() {
    let mut rig = Rig::new();
    rig.play(rig.args("Walk")).unwrap();
    rig.set_layer(rig.layer("upperBody", &["Spine"], Some(0.5)))
        .unwrap();
    rig.play(rig.on_layer("Bend", "upperBody")).unwrap();
    rig.write();

    for bone in ["Spine", "Arm"] {
        let pose = rig.pose(bone);
        assert_eq!(pose.position.z, 0.0);
        let turned = pose.rotation * Vec3::X;
        assert!(
            turned.z.abs() < 0.00001,
            "{bone} left the plane: {turned:?}"
        );
        assert!(pose
            .rotation
            .abs_diff_eq(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4), 0.0001));
    }
}

#[test]
fn the_state_lists_each_layer_with_its_bones_weight_and_clip() {
    let mut rig = walk_and_aim(Some(0.8));
    let state = rig.play(rig.args("Walk")).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Walk"));
    let layer = &state.layers[0];
    assert_eq!(layer.name, "upperBody");
    assert_eq!(layer.bones, ["Spine"]);
    assert_eq!(layer.weight, 0.8);
    assert_eq!(layer.clip.as_deref(), Some("Aim"));
    assert_eq!(layer.time, 0.5);
    assert_eq!(layer.length, 1.0);
}

#[test]
fn a_bone_change_keeps_the_clip_that_plays() {
    let mut rig = walk_and_aim(None);
    let state = rig
        .set_layer(rig.layer("upperBody", &["Arm"], None))
        .unwrap();
    assert_eq!(state.layers[0].bones, ["Arm"]);
    assert_eq!(state.layers[0].clip.as_deref(), Some("Aim"));
    rig.write();
    assert_position(rig.pose("Arm").position, Vec3::new(1.0, 2.0, 0.0));
}

#[test]
fn the_layer_clock_advances_in_the_fixed_step() {
    let mut rig = Rig::new();
    rig.play(PlayAnimationArgs {
        speed: 1.0,
        time: Some(0.0),
        looped: true,
        ..rig.args("Walk")
    })
    .unwrap();
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    let state = rig
        .play(PlayAnimationArgs {
            speed: 2.0,
            time: Some(0.0),
            ..rig.on_layer("Walk", "upperBody")
        })
        .unwrap();
    assert_eq!(state.layers[0].time, 0.0);
    rig.app.step_frames(6, 1.0 / 60.0);
    let state = rig.state();
    assert!((state.time - 0.1).abs() < 0.00001);
    assert!((state.layers[0].time - 0.2).abs() < 0.00001);
    // The spine follows the layer clock: 0.2 of the way from y 1 to y 3.
    assert_position(rig.pose("Spine").position, Vec3::new(0.0, 1.4, 0.0));
}

#[test]
fn a_layer_clip_advances_with_no_base_clip() {
    let mut rig = Rig::new();
    rig.set_layer(rig.layer("upperBody", &["Spine"], None))
        .unwrap();
    rig.play(PlayAnimationArgs {
        speed: 1.0,
        time: Some(0.0),
        ..rig.on_layer("Walk", "upperBody")
    })
    .unwrap();
    rig.app.step_frames(6, 1.0 / 60.0);

    assert!((rig.state().layers[0].time - 0.1).abs() < 0.00001);
    assert_position(rig.pose("Spine").position, Vec3::new(0.0, 1.2, 0.0));
    assert_position(rig.pose("Tip").position, Vec3::Y);
}

#[test]
fn a_bone_with_no_track_keeps_the_exact_pose_below_at_each_weight() {
    let mut walk = Rig::new();
    walk.play(PlayAnimationArgs {
        time: Some(0.3),
        ..walk.args("Walk")
    })
    .unwrap();
    walk.write();
    for weight in [0.1, 0.3, 0.7, 0.9] {
        let mut rig = Rig::new();
        rig.play(PlayAnimationArgs {
            time: Some(0.3),
            ..rig.args("Walk")
        })
        .unwrap();
        rig.set_layer(rig.layer("upperBody", &["Spine"], Some(weight)))
            .unwrap();
        rig.play(rig.on_layer("Aim", "upperBody")).unwrap();
        rig.write();
        assert_eq!(rig.pose("Spine"), walk.pose("Spine"), "weight {weight}");
        assert_ne!(rig.pose("Arm"), walk.pose("Arm"));
    }
}
