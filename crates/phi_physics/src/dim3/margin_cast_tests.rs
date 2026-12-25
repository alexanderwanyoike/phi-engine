//! The margin cast uses only a part of a large box. The faces of the cut are not on the box, so
//! no cast can hit them.

use rapier3d::math::{Pose, Rotation, Vector};
use rapier3d::parry::query::details::ShapeCastOptions;
use rapier3d::parry::query::{QueryDispatcher, ShapeCastHit};
use rapier3d::parry::shape::{Ball, Capsule, Cuboid, Cylinder, Shape};

use super::margin_cast::{margin_dispatcher, Stop};

const MARGIN: f32 = 0.01;
const HALF_SIZE: f32 = 200.0;
/// All shapes have this distance from their center to their bottom.
const REACH: f32 = 0.5;

fn shapes() -> [Box<dyn Shape>; 4] {
    [
        Box::new(Cuboid::new(Vector::new(0.25, REACH, 0.25))),
        Box::new(Capsule::new_y(0.25, 0.25)),
        Box::new(Ball::new(REACH)),
        Box::new(Cylinder::new(REACH, 0.25)),
    ]
}

/// A cast to a wide floor with its top at 0, from `start` with a time limit of `max_time`.
fn cast(
    shape: &dyn Shape,
    start: Vector,
    direction: Vector,
    max_time: f32,
) -> Option<ShapeCastHit> {
    let floor = Cuboid::new(Vector::new(HALF_SIZE, 0.5, HALF_SIZE));
    let options = ShapeCastOptions {
        target_distance: MARGIN,
        stop_at_penetration: false,
        max_time_of_impact: max_time + 1.0,
        compute_impact_geometry_on_penetration: true,
    };
    let pose = Pose::from_parts(start + Vector::Y * 0.5, Rotation::IDENTITY);
    margin_dispatcher(max_time, Stop::FromTouch)
        .cast_shapes(&pose, direction, &floor, shape, options)
        .unwrap()
}

fn directions(down: f32) -> impl Iterator<Item = Vector> {
    (0..16).map(move |index| {
        let angle = index as f32 * std::f32::consts::TAU / 16.0;
        Vector::new(
            angle.cos() * down.cos(),
            -down.sin(),
            angle.sin() * down.cos(),
        )
    })
}

#[test]
fn a_cast_never_hits_a_face_of_the_cut() {
    for shape in shapes() {
        for start in [Vector::ZERO, Vector::new(37.3, 0.0, -81.7)] {
            for gap in [-0.005, 0.0, 0.005, 0.0101, 0.5] {
                for down in [0.5_f32, 5.0, 30.0, 60.0, 90.0].map(f32::to_radians) {
                    for max_time in [0.004, 0.1, 5.0] {
                        for direction in directions(down) {
                            let from = start + Vector::Y * (REACH + gap);
                            let hit = cast(shape.as_ref(), from, direction, max_time);
                            let time = ((gap - MARGIN) / down.sin()).max(0.0);
                            // The times of parry have an error that is this distance.
                            let error = 0.002 / down.sin();
                            let matches = match hit {
                                Some(hit) => {
                                    (hit.time_of_impact - time).abs() < error
                                        && hit.normal1.abs_diff_eq(Vector::Y, 0.01)
                                }
                                None => time > 0.0 && time > max_time - error,
                            };
                            assert!(
                                matches,
                                "a cast along {direction} for {max_time} with a gap of {gap} \
                                 gives {hit:?} and not the time {time}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_real_edge_of_a_large_box_keeps_its_place() {
    let half_width = 0.25;
    let side = |x: f32| Vector::new(HALF_SIZE + x, 0.0, 12.0);
    for index in 1..20 {
        let distance = index as f32 * 0.05;
        let shape = Cuboid::new(Vector::new(half_width, REACH, half_width));
        let from = side(half_width + MARGIN + distance);
        let hit = cast(&shape, from, Vector::NEG_X, 2.0).expect("the cast hits the side");
        assert!(
            (hit.time_of_impact - distance).abs() < 1.0e-3
                && hit.normal1.abs_diff_eq(Vector::X, 1.0e-3),
            "a cast from {distance} gives {hit:?}"
        );
        // Nearer to the edge, the cast of parry can give a hit also with no cut.
        let beside = side(half_width + 0.02) + Vector::Y * (REACH + distance);
        let below = cast(&shape, beside, Vector::NEG_Y, 2.0);
        assert!(below.is_none(), "a cast beside the box gives {below:?}");
    }
}

/// Without its check, the exact cast hits the edge in about 30% of these casts.
#[test]
fn an_exact_cast_does_not_hit_an_edge_that_the_shape_passes() {
    let step = Cuboid::new(Vector::new(5.0, 0.1, 5.0));
    let half_extents = Vector::new(0.25, REACH, 0.25);
    let shape = Cuboid::new(half_extents);
    for beside in [0.0015, 0.003, 0.005, 0.0085, 0.012] {
        for index in 0..60 {
            let gap = 0.0101 + index as f32 * 0.005;
            let start = Vector::new(-5.0 - 0.25 - beside, 0.1 + REACH + gap, 0.3);
            let options = ShapeCastOptions {
                target_distance: MARGIN,
                stop_at_penetration: false,
                max_time_of_impact: 1.5,
                compute_impact_geometry_on_penetration: true,
            };
            let pose = Pose::from_parts(start, Rotation::IDENTITY);
            let hit = margin_dispatcher(0.5, Stop::Exact)
                .cast_shapes(&pose, Vector::NEG_Y, &step, &shape, options)
                .unwrap();
            assert!(
                hit.is_none(),
                "a cast from {gap} above and {beside} beside the edge gives {hit:?}"
            );
        }
    }
}
