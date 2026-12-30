//! Soft bodies of cloth in the 3D physics step, from a hand-made `ClothBody`.

use phi_core::{Entity, Transform3D, Vec3, World};
use phi_scene::{export_scene, load_scene_into_world, ClothBody, ClothBodyPiece, ClothPin};

use crate::{PhysicsSettings, PhysicsWorld3D};

const ROWS: usize = 6;
const COLUMNS: usize = 3;
const STEP: f32 = 0.05;
pub(super) const COLLAR: Vec3 = Vec3::new(0.0, 2.0, 0.0);

/// A flat strip of cloth that goes out along +X from its pinned first row at the collar.
pub(super) fn piece(name: &str, anchor: Entity, offset: Vec3) -> ClothBodyPiece {
    let rest_positions: Vec<Vec3> = (0..ROWS)
        .flat_map(|row| {
            (0..COLUMNS).map(move |column| {
                COLLAR + offset + Vec3::new(row as f32 * STEP, 0.0, column as f32 * STEP)
            })
        })
        .collect();
    let pins = rest_positions[..COLUMNS]
        .iter()
        .map(|&place| ClothPin::Target(place))
        .collect();
    ClothBodyPiece {
        name: name.to_owned(),
        build: 1,
        keeps_particles: false,
        rest_positions,
        columns: COLUMNS as u32,
        stretch_stiffness: 1.0,
        bend_stiffness: 0.1,
        damping: 4.0,
        mass: 0.2,
        layers: Vec::new(),
        mask: None,
        pins,
        anchor,
        followed: None,
        positions: Vec::new(),
        anchor_at_step_end: None,
    }
}

pub(super) fn model(
    world: &mut World,
    pieces: impl FnOnce(Entity) -> Vec<ClothBodyPiece>,
) -> Entity {
    let root = world.spawn();
    world.insert_component(root, Transform3D::default());
    let pieces = pieces(root);
    world.insert_component(root, ClothBody { pieces });
    root
}

pub(super) fn step(physics: &mut PhysicsWorld3D, world: &mut World, steps: usize) {
    for _ in 0..steps {
        physics.step(world);
    }
}

pub(super) fn pieces(world: &World, root: Entity) -> Vec<ClothBodyPiece> {
    world
        .get_component::<ClothBody>(root)
        .unwrap()
        .pieces
        .clone()
}

fn soft_bodies(physics: &PhysicsWorld3D) -> usize {
    physics.rapier.soft_bodies.len()
}

#[test]
fn a_piece_with_no_other_body_hangs_from_its_pins() {
    let mut world = World::new();
    let root = model(&mut world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 180);

    let piece = &pieces(&world, root)[0];
    assert_eq!(piece.positions.len(), ROWS * COLUMNS);
    for (position, rest) in piece.positions[..COLUMNS].iter().zip(&piece.rest_positions) {
        assert!(position.distance(*rest) < 1.0e-4, "{position} {rest}");
    }
    let length = (ROWS - 1) as f32 * STEP;
    let tip = piece.positions[(ROWS - 1) * COLUMNS + 1];
    assert!(tip.is_finite());
    assert!(
        tip.y < COLLAR.y - 0.8 * length,
        "the strip hangs down: {tip}"
    );
    assert!(
        tip.x.abs() < 0.3 * length,
        "the strip hangs below its collar: {tip}"
    );
    assert_eq!(
        piece.anchor_at_step_end,
        Some(Transform3D::default().into())
    );
}

