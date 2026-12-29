//! The debug view draws each 2D joint that physics makes.

use phi_core::Vec2;
use phi_scene::JointKind;
use serde_json::{json, Value};

use super::collider_debug::{collect, JOINT_COLOUR};
use super::joint_panel::{on_a_base, panel};
use super::joint_scene::JointScene;
use crate::PhysicsSettings;

/// The panel is at x 0.5 and the base at the origin, so the anchor is at x 0.2 in the world.
const TO_THE_ANCHOR: [[Vec2; 2]; 2] = [
    [Vec2::new(0.5, 0.0), Vec2::new(0.2, 0.0)],
    [Vec2::ZERO, Vec2::new(0.2, 0.0)],
];

fn scene(joint: Value) -> JointScene {
    JointScene::weightless(on_a_base(panel(joint)))
}

#[track_caller]
fn assert_lines(mut scene: JointScene, expected: &[[Vec2; 2]]) {
    let settings = scene.world.get_resource_mut::<PhysicsSettings>();
    settings.unwrap().debug_view = true;
    let lines = collect(&scene.world).unwrap();
    let of_joints = lines
        .lines_2d
        .iter()
        .filter(|line| line.color == JOINT_COLOUR);
    let found: Vec<_> = of_joints.map(|line| [line.start, line.end]).collect();
    let is_near = |[line, wanted]: [&[Vec2; 2]; 2]| {
        line[0].abs_diff_eq(wanted[0], 1.0e-5) && line[1].abs_diff_eq(wanted[1], 1.0e-5)
    };
    assert!(
        found.len() == expected.len() && found.iter().zip(expected).all(|(a, b)| is_near([a, b])),
        "{found:?} is not {expected:?}"
    );
}

/// The axis of a 2D hinge goes out of the picture.
#[test]
fn a_hinge_and_a_fixed_joint_show_a_line_from_each_body_to_the_anchor() {
    for kind in ["hinge", "fixed"] {
        let joint = json!({ "kind": kind, "anchor": [-0.3, 0] });
        assert_lines(scene(joint), &TO_THE_ANCHOR);
    }
}

#[test]
fn a_slider_also_shows_its_axis() {
    let joint = json!({ "kind": "slider", "anchor": [-0.3, 0], "axis": [0, 2] });
    let axis = [Vec2::new(0.2, -0.15), Vec2::new(0.2, 0.15)];
    assert_lines(scene(joint), &[TO_THE_ANCHOR[0], TO_THE_ANCHOR[1], axis]);
}

/// Physics makes no joint for a 2D ball, which only Rust code can give to a body.
#[test]
fn a_broken_joint_and_a_ball_show_no_lines() {
    let hinge = json!({ "kind": "hinge", "anchor": [-0.3, 0] });
    let mut broken = scene(hinge.clone());
    broken.joint("Panel").enabled = false;
    assert_lines(broken, &[]);

    let mut ball = scene(hinge);
    ball.joint("Panel").kind = JointKind::Ball {
        axis: phi_core::Vec3::X,
        swing_degrees: None,
        twist_degrees: None,
    };
    assert_lines(ball, &[]);
}
