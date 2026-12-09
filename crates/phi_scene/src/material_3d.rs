use phi_core::Color;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlphaMode {
    #[default]
    Opaque,
    Mask,
    Blend,
}

/// PBR material of a 3D mesh.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Material3D<C = Color> {
    pub albedo: C,
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: C,
    pub emissive_strength: f32,
    #[serde(default)]
    pub alpha_mode: AlphaMode,
    #[serde(default = "default_cutoff", deserialize_with = "deserialize_cutoff")]
    pub alpha_cutoff: f32,
    #[serde(default)]
    pub double_sided: bool,
}

const fn default_cutoff() -> f32 {
    0.5
}

#[derive(Debug, thiserror::Error)]
#[error("alpha cutoff must be a finite number at or above 0, such as 0.5. It is {0}")]
pub(crate) struct InvalidAlphaCutoff(f32);

pub(crate) fn check_cutoff(value: f32) -> Result<f32, InvalidAlphaCutoff> {
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(InvalidAlphaCutoff(value))
    }
}

fn deserialize_cutoff<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    check_cutoff(f32::deserialize(deserializer)?).map_err(serde::de::Error::custom)
}

impl<C> Material3D<C> {
    pub fn map_color<T>(self, mut convert: impl FnMut(C) -> T) -> Material3D<T> {
        Material3D {
            albedo: convert(self.albedo),
            metallic: self.metallic,
            roughness: self.roughness,
            emissive: convert(self.emissive),
            emissive_strength: self.emissive_strength,
            alpha_mode: self.alpha_mode,
            alpha_cutoff: self.alpha_cutoff,
            double_sided: self.double_sided,
        }
    }
}

impl Default for Material3D {
    fn default() -> Self {
        Self {
            albedo: Color::WHITE,
            metallic: 0.15,
            roughness: 0.45,
            emissive: Color::BLACK,
            emissive_strength: 0.0,
            alpha_mode: AlphaMode::Opaque,
            alpha_cutoff: default_cutoff(),
            double_sided: false,
        }
    }
}

impl Material3D {
    /// The implicit material of a glTF primitive with no material index.
    pub fn gltf_default() -> Self {
        Self {
            metallic: 1.0,
            roughness: 1.0,
            emissive_strength: 1.0,
            ..Self::default()
        }
    }

    pub fn pbr(albedo: Color, metallic: f32, roughness: f32) -> Self {
        Self {
            albedo,
            metallic: metallic.clamp(0.0, 1.0),
            roughness: roughness.clamp(0.06, 1.0),
            ..Self::default()
        }
    }

    pub fn emissive(color: Color, strength: f32) -> Self {
        Self {
            albedo: color,
            metallic: 0.1,
            roughness: 0.25,
            emissive: color,
            emissive_strength: strength.max(0.0),
            ..Self::default()
        }
    }

    pub fn is_masked_out(&self) -> bool {
        self.alpha_mode == AlphaMode::Mask && self.albedo.a < self.alpha_cutoff
    }
}
