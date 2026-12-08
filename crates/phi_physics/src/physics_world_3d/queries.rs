use phi_core::{Entity, Vec3, World};
use phi_scene::CollisionLayerNames;
use rapier3d::geometry::{Collider, ColliderHandle, Ray};
use rapier3d::parry::partitioning::{Bvh, BvhBuildStrategy};
use rapier3d::pipeline::{QueryFilter, QueryPipeline};

use super::PhysicsWorld3D;
use crate::{rapier_math, PhysicsQueryError, RayHit3D, RayQuery3D};

impl PhysicsWorld3D {
    /// Synchronizes scene edits before scripts can query them.
    pub fn prepare_queries(&mut self, world: &World) {
        self.sync(world);
        self.rapier
            .bodies
            .propagate_modified_body_positions_to_colliders(&mut self.rapier.colliders);
    }

    pub fn intersect_ray(
        &mut self,
        query: &RayQuery3D,
        layers: &CollisionLayerNames,
    ) -> Result<Option<RayHit3D>, PhysicsQueryError> {
        let direction = query.unit_direction()?;
        let mask = query
            .options
            .mask
            .as_ref()
            .map(|names| layers.bits(names))
            .transpose()
            .map_err(|name| PhysicsQueryError::UnknownLayer(name.to_owned()))?
            .unwrap_or(u32::MAX);
        let predicate = |_: ColliderHandle, collider: &Collider| {
            collider.collision_groups().memberships.bits() & mask != 0
                && !query
                    .options
                    .exclude
                    .contains(&Entity::from_u64(collider.user_data as u64))
        };
        let mut filter = QueryFilter::default().predicate(&predicate);
        if !query.options.include_sensors {
            filter = filter.exclude_sensors();
        }
        // The simulation broad phase also tracks collision pairs. Queries must not change it.
        let bvh = self.query_bvh.get_or_insert_with(|| {
            Bvh::from_iter(
                BvhBuildStrategy::Binned,
                self.rapier
                    .colliders
                    .iter()
                    .filter_map(|(handle, collider)| {
                        collider
                            .is_enabled()
                            .then(|| (handle.into_raw_parts().0 as usize, collider.compute_aabb()))
                    }),
            )
        });
        let pipeline = QueryPipeline {
            dispatcher: self.rapier.narrow_phase.query_dispatcher(),
            bvh,
            bodies: &self.rapier.bodies,
            colliders: &self.rapier.colliders,
            filter,
        };
        let ray = Ray::new(
            rapier_math::vector(query.from),
            rapier_math::vector(direction),
        );
        Ok(pipeline
            .cast_ray_and_get_normal(&ray, query.max_distance, true)
            .map(|(handle, hit)| RayHit3D {
                entity: Entity::from_u64(self.rapier.colliders[handle].user_data as u64),
                point: query.from + direction * hit.time_of_impact,
                normal: Vec3::from_array(hit.normal.to_array()),
                distance: hit.time_of_impact,
            }))
    }
}
