//! A shape cast of a script against small and large rectangles.

use std::f32::consts::{FRAC_PI_2, PI};

use phi_core::{Transform2D, Vec2, World};
use phi_scene::{Collider2D, ColliderShape2D};

use super::wide_floor_tests::{reach, shapes};
use crate::{PhysicsWorld2D, QueryOptions2D, RayHit2D, RayQuery2D, ShapeCastQuery2D};

/// A world with one rectangle.
struct Scene {
    physics: PhysicsWorld2D,
    half_extents: Vec2,
    rotation: Vec2,
}

impl Scene {
    fn new(half_extents: Vec2, angle: f32) -> Self {
        Self::at(Vec2::ZERO, half_extents, angle)
    }

    fn at(position: Vec2, half_extents: Vec2, angle: f32) -> Self {
        let mut world = World::new();
        let entity = world.spawn();
        world.insert_component(
            entity,
            Transform2D::from_xy(position.x, position.y).with_rotation(angle),
        );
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

/// Casts down to the top of a large floor from different sides, over a way of up to `longest`.
fn assert_the_distance_is_exact(longest: f32, tolerance: f32) {
    for half_size in [40.0, 200.0, 1000.0] {
        for tilt in [0.0, 10.0, 45.0] {
            let mut scene = Scene::floor(half_size, tilt);
            for shape in shapes() {
                for down in [10.0_f32, 45.0, 90.0].map(f32::to_radians) {
                    for way in [0.002, 0.02, 0.2, 0.9].map(|part| part * longest) {
                        if way * down.cos() > half_size * 0.8 {
                            continue; // The way ends past the floor.
                        }
                        for (place, side) in places().zip([1.0, -1.0].into_iter().cycle()) {
                            let from = scene.above(&shape, place, way * down.sin());
                            let direction = scene
                                .rotation
                                .rotate(Vec2::new(side * down.cos(), -down.sin()));
                            let hit = scene.cast(&shape, from, direction, longest);
                            assert!(
                                hit.as_ref()
                                    .is_some_and(|hit| (hit.distance - way).abs() < tolerance),
                                "{shape:?} to a floor of half size {half_size} at {tilt} degrees: \
                                 the way is {way}, and the hit is {hit:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_cast_that_starts_in_a_large_rectangle_gives_the_distance_0_in_each_direction() {
    assert_a_start_inside_gives_0(200.0);
}

#[test]
fn a_cast_gives_the_exact_distance_to_a_large_floor() {
    assert_the_distance_is_exact(0.5, 0.005);
    assert_the_distance_is_exact(5.0, 0.01);
}

#[test]
fn a_long_cast_gives_the_exact_distance_to_a_large_floor() {
    assert_the_distance_is_exact(50.0, 0.02);
}

/// A script can use a very large distance for a cast with no limit.
#[test]
fn a_cast_with_no_limit_gives_the_exact_distance() {
    let mut scene = Scene::floor(200.0, 0.0);
    for shape in shapes() {
        for place in places() {
            let from = scene.above(&shape, place, 8.0);
            let hit = scene.cast(&shape, from, Vec2::NEG_Y, f32::MAX);
            assert!(
                hit.as_ref()
                    .is_some_and(|hit| (hit.distance - 8.0).abs() < 0.01),
                "{shape:?}: {hit:?}"
            );
        }
    }
}

/// The top of the scene is the long side of a wall here.
#[test]
fn a_cast_along_a_large_wall_hits_only_its_end() {
    let length = 200.0;
    for tilt in [0.0, 45.0] {
        let mut scene = Scene::floor(length, tilt);
        let direction = scene.rotation;
        for shape in shapes() {
            for place in places() {
                let beside = scene.above(&shape, place - 20.0, 0.03);
                let hit = scene.cast(&shape, beside, direction, 40.0);
                assert!(hit.is_none(), "{shape:?} beside the wall: {hit:?}");

                let to_shape = length + 3.0 + reach(&shape, -direction);
                let up = scene.rotation.rotate(Vec2::Y);
                let before = up * place * 0.5 - direction * to_shape;
                let hit = scene.cast(&shape, before, direction, 10.0);
                assert!(
                    hit.as_ref()
                        .is_some_and(|hit| (hit.distance - 3.0).abs() < 0.01),
                    "{shape:?} to the end of the wall: {hit:?}"
                );
            }
        }
    }
}

#[test]
fn a_cast_past_the_edge_of_a_large_rectangle_hits_nothing() {
    let half_size = 200.0;
    for tilt in [0.0, 45.0] {
        let mut scene = Scene::floor(half_size, tilt);
        let side = scene.rotation;
        let down = scene.rotation.rotate(Vec2::NEG_Y);
        for shape in shapes() {
            for place in places() {
                let start = |gap: f32| {
                    side * (half_size + reach(&shape, side) + gap) - down * (3.0 + place)
                };
                let past = scene.cast(&shape, start(0.03), down, 10.0);
                assert!(past.is_none(), "{shape:?} past the edge: {past:?}");
                let onto = scene.cast(&shape, start(-0.03), down, 10.0);
                assert!(onto.is_some(), "{shape:?} does not hit the edge");
            }
        }
    }
}

/// The nearest real side of the rectangle is its top.
#[test]
fn a_cast_that_starts_deep_in_a_large_rectangle_gives_the_normal_of_a_real_side() {
    for (half_size, shape) in [50.0, 200.0]
        .into_iter()
        .flat_map(|size| shapes().map(|shape| (size, shape)))
    {
        let mut scene = Scene::new(Vec2::splat(half_size), 0.0);
        for depth in [0.45, 0.95, 1.05, 1.5, 3.0, 20.0] {
            for place in places() {
                let from = scene.above(&shape, place, -depth);
                for direction in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                    let hit = scene.cast(&shape, from, direction, 0.1);
                    assert!(
                        hit.as_ref().is_some_and(
                            |hit| hit.distance == 0.0 && hit.normal.abs_diff_eq(Vec2::Y, 0.01)
                        ),
                        "{shape:?} at a depth of {depth} along {direction}: {hit:?}"
                    );
                }
            }
        }
    }
}

/// The turned axes of these rectangles have a small float error, so the shape is not fully parallel
/// to the side that it touches.
#[test]
fn a_cast_along_the_side_of_a_turned_rectangle_that_the_shape_touches_gives_0() {
    let shape = &shapes()[0];
    for (half_extents, turn, from, direction) in [
        (
            Vec2::new(1.0, 0.5),
            FRAC_PI_2,
            Vec2::new(-0.75, -0.35),
            Vec2::Y,
        ),
        (
            Vec2::new(1.0, 0.5),
            FRAC_PI_2,
            Vec2::new(-0.75, -0.35),
            Vec2::NEG_Y,
        ),
        (Vec2::new(3.0, 0.5), PI, Vec2::new(-1.16, 1.0), Vec2::X),
    ] {
        for position in [Vec2::ZERO, Vec2::new(-1.61, 0.0), Vec2::new(0.0, 4.23)] {
            let mut scene = Scene::at(position, half_extents, turn);
            let hit = scene.cast(shape, position + from, direction, 0.4);
            assert_eq!(
                hit.map(|hit| hit.distance),
                Some(0.0),
                "a turn of {turn} at {position} along {direction}"
            );
        }
    }
}

#[test]
fn a_long_cast_at_a_flat_angle_gives_the_exact_distance_to_a_thick_box() {
    let down = 5.0_f32.to_radians();
    for (half_size, tilt) in [(50.0, 0.0_f32), (200.0, 0.0), (200.0, 10.0)] {
        let mut scene = Scene::new(Vec2::splat(half_size), tilt.to_radians());
        let direction = scene.rotation.rotate(Vec2::new(down.cos(), -down.sin()));
        for shape in shapes() {
            for place in places() {
                for way in [1.0, 4.0, 40.0] {
                    let from = scene.above(&shape, place, way * down.sin());
                    for longest in [50.0, 1000.0, f32::MAX] {
                        let hit = scene.cast(&shape, from, direction, longest);
                        assert!(
                            hit.as_ref()
                                .is_some_and(|hit| (hit.distance - way).abs() < 0.02),
                            "{shape:?} to a box of half size {half_size} at {tilt} degrees: \
                             the way is {way}, and the hit is {hit:?}"
                        );
                    }
                }
            }
        }
    }
}

/// The 3D case of a sphere at 45 degrees, where the cast of parry stopped without a hit. The cast
/// of parry in 2D does not stop there, so these tests keep the two dimensions the same.
struct FortyFive {
    scene: Scene,
    shape: ColliderShape2D,
    from: Vec2,
    direction: Vec2,
    way: f32,
}

impl FortyFive {
    fn new() -> Self {
        let from = Vec2::new(f32::from_bits(0xc2b9_d734), f32::from_bits(0x3f97_6b2b));
        Self {
            scene: Scene::new(Vec2::new(1000.0, 0.5), 0.0),
            shape: ColliderShape2D::Circle { radius: 0.5 },
            from,
            direction: Vec2::new(f32::from_bits(0x3f35_04f3), f32::from_bits(0xbf35_04f3)),
            way: (from.y - 1.0) * std::f32::consts::SQRT_2,
        }
    }

    fn cast(&mut self, x: f32, longest: f32) -> Option<RayHit2D> {
        let from = self.from.with_x(x);
        self.scene.cast(&self.shape, from, self.direction, longest)
    }
}

#[test]
fn a_short_cast_at_45_degrees_hits_a_large_floor_near_its_end() {
    let mut case = FortyFive::new();
    let hit = case.cast(case.from.x, 0.268_741_64);
    assert!(
        hit.as_ref()
            .is_some_and(|hit| (hit.distance - 0.2587).abs() < 0.001),
        "{hit:?}"
    );
}

#[test]
fn short_casts_at_45_degrees_from_2000_places_hit_a_large_floor() {
    let mut case = FortyFive::new();
    let longest = case.way + 0.01;
    let misses: Vec<f32> = (0..2000)
        .map(|index| index as f32 * 0.1 - 100.0)
        .filter(|&x| {
            !case
                .cast(x, longest)
                .is_some_and(|hit| (hit.distance - case.way).abs() < 0.001)
        })
        .collect();
    assert!(
        misses.is_empty(),
        "{} misses, at x {misses:?}",
        misses.len()
    );
}

#[test]
fn casts_at_45_degrees_that_end_before_a_large_floor_hit_nothing() {
    let mut case = FortyFive::new();
    for longest in [case.way - 0.002, case.way * 0.5] {
        for index in 0..2000 {
            let x = index as f32 * 0.1 - 100.0;
            let hit = case.cast(x, longest);
            assert!(hit.is_none(), "x {x}, longest {longest}: {hit:?}");
        }
    }
}

#[test]
fn a_cast_up_or_along_from_a_very_small_gap_above_a_floor_hits_nothing() {
    for half_size in [1.0, 200.0] {
        let mut scene = Scene::floor(half_size, 0.0);
        for shape in shapes() {
            for place in places() {
                let from = scene.above(&shape, place, 5.0e-6);
                for direction in [Vec2::X, Vec2::NEG_X, Vec2::Y] {
                    let hit = scene.cast(&shape, from, direction, 0.4);
                    assert!(hit.is_none(), "{shape:?} along {direction}: {hit:?}");
                }
            }
        }
    }
}
