//! Each kind of 2D joint holds its body and stops it at its limits.

use phi_core::{Vec2, Vec3};
use phi_scene::{set_parent, JointKind, KeepTransform};
use serde_json::{json, Value};

use super::joint_panel::{assert_place, at, on_a_base, panel, placed, EDGE};
use super::joint_scene::{assert_near, JointScene};

fn hinge() -> Value {
    json!({ "kind": "hinge", "anchor": EDGE, "limits_degrees": [-60, 10] })
}

#[test]
fn a_fixed_joint_holds_a_panel_in_its_place() {
    let mut scene = JointScene::new(on_a_base(panel(json!({ "kind": "fixed" }))));
    scene.step(120);
    assert_place(scene.point("Panel", [0.0; 2]), [0.5, 0.0], 0.002);
    assert_near(scene.angle("Panel"), 0.0, 0.5);
}

#[test]
fn a_hinge_falls_to_its_limit_and_sleeps() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(600);
    assert_near(scene.angle("Panel"), -60.0, 0.5);
    assert_place(scene.point("Panel", EDGE), [0.0; 2], 0.002);
    assert!(scene.body("Panel").is_sleeping());
}

#[test]
fn a_hinge_with_no_limits_hangs_down() {
    let joint = json!({ "kind": "hinge", "anchor": EDGE });
    let mut scene = JointScene::new(on_a_base(panel(joint)));
    scene.step(900);
    // A body sleeps when its last swings are small.
    assert_near(scene.angle("Panel"), -90.0, 2.0);
}

#[test]
fn a_hinge_turns_to_a_limit_near_a_half_turn() {
    for (side, limit) in [(1.0, 60.0), (-1.0, -175.0)] {
        let joint = json!({ "kind": "hinge", "anchor": EDGE, "limits_degrees": [-175, 60] });
        let mut scene = JointScene::weightless(on_a_base(panel(joint)));
        for _ in 0..600 {
            let end = scene.point("Panel", [0.4, 0.0]);
            let up = scene.point("Panel", [0.4, 1.0]) - end;
            scene.push("Panel", up * side * 0.1, Some(end));
            scene.step(1);
        }
        assert_near(scene.angle("Panel"), limit, 2.0);
    }
}

#[test]
fn a_slider_falls_to_its_limit_and_does_not_turn() {
    let joint = json!({ "kind": "slider", "axis": [0, 2], "limits": [-0.75, 0.25] });
    let mut scene = JointScene::new(on_a_base(panel(joint)));
    scene.step(600);
    assert_place(scene.point("Panel", [0.0; 2]), [0.5, -0.75], 0.01);
    assert_near(scene.angle("Panel"), 0.0, 0.5);
    for _ in 0..240 {
        scene.push("Panel", Vec2::Y * 5.0, None);
        scene.step(1);
    }
    assert_place(scene.point("Panel", [0.0; 2]), [0.5, 0.25], 0.01);
}

/// The panel of this file is 30 degrees below its rest pose and 0.1 past it.
#[test]
fn a_limit_counts_from_the_rest_pose() {
    let rest = json!({ "position": [0.5, 0], "rotation": 0 });
    let start = -30_f32.to_radians();

    let mut joint = hinge();
    joint["rest"] = rest.clone();
    let mut door = panel(joint);
    door["transform2d"] = placed(Vec2::from_angle(start) * 0.5, start);
    let mut scene = JointScene::new(on_a_base(door));
    scene.step(600);
    assert_near(scene.angle("Panel"), -60.0, 0.5);

    let joint = json!({ "kind": "slider", "axis": [0, 1], "limits": [-0.5, 0.5], "rest": rest });
    let mut lift = panel(joint);
    lift["transform2d"] = at(Vec2::new(0.5, 0.1));
    let mut scene = JointScene::new(on_a_base(lift));
    scene.step(600);
    assert_place(scene.point("Panel", [0.0; 2]), [0.5, -0.5], 0.01);
}

