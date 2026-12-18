//! Tests that the draws give the renderers what each draw kind needs.

mod common;

use std::f32::consts::FRAC_PI_2;

use common::{ParticleApp, STEP};
use phi_core::{Quat, Transform3D, Vec3};
use phi_scene::ParticleDraws;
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
