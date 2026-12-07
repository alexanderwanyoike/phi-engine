use phi_core::{Color, Vec3};

use crate::{PointLightDesc, SpotCone, SpotLightDesc};

/// The shared properties of a point or spot light used by the forward light lists.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalLightDesc {
    pub position: Vec3,
    pub color: Color,
    pub intensity: f32,
    pub range: f32,
    /// A spot direction and its angular attenuation, or None for a point light.
    pub spot: Option<(Vec3, SpotCone)>,
}

impl From<PointLightDesc> for LocalLightDesc {
    fn from(light: PointLightDesc) -> Self {
        Self {
            position: light.position,
            color: light.color,
            intensity: light.intensity,
            range: light.range(),
            spot: None,
        }
    }
}

impl From<SpotLightDesc> for LocalLightDesc {
    fn from(light: SpotLightDesc) -> Self {
        Self {
            position: light.position,
            color: light.color,
            intensity: light.intensity,
            range: light.range,
            spot: Some((light.direction, light.cone)),
        }
    }
}
