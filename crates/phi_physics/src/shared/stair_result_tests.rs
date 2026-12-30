//! What a move onto a step gives the script.

use super::dim::Vect;
use super::platform_scene::{Gravity, Ride, HALF_HEIGHT};
use super::stair_scene::{climber, floor, stairs};
use super::wide_floor_tests::shapes;

#[test]
fn a_step_is_no_wall_and_keeps_the_velocity() {
    for shape in shapes() {
        for walk in [1.0, 3.0] {
            let mut ride = floor();
            let step = stairs(&mut ride, 1, 0.2)[0];
            let mut rider = climber(&mut ride, &shape, Gravity::InAir, walk, 0.0);
            let mut is_hit = false;
            for index in 0..(1.2 / walk * 60.0) as usize {
                ride.move_rider(&mut rider);
                let movement = &rider.movement;
                let hits_step = movement.collisions.iter().any(|hit| hit.entity == step);
                assert!(
                    movement.wall_normal.is_none() && rider.velocity.x == walk,
                    "{shape:?} at {walk} has a wall in step {index}: {movement:?}"
                );
                assert!(
                    !hits_step || is_hit || rider.is_on_floor(),
                    "{shape:?} at {walk} has no floor in step {index}: {movement:?}"
                );
                is_hit |= hits_step;
            }
            assert!(is_hit, "{shape:?} at {walk} did not report the step");
        }
    }
}

/// A float error can put the character below the level of the next floor.
#[test]
fn the_seam_of_two_level_floors_is_no_wall() {
    for shape in shapes() {
        for walk in [0.5, 2.0, 5.0] {
            for start in 0..60 {
                let mut ride = Ride::with_no_platform();
                ride.wall(Vect::X * -9.0, 10.0, HALF_HEIGHT);
                ride.wall(Vect::X * 5.0, 4.0, HALF_HEIGHT);
                let mut rider = ride.rider(&shape, Gravity::InAir, start as f32 * 0.0137);
                rider.walk = Some(walk);
                for index in 0..(2.0 / walk * 60.0) as usize {
                    ride.move_rider(&mut rider);
                    assert!(
                        rider.movement.wall_normal.is_none() && rider.velocity.x == walk,
                        "{shape:?} at {walk} from start {start} has a wall in step {index}: {:?}",
                        rider.movement
                    );
                }
            }
        }
    }
}
