//! Each kind of joint holds its body and stops it at its limits.

use phi_core::{Quat, Vec3};
use serde_json::{json, Value};

use super::joint_scene::{assert_near, assert_place, at, on_a_base, panel, placed, JointScene};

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
