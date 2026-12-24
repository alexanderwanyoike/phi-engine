//! A 3D character that touches a wall or a steep slope keeps its vertical speed and does not
//! climb. Each scene runs in four directions.

use std::f32::consts::FRAC_PI_4;

use phi_core::{Quat, Vec3, World};

use super::character_scene::{
    assert_at_the_foot, corner_of_two_walls, in_each_direction, simulate, slope, slope_height,
    step, turned_wall, Run, Step, CAPSULE, CHARACTER_HALF_EXTENTS, DIRECTIONS, EDGE, SLOPE_60,
    START, WALK_SPEED, WALL_HEIGHT,
};

const FIXED_DT: f32 = 1.0 / 60.0;
const JUMP_SPEED: f32 = 6.0;
/// A jump against a steep slope goes up to 13% higher than a free jump. The velocity keeps its
/// vertical part, and Rapier moves the walk into the slope along the slope, so it goes up. Godot
/// also slides the motion on the horizontal normal of the wall, and has no such gain.
const MAX_SLOPE_JUMP: f32 = 1.15;
const NEAR_START: Vec3 = Vec3::new(0.6, 0.51, 0.0);
const BOX_HEIGHT: f32 = 1.0;
const CAPSULE_RADIUS: f32 = 0.25;

fn turns() -> impl Iterator<Item = Quat> {
    DIRECTIONS.into_iter().map(Quat::from_rotation_y)
}

fn last(trace: &[Step]) -> &Step {
    trace.last().expect("a run has steps")
}

fn steep_slope(world: &mut World, turn: Quat) {
    slope(world, turn, Vec3::new(EDGE, 0.0, 0.0), SLOPE_60);
}

fn walk_into_a_steep_slope(turn: Quat) -> Vec<Step> {
    let run = Run {
        walk: WALK_SPEED,
        ..Run::default()
    };
    simulate(|world| steep_slope(world, turn), turn, run)
}

fn jump_height(scene: impl FnOnce(&mut World), turn: Quat) -> f32 {
    let run = Run {
        start: NEAR_START,
        walk: WALK_SPEED,
        jump: JUMP_SPEED,
        steps: 60,
        ..Run::default()
    };
    let trace = simulate(scene, turn, run);
    let top = trace
        .iter()
        .map(|step| step.position.y)
        .fold(f32::MIN, f32::max);
    top - NEAR_START.y
}

fn jump_into(scene: impl FnOnce(&mut World), turn: Quat) -> Vec<Step> {
    let run = Run {
        start: NEAR_START,
        walk: WALK_SPEED,
        jump: JUMP_SPEED,
        steps: 120,
        ..Run::default()
    };
    simulate(scene, turn, run)
}

fn assert_at_rest_on_the_floor(step: &Step) {
    assert!(
        step.on_floor,
        "the character is not on the floor: {}",
        step.position
    );
    assert_eq!(
        step.velocity.y, 0.0,
        "the character did not stop at {}",
        step.position
    );
}

#[test]
fn a_character_that_walks_into_a_steep_slope_stays_at_its_foot() {
    for turn in turns() {
        assert_at_the_foot(last(&walk_into_a_steep_slope(turn)).position);
    }
}

#[test]
fn a_character_that_walks_into_a_steep_slope_stays_on_the_floor() {
    for turn in turns() {
        for step in walk_into_a_steep_slope(turn) {
            assert!(
                step.on_floor,
                "the character left the floor at {}",
                step.position
            );
        }
    }
}

#[test]
fn a_jump_against_a_wall_goes_as_high_as_a_free_jump() {
    for turn in turns() {
        let free = jump_height(|_| {}, turn);
        let wall = jump_height(|world| step(world, turn, WALL_HEIGHT), turn);
        assert!((wall - free).abs() < 0.01, "free {free}, wall {wall}");
    }
}

#[test]
fn a_jump_against_a_steep_slope_ends_at_its_foot() {
    for turn in turns() {
        let free = jump_height(|_| {}, turn);
        let slope = jump_height(|world| steep_slope(world, turn), turn);
        assert!(
            slope <= free * MAX_SLOPE_JUMP,
            "a free jump goes up {free}, and a jump against the slope {slope}"
        );
        let trace = jump_into(|world| steep_slope(world, turn), turn);
        assert_at_the_foot(last(&trace).position);
        assert_at_rest_on_the_floor(last(&trace));
    }
}

