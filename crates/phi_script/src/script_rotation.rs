use phi_core::Quat;
use thiserror::Error;

/// A 3D rotation of the scripts that Rust refuses. The other values of the entity still apply.
#[derive(Debug, Error)]
#[error(
    "the scripts cannot give entity {id} the rotation {rotation:?}, because a rotation must be \
     finite and not zero"
)]
pub struct RotationError {
    pub id: i64,
    pub rotation: [f32; 4],
}

/// The unit quaternion of a rotation `[x, y, z, w]` from the scripts. The scripts calculate in
/// `f64`, so Rust normalizes the `f32` numbers that it gets.
pub(crate) fn script_rotation(id: i64, rotation: [f32; 4]) -> Result<Quat, RotationError> {
    let numbers = glam::Vec4::from_array(rotation);
    // The squared length of a large finite quaternion overflows f32. Division by the largest
    // number first keeps it finite, and a zero or infinite rotation still gives no length.
    (numbers / numbers.abs().max_element())
        .try_normalize()
        .map(Quat::from_vec4)
        .ok_or(RotationError { id, rotation })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finite_rotation_with_a_length_too_large_for_f32_is_normalized() {
        let rotation = script_rotation(1, [3e38, 3e38, 0.0, 0.0]).unwrap();
        let half = std::f32::consts::FRAC_1_SQRT_2;
        assert!(rotation.abs_diff_eq(Quat::from_xyzw(half, half, 0.0, 0.0), 1e-6));
    }

    #[test]
    fn a_zero_or_infinite_rotation_is_refused() {
        for rotation in [
            [0.0; 4],
            [f32::INFINITY, 0.0, 0.0, 1.0],
            [f32::NAN, 0.0, 0.0, 1.0],
        ] {
            let error = script_rotation(7, rotation).unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains("a rotation must be finite and not zero"),
                "{error}"
            );
        }
    }
}
