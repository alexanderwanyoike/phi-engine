//! A live collider without its own body cannot join a body of the other physics world above it,
//! as in a scene file.

use phi_core::{Entity, Name, Transform2D, Transform3D, World};
use phi_scene::{
    apply_scene_command, set_parent, Body, BodyKind, Collider2D, Collider3D, InterpolatedPose2D,
    KeepTransform, SceneCommand, SceneError,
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
    set_collider(world, entity, Some(Collider2D::default()))
}

fn set_collider(
    world: &mut World,
    entity: Entity,
    collider: Option<Collider2D>,
) -> Result<(), SceneError> {
    let id = entity.to_u64();
    apply_scene_command(world, SceneCommand::SetCollider2D { id, collider }).map(drop)
}

fn set_body(world: &mut World, entity: Entity, body: Option<Body>) -> Result<(), SceneError> {
    let id = entity.to_u64();
    apply_scene_command(world, SceneCommand::SetBody { id, body }).map(drop)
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

#[test]
fn a_body_change_is_refused_when_a_2d_collider_below_it_would_join_a_3d_body() {
    let mut world = World::new();
    let cart = cart(&mut world);
    let group = child(&mut world, "Group", cart);
    world.insert_component(group, Body::default());
    let flag = child(&mut world, "Flag", group);
    add_collider(&mut world, flag).unwrap();

    // The collider joins the 2D body of the group, which is nearer than the body of the cart.
    set_body(&mut world, cart, Some(Body::default())).unwrap();
    let error = set_body(&mut world, group, None).unwrap_err().to_string();
    assert_eq!(error, refusal(flag, cart));
    assert!(world.get_component::<Body>(group).is_some());

    set_body(&mut world, cart, None).unwrap();
    set_body(&mut world, group, None).unwrap();
    let error = set_body(&mut world, cart, Some(Body::default())).unwrap_err();
    assert_eq!(error.to_string(), refusal(flag, cart));
    assert!(world.get_component::<Body>(cart).is_none());
}

#[test]
fn a_component_that_is_not_there_can_go_away_above_an_old_mix() {
    let mut world = World::new();
    let cart = cart(&mut world);
    world.insert_component(cart, Body::default());
    let flag = child(&mut world, "Flag", cart);
    world.insert_component(flag, Collider2D::default());

    set_collider(&mut world, cart, None).unwrap();
}

#[test]
fn a_cart_that_becomes_a_3d_body_loses_its_2d_pose_and_cannot_take_a_2d_collider_below_it() {
    let mut world = World::new();
    let cart = cart(&mut world);
    world.insert_component(
        cart,
        Body {
            kind: BodyKind::Kinematic,
            ..Body::default()
        },
    );
    world.insert_component(cart, Collider2D::default());
    let pose = InterpolatedPose2D::new(Transform2D::default());
    world.insert_component(cart, pose);
    let flag = child(&mut world, "Flag", cart);
    add_collider(&mut world, flag).unwrap();

    // Without its 2D collider, a body with both transforms is a 3D body.
    let error = set_collider(&mut world, cart, None).unwrap_err();
    assert_eq!(error.to_string(), refusal(flag, cart));
    assert!(world.get_component::<InterpolatedPose2D>(cart).is_some());

    set_collider(&mut world, flag, None).unwrap();
    set_collider(&mut world, cart, None).unwrap();
    assert!(world.get_component::<InterpolatedPose2D>(cart).is_none());
}

#[test]
fn a_3d_collider_is_refused_below_a_2d_body() {
    let mut world = World::new();
    let board = cart(&mut world);
    world.insert_component(board, Name("Board".to_owned()));
    world.insert_component(board, Body::default());
    world.insert_component(board, Collider2D::default());
    let peg = world.spawn();
    world.insert_component(peg, Name("Peg".to_owned()));
    world.insert_component(peg, Transform3D::default());
    set_parent(&mut world, peg, Some(board), KeepTransform::Local).unwrap();

    let id = peg.to_u64();
    let collider = Some(Collider3D::default());
    let error = apply_scene_command(&mut world, SceneCommand::SetCollider3D { id, collider })
        .unwrap_err()
        .to_string();

    let expected = format!(
        "entity {}.collider3d: the 3D collider of \"Peg\" cannot join the 2D body \"Board\" \
         (entity {}). Give the collider its own body, or move it below a 3D body",
        peg.to_u64(),
        board.to_u64()
    );
    assert_eq!(error, expected);
    assert!(world.get_component::<Collider3D>(peg).is_none());
}

#[test]
fn a_body_change_is_refused_when_a_3d_collider_below_it_would_join_a_2d_body() {
    let mut world = World::new();
    let board = cart(&mut world);
    world.insert_component(board, Name("Board".to_owned()));
    world.insert_component(board, Body::default());
    world.insert_component(board, Collider2D::default());
    let wheel = world.spawn();
    world.insert_component(wheel, Name("Wheel".to_owned()));
    world.insert_component(wheel, Transform3D::default());
    world.insert_component(wheel, Body::default());
    set_parent(&mut world, wheel, Some(board), KeepTransform::Local).unwrap();
    let peg = world.spawn();
    world.insert_component(peg, Name("Peg".to_owned()));
    world.insert_component(peg, Transform3D::default());
    world.insert_component(peg, Collider3D::default());
    set_parent(&mut world, peg, Some(wheel), KeepTransform::Local).unwrap();

    let error = set_body(&mut world, wheel, None).unwrap_err().to_string();

    let expected = format!(
        "entity {}.collider3d: the 3D collider of \"Peg\" cannot join the 2D body \"Board\" \
         (entity {}). Give the collider its own body, or move it below a 3D body",
        peg.to_u64(),
        board.to_u64()
    );
    assert_eq!(error, expected);
    assert!(world.get_component::<Body>(wheel).is_some());
}
