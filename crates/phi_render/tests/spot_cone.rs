use phi_render::SpotCone;

#[test]
fn a_spot_light_fades_between_its_inner_and_outer_angles() {
    let inner = 0.2_f32;
    let outer = 0.6_f32;
    let cone = SpotCone::new(inner, outer);
    let halfway = (inner.cos() + outer.cos()) * 0.5;

    assert!((cone.attenuation(1.0) - 1.0).abs() < 1e-5);
    assert!((cone.attenuation(inner.cos()) - 1.0).abs() < 1e-5);
    assert!((cone.attenuation(halfway) - 0.25).abs() < 1e-5);
    assert!(cone.attenuation(outer.cos()).abs() < 1e-5);
    assert_eq!(cone.attenuation(-1.0), 0.0);
}

#[test]
fn bevy_epsilon_keeps_a_tiny_or_equal_angle_cone_finite() {
    let narrow = SpotCone::new(0.01, 0.011);
    let center = narrow.attenuation(1.0);
    assert!(center.is_finite() && center > 0.0 && center < 1.0);
    let equal = SpotCone::new(0.5, 0.5);
    assert_eq!(equal.attenuation(1.0), 1.0);
    assert!(equal.attenuation(0.5_f32.cos()).abs() < 1e-5);
}
