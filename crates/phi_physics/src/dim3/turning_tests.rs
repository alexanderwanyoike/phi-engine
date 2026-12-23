use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{set_parent, Body, BodyKind, Collider3D, KeepTransform};
use rapier3d::geometry::ColliderHandle;

use super::dim::rapier_math;
use crate::PhysicsSettings;
use crate::PhysicsWorld3D;

const LONG: Vec3 = Vec3::new(0.5, 1.0, 2.0);

fn weightless_world() -> World {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity: Vec3::ZERO,
        ..Default::default()
    });
    world
}

fn spawn(world: &mut World, transform: Transform3D) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    entity
}

fn spawn_box(
    world: &mut World,
    kind: BodyKind,
    transform: Transform3D,
    parent: Option<Entity>,
) -> Entity {
    let entity = spawn(world, transform);
    world.insert_component(entity, Collider3D::default());
    let body = Body {
        kind,
        ..Default::default()
    };
    world.insert_component(entity, body);
    set_parent(world, entity, parent, KeepTransform::Local).unwrap();
    entity
}

/// Parents that stretch each axis by the same length. One is also a mirror, and one has the scale
/// that a matrix can give for lengths of 1.
fn uniform_parents() -> [Transform3D; 5] {
    let turned = Transform3D::default().with_rotation(Quat::from_rotation_y(0.7));
    [
        Transform3D::default(),
        Transform3D::default().with_scale(Vec3::splat(2.0)),
        turned.with_scale(Vec3::splat(1.7)),
        turned.with_scale(Vec3::new(-1.0, 1.0, 1.0)),
        turned.with_scale(Vec3::new(1.000_000_1, 1.0, 1.0)),
    ]
}

fn collider(physics: &PhysicsWorld3D, entity: Entity) -> ColliderHandle {
    let [collider] = physics.body(entity).unwrap().colliders() else {
        panic!("the body has one collider");
    };
    *collider
}

fn half_extents(physics: &PhysicsWorld3D, entity: Entity) -> Vec3 {
    let collider = &physics.rapier.colliders[collider(physics, entity)];
    let size = collider.shape().as_cuboid().unwrap().half_extents;
    Vec3::from_array(size.to_array())
}

#[test]
fn a_dynamic_child_that_spins_keeps_its_collider() {
    for parent in uniform_parents() {
        for scale in [Vec3::ONE, LONG] {
            let case = format!("the scale {scale} below {parent:?}");
            let mut world = weightless_world();
            let parent = spawn(&mut world, parent);
            let child = Transform3D::default().with_scale(scale);
            let child = spawn_box(&mut world, BodyKind::Dynamic, child, Some(parent));
            let mut physics = PhysicsWorld3D::default();
            physics.prepare_queries(&world);
            let first = collider(&physics, child);
            let body = physics.bodies[&child.index].handle;
            let spin = rapier_math::vector(Vec3::new(3.0, 2.0, 1.0));
            physics.rapier.bodies[body].set_angvel(spin, true);

            for step in 0..200 {
                physics.step(&mut world);
                assert_eq!(collider(&physics, child), first, "step {step}, {case}");
            }
            let rotation = world.get_component::<Transform3D>(child).unwrap().rotation;
            assert_ne!(rotation, Quat::IDENTITY, "the child turned, {case}");
        }
    }
}

#[test]
fn a_child_keeps_its_collider_when_a_game_turns_it_or_its_parent() {
    for kind in [BodyKind::Static, BodyKind::Kinematic, BodyKind::Dynamic] {
        for sensor in [false, true] {
            for turn_parent in [false, true] {
                let mut world = weightless_world();
                let [_, _, parent, ..] = uniform_parents();
                let parent = spawn(&mut world, parent);
                let child = Transform3D::default().with_scale(LONG);
                let child = spawn_box(&mut world, kind, child, Some(parent));
                world.get_component_mut::<Collider3D>(child).unwrap().sensor = sensor;
                let mut physics = PhysicsWorld3D::default();
                physics.prepare_queries(&world);
                let first = collider(&physics, child);

                let turning = if turn_parent { parent } else { child };
                for step in 0..200 {
                    let transform = world.get_component_mut::<Transform3D>(turning).unwrap();
                    transform.rotation = Quat::from_rotation_z(step as f32 * 0.05);
                    physics.step(&mut world);
                    assert_eq!(
                        collider(&physics, child),
                        first,
                        "step {step}, {kind:?}, sensor {sensor}, turn the parent {turn_parent}"
                    );
                }
            }
        }
    }
}

