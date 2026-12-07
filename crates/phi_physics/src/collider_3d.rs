use phi_core::{Entity, Vec3};
use phi_scene::{Collider3D, ColliderShape3D};
use rapier3d::geometry::ColliderBuilder;

use crate::rapier_math::vector;

pub(crate) fn collider(entity: Entity, data: &Collider3D, scale: Vec3) -> ColliderBuilder {
    let size = scale.abs();
    let horizontal = size.x.max(size.z);
    let shape = match data.shape {
        ColliderShape3D::Box { half_extents } => {
            let half = half_extents * size;
            ColliderBuilder::cuboid(half.x, half.y, half.z)
        }
        ColliderShape3D::Sphere { radius } => ColliderBuilder::ball(radius * size.max_element()),
        ColliderShape3D::Capsule { radius, height } => {
            let radius = radius * horizontal;
            ColliderBuilder::capsule_y((height * size.y * 0.5 - radius).max(0.0), radius)
        }
        ColliderShape3D::Cylinder { radius, height } => {
            ColliderBuilder::cylinder(height * size.y * 0.5, radius * horizontal)
        }
    };
    shape
        .translation(vector(data.offset * scale))
        .sensor(data.sensor)
        .friction(data.friction)
        .restitution(data.restitution)
        .density(data.density)
        // The entity link follows bevy_rapier (Apache-2.0).
        .user_data(u128::from(entity.to_u64()))
}
