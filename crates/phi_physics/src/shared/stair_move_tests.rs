//! How far a character goes in one move at a step.

use super::platform_scene::{Gravity, MARGIN};
use super::stair_scene::{climber, floor, stairs};
use super::wide_floor_tests::shapes;

const HEIGHT: f32 = 0.2;

/// The short move forward onto a step can be longer than a slow walk.
#[test]
fn a_slow_character_moves_further_than_its_walk_only_one_time_for_each_step() {
    let walk = 0.1;
    for shape in shapes() {
        for height in [HEIGHT, 1.0] {
            let mut ride = floor();
            stairs(&mut ride, 1, height);
            let mut rider = climber(&mut ride, &shape, Gravity::Always, walk, -0.2);
            let mut long_moves = Vec::new();
            for index in 0..600 {
                let before = ride.transform(rider.entity).position.x;
                ride.move_rider(&mut rider);
                let way = ride.transform(rider.entity).position.x - before;
                if way > walk * ride.dt + 1.0e-4 {
                    long_moves.push((index, way));
                }
            }
            let limit = usize::from(height == HEIGHT);
            // The walk to the step and the short move.
            let longest = walk * ride.dt + 2.0 * MARGIN + 1.0e-4;
            assert!(
                long_moves.len() <= limit && long_moves.iter().all(|(_, way)| *way < longest),
                "{shape:?} on a step of {height} has these long moves: {long_moves:?}"
            );
        }
    }
}

/// A round shape with gravity can slide back from the edge by a few millimetres.
#[test]
fn a_character_with_no_walk_does_not_go_onto_a_step() {
    for shape in shapes() {
        for gravity in [Gravity::InAir, Gravity::Always] {
            let mut ride = floor();
            stairs(&mut ride, 1, HEIGHT);
            let mut rider = climber(&mut ride, &shape, gravity, 1.0, 0.0);
            let max_step_height = std::mem::take(&mut rider.settings.max_step_height);
            for _ in 0..60 {
                ride.move_rider(&mut rider);
            }
            assert!(rider.movement.wall_normal.is_some());
            rider.settings.max_step_height = max_step_height;
            rider.walk = Some(0.0);
            let start = ride.transform(rider.entity).position;
            for _ in 0..60 {
                ride.move_rider(&mut rider);
            }
            let end = ride.transform(rider.entity).position;
            assert!(
                end.x < start.x + 1.0e-4
                    && end.y < start.y + 1.0e-4
                    && (end - start).length() < 0.01,
                "{shape:?} with gravity {gravity:?} moves from {start} to {end}"
            );
        }
    }
}

/// A slow character that goes up does not come over the edge in one move.
#[test]
fn a_step_does_not_lift_a_slow_character_in_a_jump() {
    let walk = 0.5;
    for shape in shapes() {
        for (jump, height) in [(1.0, 0.1), (1.0, 0.2), (2.0, 0.2), (2.0, 0.6), (4.0, 0.6)] {
            for start in 0..40 {
                let mut ride = floor();
                stairs(&mut ride, 1, height);
                let back = 0.3 - start as f32 * 0.013;
                let mut rider = climber(&mut ride, &shape, Gravity::InAir, walk, back);
                ride.move_rider(&mut rider);
                rider.velocity.y = jump;
                loop {
                    let before = ride.transform(rider.entity).position.y;
                    ride.move_rider(&mut rider);
                    if rider.velocity.y <= 0.0 {
                        break;
                    }
                    let rise = ride.transform(rider.entity).position.y - before;
                    assert!(
                        rise < jump * ride.dt + 0.002,
                        "{shape:?} from start {start} goes up by {rise} at a step of {height}"
                    );
                }
            }
        }
    }
}