#[test]
fn a_character_that_slides_down_a_steep_slope_stops_at_its_foot() {
    for turn in turns() {
        let x = EDGE + 1.0;
        let height = slope_height(x + CHARACTER_HALF_EXTENTS.x, SLOPE_60) + 0.8;
        let run = Run {
            start: Vec3::new(x, height, 0.0),
            steps: 120,
            ..Run::default()
        };
        let trace = simulate(|world| steep_slope(world, turn), turn, run);
        assert_at_the_foot(last(&trace).position);
        assert_at_rest_on_the_floor(last(&trace));
    }
}

#[test]
fn a_character_that_walks_into_a_wall_at_45_degrees_slides_along_it() {
    let corner = Vec3::new(EDGE + 1.0, 0.0, 0.0);
    let speeds = in_each_direction(|turn| {
        let run = Run {
            walk: WALK_SPEED,
            steps: 60,
            ..Run::default()
        };
        let trace = simulate(
            |world| turned_wall(world, turn, FRAC_PI_4, corner, 10.0, 0.0),
            turn,
            run,
        );
        let [.., before, end] = trace.as_slice() else {
            unreachable!()
        };
        let speed = (end.position - before.position) / FIXED_DT;
        speed.with_y(end.position.y)
    });
    let along = WALK_SPEED * FRAC_PI_4.cos();
    let expected = Vec3::new(along * FRAC_PI_4.cos(), START.y, along * FRAC_PI_4.sin());
    assert!(
        speeds.abs_diff_eq(expected, 0.05),
        "speed {speeds}, expected {expected}"
    );
}

#[test]
fn a_character_that_walks_into_a_corner_of_two_walls_stops() {
    let corner = Vec3::new(EDGE + 1.0, 0.0, 0.0);
    let end = in_each_direction(|turn| {
        let run = Run {
            walk: WALK_SPEED,
            ..Run::default()
        };
        let trace = simulate(|world| corner_of_two_walls(world, turn, corner), turn, run);
        let [.., before, end] = trace.as_slice() else {
            unreachable!()
        };
        assert!(end.on_floor);
        assert!(
            end.position.distance(before.position) < 1e-3,
            "the character still moves: {}",
            end.position
        );
        end.position
    });
    assert!(
        (end.y - START.y).abs() < 0.02,
        "the character climbed: {end}"
    );
}

fn assert_on_the_floor_beside_the_box(step: &Step) {
    let beside = EDGE - CAPSULE_RADIUS;
    assert!(
        step.position.x < beside + 0.01,
        "the capsule is on the box: {}",
        step.position
    );
    assert!(
        (step.position.y - START.y).abs() < 0.02,
        "the capsule is not on the floor: {}",
        step.position
    );
    assert!(
        step.on_floor,
        "the capsule is not on the floor: {}",
        step.position
    );
}

#[test]
fn a_capsule_that_falls_onto_the_edge_of_a_box_slips_off() {
    for turn in turns() {
        let run = Run {
            shape: CAPSULE,
            start: Vec3::new(EDGE - 0.2, BOX_HEIGHT + 0.8, 0.0),
            steps: 120,
            ..Run::default()
        };
        let trace = simulate(|world| step(world, turn, BOX_HEIGHT), turn, run);
        assert_on_the_floor_beside_the_box(last(&trace));
    }
}

#[test]
fn a_capsule_that_walks_off_a_box_lands_on_the_floor() {
    for turn in turns() {
        let run = Run {
            shape: CAPSULE,
            start: Vec3::new(EDGE + 1.0, BOX_HEIGHT + START.y, 0.0),
            walk: -WALK_SPEED,
            steps: 120,
            ..Run::default()
        };
        let trace = simulate(|world| step(world, turn, BOX_HEIGHT), turn, run);
        assert_on_the_floor_beside_the_box(last(&trace));
    }
}
