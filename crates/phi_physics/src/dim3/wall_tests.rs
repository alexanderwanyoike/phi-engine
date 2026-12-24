//! A 3D character that touches a wall or a steep slope keeps its vertical speed and does not
//! climb. Each scene runs in four directions.

use phi_core::{Quat, Vec3, World};

use super::character_scene::{
    assert_at_the_foot, simulate, slope, slope_height, Run, Step, CHARACTER_HALF_EXTENTS,
    DIRECTIONS, EDGE, SLOPE_60, WALK_SPEED,
};

const JUMP_SPEED: f32 = 6.0;
/// A jump against a steep slope goes up to 13% higher than a free jump. The velocity keeps its
/// vertical part, and Rapier moves the walk into the slope along the slope, so it goes up. Godot
/// also slides the motion on the horizontal normal of the wall, and has no such gain.
const MAX_SLOPE_JUMP: f32 = 1.15;
const NEAR_START: Vec3 = Vec3::new(0.6, 0.51, 0.0);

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
