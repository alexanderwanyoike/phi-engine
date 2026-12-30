//! A character takes a step also when it walks nearly along the edge.

use phi_core::{Quat, Vec3};

use super::platform_scene::{Gravity, HALF_HEIGHT, MARGIN};
use super::stair_scene::{climber, floor, stairs, EDGE, FLOOR};
use super::wide_floor_tests::shapes;

const HEIGHT: f32 = 0.2;

#[test]
fn a_character_takes_a_step_at_each_angle() {
    for shape in shapes() {
        for (speed, rate) in [(0.5, 60.0), (1.0, 60.0), (3.0, 60.0), (3.0, 144.0)] {
            for angle in [30.0_f32, 45.0, 60.0, 70.0, 80.0] {
                let mut ride = floor();
                ride.dt = 1.0 / rate;
                stairs(&mut ride, 1, HEIGHT);
                let direction = Quat::from_rotation_y(-angle.to_radians()) * Vec3::X;
                let mut rider =
                    climber(&mut ride, &shape, Gravity::InAir, speed * direction.x, -0.1);
                ride.transform(rider.entity).position.z = -3.0;
                // The floor and the step end at 4.
                let steps = 6.0 / (speed * direction.z) * rate;
                let is_up = (0..steps as usize).any(|_| {
                    rider.velocity.z = speed * direction.z;
                    ride.move_rider(&mut rider);
                    let top = FLOOR + HEIGHT + HALF_HEIGHT + MARGIN;
                    let position = rider.movement.position;
                    position.x > EDGE && (position.y - top).abs() < MARGIN
                });
                assert!(
                    is_up,
                    "{shape:?} at {speed}, {rate} steps for each second and {angle} degrees is at {}",
                    rider.movement.position
                );
            }
        }
    }
}
