//! Tests that `local` particles move with their emitter, `world` particles stay where they
//! start, and the transform of the entity scales the shape.

mod common;

use common::{merged, ParticleApp, STEP};
use phi_core::{Quat, Transform3D, Vec3};
use phi_particles::{EffectInstance, ParticleWorld};
use serde_json::{json, Value};

/// One emitter with the given fields on an entity with the given transform.
fn emitter_at(transform: Transform3D, fields: Value) -> ParticleApp {
    let base = json!({ "name": "sparks", "lifetime": 10 });
    let mut app = ParticleApp::new(merged(base, fields));
    app.app.world.insert_component(app.entity, transform);
    app
}

fn one_burst(space: &str) -> Value {
    json!({ "space": space, "bursts": [{ "time": 0, "count": 1 }] })
}

fn instance(app: &ParticleApp) -> &EffectInstance {
    app.app
        .world
        .get_resource::<ParticleWorld>()
        .unwrap()
        .instance(app.entity)
        .unwrap()
}

fn move_to(app: &mut ParticleApp, position: Vec3) {
    app.app
        .world
        .get_component_mut::<Transform3D>(app.entity)
        .unwrap()
        .position = position;
}

fn ring_on_scaled_entity(space: &str) -> ParticleApp {
    let mut app = emitter_at(
        Transform3D::default().with_scale(Vec3::new(2.0, 1.0, 1.0)),
        json!({
            "space": space, "rate": 64,
            "emission_shape": { "kind": "ring", "radius": 1, "thickness": 0 },
        }),
    );
    app.step(64, STEP);
    app
}

fn assert_on_the_ellipse(positions: impl IntoIterator<Item = Vec3>) {
    for position in positions {
        let ellipse = (position.x / 2.0).powi(2) + position.y.powi(2);
        assert!(
            (ellipse - 1.0).abs() < 1e-5,
            "{position} is not on the ellipse"
        );
        assert!(position.z.abs() < 1e-6, "{position}");
    }
}

#[test]
fn a_ring_on_a_scaled_entity_is_an_ellipse_in_the_world() {
    let app = ring_on_scaled_entity("world");
    let positions = app.emitter(0).store().positions().to_vec();
    assert_eq!(positions.len(), 64);
    assert!(positions.iter().any(|position| position.x > 1.9));
    assert_on_the_ellipse(positions);
}

#[test]
fn a_local_ring_on_a_scaled_entity_draws_as_an_ellipse() {
    let app = ring_on_scaled_entity("local");
    let transform = instance(&app).transform();
    let positions = app.emitter(0).store().positions();
    assert!(positions.iter().all(|p| (p.length() - 1.0).abs() < 1e-5));
    assert_on_the_ellipse(positions.iter().map(|p| transform.transform_point3(*p)));
}

#[test]
fn a_local_particle_moves_with_its_emitter() {
    let mut app = emitter_at(Transform3D::from_xyz(1.0, 0.0, 0.0), one_burst("local"));
    app.step(1, STEP);
    move_to(&mut app, Vec3::new(5.0, 0.0, 0.0));
    app.step(1, STEP);
    let local = app.emitter(0).store().positions()[0];
    assert_eq!(local, Vec3::ZERO);
    let world = instance(&app).transform().transform_point3(local);
    assert_eq!(world, Vec3::new(5.0, 0.0, 0.0));
}

#[test]
fn a_world_particle_stays_where_it_is_in_the_world() {
    let mut app = emitter_at(Transform3D::from_xyz(1.0, 0.0, 0.0), one_burst("world"));
    app.step(1, STEP);
    move_to(&mut app, Vec3::new(5.0, 0.0, 0.0));
    app.step(1, STEP);
    assert_eq!(
        app.emitter(0).store().positions(),
        [Vec3::new(1.0, 0.0, 0.0)]
    );
}

#[test]
fn a_world_particle_starts_with_the_turn_of_its_emitter() {
    let turned = Transform3D {
        rotation: Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        ..Transform3D::default()
    };
    let mut fields = one_burst("world");
    fields["direction"] = json!([1, 0, 0]);
    fields["speed"] = json!(1);
    let mut app = emitter_at(turned, fields);
    app.step(1, STEP);
    let velocity = app.emitter(0).store().velocities()[0];
    assert!((velocity - Vec3::Y).length() < 1e-6, "{velocity}");
}

#[test]
fn world_radial_acceleration_pushes_away_from_the_emitter() {
    // As `radial_acceleration_pushes_away_from_the_origin`, from an emitter at x = 10.
    let mut fields = one_burst("world");
    fields["direction"] = json!([1, 0, 0]);
    fields["speed"] = json!(1);
    fields["radial_acceleration"] = json!(2);
    let mut app = emitter_at(Transform3D::from_xyz(10.0, 0.0, 0.0), fields);
    app.step(4, STEP);
    let store = app.emitter(0).store();
    assert_eq!(store.velocities(), [Vec3::new(1.09375, 0.0, 0.0)]);
    assert_eq!(
        store.positions(),
        [Vec3::new(10.0 + 0.0625 + 12.0 / 4096.0, 0.0, 0.0)]
    );
}

#[test]
fn world_gravity_does_not_turn_or_scale_with_the_emitter() {
    // As `gravity_gives_the_hand_values`, from an emitter that is turned and scaled.
    let turned = Transform3D {
        rotation: Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        scale: Vec3::splat(2.0),
        ..Transform3D::default()
    };
    let mut fields = one_burst("world");
    fields["gravity"] = json!([0, -8, 0]);
    let mut app = emitter_at(turned, fields);
    app.step(4, STEP);
    let store = app.emitter(0).store();
    assert_eq!(store.velocities(), [Vec3::new(0.0, -0.5, 0.0)]);
    assert_eq!(store.positions(), [Vec3::new(0.0, -80.0 / 4096.0, 0.0)]);
}