/// A change of the parent that keeps the world transform reads the new scale from a matrix.
#[test]
fn a_child_keeps_its_collider_below_a_group_that_left_a_turned_parent() {
    let mut world = weightless_world();
    let turn = Quat::from_rotation_z(0.4) * Quat::from_rotation_y(0.7);
    let old_parent = Transform3D::default().with_scale(Vec3::splat(1.7));
    let old_parent = spawn(&mut world, old_parent.with_rotation(turn));
    let group = Transform3D::default().with_rotation(Quat::from_rotation_x(0.3));
    let group = spawn(&mut world, group);
    set_parent(&mut world, group, Some(old_parent), KeepTransform::Local).unwrap();
    set_parent(&mut world, group, None, KeepTransform::World).unwrap();
    let scale = world.get_component::<Transform3D>(group).unwrap().scale;
    assert_ne!(scale, Vec3::splat(scale.x), "the matrix gives other bits");
    let child = Transform3D::default();
    let child = spawn_box(&mut world, BodyKind::Kinematic, child, Some(group));
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    let first = collider(&physics, child);

    for step in 0..200 {
        let transform = world.get_component_mut::<Transform3D>(child).unwrap();
        transform.rotation = Quat::from_rotation_z(step as f32 * 0.05);
        physics.step(&mut world);
        assert_eq!(collider(&physics, child), first, "step {step}");
    }
}

/// The step in which the last box of a pile sleeps.
fn step_of_rest(parent: Option<Transform3D>) -> Option<usize> {
    let mut world = World::new();
    let floor = Transform3D::from_xyz(0.0, -1.0, 0.0).with_scale(Vec3::new(50.0, 1.0, 50.0));
    let floor = spawn(&mut world, floor);
    world.insert_component(floor, Collider3D::default());
    let parent = parent.map(|transform| spawn(&mut world, transform));
    let boxes: Vec<_> = (0..12)
        .map(|index| {
            let index = index as f32;
            let place = Transform3D::from_xyz(index % 3.0 * 0.8, index * 0.6, index % 2.0 * 0.8)
                .with_rotation(Quat::from_rotation_z(index * 0.3));
            spawn_box(&mut world, BodyKind::Dynamic, place, parent)
        })
        .collect();
    let mut physics = PhysicsWorld3D::default();
    (0..3000).find(|_| {
        physics.step(&mut world);
        let mut bodies = boxes.iter().map(|&entity| physics.body(entity).unwrap());
        bodies.all(|body| body.is_sleeping())
    })
}

#[test]
fn a_pile_below_a_parent_comes_to_rest_as_a_pile_with_no_parent() {
    let with_no_parent = step_of_rest(None).expect("a pile with no parent rests");

    let below_a_parent = step_of_rest(Some(Transform3D::default()));

    assert!(
        below_a_parent.is_some(),
        "no rest in 3000 steps, but in {with_no_parent}"
    );
}

#[test]
fn a_new_scale_of_the_child_or_the_parent_changes_the_collider() {
    let mut world = weightless_world();
    let parent = spawn(&mut world, Transform3D::default());
    let child = Transform3D::default();
    let child = spawn_box(&mut world, BodyKind::Dynamic, child, Some(parent));
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    assert_eq!(half_extents(&physics, child), Vec3::splat(0.5));

    for (entity, size) in [(parent, 1.0), (child, 2.0)] {
        world
            .get_component_mut::<Transform3D>(entity)
            .unwrap()
            .scale = Vec3::splat(2.0);
        physics.prepare_queries(&world);
        assert_eq!(half_extents(&physics, child), Vec3::splat(size));
    }
}
