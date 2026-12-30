//! Pinned particles of cloth that hold on to a dynamic body.

use phi_core::{Entity, Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, Body, BodyKind, ClothBody, ClothPin, Collider3D, ColliderShape3D,
    PhysicsTeleport3D, SceneCommand,
};

use super::cloth_contact_tests::world_with_layers;
use super::cloth_tests::{model, piece, pieces, step, COLLAR};
use crate::PhysicsWorld3D;

const COLUMNS: usize = 3;

/// A dynamic box of 8 kg with no gravity, on the layer `other`. Its collider is 0.5 above the
/// collar, because a contact with the collar pushes an attached particle out of the box.
fn spawn_carrier(world: &mut World, at: Vec3) -> Entity {
    let carrier = world.spawn();
    world.insert_component(carrier, Transform3D::from_xyz(at.x, at.y, at.z));
    world.insert_component(carrier, carrier_body());
    let collider = Collider3D {
        shape: ColliderShape3D::Box {
            half_extents: Vec3::splat(0.1),
        },
        offset: Vec3::Y * 0.5,
        density: 1000.0,
        layers: vec!["other".to_owned()],
        ..Default::default()
    };
    world.insert_component(carrier, collider);
    carrier
}

fn carrier_body() -> Body {
    Body {
        kind: BodyKind::Dynamic,
        gravity_scale: 0.0,
        ..Default::default()
    }
}

/// A strip whose pins hold on to `carrier` at their rest places.
fn strip_on(world: &mut World, carrier: Entity) -> Entity {
    model(world, |root| {
        let mut strip = piece("strip", root, Vec3::ZERO);
        strip.pins = attached(&strip.rest_positions[..COLUMNS], carrier, COLLAR);
        vec![strip]
    })
}

/// The pins on `carrier` at `places`, for a carrier with no turn at `carrier_at`.
fn attached(places: &[Vec3], carrier: Entity, carrier_at: Vec3) -> Vec<ClothPin> {
    places
        .iter()
        .map(|&place| ClothPin::Attached {
            body: carrier,
            place: place - carrier_at,
        })
        .collect()
}

fn set_pins(world: &mut World, root: Entity, pins: Vec<ClothPin>) {
    world.get_component_mut::<ClothBody>(root).unwrap().pieces[0].pins = pins;
}

/// The largest distance of a pinned particle from its place on the carrier.
fn pin_gap(physics: &PhysicsWorld3D, world: &World, root: Entity, carrier: Entity) -> f32 {
    let pose = *physics.body(carrier).unwrap().position();
    let strip = pieces(world, root).remove(0);
    strip
        .pins
        .iter()
        .zip(&strip.positions)
        .map(|(pin, &particle)| match *pin {
            ClothPin::Attached { place, .. } => {
                let place =
                    pose.transform_point(rapier3d::math::Vector::new(place.x, place.y, place.z));
                particle.distance(Vec3::from_array(place.to_array()))
            }
            ClothPin::Target(place) => particle.distance(place),
        })
        .fold(0.0, f32::max)
}

fn push(world: &mut World, carrier: Entity, impulse: Vec3) {
    let command = SceneCommand::ApplyImpulse {
        id: carrier.to_u64(),
        impulse,
        at: None,
    };
    apply_scene_command(world, command).unwrap();
}

#[test]
fn an_attached_pin_keeps_the_particle_on_a_body_that_flies() {
    let mut world = world_with_layers();
    let carrier = spawn_carrier(&mut world, COLLAR);
    let root = strip_on(&mut world, carrier);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 1);
    // 6 m/s for the box of 8 kg.
    push(&mut world, carrier, Vec3::new(-48.0, 0.0, 0.0));
    for _ in 0..60 {
        step(&mut physics, &mut world, 1);
        let gap = pin_gap(&physics, &world, root, carrier);
        assert!(gap < 0.01, "a pinned particle is {gap} from its place");
    }
    assert!(
        physics.body(carrier).unwrap().translation().x < COLLAR.x - 0.5,
        "the body flies"
    );
    assert_eq!(physics.cloth_attachments(), COLUMNS);
}

