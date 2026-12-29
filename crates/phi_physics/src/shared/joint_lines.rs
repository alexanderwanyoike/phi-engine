use phi_core::{Color, Entity, World};
use phi_scene::{joined_body, Body, BodyKind, DebugLines, Joint};

use super::compound_colliders::explicit_body;
use super::dim::rapier_math::vector;
use super::dim::{self, Vect};

/// Half the length of the line along the axis of a joint, in metres.
const AXIS_HALF_LENGTH: f32 = 0.15;

/// For each enabled joint that physics makes, a line from the centre of each of its two bodies to
/// the anchor, and a line along its free axis through the anchor.
pub(crate) fn add_joint_lines(world: &World, lines: &mut DebugLines, color: Color) {
    for (entity, joint) in world.query::<Joint>() {
        if !joint.enabled || !explicit_body(world, entity) {
            continue;
        }
        let Some(other) = joined_body(world, entity) else {
            continue;
        };
        if !is_dynamic(world, entity) && !is_dynamic(world, other) {
            continue;
        }
        let (Some(own), Some(other)) = (
            dim::world_transform(world, entity),
            dim::world_transform(world, other),
        ) else {
            continue;
        };
        let Some((anchor, axis)) = dim::joint_in_world(joint, own) else {
            continue;
        };
        let mut add = |start: Vect, end: Vect| {
            dim::add_line(lines, vector(start), vector(end), color);
        };
        add(dim::centre(own), anchor);
        add(dim::centre(other), anchor);
        if let Some(axis) = axis {
            add(
                anchor - axis * AXIS_HALF_LENGTH,
                anchor + axis * AXIS_HALF_LENGTH,
            );
        }
    }
}

fn is_dynamic(world: &World, entity: Entity) -> bool {
    world
        .get_component::<Body>(entity)
        .is_some_and(|body| body.kind == BodyKind::Dynamic)
}
