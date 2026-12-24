//! A shape cast of a script against small and large rectangles.

use phi_core::{Transform2D, Vec2, World};
use phi_scene::{Collider2D, ColliderShape2D};

use super::wide_floor_tests::{reach, shapes};
use crate::{PhysicsWorld2D, QueryOptions2D, RayHit2D, RayQuery2D, ShapeCastQuery2D};

/// A world with one rectangle at the origin.
struct Scene {
    physics: PhysicsWorld2D,
    half_extents: Vec2,
    rotation: Vec2,
}

impl Scene {
    fn new(half_extents: Vec2, angle: f32) -> Self {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert_component(entity, Transform2D::default().with_rotation(angle));
        world.insert_component(
            entity,
            Collider2D {
                shape: ColliderShape2D::Rectangle { half_extents },
                ..Default::default()
            },
        );
        let mut physics = PhysicsWorld2D::default();
        physics.prepare_queries(&world);
        Self {
            physics,
            half_extents,
            rotation: Vec2::from_angle(angle),
        }
    }

    fn floor(half_size: f32, tilt: f32) -> Self {
        Self::new(Vec2::new(half_size, 0.5), tilt.to_radians())
    }

    /// The center of a shape with `gap` between it and the top of the rectangle. The shape is
    /// nearest at `place` along the rectangle.
    fn above(&self, shape: &ColliderShape2D, place: f32, gap: f32) -> Vec2 {
        let normal = self.rotation.rotate(Vec2::Y);
        self.rotation * place + normal * (self.half_extents.y + reach(shape, normal) + gap)
    }

    fn cast(
        &mut self,
        shape: &ColliderShape2D,
        from: Vec2,
        direction: Vec2,
        max_distance: f32,
    ) -> Option<RayHit2D> {
        let query = ShapeCastQuery2D {
            shape: shape.clone(),
            ray: RayQuery2D {
                from,
                direction,
                max_distance,
                options: QueryOptions2D::default(),
            },
        };
        self.physics.cast_shape("test", &query).unwrap()
    }
}

fn places() -> impl Iterator<Item = f32> {
    (0..40).map(|index| index as f32 * 0.0137 - 0.3)
}

fn assert_a_start_inside_gives_0(half_size: f32) {
    let mut scene = Scene::floor(half_size, 0.0);
    for shape in shapes() {
        for place in places() {
            let from = scene.above(&shape, place, -0.1);
            for direction in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let hit = scene.cast(&shape, from, direction, 5.0);
                let hit = hit.expect("the shape is in the rectangle");
                assert_eq!(hit.distance, 0.0, "{shape:?} along {direction}");
                assert!(hit.normal.abs_diff_eq(Vec2::Y, 0.01), "{hit:?}");
            }
        }
    }
}

#[test]
fn a_cast_that_starts_in_a_rectangle_gives_the_distance_0_in_each_direction() {
    assert_a_start_inside_gives_0(1.0);
}

#[test]
fn a_cast_along_a_floor_hits_it_only_if_the_shape_touches_it() {
    for half_size in [1.0, 200.0] {
        let mut scene = Scene::floor(half_size, 0.0);
        for shape in shapes() {
            for place in places() {
                for direction in [Vec2::X, Vec2::NEG_X] {
                    let from = scene.above(&shape, place, 1.0e-5);
                    let hit = scene.cast(&shape, from, direction, 0.4);
                    assert!(hit.is_none(), "{shape:?} along {direction}: {hit:?}");
                }
            }
        }
    }
    // A round shape has only one point on the floor, and a float error decides its result.
    let mut scene = Scene::floor(1.0, 0.0);
    let flat = |shape: &ColliderShape2D| matches!(shape, ColliderShape2D::Rectangle { .. });
    for shape in shapes().into_iter().filter(flat) {
        for place in places() {
            for direction in [Vec2::X, Vec2::NEG_X] {
                let from = scene.above(&shape, place, 0.0);
                let hit = scene.cast(&shape, from, direction, 0.4);
                assert_eq!(hit.map(|hit| hit.distance), Some(0.0), "{shape:?}");
            }
        }
    }
}
