//! A 2D character on the faces of a polygon.

use phi_core::Vec2;
use phi_scene::{Collider2D, ColliderShape2D, MotionMode};

use super::platform_scene::{Gravity, Ride, MARGIN};
use super::wide_floor_tests::{reach, shapes};

const SPEED: f32 = 3.0;

fn polygon(ride: &mut Ride, position: Vec2, turn: f32, points: Vec<Vec2>) {
    let entity = ride.wall(position, 1.0, 1.0);
    ride.transform(entity).rotation = turn;
    let collider = ride.world.get_component_mut::<Collider2D>(entity).unwrap();
    collider.shape = ColliderShape2D::Polygon { points };
}

/// After the first slide, the move is parallel to the wall but for its rounding error.
#[test]
fn a_floating_character_keeps_its_way_along_a_large_polygon() {
    const HALF_LENGTH: f32 = 40.0;
    const MOVES: usize = 400;
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for shape in shapes() {
        for turn in [0.0_f32, 0.1, 0.5, 10.0, 30.0, 45.0, 60.0] {
            for angle in [20.0_f32, 45.0, 70.0, 89.0] {
                let into = Vec2::from_angle(turn.to_radians());
                let points = corners.map(|(x, y)| Vec2::new(x, y * HALF_LENGTH));
                let mut ride = Ride::with_no_platform();
                polygon(&mut ride, into * 3.0, turn.to_radians(), points.to_vec());
                let mut rider = ride.rider(&shape, Gravity::Never, 0.0);
                rider.settings.motion_mode = MotionMode::Floating;
                let start =
                    into * (2.0 - reach(&shape, -into) - MARGIN) - into.perp() * HALF_LENGTH * 0.8;
                ride.transform(rider.entity).position = start;
                let walk = into.rotate(Vec2::from_angle(angle.to_radians())) * SPEED;
                for _ in 0..MOVES {
                    rider.velocity = walk;
                    ride.move_rider(&mut rider);
                }
                let way = (rider.movement.position - start).dot(into.perp());
                let expected = walk.dot(into.perp()) * ride.dt * MOVES as f32;
                assert!(
                    way > expected * 0.99,
                    "{shape:?} goes {way} and not {expected} along a wall of {turn} degrees at \
                     {angle} degrees"
                );
            }
        }
    }
}
