//! Rust code or a tool can make a mix of 2D and 3D in a running game, and physics tells it. A 2D
//! body can have both transforms, so a 3D collider can get below it.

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

#[test]
fn an_entity_with_both_colliders_warns_once_in_both_worlds_until_it_is_correct_again() {
    let mut world = World::new();
    let shelf = world.spawn();
    world.insert_component(shelf, Name("Shelf".to_owned()));
    world.insert_component(shelf, Transform3D::default());
    let crate_entity = world.spawn();
    world.insert_component(crate_entity, Name("Crate".to_owned()));
    world.insert_component(crate_entity, Transform3D::default());
    world.insert_component(crate_entity, Body::default());
    world.insert_component(crate_entity, Collider3D::default());
    set_parent(&mut world, crate_entity, Some(shelf), KeepTransform::Local).unwrap();
    let mut physics_3d = PhysicsWorld::default();
    let mut physics_2d = crate::PhysicsWorld2D::default();

    let mut window = |world: &mut World, mixed: bool, count: usize| {
        if mixed {
            world.insert_component(crate_entity, Collider2D::default());
        } else {
            world.remove_component::<Collider2D>(crate_entity);
        }
        phi_test_log::log_text_at(tracing::Level::WARN, || {
            for _ in 0..count {
                physics_3d.step(world);
                physics_2d.step(world);
            }
        })
    };
    let logs = [
        window(&mut world, true, 60),
        window(&mut world, false, 5),
        window(&mut world, true, 60),
    ];

    let warning = format!(
        "Physics passes over \"Shelf/Crate\" (entity {}), because it has both a 2D collider and \
         a 3D collider. Remove one of them",
        crate_entity.to_u64()
    );
    let counts = logs.each_ref().map(|log| log.matches(&warning).count());
    assert_eq!(counts, [1, 0, 1], "{logs:?}");
    let all = logs
        .each_ref()
        .map(|log| log.matches("Physics passes over").count());
    assert_eq!(all, counts, "{logs:?}");
    assert!(logs[1].is_empty(), "{}", logs[1]);
}

#[test]
fn a_3d_collider_with_only_a_2d_transform_warns_once() {
    let mut world = World::new();
    let peg = world.spawn();
    world.insert_component(peg, Name("Peg".to_owned()));
    world.insert_component(peg, Transform2D::default());
    world.insert_component(peg, Collider3D::default());
    let mut physics = PhysicsWorld::default();

    let log = phi_test_log::log_text_at(tracing::Level::WARN, || {
        for _ in 0..60 {
            physics.step(&mut world);
        }
    });

    let warning = format!(
        "Physics passes over \"Peg\" (entity {}), because its 3D collider has a 2D transform and \
         no 3D transform. Give it a transform3d, or change its collider3d to a collider2d",
        peg.to_u64()
    );
    assert_eq!(log.matches(&warning).count(), 1, "{log}");
}
