//! Tests that a moving emitter spawns along its path, that a teleport resets the path, and
//! that a new `world` particle takes the velocity of the emitter.

mod common;

use common::{merged, ParticleApp, STEP};
use phi_core::{Entity, Quat, Transform2D, Transform3D, Vec2, Vec3};
use phi_scene::{
    apply_scene_command, set_parent, Body, BodyKind, KeepTransform, Particles, SceneCommand,
    WorldPosition,
};
use serde_json::{json, Value};

/// One emitter with the given fields on an entity at the origin, after its first step.
fn moving_emitter(fields: Value) -> ParticleApp {
    let base = json!({ "name": "trail", "lifetime": 10, "space": "world" });
    let mut app = ParticleApp::new(merged(base, fields));
    app.app
        .world
        .insert_component(app.entity, Transform3D::default());
    app.step(1, STEP);
    app
}

/// Moves the entity by `offset`, then steps once.
fn move_and_step(app: &mut ParticleApp, offset: Vec3) {
    app.app
        .world
        .get_component_mut::<Transform3D>(app.entity)
        .unwrap()
        .position += offset;
    app.step(1, STEP);
}

fn sorted_x(app: &ParticleApp) -> Vec<f32> {
    let mut x: Vec<f32> = app
        .emitter(0)
        .store()
        .positions()
        .iter()
        .map(|position| position.x)
        .collect();
    x.sort_by(f32::total_cmp);
    x
}

#[test]
fn fast_emitter_spawns_even_gaps_along_path() {
    // 4 particles in each step, and 4 units of movement in each step.
    let mut app = moving_emitter(json!({ "rate": 256 }));
    for _ in 0..3 {
        move_and_step(&mut app, Vec3::new(4.0, 0.0, 0.0));
    }
    let x = sorted_x(&app);
    let moved: Vec<f32> = x.into_iter().filter(|x| *x > 0.0).collect();
    let expected: Vec<f32> = (1..=12).map(|unit| unit as f32).collect();
    assert_eq!(moved, expected);
}

#[test]
fn a_turning_emitter_blends_its_rotation_for_each_spawn() {
    let mut app = moving_emitter(json!({ "rate": 256, "speed": 1, "direction": [1, 0, 0] }));
    app.app
        .world
        .get_component_mut::<Transform3D>(app.entity)
        .unwrap()
        .rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    app.step(1, STEP);
    let degrees: Vec<f32> = app.emitter(0).store().velocities()[4..]
        .iter()
        .map(|velocity| velocity.y.atan2(velocity.x).to_degrees())
        .collect();
    assert_eq!(degrees.len(), 4);
    for (angle, expected) in degrees.iter().zip([22.5, 45.0, 67.5, 90.0]) {
        assert!((angle - expected).abs() < 1e-3, "{degrees:?}");
    }
}

fn rate_per_unit_count(space: &str) -> usize {
    let mut app = moving_emitter(json!({ "space": space, "rate_per_unit": 2 }));
    for _ in 0..4 {
        move_and_step(&mut app, Vec3::new(0.0, 3.0, 0.0));
    }
    app.emitter(0).store().len()
}

#[test]
fn rate_per_unit_spawns_particles_for_each_unit_moved() {
    assert_eq!(rate_per_unit_count("world"), 24);
    assert_eq!(rate_per_unit_count("local"), 24);
}

fn teleport(app: &mut ParticleApp, entity: Entity) {
    let position = WorldPosition::ThreeD(Vec3::new(100.0, 0.0, 0.0));
    let id = entity.to_u64();
    apply_scene_command(
        &mut app.app.world,
        SceneCommand::SetWorldPosition {
            id,
            position,
            teleport: false,
        },
    )
    .unwrap();
}

