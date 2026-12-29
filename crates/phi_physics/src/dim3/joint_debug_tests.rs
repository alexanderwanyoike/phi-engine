//! The debug view draws each joint and its axis.

use phi_core::Vec3;
use phi_scene::DebugLine3D;
use serde_json::{json, Value};

use super::collider_debug::{collect, JOINT_COLOUR};
use super::joint_panel::{on_a_base, panel};
use super::joint_scene::JointScene;
use crate::PhysicsSettings;

/// The lines of the joints in the debug view, as pairs of ends.
fn joint_lines(joint: Value) -> Vec<(Vec3, Vec3)> {
    lines_of(panel(joint))
}

fn lines_of(panel: Value) -> Vec<(Vec3, Vec3)> {
    lines_in(on_a_base(panel))
}

fn lines_in(entities: Value) -> Vec<(Vec3, Vec3)> {
    let mut scene = JointScene::weightless(entities);
    scene
        .world
        .get_resource_mut::<PhysicsSettings>()
        .unwrap()
        .debug_view = true;
    collect(&scene.world)
        .unwrap()
        .lines_3d
        .into_iter()
        .filter(|line| line.color == JOINT_COLOUR)
        .map(|DebugLine3D { start, end, .. }| (start, end))
        .collect()
}

fn assert_lines(found: &[(Vec3, Vec3)], expected: &[(Vec3, Vec3)]) {
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for (start, end) in expected {
        assert!(
            found.iter().any(|(a, b)| {
                (a.abs_diff_eq(*start, 1.0e-5) && b.abs_diff_eq(*end, 1.0e-5))
                    || (a.abs_diff_eq(*end, 1.0e-5) && b.abs_diff_eq(*start, 1.0e-5))
            }),
            "no line from {start} to {end} in {found:?}"
        );
    }
}

/// The panel is at x 0.5 and the base at the origin, so the anchor is at x 0.2 in the world.
#[test]
fn a_hinge_shows_a_line_from_each_body_to_the_anchor_and_a_line_along_its_axis() {
    let lines = joint_lines(json!({ "kind": "hinge", "axis": [0, 0, 2], "anchor": [-0.3, 0, 0] }));
    let anchor = Vec3::new(0.2, 0.0, 0.0);
    assert_lines(
        &lines,
        &[
            (Vec3::new(0.5, 0.0, 0.0), anchor),
            (Vec3::ZERO, anchor),
            (anchor - Vec3::Z * 0.15, anchor + Vec3::Z * 0.15),
        ],
    );
}

/// A fixed joint has no free axis.
#[test]
fn a_fixed_joint_shows_no_axis() {
    let lines = joint_lines(json!({ "kind": "fixed", "anchor": [-0.3, 0, 0] }));
    let anchor = Vec3::new(0.2, 0.0, 0.0);
    assert_lines(
        &lines,
        &[(Vec3::new(0.5, 0.0, 0.0), anchor), (Vec3::ZERO, anchor)],
    );
}

#[test]
fn a_broken_joint_shows_no_lines() {
    let lines = joint_lines(json!({ "kind": "hinge", "axis": [0, 0, 1], "enabled": false }));
    assert_lines(&lines, &[]);
}

/// Physics makes no joint between two bodies that it does not move.
#[test]
fn a_joint_between_two_kinematic_bodies_shows_no_lines() {
    let mut kinematic = panel(json!({ "kind": "hinge", "axis": [0, 0, 1] }));
    kinematic["body"] = json!({ "kind": "kinematic" });
    assert_lines(&lines_of(kinematic), &[]);
}

/// Physics makes the joint because the other body is dynamic.
#[test]
fn a_kinematic_hand_on_a_dynamic_chest_shows_its_lines() {
    let mut hand = panel(json!({ "kind": "fixed", "anchor": [-0.3, 0, 0] }));
    hand["body"] = json!({ "kind": "kinematic" });
    let mut chest = on_a_base(hand);
    chest[0]["body"] = json!({ "kind": "dynamic" });
    let anchor = Vec3::new(0.2, 0.0, 0.0);
    assert_lines(
        &lines_in(chest),
        &[(Vec3::new(0.5, 0.0, 0.0), anchor), (Vec3::ZERO, anchor)],
    );
}
