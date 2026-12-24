//! A shape cast of a script against small and large boxes.

use phi_core::{Quat, Transform3D, Vec3, World};
use phi_scene::{Collider3D, ColliderShape3D};

use super::wide_floor_tests::{reach, shapes};
use crate::{PhysicsWorld3D, QueryOptions3D, RayHit3D, RayQuery3D, ShapeCastQuery3D};

/// A world with one box at the origin.
struct Scene {
    physics: PhysicsWorld3D,
    half_extents: Vec3,
    rotation: Quat,
}

impl Scene {
    fn new(half_extents: Vec3, rotation: Quat) -> Self {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert_component(
            entity,
            Transform3D {
                rotation,
                ..Default::default()
            },
        );
        world.insert_component(
            entity,
            Collider3D {
                shape: ColliderShape3D::Box { half_extents },
                ..Default::default()
            },
        );
        let mut physics = PhysicsWorld3D::default();
        physics.prepare_queries(&world);
        Self {
            physics,
            half_extents,
            rotation,
        }
    }

    fn floor(half_size: f32, tilt: f32) -> Self {
        let rotation = Quat::from_rotation_z(tilt.to_radians());
        Self::new(Vec3::new(half_size, 0.5, half_size), rotation)
    }

    /// The center of a shape with `gap` between it and the top of the box. The shape is nearest
    /// at `place` along the box.
    fn above(&self, shape: &ColliderShape3D, place: Vec3, gap: f32) -> Vec3 {
        let normal = self.rotation * Vec3::Y;
        self.rotation * place + normal * (self.half_extents.y + reach(shape, normal) + gap)
    }

    fn cast(
        &mut self,
        shape: &ColliderShape3D,
        from: Vec3,
        direction: Vec3,
        max_distance: f32,
    ) -> Option<RayHit3D> {
        let query = ShapeCastQuery3D {
            shape: shape.clone(),
            ray: RayQuery3D {
                from,
                direction,
                max_distance,
                options: QueryOptions3D::default(),
            },
        };
        self.physics.cast_shape("test", &query).unwrap()
    }
}

/// Directions along the top of a box.
fn along() -> impl Iterator<Item = Vec3> {
    (0..12).map(|index| Quat::from_rotation_y(index as f32 * 0.55) * Vec3::X)
}

fn places() -> impl Iterator<Item = Vec3> {
    (0..10).map(|index| Vec3::new(index as f32 * 0.0137 - 0.3, 0.0, index as f32 * 0.021))
}

fn assert_a_start_inside_gives_0(half_size: f32) {
    let mut scene = Scene::floor(half_size, 0.0);
    for shape in shapes() {
        for place in places() {
            let from = scene.above(&shape, place, -0.1);
            for direction in along().chain([Vec3::Y, Vec3::NEG_Y]) {
                let hit = scene.cast(&shape, from, direction, 5.0);
                let hit = hit.expect("the shape is in the box");
                assert_eq!(hit.distance, 0.0, "{shape:?} along {direction}");
                assert!(hit.normal.abs_diff_eq(Vec3::Y, 0.01), "{hit:?}");
            }
        }
    }
}

#[test]
fn a_cast_that_starts_in_a_box_gives_the_distance_0_in_each_direction() {
    assert_a_start_inside_gives_0(1.0);
}

#[test]
fn a_cast_along_a_floor_hits_it_only_if_the_shape_touches_it() {
    for half_size in [1.0, 200.0] {
        let mut scene = Scene::floor(half_size, 0.0);
        for shape in shapes() {
            for place in places() {
                for direction in along() {
                    let from = scene.above(&shape, place, 1.0e-5);
                    let hit = scene.cast(&shape, from, direction, 0.4);
                    assert!(hit.is_none(), "{shape:?} along {direction}: {hit:?}");
                }
            }
        }
    }
    // A round shape has only one point on the floor, and a float error decides its result.
    let mut scene = Scene::floor(1.0, 0.0);
    let flat = |shape: &ColliderShape3D| {
        matches!(
            shape,
            ColliderShape3D::Box { .. } | ColliderShape3D::Cylinder { .. }
        )
    };
    for shape in shapes().into_iter().filter(flat) {
        for place in places() {
            for direction in along() {
                let from = scene.above(&shape, place, 0.0);
                let hit = scene.cast(&shape, from, direction, 0.4);
                assert_eq!(hit.map(|hit| hit.distance), Some(0.0), "{shape:?}");
            }
        }
    }
}
