use phi_core::{Color, Vec3, World};
use phi_scene::{joined_body, world_transform_3d, DebugLine3D, DebugLines, Joint, JointKind};

use super::compound_colliders::explicit_body;

/// Half the length of the line along the axis of a joint, in metres.
const AXIS_HALF_LENGTH: f32 = 0.15;

/// For each enabled joint, a line from the centre of each of its two bodies to the anchor, and a
/// line along its free axis through the anchor.
pub(crate) fn add_joint_lines(world: &World, lines: &mut DebugLines, color: Color) {
    for (entity, joint) in world.query::<Joint>() {
        if !joint.enabled || !explicit_body(world, entity) {
            continue;
        }
        let Some(other) = joined_body(world, entity) else {
            continue;
        };
        let (Some(own), Some(other)) = (
            world_transform_3d(world, entity),
            world_transform_3d(world, other),
        ) else {
            continue;
        };
        let anchor = own.0.transform_point3(joint.anchor);
        let mut add = |start: Vec3, end: Vec3| {
            lines.lines_3d.push(DebugLine3D { start, end, color });
        };
        add(Vec3::from(own.0.translation), anchor);
        add(Vec3::from(other.0.translation), anchor);
        let axis = match joint.kind {
            JointKind::Fixed => None,
            JointKind::Hinge { axis, .. }
            | JointKind::Ball { axis, .. }
            | JointKind::Slider { axis, .. } => own.0.transform_vector3(axis).try_normalize(),
        };
        if let Some(axis) = axis {
            add(
                anchor - axis * AXIS_HALF_LENGTH,
                anchor + axis * AXIS_HALF_LENGTH,
            );
        }
    }
}
