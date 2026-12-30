use phi_core::Color;
use serde::{Deserialize, Serialize};

use crate::{LayerMask, ViewLayerError, ViewLayerNames, ViewLayerSelection};

/// A light that shines along the local negative Z axis of its Transform3D.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "C: Serialize, L: Serialize + Default + PartialEq",
        deserialize = "C: Deserialize<'de>, L: Deserialize<'de> + Default"
    )
)]
pub struct SpotLight<C = Color, L = LayerMask> {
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
    #[serde(
        default,
        skip_serializing_if = "crate::view_layer_selection::is_default"
    )]
    pub shadow_caster_layers: L,
}

/// A spot light in a scene or prefab file.
pub type SpotLightFile = SpotLight<Color, ViewLayerSelection>;

const fn spot_depth_bias() -> f32 {
    0.02
}

const fn spot_normal_bias() -> f32 {
    1.8
}

impl<C, L> SpotLight<C, L> {
    pub fn map_color<T>(self, convert: impl FnOnce(C) -> T) -> SpotLight<T, L> {
        self.map(convert, |layers| layers)
    }

    fn map<T, M>(self, color: impl FnOnce(C) -> T, layers: impl FnOnce(L) -> M) -> SpotLight<T, M> {
        SpotLight {
            color: color(self.color),
            intensity: self.intensity,
            range: self.range,
            inner_angle: self.inner_angle,
            outer_angle: self.outer_angle,
            shadows: self.shadows,
            shadow_depth_bias: self.shadow_depth_bias,
            shadow_normal_bias: self.shadow_normal_bias,
            shadow_caster_layers: layers(self.shadow_caster_layers),
        }
    }
}

impl SpotLightFile {
    pub(crate) fn resolve(&self, names: &ViewLayerNames) -> Result<SpotLight, ViewLayerError> {
        let mask = names.mask(&self.shadow_caster_layers)?;
        Ok(self.clone().map(|color| color, |_| mask))
    }
}

impl SpotLight {
    /// Gives the light's file fields with project layer names.
    /// # Errors
    /// Returns an error if a layer bit has no project name.
    pub fn to_file(self, names: &ViewLayerNames) -> Result<SpotLightFile, ViewLayerError> {
        let selection = names.selection(self.shadow_caster_layers)?;
        Ok(self.map(|color| color, |_| selection))
    }

    pub fn normalized_angles(inner: f32, outer: f32) -> (f32, f32) {
        let outer = finite_angle(outer).clamp(0.0, std::f32::consts::FRAC_PI_2);
        let inner = finite_angle(inner).clamp(0.0, outer);
        (inner, outer)
    }
}

impl<L> SpotLight<Color, L> {
    /// Keeps the half-angles in the range the light can draw.
    pub fn normalized(mut self) -> Self {
        (self.inner_angle, self.outer_angle) =
            SpotLight::normalized_angles(self.inner_angle, self.outer_angle);
        self
    }
}

fn finite_angle(angle: f32) -> f32 {
    if angle.is_finite() {
        angle
    } else {
        0.0
    }
}