#[test]
fn a_despawn_and_a_scene_change_remove_the_soft_body() {
    let mut world = World::new();
    let root = model(&mut world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 2);
    assert_eq!(soft_bodies(&physics), 1);
    world.despawn(root);
    step(&mut physics, &mut world, 1);
    assert_eq!(soft_bodies(&physics), 0);

    model(&mut world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    step(&mut physics, &mut world, 2);
    assert_eq!(soft_bodies(&physics), 1);
    let empty = export_scene(&World::new()).unwrap();
    load_scene_into_world(&mut world, &empty).unwrap();
    step(&mut physics, &mut world, 1);
    assert_eq!(soft_bodies(&physics), 0);
    assert!(
        physics.cloth.is_empty(),
        "the scene change forgets the old handles"
    );
}

#[test]
fn the_pieces_go_in_by_the_entity_of_the_model_then_by_the_list() {
    let mut world = World::new();
    let first = world.spawn();
    let second = world.spawn();
    for root in [second, first] {
        world.insert_component(root, Transform3D::default());
        let pieces = vec![
            piece("left", root, Vec3::ZERO),
            piece("right", root, Vec3::Z),
        ];
        world.insert_component(root, ClothBody { pieces });
    }
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 1);

    let order: Vec<_> = physics
        .rapier
        .soft_bodies
        .iter()
        .map(|(_, soft_body)| {
            let root = Entity::from_u64(soft_body.user_data as u64);
            let z = soft_body.particle_position(0).z;
            (root, z)
        })
        .collect();
    assert_eq!(
        order,
        [(first, 0.0), (first, 1.0), (second, 0.0), (second, 1.0)]
    );
}

#[test]
fn a_new_gravity_wakes_a_piece_that_sleeps() {
    let mut world = World::new();
    let root = model(&mut world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    let mut physics = PhysicsWorld3D::default();
    let sleeps = |physics: &PhysicsWorld3D| {
        let (_, soft_body) = physics.rapier.soft_bodies.iter().next().unwrap();
        soft_body.is_sleeping()
    };
    for _ in 0..1200 {
        physics.step(&mut world);
        if sleeps(&physics) {
            break;
        }
    }
    assert!(sleeps(&physics), "the strip sleeps below its collar");
    let tip = |world: &World| pieces(world, root)[0].positions[ROWS * COLUMNS - 2];
    let before = tip(&world);

    world.resource_or_default::<PhysicsSettings>().gravity = Vec3::new(9.81, 0.0, 0.0);
    step(&mut physics, &mut world, 60);
    assert!(tip(&world).x > before.x + 0.1, "{before} {}", tip(&world));
}

#[test]
fn a_build_that_keeps_the_particles_goes_on_from_them_and_another_build_starts_at_rest() {
    let mut world = World::new();
    let root = model(&mut world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 60);
    let hanging = pieces(&world, root)[0].positions.clone();
    let tip = ROWS * COLUMNS - 2;

    let rebuild = |world: &mut World, keeps_particles: bool| {
        let body = world.get_component_mut::<ClothBody>(root).unwrap();
        body.pieces[0].build += 1;
        body.pieces[0].keeps_particles = keeps_particles;
    };
    rebuild(&mut world, true);
    step(&mut physics, &mut world, 1);
    let kept = pieces(&world, root)[0].clone();
    assert!(kept.positions[tip].distance(hanging[tip]) < 0.05);
    assert_eq!(soft_bodies(&physics), 1);

    rebuild(&mut world, false);
    step(&mut physics, &mut world, 1);
    let restarted = pieces(&world, root)[0].clone();
    assert!(restarted.positions[tip].distance(restarted.rest_positions[tip]) < 0.05);
    assert_eq!(soft_bodies(&physics), 1);
}

#[test]
fn a_piece_that_leaves_the_list_loses_its_soft_body() {
    let mut world = World::new();
    let root = model(&mut world, |root| {
        vec![
            piece("left", root, Vec3::ZERO),
            piece("right", root, Vec3::Z),
        ]
    });
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 1);
    assert_eq!(soft_bodies(&physics), 2);
    world
        .get_component_mut::<ClothBody>(root)
        .unwrap()
        .pieces
        .remove(0);
    step(&mut physics, &mut world, 1);
    assert_eq!(soft_bodies(&physics), 1);
    let (_, soft_body) = physics.rapier.soft_bodies.iter().next().unwrap();
    assert!(
        soft_body.particle_position(0).z > 0.5,
        "the right piece stays"
    );
}

