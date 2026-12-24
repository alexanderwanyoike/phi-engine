//! A change of the gravity in a running game reaches the bodies that sleep.

use phi_core::{Entity, Transform3D, Vec3, World};
use phi_scene::{Body, BodyKind, Collider3D, ColliderShape3D};

use crate::{PhysicsSettings, PhysicsWorld3D};

const DOWN: Vec3 = Vec3::new(0.0, -9.81, 0.0);
const UP: Vec3 = Vec3::new(0.0, 9.81, 0.0);

fn set_gravity(world: &mut World, gravity: Vec3) {
    world.resource_or_default::<PhysicsSettings>().gravity = gravity;
}

fn spawn_box(world: &mut World, center: Vec3, size: Vec3) -> Entity {
    let entity = world.spawn();
    world.insert_component(
        entity,
        Transform3D {
            position: center,
            ..Default::default()
        },
    );
    world.insert_component(
        entity,
        Collider3D {
            shape: ColliderShape3D::Box {
                half_extents: size / 2.0,
            },
            ..Default::default()
        },
    );
    entity
}

/// A crate that fell on the floor and sleeps there.
fn sleeping_crate() -> (World, PhysicsWorld3D, Entity) {
    let mut world = World::new();
    set_gravity(&mut world, DOWN);
    spawn_box(
        &mut world,
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(8.0, 1.0, 8.0),
    );
    let body = spawn_box(&mut world, Vec3::new(0.0, 0.6, 0.0), Vec3::ONE);
    world.insert_component(
        body,
        Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        },
    );
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 600);
    assert!(physics.body(body).unwrap().is_sleeping());
    (world, physics, body)
}

fn step(physics: &mut PhysicsWorld3D, world: &mut World, steps: usize) {
    for _ in 0..steps {
        physics.step(world);
    }
}

fn height(world: &World, entity: Entity) -> f32 {
    world
        .get_component::<Transform3D>(entity)
        .unwrap()
        .position
        .y
}

#[test]
fn a_crate_that_sleeps_follows_a_new_gravity() {
    let (mut world, mut physics, body) = sleeping_crate();
    let floor = height(&world, body);

    set_gravity(&mut world, UP);
    step(&mut physics, &mut world, 30);
    let height = height(&world, body);
    assert!(height > floor + 0.5, "the crate is at {height}");
}

#[test]
fn a_crate_sleeps_on_with_the_same_gravity() {
    let (mut world, mut physics, body) = sleeping_crate();
    set_gravity(&mut world, DOWN);
    // The gravity of the other dimension belongs to the other physics world.
    world.resource_or_default::<PhysicsSettings>().gravity_2d = phi_core::Vec2::Y;
    for _ in 0..30 {
        physics.step(&mut world);
        assert!(physics.body(body).unwrap().is_sleeping());
    }
}