#[test]
fn each_change_of_a_pin_leaves_one_attachment_for_each_attached_particle() {
    let mut world = world_with_layers();
    let carrier = spawn_carrier(&mut world, COLLAR);
    let other = spawn_carrier(&mut world, COLLAR + Vec3::Y);
    let root = strip_on(&mut world, carrier);
    let rest: Vec<Vec3> = pieces(&world, root)[0].rest_positions[..COLUMNS].to_vec();
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 2);
    assert_eq!(physics.cloth_attachments(), COLUMNS);

    let targets: Vec<ClothPin> = rest.iter().map(|&place| ClothPin::Target(place)).collect();
    set_pins(&mut world, root, targets.clone());
    step(&mut physics, &mut world, 2);
    assert_eq!(physics.cloth_attachments(), 0, "Target");
    assert!(pin_gap(&physics, &world, root, carrier) < 1.0e-4);

    let mut mixed = attached(&rest, carrier, COLLAR);
    mixed[1] = targets[1];
    set_pins(&mut world, root, mixed);
    step(&mut physics, &mut world, 2);
    assert_eq!(physics.cloth_attachments(), COLUMNS - 1, "one Target");

    for lift in 1..=5 {
        let up = Vec3::Y * 0.01 * lift as f32;
        let places: Vec<Vec3> = rest.iter().map(|&place| place + up).collect();
        set_pins(&mut world, root, attached(&places, carrier, COLLAR));
        step(&mut physics, &mut world, 1);
        assert_eq!(physics.cloth_attachments(), COLUMNS, "a new place");
        assert!(pin_gap(&physics, &world, root, carrier) < 0.01);
    }

    set_pins(&mut world, root, attached(&rest, other, COLLAR + Vec3::Y));
    step(&mut physics, &mut world, 2);
    assert_eq!(physics.cloth_attachments(), COLUMNS, "a new body");
    let handle = physics.bodies[&other.index].handle;
    let soft = physics.cloth.handles().next().unwrap();
    let bodies: Vec<_> = physics.rapier.soft_bodies[soft]
        .particle_attachments()
        .iter()
        .map(|attachment| attachment.body)
        .collect();
    assert_eq!(bodies, [handle; COLUMNS]);
}

#[test]
fn a_rebuild_holds_on_to_the_body_again() {
    let mut world = world_with_layers();
    let carrier = spawn_carrier(&mut world, COLLAR);
    let root = strip_on(&mut world, carrier);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 2);
    for keeps_particles in [true, false] {
        let body = world.get_component_mut::<ClothBody>(root).unwrap();
        body.pieces[0].build += 1;
        body.pieces[0].keeps_particles = keeps_particles;
        step(&mut physics, &mut world, 1);
        assert_eq!(
            physics.cloth_attachments(),
            COLUMNS,
            "keeps particles: {keeps_particles}"
        );
        assert!(pin_gap(&physics, &world, root, carrier) < 0.01);
    }
}

#[test]
fn a_body_that_goes_or_gets_a_new_handle_leaves_no_old_attachment() {
    let mut world = world_with_layers();
    let carrier = spawn_carrier(&mut world, COLLAR);
    let root = strip_on(&mut world, carrier);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 2);
    let old = physics.bodies[&carrier.index].handle;

    world.remove_component::<Body>(carrier);
    let collider = world.remove_component::<Collider3D>(carrier).unwrap();
    step(&mut physics, &mut world, 2);
    assert_eq!(physics.cloth_attachments(), 0, "no body");
    world.insert_component(carrier, carrier_body());
    world.insert_component(carrier, collider);
    step(&mut physics, &mut world, 2);
    let new = physics.bodies[&carrier.index].handle;
    assert_ne!(new, old);
    assert_eq!(physics.cloth_attachments(), COLUMNS, "the new handle");
    assert!(pin_gap(&physics, &world, root, carrier) < 0.01);

    world.despawn(carrier);
    step(&mut physics, &mut world, 2);
    assert_eq!(physics.cloth_attachments(), 0, "a despawn");
    let strip = pieces(&world, root).remove(0);
    assert!(strip.positions.iter().all(|place| place.is_finite()));
}

#[test]
fn a_teleport_of_the_body_that_holds_the_pins_moves_them_one_time() {
    let mut world = world_with_layers();
    let carrier = spawn_carrier(&mut world, COLLAR);
    let root = model(&mut world, |root| {
        let mut strip = piece("strip", root, Vec3::ZERO);
        strip.pins = attached(&strip.rest_positions[..COLUMNS], carrier, COLLAR);
        strip.followed = Some(carrier);
        vec![strip]
    });
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 30);
    let local = |physics: &PhysicsWorld3D, world: &World| -> Vec<Vec3> {
        let pose = *physics.body(carrier).unwrap().position();
        pieces(world, root)[0]
            .positions
            .iter()
            .map(|&place| {
                let local = pose.inverse_transform_point(rapier3d::math::Vector::new(
                    place.x, place.y, place.z,
                ));
                Vec3::from_array(local.to_array())
            })
            .collect()
    };
    let before = local(&physics, &world);

    let at = *world.get_component::<Transform3D>(carrier).unwrap();
    let far = Transform3D {
        position: at.position + Vec3::new(50.0, 0.0, 0.0),
        ..at
    };
    world.insert_component(carrier, far);
    world.insert_component(carrier, PhysicsTeleport3D);
    step(&mut physics, &mut world, 1);
    assert!(pin_gap(&physics, &world, root, carrier) < 0.01);
    let after = local(&physics, &world);
    let shape = before
        .iter()
        .zip(&after)
        .map(|(a, b)| a.distance(*b))
        .fold(0.0, f32::max);
    assert!(shape < 0.01, "the cloth keeps its shape: {shape}");
}
