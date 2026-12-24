//! The margin between a 3D character and the surfaces that it touches.

use phi_core::{Quat, Vec3, World};

use super::character_scene::{
    simulate, spawn_box, turned_wall, Run, CAPSULE, CHARACTER_HALF_EXTENTS, EDGE, START,
    WALK_SPEED, WALL_HEIGHT,
};

const MARGIN: f32 = 0.01;
const STARTS: usize = 40;

fn starts() -> impl Iterator<Item = Vec3> {
    (0..STARTS).map(|index| START + Vec3::new(index as f32 * 0.0137, 0.0, index as f32 * 0.0931))
}

#[test]
fn a_wall_removes_only_the_speed_into_it() {
    for angle in [15.0_f32, 45.0, 80.0].map(f32::to_radians) {
        let normal = Quat::from_rotation_y(angle) * Vec3::NEG_X;
        let walk = Vec3::X * WALK_SPEED;
        let along = walk - walk.dot(normal) * normal;
        for start in starts() {
            let run = Run {
                start,
                walk: WALK_SPEED,
                ..Run::default()
            };
            let point = Vec3::new(EDGE + 1.0, 0.0, 0.0);
            let trace = simulate(
                |world| turned_wall(world, Quat::IDENTITY, angle, point, 10.0, 0.0),
                Quat::IDENTITY,
                run,
            );
            for step in trace.iter().filter(|step| step.on_wall) {
                assert!(
                    step.velocity.with_y(0.0).abs_diff_eq(along, 0.01),
                    "the wall at {angle} rad gives {} and not {along} at {}",
                    step.velocity,
                    step.position
                );
            }
        }
    }
}

#[test]
fn a_move_ends_at_the_margin_of_a_wall() {
    let wall = |world: &mut World| {
        let half_extents = Vec3::new(1.0, WALL_HEIGHT / 2.0, 12.0);
        let center = Vec3::new(EDGE + half_extents.x, half_extents.y, 0.0);
        spawn_box(world, Quat::IDENTITY, center, half_extents, 0.0);
    };
    for walk in [0.05, 0.5, WALK_SPEED] {
        for start in starts() {
            let near = EDGE - CHARACTER_HALF_EXTENTS.x - 2.0 * MARGIN;
            let run = Run {
                start: start.with_x(near - start.x * walk * 0.01),
                walk,
                ..Run::default()
            };
            for step in simulate(wall, Quat::IDENTITY, run) {
                let gap = EDGE - CHARACTER_HALF_EXTENTS.x - step.position.x;
                assert!(
                    gap > MARGIN - 1.0e-4,
                    "a walk of {walk} m/s ends {gap} from the wall"
                );
            }
        }
    }
}

#[test]
fn a_character_that_starts_in_the_margin_goes_no_deeper() {
    for gap in [0.001, 0.005, 0.008] {
        for start in starts() {
            let start = start.with_y(CHARACTER_HALF_EXTENTS.y + gap);
            let run = Run {
                start,
                gravity_on_floor: true,
                ..Run::default()
            };
            for step in simulate(|_| {}, Quat::IDENTITY, run) {
                assert!(
                    step.position.y > start.y - 1.0e-4,
                    "the character goes from {start} to {}",
                    step.position
                );
            }
        }
    }
}

/// A scene can put a character exactly on its floor. The cast of parry is not precise there.
#[test]
fn a_character_that_starts_on_the_surface_goes_no_deeper() {
    for shape in [Run::default().shape, CAPSULE] {
        for gap in [-1.0e-4, 0.0, 1.0e-6] {
            for turn in (0..10).map(|index| Quat::from_rotation_y(index as f32 * 0.13)) {
                for start in starts() {
                    let start = start.with_y(CHARACTER_HALF_EXTENTS.y + gap);
                    let run = Run {
                        shape: shape.clone(),
                        start,
                        gravity_on_floor: true,
                        steps: 10,
                        ..Run::default()
                    };
                    for step in simulate(|_| {}, turn, run) {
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
}
