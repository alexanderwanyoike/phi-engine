use phi_core::{Quat, Transform3D, Vec3, Vec4};
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transform3DOverride {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<Vec3>,
    #[serde(
        default,
        deserialize_with = "read_rotation",
        skip_serializing_if = "Option::is_none"
    )]
    pub rotation: Option<Quat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<Vec3>,
}

impl Transform3DOverride {
    pub(crate) fn is_empty(self) -> bool {
        self.position.is_none() && self.rotation.is_none() && self.scale.is_none()
    }

    pub(crate) fn has_valid_rotation(self) -> bool {
        self.rotation
            .is_none_or(|rotation| unit_rotation(rotation).is_some())
    }

    pub(crate) fn apply(self, current: Transform3D) -> Transform3D {
        let rotation = self.rotation.map(|rotation| {
            unit_rotation(rotation).expect("prefab placement checks the rotation before spawning")
        });
        Transform3D {
            position: self.position.unwrap_or(current.position),
            rotation: rotation.unwrap_or(current.rotation),
            scale: self.scale.unwrap_or(current.scale),
        }
    }
}

fn read_rotation<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Quat>, D::Error> {
    Option::<Quat>::deserialize(deserializer)?
        .map(|rotation| {
            unit_rotation(rotation)
                .ok_or_else(|| D::Error::custom("a 3D rotation must be finite and not zero"))
        })
        .transpose()
}

fn unit_rotation(rotation: Quat) -> Option<Quat> {
    if rotation.is_normalized() {
        return Some(rotation);
    }
    let values = Vec4::from_array(rotation.to_array());
    if !values.is_finite() {
        return None;
    }
    let largest = values.abs().max_element();
    if largest == 0.0 {
        return None;
    }
    // Scaling before squaring keeps the length of large finite rotations in range.
    (values / Vec4::splat(largest))
        .try_normalize()
        .map(Quat::from_vec4)
}
