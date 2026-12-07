use phi_core::{Quat, Transform3D, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transform3DOverride {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<Vec3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotation: Option<Quat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<Vec3>,
}

impl Transform3DOverride {
    pub(crate) fn apply(self, current: Transform3D) -> Transform3D {
        Transform3D {
            position: self.position.unwrap_or(current.position),
            rotation: self.rotation.unwrap_or(current.rotation),
            scale: self.scale.unwrap_or(current.scale),
        }
    }
}
