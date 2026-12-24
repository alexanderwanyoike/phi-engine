use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{world_transform_2d, BodyKind, Collider2D, ColliderShape2D};

use super::scene::{add_body, collider_of, spawn, weightless_world};
use crate::PhysicsWorld2D;

const OFFSET: Vec2 = Vec2::new(1.0, 2.0);

/// No mirror and no turn puts this triangle on itself.
const TRIANGLE: [Vec2; 3] = [
    Vec2::new(-0.5, -0.25),
    Vec2::new(1.0, -0.25),
    Vec2::new(-0.5, 0.75),
];

/// Each combination of a plus and a minus on the two axes.
const SIGNS: [Vec2; 4] = [
    Vec2::ONE,
    Vec2::new(-1.0, 1.0),
    Vec2::new(1.0, -1.0),
    Vec2::NEG_ONE,
];

fn spawn_triangle(world: &mut World, transform: Transform2D, parent: Option<Entity>) -> Entity {
    let entity = spawn(world, transform, parent);
    world.insert_component(
        entity,
        Collider2D {
            shape: ColliderShape2D::Polygon {
                points: TRIANGLE.to_vec(),
            },
            offset: OFFSET,
            ..Default::default()
        },
    );
    entity
}

/// The renderer draws a point of a sprite at the world matrix of the entity times the point.
fn sprite_points(world: &World, entity: Entity) -> [Vec2; 3] {
    let affine = world_transform_2d(world, entity).unwrap().affine;
    TRIANGLE.map(|point| affine.transform_point2(OFFSET + point))
}

fn collider_points(physics: &PhysicsWorld2D, entity: Entity) -> Vec<Vec2> {
    let collider = &physics.rapier.colliders[collider_of(physics, entity)];
    let polygon = collider.shape().as_convex_polygon().unwrap();
    let points = polygon.points().iter();
    points
        .map(|&point| Vec2::from_array((*collider.position() * point).to_array()))
        .collect()
}

/// A mirror changes the order of the points, so each one can agree with any other.
fn assert_collider_is_at_sprite(
    physics: &PhysicsWorld2D,
    world: &World,
    entity: Entity,
    case: &str,
) {
    let sprite = sprite_points(world, entity);
    let collider = collider_points(physics, entity);
    assert!(
        sprite
            .iter()
            .all(|point| collider.iter().any(|other| other.abs_diff_eq(*point, 1e-4))),
        "{case}: the sprite has the points {sprite:?}, but the collider has {collider:?}"
    );
}

#[test]
fn an_offset_polygon_is_at_its_sprite_for_each_sign_of_its_scale() {
    for signs in SIGNS {
        let mut world = weightless_world();
        let transform = Transform2D::from_xy(3.0, 4.0).with_scale(signs.x, signs.y * 2.0);
        let root = spawn_triangle(&mut world, transform, None);
        let group = spawn(&mut world, Transform2D::from_xy(5.0, 6.0), None);
        let child = spawn_triangle(&mut world, transform, Some(group));
        let body = spawn(&mut world, Transform2D::default(), None);
        add_body(&mut world, body, BodyKind::Static);
        let part = spawn_triangle(&mut world, transform, Some(body));
        let mut physics = PhysicsWorld2D::default();
        physics.prepare_queries(&world);

        for (name, entity) in [("root", root), ("child", child), ("part", part)] {
            let case = format!("{name} with {signs}");
            assert_collider_is_at_sprite(&physics, &world, entity, &case);
        }
    }
}
