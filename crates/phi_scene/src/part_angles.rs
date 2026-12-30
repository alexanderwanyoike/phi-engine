use phi_core::{Entity, Quat, Vec3, World};
use serde::Serialize;

use crate::{joint_pose_now, Joint, JointKind, JointPose, JointRest};

/// The angles of a part from the rest pose of its joint, in degrees.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PartAngles {
    /// The angle between the axis and its rest direction, and the turn around the axis.
    Ball { swing: f32, twist: f32 },
    /// The turn around the axis.
    Hinge { angle: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PartAngleState {
    pub angles: PartAngles,
    pub outside_limits: bool,
}

/// The angles of the 3D ball or hinge on `part` in the body that it joins, from the transforms.
/// So the bones between two parts count, and an animated part has angles too.
pub fn part_angles(world: &World, part: Entity) -> Option<PartAngleState> {
    let joint = world.get_component::<Joint>(part)?;
    let JointPose::In3D { rotation: rest, .. } = world.get_component::<JointRest>(part)?.pose
    else {
        return None;
    };
    let JointPose::In3D { rotation: now, .. } = joint_pose_now(world, part)? else {
        return None;
    };
    let turn = rest.inverse() * now;
    match joint.kind {
        JointKind::Ball {
            axis,
            swing_degrees,
            twist_degrees,
        } => {
            let (swing, twist) = swing_twist_degrees(turn, axis);
            Some(PartAngleState {
                angles: PartAngles::Ball { swing, twist },
                outside_limits: swing_degrees.is_some_and(|limit| swing > limit)
                    || twist_degrees.is_some_and(|limits| outside(twist, limits)),
            })
        }
        JointKind::Hinge {
            axis,
            limits_degrees,
        } => {
            let (_, angle) = swing_twist_degrees(turn, axis);
            Some(PartAngleState {
                angles: PartAngles::Hinge { angle },
                outside_limits: limits_degrees.is_some_and(|limits| outside(angle, limits)),
            })
        }
        JointKind::Fixed | JointKind::Slider { .. } => None,
    }
}

/// The swing (0 to 180) and the twist (-180 to 180) of `turn` around `axis`, in degrees.
pub fn swing_twist_degrees(turn: Quat, axis: Vec3) -> (f32, f32) {
    let axis = axis.normalize();
    let turn = if turn.w < 0.0 { -turn } else { turn };
    let turned = turn * axis;
    let swing = axis.cross(turned).length().atan2(axis.dot(turned));
    let along = Vec3::new(turn.x, turn.y, turn.z).dot(axis);
    let twist = 2.0 * along.atan2(turn.w);
    (swing.to_degrees(), twist.to_degrees())
}

fn outside(angle: f32, [low, high]: [f32; 2]) -> bool {
    angle < low || angle > high
}
