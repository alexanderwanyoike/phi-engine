use phi_core::Color;
use serde::{Deserialize, Serialize};

/// A light that shines along the local negative Z axis of its Transform3D.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpotLight<C = Color> {
    pub color: C,
    pub intensity: f32,
    pub range: f32,
    /// The half-angle of the fully lit cone, in radians.
    pub inner_angle: f32,
    /// The half-angle at which the light fades to zero, in radians.
    pub outer_angle: f32,
    #[serde(default)]
    pub shadows: bool,
    #[serde(default = "spot_depth_bias")]
    pub shadow_depth_bias: f32,
    #[serde(default = "spot_normal_bias")]
    pub shadow_normal_bias: f32,
}

const fn spot_depth_bias() -> f32 {
    0.02
}

const fn spot_normal_bias() -> f32 {
    1.8
}

impl<C> SpotLight<C> {
    pub fn map_color<T>(self, convert: impl FnOnce(C) -> T) -> SpotLight<T> {
        SpotLight {
            color: convert(self.color),
            intensity: self.intensity,
            range: self.range,
            inner_angle: self.inner_angle,
            outer_angle: self.outer_angle,
            shadows: self.shadows,
            shadow_depth_bias: self.shadow_depth_bias,
            shadow_normal_bias: self.shadow_normal_bias,
        }
    }
}

impl SpotLight {
    /// Keeps the half-angles in the range the light can draw.
    pub fn normalized(mut self) -> Self {
        (self.inner_angle, self.outer_angle) =
            Self::normalized_angles(self.inner_angle, self.outer_angle);
        self
    }

    pub fn normalized_angles(inner: f32, outer: f32) -> (f32, f32) {
        let outer = finite_angle(outer).clamp(0.0, std::f32::consts::FRAC_PI_2);
        let inner = finite_angle(inner).clamp(0.0, outer);
        (inner, outer)
    }
}

fn finite_angle(angle: f32) -> f32 {
    if angle.is_finite() {
        angle
    } else {
        0.0
    }
}
