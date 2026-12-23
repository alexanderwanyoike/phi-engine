use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{
    set_parent, world_transform_3d, Body, BodyKind, Collider3D, ColliderShape3D, KeepTransform,
};
use rapier3d::geometry::Collider;

use crate::dim_3d::rapier_math;
use crate::PhysicsSettings;
use crate::PhysicsWorld3D;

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

fn collider(physics: &PhysicsWorld3D, entity: Entity) -> &Collider {
    let mut colliders = physics.rapier.colliders.iter();
    let (_, collider) = colliders
        .find(|(_, collider)| collider.user_data == u128::from(entity.to_u64()))
        .unwrap();
    collider
}

fn collider_corners(physics: &PhysicsWorld3D, entity: Entity) -> Vec<Vec3> {
    let collider = collider(physics, entity);
    let half = collider.shape().as_cuboid().unwrap().half_extents;
    all_signs()
        .map(|signs| {
            let corner = rapier_math::vector(signs * Vec3::from_array(half.to_array()));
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

const TURN: f32 = std::f32::consts::FRAC_PI_6;

fn turns() -> [(&'static str, Quat); 4] {
    [
        ("x", Quat::from_rotation_x(TURN)),
        ("y", Quat::from_rotation_y(TURN)),
        ("z", Quat::from_rotation_z(TURN)),
        (
            "all axes",
            Quat::from_axis_angle(Vec3::new(1.0, -2.0, 3.0).normalize(), TURN),
        ),
    ]
}

/// The lengths of a parent are equal, so a turn below it gives no shear.
fn mirrored(rotation: Quat, signs: Vec3) -> Transform3D {
    Transform3D::from_xyz(3.0, 4.0, 5.0)
        .with_rotation(rotation)
        .with_scale(signs * 2.0)
}

fn turned(rotation: Quat) -> Transform3D {
    Transform3D::from_xyz(1.0, 2.0, 3.0)
        .with_rotation(rotation)
        .with_scale(Vec3::new(1.0, 2.0, 3.0))
}

#[test]
fn a_turned_child_below_a_mirrored_parent_is_at_its_mesh() {
    for signs in all_signs() {
        for (axis, rotation) in turns() {
            let mut world = world();
            let mirrored = mirrored(rotation, signs);
            let turned = turned(rotation);
            let parent = spawn(&mut world, mirrored, None);
            let child = spawn_box(&mut world, turned, Some(parent));
            let group = spawn(&mut world, mirrored, Some(parent));
            let grandchild = spawn_box(&mut world, turned, Some(group));

            let mut physics = PhysicsWorld3D::default();
            physics.prepare_queries(&world);

            for (name, entity) in [("child", child), ("grandchild", grandchild)] {
                let case = format!("{name} with a turn about {axis} below {signs}");
                assert_collider_is_at_mesh(&physics, &world, entity, &case);
            }
        }
    }
}

#[test]
fn a_dynamic_child_below_a_mirrored_parent_stays_at_its_mesh() {
    for (axis, rotation) in turns() {
        for spin in [Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0)] {
            let mut world = world();
            let parent = spawn(
                &mut world,
                mirrored(rotation, Vec3::new(-1.0, 1.0, 1.0)),
                None,
            );
            let child = spawn_box(&mut world, turned(rotation), Some(parent));
            world.insert_component(
                child,
                Body {
                    kind: BodyKind::Dynamic,
                    ..Default::default()
                },
            );
            let mut physics = PhysicsWorld3D::default();
            physics.prepare_queries(&world);
            let handle = physics.bodies[&child.index].handle;
            physics.rapier.bodies[handle].set_angvel(rapier_math::vector(spin), true);
            let before = mesh_corners(&world, child);

            for _ in 0..30 {
                physics.step(&mut world);
            }

            let case = format!("a turn about {axis} and the spin {spin}");
            assert_collider_is_at_mesh(&physics, &world, child, &case);
            let moved = !mesh_corners(&world, child)
                .iter()
                .zip(before)
                .all(|(now, before)| now.abs_diff_eq(before, 1e-4));
            assert_eq!(
                moved,
                spin != Vec3::ZERO,
                "{case}: the mesh moves only with a spin"
            );
        }
    }
}

#[test]
fn a_turned_compound_part_below_a_mirrored_body_is_at_its_mesh() {
    for signs in all_signs() {
        for (axis, rotation) in turns() {
            let mut world = world();
            let mirrored = mirrored(rotation, signs);
            let turned = turned(rotation);
            let body = spawn(&mut world, mirrored, None);
            world.insert_component(body, Body::default());
            let part = spawn_box(&mut world, turned, Some(body));
            let group = spawn(&mut world, mirrored, Some(body));
            let deep_part = spawn_box(&mut world, turned, Some(group));
            let child_body = spawn(&mut world, mirrored, Some(body));
            world.insert_component(child_body, Body::default());
            let child_part = spawn_box(&mut world, turned, Some(child_body));

            let mut physics = PhysicsWorld3D::default();
            physics.prepare_queries(&world);

            for (name, entity) in [
                ("part", part),
                ("part of a group", deep_part),
                ("part of a child body", child_part),
            ] {
                let case = format!("{name} with a turn about {axis} below {signs}");
                assert_collider_is_at_mesh(&physics, &world, entity, &case);
            }
        }
    }
}

/// A new pose in each step would rebuild the query tree and wake the body.
#[test]
fn a_part_keeps_its_exact_pose_when_its_body_turns_below_a_mirrored_parent() {
    let mut world = world();
    let parent = spawn(
        &mut world,
        Transform3D::default().with_scale(Vec3::new(-1.0, 1.0, 1.0)),
        None,
    );
    let body = spawn(&mut world, Transform3D::default(), Some(parent));
    world.insert_component(body, Body::default());
    let part = spawn_box(&mut world, turned(Quat::from_rotation_z(TURN)), Some(body));
    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    let relative =
        |physics: &PhysicsWorld3D| *collider(physics, part).position_wrt_parent().unwrap();
    let initial = relative(&physics);

    for (axis, rotation) in turns() {
        world
            .get_component_mut::<Transform3D>(body)
            .unwrap()
            .rotation = rotation;
        physics.prepare_queries(&world);

        assert_eq!(relative(&physics), initial, "after a turn about {axis}");
        assert_collider_is_at_mesh(&physics, &world, part, axis);
    }
}

/// A turn of 90 degrees swaps two axes, so the unequal lengths of the parent give no shear.
#[test]
fn the_colliders_of_a_body_are_at_their_meshes_when_it_turns_below_unequal_lengths() {
    for signs in all_signs() {
        let mut world = world();
        let stretched = Transform3D::default().with_scale(signs * Vec3::new(1.0, 2.0, 3.0));
        let parent = spawn(&mut world, stretched, None);
        let quarter_turn = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let turned = Transform3D::from_xyz(1.0, 2.0, 3.0).with_rotation(quarter_turn);
        let body = spawn_box(&mut world, turned, Some(parent));
        world.insert_component(body, Body::default());
        let part = spawn_box(&mut world, Transform3D::from_xyz(1.0, 2.0, 3.0), Some(body));

        let mut physics = PhysicsWorld3D::default();
        physics.prepare_queries(&world);

        for entity in [body, part] {
            assert_collider_is_at_mesh(&physics, &world, entity, &format!("below {signs}"));
        }
    }
}

/// Games turn a figure to its other side in this way.
#[test]
fn a_turned_part_follows_a_mirror_that_comes_and_goes() {
    let mut world = world();
    let body = spawn(&mut world, Transform3D::from_xyz(3.0, 4.0, 5.0), None);
    world.insert_component(
        body,
        Body {
            kind: BodyKind::Kinematic,
            ..Default::default()
        },
    );
    let part = spawn_box(&mut world, turned(Quat::from_rotation_z(TURN)), Some(body));
    let mut physics = PhysicsWorld3D::default();

    for scale_x in [1.0, -1.0, 1.0, -1.0] {
        world
            .get_component_mut::<Transform3D>(body)
            .unwrap()
            .scale
            .x = scale_x;
        physics.step(&mut world);

        assert_collider_is_at_mesh(&physics, &world, part, &format!("scale.x of {scale_x}"));
        assert_eq!(physics.rapier.colliders.len(), 1);
    }
}
