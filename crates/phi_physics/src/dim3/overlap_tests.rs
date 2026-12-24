//! A 3D character that starts in a collider comes out of it, also while it moves.

use std::f32::consts::PI;

use phi_core::{Quat, Vec3, World};

use super::character_scene::{simulate, spawn_box, Run, EDGE, START, WALK_SPEED, WALL_HEIGHT};
use super::wide_floor_tests::{reach, shapes};

/// Half the height of each character shape.
const HALF_HEIGHT: f32 = 0.5;
/// The margin is 0.01.
const NEARLY_THE_MARGIN: f32 = 0.0095;

#[test]
fn a_character_that_moves_comes_out_of_a_floor_in_one_move() {
    for shape in shapes() {
        for depth in [0.04, 0.2] {
            for walk in [0.0, WALK_SPEED] {
                let run = Run {
                    shape: shape.clone(),
                    start: START.with_y(HALF_HEIGHT - depth),
                    walk,
                    gravity_on_floor: true,
                    steps: 1,
                    ..Run::default()
                };
                let trace = simulate(|_| {}, Quat::IDENTITY, run);
                let gap = trace[0].position.y - HALF_HEIGHT;
                assert!(
                    gap > NEARLY_THE_MARGIN,
                    "{shape:?} at a depth of {depth} and a walk of {walk} has a gap of {gap}"
                );
            }
        }
    }
}

#[test]
fn a_character_that_walks_into_a_wall_comes_out_of_it_in_one_move() {
    for shape in shapes() {
        for depth in [0.04, 0.2] {
            let touch = EDGE - reach(&shape, Vec3::X);
            let run = Run {
                shape: shape.clone(),
                start: START.with_x(touch + depth),
                walk: WALK_SPEED,
                gravity_on_floor: true,
                steps: 1,
                ..Run::default()
            };
            let wall = |world: &mut World| {
                let center = Vec3::new(EDGE + 1.0, WALL_HEIGHT / 2.0, 0.0);
                let half_extents = Vec3::new(1.0, WALL_HEIGHT / 2.0, 4.0);
                spawn_box(world, Quat::IDENTITY, center, half_extents, 0.0);
            };
            let gap = touch - simulate(wall, Quat::IDENTITY, run)[0].position.x;
            assert!(
                gap > NEARLY_THE_MARGIN,
                "{shape:?} at a depth of {depth} has a gap of {gap}"
            );
        }
    }
}

#[test]
fn one_move_pushes_a_character_out_by_at_most_a_quarter_of_its_height() {
    for shape in shapes() {
        let run = Run {
            shape: shape.clone(),
            start: START.with_y(HALF_HEIGHT - 0.4),
            gravity_on_floor: true,
            steps: 2,
            ..Run::default()
        };
        let trace = simulate(|_| {}, Quat::IDENTITY, run);
        let height = trace[0].position.y;
        assert!(
            (height - 0.35).abs() < 0.001,
            "{shape:?} comes to {height} in the first move"
        );
        assert!(trace[1].position.y - HALF_HEIGHT > NEARLY_THE_MARGIN);
    }
}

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

/// Two walls that meet in a corner push the character to two sides.
#[test]
fn a_character_comes_out_of_two_walls() {
    for shape in shapes() {
        let depth = 0.04;
        let touch = EDGE - reach(&shape, Vec3::X);
        let run = Run {
            shape: shape.clone(),
            start: Vec3::new(touch + depth, START.y, touch + depth),
            walk: WALK_SPEED,
            gravity_on_floor: true,
            steps: 1,
            ..Run::default()
        };
        let walls = |world: &mut World| {
            let half_extents = Vec3::new(1.0, WALL_HEIGHT / 2.0, 4.0);
            let center = Vec3::new(EDGE + 1.0, WALL_HEIGHT / 2.0, 0.0);
            for turn in [0.0, -PI / 2.0].map(Quat::from_rotation_y) {
                spawn_box(world, turn, center, half_extents, 0.0);
            }
        };
        let position = simulate(walls, Quat::IDENTITY, run)[0].position;
        assert!(
            touch - position.x.max(position.z) > NEARLY_THE_MARGIN,
            "{shape:?} comes to {position}"
        );
    }
}
