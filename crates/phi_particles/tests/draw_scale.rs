//! Tests that the entity transform scales the drawn size and turns 2D particles: by the current
//! transform in `local` space, and by the transform at the spawn in `world` space.

mod common;

use std::f32::consts::FRAC_PI_2;

use common::{merged, ParticleApp, STEP};
use phi_core::{Transform2D, Transform3D, Vec3};
use phi_scene::ParticleDraws;
use serde_json::json;

fn one_particle(space: &str) -> ParticleApp {
    let base = json!({
        "name": "sparks", "lifetime": 10, "size": 0.5, "bursts": [{ "time": 0, "count": 1 }],
    });
    ParticleApp::new(merged(base, json!({ "space": space })))
}

/// The drawn size and rotation of the one particle.
fn size_and_rotation(app: &ParticleApp) -> (f32, f32) {
    assert_eq!(app.emitter(0).store().len(), 1);
    let instance = app
        .app
        .world
        .get_resource::<ParticleDraws>()
        .unwrap()
        .instances[0];
    (instance.position_size[3], instance.axis_rotation[3])
}

fn assert_near(actual: (f32, f32), expected: (f32, f32)) {
    assert!(
        (actual.0 - expected.0).abs() < 1e-5 && (actual.1 - expected.1).abs() < 1e-5,
        "{actual:?} is not {expected:?}"
    );
}

fn scale_3d(app: &mut ParticleApp, scale: f32) {
    let entity = app.entity;
    app.app.world.insert_component(
        entity,
        Transform3D::default().with_scale(Vec3::splat(scale)),
    );
}

fn turn_2d(app: &mut ParticleApp, scale: f32, rotation: f32) {
    let entity = app.entity;
    app.app.world.insert_component(
        entity,
        Transform2D::default()
            .with_scale(scale, scale)
            .with_rotation(rotation),
    );
}

#[test]
fn a_local_3d_particle_draws_at_the_current_entity_scale() {
    let mut app = one_particle("local");
    scale_3d(&mut app, 2.0);
    app.step(1, STEP);
    assert_near(size_and_rotation(&app), (1.0, 0.0));
    scale_3d(&mut app, 3.0);
    app.step(1, STEP);
    assert_near(size_and_rotation(&app), (1.5, 0.0));
}

#[test]
fn a_world_3d_particle_keeps_the_entity_scale_of_its_spawn() {
    let mut app = one_particle("world");
    scale_3d(&mut app, 2.0);
    app.step(1, STEP);
    scale_3d(&mut app, 3.0);
    app.step(1, STEP);
    assert_near(size_and_rotation(&app), (1.0, 0.0));
}

#[test]
fn a_local_2d_particle_draws_at_the_current_entity_scale_and_rotation() {
    let mut app = one_particle("local");
    turn_2d(&mut app, 2.0, FRAC_PI_2);
    app.step(1, STEP);
    assert_near(size_and_rotation(&app), (1.0, FRAC_PI_2));
    turn_2d(&mut app, 1.0, 0.0);
    app.step(1, STEP);
    assert_near(size_and_rotation(&app), (0.5, 0.0));
}

#[test]
fn a_world_2d_particle_keeps_the_entity_scale_and_rotation_of_its_spawn() {
    let mut app = one_particle("world");
    turn_2d(&mut app, 2.0, FRAC_PI_2);
    app.step(1, STEP);
    turn_2d(&mut app, 1.0, 0.0);
    app.step(1, STEP);
    assert_near(size_and_rotation(&app), (1.0, FRAC_PI_2));
}

#[test]
fn a_non_uniform_scale_keeps_the_area_in_2d_and_the_volume_in_3d() {
    let mut app = one_particle("local");
    let entity = app.entity;
    app.app.world.insert_component(
        entity,
        Transform3D::default().with_scale(Vec3::new(2.0, 4.0, 1.0)),
    );
    app.step(1, STEP);
    assert_near(size_and_rotation(&app), (1.0, 0.0));

    let mut app = one_particle("local");
    let entity = app.entity;
    app.app
        .world
        .insert_component(entity, Transform2D::default().with_scale(2.0, 8.0));
    app.step(1, STEP);
    assert_near(size_and_rotation(&app), (2.0, 0.0));
}
