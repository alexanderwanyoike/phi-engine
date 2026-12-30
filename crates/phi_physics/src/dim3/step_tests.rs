//! A 3D character takes steps and slopes in the same way in each direction. The 2D tests in
//! `dim2/step_tests.rs` have the same scenes.
//!
//! The character is a box, because the round end of a capsule can slide up over the corner of a
//! low step.

use phi_core::{Quat, Vec3, World};

use super::character_scene::{
    assert_at_the_foot, assert_same_result, high_steps, in_each_direction, last_position, simulate,
    slope, slope_height, spawn_box, step, turns, until_the_floor, Run, Step, CAPSULE,
    CHARACTER_HALF_EXTENTS, DIRECTIONS, EDGE, SLOPE_30, SLOPE_60, START, WALK_SPEED,
};

fn walk_onto_a_step(turn: Quat, height: f32) -> Vec3 {
    let run = Run {
        walk: WALK_SPEED,
        ..Run::default()
    };
    last_position(|world| step(world, turn, height), turn, run)
}

/// A character that falls onto a slope, at 1 unit from the edge, with no input.
fn fall_onto_a_slope(turn: Quat, angle: f32) -> Vec3 {
    fall_onto_a_slope_steps(turn, angle)
        .last()
        .expect("a run has steps")
        .position
}

/// The positions of a fall onto a slope until the landing on the floor at its foot. At the corner
/// of the foot, the cast can touch the floor first in one direction and the slope first in
/// another, so the directions can stop some centimetres apart. Thus the directions are compared
/// only until the landing.
fn slide_onto_the_floor(turn: Quat, angle: f32) -> Vec<Vec3> {
    until_the_floor(fall_onto_a_slope_steps(turn, angle))
}

fn fall_onto_a_slope_steps(turn: Quat, angle: f32) -> Vec<Step> {
    let x = EDGE + 1.0;
    let height = slope_height(x + CHARACTER_HALF_EXTENTS.x, angle) + 0.8;
    let scene = |world: &mut World| slope(world, turn, Vec3::new(EDGE, 0.0, 0.0), angle);
    let run = Run {
        start: Vec3::new(x, height, 0.0),
        steps: 120,
        ..Run::default()
    };
    simulate(scene, turn, run)
}

/// A low step with a steep ramp that starts at its top edge. With the default step height, the
/// ramp is in the way of the move forward above the step, so the controller does not look at the
/// angle of the ramp. A higher step limit lets the controller find the ramp below it.
fn walk_onto_a_step_with_a_steep_ramp(turn: Quat) -> Vec3 {
    let scene = |world: &mut World| {
        step(world, turn, 0.2);
        slope(world, turn, Vec3::new(EDGE, 0.2, 0.0), SLOPE_60);
    };
    let run = Run {
        settings: high_steps(),
        walk: WALK_SPEED,
        ..Run::default()
    };
    last_position(scene, turn, run)
}

#[test]
fn a_character_takes_a_step_of_0_2_in_each_direction() {
    let position = in_each_direction(|turn| walk_onto_a_step(turn, 0.2));
    assert!(
        position.x > EDGE + 1.0,
        "the character did not pass the edge: {position}"
    );
    let top = 0.2 + START.y;
    assert!(
        (position.y - top).abs() < 0.02,
        "the character is not on the step: {position}"
    );
}

/// The corner of the step touches the flat side of the character. A float error can turn the
/// normal of this contact down, and only some of the starts give such an error.
#[test]
fn a_character_takes_a_turned_step_from_each_start() {
    let angle = 10.0_f32.to_radians();
    let half_extents = Vec3::new(2.0, 1.0, 4.0);
    let corner = Quat::from_rotation_z(angle) * Vec3::new(-half_extents.x, half_extents.y, 0.0);
    for turn in turns() {
        for start in 0..40 {
            let back = start as f32 * 0.00125;
            let run = Run {
                start: START - Vec3::X * back,
                walk: WALK_SPEED,
                ..Run::default()
            };
            let end = last_position(
                |world| {
                    spawn_box(
                        world,
                        turn,
                        Vec3::new(EDGE, 0.2, 0.0) - corner,
                        half_extents,
                        angle,
                    )
                },
                turn,
                run,
            );
            assert!(
                end.x > EDGE + 1.0,
                "the character that starts {back} back did not pass the edge: {end}"
            );
        }
    }
}

