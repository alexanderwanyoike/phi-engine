use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{set_parent, world_transform_2d, BodyKind, Collider2D, KeepTransform};

use super::dim::{body_stretch, own_transform};
use super::scene::{add_body, collider_of, edit, spawn, spawn_part, weightless_world};
use crate::PhysicsWorld2D;

const LONG: Transform2D = Transform2D {
    position: Vec2::ZERO,
    rotation: 0.0,
    scale: Vec2::new(0.5, 2.0),
    z: 0.0,
};

/// Parents that stretch both axes by the same length. Two are also a mirror, one has two mirrors,
/// which are a half turn, and one has the scale that a matrix can give for lengths of 1.
fn uniform_parents() -> [Transform2D; 7] {
    let turned = Transform2D::default().with_rotation(0.7);
    [
        Transform2D::default(),
        Transform2D::default().with_scale(2.0, 2.0),
        turned.with_scale(1.7, 1.7),
        turned.with_scale(-1.0, 1.0),
        turned.with_scale(1.7, -1.7),
        turned.with_scale(-1.0, -1.0),
        turned.with_scale(1.000_000_1, 1.0),
    ]
}

fn spawn_box(
    world: &mut World,
    kind: BodyKind,
    transform: Transform2D,
    parent: Option<Entity>,
) -> Entity {
    let entity = spawn_part(world, transform, parent);
    add_body(world, entity, kind);
    entity
}

/// A scale with other bits keeps the collider, because the compare has a tolerance. But it moves the
/// collider, which wakes the body and builds the query tree again.
fn scale_bits(world: &World, body: Entity) -> [u32; 2] {
    let scale = own_transform(body_stretch(world, body)).scale;
    scale.to_array().map(f32::to_bits)
}

#[test]
fn a_dynamic_child_that_spins_keeps_its_collider() {
    for parent_transform in uniform_parents() {
        for child_transform in [Transform2D::default(), LONG] {
            let scale = parent_transform.scale * child_transform.scale;
            let case = format!(
                "the scale {} below {parent_transform:?}",
                child_transform.scale
            );
            let mut world = weightless_world();
            let parent = spawn(&mut world, parent_transform, None);
            let child = spawn_box(&mut world, BodyKind::Dynamic, child_transform, Some(parent));
            let mut physics = PhysicsWorld2D::default();
            physics.prepare_queries(&world);
            let first = collider_of(&physics, child);
            let bits = scale_bits(&world, child);
            let body = physics.bodies[&child.index].handle;
            physics.rapier.bodies[body].set_angvel(3.0, true);

            for step in 0..200 {
                physics.step(&mut world);
                assert_eq!(collider_of(&physics, child), first, "step {step}, {case}");
                assert_eq!(scale_bits(&world, child), bits, "step {step}, {case}");
            }
            // 200 steps are 10 radians. The scene then draws the child at the angle of its body.
            let angle = parent_transform.rotation + 10.0;
            let turn = physics.body(child).unwrap().rotation().angle();
            assert!(Vec2::from_angle(turn).abs_diff_eq(Vec2::from_angle(angle), 1e-3));
            let matrix = world_transform_2d(&world, child).unwrap().affine.matrix2;
            let direction = Vec2::from_angle(angle);
            for (axis, expected) in [
                (matrix.x_axis, direction * scale.x),
                (matrix.y_axis, direction.perp() * scale.y),
            ] {
                assert!(
                    axis.abs_diff_eq(expected, 5e-3),
                    "{axis} != {expected}, {case}"
                );
            }
        }
    }
}

#[test]
fn a_child_keeps_its_collider_when_a_game_turns_it_or_its_parent() {
    for kind in [BodyKind::Static, BodyKind::Kinematic, BodyKind::Dynamic] {
        for sensor in [false, true] {
            for turn_parent in [false, true] {
                let mut world = weightless_world();
                let [_, _, parent, ..] = uniform_parents();
                let parent = spawn(&mut world, parent, None);
                let child = spawn_box(&mut world, kind, LONG, Some(parent));
                world.get_component_mut::<Collider2D>(child).unwrap().sensor = sensor;
                let mut physics = PhysicsWorld2D::default();
                physics.prepare_queries(&world);
                let first = collider_of(&physics, child);

                let turning = if turn_parent { parent } else { child };
                for step in 0..200 {
                    edit(&mut world, turning).rotation = step as f32 * 0.05;
                    physics.step(&mut world);
                    assert_eq!(
                        collider_of(&physics, child),
                        first,
                        "step {step}, {kind:?}, sensor {sensor}, turn the parent {turn_parent}"
                    );
                }
            }
        }
    }
}

