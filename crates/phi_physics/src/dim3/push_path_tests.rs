//! The other colliders limit the push of a 3D character out of a collider.

use std::f32::consts::PI;

use phi_core::{Quat, Vec3, World};

use super::character_scene::{
    simulate, slope, slope_height, spawn_box, Run, EDGE, SLOPE_30, SLOPE_60, START,
};
use super::wide_floor_tests::{reach, shapes};

const HALF_HEIGHT: f32 = 0.5;
const DEPTH: f32 = 0.04;
/// The margin is 0.01.
const NEARLY_THE_MARGIN: f32 = 0.0095;

fn normal_of(angle: f32) -> Vec3 {
    Quat::from_rotation_z(angle) * Vec3::Y
}

#[test]
fn a_character_in_a_floor_and_a_ceiling_goes_no_deeper_into_them() {
    for shape in shapes() {
        for (floor_depth, ceiling_depth) in [(0.12, 0.02), (0.02, 0.06), (0.04, 0.04)] {
            for gravity_on_floor in [false, true] {
                let start = START.with_y(HALF_HEIGHT - floor_depth);
                let run = Run {
                    shape: shape.clone(),
                    start,
                    gravity_on_floor,
                    steps: 30,
                    ..Run::default()
                };
                let ceiling = |world: &mut World| {
                    let half_extents = Vec3::new(3.0, 0.05, 3.0);
                    let bottom = start.y + HALF_HEIGHT - ceiling_depth;
                    let center = Vec3::Y * (bottom + half_extents.y);
                    spawn_box(world, Quat::IDENTITY, center, half_extents, 0.0);
                };
                for step in simulate(ceiling, Quat::IDENTITY, run) {
                    assert!(
                        (step.position.y - start.y).abs() < 0.01,
                        "{shape:?} at {floor_depth} in the floor and {ceiling_depth} in the \
                         ceiling goes from {start} to {}",
                        step.position
                    );
                }
            }
        }
    }
}

#[test]
fn a_character_comes_up_out_of_a_v_of_two_slopes_in_one_move() {
    for shape in shapes() {
        for gravity_on_floor in [false, true] {
            let bottom = Vec3::X * EDGE;
            let normals = [SLOPE_60, -SLOPE_60].map(normal_of);
            let reach = reach(&shape, normals[0]);
            let run = Run {
                shape: shape.clone(),
                start: bottom + Vec3::Y * (reach - DEPTH) / normals[0].y,
                gravity_on_floor,
                steps: 1,
                ..Run::default()
            };
            let two_slopes = |world: &mut World| {
                slope(world, Quat::IDENTITY, bottom, SLOPE_60);
                slope(world, Quat::from_rotation_y(PI), -bottom, SLOPE_60);
            };
            let position = simulate(two_slopes, Quat::IDENTITY, run)[0].position;
            for normal in normals {
                let gap = (position - bottom).dot(normal) - reach;
                assert!(
                    gap > 0.0,
                    "{shape:?} comes to {position} with a gap of {gap}"
                );
            }
        }
    }
}

#[test]
fn a_character_on_the_floor_comes_out_of_a_wall_that_leans_over_it() {
    for shape in shapes() {
        for lean in [5.0_f32, 30.0] {
            for gravity_on_floor in [false, true] {
                let angle = PI / 2.0 + lean.to_radians();
                let normal = normal_of(angle);
                let foot = Vec3::X * EDGE;
                let reach = reach(&shape, normal);
                let x = EDGE + (reach - DEPTH - START.y * normal.y) / normal.x;
                let run = Run {
                    shape: shape.clone(),
                    start: START.with_x(x),
                    gravity_on_floor,
                    steps: 1,
                    ..Run::default()
                };
                let wall = |world: &mut World| slope(world, Quat::IDENTITY, foot, angle);
                let position = simulate(wall, Quat::IDENTITY, run)[0].position;
                let gap = (position - foot).dot(normal) - reach;
                assert!(
                    gap > NEARLY_THE_MARGIN,
                    "{shape:?} below a lean of {lean} comes to {position} with a gap of {gap}"
                );
            }
        }
    }
}

#[test]
fn a_push_out_of_a_slope_does_not_stop_a_fast_walk_down_it() {
    for shape in shapes() {
        for depth in [0.02, 0.1] {
            let x = EDGE + 3.0;
            let normal = normal_of(SLOPE_30);
            let above = (reach(&shape, normal) - depth) / normal.y;
            let run = Run {
                shape: shape.clone(),
                start: Vec3::new(x, slope_height(x, SLOPE_30) + above, 0.0),
                walk: -8.0,
                gravity_on_floor: true,
                steps: 15,
                ..Run::default()
            };
            let hill = |world: &mut World| {
                slope(world, Quat::IDENTITY, Vec3::X * EDGE, SLOPE_30);
            };
            for step in simulate(hill, Quat::IDENTITY, run) {
                assert!(
                    step.on_floor,
                    "{shape:?} from a depth of {depth} leaves the slope at {}",
                    step.position
                );
            }
        }
    }
}
