use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{CharacterBody, Collider3D, ColliderShape3D};

use super::PhysicsWorld3D;
use crate::{CharacterMove3D, PhysicsSettings};

/// The character starts on the flat floor, with its capsule bottom at the floor top.
const START: Vec3 = Vec3::new(0.0, 0.9, 0.0);

const FIXED_DT: f32 = 1.0 / 60.0;
const GRAVITY: f32 = 15.0;
const RUN_SPEED: f32 = 5.0;
/// The steps in which a character that starts above the floor lands on it.
const LANDING_STEPS: usize = 10;
const RAMP_ANGLE: f32 = std::f32::consts::FRAC_PI_6;
const RAMP_HALF_THICKNESS: f32 = 0.5;

fn spawn_box(world: &mut World, center: Vec3, half_extents: Vec3) {
    spawn_tilted_box(world, center, half_extents, Quat::IDENTITY);
}

fn spawn_tilted_box(world: &mut World, center: Vec3, half_extents: Vec3, rotation: Quat) {
    let entity = world.spawn();
    world.insert_component(
        entity,
        Transform3D {
            position: center,
            rotation,
            scale: Vec3::ONE,
        },
    );
    world.insert_component(
        entity,
        Collider3D {
            shape: ColliderShape3D::Box { half_extents },
            ..Default::default()
        },
    );
}

/// A capsule character of the size of the Lukos Path 2 player, standing on the floor top at 0.
fn character_world(floor: impl FnOnce(&mut World)) -> (World, Entity) {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity: Vec3::ZERO,
        ..Default::default()
    });
    floor(&mut world);
    let character = world.spawn();
    world.insert_component(character, Transform3D::from_xyz(0.0, 0.9, 0.0));
    world.insert_component(character, CharacterBody::default());
    world.insert_component(
        character,
        Collider3D {
            shape: ColliderShape3D::Capsule {
                radius: 0.35,
                height: 1.8,
            },
            ..Default::default()
        },
    );
    (world, character)
}

struct Step {
    position: Vec3,
    velocity: Vec3,
    on_floor: bool,
}

/// Moves the character as a platformer controller does: `control` sets the horizontal velocity,
/// and gravity applies only when the last move had no floor.
fn simulate(
    world: &World,
    character: Entity,
    start: Vec3,
    steps: usize,
    mut control: impl FnMut(&mut Vec3),
) -> Vec<Step> {
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(world);
    let mut position = start;
    let mut velocity = Vec3::ZERO;
    let mut on_floor = false;
    let mut trace = Vec::new();
    for _ in 0..steps {
        if !on_floor {
            velocity.y -= GRAVITY * FIXED_DT;
        }
        control(&mut velocity);
        let movement = physics
            .move_and_slide(&CharacterMove3D {
                entity: character,
                position,
                rotation: Quat::IDENTITY,
                velocity,
                settings: CharacterBody::default(),
                fixed_dt: FIXED_DT,
            })
            .unwrap();
        position = movement.position;
        velocity = movement.velocity;
        on_floor = movement.floor_normal.is_some();
        trace.push(Step {
            position,
            velocity,
            on_floor,
        });
    }
    trace
}

/// The steps after landing that had no floor.
fn steps_without_floor(trace: &[Step]) -> Vec<usize> {
    (LANDING_STEPS..trace.len())
        .filter(|&step| !trace[step].on_floor)
        .collect()
}

fn run_at_full_speed(velocity: &mut Vec3) {
    velocity.x = RUN_SPEED;
}

/// A 30 degree ramp that goes up along +X, and a point just above its top at `x`.
fn ramp(world: &mut World) {
    spawn_tilted_box(
        world,
        Vec3::ZERO,
        Vec3::new(40.0, RAMP_HALF_THICKNESS, 4.0),
        Quat::from_rotation_z(RAMP_ANGLE),
    );
}

fn above_ramp(x: f32) -> Vec3 {
    let top = x * RAMP_ANGLE.tan() + RAMP_HALF_THICKNESS / RAMP_ANGLE.cos();
    Vec3::new(x, top + 1.2, 0.0)
}

#[test]
fn a_character_that_runs_on_a_flat_floor_stays_on_the_floor_in_each_step() {
    let (world, character) = character_world(|world| {
        spawn_box(world, Vec3::new(0.0, -0.5, 0.0), Vec3::new(100.0, 0.5, 4.0));
    });
    let trace = simulate(&world, character, START, 300, run_at_full_speed);
    let missing = steps_without_floor(&trace);
    assert!(missing.is_empty(), "steps with no floor: {missing:?}");
}

#[test]
fn a_character_that_runs_over_tile_seams_stays_on_the_floor_in_each_step() {
    let (world, character) = character_world(|world| {
        for tile in -2..20 {
            spawn_box(
                world,
                Vec3::new(tile as f32 * 2.0, -0.5, 0.0),
                Vec3::new(1.0, 0.5, 4.0),
            );
        }
    });
    let trace = simulate(&world, character, START, 300, run_at_full_speed);
    let missing = steps_without_floor(&trace);
    assert!(missing.is_empty(), "steps with no floor: {missing:?}");
}

#[test]
fn a_character_that_speeds_up_on_a_ramp_reaches_its_run_speed_and_keeps_the_floor() {
    let (world, character) = character_world(ramp);
    let speed_up = |velocity: &mut Vec3| {
        velocity.x = (velocity.x + 20.0 * FIXED_DT).min(RUN_SPEED);
    };
    let trace = simulate(&world, character, above_ramp(-10.0), 120, speed_up);
    let missing = steps_without_floor(&trace);
    assert!(missing.is_empty(), "steps with no floor: {missing:?}");
    let last = trace.last().unwrap();
    assert!(
        last.velocity.x > 0.9 * RUN_SPEED,
        "velocity after 2 s: {:?}",
        last.velocity
    );
}

#[test]
fn a_character_that_lands_on_a_ramp_stands_still() {
    let (world, character) = character_world(ramp);
    // No input: only gravity changes the velocity, as in Godot with floor_stop_on_slope.
    let trace = simulate(&world, character, above_ramp(0.0), 120, |_| {});
    let missing = steps_without_floor(&trace);
    assert!(missing.is_empty(), "steps with no floor: {missing:?}");
    let drift = trace[119].position - trace[59].position;
    assert!(drift.length() < 0.01, "drift in 1 s: {drift:?}");
    assert!(
        trace[119].velocity.length() < 0.01,
        "velocity: {:?}",
        trace[119].velocity
    );
}
