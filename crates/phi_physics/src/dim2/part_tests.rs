use std::f32::consts::FRAC_PI_2;

use phi_core::{Transform2D, Vec2, World};
use phi_scene::{set_parent, Body, ColliderShape2D, KeepTransform};

use super::unit_square::unit_square;
use crate::{PhysicsWorld2D, QueryOptions2D, ShapeOverlapQuery2D};

/// The parent mirrors its x axis, and the body has a quarter turn. So the part is at the place
/// where the scene draws it, and not at the opposite side of the body.
#[test]
fn a_part_of_a_turned_body_below_a_mirror_is_at_its_place() {
    let mut world = World::new();
    let mirror = world.spawn();
    world.insert_component(mirror, Transform2D::default().with_scale(-1.0, 1.0));
    let body = world.spawn();
    world.insert_component(body, Transform2D::default().with_rotation(FRAC_PI_2));
    world.insert_component(body, Body::default());
    let part = world.spawn();
    world.insert_component(part, Transform2D::from_xy(3.0, 0.0));
    world.insert_component(part, unit_square());
    for (child, parent) in [(body, mirror), (part, body)] {
        set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
    }
    let place = phi_scene::world_transform_2d(&world, part)
        .unwrap()
        .affine
        .translation;
    assert!(place.abs_diff_eq(Vec2::new(0.0, 3.0), 1e-5), "{place}");
    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);

    let hits = physics
        .intersect_shape(
            "test",
            &ShapeOverlapQuery2D {
                shape: ColliderShape2D::Circle { radius: 0.1 },
                position: place,
                options: QueryOptions2D::default(),
            },
        )
        .unwrap();
    assert_eq!(hits, [part]);
}
