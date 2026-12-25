//! A 2D body can have both transforms, so a 3D collider can get below it in a running game.

use phi_core::{Name, Transform2D, Transform3D, World};
use phi_scene::{set_parent, Body, Collider2D, Collider3D, KeepTransform};

use super::physics_world::PhysicsWorld;

#[test]
fn a_3d_collider_below_a_2d_body_warns_once() {
    let mut world = World::new();
    let board = world.spawn();
    world.insert_component(board, Name("Board".to_owned()));
    world.insert_component(board, Transform2D::default());
    world.insert_component(board, Transform3D::default());
    world.insert_component(board, Body::default());
    world.insert_component(board, Collider2D::default());
    let peg = world.spawn();
    world.insert_component(peg, Name("Peg".to_owned()));
    world.insert_component(peg, Transform3D::default());
    world.insert_component(peg, Collider3D::default());
    set_parent(&mut world, peg, Some(board), KeepTransform::Local).unwrap();
    let mut physics = PhysicsWorld::default();

    let log = phi_test_log::log_text_at(tracing::Level::WARN, || {
        for _ in 0..60 {
            physics.step(&mut world);
        }
    });

    let warning = format!(
        "The 3D collider \"Board/Peg\" (entity {}) cannot join the 2D body \"Board\" (entity {}) \
         above it, so physics passes over that body. Give the collider its own body, or move it \
         below a 3D body",
        peg.to_u64(),
        board.to_u64()
    );
    assert_eq!(log.matches(&warning).count(), 1, "{log}");
}
