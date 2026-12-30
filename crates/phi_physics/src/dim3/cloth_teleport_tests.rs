//! Cloth goes with its followed body in a teleport, with the shape that it has and no speed.

use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{
    set_parent, ClothBody, ClothBodyPiece, ClothPin, KeepTransform, PhysicsTeleport3D,
};

use super::cloth_contact_tests::{spawn_character, world_with_layers};
use super::cloth_tests::{model, piece, pieces, step};
use crate::PhysicsWorld3D;

const DT: f32 = 1.0 / 60.0;
const CHARACTER_AT: Vec3 = Vec3::new(-1.0, 1.0, 0.0);

/// A character, and a model below it with a strip that hangs from the collar and follows the
/// character if `follows`.
fn character_with_strip(follows: bool) -> (World, Entity, Entity) {
    let mut world = world_with_layers();
    let character = spawn_character(&mut world, CHARACTER_AT);
    let root = model(&mut world, |root| {
        let mut strip = piece("strip", root, Vec3::ZERO);
        strip.followed = follows.then_some(character);
        vec![strip]
    });
    set_parent(&mut world, root, Some(character), KeepTransform::World).unwrap();
    (world, character, root)
}

fn pose(world: &World, entity: Entity) -> Transform3D {
    *world.get_component::<Transform3D>(entity).unwrap()
}

/// The change from the pose `from` to the pose `to`, for a point in the world.
fn change(from: Transform3D, to: Transform3D) -> impl Fn(Vec3) -> Vec3 {
    move |place| to.position + to.rotation * (from.rotation.inverse() * (place - from.position))
}

/// The pins move with the character, as the cloth plugin gives them.
fn move_pins(world: &mut World, root: Entity, moved: &impl Fn(Vec3) -> Vec3) {
    let body = world.get_component_mut::<ClothBody>(root).unwrap();
    for entry in &mut body.pieces {
        for pin in &mut entry.pins {
            if let ClothPin::Target(place) = pin {
                *place = moved(*place);
            }
        }
    }
}

/// Moves the character to `to` with the mark of a teleport, and its pins with it.
fn teleport(world: &mut World, character: Entity, root: Entity, to: Transform3D) {
    let moved = change(pose(world, character), to);
    world.insert_component(character, to);
    world.insert_component(character, PhysicsTeleport3D);
    move_pins(world, root, &moved);
}

fn far_and_turned() -> Transform3D {
    Transform3D {
        position: CHARACTER_AT + Vec3::new(50.0, 0.0, 0.0),
        rotation: Quat::from_rotation_y(std::f32::consts::PI),
        scale: Vec3::ONE,
    }
}

fn strip(world: &World, root: Entity) -> ClothBodyPiece {
    pieces(world, root).remove(0)
}

fn largest_gap(first: &[Vec3], second: &[Vec3]) -> f32 {
    first
        .iter()
        .zip(second)
        .map(|(a, b)| a.distance(*b))
        .fold(0.0, f32::max)
}

#[test]
fn a_teleport_of_the_followed_body_moves_the_cloth_with_its_shape_and_no_speed() {
    let (mut world, character, root) = character_with_strip(true);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 120);
    let moved = change(pose(&world, character), far_and_turned());
    let before: Vec<Vec3> = strip(&world, root)
        .positions
        .into_iter()
        .map(&moved)
        .collect();
    teleport(&mut world, character, root, far_and_turned());
    step(&mut physics, &mut world, 1);
    let after = strip(&world, root).positions;
    let gap = largest_gap(&before, &after);
    assert!(gap < 0.01, "the shape changed by {gap}");
    step(&mut physics, &mut world, 1);
    let speed = largest_gap(&after, &strip(&world, root).positions) / DT;
    assert!(speed < 1.0, "a particle moves at {speed}");
}

#[test]
fn cloth_that_sleeps_is_at_the_new_place_in_the_step_of_the_teleport() {
    let (mut world, character, root) = character_with_strip(true);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 180);
    let still = strip(&world, root).positions;
    step(&mut physics, &mut world, 1);
    assert_eq!(strip(&world, root).positions, still, "the strip sleeps");
    let moved = change(pose(&world, character), far_and_turned());
    let expected: Vec<Vec3> = still.into_iter().map(&moved).collect();
    teleport(&mut world, character, root, far_and_turned());
    step(&mut physics, &mut world, 1);
    let gap = largest_gap(&expected, &strip(&world, root).positions);
    assert!(gap < 1.0e-3, "the strip is {gap} from its new place");
}

#[test]
fn a_build_from_the_rest_shape_in_the_step_of_a_teleport_takes_no_teleport() {
    let (mut world, character, root) = character_with_strip(true);
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 60);
    let moved = change(pose(&world, character), far_and_turned());
    teleport(&mut world, character, root, far_and_turned());
    let rest: Vec<Vec3> = {
        let body = world.get_component_mut::<ClothBody>(root).unwrap();
        let entry = &mut body.pieces[0];
        entry.build += 1;
        entry.keeps_particles = false;
        entry.rest_positions = entry.rest_positions.iter().copied().map(&moved).collect();
        entry.rest_positions.clone()
    };
    step(&mut physics, &mut world, 1);
    let gap = largest_gap(&rest, &strip(&world, root).positions);
    assert!(
        gap < 0.05,
        "the strip is {gap} from its rest shape at the new place"
    );
}

const STOP: usize = 30;

/// The particles after 60 steps of a character that walks along +Z and stops in step `STOP`, with
/// the strip that follows it or not, and with a mark of a teleport in that step if `marked`.
fn walk(follows: bool, marked: bool) -> Vec<Vec3> {
    let (mut world, character, root) = character_with_strip(follows);
    let mut physics = PhysicsWorld3D::default();
    for index in 0..60 {
        if index == STOP {
            if marked {
                world.insert_component(character, PhysicsTeleport3D);
            }
        } else {
            let from = pose(&world, character);
            let mut to = from;
            to.position.z += 0.02;
            move_pins(&mut world, root, &change(from, to));
            world.insert_component(character, to);
        }
        step(&mut physics, &mut world, 1);
    }
    strip(&world, root).positions
}

#[test]
fn a_followed_body_that_does_not_teleport_gives_the_same_steps() {
    assert_eq!(walk(true, false), walk(false, false));
}

#[test]
fn a_mark_of_a_teleport_in_a_step_with_no_move_gives_the_same_steps() {
    assert_eq!(walk(true, true), walk(false, false));
}
