//! The margin between a 3D character and the surfaces that it touches.

use phi_core::{Quat, Vec3, World};

use super::character_scene::{
    simulate, spawn_box, turned_wall, Run, Step, CAPSULE, CHARACTER_HALF_EXTENTS, EDGE, START,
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
        let point = Vec3::new(EDGE + 1.0, 0.0, 0.0);
        for start in starts() {
            // The wall is long enough only for starts near its middle. The walk to it is 1 m or a
            // little more.
            let start = start.with_z(start.z * 0.25);
            let reach = CHARACTER_HALF_EXTENTS.dot(normal.abs());
            let to_wall = (reach - normal.z * start.z) / -normal.x;
            let run = Run {
                start: start.with_x(point.x - to_wall - 1.0 - start.x),
                walk: WALK_SPEED,
                ..Run::default()
            };
            let trace = simulate(
                |world| turned_wall(world, Quat::IDENTITY, angle, point, 10.0, 0.0),
                Quat::IDENTITY,
                run,
            );
            assert!(
                trace.last().is_some_and(|step| step.on_wall),
                "the character does not come to the wall at {angle} rad from {start}"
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
            let trace = simulate(wall, Quat::IDENTITY, run);
            let gap = |step: &Step| EDGE - CHARACTER_HALF_EXTENTS.x - step.position.x;
            let nearest = trace.iter().map(gap).fold(f32::MAX, f32::min);
            let last = trace.last().map(gap).expect("a run has steps");
            assert!(
                nearest > MARGIN - 1.0e-4 && last < MARGIN + 5.0e-4,
                "a walk of {walk} m/s comes to {nearest} and ends {last} from the wall"
            );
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

/// The normal of a touch comes from a place along the move. A move parallel to the surface keeps
/// its gap.
#[test]
fn a_character_that_starts_on_the_surface_walks_along_it() {
    for shape in [Run::default().shape, CAPSULE] {
        for gap in [-1.0e-4, 0.0, 1.0e-6] {
            for start in starts() {
                let start = Vec3::new(-start.z, start.y, CHARACTER_HALF_EXTENTS.z + gap);
                let run = Run {
                    shape: shape.clone(),
                    start,
                    walk: WALK_SPEED,
                    steps: 20,
                    ..Run::default()
                };
                let wall = |world: &mut World| {
                    let half_extents = Vec3::new(12.0, WALL_HEIGHT / 2.0, 0.5);
                    let center = Vec3::new(0.0, half_extents.y, -half_extents.z);
                    spawn_box(world, Quat::IDENTITY, center, half_extents, 0.0);
                };
                let trace = simulate(wall, Quat::IDENTITY, run);
                let end = trace.last().expect("a run has steps").position;
                assert!(
                    (end.x - start.x - 1.0).abs() < 0.01 && end.z > start.z - 1.0e-4,
                    "{shape:?} walks from {start} to {end}"
                );
            }
        }
    }
}

/// The cast finds such a wall late, so the character can come nearer than the margin.
#[test]
fn a_character_does_not_go_into_a_nearly_parallel_wall() {
    let point = Vec3::new(EDGE + 1.0, 0.0, 0.0);
    for angle in [89.7_f32, 89.9, 89.98].map(f32::to_radians) {
        let normal = Quat::from_rotation_y(angle) * Vec3::NEG_X;
        let reach = CHARACTER_HALF_EXTENTS.with_y(0.0).dot(normal.abs());
        let gap = |position: Vec3| (position - point).with_y(0.0).dot(normal) - reach;
        for index in 0..10 {
            let start_gap = MARGIN + index as f32 * 0.001;
            let run = Run {
                start: START + normal * (start_gap - gap(START)),
                walk: WALK_SPEED,
                steps: 180,
                ..Run::default()
            };
            let wall = |world: &mut World| {
                turned_wall(world, Quat::IDENTITY, angle, point, 40.0, 0.0);
            };
            for step in simulate(wall, Quat::IDENTITY, run) {
                assert!(
                    gap(step.position) > 0.003,
                    "the character comes to {} at {angle} rad",
                    step.position
                );
            }
        }
    }
}

/// The nearest face of the box is its top, so the character has a floor below it and no wall.
#[test]
fn a_character_that_starts_deep_in_a_large_box_goes_no_deeper() {
    let half_size = 50.0;
    let top = 60.0;
    for shape in [Run::default().shape, CAPSULE] {
        for depth in [1.5, 3.0, 20.0] {
            for walk in [0.0, WALK_SPEED] {
                let start = Vec3::new(0.1, top + CHARACTER_HALF_EXTENTS.y - depth, 0.2);
                let run = Run {
                    shape: shape.clone(),
                    start,
                    walk,
                    gravity_on_floor: true,
                    steps: 60,
                    ..Run::default()
                };
                let deep_box = |world: &mut World| {
                    let center = Vec3::Y * (top - half_size);
                    spawn_box(world, Quat::IDENTITY, center, Vec3::splat(half_size), 0.0);
                };
                let trace = simulate(deep_box, Quat::IDENTITY, run);
                for step in &trace {
                    assert!(
                        step.position.y > start.y - 1.0e-3 && !step.on_wall,
                        "{shape:?} at a depth of {depth} goes from {start} to {}",
                        step.position
                    );
                }
                let end = trace.last().expect("a run has steps").position;
                assert!((end.x - start.x - walk).abs() < 0.01, "{shape:?}: {end}");
            }
        }
    }
}
