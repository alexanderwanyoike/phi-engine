//! A 3D character stands in a V of two steep surfaces, as in Godot. When one move touches two
//! or more walls and no floor, the sum of the wall normals is a floor if it is in the floor angle.

use std::f32::consts::PI;

use phi_core::{Quat, Vec3, World};

use super::character_scene::{
    corner_of_two_walls, simulate, slope, spawn_box, turns, Run, Step, EDGE, JUMP_SPEED, SLOPE_60,
    START, WALK_SPEED, WALL_HEIGHT,
};

const BOTTOM: f32 = EDGE + 1.0;
/// The character falls into each V from here.
const START_ABOVE: Vec3 = Vec3::new(BOTTOM + 0.3, START.y + 2.0, 0.0);

fn two_slopes(world: &mut World, turn: Quat) {
    slope(world, turn, Vec3::new(BOTTOM, 0.0, 0.0), SLOPE_60);
    let back = turn * Quat::from_rotation_y(PI);
    slope(world, back, Vec3::new(-BOTTOM, 0.0, 0.0), SLOPE_60);
}

fn slope_and_wall(world: &mut World, turn: Quat) {
    slope(world, turn, Vec3::new(BOTTOM, 0.0, 0.0), SLOPE_60);
    let half_extents = Vec3::new(0.5, WALL_HEIGHT / 2.0, 4.0);
    let center = Vec3::new(BOTTOM - half_extents.x, half_extents.y, 0.0);
    spawn_box(world, turn, center, half_extents, 0.0);
}

fn settle(scene: impl FnOnce(&mut World), turn: Quat) -> Vec<Step> {
    fall_into(scene, turn).split_off(60)
}

fn fall_into(scene: impl FnOnce(&mut World), turn: Quat) -> Vec<Step> {
    let run = Run {
        start: START_ABOVE,
        steps: 120,
        ..Run::default()
    };
    simulate(scene, turn, run)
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

fn jump_from(scene: impl FnOnce(&mut World), turn: Quat, rest: Vec3) -> f32 {
    let run = Run {
        start: rest,
        jump: JUMP_SPEED,
        steps: 30,
        ..Run::default()
    };
    let top = simulate(scene, turn, run)
        .iter()
        .map(|step| step.position.y)
        .fold(f32::MIN, f32::max);
    top - rest.y
}

fn assert_stands_and_jumps(scene: impl Fn(&mut World, Quat)) {
    for turn in turns() {
        let steps = settle(|world| scene(world, turn), turn);
        assert_stands_still(&steps);
        let height = jump_from(|world| scene(world, turn), turn, steps[0].position);
        assert!(
            height > 1.0,
            "the jump from {} goes up {height}",
            steps[0].position
        );
    }
}

fn assert_no_wall_with_the_floor(scene: impl Fn(&mut World, Quat)) {
    for turn in turns() {
        for step in fall_into(|world| scene(world, turn), turn) {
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
    for turn in turns() {
        for start in 0..12 {
            let run = Run {
                start: START_ABOVE + Vec3::X * start as f32 * 0.003,
                steps: 120,
                ..Run::default()
            };
            let steps = simulate(|world| slope_and_wall(world, turn), turn, run);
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
    for turn in turns() {
        let run = Run {
            start: Vec3::new(EDGE + 1.0, START.y + 2.5, 0.0),
            steps: 120,
            ..Run::default()
        };
        let scene = |world: &mut World| slope(world, turn, Vec3::new(EDGE, 0.0, 0.0), SLOPE_60);
        for step in simulate(scene, turn, run)
            .iter()
            .filter(|step| step.position.y > START.y + 0.05)
        {
            assert!(!step.on_floor, "the slope is a floor at {}", step.position);
        }
    }
}

#[test]
fn a_corner_of_two_vertical_walls_is_no_floor() {
    for turn in turns() {
        let run = Run {
            start: Vec3::new(BOTTOM - 1.0, START.y + 2.5, 0.0),
            walk: WALK_SPEED,
            steps: 90,
            ..Run::default()
        };
        let steps = simulate(
            |world| corner_of_two_walls(world, turn, Vec3::new(BOTTOM, 0.0, 0.0)),
            turn,
            run,
        );
        for step in steps.iter().filter(|step| step.position.y > START.y + 0.05) {
            assert!(!step.on_floor, "the corner is a floor at {}", step.position);
        }
        let end = steps.last().expect("a run has steps");
        assert!(end.on_floor, "the character did not land: {}", end.position);
    }
}