/// The group undoes the stretch of its parent. When it leaves the parent, its new scale comes from
/// a matrix. For some factors, the length of one axis is then almost 1 and not 1.
#[test]
fn a_child_keeps_its_collider_below_a_group_that_left_a_stretched_parent() {
    let mut unequal_scales = 0;
    for factor in (2..60).map(|factor| factor as f32) {
        let mut world = weightless_world();
        let old_parent = Transform2D::default().with_scale(factor, 1.0);
        let old_parent = spawn(&mut world, old_parent, None);
        let group = Transform2D::default().with_scale(1.0 / factor, 1.0);
        let group = spawn(&mut world, group, Some(old_parent));
        set_parent(&mut world, group, None, KeepTransform::World).unwrap();
        let scale = edit(&mut world, group).scale;
        unequal_scales += usize::from(scale.x != scale.y);
        let child = Transform2D::default();
        let child = spawn_box(&mut world, BodyKind::Kinematic, child, Some(group));
        let mut physics = PhysicsWorld2D::default();
        physics.prepare_queries(&world);
        let first = collider_of(&physics, child);
        let bits = scale_bits(&world, child);

        for step in 0..50 {
            edit(&mut world, child).rotation = step as f32 * 0.2;
            physics.step(&mut world);
            assert_eq!(
                collider_of(&physics, child),
                first,
                "step {step}, the factor {factor}"
            );
            assert_eq!(scale_bits(&world, child), bits, "the factor {factor}");
        }
    }
    assert!(unequal_scales > 0, "no matrix gave other bits");
}

/// The step in which the last box of a pile sleeps.
fn step_of_rest(parent: Option<Transform2D>) -> Option<usize> {
    let mut world = World::new();
    let floor = Transform2D::from_xy(0.0, -1.0).with_scale(50.0, 1.0);
    spawn_part(&mut world, floor, None);
    let parent = parent.map(|transform| spawn(&mut world, transform, None));
    let boxes: Vec<_> = (0..12)
        .map(|index| {
            let index = index as f32;
            let place = Transform2D::from_xy(index % 3.0 * 0.8, index * 0.6);
            let place = place.with_rotation(index * 0.3);
            spawn_box(&mut world, BodyKind::Dynamic, place, parent)
        })
        .collect();
    let mut physics = PhysicsWorld2D::default();
    (0..3000).find(|_| {
        physics.step(&mut world);
        let mut bodies = boxes.iter().map(|&entity| physics.body(entity).unwrap());
        bodies.all(|body| body.is_sleeping())
    })
}

#[test]
fn a_pile_below_a_parent_comes_to_rest_as_a_pile_with_no_parent() {
    let with_no_parent = step_of_rest(None).expect("a pile with no parent rests");
    let below_a_parent = step_of_rest(Some(Transform2D::default()));
    assert!(
        below_a_parent.is_some(),
        "no rest in 3000 steps, but in {with_no_parent}"
    );
}

#[test]
fn a_new_scale_of_the_child_or_the_parent_changes_the_collider() {
    let mut world = weightless_world();
    let parent = spawn(&mut world, Transform2D::default(), None);
    let child = Transform2D::default();
    let child = spawn_box(&mut world, BodyKind::Dynamic, child, Some(parent));
    let mut physics = PhysicsWorld2D::default();
    let mut half_extents = |world: &World| {
        physics.prepare_queries(world);
        let collider = &physics.rapier.colliders[collider_of(&physics, child)];
        collider
            .shape()
            .as_cuboid()
            .unwrap()
            .half_extents
            .to_array()
    };
    assert_eq!(half_extents(&world), [0.5; 2]);

    for (entity, size) in [(parent, 1.0), (child, 2.0)] {
        edit(&mut world, entity).scale = Vec2::splat(2.0);
        assert_eq!(half_extents(&world), [size; 2]);
    }
}
