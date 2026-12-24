//! A 3D character that starts in a collider comes out of it, also while it moves.

use phi_core::{Quat, Vec3, World};

use super::character_scene::{simulate, spawn_box, Run, START};
use super::wide_floor_tests::{reach, shapes};

/// Half the height of each character shape.
const HALF_HEIGHT: f32 = 0.5;

#[test]
fn a_push_out_of_a_floor_never_goes_into_a_thin_ceiling() {
    for shape in shapes() {
        for depth in [0.04, 0.12, 0.2] {
            for space in [0.005, 0.02, 0.05] {
                for gravity_on_floor in [false, true] {
                    let ceiling = 2.0 * HALF_HEIGHT - depth + space;
                    let run = Run {
                        shape: shape.clone(),
                        start: START.with_y(HALF_HEIGHT - depth),
                        gravity_on_floor,
                        steps: 30,
                        ..Run::default()
                    };
                    let thin = |world: &mut World| {
                        let half_extents = Vec3::new(3.0, 0.05, 3.0);
                        let center = Vec3::Y * (ceiling + half_extents.y);
                        spawn_box(world, Quat::IDENTITY, center, half_extents, 0.0);
                    };
                    for step in simulate(thin, Quat::IDENTITY, run) {
                        assert!(
                            step.position.y + HALF_HEIGHT < ceiling + 1.0e-4,
                            "{shape:?} at a depth of {depth} below a ceiling at {ceiling} goes to {}",
                            step.position
                        );
                    }
                }
            }
        }
    }
}

/// The contact query of parry gives a wrong depth for a box that is much larger than the shape.
#[test]
fn a_character_with_no_velocity_stays_on_a_large_slope() {
    let tilt = 10.0_f32.to_radians();
    let normal = Quat::from_rotation_z(tilt) * Vec3::Y;
    for shape in shapes() {
        for half_size in [100.0, 200.0, 1000.0] {
            for place in (0..100).map(|index| index as f32 * 0.61 - 30.0) {
                let top = Vec3::Y * 40.0;
                let along = Quat::from_rotation_z(tilt) * Vec3::X * place;
                let start = top + along + Vec3::Y * (reach(&shape, normal) + 0.01) / normal.y;
                let slope = |world: &mut World| {
                    let half_extents = Vec3::new(half_size, 0.5, half_size);
                    let center = top - normal * half_extents.y;
                    spawn_box(world, Quat::IDENTITY, center, half_extents, tilt);
                };
                let run = Run {
                    shape: shape.clone(),
                    start,
                    steps: 3,
                    ..Run::default()
                };
                for step in simulate(slope, Quat::IDENTITY, run) {
                    assert!(
                        step.position.abs_diff_eq(start, 0.002),
                        "{shape:?} on a slope of half size {half_size} goes from {start} to {}",
                        step.position
                    );
                }
            }
        }
    }
}
