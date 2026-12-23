use phi_core::Entity;

use super::super::dim::rapier::math::Pose;
use super::super::dim::rapier::parry::query::ShapeCastOptions;
use super::super::dim::{self, rapier_math, validate_shape, Vect};
use super::super::ray_query::{PhysicsQueryError, RayHit};
use super::super::shape_query::{ShapeCastQuery, ShapeOverlapQuery};
use super::PhysicsWorld;

impl PhysicsWorld {
    pub fn cast_shape(
        &mut self,
        query: &ShapeCastQuery,
    ) -> Result<Option<RayHit>, PhysicsQueryError> {
        let call = dim::CAST_SHAPE;
        let direction = query.ray.unit_direction(call)?;
        validate_shape(call, &query.shape)?;
        let shape = dim::shape(&query.shape, Vect::ONE);
        let pose = Pose::from_translation(rapier_math::vector(query.ray.from));
        self.with_query(&query.ray.options, call, |pipeline| {
            pipeline
                .cast_shape(
                    &pose,
                    rapier_math::vector(direction),
                    shape.as_ref()?.as_ref(),
                    ShapeCastOptions {
                        max_time_of_impact: query.ray.max_distance,
                        compute_impact_geometry_on_penetration: true,
                        ..Default::default()
                    },
                )
                .map(|(handle, hit)| RayHit {
                    entity: Entity::from_u64(pipeline.colliders[handle].user_data as u64),
                    point: Vect::from_array(hit.witness1.to_array()),
                    normal: Vect::from_array(hit.normal1.to_array()),
                    distance: hit.time_of_impact,
                })
        })
    }

    pub fn intersect_shape(
        &mut self,
        query: &ShapeOverlapQuery,
    ) -> Result<Vec<Entity>, PhysicsQueryError> {
        let call = dim::INTERSECT_SHAPE;
        if !query.position.is_finite() {
            return Err(PhysicsQueryError::Origin {
                call,
                value: query.position,
            });
        }
        validate_shape(call, &query.shape)?;
        let shape = dim::shape(&query.shape, Vect::ONE);
        let pose = Pose::from_translation(rapier_math::vector(query.position));
        self.with_query(&query.options, call, |pipeline| {
            let Some(shape) = &shape else {
                return Vec::new();
            };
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
