use phi_core::Vec3;
use phi_scene::{ClipPlane, ClipPlaneError};

#[test]
fn finite_nonzero_normals_of_different_lengths_make_the_same_unit_normal() {
    let expected = Vec3::new(1.0, -1.0, 1.0).normalize();
    for scale in [f32::MIN_POSITIVE * 0.5, 1.0, f32::MAX] {
        let plane = ClipPlane {
            point: Vec3::ZERO,
            normal: Vec3::new(scale, -scale, scale),
        };
        assert!((plane.unit_normal().unwrap() - expected).length() < 0.0001);
    }
}

#[test]
fn non_finite_plane_coordinates_give_a_typed_error() {
    for value in [f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
        let point = ClipPlane {
            point: Vec3::new(0.0, value, 0.0),
            normal: Vec3::NEG_Z,
        };
        assert!(matches!(point.unit_normal(), Err(ClipPlaneError::Point(_))));
        let normal = ClipPlane {
            point: Vec3::ZERO,
            normal: Vec3::new(value, 0.0, -1.0),
        };
        assert!(matches!(
            normal.unit_normal(),
            Err(ClipPlaneError::Normal(_))
        ));
    }
}
