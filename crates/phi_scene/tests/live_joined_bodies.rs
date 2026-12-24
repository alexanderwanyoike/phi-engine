//! A live 2D collider without its own body cannot join a 3D body above it, as in a scene file.

use phi_core::{Entity, Name, Transform2D, Transform3D, World};
use phi_scene::{
    apply_scene_command, set_parent, Body, Collider2D, KeepTransform, SceneCommand, SceneError,
};

fn child(world: &mut World, name: &str, parent: Entity) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, Name(name.to_owned()));
    world.insert_component(entity, Transform2D::default());
    set_parent(world, entity, Some(parent), KeepTransform::Local).unwrap();
    entity
}

/// An entity with both transforms, so its body is a 3D body.
fn cart(world: &mut World) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, Name("Cart".to_owned()));
    world.insert_component(entity, Transform2D::default());
    world.insert_component(entity, Transform3D::default());
    entity
}

fn add_collider(world: &mut World, entity: Entity) -> Result<(), SceneError> {
    let command = SceneCommand::SetCollider2D {
        id: entity.to_u64(),
        collider: Some(Collider2D::default()),
    };
    apply_scene_command(world, command).map(drop)
}

fn refusal(flag: Entity, cart: Entity) -> String {
    format!(
        "entity {}.collider2d: the 2D collider of \"Flag\" cannot join the 3D body \"Cart\" \
         (entity {}). Give the collider its own body, or remove transform3d from the 3D body",
        flag.to_u64(),
        cart.to_u64()
    )
}

#[test]
fn a_2d_collider_is_refused_below_a_3d_body() {
    let mut world = World::new();
    let cart = cart(&mut world);
    world.insert_component(cart, Body::default());
    let group = child(&mut world, "Group", cart);
    let flag = child(&mut world, "Flag", group);

    let error = add_collider(&mut world, flag).unwrap_err().to_string();
    assert_eq!(error, refusal(flag, cart));
    assert!(world.get_component::<Collider2D>(flag).is_none());
}

#[test]
fn a_2d_collider_with_its_own_body_stays_below_a_3d_body() {
    let mut world = World::new();
    let cart = cart(&mut world);
    world.insert_component(cart, Body::default());
    let flag = child(&mut world, "Flag", cart);
    world.insert_component(flag, Body::default());

    add_collider(&mut world, flag).unwrap();
    assert!(world.get_component::<Collider2D>(flag).is_some());
}