#[test]
fn a_value_that_is_not_finite_gives_one_warning_and_keeps_the_last_good_positions() {
    let mut world = World::new();
    let root = model(&mut world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 10);
    let good = pieces(&world, root)[0].positions.clone();

    world.get_component_mut::<ClothBody>(root).unwrap().pieces[0].pins[0] =
        ClothPin::Target(Vec3::NAN);
    let log = phi_test_log::log_text_at(tracing::Level::WARN, || {
        step(&mut physics, &mut world, 30);
    });
    assert_eq!(log.matches("not finite").count(), 1, "{log}");
    assert!(log.contains("strip"), "{log}");
    let positions = &pieces(&world, root)[0].positions;
    assert!(positions.iter().all(|position| position.is_finite()));
    assert_eq!(positions, &good);
}

#[test]
fn a_new_model_with_the_index_of_a_despawned_one_gets_its_own_soft_body() {
    let mut world = World::new();
    let old = model(&mut world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 2);
    world.despawn(old);
    let new = model(&mut world, |root| vec![piece("strip", root, Vec3::Z)]);
    assert_eq!(new.index, old.index);
    step(&mut physics, &mut world, 1);

    assert_eq!(soft_bodies(&physics), 1);
    let first = pieces(&world, new)[0].positions[0];
    assert!((first.z - 1.0).abs() < 1.0e-4, "{first}");
}

#[test]
fn a_build_that_keeps_the_particles_of_a_stopped_soft_body_starts_at_rest() {
    let mut world = World::new();
    let root = model(&mut world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 10);
    let pin = pieces(&world, root)[0].pins[0];
    world.get_component_mut::<ClothBody>(root).unwrap().pieces[0].pins[0] =
        ClothPin::Target(Vec3::NAN);
    phi_test_log::log_text_at(tracing::Level::WARN, || step(&mut physics, &mut world, 1));

    let body = world.get_component_mut::<ClothBody>(root).unwrap();
    body.pieces[0].pins[0] = pin;
    body.pieces[0].build += 1;
    body.pieces[0].keeps_particles = true;
    step(&mut physics, &mut world, 1);
    let restarted = &pieces(&world, root)[0];
    let tip = ROWS * COLUMNS - 2;
    assert!(restarted.positions[tip].distance(restarted.rest_positions[tip]) < 0.05);
    assert!(restarted
        .positions
        .iter()
        .all(|position| position.is_finite()));
}

#[test]
fn the_rest_lengths_come_from_the_rest_positions_and_not_from_the_pins() {
    let mut world = World::new();
    let root = model(&mut world, |root| {
        let mut piece = piece("strip", root, Vec3::ZERO);
        // The pins pull the pinned row apart, as a clip that moves the collar bones can.
        for (index, pin) in piece.pins.iter_mut().enumerate() {
            *pin = ClothPin::Target(piece.rest_positions[index] + Vec3::Z * 0.05 * index as f32);
        }
        vec![piece]
    });
    let rest = pieces(&world, root)[0].rest_positions.clone();
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 1);

    let (_, soft_body) = physics.rapier.soft_bodies.iter().next().unwrap();
    for edge in soft_body.edges() {
        let [a, b] = edge.vertices.map(|vertex| rest[vertex as usize]);
        assert!(
            (edge.rest_length - a.distance(b)).abs() < 1.0e-6,
            "{edge:?}"
        );
    }
}

#[test]
fn the_step_keeps_the_pose_history_of_a_bone_with_a_clip_pose_and_no_body() {
    let mut world = World::new();
    let root = model(&mut world, |root| vec![piece("strip", root, Vec3::ZERO)]);
    let bone = world.spawn();
    world.insert_component(bone, Transform3D::default());
    phi_scene::set_parent(
        &mut world,
        bone,
        Some(root),
        phi_scene::KeepTransform::Local,
    )
    .unwrap();
    let history = phi_scene::InterpolatedPose3D::new(Transform3D::from_xyz(1.0, 0.0, 0.0));
    world.insert_component(bone, history);
    world.insert_component(bone, phi_scene::ClipPose(Transform3D::default()));
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 2);

    assert_eq!(
        world.get_component::<phi_scene::InterpolatedPose3D>(bone),
        Some(&history)
    );
}
