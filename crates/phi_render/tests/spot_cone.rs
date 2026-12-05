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
fn a_narrow_or_equal_angle_cone_keeps_its_full_intensity() {
    let narrow = SpotCone::new(0.001, 0.002);
    assert_eq!(narrow.attenuation(1.0), 1.0);
    assert_eq!(narrow.attenuation(0.001_f32.cos()), 1.0);
    assert_eq!(narrow.attenuation(0.002_f32.cos()), 0.0);
    let equal = SpotCone::new(0.5, 0.5);
    assert_eq!(equal.attenuation(1.0), 1.0);
    assert_eq!(equal.attenuation(0.5_f32.cos()), 1.0);
    assert_eq!(equal.attenuation(0.51_f32.cos()), 0.0);
}

#[test]
fn angles_outside_the_supported_range_have_a_well_defined_cone() {
    let reversed = SpotCone::new(0.6, 0.4);
    assert_eq!(reversed.attenuation(0.4_f32.cos()), 1.0);
    assert_eq!(reversed.attenuation(0.41_f32.cos()), 0.0);
    let negative = SpotCone::new(-0.1, -0.2);
    assert_eq!(negative.attenuation(1.0), 1.0);
    assert_eq!(negative.attenuation(0.99), 0.0);
    let wide = SpotCone::new(0.1, std::f32::consts::PI);
    assert_eq!(wide.attenuation(-0.01), 0.0);
}

#[test]
fn non_finite_half_angles_form_a_finite_zero_angle_cone() {
    let cone = SpotCone::new(f32::NAN, f32::INFINITY);
    assert_eq!(cone.cos_inner, 1.0);
    assert_eq!(cone.cos_outer, 1.0);
    assert_eq!(cone.attenuation(1.0), 1.0);
    assert_eq!(cone.attenuation(0.99), 0.0);
}
