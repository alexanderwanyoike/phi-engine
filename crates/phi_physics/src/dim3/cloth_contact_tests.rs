//! The surface collider of a soft body of cloth: its layers and its mask.

use phi_core::{Entity, Transform3D, Vec3, World};
use phi_scene::{Collider3D, ColliderShape3D, CollisionLayerNames};

use super::cloth_tests::{model, piece, pieces, step, COLLAR};
use crate::{PhysicsSettings, PhysicsWorld3D};

/// The top of a box below the collar, where the strip falls.
const SHELF_TOP: f32 = COLLAR.y - 0.15;

fn world_with_layers() -> World {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        layers: CollisionLayerNames::new(vec!["world".into(), "cloth".into(), "other".into()])
            .unwrap(),
        ..PhysicsSettings::default()
    });
    world
}

fn spawn_box(world: &mut World, center: Vec3, half_extents: Vec3, layer: &str) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, Transform3D::from_xyz(center.x, center.y, center.z));
    world.insert_component(
        entity,
        Collider3D {
            shape: ColliderShape3D::Box { half_extents },
            layers: vec![layer.to_owned()],
            ..Default::default()
        },
    );
    entity
}

/// A strip with the layer `cloth` and the mask `mask`, which falls onto a shelf of the layer
/// `world`. Gives the lowest particle after one second.
fn fall_on_shelf(mask: &str) -> f32 {
    let mut world = world_with_layers();
    let half = Vec3::new(0.6, 0.05, 0.6);
    spawn_box(
        &mut world,
        Vec3::new(0.0, SHELF_TOP - half.y, 0.0),
        half,
        "world",
    );
    let root = model(&mut world, |root| {
        let mut strip = piece("strip", root, Vec3::ZERO);
        strip.layers = vec!["cloth".to_owned()];
        strip.mask = Some(vec![mask.to_owned()]);
        vec![strip]
    });
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 60);
    let positions = &pieces(&world, root)[0].positions;
    positions
        .iter()
        .map(|place| place.y)
        .fold(f32::MAX, f32::min)
}

#[test]
fn a_strip_touches_a_collider_on_its_mask_and_not_one_off_it() {
    let lowest = fall_on_shelf("world");
    assert!(
        lowest > SHELF_TOP,
        "the strip on the shelf goes down to {lowest}"
    );
    let lowest = fall_on_shelf("other");
    assert!(
        lowest < SHELF_TOP - 0.05,
        "the strip through the shelf goes down to {lowest}"
    );
}
