//! A 2D character that touches a wall or a steep slope keeps its vertical speed and does not
//! climb. Each scene runs to the left and to the right.

use phi_core::{Vec2, World};

use super::character_scene::{
    assert_at_the_foot, simulate, slope, slope_height, step, Run, Side, Step, CAPSULE,
    CHARACTER_HALF_EXTENTS, EDGE, SIDES, SLOPE_60, START, WALK_SPEED, WALL_HEIGHT,
};

const JUMP_SPEED: f32 = 6.0;
/// A jump against a steep slope goes up to 13% higher than a free jump. The velocity keeps its
/// vertical part, and Rapier moves the walk into the slope along the slope, so it goes up. Godot
/// also slides the motion on the horizontal normal of the wall, and has no such gain.
const MAX_SLOPE_JUMP: f32 = 1.15;
/// The character starts near the foot of the wall or the slope, so that it touches it early in a
/// jump.
const NEAR_START: Vec2 = Vec2::new(0.6, 0.51);
/// The top of the box of the edge tests.
const BOX_HEIGHT: f32 = 1.0;
const CAPSULE_RADIUS: f32 = 0.25;

fn last(trace: &[Step]) -> &Step {
    trace.last().expect("a run has steps")
}

fn steep_slope(world: &mut World, side: Side) {
    slope(world, side, Vec2::new(EDGE, 0.0), SLOPE_60);
}

fn walk_into_a_steep_slope(side: Side) -> Vec<Step> {
    let run = Run {
        walk: WALK_SPEED,
        ..Run::default()
    };
    simulate(|world| steep_slope(world, side), side, run)
}

/// The highest point of a jump with a walk to the side, above its start.
fn jump_height(scene: impl FnOnce(&mut World), side: Side) -> f32 {
    let run = Run {
        start: NEAR_START,
        walk: WALK_SPEED,
        jump: JUMP_SPEED,
        steps: 60,
        ..Run::default()
    };
    let trace = simulate(scene, side, run);
    let top = trace
        .iter()
        .map(|step| step.position.y)
        .fold(f32::MIN, f32::max);
    top - NEAR_START.y
}

fn jump_into(scene: impl FnOnce(&mut World), side: Side) -> Vec<Step> {
    let run = Run {
        start: NEAR_START,
        walk: WALK_SPEED,
        jump: JUMP_SPEED,
        steps: 120,
        ..Run::default()
    };
    simulate(scene, side, run)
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
    for side in SIDES {
        assert_at_the_foot(last(&walk_into_a_steep_slope(side)).position);
    }
}

#[test]
fn a_character_that_walks_into_a_steep_slope_stays_on_the_floor() {
    for side in SIDES {
        for step in walk_into_a_steep_slope(side) {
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
    for side in SIDES {
        let free = jump_height(|_| {}, side);
        let wall = jump_height(|world| step(world, side, WALL_HEIGHT), side);
        assert!((wall - free).abs() < 0.01, "free {free}, wall {wall}");
    }
}

#[test]
fn a_jump_against_a_steep_slope_ends_at_its_foot() {
    for side in SIDES {
        let free = jump_height(|_| {}, side);
        let slope = jump_height(|world| steep_slope(world, side), side);
        assert!(
            slope <= free * MAX_SLOPE_JUMP,
            "a free jump goes up {free}, and a jump against the slope {slope}"
        );
        let trace = jump_into(|world| steep_slope(world, side), side);
        assert_at_the_foot(last(&trace).position);
        assert_at_rest_on_the_floor(last(&trace));
    }
}

#[test]
fn a_character_that_slides_down_a_steep_slope_stops_at_its_foot() {
    for side in SIDES {
        let x = EDGE + 1.0;
        let start = Vec2::new(
            x,
            slope_height(x + CHARACTER_HALF_EXTENTS.x, SLOPE_60) + 0.8,
        );
        let run = Run {
            start,
            steps: 120,
            ..Run::default()
        };
        let trace = simulate(|world| steep_slope(world, side), side, run);
        assert_at_the_foot(last(&trace).position);
        assert_at_rest_on_the_floor(last(&trace));
    }
}

fn assert_on_the_floor_beside_the_box(step: &Step, side: Side) {
    let beside = EDGE - CAPSULE_RADIUS;
    assert!(
        side.sign() * step.position.x < beside + 0.01,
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
    for side in SIDES {
        let run = Run {
            shape: CAPSULE,
            // The round end touches the edge at more than the floor angle from the top.
            start: Vec2::new(EDGE - 0.2, BOX_HEIGHT + 0.8),
            steps: 120,
            ..Run::default()
        };
        let trace = simulate(|world| step(world, side, BOX_HEIGHT), side, run);
        assert_on_the_floor_beside_the_box(last(&trace), side);
    }
}

#[test]
fn a_capsule_that_walks_off_a_box_lands_on_the_floor() {
    for side in SIDES {
        let run = Run {
            shape: CAPSULE,
            start: Vec2::new(EDGE + 1.0, BOX_HEIGHT + START.y),
            walk: -WALK_SPEED,
            steps: 120,
            ..Run::default()
        };
        let trace = simulate(|world| step(world, side, BOX_HEIGHT), side, run);
        assert_on_the_floor_beside_the_box(last(&trace), side);
    }
}
