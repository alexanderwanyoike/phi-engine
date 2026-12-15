use phi_core::{Entity, Vec3, World};
use rapier3d::geometry::{Collider, ColliderHandle, Ray};
use rapier3d::parry::partitioning::Bvh;
use rapier3d::pipeline::{QueryFilter, QueryPipeline};

use super::PhysicsWorld3D;
use crate::{rapier_math, PhysicsQueryError, QueryOptions3D, RayHit3D, RayQuery3D};

impl PhysicsWorld3D {
    /// Synchronizes scene edits before scripts can query them.
    pub fn prepare_queries(&mut self, world: &World) {
        self.sync(world, crate::body_3d::KinematicSync::Teleport);
        self.rapier
            .bodies
            .propagate_modified_body_positions_to_colliders(&mut self.rapier.colliders);
    }

    pub fn intersect_ray(
        &mut self,
        query: &RayQuery3D,
    ) -> Result<Option<RayHit3D>, PhysicsQueryError> {
        let direction = query.unit_direction("Physics.intersectRay")?;
        self.with_query(&query.options, "Physics.intersectRay", |pipeline| {
            let ray = Ray::new(
                rapier_math::vector(query.from),
                rapier_math::vector(direction),
            );
            pipeline
                .cast_ray_and_get_normal(&ray, query.max_distance, true)
                .map(|(handle, hit)| RayHit3D {
                    entity: Entity::from_u64(pipeline.colliders[handle].user_data as u64),
                    point: query.from + direction * hit.time_of_impact,
                    normal: Vec3::from_array(hit.normal.to_array()),
                    distance: hit.time_of_impact,
                })
        })
    }

    pub(super) fn with_query<T>(
        &mut self,
        options: &QueryOptions3D,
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
                if collider.is_enabled() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::QueryOptions3D;
    use phi_core::Transform3D;
    use phi_scene::Collider3D;

    #[test]
    fn a_world_without_project_settings_uses_default_layer_names() {
        let mut world = World::new();
        let wall = world.spawn();
        world.insert_component(wall, Transform3D::from_xyz(2.0, 0.0, 0.0));
        world.insert_component(wall, Collider3D::default());
        let mut physics = PhysicsWorld3D::default();
        physics.prepare_queries(&world);
        let query = RayQuery3D {
            from: Vec3::ZERO,
            direction: Vec3::X,
            max_distance: 10.0,
            options: QueryOptions3D {
                mask: Some(vec!["default".to_owned()]),
                ..Default::default()
            },
        };
        assert_eq!(physics.intersect_ray(&query).unwrap().unwrap().entity, wall);
    }

    #[test]
    fn queries_reuse_the_tree_until_a_collider_moves_or_leaves() {
        let mut world = World::new();
        let wall = world.spawn();
        world.insert_component(wall, Transform3D::from_xyz(2.0, 0.0, 0.0));
        world.insert_component(wall, Collider3D::default());
        let mut physics = PhysicsWorld3D::default();
        let mut ray = RayQuery3D {
            from: Vec3::ZERO,
            direction: Vec3::X,
            max_distance: 5.0,
            options: QueryOptions3D::default(),
        };
        physics.prepare_queries(&world);
        assert_eq!(physics.intersect_ray(&ray).unwrap().unwrap().entity, wall);
        physics.prepare_step(&mut world);
        physics.step(&mut world);
        physics.prepare_queries(&world);
        assert_eq!(physics.intersect_ray(&ray).unwrap().unwrap().entity, wall);
        assert_eq!(physics.query_builds, 1);

        world.insert_component(wall, Transform3D::from_xyz(2.0, 8.0, 0.0));
        physics.prepare_queries(&world);
        assert_eq!(physics.intersect_ray(&ray).unwrap(), None);
        ray.from.y = 8.0;
        assert_eq!(physics.intersect_ray(&ray).unwrap().unwrap().entity, wall);
        assert_eq!(physics.query_builds, 2);

        world.remove_component::<Collider3D>(wall);
        physics.prepare_queries(&world);
        assert_eq!(physics.intersect_ray(&ray).unwrap(), None);
        assert_eq!(physics.query_builds, 3);
    }

    #[test]
    fn a_query_between_fixed_and_script_sync_cannot_cache_the_old_pose() {
        let mut world = World::new();
        let wall = world.spawn();
        world.insert_component(wall, Collider3D::default());
        let mut physics = PhysicsWorld3D::default();
        physics.prepare_queries(&world);
        world.insert_component(wall, Transform3D::from_xyz(2.0, 8.0, 0.0));
        physics.prepare_step(&mut world);
        let ray = RayQuery3D {
            from: Vec3::Y * 8.0,
            direction: Vec3::X,
            max_distance: 5.0,
            options: QueryOptions3D::default(),
        };
        let _ = physics.intersect_ray(&ray).unwrap();
        physics.prepare_queries(&world);
        assert_eq!(
            physics.intersect_ray(&ray).unwrap().map(|hit| hit.entity),
            Some(wall)
        );
    }

    #[test]
    fn the_cached_tree_follows_a_dynamic_body_and_its_child_collider() {
        use phi_scene::{set_parent, Body, BodyKind, KeepTransform};
        let mut world = World::new();
        let parent = world.spawn();
        world.insert_component(parent, Transform3D::from_xyz(2.0, 0.0, 0.0));
        world.insert_component(
            parent,
            Body {
                kind: BodyKind::Dynamic,
                ..Body::default()
            },
        );
        let child = world.spawn();
        world.insert_component(child, Transform3D::default());
        world.insert_component(child, Collider3D::default());
        set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
        let mut physics = PhysicsWorld3D::default();
        let mut ray = RayQuery3D {
            from: Vec3::ZERO,
            direction: Vec3::X,
            max_distance: 5.0,
            options: QueryOptions3D::default(),
        };
        physics.prepare_queries(&world);
        assert_eq!(physics.intersect_ray(&ray).unwrap().unwrap().entity, child);
        for _ in 0..60 {
            physics.step(&mut world);
        }
        physics.prepare_queries(&world);
        assert_eq!(physics.intersect_ray(&ray).unwrap(), None);
        ray.from.y = physics.body(parent).unwrap().translation().y;
        assert_eq!(physics.intersect_ray(&ray).unwrap().unwrap().entity, child);
        world.insert_component(child, Transform3D::from_xyz(0.0, 3.0, 0.0));
        physics.prepare_queries(&world);
        ray.from.y += 3.0;
        assert_eq!(physics.intersect_ray(&ray).unwrap().unwrap().entity, child);
        assert_eq!(physics.query_builds, 3);
    }
}
