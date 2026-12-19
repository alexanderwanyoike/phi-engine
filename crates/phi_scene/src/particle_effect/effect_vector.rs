use phi_core::Vec3;
use serde::{Deserialize, Deserializer};

#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "needs [x, y, z] or [x, y], such as [0, -9.8, 0]."
)]
enum VectorForm {
    Three(f32, f32, f32),
    Two(f32, f32),
}

/// Reads `[x, y, z]`, or `[x, y]` with a `z` of 0 for a 2D effect.
pub(crate) fn read_vector<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec3, D::Error> {
    Ok(match VectorForm::deserialize(deserializer)? {
        VectorForm::Three(x, y, z) => Vec3::new(x, y, z),
        VectorForm::Two(x, y) => Vec3::new(x, y, 0.0),
    })
}

pub(crate) fn read_optional_vector<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Vec3>, D::Error> {
    read_vector(deserializer).map(Some)
}
