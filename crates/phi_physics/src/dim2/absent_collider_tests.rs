use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{
    set_parent, Body, BodyImpulse2D, BodyImpulses2D, BodyKind, Collider2D, ColliderShape2D,
    KeepTransform, PhysicsEventKind, PhysicsEvents,
};

use super::unit_square::unit_square;
use crate::{PhysicsSettings, PhysicsWorld2D, QueryOptions2D, ShapeOverlapQuery2D};

/// A polygon with no area, as after a scale of zero on one axis. Physics cannot make its shape.
fn flat_polygon() -> Collider2D {
    Collider2D {
        shape: ColliderShape2D::Polygon {
            points: vec![Vec2::new(-0.5, 0.0), Vec2::new(0.5, 0.0), Vec2::ZERO],
        },
        ..Default::default()
    }
}

/// A world without gravity that has one dynamic body.
fn world_with(collider: Collider2D) -> (World, Entity) {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity_2d: Vec2::ZERO,
        ..Default::default()
    });
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::default());
    world.insert_component(entity, collider);
    world.insert_component(
        entity,
        Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        },
    );
    (world, entity)
}

fn velocity_after_an_impulse(
    world: &mut World,
    physics: &mut PhysicsWorld2D,
    entity: Entity,
) -> f32 {
    let before = physics.body(entity).map_or(0.0, |body| body.linvel().x);
    world.insert_resource(BodyImpulses2D(vec![BodyImpulse2D {
        entity,
        impulse: Vec2::X,
        at: None,
    }]));
    physics.step(world);
    physics.body(entity).unwrap().linvel().x - before
}

#[test]
fn only_the_colliders_that_exist_give_a_body_its_mass() {
    let (mut world, entity) = world_with(flat_polygon());
    let mut physics = PhysicsWorld2D::default();
    let absent = velocity_after_an_impulse(&mut world, &mut physics, entity);
    assert!((absent - 1.0).abs() < 1e-5, "a mass of 1: {absent}");

    // A square of 1 by 1 with a density of 4 has a mass of 4.
    world.insert_component(
        entity,
        Collider2D {
            density: 4.0,
            ..unit_square()
        },
    );
    let square = velocity_after_an_impulse(&mut world, &mut physics, entity);
    assert!((square - 0.25).abs() < 1e-5, "a mass of 4: {square}");

    world.insert_component(entity, flat_polygon());
    let absent = velocity_after_an_impulse(&mut world, &mut physics, entity);
    assert!((absent - 1.0).abs() < 1e-5, "a mass of 1 again: {absent}");
}

#[test]
fn a_collider_that_does_not_exist_gives_one_warning_until_the_fault_goes_away() {
    let (mut world, entity) = world_with(flat_polygon());
    let mut physics = PhysicsWorld2D::default();
    let mut steps = |world: &mut World, collider: Option<Collider2D>| {
        world.remove_component::<Collider2D>(entity);
        if let Some(collider) = collider {
            world.insert_component(entity, collider);
        }
        for _ in 0..60 {
            physics.prepare_step(world);
            physics.step(world);
        }
    };

    let log = phi_test_log::log_text_at(tracing::Level::WARN, || {
        steps(&mut world, Some(flat_polygon()));
        steps(&mut world, Some(unit_square()));
        steps(&mut world, Some(flat_polygon()));
        steps(&mut world, None);
        steps(&mut world, Some(flat_polygon()));
    });

    assert_eq!(log.matches("cannot make its shape").count(), 3, "{log}");
}

/// The sensor changes to a flat polygon and back. A second body is inside it all the time.
#[test]
fn a_collider_that_loses_its_shape_and_gets_it_back_is_correct_in_both_directions() {
    let (mut world, sensor) = world_with(Collider2D {
        sensor: true,
        ..unit_square()
    });
    let visitor = world.spawn();
    world.insert_component(visitor, Transform2D::from_xy(0.25, 0.0));
    world.insert_component(visitor, unit_square());
    let mut physics = PhysicsWorld2D::default();
    let mut step = |world: &mut World, collider: Option<Collider2D>| {
        if let Some(collider) = collider {
            world.insert_component(sensor, collider);
        }
        physics.prepare_step(world);
        physics.step(world);
        physics.prepare_queries(world);
        let hits = physics
            .intersect_shape(
                "test",
                &ShapeOverlapQuery2D {
                    shape: ColliderShape2D::Circle { radius: 0.1 },
                    position: Vec2::new(-0.4, 0.0),
                    options: QueryOptions2D {
                        include_sensors: true,
                        ..Default::default()
                    },
                },
            )
            .unwrap();
        let mass = physics.body(sensor).unwrap().mass();
        let events: Vec<_> = world
            .get_resource::<PhysicsEvents>()
            .unwrap()
            .0
            .iter()
            .map(|event| event.kind)
            .collect();
        (mass, hits, events)
    };
    let square = |density| Collider2D {
        sensor: true,
        density,
        ..unit_square()
    };
    let absent = Collider2D {
        sensor: true,
        ..flat_polygon()
    };

    assert_eq!(
        step(&mut world, Some(square(4.0))),
        (4.0, vec![sensor], vec![PhysicsEventKind::TriggerEnter])
    );
    assert_eq!(step(&mut world, None), (4.0, vec![sensor], vec![]));
    assert_eq!(
        step(&mut world, Some(absent)),
        (1.0, vec![], vec![PhysicsEventKind::TriggerExit])
    );
    assert_eq!(step(&mut world, None), (1.0, vec![], vec![]));
    assert_eq!(
        step(&mut world, Some(square(4.0))),
        (4.0, vec![sensor], vec![PhysicsEventKind::TriggerEnter])
    );
}

#[test]
fn a_new_part_with_the_index_of_an_old_part_gives_its_own_warning() {
    let (mut world, body) = world_with(unit_square());
    let mut physics = PhysicsWorld2D::default();
    let mut spawn_part = |world: &mut World| {
        let part = world.spawn();
        world.insert_component(part, Transform2D::default());
        world.insert_component(part, flat_polygon());
        set_parent(world, part, Some(body), KeepTransform::Local).unwrap();
        physics.step(world);
        part
    };

    let log = phi_test_log::log_text_at(tracing::Level::WARN, || {
        let old = spawn_part(&mut world);
        world.despawn(old);
        let new = spawn_part(&mut world);
        assert_eq!(old.index, new.index);
        assert_ne!(old, new);
    });

    assert_eq!(log.matches("cannot make its shape").count(), 2, "{log}");
}
