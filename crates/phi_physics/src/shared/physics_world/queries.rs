use phi_core::{Entity, World};

use super::super::dim::rapier::geometry::{Collider, ColliderHandle, Ray};
use super::super::dim::rapier::parry::partitioning::Bvh;
use super::super::dim::rapier::pipeline::{QueryFilter, QueryPipeline};
use super::super::dim::{rapier_math, Vect};
use super::super::ray_query::{PhysicsQueryError, QueryOptions, RayHit, RayQuery};
use super::PhysicsWorld;

impl PhysicsWorld {
    /// Synchronizes scene edits before scripts can query them.
    pub fn prepare_queries(&mut self, world: &World) {
        self.sync(world, super::super::body::KinematicSync::Teleport);
        self.rapier
            .bodies
            .propagate_modified_body_positions_to_colliders(&mut self.rapier.colliders);
    }

    /// `call` is the name of the call that the user wrote, for the errors.
    pub fn intersect_ray(
        &mut self,
        call: &'static str,
        query: &RayQuery,
    ) -> Result<Option<RayHit>, PhysicsQueryError> {
        let direction = query.unit_direction(call)?;
        self.with_query(&query.options, call, |pipeline| {
            let ray = Ray::new(
                rapier_math::vector(query.from),
                rapier_math::vector(direction),
            );
            pipeline
                .cast_ray_and_get_normal(&ray, query.max_distance, true)
                .map(|(handle, hit)| RayHit {
                    entity: Entity::from_u64(pipeline.colliders[handle].user_data as u64),
                    point: query.from + direction * hit.time_of_impact,
                    normal: Vect::from_array(hit.normal.to_array()),
                    distance: hit.time_of_impact,
                })
        })
    }

    pub(super) fn with_query<T>(
        &mut self,
        options: &QueryOptions,
        call: &'static str,
        run: impl FnOnce(QueryPipeline<'_>) -> T,
    ) -> Result<T, PhysicsQueryError> {
        let mask = options
            .mask
            .as_ref()
            .map(|names| self.query_layers.bits(names))
            .transpose()
            .map_err(|name| PhysicsQueryError::UnknownLayer {
                call,
                name: name.to_owned(),
            })?
            .unwrap_or(u32::MAX);
        let predicate = |_: ColliderHandle, collider: &Collider| {
            collider.collision_groups().memberships.bits() & mask != 0
                && !options
                    .exclude
                    .contains(&Entity::from_u64(collider.user_data as u64))
        };
        let mut filter = QueryFilter::default().predicate(&predicate);
        if !options.include_sensors {
            filter = filter.exclude_sensors();
        }
        Ok(run(self.query_pipeline(filter)))
    }
    pub(super) fn query_pipeline<'a>(&'a mut self, filter: QueryFilter<'a>) -> QueryPipeline<'a> {
        // The simulation broad phase also tracks collision pairs. Queries must not change it.
        let bvh = self.query_bvh.get_or_insert_with(|| {
            #[cfg(test)]
            {
                self.query_builds += 1;
            }
            let mut bvh = Bvh::new();
            for (handle, collider) in self.rapier.colliders.iter() {
                // The surface of a soft body has the model root as its entity, and no query of a
                // game sees cloth.
                if collider.is_enabled() && collider.deformable_mesh_ref().is_none() {
                    // Collider handles can have gaps after removal.
                    bvh.insert(collider.compute_aabb(), handle.into_raw_parts().0);
                }
            }
            bvh
        });
        QueryPipeline {
            dispatcher: self.rapier.narrow_phase.query_dispatcher(),
            bvh,
            bodies: &self.rapier.bodies,
            colliders: &self.rapier.colliders,
            filter,
        }
    }
}
