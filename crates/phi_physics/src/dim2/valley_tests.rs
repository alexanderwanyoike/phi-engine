//! A 2D character stands in a V of two steep surfaces, as in Godot. When one move touches two
//! or more walls and no floor, the sum of the wall normals is a floor if it is in the floor angle.

use phi_core::Vec2;

use super::character_scene::{simulate, slope, Run, EDGE, SIDES, SLOPE_60, START};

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
