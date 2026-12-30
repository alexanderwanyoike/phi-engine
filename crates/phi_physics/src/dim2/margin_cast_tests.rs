//! The exact margin cast hits a large polygon, also where the time of parry is too early.

use rapier2d::math::{Pose, Vector};
use rapier2d::parry::query::details::ShapeCastOptions;
use rapier2d::parry::query::QueryDispatcher;
use rapier2d::parry::shape::{Ball, Capsule, ConvexPolygon, Cuboid, Shape};

use super::margin_cast::{margin_dispatcher, Stop};

const MARGIN: f32 = 0.01;
const REACH: f32 = 0.5;
/// The distance query of parry has an error of 0.0012 at some places of the largest floor.
const MAX_ERROR: f32 = 0.2 * MARGIN;

#[test]
fn an_exact_cast_hits_the_top_of_a_large_polygon() {
    let shapes: [Box<dyn Shape>; 3] = [
        Box::new(Cuboid::new(Vector::new(0.25, REACH))),
        Box::new(Capsule::new_y(0.25, 0.25)),
        Box::new(Ball::new(REACH)),
    ];
    for half_size in [5.0, 40.0, 200.0] {
        let corners = [(-1.0, -0.1), (1.0, -0.1), (1.0, 0.1), (-1.0, 0.1)];
        let points = corners.map(|(x, y)| Vector::new(x * half_size, y));
        let floor = ConvexPolygon::from_convex_polyline(points.to_vec()).unwrap();
        for (index, shape) in shapes.iter().enumerate() {
            for up in 0..70 {
                for along in 0..36 {
                    let gap = 0.0101 + up as f32 * 0.0049;
                    // More of the places are near the edge of the floor.
                    let from_edge = 0.001 + half_size * (along as f32 / 36.0).powi(3);
                    let start = Vector::new(from_edge - half_size, 0.1 + REACH + gap);
                    let options = ShapeCastOptions {
                        target_distance: MARGIN,
                        stop_at_penetration: false,
                        max_time_of_impact: 1.5,
                        compute_impact_geometry_on_penetration: true,
                    };
                    let hit = margin_dispatcher(1.0, Stop::Exact)
                        .cast_shapes(
                            &Pose::from_translation(start),
                            Vector::NEG_Y,
                            &floor,
                            shape.as_ref(),
                            options,
                        )
                        .unwrap();
                    assert!(
                        hit.is_some_and(|hit| (hit.time_of_impact - gap + MARGIN).abs() < MAX_ERROR),
                        "a cast of shape {index} from {start} to a floor of {half_size} gives \
                         {hit:?} and not the time {}",
                        gap - MARGIN
                    );
                }
            }
        }
    }
}
