use phi_core::{Transform2D, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transform2DOverride {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<Vec2>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rotation: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<Vec2>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub z: Option<f32>,
}

impl Transform2DOverride {
    pub(crate) fn is_empty(self) -> bool {
        self.position.is_none()
            && self.rotation.is_none()
            && self.scale.is_none()
            && self.z.is_none()
    }

    pub(crate) fn apply(self, current: Transform2D) -> Transform2D {
        Transform2D {
            position: self.position.unwrap_or(current.position),
            rotation: self.rotation.unwrap_or(current.rotation),
            scale: self.scale.unwrap_or(current.scale),
            z: self.z.unwrap_or(current.z),
        }
    }
}
