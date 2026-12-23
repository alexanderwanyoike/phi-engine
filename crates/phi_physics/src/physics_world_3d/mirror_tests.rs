use phi_core::{Entity, Transform3D, Vec3, World};
use phi_scene::{set_parent, world_transform_3d, Body, Collider3D, ColliderShape3D, KeepTransform};

use super::PhysicsWorld3D;
use crate::PhysicsSettings;

const HALF_EXTENTS: Vec3 = Vec3::new(0.5, 0.25, 0.125);
const OFFSET: Vec3 = Vec3::new(1.0, 2.0, 0.5);

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(PhysicsSettings {
        gravity: Vec3::ZERO,
        ..Default::default()
    });
    world
}

fn spawn(world: &mut World, transform: Transform3D, parent: Option<Entity>) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    set_parent(world, entity, parent, KeepTransform::Local).unwrap();
    entity
}

/// No two half extents are equal, so a turn to the wrong side moves the corners.
fn spawn_box(world: &mut World, transform: Transform3D, parent: Option<Entity>) -> Entity {
    let entity = spawn(world, transform, parent);
    world.insert_component(
        entity,
        Collider3D {
            shape: ColliderShape3D::Box {
                half_extents: HALF_EXTENTS,
            },
            offset: OFFSET,
            ..Default::default()
        },
    );
    entity
}

/// Each combination of a plus and a minus on the three axes.
fn all_signs() -> impl Iterator<Item = Vec3> {
    (0..8)
        .map(|bits| Vec3::from_array([1, 2, 4].map(|bit| if bits & bit == 0 { 1.0 } else { -1.0 })))
}

/// The renderer draws a mesh vertex at the world matrix of the entity times the vertex.
fn mesh_corners(world: &World, entity: Entity) -> Vec<Vec3> {
    let global = world_transform_3d(world, entity).unwrap().0;
    all_signs()
        .map(|signs| global.transform_point3(OFFSET + signs * HALF_EXTENTS))
        .collect()
}

fn collider_corners(physics: &PhysicsWorld3D, entity: Entity) -> Vec<Vec3> {
    let (_, collider) = physics
        .rapier
        .colliders
        .iter()
        .find(|(_, collider)| collider.user_data == u128::from(entity.to_u64()))
        .unwrap();
    let half = collider.shape().as_cuboid().unwrap().half_extents;
    all_signs()
        .map(|signs| {
            let corner = crate::rapier_math::vector(signs * Vec3::from_array(half.to_array()));
            Vec3::from_array((*collider.position() * corner).to_array())
        })
        .collect()
}

/// A mirror changes the order of the corners, so each one can agree with any other.
fn assert_collider_is_at_mesh(physics: &PhysicsWorld3D, world: &World, entity: Entity, case: &str) {
    let mesh = mesh_corners(world, entity);
    let collider = collider_corners(physics, entity);
    assert!(
        mesh.iter().all(|corner| collider
            .iter()
            .any(|other| other.abs_diff_eq(*corner, 1e-4))),
        "{case}: the mesh has the corners {mesh:?}, but the collider has {collider:?}"
    );
}

#[test]
fn an_offset_collider_is_at_its_mesh_for_each_sign_of_its_scale() {
    for signs in all_signs() {
        let mut world = world();
        let transform =
            Transform3D::from_xyz(3.0, 4.0, 5.0).with_scale(signs * Vec3::new(1.0, 2.0, 3.0));
        let root = spawn_box(&mut world, transform, None);
        let group = spawn(&mut world, Transform3D::default(), None);
        let child = spawn_box(&mut world, transform, Some(group));
        let body = spawn(&mut world, Transform3D::default(), None);
        world.insert_component(body, Body::default());
        let part = spawn_box(&mut world, transform, Some(body));

        let mut physics = PhysicsWorld3D::default();
        physics.prepare_queries(&world);

        for (name, entity) in [("root", root), ("child", child), ("compound part", part)] {
            assert_collider_is_at_mesh(&physics, &world, entity, &format!("{name} with {signs}"));
        }
    }
}
