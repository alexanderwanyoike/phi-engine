use phi_core::{Entity, Vec3};
use phi_scene::validate_collider_shape_3d;

use super::PhysicsWorld3D;
use crate::dim::rapier::math::Pose;
use crate::dim::rapier::parry::query::ShapeCastOptions;
use crate::{
    dim::{rapier_math, shapes::shape_3d},
    PhysicsQueryError, RayHit3D, ShapeCastQuery3D, ShapeOverlapQuery3D,
};

impl PhysicsWorld3D {
    pub fn cast_shape(
        &mut self,
        query: &ShapeCastQuery3D,
    ) -> Result<Option<RayHit3D>, PhysicsQueryError> {
        let call = "Physics.castShape";
        let direction = query.ray.unit_direction(call)?;
        validate_collider_shape_3d(call, &query.shape)?;
        let shape = shape_3d(&query.shape, Vec3::ONE);
        let pose = Pose::from_translation(rapier_math::vector(query.ray.from));
        self.with_query(&query.ray.options, call, |pipeline| {
            pipeline
                .cast_shape(
                    &pose,
                    rapier_math::vector(direction),
                    shape.as_ref(),
                    ShapeCastOptions {
                        max_time_of_impact: query.ray.max_distance,
                        compute_impact_geometry_on_penetration: true,
                        ..Default::default()
                    },
                )
                .map(|(handle, hit)| RayHit3D {
                    entity: Entity::from_u64(pipeline.colliders[handle].user_data as u64),
                    point: Vec3::from_array(hit.witness1.to_array()),
                    normal: Vec3::from_array(hit.normal1.to_array()),
                    distance: hit.time_of_impact,
                })
        })
    }

    pub fn intersect_shape(
        &mut self,
        query: &ShapeOverlapQuery3D,
    ) -> Result<Vec<Entity>, PhysicsQueryError> {
        let call = "Physics.intersectShape";
        if !query.position.is_finite() {
            return Err(PhysicsQueryError::Origin {
                call,
                value: query.position,
            });
        }
        validate_collider_shape_3d(call, &query.shape)?;
        let shape = shape_3d(&query.shape, Vec3::ONE);
        let pose = Pose::from_translation(rapier_math::vector(query.position));
        self.with_query(&query.options, call, |pipeline| {
            let mut entities = pipeline
                .intersect_shape(pose, shape.as_ref())
                .map(|(_, collider)| Entity::from_u64(collider.user_data as u64))
                .collect::<Vec<_>>();
            entities.sort_by_key(|entity| (entity.index, entity.to_u64()));
            entities.dedup();
            entities
        })
    }
}
