use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{CharacterBody, Collider3D, ColliderShape3D};

use super::PhysicsWorld3D;
use crate::{CharacterMove3D, PhysicsSettings};

const FIXED_DT: f32 = 1.0 / 60.0;
const GRAVITY: f32 = 15.0;
const RUN_SPEED: f32 = 5.0;

fn spawn_box(world: &mut World, center: Vec3, half_extents: Vec3) {
    let entity = world.spawn();
    world.insert_component(entity, Transform3D::from_xyz(center.x, center.y, center.z));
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

/// Runs along +X as a platformer controller does: gravity only when the last move had no floor.
/// Returns the steps that had no floor.
fn steps_without_floor(world: &World, character: Entity, steps: usize) -> Vec<usize> {
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(world);
    let mut position = Vec3::new(0.0, 0.9, 0.0);
    let mut velocity = Vec3::new(RUN_SPEED, -GRAVITY * FIXED_DT, 0.0);
    let mut on_floor = false;
    let mut missing = Vec::new();
    for step in 0..steps {
        if !on_floor {
            velocity.y -= GRAVITY * FIXED_DT;
        }
        velocity.x = RUN_SPEED;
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
        // The first steps land the character on the floor.
        if step >= 10 && !on_floor {
            missing.push(step);
        }
    }
    missing
}

#[test]
fn a_character_that_runs_on_a_flat_floor_stays_on_the_floor_in_each_step() {
    let (world, character) = character_world(|world| {
        spawn_box(world, Vec3::new(0.0, -0.5, 0.0), Vec3::new(100.0, 0.5, 4.0));
    });
    let missing = steps_without_floor(&world, character, 300);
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
    let missing = steps_without_floor(&world, character, 300);
    assert!(missing.is_empty(), "steps with no floor: {missing:?}");
}
