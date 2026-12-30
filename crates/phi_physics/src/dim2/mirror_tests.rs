use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};

use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{world_transform_2d, BodyKind, Collider2D, ColliderShape2D};

use super::scene::{add_body, collider_of, edit, spawn, weightless_world};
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

/// The lengths are equal, so a turn below this parent gives no skew.
fn mirrored(signs: Vec2) -> Transform2D {
    Transform2D::from_xy(3.0, 4.0)
        .with_rotation(FRAC_PI_6)
        .with_scale(signs.x * 2.0, signs.y * 2.0)
}

fn turned() -> Transform2D {
    Transform2D::from_xy(1.0, 2.0)
        .with_rotation(FRAC_PI_6)
        .with_scale(1.0, 2.0)
}

#[test]
fn a_turned_child_below_a_mirrored_parent_is_at_its_sprite() {
    for signs in SIGNS {
        let mut world = weightless_world();
        let parent = spawn(&mut world, mirrored(signs), None);
        let child = spawn_triangle(&mut world, turned(), Some(parent));
        let group = spawn(&mut world, mirrored(signs), Some(parent));
        let grandchild = spawn_triangle(&mut world, turned(), Some(group));
        let mut physics = PhysicsWorld2D::default();
        physics.prepare_queries(&world);

        for (name, entity) in [("child", child), ("grandchild", grandchild)] {
            let case = format!("{name} below {signs}");
            assert_collider_is_at_sprite(&physics, &world, entity, &case);
        }
    }
}

#[test]
fn a_dynamic_child_below_a_mirrored_parent_stays_at_its_sprite() {
    for signs in SIGNS {
        for spin in [0.0, 3.0] {
            let case = format!("below {signs} with the spin {spin}");
            let mut world = weightless_world();
            let parent = spawn(&mut world, mirrored(signs), None);
            let child = spawn_triangle(&mut world, turned(), Some(parent));
            add_body(&mut world, child, BodyKind::Dynamic);
            let mut physics = PhysicsWorld2D::default();
            physics.prepare_queries(&world);
            let handle = physics.bodies[&child.index].handle;
            physics.rapier.bodies[handle].set_angvel(spin, true);
            let before = sprite_points(&world, child);

            for _ in 0..30 {
                physics.step(&mut world);
            }

            assert_collider_is_at_sprite(&physics, &world, child, &case);
            let after = sprite_points(&world, child);
            let moved = (0..3).any(|index| !after[index].abs_diff_eq(before[index], 1e-3));
            assert_eq!(
                moved,
                spin != 0.0,
                "{case}: the sprite moves only with a spin"
            );
        }
    }
}

#[test]
fn a_turned_part_below_a_mirrored_body_is_at_its_sprite() {
    for signs in SIGNS {
        let mut world = weightless_world();
        let body = spawn(&mut world, mirrored(signs), None);
        let part = spawn_triangle(&mut world, turned(), Some(body));
        let group = spawn(&mut world, mirrored(signs), Some(body));
        let deep_part = spawn_triangle(&mut world, turned(), Some(group));
        let child_body = spawn(&mut world, mirrored(signs), Some(body));
        let child_part = spawn_triangle(&mut world, turned(), Some(child_body));
        for body in [body, child_body] {
            add_body(&mut world, body, BodyKind::Static);
        }
        let mut physics = PhysicsWorld2D::default();
        physics.prepare_queries(&world);

        for (name, entity) in [
            ("part", part),
            ("part of a group", deep_part),
            ("part of a child body", child_part),
        ] {
            let case = format!("{name} below {signs}");
            assert_collider_is_at_sprite(&physics, &world, entity, &case);
        }
    }
}

/// A turn of 90 degrees swaps the axes, so the unequal lengths of the parent give no skew.
#[test]
fn the_colliders_of_a_body_are_at_their_sprites_when_it_turns_below_unequal_lengths() {
    for signs in SIGNS {
        let mut world = weightless_world();
        let stretched = Transform2D::default().with_scale(signs.x, signs.y * 3.0);
        let parent = spawn(&mut world, stretched, None);
        let quarter_turn = Transform2D::from_xy(1.0, 2.0).with_rotation(FRAC_PI_2);
        let body = spawn_triangle(&mut world, quarter_turn, Some(parent));
        add_body(&mut world, body, BodyKind::Static);
        let part = spawn_triangle(&mut world, Transform2D::from_xy(1.0, 2.0), Some(body));
        let mut physics = PhysicsWorld2D::default();
        physics.prepare_queries(&world);

        for entity in [body, part] {
            assert_collider_is_at_sprite(&physics, &world, entity, &format!("below {signs}"));
        }
    }
}

/// Games turn a figure to its other side in this way.
#[test]
fn a_turned_part_follows_a_mirror_that_comes_and_goes() {
    let mut world = weightless_world();
    let body = spawn(&mut world, Transform2D::from_xy(3.0, 4.0), None);
    add_body(&mut world, body, BodyKind::Kinematic);
    let part = spawn_triangle(&mut world, turned(), Some(body));
    let mut physics = PhysicsWorld2D::default();

    for scale_x in [1.0, -1.0, 1.0, -1.0] {
        edit(&mut world, body).scale.x = scale_x;
        physics.step(&mut world);

        assert_collider_is_at_sprite(&physics, &world, part, &format!("scale.x of {scale_x}"));
        assert_eq!(physics.rapier.colliders.len(), 1);
    }
}

/// A new pose in each step would rebuild the query tree and wake the body.
#[test]
fn a_part_keeps_its_exact_pose_when_its_body_turns_below_a_mirrored_parent() {
    let mut world = weightless_world();
    let parent = spawn(
        &mut world,
        Transform2D::default().with_scale(-1.0, 1.0),
        None,
    );
    let body = spawn(&mut world, Transform2D::default(), Some(parent));
    add_body(&mut world, body, BodyKind::Static);
    let part = spawn_triangle(&mut world, turned(), Some(body));
    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);
    let relative = |physics: &PhysicsWorld2D| {
        let collider = &physics.rapier.colliders[collider_of(physics, part)];
        *collider.position_wrt_parent().unwrap()
    };
    let first = relative(&physics);

    for angle in [0.3, 1.0, -2.0] {
        edit(&mut world, body).rotation = angle;
        physics.prepare_queries(&world);

        assert_eq!(relative(&physics), first, "the angle {angle}");
        assert_collider_is_at_sprite(&physics, &world, part, &format!("the angle {angle}"));
    }
}
