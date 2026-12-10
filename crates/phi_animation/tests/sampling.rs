use phi_animation::{sample_rotation, sample_vec3};
use phi_core::{Quat, Vec3};
use phi_scene::{Interpolation, Keyframes};

#[test]
fn a_linear_track_gives_the_hand_value_between_keys() {
    let keys = Keyframes {
        times: vec![2.0, 4.0],
        values: vec![Vec3::new(1.0, 2.0, 0.0), Vec3::new(5.0, 0.0, 2.0)],
        interpolation: Interpolation::Linear,
    };
    assert_eq!(sample_vec3(&keys, 3.0).unwrap(), Vec3::new(3.0, 1.0, 1.0));
    assert_eq!(sample_vec3(&keys, 0.0).unwrap(), keys.values[0]);
    assert_eq!(sample_vec3(&keys, 9.0).unwrap(), keys.values[1]);
}

#[test]
fn a_step_track_holds_the_preceding_key_and_changes_on_the_next_key() {
    let keys = Keyframes {
        times: vec![1.0, 3.0, 4.0],
        values: vec![Vec3::ONE, Vec3::splat(3.0), Vec3::splat(4.0)],
        interpolation: Interpolation::Step,
    };
    for (time, expected) in [
        (0.0, 1.0),
        (2.9, 1.0),
        (3.0, 3.0),
        (3.9, 3.0),
        (4.0, 4.0),
        (5.0, 4.0),
    ] {
        assert_eq!(sample_vec3(&keys, time).unwrap(), Vec3::splat(expected));
    }
}

#[test]
fn cubic_spline_scales_tangents_by_the_key_gap() {
    let keys = Keyframes {
        times: vec![0.0, 2.0],
        values: vec![
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::X * 2.0,
            Vec3::ZERO,
            Vec3::X * 2.0,
            Vec3::ZERO,
        ],
        interpolation: Interpolation::CubicSpline,
    };
    assert_eq!(sample_vec3(&keys, 1.0).unwrap(), Vec3::X * 1.5);
    assert_eq!(sample_vec3(&keys, -1.0).unwrap(), Vec3::ZERO);
    assert_eq!(sample_vec3(&keys, 3.0).unwrap(), Vec3::X * 2.0);
}

#[test]
fn rotation_tracks_slerp_or_normalize_the_cubic_result() {
    let end = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let half = Quat::from_rotation_z(std::f32::consts::FRAC_PI_4);
    let linear = Keyframes {
        times: vec![0.0, 2.0],
        values: vec![Quat::IDENTITY, -end],
        interpolation: Interpolation::Linear,
    };
    assert!(sample_rotation(&linear, 1.0)
        .unwrap()
        .abs_diff_eq(half, 0.00001));
    let step = Keyframes {
        interpolation: Interpolation::Step,
        ..linear.clone()
    };
    assert_eq!(sample_rotation(&step, 1.0).unwrap(), Quat::IDENTITY);
    let tangent = Quat::from_xyzw(0.0, 0.0, 0.0, 0.0);
    let cubic = Keyframes {
        times: vec![0.0, 2.0],
        values: vec![tangent, Quat::IDENTITY, tangent, tangent, end, tangent],
        interpolation: Interpolation::CubicSpline,
    };
    let sampled = sample_rotation(&cubic, 1.0).unwrap();
    assert!(sampled.abs_diff_eq(half, 0.00001));
    assert!(sampled.is_normalized());
    assert!(sample_rotation(&cubic, 5.0)
        .unwrap()
        .abs_diff_eq(end, 0.00001));
}

#[test]
fn malformed_curve_data_returns_errors_before_indexing() {
    let keys = Keyframes {
        times: vec![0.0, 1.0],
        values: vec![Vec3::ZERO],
        interpolation: Interpolation::Linear,
    };
    assert!(sample_vec3(&keys, 0.5).is_err());
    let keys = Keyframes {
        times: vec![0.0],
        values: vec![Quat::from_xyzw(0.0, 0.0, 0.0, 0.0)],
        interpolation: Interpolation::Step,
    };
    assert!(sample_rotation(&keys, 0.0).is_err());
}
