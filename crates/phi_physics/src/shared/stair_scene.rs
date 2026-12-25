//! Stairs for the tests that 2D and 3D share.

use phi_core::Entity;

use super::dim::{ColliderShape, Vect};
use super::platform_scene::{Gravity, Ride, Rider, HALF_HEIGHT};

/// The front of the first stair.
pub(super) const EDGE: f32 = 1.0;
pub(super) const DEPTH: f32 = 0.4;
/// The top of the floor.
pub(super) const FLOOR: f32 = HALF_HEIGHT;

pub(super) fn floor() -> Ride {
    let mut ride = Ride::with_no_platform();
    ride.wall(Vect::ZERO, 20.0, HALF_HEIGHT);
    ride
}

/// Each stair goes on below the next stair.
pub(super) fn stairs(ride: &mut Ride, count: usize, height: f32) -> Vec<Entity> {
    (0..count)
        .map(|index| {
            let center = Vect::X * (EDGE + index as f32 * DEPTH + 5.0)
                + Vect::Y * (FLOOR + (index as f32 + 0.5) * height);
            ride.wall(center, 5.0, height / 2.0)
        })
        .collect()
}

/// A character that stands 0.6 before the first stair, and `back` further away.
pub(super) fn climber(
    ride: &mut Ride,
    shape: &ColliderShape,
    gravity: Gravity,
    walk: f32,
    back: f32,
) -> Rider {
    let mut rider = ride.rider(shape, gravity, EDGE - 0.6 - back);
    rider.walk = Some(walk);
    rider
}
