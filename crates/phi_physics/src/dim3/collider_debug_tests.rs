use phi_core::{Transform3D, Vec3, World};
use phi_scene::{CharacterBody, Collider3D};

use super::collider_debug::collect;
use crate::collider_kind::ColliderKind;
use crate::PhysicsSettings;

#[test]
fn debug_lines_follow_the_scaled_collider_offset() {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        debug_view: true,
        ..Default::default()
    });
    let entity = world.spawn();
    world.insert_component(
        entity,
        Transform3D::from_xyz(2.0, 0.0, 0.0).with_scale(Vec3::splat(2.0)),
    );
    world.insert_component(
        entity,
        Collider3D {
            offset: Vec3::new(4.0, 0.0, 0.0),
            ..Default::default()
        },
    );
    let lines = collect(&world).unwrap().lines_3d;
    assert!(!lines.is_empty());
    let x = lines.iter().flat_map(|line| [line.start.x, line.end.x]);
    let min = x.clone().fold(f32::INFINITY, f32::min);
    let max = x.fold(f32::NEG_INFINITY, f32::max);
    assert_eq!((min, max), (9.0, 11.0));
}

#[test]
fn a_3d_character_and_a_3d_sensor_have_their_own_colours() {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        debug_view: true,
        ..Default::default()
    });
    let character = world.spawn();
    world.insert_component(character, Transform3D::from_xyz(-5.0, 0.0, 0.0));
    world.insert_component(character, Collider3D::default());
    world.insert_component(character, CharacterBody::default());
    let sensor = world.spawn();
    world.insert_component(sensor, Transform3D::from_xyz(5.0, 0.0, 0.0));
    world.insert_component(
        sensor,
        Collider3D {
            sensor: true,
            ..Default::default()
        },
    );

    let lines = collect(&world).unwrap().lines_3d;
    for (side, kind) in [(-1.0, ColliderKind::Character), (1.0, ColliderKind::Sensor)] {
        let colours: Vec<_> = lines
            .iter()
            .filter(|line| line.start.x * side > 0.0)
            .map(|line| line.color)
            .collect();
        assert!(!colours.is_empty(), "no line of the {kind:?} collider");
        assert!(colours.iter().all(|colour| *colour == kind.colour()));
    }
}

/// Unlike Godot, a hidden tree keeps its debug lines, because it still collides.
#[test]
fn a_hidden_collider_keeps_its_debug_lines() {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        debug_view: true,
        ..Default::default()
    });
    let entity = world.spawn();
    world.insert_component(entity, Transform3D::default());
    world.insert_component(entity, Collider3D::default());
    world.insert_component(entity, phi_scene::Hidden);
    phi_scene::propagate_transforms(&mut world);
    assert!(!collect(&world).unwrap().lines_3d.is_empty());
}
