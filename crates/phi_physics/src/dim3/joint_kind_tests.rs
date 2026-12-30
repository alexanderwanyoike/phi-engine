//! Each kind of joint holds its body and stops it at its limits.

use phi_core::{Quat, Vec3};
use serde_json::{json, Value};

use super::joint_panel::{assert_place, at, on_a_base, panel, placed};
use super::joint_scene::{assert_near, JointScene};

const EDGE: [f32; 3] = [-0.5, 0.0, 0.0];

#[test]
fn a_fixed_joint_holds_a_panel_in_its_place() {
    let mut scene = JointScene::new(on_a_base(panel(json!({ "kind": "fixed" }))));
    scene.step(120);
    assert_place(scene.point("Panel", [0.0; 3]), [0.5, 0.0, 0.0], 0.002);
    assert_near(scene.angle("Panel", Vec3::Z), 0.0, 0.5);
}

#[test]
fn a_hinge_falls_to_its_limit_and_sleeps() {
    let joint = json!({
        "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE, "limits_degrees": [-60, 10]
    });
    let mut scene = JointScene::new(on_a_base(panel(joint)));
    scene.step(600);
    assert_near(scene.angle("Panel", Vec3::Z), -60.0, 0.5);
    assert_place(scene.point("Panel", EDGE), [0.0; 3], 0.002);
    assert!(scene.body("Panel").is_sleeping());
}

