use super::*;

fn strip() -> Vec<Vec3> {
    (0..93)
        .map(|i| Vec3::new((i % 3) as f32 * 0.04, 1.0, (i / 3) as f32 * 0.025))
        .collect()
}

#[test]
fn animated_shoulder_keeps_cloth_outside_the_body() {
    let points = strip();
    let mut shoulder = [Contact {
        center: Vec3::new(0.04, 0.76, -0.20),
        radius: 0.12,
    }];
    let mut panel = Panel::new(&points, &shoulder);
    let mut control = Panel::new(&points, &[]);
    for _ in 0..180 {
        panel.step(&points, 1.0 / 60.0, &shoulder);
        control.step(&points, 1.0 / 60.0, &[]);
    }
    for _ in 0..60 {
        shoulder[0].center.z += 0.004;
        panel.step(&points, 1.0 / 60.0, &shoulder);
    }
    let clearance = |p: &Vec3| p.distance(shoulder[0].center) - shoulder[0].radius;
    assert!(control.pos.iter().any(|p| clearance(p) < -0.05));
    for p in &panel.pos[PIN..] {
        assert!(clearance(p) >= -0.002, "penetration at {p:?}");
    }
}

#[test]
fn collar_tracks_every_frame_even_above_the_solver_rate() {
    let mut points = strip();
    let mut panel = Panel::new(&points, &[]);
    let dt = 1.0 / 144.0;
    for _ in 0..144 {
        for p in &mut points {
            *p -= Vec3::Z * 6.0 * dt;
        }
        panel.step(&points, dt, &[]);
        assert_eq!(panel.pos[..PIN], points[..PIN]);
    }
}

#[test]
fn stopping_reversing_and_landing_keep_the_panel_attached() {
    for hz in [30, 60, 120, 144] {
        let dt = 1.0 / hz as f32;
        let mut points = strip();
        let mut panel = Panel::new(&points, &[]);
        for velocity in [
            -6.0 * Vec3::Z,
            Vec3::ZERO,
            6.0 * Vec3::Z,
            -5.0 * Vec3::Y,
            Vec3::ZERO,
        ] {
            for _ in 0..hz / 2 {
                for point in &mut points {
                    *point += velocity * dt;
                }
                panel.step(&points, dt, &[]);
                assert_eq!(panel.pos[..PIN], points[..PIN]);
                for i in 90..93 {
                    let span = panel.pos[i].distance(points[i % 3]);
                    assert!(span < 0.85, "{hz} Hz, {velocity:?}, span {span}");
                }
            }
        }
    }
}

#[test]
fn windless_tips_settle_then_lag_a_moving_collar() {
    let mut points = strip();
    let mut panel = Panel::new(&points, &[]);
    for _ in 0..240 {
        panel.step(&points, 1.0 / 60.0, &[]);
    }
    let settled = panel.pos.clone();
    for _ in 240..480 {
        panel.step(&points, 1.0 / 60.0, &[]);
        for (i, &rest) in settled.iter().enumerate().skip(90) {
            let motion = panel.pos[i].distance(rest);
            assert!(motion < 0.01, "tip {i} moved {motion} m in still air");
        }
    }
    for p in &mut points {
        *p -= Vec3::Z * 0.10;
    }
    panel.step(&points, 1.0 / 60.0, &[]);
    assert!(panel.pos[91].z - settled[91].z > -0.05);
}

#[test]
fn pinned_fabric_moves_under_gravity_and_resets_on_teleport() {
    let mut points = strip();
    let mut panel = Panel::new(&points, &[]);
    for _ in 0..150 {
        panel.step(&points, 1.0 / 60.0, &[]);
    }
    assert_eq!(panel.pos[..PIN], points[..PIN]);
    assert!(panel.pos[91].y < 0.8);
    for _ in 0..30 {
        for p in &mut points {
            *p -= Vec3::Z * 0.1;
        }
        panel.step(&points, 1.0 / 60.0, &[]);
    }
    assert!(
        panel.pos[91].z - panel.pos[1].z > 0.52,
        "{:?}",
        panel.pos[91]
    );
    for p in &mut points {
        *p += Vec3::X * 40.0;
    }
    panel.step(&points, 1.0 / 60.0, &[]);
    assert_eq!(panel.pos, points);
}
