use phi_core::{Color, Vec3};
use serde::Deserialize;

use super::effect_vector::read_vector;
use super::{
    EmissionShape, LifeValue, ParticleBlend, ParticleBurst, ParticleCurve, ParticleDraw,
    ParticleFlipbook, ParticleGradient, ParticleRange, ParticleShape, ParticleSpace,
};
use crate::{ImageFilter, ImagePath};

/// One named emitter of an effect file. The Particles HLDD gives the meaning of each field.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmitterDesc {
    pub name: String,
    #[serde(default = "yes")]
    pub emitting: bool,
    #[serde(default = "default_max")]
    pub max: u32,
    #[serde(default)]
    pub rate: f32,
    #[serde(default)]
    pub rate_per_unit: f32,
    #[serde(default)]
    pub bursts: Vec<ParticleBurst>,
    /// With no duration, the emitter emits until a stop.
    #[serde(default)]
    pub duration: Option<f32>,
    #[serde(default, rename = "loop")]
    pub looping: bool,
    #[serde(default)]
    pub prewarm: f32,
    pub lifetime: ParticleRange,
    #[serde(default)]
    pub emission_shape: EmissionShape,
    #[serde(default = "default_axis", deserialize_with = "read_vector")]
    pub axis: Vec3,
    #[serde(default = "default_direction", deserialize_with = "read_vector")]
    pub direction: Vec3,
    #[serde(default)]
    pub spread_degrees: f32,
    #[serde(default)]
    pub speed: ParticleRange,
    #[serde(default)]
    pub inherit_velocity: f32,
    #[serde(default, deserialize_with = "read_vector")]
    pub gravity: Vec3,
    #[serde(default)]
    pub drag: f32,
    #[serde(default)]
    pub radial_acceleration: f32,
    #[serde(default)]
    pub tangential_acceleration: f32,
    #[serde(default = "default_size")]
    pub size: LifeValue,
    #[serde(default)]
    pub rotation_degrees: ParticleRange,
    #[serde(default = "default_spin")]
    pub spin_degrees: LifeValue,
    #[serde(default = "default_color")]
    pub color: ParticleGradient,
    #[serde(default)]
    pub alpha: Option<ParticleCurve>,
    #[serde(default = "default_emissive")]
    pub emissive: f32,
    #[serde(default)]
    pub draw: ParticleDraw,
    #[serde(default)]
    pub image: Option<ImagePath>,
    // Absent and given differ: an image refuses a given shape and an image filter needs an image.
    #[serde(default)]
    pub(crate) shape: Option<ParticleShape>,
    #[serde(default)]
    pub(crate) filter: Option<ImageFilter>,
    #[serde(default)]
    pub flipbook: Option<ParticleFlipbook>,
    #[serde(default)]
    pub blend: ParticleBlend,
    #[serde(default)]
    pub space: ParticleSpace,
    /// Zero gives hard edges.
    #[serde(default)]
    pub soft_distance: f32,
}

impl EmitterDesc {
    /// The built-in picture, or `None` for an emitter that draws its image.
    pub fn shape(&self) -> Option<ParticleShape> {
        match self.image {
            Some(_) => None,
            None => Some(self.shape.unwrap_or_default()),
        }
    }

    pub fn filter(&self) -> ImageFilter {
        self.filter.unwrap_or_default()
    }
}

fn yes() -> bool {
    true
}

fn default_max() -> u32 {
    256
}

fn default_axis() -> Vec3 {
    Vec3::Z
}

fn default_direction() -> Vec3 {
    Vec3::Y
}

fn default_size() -> LifeValue {
    LifeValue::constant(0.1)
}

fn default_spin() -> LifeValue {
    LifeValue::constant(0.0)
}

fn default_color() -> ParticleGradient {
    ParticleGradient::constant(Color::WHITE)
}

fn default_emissive() -> f32 {
    1.0
}
