//! A body settled when it is dynamic in Rapier and sleeps.

use phi_core::{Entity, Transform3D, Vec3, World};
use phi_scene::{Body, BodyKind, Collider3D, ColliderShape3D};

use crate::PhysicsWorld3D;

fn spawn_box(world: &mut World, center: Vec3, size: Vec3, kind: BodyKind) -> Entity {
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
    world.insert_component(
        entity,
        Body {
            kind,
            ..Default::default()
        },
    );
    entity
}

fn step(physics: &mut PhysicsWorld3D, world: &mut World, steps: usize) {
    for _ in 0..steps {
        physics.prepare_step(world);
        physics.step(world);
    }
}

#[test]
fn a_body_settles_only_after_it_sleeps_as_a_dynamic_body() {
    let mut world = World::new();
    spawn_box(
        &mut world,
        Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(8.0, 1.0, 8.0),
        BodyKind::Static,
    );
    let crate_box = spawn_box(
        &mut world,
        Vec3::new(0.0, 0.5, 0.0),
        Vec3::ONE,
        BodyKind::Kinematic,
    );
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 600);
    assert!(physics.body(crate_box).unwrap().is_sleeping());
    assert!(!physics.is_settled(crate_box), "a kinematic body settled");

    world.get_component_mut::<Body>(crate_box).unwrap().kind = BodyKind::Dynamic;
    physics.prepare_step(&mut world);
    assert!(
        !physics.is_settled(crate_box),
        "settled before a dynamic step"
    );
    physics.step(&mut world);
    assert!(!physics.is_settled(crate_box), "settled after one step");
    step(&mut physics, &mut world, 600);
    assert!(
        physics.is_settled(crate_box),
        "the crate on the floor did not settle"
    );

    world.despawn(crate_box);
    step(&mut physics, &mut world, 1);
    assert!(!physics.is_settled(crate_box), "a despawned body settled");
}
