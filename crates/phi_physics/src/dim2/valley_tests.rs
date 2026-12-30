//! A 2D character stands in a V of two steep surfaces, as in Godot. When one move touches two
//! or more walls and no floor, the sum of the wall normals is a floor if it is in the floor angle.

use phi_core::{Vec2, World};

use super::character_scene::{
    simulate, slope, spawn_box, Run, Side, Step, EDGE, JUMP_SPEED, SIDES, SLOPE_60, START,
    WALL_HEIGHT,
};

/// The bottom of each V, at 1 unit from the edge.
const BOTTOM: f32 = EDGE + 1.0;
/// The character falls into each V from here.
const START_ABOVE: Vec2 = Vec2::new(BOTTOM + 0.3, START.y + 2.0);

/// Two slopes of 60 degrees that meet at the bottom.
fn two_slopes(world: &mut World, side: Side) {
    slope(world, side, Vec2::new(BOTTOM, 0.0), SLOPE_60);
    slope(world, side.opposite(), Vec2::new(-BOTTOM, 0.0), SLOPE_60);
}

/// A slope of 60 degrees and a vertical wall that meet at the bottom.
fn slope_and_wall(world: &mut World, side: Side) {
    slope(world, side, Vec2::new(BOTTOM, 0.0), SLOPE_60);
    let half_extents = Vec2::new(0.5, WALL_HEIGHT / 2.0);
    let center = Vec2::new(BOTTOM - half_extents.x, half_extents.y);
    spawn_box(world, side, center, half_extents, 0.0);
}

/// Drops the character into a V with no input, and gives the steps after it settles.
fn settle(scene: impl FnOnce(&mut World), side: Side) -> Vec<Step> {
    fall_into(scene, side).split_off(60)
}

fn fall_into(scene: impl FnOnce(&mut World), side: Side) -> Vec<Step> {
    let run = Run {
        start: START_ABOVE,
        steps: 120,
        ..Run::default()
    };
    simulate(scene, side, run)
}

fn assert_stands_still(steps: &[Step]) {
    let rest = steps[0].position;
    for step in steps {
        assert!(
            step.on_floor,
            "the character has no floor at {}",
            step.position
        );
        assert!(
            !step.on_wall,
            "the floor of the V is a wall at {}",
            step.position
        );
        assert_eq!(
            step.velocity.y, 0.0,
            "the character moves at {}",
            step.position
        );
        assert!(
            step.position.abs_diff_eq(rest, 1.0e-5),
            "the character moved from {rest} to {}",
            step.position
        );
    }
}

/// The highest point of a jump from `rest`, above it.
fn jump_from(scene: impl FnOnce(&mut World), side: Side, rest: Vec2) -> f32 {
    let run = Run {
        start: Vec2::new(side.sign() * rest.x, rest.y),
        jump: JUMP_SPEED,
        steps: 30,
        ..Run::default()
    };
    let top = simulate(scene, side, run)
        .iter()
        .map(|step| step.position.y)
        .fold(f32::MIN, f32::max);
    top - rest.y
}

fn assert_stands_and_jumps(scene: impl Fn(&mut World, Side)) {
    for side in SIDES {
        let steps = settle(|world| scene(world, side), side);
        assert_stands_still(&steps);
        let height = jump_from(|world| scene(world, side), side, steps[0].position);
        assert!(
            height > 1.0,
            "the jump from {} goes up {height}",
            steps[0].position
        );
    }
}

fn assert_no_wall_with_the_floor(scene: impl Fn(&mut World, Side)) {
    for side in SIDES {
        for step in fall_into(|world| scene(world, side), side) {
            assert!(
                !(step.on_floor && step.on_wall),
                "the character has a floor and a wall at {}",
                step.position
            );
        }
    }
}

#[test]
fn a_character_that_lands_in_a_v_has_no_wall_in_the_steps_with_its_floor() {
    assert_no_wall_with_the_floor(two_slopes);
    assert_no_wall_with_the_floor(slope_and_wall);
}

#[test]
fn a_character_stands_in_a_v_of_two_steep_slopes_and_can_jump() {
    assert_stands_and_jumps(two_slopes);
}

#[test]
fn a_character_stands_in_a_v_of_a_steep_slope_and_a_wall_and_can_jump() {
    assert_stands_and_jumps(slope_and_wall);
}

/// A step up needs a walk into the step. The character that falls has no walk.
#[test]
fn a_character_that_falls_into_a_v_never_goes_up() {
    for side in SIDES {
        for start in 0..12 {
            let run = Run {
                start: START_ABOVE + Vec2::X * start as f32 * 0.003,
                steps: 120,
                ..Run::default()
            };
            let steps = simulate(|world| slope_and_wall(world, side), side, run);
            for pair in steps.windows(2) {
                let up = pair[1].position.y - pair[0].position.y;
                assert!(
                    up < 0.02,
                    "the character goes up by {up} at {}",
                    pair[0].position
                );
            }
        }
    }
}

#[test]
fn a_character_that_slides_on_a_steep_slope_has_no_floor_before_its_foot() {
    for side in SIDES {
        let run = Run {
            start: Vec2::new(EDGE + 1.0, START.y + 2.5),
            steps: 120,
            ..Run::default()
        };
        let steps = simulate(
            |world| slope(world, side, Vec2::new(EDGE, 0.0), SLOPE_60),
            side,
            run,
        );
        for step in steps.iter().filter(|step| step.position.y > START.y + 0.05) {
            assert!(!step.on_floor, "the slope is a floor at {}", step.position);
        }
    }
}