#[test]
fn set_world_position_draws_no_line_of_particles() {
    let mut app = moving_emitter(json!({ "rate_per_unit": 2 }));
    let entity = app.entity;
    teleport(&mut app, entity);
    app.step(1, STEP);
    assert_eq!(app.emitter(0).store().len(), 0);
    move_and_step(&mut app, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(sorted_x(&app), [100.5, 101.0]);
}

#[test]
fn set_world_position_of_a_parent_resets_the_path_of_its_child() {
    let mut app = moving_emitter(json!({ "rate_per_unit": 2 }));
    let parent = app.app.world.spawn();
    app.app
        .world
        .insert_component(parent, Transform3D::default());
    set_parent(
        &mut app.app.world,
        app.entity,
        Some(parent),
        KeepTransform::Local,
    )
    .unwrap();
    app.step(1, STEP);
    teleport(&mut app, parent);
    app.step(1, STEP);
    assert_eq!(app.emitter(0).store().len(), 0);
}

#[test]
fn reset_physics_interpolation_resets_the_path() {
    let mut app = moving_emitter(json!({ "rate_per_unit": 2 }));
    app.app.world.insert_component(
        app.entity,
        Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        },
    );
    app.app
        .world
        .get_component_mut::<Transform3D>(app.entity)
        .unwrap()
        .position = Vec3::new(100.0, 0.0, 0.0);
    let id = app.entity.to_u64();
    apply_scene_command(
        &mut app.app.world,
        SceneCommand::ResetPhysicsInterpolation { id },
    )
    .unwrap();
    app.step(1, STEP);
    assert_eq!(app.emitter(0).store().len(), 0);
}

#[test]
fn reset_physics_interpolation_of_a_2d_body_resets_the_path() {
    let base = json!({ "name": "trail", "lifetime": 10, "space": "world", "rate_per_unit": 2 });
    let mut app = ParticleApp::new(base);
    let world = &mut app.app.world;
    world.insert_component(app.entity, Transform2D::default());
    let body = Body {
        kind: BodyKind::Dynamic,
        ..Body::default()
    };
    world.insert_component(app.entity, body);
    app.step(1, STEP);
    let world = &mut app.app.world;
    world.insert_component(app.entity, Transform2D::from_xy(100.0, 0.0));
    let id = app.entity.to_u64();
    apply_scene_command(world, SceneCommand::ResetPhysicsInterpolation { id }).unwrap();
    app.step(1, STEP);
    assert_eq!(app.emitter(0).store().len(), 0);
}

#[test]
fn a_world_particle_inherits_the_velocity_of_its_emitter() {
    let mut app = moving_emitter(json!({ "rate": 256, "inherit_velocity": 0.5 }));
    // 4 units in a step of 1/64 s is 256 units each second.
    move_and_step(&mut app, Vec3::new(4.0, 0.0, 0.0));
    let velocities = &app.emitter(0).store().velocities()[4..];
    assert_eq!(velocities, [Vec3::new(128.0, 0.0, 0.0); 4]);
}

#[test]
fn a_step_with_no_time_gives_no_nan_and_counts_no_distance() {
    let mut app = moving_emitter(json!({ "rate_per_unit": 2, "inherit_velocity": 1 }));
    app.app
        .world
        .get_component_mut::<Particles>(app.entity)
        .unwrap()
        .burst("trail", 3);
    app.app
        .world
        .get_component_mut::<Transform3D>(app.entity)
        .unwrap()
        .position = Vec3::new(5.0, 0.0, 0.0);
    app.step(1, 0.0);
    app.step(1, STEP);
    let store = app.emitter(0).store();
    assert_eq!(store.len(), 3);
    assert_eq!(store.positions(), [Vec3::new(5.0, 0.0, 0.0); 3]);
    assert_eq!(store.velocities(), [Vec3::ZERO; 3]);
}

