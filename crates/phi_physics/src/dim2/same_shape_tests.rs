use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{BodyKind, Collider2D, ColliderShape2D, PhysicsEventKind, PhysicsEvents};

use super::dim::same_shape;
use super::scene::{add_body, collider_of, edit, spawn, spawn_part, weightless_world};
use crate::{PhysicsWorld2D, QueryOptions2D, ShapeOverlapQuery2D};

const OFFSET: Vec2 = Vec2::new(0.5, 0.25);

/// A kinematic player inside a large sensor.
fn player_in_a_sensor(shape: ColliderShape2D) -> (World, Entity) {
    let mut world = weightless_world();
    let sensor = Transform2D::default().with_scale(8.0, 8.0);
    let sensor = spawn_part(&mut world, sensor, None);
    world
        .get_component_mut::<Collider2D>(sensor)
        .unwrap()
        .sensor = true;
    let player = spawn(&mut world, Transform2D::default(), None);
    add_body(&mut world, player, BodyKind::Kinematic);
    world.insert_component(
        player,
        Collider2D {
            shape,
            offset: OFFSET,
            ..Default::default()
        },
    );
    (world, player)
}

fn step(physics: &mut PhysicsWorld2D, world: &mut World) -> Vec<PhysicsEventKind> {
    physics.prepare_step(world);
    physics.step(world);
    let events = &world.get_resource::<PhysicsEvents>().unwrap().0;
    events.iter().map(|event| event.kind).collect()
}

fn scales_of_a_player_that_turns_around() -> [Vec2; 4] {
    [
        Vec2::new(-1.0, 1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(1.0, -1.0),
        Vec2::new(-1.0, 1.0),
    ]
}

/// A new collider would lose its contacts. The offset still goes to the other side.
#[test]
fn a_player_that_turns_its_sprite_inside_a_sensor_keeps_its_collider() {
    for shape in [
        ColliderShape2D::Rectangle {
            half_extents: Vec2::new(0.5, 0.25),
        },
        ColliderShape2D::Circle { radius: 0.5 },
        ColliderShape2D::Capsule {
            radius: 0.25,
            height: 1.0,
        },
    ] {
        let (mut world, player) = player_in_a_sensor(shape.clone());
        let mut physics = PhysicsWorld2D::default();
        let entered = step(&mut physics, &mut world);
        assert_eq!(entered, [PhysicsEventKind::TriggerEnter]);
        let first = collider_of(&physics, player);

        for scale in scales_of_a_player_that_turns_around() {
            edit(&mut world, player).scale = scale;
            let events = step(&mut physics, &mut world);

            assert_eq!(collider_of(&physics, player), first, "{shape:?}, {scale}");
            assert_eq!(events, [], "{shape:?}, {scale}");
            let place = physics.rapier.colliders[first].translation();
            assert_eq!(place.to_array(), (OFFSET * scale).to_array(), "{shape:?}");
        }
    }
}

/// Each change is smaller than the tolerance. The collider keeps the size that made it, so all
/// changes together must give a new collider.
#[test]
fn small_changes_of_the_scale_keep_the_collider_and_do_not_add_up() {
    const TOLERANCE: f32 = 1e-5;
    let mut world = weightless_world();
    let entity = spawn_part(&mut world, Transform2D::default(), None);
    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);
    let first = collider_of(&physics, entity);

    for index in 1..=100 {
        let scale = 1.0 + index as f32 * TOLERANCE * 0.3;
        edit(&mut world, entity).scale = Vec2::splat(scale);
        physics.prepare_queries(&world);

        let handle = collider_of(&physics, entity);
        assert_eq!(handle == first, index <= 3, "change {index}");
        let size = physics.rapier.colliders[handle].shape().as_cuboid();
        let width = size.unwrap().half_extents.x * 2.0;
        assert!(
            (width - scale).abs() <= TOLERANCE * 1.1,
            "change {index}: {width} != {scale}"
        );
    }
}

