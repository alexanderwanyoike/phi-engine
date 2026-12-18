//! Tests that a ribbon emitter gives its live particles as the points of one strip.

mod common;

use common::{ParticleApp, STEP};
use phi_core::{Transform3D, Vec3};
use phi_scene::{ParticleDraws, ParticleInstance, ParticleQuadKind};
use serde_json::json;

/// A world ribbon with one point for each unit moved, on an entity at the origin.
fn trail() -> ParticleApp {
    let mut app = ParticleApp::new(json!({
        "name": "trail", "lifetime": 10, "space": "world", "rate_per_unit": 1,
        "size": 0.25, "rotation_degrees": 30, "draw": { "kind": "ribbon" },
        "image": "assets/images/smoke.png", "flipbook": { "columns": 4, "rows": 2 },
    }));
    app.app
        .world
        .insert_component(app.entity, Transform3D::default());
    app.step(1, STEP);
    app
}

/// Moves the entity by each offset, with one step after each move.
fn walk(app: &mut ParticleApp, offsets: &[[f32; 3]]) {
    for offset in offsets {
        app.app
            .world
            .get_component_mut::<Transform3D>(app.entity)
            .unwrap()
            .position += Vec3::from_array(*offset);
        app.step(1, STEP);
    }
}

fn draws(app: &ParticleApp) -> &ParticleDraws {
    app.app.world.get_resource::<ParticleDraws>().unwrap()
}

fn tangent(instance: &ParticleInstance) -> Vec3 {
    Vec3::from_slice(&instance.axis_rotation[..3])
}

#[test]
fn the_draw_of_a_ribbon_emitter_is_a_ribbon_with_no_flipbook() {
    let mut app = trail();
    walk(&mut app, &[[1.0, 0.0, 0.0]; 2]);
    let draw = &draws(&app).draws[0];
    assert_eq!(draw.quad, ParticleQuadKind::Ribbon);
    assert_eq!(draw.flipbook, None);
}

#[test]
fn ribbon_points_are_in_spawn_order_with_u_from_oldest_to_newest() {
    let mut app = trail();
    walk(&mut app, &[[1.0, 0.0, 0.0]; 5]);
    assert_eq!(app.emitter(0).store().len(), 5);
    let instances = &draws(&app).instances;
    let x: Vec<f32> = instances
        .iter()
        .map(|point| point.position_size[0])
        .collect();
    assert_eq!(x, [1.0, 2.0, 3.0, 4.0, 5.0]);
    let u: Vec<f32> = instances.iter().map(|point| point.frame_u[1]).collect();
    assert_eq!(u, [0.0, 0.25, 0.5, 0.75, 1.0]);
    assert!(instances.iter().all(|point| point.position_size[3] == 0.25));
    // Rotation and flipbooks do not apply to a ribbon.
    assert!(instances.iter().all(|point| point.axis_rotation[3] == 0.0));
    assert!(instances.iter().all(|point| point.frame_u[0] == 0.0));
}

#[test]
fn a_ribbon_corner_tangent_is_the_mean_of_its_two_directions() {
    let mut app = trail();
    walk(
        &mut app,
        &[
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
    );
    let tangents: Vec<Vec3> = draws(&app).instances.iter().map(tangent).collect();
    let corner = Vec3::new(1.0, 1.0, 0.0).normalize();
    let expected = [Vec3::X, corner, Vec3::Y, Vec3::Y];
    assert_eq!(tangents.len(), expected.len());
    for (tangent, expected) in tangents.iter().zip(expected) {
        assert!(tangent.abs_diff_eq(expected, 1e-6), "{tangents:?}");
    }
}

fn assert_tangents(app: &ParticleApp, expected: &[Vec3]) {
    let tangents: Vec<Vec3> = draws(app).instances.iter().map(tangent).collect();
    assert_eq!(tangents.len(), expected.len(), "{tangents:?}");
    for (tangent, expected) in tangents.iter().zip(expected) {
        assert!(tangent.abs_diff_eq(*expected, 1e-6), "{tangents:?}");
    }
}

/// An entity that stops while the rate spawns leaves points at one place. They keep the
/// tangent of the path, so the ribbon does not turn there.
#[test]
fn a_ribbon_that_stops_keeps_the_tangent_of_its_path() {
    let mut app = ParticleApp::new(json!({
        "name": "trail", "lifetime": 10, "space": "world", "rate": 64,
        "draw": { "kind": "ribbon" },
    }));
    app.app
        .world
        .insert_component(app.entity, Transform3D::default());
    app.step(1, STEP);
    walk(
        &mut app,
        &[
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0; 3],
            [0.0; 3],
            [0.0; 3],
        ],
    );
    assert_tangents(&app, &[Vec3::X; 6]);
}

#[test]
fn an_exact_turn_back_takes_the_direction_to_the_next_point() {
    let mut app = trail();
    walk(
        &mut app,
        &[[1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0]],
    );
    assert_tangents(&app, &[Vec3::X, Vec3::NEG_X, Vec3::NEG_X]);
}
