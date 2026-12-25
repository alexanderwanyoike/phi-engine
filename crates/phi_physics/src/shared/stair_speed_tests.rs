//! A character takes each step at each speed and step rate.

use super::platform_scene::{Gravity, HALF_HEIGHT, MARGIN};
use super::stair_scene::{climber, floor, stairs, DEPTH, EDGE, FLOOR};
use super::wide_floor_tests::shapes;

/// The time against a walk on a flat floor. The round end of a capsule takes the edge as a slope.
const LONGEST: f32 = 1.7;

#[test]
fn a_character_takes_steps_at_each_speed_and_step_rate() {
    for shape in shapes() {
        let is_ball = format!("{shape:?}").contains("{ radius: 0.5 }");
        for gravity in [Gravity::InAir, Gravity::Always] {
            for count in [1, 5] {
                for height in [0.1, 0.2, 0.3] {
                    for (walk, rate) in [
                        (0.5, 60.0),
                        (1.0, 60.0),
                        (1.0, 144.0),
                        (3.0, 144.0),
                        (6.0, 60.0),
                    ] {
                        let mut ride = floor();
                        ride.dt = 1.0 / rate;
                        stairs(&mut ride, count, height);
                        let mut rider = climber(&mut ride, &shape, gravity, walk, 0.0137);
                        if is_ball {
                            // The place for the character is further from the first touch of a
                            // large round shape.
                            rider.settings.min_step_width = 0.15;
                        }
                        let start = ride.transform(rider.entity).position;
                        let end = EDGE + (count - 1) as f32 * DEPTH + 0.3;
                        let top = FLOOR + count as f32 * height + HALF_HEIGHT + MARGIN;
                        let steps = (end - start.x) / walk * rate * LONGEST;
                        for _ in 0..steps as usize {
                            ride.move_rider(&mut rider);
                        }
                        let position = ride.transform(rider.entity).position;
                        assert!(
                            position.x > end && (position.y - top).abs() < MARGIN,
                            "{shape:?} with gravity {gravity:?} at {walk} and {rate} steps for \
                             each second is at {position} on {count} steps of {height}"
                        );
                    }
                }
            }
        }
    }
}