#[test]
fn a_fast_2d_emitter_spawns_even_gaps_along_its_path() {
    let base = json!({ "name": "trail", "lifetime": 10, "space": "world", "rate": 256 });
    let mut app = ParticleApp::new(base);
    app.app
        .world
        .insert_component(app.entity, Transform2D::default());
    app.step(1, STEP);
    for _ in 0..2 {
        app.app
            .world
            .get_component_mut::<Transform2D>(app.entity)
            .unwrap()
            .position += Vec2::new(0.0, 4.0);
        app.step(1, STEP);
    }
    let y: Vec<f32> = app.emitter(0).store().positions()[4..]
        .iter()
        .map(|position| position.y)
        .collect();
    assert_eq!(y, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
}

#[test]
fn a_2d_emitter_that_turns_to_a_mirror_keeps_the_size_of_its_particles() {
    let base = json!({ "name": "trail", "lifetime": 10, "space": "world", "rate": 256, "size": 1 });
    let mut app = ParticleApp::new(base);
    app.app
        .world
        .insert_component(app.entity, Transform2D::default());
    app.step(1, STEP);
    let transform = app
        .app
        .world
        .get_component_mut::<Transform2D>(app.entity)
        .unwrap();
    transform.position = Vec2::new(4.0, 0.0);
    transform.scale.x = -1.0;
    app.step(1, STEP);
    assert_eq!(app.emitter(0).store().sizes()[4..], [1.0; 4]);
}

/// A turned child of a parent with a scale that is not the same on each axis has a shear,
/// which a scale and a rotation cannot give. The emitter moves along z, so the shape of each
/// new particle stays in the x and y plane of the current transform.
#[test]
fn a_sheared_emitter_keeps_its_current_shape_along_the_path() {
    let mut app = moving_emitter(json!({
        "rate": 256, "axis": [0, 0, 1],
        "emission_shape": { "kind": "ring", "radius": 1, "thickness": 0 },
    }));
    let parent = app.app.world.spawn();
    app.app.world.insert_component(
        parent,
        Transform3D::default().with_scale(Vec3::new(2.0, 1.0, 1.0)),
    );
    app.app.world.insert_component(
        app.entity,
        Transform3D::default().with_rotation(Quat::from_rotation_z(0.6)),
    );
    set_parent(
        &mut app.app.world,
        app.entity,
        Some(parent),
        KeepTransform::Local,
    )
    .unwrap();
    app.step(1, STEP);
    let first = app.emitter(0).store().len();
    move_and_step(&mut app, Vec3::new(0.0, 0.0, 4.0));
    let world = app
        .app
        .world
        .get_resource::<phi_particles::ParticleWorld>()
        .unwrap()
        .instance(app.entity)
        .unwrap()
        .transform();
    let to_local = world.matrix3.inverse();
    let new = &app.emitter(0).store().positions()[first..];
    assert_eq!(new.len(), 4);
    for position in new {
        let local = to_local.mul_vec3(Vec3::new(position.x, position.y, 0.0));
        assert!(
            (local.length() - 1.0).abs() < 1e-4,
            "{position} is off the ring"
        );
    }
}

#[test]
fn a_far_jump_with_no_reset_fills_the_store_to_max() {
    let mut app = moving_emitter(json!({ "rate_per_unit": 1, "max": 8 }));
    move_and_step(&mut app, Vec3::new(1.0e6, 0.0, 0.0));
    assert_eq!(app.emitter(0).store().len(), 8);
}

/// A jump from the largest x to the smallest x has an infinite distance.
#[test]
fn an_emitter_keeps_its_rate_after_a_jump_of_infinite_distance() {
    let mut app = moving_emitter(json!({
        "rate": 64, "rate_per_unit": 1, "lifetime": 0.05, "max": 64,
    }));
    for x in [f32::MAX, -f32::MAX] {
        let transform = app
            .app
            .world
            .get_component_mut::<Transform3D>(app.entity)
            .unwrap();
        transform.position.x = x;
        app.step(1, STEP);
    }
    app.step(16, STEP);
    // One particle each step, and each lives 3.2 steps.
    assert_eq!(app.emitter(0).store().len(), 4);
}

#[test]
fn set_parent_with_the_local_transform_resets_the_path() {
    let mut app = moving_emitter(json!({ "rate_per_unit": 2 }));
    let parent = app.app.world.spawn();
    app.app
        .world
        .insert_component(parent, Transform3D::from_xyz(100.0, 0.0, 0.0));
    let command = SceneCommand::SetParent {
        id: app.entity.to_u64(),
        parent: Some(parent.to_u64()),
        keep_world: false,
        teleport: false,
    };
    apply_scene_command(&mut app.app.world, command).unwrap();
    app.step(1, STEP);
    assert_eq!(app.emitter(0).store().len(), 0);
}

/// The jump has an infinite velocity. Its distance is also infinite, so the rate spawns no
/// particle in that step, and only the burst spawns.
#[test]
fn a_jump_to_the_largest_x_gives_finite_world_particles() {
    let mut app = moving_emitter(json!({ "rate": 256, "speed": 1, "direction": [0, 1, 0] }));
    app.app
        .world
        .get_component_mut::<Transform3D>(app.entity)
        .unwrap()
        .position
        .x = f32::MAX;
    app.app
        .world
        .get_component_mut::<Particles>(app.entity)
        .unwrap()
        .burst("trail", 4);
    app.step(2, STEP);
    let store = app.emitter(0).store();
    assert_eq!(store.len(), 12);
    assert!(store.positions().iter().all(|p| p.is_finite()), "{store:?}");
    assert!(
        store.velocities().iter().all(|v| v.is_finite()),
        "{store:?}"
    );
}