/// A polygon that is not symmetric needs a new collider after a mirror. A script must not see it.
#[test]
fn a_polygon_that_turns_around_inside_a_sensor_gives_no_event_and_one_hit() {
    let (mut world, player) = player_in_a_sensor(ColliderShape2D::Polygon {
        points: vec![
            Vec2::new(-0.5, -0.25),
            Vec2::new(1.0, -0.25),
            Vec2::new(-0.5, 0.75),
        ],
    });
    let mut physics = PhysicsWorld2D::default();
    let entered = step(&mut physics, &mut world);
    assert_eq!(entered, [PhysicsEventKind::TriggerEnter]);

    for scale in scales_of_a_player_that_turns_around() {
        edit(&mut world, player).scale = scale;
        assert_eq!(step(&mut physics, &mut world), [], "{scale}");
        physics.prepare_queries(&world);
        // Only the long side of the triangle is at this place.
        let hits = physics.intersect_shape(
            "test",
            &ShapeOverlapQuery2D {
                shape: ColliderShape2D::Circle { radius: 0.05 },
                position: scale * (OFFSET + Vec2::new(0.8, -0.2)),
                options: QueryOptions2D::default(),
            },
        );
        assert_eq!(hits.unwrap(), [player], "{scale}");
        assert_eq!(physics.rapier.colliders.len(), 2, "{scale}");
    }
}

/// The collider is beside the body and rests on a narrow floor. After the turn, it is at the other
/// side, where no floor is.
#[test]
fn a_sleeping_body_that_turns_its_sprite_away_from_its_floor_falls() {
    let mut world = World::new();
    spawn_part(&mut world, Transform2D::from_xy(2.0, -0.5), None);
    let body = spawn_part(&mut world, Transform2D::from_xy(0.0, 0.5), None);
    world.get_component_mut::<Collider2D>(body).unwrap().offset = Vec2::new(2.0, 0.0);
    add_body(&mut world, body, BodyKind::Dynamic);
    let mut physics = PhysicsWorld2D::default();
    let center = |physics: &PhysicsWorld2D| physics.body(body).unwrap().center_of_mass().x;
    for _ in 0..240 {
        physics.step(&mut world);
    }
    assert!(physics.body(body).unwrap().is_sleeping());
    assert!((center(&physics) - 2.0).abs() < 1e-3);

    edit(&mut world, body).scale.x = -1.0;
    for _ in 0..60 {
        physics.step(&mut world);
    }
    assert!((center(&physics) + 2.0).abs() < 1e-3);
    let y = edit(&mut world, body).position.y;
    assert!(y < -2.0, "the body falls: {y}");
}

#[test]
fn a_new_scale_of_one_axis_changes_only_the_shapes_that_use_this_axis() {
    let rectangle = ColliderShape2D::Rectangle {
        half_extents: Vec2::ONE,
    };
    let circle = ColliderShape2D::Circle { radius: 1.0 };
    let capsule = ColliderShape2D::Capsule {
        radius: 0.5,
        height: 2.0,
    };
    let polygon = ColliderShape2D::Polygon {
        points: vec![Vec2::ZERO, Vec2::X, Vec2::Y],
    };
    for (shape, made, now, same) in [
        (&rectangle, [1.0, 1.0], [1.0, 0.5], false),
        (&rectangle, [1.0, 1.0], [0.5, 1.0], false),
        (&rectangle, [0.0, 1.0], [-0.0, 1.0], true),
        (&rectangle, [0.0, 1.0], [0.001, 1.0], false),
        (&circle, [1.0, 1.0], [1.0, 0.5], true),
        (&circle, [1.0, 1.0], [1.0, 2.0], false),
        (&capsule, [1.0, 1.0], [1.0, 0.8], false),
        // A capsule is never shorter than two radii.
        (&capsule, [1.0, 0.4], [1.0, 0.2], true),
        (&polygon, [1.0, 1.0], [1.0, 0.5], false),
        (&polygon, [1.0, 1.0], [-1.0, 1.0], false),
    ] {
        assert_eq!(
            same_shape(shape, made.into(), now.into()),
            same,
            "{shape:?} from {made:?} to {now:?}"
        );
    }
}
