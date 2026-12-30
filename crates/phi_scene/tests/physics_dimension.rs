use phi_core::{Entity, Transform2D, Transform3D, World};
use phi_scene::{physics_dimension, Body, CharacterBody, Collider2D, Collider3D, PhysicsDimension};
use PhysicsDimension::{Three, Two};

fn collider_2d(world: &mut World, entity: Entity) {
    world.insert_component(entity, Collider2D::default());
}

fn collider_3d(world: &mut World, entity: Entity) {
    world.insert_component(entity, Collider3D::default());
}

fn body(world: &mut World, entity: Entity) {
    world.insert_component(entity, Body::default());
}

fn character(world: &mut World, entity: Entity) {
    world.insert_component(entity, CharacterBody::default());
}

fn both_colliders(world: &mut World, entity: Entity) {
    collider_2d(world, entity);
    collider_3d(world, entity);
}

fn nothing(_: &mut World, _: Entity) {}

fn dimension(
    physics: fn(&mut World, Entity),
    transform_2d: bool,
    transform_3d: bool,
) -> Option<PhysicsDimension> {
    let mut world = World::new();
    let entity = world.spawn();
    physics(&mut world, entity);
    if transform_2d {
        world.insert_component(entity, Transform2D::default());
    }
    if transform_3d {
        world.insert_component(entity, Transform3D::default());
    }
    physics_dimension(&world, entity)
}

/// The expected values are for no transform, only 2D, only 3D and both transforms.
fn check(physics: fn(&mut World, Entity), expected: [Option<PhysicsDimension>; 4]) {
    let transforms = [(false, false), (true, false), (false, true), (true, true)];
    let found = transforms.map(|(two, three)| dimension(physics, two, three));
    assert_eq!(found, expected);
}

#[test]
fn a_2d_collider_is_in_the_2d_world_but_not_with_only_a_3d_transform() {
    check(collider_2d, [Some(Two), Some(Two), None, Some(Two)]);
}

#[test]
fn a_3d_collider_is_in_the_3d_world_but_not_with_only_a_2d_transform() {
    check(collider_3d, [Some(Three), None, Some(Three), Some(Three)]);
}

#[test]
fn a_body_without_a_collider_takes_its_transform_and_3d_comes_first() {
    check(body, [None, Some(Two), Some(Three), Some(Three)]);
    check(character, [None, Some(Two), Some(Three), Some(Three)]);
}

#[test]
fn an_entity_with_both_colliders_is_in_no_world() {
    check(both_colliders, [None; 4]);
}

#[test]
fn an_entity_without_a_body_and_a_collider_is_in_no_world() {
    check(nothing, [None; 4]);
}
