use phi_core::{Transform2D, World};
use phi_scene::{Body, BodyKind, Collider3D};

use super::physics_world::PhysicsWorld;

#[test]
fn a_3d_collider_with_only_a_2d_transform_is_not_in_the_3d_world() {
    let mut world = World::new();
    let entity = world.spawn();
    world.insert_component(entity, Collider3D::default());
    world.insert_component(entity, Transform2D::from_xy(3.0, 0.0));
    world.insert_component(
        entity,
        Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        },
    );
    let mut physics = PhysicsWorld::default();
    physics.step(&mut world);
    assert!(
        physics.body(entity).is_none(),
        "the body is at the 3D origin, and not at the place of the entity"
    );
}
