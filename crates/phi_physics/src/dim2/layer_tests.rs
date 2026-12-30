use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{Collider2D, CollisionLayerNames, PhysicsEvents};

use super::unit_square::unit_square;
use crate::{PhysicsWorld2D, QueryOptions2D, RayQuery2D};

fn world() -> World {
    let layers = ["world", "player", "trigger", "props"].map(str::to_owned);
    let mut world = World::new();
    world.insert_resource(CollisionLayerNames::new(layers.to_vec()).unwrap());
    world
}

fn spawn(world: &mut World, x: f32, collider: Collider2D) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::from_xy(x, 0.0));
    world.insert_component(entity, collider);
    entity
}

fn on_layer(layer: &str) -> Collider2D {
    Collider2D {
        layers: vec![layer.to_owned()],
        ..unit_square()
    }
}

#[test]
fn a_sensor_overlaps_only_the_layer_in_its_mask() {
    let mut world = world();
    let sensor = spawn(
        &mut world,
        0.0,
        Collider2D {
            sensor: true,
            mask: Some(vec!["player".to_owned()]),
            ..on_layer("trigger")
        },
    );
    let player = spawn(&mut world, -0.6, on_layer("player"));
    spawn(&mut world, 0.6, on_layer("props"));
    PhysicsWorld2D::default().step(&mut world);

    let events = &world.get_resource::<PhysicsEvents>().unwrap().0;
    let pairs: Vec<_> = events
        .iter()
        .map(|event| (event.first, event.second))
        .collect();
    assert_eq!(pairs, [(sensor, player)]);
}

#[test]
fn a_ray_mask_ignores_a_closer_collider_on_another_layer() {
    let mut world = world();
    let prop = spawn(&mut world, 2.0, on_layer("props"));
    let wall = spawn(&mut world, 4.0, on_layer("world"));
    let mut physics = PhysicsWorld2D::default();
    physics.prepare_queries(&world);
    let mut hit = |mask: Option<Vec<String>>| {
        let query = RayQuery2D {
            from: Vec2::ZERO,
            direction: Vec2::X,
            max_distance: 10.0,
            options: QueryOptions2D {
                mask,
                ..Default::default()
            },
        };
        physics
            .intersect_ray("test", &query)
            .unwrap()
            .unwrap()
            .entity
    };

    assert_eq!(hit(None), prop);
    assert_eq!(hit(Some(vec!["world".to_owned()])), wall);
}
