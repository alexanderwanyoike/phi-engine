//! A 2D character takes steps and slopes in the same way to the left and to the right.
//!
//! The character is a rectangle, because the round end of a capsule can slide up over the
//! corner of a low step.

use phi_core::{Vec2, World};

use super::character_scene::{
    assert_at_the_foot, assert_mirror, high_steps, last_position, mirrored, simulate, slope,
    slope_height, spawn_box, step, until_the_floor, Run, Side, Step, CHARACTER_HALF_EXTENTS, EDGE,
    SIDES, SLOPE_30, SLOPE_60, START, WALK_SPEED,
};

fn walk_onto_a_step(side: Side, height: f32) -> Vec2 {
    let run = Run {
        walk: WALK_SPEED,
        ..Run::default()
    };
    last_position(|world| step(world, side, height), side, run)
}

/// A character that falls onto a slope, at 1 unit from the edge, with no input.
fn fall_onto_a_slope(side: Side, angle: f32) -> Vec2 {
    fall_onto_a_slope_steps(side, angle)
        .last()
        .expect("a run has steps")
        .position
}

/// The positions of a fall onto a slope until the landing on the floor at its foot. At the corner
/// of the foot, the cast can touch the floor first on one side and the slope first on the other
/// side, so the two sides can stop some centimetres apart. Thus the sides are compared only until
/// the landing.
fn slide_onto_the_floor(side: Side, angle: f32) -> Vec<Vec2> {
    until_the_floor(fall_onto_a_slope_steps(side, angle))
}

fn fall_onto_a_slope_steps(side: Side, angle: f32) -> Vec<Step> {
    let x = EDGE + 1.0;
    let start = Vec2::new(x, slope_height(x + CHARACTER_HALF_EXTENTS.x, angle) + 0.8);
    let scene = |world: &mut World| slope(world, side, Vec2::new(EDGE, 0.0), angle);
    let run = Run {
        start,
        steps: 120,
        ..Run::default()
    };
    simulate(scene, side, run)
}

fn assert_on_top_of_the_step(position: Vec2, height: f32) {
    assert!(
        position.x.abs() > EDGE + 1.0,
        "the character did not pass the edge: {position}"
    );
    let top = height + START.y;
    assert!(
        (position.y - top).abs() < 0.02,
        "the character is not on the step: {position}"
    );
}

/// A low step with a steep ramp that starts at its top edge. With the default step height, the
/// ramp is in the way of the move forward above the step, so the controller does not look at the
/// angle of the ramp. A higher step limit lets the controller find the ramp below it.
fn walk_onto_a_step_with_a_steep_ramp(side: Side) -> Vec2 {
    let scene = |world: &mut World| {
        step(world, side, 0.2);
        slope(world, side, Vec2::new(EDGE, 0.2), SLOPE_60);
    };
    let run = Run {
        settings: high_steps(),
        walk: WALK_SPEED,
        ..Run::default()
    };
    last_position(scene, side, run)
}

#[test]
fn a_character_takes_a_step_of_0_2_to_the_right() {
    assert_on_top_of_the_step(walk_onto_a_step(Side::Right, 0.2), 0.2);
}

#[test]
fn a_character_takes_a_step_of_0_2_to_the_left() {
    let (left, _) = mirrored(|side| walk_onto_a_step(side, 0.2));
    assert_on_top_of_the_step(left, 0.2);
}

/// The corner of the step touches the flat side of the character. A float error can turn the
/// normal of this contact down, and only some of the starts give such an error.
#[test]
fn a_character_takes_a_turned_step_from_each_start() {
    let angle = 10.0_f32.to_radians();
    let half_extents = Vec2::new(2.0, 1.0);
    let corner = Vec2::from_angle(angle).rotate(Vec2::new(-half_extents.x, half_extents.y));
    for side in SIDES {
        for start in 0..40 {
            let back = start as f32 * 0.00125;
            let run = Run {
                start: START - Vec2::X * back,
                walk: WALK_SPEED,
                ..Run::default()
            };
            let end = last_position(
                |world| {
                    spawn_box(
                        world,
                        side,
                        Vec2::new(EDGE, 0.2) - corner,
                        half_extents,
                        angle,
                    )
                },
                side,
                run,
            );
            assert!(
                end.x.abs() > EDGE + 1.0,
                "the character that starts {back} back did not pass the edge: {end}"
            );
        }
    }
}

#[test]
fn a_step_of_0_5_stops_a_character_to_the_right() {
    assert_at_the_foot(walk_onto_a_step(Side::Right, 0.5));
}

#[test]
fn a_step_of_0_5_stops_a_character_to_the_left() {
    let (left, _) = mirrored(|side| walk_onto_a_step(side, 0.5));
    assert_at_the_foot(left);
}

#[test]
fn a_character_stays_on_a_slope_of_30_degrees_to_the_right() {
    let position = fall_onto_a_slope(Side::Right, SLOPE_30);
    assert!(
        (position.x - (EDGE + 1.0)).abs() < 0.02,
        "the character slid: {position}"
    );
}

#[test]
fn a_character_stays_on_a_slope_of_30_degrees_to_the_left() {
    let (left, _) = mirrored(|side| fall_onto_a_slope(side, SLOPE_30));
    assert!(
        (left.x + EDGE + 1.0).abs() < 0.02,
        "the character slid: {left}"
    );
}

#[test]
fn a_character_slides_down_a_slope_of_60_degrees_to_the_right() {
    let position = fall_onto_a_slope(Side::Right, SLOPE_60);
    assert!(
        position.x < EDGE + 0.5,
        "the character did not slide: {position}"
    );
}

#[test]
fn a_character_slides_down_a_slope_of_60_degrees_to_the_left() {
    let right = slide_onto_the_floor(Side::Right, SLOPE_60);
    let left = slide_onto_the_floor(Side::Left, SLOPE_60);
    for (left, right) in left.iter().zip(&right) {
        assert_mirror(*left, *right);
    }
    let end = left.last().expect("a run has steps");
    assert!(end.x > -(EDGE + 0.5), "the character did not slide: {end}");
}

#[test]
fn a_steep_ramp_on_a_low_step_stops_a_character_to_the_right() {
    assert_at_the_foot(walk_onto_a_step_with_a_steep_ramp(Side::Right));
}

#[test]
fn a_steep_ramp_on_a_low_step_stops_a_character_to_the_left() {
    let (left, _) = mirrored(walk_onto_a_step_with_a_steep_ramp);
    assert_at_the_foot(left);
}
