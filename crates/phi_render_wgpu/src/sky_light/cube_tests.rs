use super::cube::*;
use phi_core::Vec3;

#[test]
fn cube_faces_follow_the_gpu_cube_coordinate_order() {
    let expected = [
        (Vec3::X, -Vec3::Z, -Vec3::Y),
        (-Vec3::X, Vec3::Z, -Vec3::Y),
        (Vec3::Y, Vec3::X, Vec3::Z),
        (-Vec3::Y, Vec3::X, -Vec3::Z),
        (Vec3::Z, Vec3::X, -Vec3::Y),
        (-Vec3::Z, -Vec3::X, -Vec3::Y),
    ];
    for (index, (forward, right, down)) in expected.into_iter().enumerate() {
        let actual = CubeFace::at(index);
        assert_eq!(actual.direction, forward);
        assert_eq!(actual.right, right);
        assert_eq!(actual.down, down);
    }
}

#[test]
fn each_specular_mip_has_its_perceptual_roughness() {
    for (size, last) in [(64, 6), (128, 7)] {
        assert_eq!(last_mip(size), last);
        assert_eq!(roughness_for_mip(0, last), 0.0);
        assert_eq!(roughness_for_mip(last, last), 1.0);
        for level in 0..=last {
            assert_eq!((roughness_for_mip(level, last) * last as f32).round() as u32, level);
        }
    }
}
