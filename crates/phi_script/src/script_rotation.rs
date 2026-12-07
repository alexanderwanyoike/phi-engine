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
    glam::Vec4::from_array(rotation)
        .try_normalize()
        .map(Quat::from_vec4)
        .ok_or(RotationError { id, rotation })
}
