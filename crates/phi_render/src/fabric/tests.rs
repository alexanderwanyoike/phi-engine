use super::*;

fn strip() -> Vec<Vec3> {
    (0..93)
        .map(|i| Vec3::new((i % 3) as f32 * 0.04, 1.0, (i / 3) as f32 * 0.025))
        .collect()
}

#[test]
fn collar_tracks_every_frame_even_above_the_solver_rate() {
    let mut panel = Panel::default();
    let mut points = strip();
    let dt = 1.0 / 144.0;
    for frame in 0..144 {
        for p in &mut points {
            *p -= Vec3::Z * 6.0 * dt;
        }
        panel.step(&points, dt, frame as f32 * dt);
        assert_eq!(panel.pos[..PIN], points[..PIN]);
    }
}

#[test]
fn windless_tips_settle_then_lag_a_moving_collar() {
    let mut panel = Panel::default();
    let mut points = strip();
    for frame in 0..240 {
        panel.step(&points, 1.0 / 60.0, frame as f32 / 60.0);
    }
    let settled = panel.pos.clone();
    for frame in 240..480 {
        panel.step(&points, 1.0 / 60.0, frame as f32 / 60.0);
        for i in 90..93 {
            let motion = panel.pos[i].distance(settled[i]);
            assert!(motion < 0.01, "tip {i} moved {motion} m in still air");
        }
    }
    for p in &mut points {
        *p -= Vec3::Z * 0.10;
    }
    panel.step(&points, 1.0 / 60.0, 8.0);
    assert!(panel.pos[91].z - settled[91].z > -0.05);
}