#[test]
fn a_hinge_with_no_limits_hangs_down() {
    let joint = json!({ "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE });
    let mut scene = JointScene::new(on_a_base(panel(joint)));
    scene.step(900);
    // A body sleeps when its last swings are small.
    assert_near(scene.angle("Panel", Vec3::Z), -90.0, 2.0);
}

#[test]
fn a_ball_swings_to_its_cone_in_each_direction() {
    for turn in 0..8 {
        let around_y = Quat::from_rotation_y(turn as f32 * std::f32::consts::FRAC_PI_4);
        let mut arm = panel(json!({
            "kind": "ball", "axis": [1, 0, 0], "anchor": EDGE, "swing_degrees": 45
        }));
        let position = around_y * Vec3::new(0.5, 0.0, 0.0);
        arm["transform3d"] = placed(position.to_array(), around_y, [1.0; 3]);
        let mut scene = JointScene::new(on_a_base(arm));
        scene.step(600);
        let along = scene.point("Panel", [1.0, 0.0, 0.0]) - scene.point("Panel", [0.0; 3]);
        assert_near(along.y.asin().to_degrees(), -45.0, 0.5);
        assert_place(scene.point("Panel", EDGE), [0.0; 3], 0.002);
    }
}

#[test]
fn a_ball_stops_the_twist_at_its_limit() {
    let joint =
        json!({ "kind": "ball", "axis": [1, 0, 0], "anchor": EDGE, "twist_degrees": [-30, 20] });
    // A push at +z along +y turns around -x.
    for (side, limit) in [(1.0, -30.0), (-1.0, 20.0)] {
        let mut scene = JointScene::weightless(on_a_base(panel(joint.clone())));
        // Two impulses with no sum turn the panel around x only.
        for _ in 0..240 {
            let push = Vec3::Y * 0.02 * side;
            scene.push("Panel", push, Some(Vec3::new(0.5, 0.0, 0.1)));
            scene.push("Panel", -push, Some(Vec3::new(0.5, 0.0, -0.1)));
            scene.step(1);
        }
        assert_near(scene.angle("Panel", Vec3::X), limit, 2.0);
    }
}

#[test]
fn a_slider_falls_to_its_limit_and_does_not_turn() {
    let joint = json!({ "kind": "slider", "axis": [0, 2, 0], "limits": [-0.75, 0.25] });
    let mut scene = JointScene::new(on_a_base(panel(joint)));
    scene.step(600);
    assert_place(scene.point("Panel", [0.0; 3]), [0.5, -0.75, 0.0], 0.01);
    assert_near(scene.angle("Panel", Vec3::Z), 0.0, 0.5);
    for _ in 0..240 {
        scene.push("Panel", Vec3::Y, None);
        scene.step(1);
    }
    assert_place(scene.point("Panel", [0.0; 3]), [0.5, 0.25, 0.0], 0.01);
}

/// The rest pose gives the zero. The door of this file is 30 degrees open.
#[test]
fn a_limit_counts_from_the_rest_pose() {
    let rest = json!({ "position": [0.5, 0, 0], "rotation": Quat::IDENTITY });
    let mut door = panel(json!({
        "kind": "hinge", "axis": [0, 1, 0], "anchor": EDGE, "limits_degrees": [0, 60], "rest": rest
    }));
    let open = Quat::from_rotation_y(30_f32.to_radians());
    door["transform3d"] = placed((open * Vec3::X * 0.5).to_array(), open, [1.0; 3]);
    for (push, limit) in [(-1.0, 60.0), (1.0, 0.0)] {
        let mut scene = JointScene::weightless(on_a_base(door.clone()));
        for _ in 0..240 {
            let push = open * Vec3::Z * push * 0.1;
            scene.push("Panel", push, None);
            scene.step(1);
        }
        assert_near(scene.angle("Panel", Vec3::Y), limit, 2.0);
    }
}

#[test]
fn a_ball_counts_its_swing_and_its_twist_from_the_rest_pose() {
    let rest = json!({ "position": [0.5, 0, 0], "rotation": Quat::IDENTITY });
    let mut arm = panel(json!({
        "kind": "ball", "axis": [1, 0, 0], "anchor": EDGE, "rest": rest,
        "swing_degrees": 45, "twist_degrees": [-30, 20]
    }));
    // The arm starts with a swing of -30 degrees.
    let start = Quat::from_rotation_z(-30_f32.to_radians());
    arm["transform3d"] = placed((start * Vec3::X * 0.5).to_array(), start, [1.0; 3]);
    let mut scene = JointScene::new(on_a_base(arm.clone()));
    scene.step(600);
    let along = scene.local("Panel").rotation * Vec3::X;
    assert_near(along.y.asin().to_degrees(), -45.0, 0.5);

    // The arm starts with a twist of 15 degrees and goes on to 20.
    arm["transform3d"] = placed(EDGE.map(|x| -x), Quat::from_rotation_x(0.26), [1.0; 3]);
    let mut scene = JointScene::weightless(on_a_base(arm));
    for _ in 0..240 {
        let up = scene.local("Panel").rotation * Vec3::Y * 0.02;
        let side = scene.local("Panel").rotation * Vec3::Z * 0.1;
        let centre = scene.local("Panel").position;
        scene.push("Panel", -up, Some(centre + side));
        scene.push("Panel", up, Some(centre - side));
        scene.step(1);
    }
    assert_near(scene.angle("Panel", Vec3::X), 20.0, 2.0);
}

#[test]
fn a_slider_counts_from_the_rest_pose() {
    let mut lift = panel(json!({
        "kind": "slider", "axis": [0, 1, 0], "limits": [-0.5, 0.5],
        "rest": { "position": [0.5, 0, 0], "rotation": Quat::IDENTITY }
    }));
    lift["transform3d"] = at([0.5, 0.3, 0.0]);
    let mut scene = JointScene::new(on_a_base(lift));
    scene.step(600);
    assert_place(scene.point("Panel", [0.0; 3]), [0.5, -0.5, 0.0], 0.01);
}

/// The rest pose has a turn too, so it must also go through the mirror.
#[test]
fn a_turned_rest_pose_is_correct_below_a_mirrored_parent() {
    let turned = Quat::from_rotation_x(0.4) * Quat::from_rotation_y(0.3);
    let mut door = panel(json!({
        "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE, "limits_degrees": [-20, 10]
    }));
    door["transform3d"] = placed([0.5, 0.0, 0.0], turned, [1.0; 3]);
    let mut angles = [1.0, -1.0].map(|mirror| {
        let mut entities = on_a_base(door.clone());
        entities[0]["transform3d"]["scale"] = json!([mirror, 1, 1]);
        let mut scene = JointScene::new(entities);
        scene.step(600);
        let turn = turned.inverse() * scene.local("Panel").rotation;
        assert_near(turn.xyz().truncate().length(), 0.0, 0.01);
        (2.0 * turn.z.atan2(turn.w)).to_degrees()
    });
    angles.iter_mut().for_each(|angle| *angle = angle.round());
    assert_eq!(angles, [-20.0, -20.0]);
}

/// The joint point of a character is in its body too.
#[test]
fn a_character_can_be_the_other_body() {
    let mut entities = on_a_base(panel(json!({
        "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE, "limits_degrees": [-60, 10]
    })));
    entities[0].as_object_mut().unwrap().remove("body");
    entities[0]["character_body"] = json!({});
    let mut scene = JointScene::new(entities);
    scene.step(600);
    assert_near(scene.angle("Panel", Vec3::Z), -60.0, 0.5);
}

/// The limits are in the space of the entity, so they are the same below a parent with a scale or
/// a mirror. A mirror on x puts the panel on the left side, where it also falls down.
#[test]
fn the_limits_are_equal_below_a_scaled_and_a_mirrored_parent() {
    for scale in [[2.0, 2.0, 2.0], [-1.0, 1.0, 1.0], [-2.0, 2.0, 2.0]] {
        let mut hinge = on_a_base(panel(json!({
            "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE, "limits_degrees": [-60, 10]
        })));
        hinge[0]["transform3d"]["scale"] = json!(scale);
        let mut scene = JointScene::new(hinge);
        scene.step(900);
        assert_near(scene.angle("Panel", Vec3::Z), -60.0, 0.5);
        assert_place(scene.point("Panel", EDGE), [0.0; 3], 0.004);

        let mut slider = on_a_base(panel(json!({
            "kind": "slider", "axis": [0, 1, 0], "limits": [-0.75, 0.25]
        })));
        slider[0]["transform3d"]["scale"] = json!(scale);
        let mut scene = JointScene::new(slider);
        scene.step(900);
        assert_near(scene.local("Panel").position.y, -0.75, 0.01);
    }
}

#[test]
fn a_joint_goes_through_a_group_to_the_body_above() {
    let group = json!({
        "transform3d": at([0.0, 1.0, 0.0]),
        "children": [panel(json!({ "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE }))]
    });
    let mut scene = JointScene::new(on_a_base(group));
    scene.step(300);
    assert_place(scene.point("Panel", EDGE), [0.0, 1.0, 0.0], 0.002);
}

/// All four kinds with a rest pose that is not the pose of the body.
fn joints_out_of_place() -> [Value; 4] {
    let rest = json!({ "position": [0.33, 0.1, 0.05], "rotation": Quat::from_rotation_x(0.5) });
    [
        json!({ "kind": "fixed", "rest": rest }),
        json!({ "kind": "hinge", "axis": [0, 0, 1], "anchor": EDGE, "rest": rest }),
        json!({ "kind": "ball", "axis": [1, 0, 0], "anchor": EDGE, "swing_degrees": 90, "rest": rest }),
        json!({ "kind": "slider", "axis": [0, 1, 0], "rest": rest }),
    ]
}

/// A correction of the error in one step would give metres per second.
#[test]
fn a_joint_that_starts_out_of_its_place_gives_no_speed() {
    for joint in joints_out_of_place() {
        let mut scene = JointScene::weightless(on_a_base(panel(joint.clone())));
        for _ in 0..60 {
            scene.step(1);
            assert!(scene.speed("Panel") < 1e-3, "{joint}");
        }
        assert_place(scene.point("Panel", [0.0; 3]), [0.5, 0.0, 0.0], 1e-3);
        assert_eq!(scene.rapier_joints().len(), 1);
    }
}
