use phi_core::{Entity, Transform3D, World};
use phi_scene::{set_parent, Body, BodyKind, CharacterBody, KeepTransform};

use crate::followed_body::followed_body;

/// A chain from the top down, and its last entity as the anchor.
fn chain(
    world: &mut World,
    bodies: &[Option<BodyKind>],
    character_at: Option<usize>,
) -> Vec<Entity> {
    let mut entities: Vec<Entity> = Vec::new();
    for (index, kind) in bodies.iter().enumerate() {
        let entity = world.spawn();
        world.insert_component(entity, Transform3D::default());
        if let Some(kind) = kind {
            world.insert_component(
                entity,
                Body {
                    kind: *kind,
                    ..Default::default()
                },
            );
        }
        if character_at == Some(index) {
            world.insert_component(entity, CharacterBody::default());
        }
        if let Some(&parent) = entities.last() {
            set_parent(world, entity, Some(parent), KeepTransform::Local).unwrap();
        }
        entities.push(entity);
    }
    entities
}

#[test]
fn the_walk_passes_kinematic_and_fixed_bodies_and_stops_at_a_character_body() {
    let mut world = World::new();
    let kinds = [
        None,
        Some(BodyKind::Static),
        Some(BodyKind::Kinematic),
        None,
    ];
    let entities = chain(&mut world, &kinds, Some(0));
    assert_eq!(followed_body(&world, entities[3]), Some(entities[0]));
}

#[test]
fn the_walk_stops_at_the_first_dynamic_body() {
    let mut world = World::new();
    let kinds = [
        Some(BodyKind::Dynamic),
        Some(BodyKind::Dynamic),
        Some(BodyKind::Kinematic),
        None,
    ];
    let entities = chain(&mut world, &kinds, None);
    assert_eq!(followed_body(&world, entities[3]), Some(entities[1]));
}

#[test]
fn the_anchor_with_a_dynamic_body_is_its_own_followed_body() {
    let mut world = World::new();
    let kinds = [None, Some(BodyKind::Dynamic)];
    let entities = chain(&mut world, &kinds, Some(0));
    assert_eq!(followed_body(&world, entities[1]), Some(entities[1]));
}

#[test]
fn with_no_dynamic_body_and_no_character_body_the_nearest_body_is_the_followed_body() {
    let mut world = World::new();
    let kinds = [Some(BodyKind::Static), Some(BodyKind::Kinematic), None];
    let entities = chain(&mut world, &kinds, None);
    assert_eq!(followed_body(&world, entities[2]), Some(entities[1]));
}

#[test]
fn a_model_with_no_body_above_it_has_no_followed_body() {
    let mut world = World::new();
    let entities = chain(&mut world, &[None, None], None);
    assert_eq!(followed_body(&world, entities[1]), None);
}
