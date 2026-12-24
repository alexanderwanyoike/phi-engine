//! A 3D character stands in a V of two steep surfaces, as in Godot. When one move touches two
//! or more walls and no floor, the sum of the wall normals is a floor if it is in the floor angle.

use phi_core::{Quat, Vec3, World};

use super::character_scene::{
    corner_of_two_walls, simulate, slope, Run, DIRECTIONS, EDGE, SLOPE_60, START, WALK_SPEED,
};

const BOTTOM: f32 = EDGE + 1.0;

fn turns() -> impl Iterator<Item = Quat> {
    DIRECTIONS.into_iter().map(Quat::from_rotation_y)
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
