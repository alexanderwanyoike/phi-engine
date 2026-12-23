use std::f32::consts::TAU;

use phi_core::{Transform2D, Vec2, World};
use phi_scene::{Collider2D, ColliderShape2D};

use crate::{PhysicsWorld2D, QueryOptions2D, ShapeOverlapQuery2D};

fn has_collider(points: Vec<Vec2>, scale: Vec2) -> bool {
    let mut world = World::new();
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::default().with_scale(scale.x, scale.y));
    world.insert_component(
        entity,
        Collider2D {
            shape: ColliderShape2D::Polygon { points },
            ..Default::default()
        },
    );
    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);
    let hits = physics.intersect_shape(&ShapeOverlapQuery2D {
        shape: ColliderShape2D::Circle { radius: 0.1 },
        position: Vec2::ZERO,
        options: QueryOptions2D::default(),
    });
    hits.unwrap() == [entity]
}

/// Each edge of this triangle keeps a length when one axis has a scale of zero.
#[test]
fn a_polygon_has_no_collider_if_its_scale_leaves_it_no_area() {
    let triangle = || {
        vec![
            Vec2::new(-1.0, -0.8),
            Vec2::new(1.0, -0.5),
            Vec2::new(0.2, 1.0),
        ]
    };
    assert!(has_collider(triangle(), Vec2::ONE));
    for scale in [Vec2::X, Vec2::Y, Vec2::ZERO] {
        assert!(!has_collider(triangle(), scale), "the scale {scale}");
    }
}

/// The edges of a round polygon are almost straight, and it keeps all its points.
#[test]
fn a_very_round_polygon_has_a_collider() {
    let points = (0..2000)
        .map(|index| Vec2::from_angle(index as f32 * TAU / 2000.0))
        .collect();
    assert!(has_collider(points, Vec2::ONE));
}
