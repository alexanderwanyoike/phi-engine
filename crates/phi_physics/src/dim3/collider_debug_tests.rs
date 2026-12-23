use phi_core::{Transform3D, Vec3, World};
use phi_scene::Collider3D;

use super::collider_debug::collect;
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