#[test]
fn a_step_of_0_5_stops_a_character_in_each_direction() {
    assert_at_the_foot(in_each_direction(|turn| walk_onto_a_step(turn, 0.5)));
}

#[test]
fn a_character_stays_on_a_slope_of_30_degrees_in_each_direction() {
    let position = in_each_direction(|turn| fall_onto_a_slope(turn, SLOPE_30));
    assert!(
        (position.x - (EDGE + 1.0)).abs() < 0.02,
        "the character slid: {position}"
    );
}

#[test]
fn a_character_slides_down_a_slope_of_60_degrees_in_each_direction() {
    let first = slide_onto_the_floor(Quat::IDENTITY, SLOPE_60);
    for angle in DIRECTIONS {
        let turned = slide_onto_the_floor(Quat::from_rotation_y(angle), SLOPE_60);
        for (result, first) in turned.iter().zip(&first) {
            assert_same_result(*result, *first, angle);
        }
        let end = turned.last().expect("a run has steps");
        assert!(end.x < EDGE + 0.5, "the character did not slide: {end}");
    }
}

#[test]
fn a_steep_ramp_on_a_low_step_stops_a_character_in_each_direction() {
    assert_at_the_foot(in_each_direction(walk_onto_a_step_with_a_steep_ramp));
}

const STAIR_HEIGHT: f32 = 0.2;
const STAIR_DEPTH: f32 = 0.4;

fn stairs(world: &mut World, turn: Quat) {
    for index in 0..5 {
        let half_extents = Vec3::new(2.0, STAIR_HEIGHT / 2.0, 4.0);
        let front = EDGE + index as f32 * STAIR_DEPTH;
        let center = Vec3::new(
            front + half_extents.x,
            (index as f32 + 0.5) * STAIR_HEIGHT,
            0.0,
        );
        spawn_box(world, turn, center, half_extents, 0.0);
    }
}

/// The height of the stair below the front of the character.
fn stair_height(position: Vec3, half_width: f32) -> f32 {
    let front = position.x + half_width - EDGE;
    ((front / STAIR_DEPTH).floor() + 1.0).clamp(0.0, 5.0) * STAIR_HEIGHT
}

/// The first margin cast of Jolt Physics let a character jump on stairs at 300 steps for each
/// second.
#[test]
fn a_character_never_jumps_on_stairs() {
    for shape in [Run::default().shape, CAPSULE] {
        for rate in [60.0, 300.0] {
            for turn in turns() {
                let run = Run {
                    shape: shape.clone(),
                    walk: WALK_SPEED,
                    gravity_on_floor: true,
                    fixed_dt: 1.0 / rate,
                    steps: (1.2 * rate) as usize,
                    ..Run::default()
                };
                for step in simulate(|world| stairs(world, turn), turn, run) {
                    // The front of the character is over a stair when it is in the margin.
                    let top = stair_height(step.position, CHARACTER_HALF_EXTENTS.x + 0.03);
                    assert!(
                        step.position.y < START.y + top + 0.01,
                        "{shape:?} at {rate} steps for each second jumps to {}",
                        step.position
                    );
                }
            }
        }
    }
}

#[test]
fn a_character_walks_to_the_top_of_stairs() {
    for shape in [Run::default().shape, CAPSULE] {
        for turn in turns() {
            let run = Run {
                shape: shape.clone(),
                walk: WALK_SPEED,
                gravity_on_floor: true,
                ..Run::default()
            };
            let end = last_position(|world| stairs(world, turn), turn, run);
            assert!(
                (end.y - START.y - 5.0 * STAIR_HEIGHT).abs() < 0.01,
                "{shape:?} ends at {end}"
            );
        }
    }
}
