use std::f32::consts::PI;

use phi_engine::core::Vec3;
use phi_engine::scene::{ColliderShape3D, ModelNode};

use super::error::RigMakeError;

/// Kilograms per cubic metre, about the density of a body.
const DENSITY: f32 = 1000.0;

/// The capsule of a part and its mass.
pub(super) struct PartShape {
    pub shape: ColliderShape3D,
    pub offset: Vec3,
    pub mass: f32,
}

/// The capsule along +Y of `bone`, around the middle of the bone. Its height is the length of the bone
/// to the child farthest along +Y, or two radii for a short bone. Its radius is the one of the skin,
/// and at least a tenth of the length. A model with no skin has only the tenth, as the Godot command
/// "Create Physical Skeleton" makes it. `placement_scale` is the scale of the model node.
pub(super) fn part_shape(
    nodes: &[ModelNode],
    bone: usize,
    skin_radius: Option<f32>,
    placement_scale: Vec3,
) -> Result<PartShape, RigMakeError> {
    let child = nodes
        .iter()
        .filter(|node| node.parent == Some(bone))
        .map(|node| node.transform.position)
        .filter(|position| position.y > 0.0)
        .max_by(|first, second| first.y.total_cmp(&second.y))
        .ok_or_else(|| RigMakeError::NoChildAlongY(nodes[bone].name.clone()))?;
    let length = child.length();
    let radius = skin_radius.unwrap_or(0.0).max(length / 10.0);
    let height = length.max(2.0 * radius);
    let volume = PI * radius * radius * (height - 2.0 * radius) + 4.0 / 3.0 * PI * radius.powi(3);
    Ok(PartShape {
        shape: ColliderShape3D::Capsule { radius, height },
        offset: Vec3::new(0.0, length / 2.0, 0.0),
        mass: DENSITY * volume * volume_scale(placement_scale) * rest_volume_scale(nodes, bone),
    })
}

/// The change of a volume by a scale. A rotation between two scales does not change it.
fn volume_scale(scale: Vec3) -> f32 {
    (scale.x * scale.y * scale.z).abs()
}

/// The change of a volume in the space of the bone by the bone and the nodes above it, in the
/// rest pose.
pub(super) fn rest_volume_scale(nodes: &[ModelNode], bone: usize) -> f32 {
    let mut product = 1.0;
    let mut node = Some(bone);
    while let Some(index) = node {
        product *= volume_scale(nodes[index].transform.scale);
        node = nodes[index].parent;
    }
    product
}
