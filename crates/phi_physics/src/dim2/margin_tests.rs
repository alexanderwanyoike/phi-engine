//! The margin between a 2D character and the surfaces that it touches.

use phi_core::Vec2;

use super::character_scene::{
    simulate, step, Run, CAPSULE, CHARACTER_HALF_EXTENTS, EDGE, SIDES, START, WALK_SPEED,
    WALL_HEIGHT,
};

const MARGIN: f32 = 0.01;
const STARTS: usize = 40;

#[test]
fn a_move_ends_at_the_margin_of_a_wall() {
    for side in SIDES {
        for walk in [0.05, 0.5, WALK_SPEED] {
            for index in 0..STARTS {
                let back = 2.0 * MARGIN + index as f32 * walk * 0.000137;
                let run = Run {
                    start: Vec2::new(EDGE - CHARACTER_HALF_EXTENTS.x - back, START.y),
                    walk,
                    ..Run::default()
                };
                for step in simulate(|world| step(world, side, WALL_HEIGHT), side, run) {
                    let gap = EDGE - CHARACTER_HALF_EXTENTS.x - step.position.x.abs();
                    assert!(
                        gap > MARGIN - 1.0e-4,
                        "a walk of {walk} m/s ends {gap} from the wall"
                    );
                }
            }
        }
    }
}

#[test]
fn a_character_that_starts_in_the_margin_goes_no_deeper() {
    for side in SIDES {
        for gap in [0.001, 0.005, 0.008] {
            for index in 0..STARTS {
                let start = Vec2::new(index as f32 * 0.0137, CHARACTER_HALF_EXTENTS.y + gap);
                let run = Run {
                    start,
                    gravity_on_floor: true,
                    ..Run::default()
                };
                for step in simulate(|_| {}, side, run) {
                    assert!(
                        step.position.y > start.y - 1.0e-4,
                        "the character goes from {start} to {}",
                        step.position
                    );
                }
            }
        }
    }
}

/// A scene can put a character exactly on its floor. The cast of parry is not precise there.
#[test]
fn a_character_that_starts_on_the_surface_goes_no_deeper() {
    for shape in [Run::default().shape, CAPSULE] {
        for gap in [-1.0e-4, 0.0, 1.0e-6] {
            for index in 0..400 {
                let start = Vec2::new(index as f32 * 0.0137, CHARACTER_HALF_EXTENTS.y + gap);
                let run = Run {
                    shape: shape.clone(),
                    start,
                    gravity_on_floor: true,
                    steps: 10,
                    ..Run::default()
                };
                for step in simulate(|_| {}, SIDES[index % 2], run) {
                    assert!(
                        step.position.y > start.y - 1.0e-4,
                        "{shape:?} goes from {start} to {}",
                        step.position
                    );
                }
            }
        }
    }
}
