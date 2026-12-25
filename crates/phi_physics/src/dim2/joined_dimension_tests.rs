//! A script or a tool can put a 2D collider below a 3D body in a running game, and Rust code can
//! give a 2D collider only a 3D transform. The loader refuses these in a file, so physics tells
//! them at run time.

use phi_core::{Name, Transform2D, Transform3D, World};
use phi_scene::{BodyKind, Collider2D, Collider3D};

use super::scene::{add_body, spawn, spawn_part, weightless_world};
use crate::PhysicsWorld2D;

fn steps(physics: &mut PhysicsWorld2D, world: &mut World, count: usize) {
    for _ in 0..count {
        physics.step(world);
    }
}

#[test]
fn a_2d_collider_below_a_3d_body_warns_once_until_the_tree_is_correct_again() {
    let mut world = weightless_world();
    let cart = spawn(&mut world, Transform2D::default(), None);
    world.insert_component(cart, Name("Cart".to_owned()));
    add_body(&mut world, cart, BodyKind::Dynamic);
    let group = spawn(&mut world, Transform2D::default(), Some(cart));
    world.insert_component(group, Name("Group".to_owned()));
    let flag = spawn_part(&mut world, Transform2D::default(), Some(group));
    world.insert_component(flag, Name("Flag".to_owned()));
    assert!(world.get_component::<Collider2D>(flag).is_some());
    let mut physics = PhysicsWorld2D::default();

    let mut window = |world: &mut World, transform_3d: bool, count: usize| {
        if transform_3d {
            world.insert_component(cart, Transform3D::default());
        } else {
            world.remove_component::<Transform3D>(cart);
        }
        phi_test_log::log_text_at(tracing::Level::WARN, || steps(&mut physics, world, count))
    };
    let logs = [
        window(&mut world, true, 60),
        window(&mut world, false, 5),
        window(&mut world, true, 60),
    ];

    let warning = format!(
        "The 2D collider \"Cart/Group/Flag\" (entity {}) cannot join the 3D body \"Cart\" \
         (entity {}) above it, so physics passes over that body. Give the collider its own \
         body, or remove transform3d from the 3D body",
        flag.to_u64(),
        cart.to_u64()
    );
    let counts = logs.each_ref().map(|log| log.matches(&warning).count());
    assert_eq!(counts, [1, 0, 1], "{logs:?}");
    assert!(logs[1].is_empty(), "{}", logs[1]);
}

#[test]
fn the_warning_for_a_3d_body_with_a_3d_collider_also_says_to_change_that_collider() {
    let mut world = weightless_world();
    let cart = spawn(&mut world, Transform2D::default(), None);
    world.insert_component(cart, Name("Cart".to_owned()));
    world.insert_component(cart, Transform3D::default());
    world.insert_component(cart, Collider3D::default());
    add_body(&mut world, cart, BodyKind::Dynamic);
    let flag = spawn_part(&mut world, Transform2D::default(), Some(cart));
    world.insert_component(flag, Name("Flag".to_owned()));
    let mut physics = PhysicsWorld2D::default();

    let log = phi_test_log::log_text_at(tracing::Level::WARN, || physics.step(&mut world));

    assert!(
        log.contains(
            "Give the collider its own body, or remove transform3d from the 3D body and change \
             its collider3d to a collider2d"
        ),
        "{log}"
    );
}

#[test]
fn a_2d_collider_with_only_a_3d_transform_warns_once() {
    let mut world = weightless_world();
    let flag = world.spawn();
    world.insert_component(flag, Name("Flag".to_owned()));
    world.insert_component(flag, Transform3D::default());
    world.insert_component(flag, Collider2D::default());
    let mut physics = PhysicsWorld2D::default();

    let log =
        phi_test_log::log_text_at(tracing::Level::WARN, || steps(&mut physics, &mut world, 60));

    let warning = format!(
        "Physics passes over \"Flag\" (entity {}), because its 2D collider has a 3D transform and \
         no 2D transform. Give it a transform2d, or change its collider2d to a collider3d",
        flag.to_u64()
    );
    assert_eq!(log.matches(&warning).count(), 1, "{log}");
}
