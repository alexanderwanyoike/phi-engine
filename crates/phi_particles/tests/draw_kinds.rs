//! Tests that the draws give the renderers what each draw kind needs.

mod common;

use std::f32::consts::FRAC_PI_2;

use common::{ParticleApp, STEP};
use phi_core::{Quat, Transform2D, Transform3D, Vec3};
use phi_scene::{ParticleDraws, ParticleQuadKind};
use serde_json::json;

fn draws(app: &ParticleApp) -> &ParticleDraws {
    app.app.world.get_resource::<ParticleDraws>().unwrap()
}

#[test]
fn a_velocity_draw_gives_the_world_velocity_times_stretch_as_the_axis() {
    let mut app = ParticleApp::with_emitters(
        &[
            json!({
                "name": "streaks", "lifetime": 10, "rate": 64, "speed": 2,
                "direction": [1, 0, 0], "draw": { "kind": "velocity", "stretch": 0.5 },
            }),
            json!({
                "name": "dots", "lifetime": 10, "rate": 64, "speed": 2,
                "direction": [1, 0, 0],
            }),
        ],
        Some(7),
    );
    let entity = app.entity;
    app.app.world.insert_component(
        entity,
        Transform3D::default().with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
    );
    app.step(1, STEP);
    let [streak, dot] = [draws(&app).instances[0], draws(&app).instances[1]];
    let axis = Vec3::from_slice(&streak.axis_rotation[..3]);
    assert!(
        axis.abs_diff_eq(Vec3::new(0.0, 1.0, 0.0), 1e-6),
        "the axis {axis}"
    );
    assert_eq!(dot.axis_rotation[..3], [0.0; 3]);
}

#[test]
fn a_draw_gives_its_quad_kind_and_flipbook_grid() {
    let mut app = ParticleApp::with_emitters(
        &[
            json!({
                "name": "smoke", "lifetime": 10, "rate": 64,
                "image": "assets/images/smoke.png", "flipbook": { "columns": 4, "rows": 2 },
            }),
            json!({ "name": "streaks", "lifetime": 10, "rate": 64, "draw": { "kind": "velocity" } }),
            json!({ "name": "rings", "lifetime": 10, "rate": 64, "draw": { "kind": "flat" } }),
        ],
        Some(7),
    );
    let entity = app.entity;
    app.app.world.insert_component(
        entity,
        Transform3D::default()
            .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
            .with_uniform_scale(2.0),
    );
    app.step(1, STEP);
    let draws = &draws(&app).draws;
    let flipbooks: Vec<_> = draws.iter().map(|draw| draw.flipbook).collect();
    assert_eq!(flipbooks, [Some([4, 2]), None, None]);
    assert_eq!(draws[0].quad, ParticleQuadKind::Billboard);
    assert_eq!(draws[1].quad, ParticleQuadKind::Velocity);
    let ParticleQuadKind::Flat { x, y } = draws[2].quad else {
        panic!("the rings draw is {:?}", draws[2].quad);
    };
    // The entity turns the emitter Y axis to world Z. Its scale does not change the axes.
    assert!(x.abs_diff_eq(Vec3::X, 1e-6), "x {x}");
    assert!(y.abs_diff_eq(Vec3::Z, 1e-6), "y {y}");
}

#[test]
fn a_2d_flat_draw_is_a_billboard() {
    let mut app = ParticleApp::new(json!({
        "name": "rings", "lifetime": 10, "rate": 64, "draw": { "kind": "flat" },
    }));
    let entity = app.entity;
    app.app
        .world
        .insert_component(entity, Transform2D::from_xy(1.0, 2.0).with_rotation(0.5));
    app.step(1, STEP);
    assert_eq!(app.emitter(0).store().len(), 1);
    assert_eq!(draws(&app).draws[0].quad, ParticleQuadKind::Billboard);
}