/// A correction of the error in one step would give metres per second.
#[test]
fn a_joint_that_starts_out_of_its_place_gives_no_speed() {
    let rest = json!({ "position": [0.33, 0.1], "rotation": 0.5 });
    for joint in [
        json!({ "kind": "fixed", "rest": rest }),
        json!({ "kind": "hinge", "anchor": EDGE, "rest": rest }),
        json!({ "kind": "slider", "axis": [0, 1], "rest": rest }),
    ] {
        let mut scene = JointScene::weightless(on_a_base(panel(joint.clone())));
        for _ in 0..60 {
            scene.step(1);
            let body = scene.body("Panel");
            let speed = body.linvel().length() + body.angvel().abs();
            assert!(speed < 1e-3, "{joint}");
        }
        assert_place(scene.point("Panel", [0.0; 2]), [0.5, 0.0], 1e-3);
        assert_eq!(scene.rapier_joints().len(), 1);
    }
}

#[test]
fn a_new_limit_keeps_the_joint() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(600);
    let joints = scene.rapier_joints();
    let JointKind::Hinge { limits_degrees, .. } = &mut scene.joint("Panel").kind else {
        panic!("the joint is a hinge");
    };
    *limits_degrees = Some([-30.0, 10.0]);
    scene.step(600);
    assert_near(scene.angle("Panel"), -30.0, 0.5);
    assert_eq!(scene.rapier_joints(), joints);
}

#[test]
fn a_disabled_joint_lets_the_panel_fall_and_holds_it_again_where_it_is() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(60);
    scene.joint("Panel").enabled = false;
    scene.step(30);
    assert!(scene.rapier_joints().is_empty());
    assert!(scene.point("Panel", EDGE).y < -0.5);

    scene.joint("Panel").enabled = true;
    scene.step(1);
    let edge = scene.point("Panel", EDGE);
    scene.step(300);
    assert_place(scene.point("Panel", EDGE), edge.to_array(), 0.01);
}

/// The loader and the commands refuse a 2D ball, but Rust code can make it.
#[test]
fn a_ball_from_code_makes_no_joint() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    scene.step(1);
    scene.joint("Panel").kind = JointKind::Ball {
        axis: Vec3::Y,
        swing_degrees: None,
        twist_degrees: None,
    };
    scene.step(30);
    assert!(scene.rapier_joints().is_empty());
    assert!(scene.point("Panel", EDGE).y < -0.5);
}

#[test]
fn a_joint_with_no_body_above_warns_about_a_2d_body() {
    let mut scene = JointScene::new(on_a_base(panel(hinge())));
    let entity = scene.id("Panel");
    set_parent(&mut scene.world, entity, None, KeepTransform::World).unwrap();
    let log = phi_test_log::log_text_at(tracing::Level::WARN, || scene.step(30));
    let warning = format!(
        "The joint of \"Panel\" (entity {}) has no effect, because no 2D body is above it. Put \
         the entity below a 2D body, or remove the joint",
        entity.to_u64()
    );
    assert_eq!(log.matches(&warning).count(), 1, "{log}");
}

/// The turn of a fast panel around a post in 4 steps. The post is `offset` above the hinge.
fn turn_at_a_post(kind: &str, ccd: bool, offset: f32) -> f32 {
    let mut entities = on_a_base(panel(json!({ "kind": "hinge", "anchor": EDGE })));
    entities[0]["body"]["kind"] = json!(kind);
    entities[0]["collider2d"] = json!({
        "shape": { "rectangle": { "half_extents": [0.05, 0.5] } }, "offset": [0.0, offset]
    });
    entities[0]["children"][0]["body"] = json!({ "kind": "dynamic", "ccd": ccd });
    let mut scene = JointScene::weightless(entities);
    scene.step(1);
    let end = scene.point("Panel", [0.4, 0.0]);
    scene.push("Panel", Vec2::Y * 200.0, Some(end));
    scene.step(5);
    scene.angle("Panel")
}

/// The sweep of Rapier for fast bodies does not look at the joints.
#[test]
fn a_fast_panel_goes_through_the_body_that_it_is_joined_to() {
    for (kind, ccd) in [("static", false), ("static", true), ("kinematic", true)] {
        let in_the_way = turn_at_a_post(kind, ccd, 0.8);
        let away = turn_at_a_post(kind, ccd, 20.0);
        assert_near(in_the_way, away, 0.01);
        // The post starts at an angle of about 40 degrees.
        assert!(away > 90.0, "{away}");
    }
}
