//! A 3D character walks without a stop, and stands without a slip, when a script adds gravity
//! in each step.

use phi_core::{Quat, Vec3, World};
use phi_scene::ColliderShape3D;

use super::character_scene::{
    simulate, slope, turns, Run, Step, CAPSULE, CHARACTER_HALF_EXTENTS, FIXED_DT, GRAVITY, START,
    WALK_SPEED,
};

/// In degrees.
const ANGLES: [f32; 3] = [0.0, 0.1, 1.0];
/// The steps in which the character lands.
const LANDING: usize = 10;
/// The slope is above the flat floor of the scene. It is long enough for each walk.
const SLOPE_START: Vec3 = Vec3::new(-4.0, 0.1, 0.0);

fn shapes() -> [ColliderShape3D; 2] {
    let half_extents = CHARACTER_HALF_EXTENTS;
    [ColliderShape3D::Box { half_extents }, CAPSULE]
}

/// A character in the middle of a slope that goes up in the direction of the turn.
fn on_a_slope(turn: Quat, shape: ColliderShape3D, angle: f32, walk: f32) -> Vec<Step> {
    let height = SLOPE_START.y + (CHARACTER_HALF_EXTENTS.x - SLOPE_START.x) * angle.tan();
    let run = Run {
        shape,
        start: START + Vec3::Y * height,
        walk,
        gravity_on_floor: true,
        steps: 60,
        ..Run::default()
    };
    simulate(
        |world: &mut World| slope(world, turn, SLOPE_START, angle),
        turn,
        run,
    )
}

#[test]
fn a_character_that_walks_moves_in_each_step() {
    for turn in turns() {
        for shape in shapes() {
            for angle in ANGLES {
                for walk in [WALK_SPEED, -WALK_SPEED] {
                    let trace = on_a_slope(turn, shape.clone(), angle.to_radians(), walk);
                    let stops: Vec<_> = (LANDING..trace.len())
                        .filter(|&step| {
                            let moved = trace[step].position - trace[step - 1].position;
                            moved.x.abs() < 0.9 * WALK_SPEED * FIXED_DT
                        })
                        .collect();
                    assert!(
                        stops.is_empty(),
                        "{shape:?} at {walk} m/s on {angle} degrees stops in the steps {stops:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_character_that_stands_on_a_slight_slope_does_not_slip() {
    for turn in turns() {
        for shape in shapes() {
            for angle in [0.1_f32, 1.0] {
                let trace = on_a_slope(turn, shape.clone(), angle.to_radians(), 0.0);
                let slip = trace[trace.len() - 1].position - trace[LANDING].position;
                // Without the rule, the fall of one step slides along the slope in each step.
                let steps = (trace.len() - 1 - LANDING) as f32;
                let free_slip = steps * GRAVITY * FIXED_DT * FIXED_DT * angle.to_radians().sin();
                assert!(
                    slip.with_y(0.0).length() < 0.25 * free_slip,
                    "{shape:?} on {angle} degrees slips by {slip}"
                );
            }
        }
    }
}
