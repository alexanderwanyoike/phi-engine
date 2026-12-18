use phi_asset::Handle;
use phi_core::Vec3;
use serde::{Deserialize, Serialize};

use super::effect_vector::read_optional_vector;
use super::{
    EmissionShape, LifeValue, ParticleBlend, ParticleBurst, ParticleCurve, ParticleDrawKind,
    ParticleFlipbook, ParticleGradient, ParticleRange, ParticleShape, ParticleSpace,
};
use crate::{Image, ImageFilter, ImagePath};

/// The values of one emitter for one entity. A value that is not given keeps the value of the
/// effect file. Each field is a field of `EmitterDesc`, except `name`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmitterPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emitting: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate_per_unit: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bursts: Option<Vec<ParticleBurst>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f32>,
    #[serde(default, rename = "loop", skip_serializing_if = "Option::is_none")]
    pub looping: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prewarm: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifetime: Option<ParticleRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emission_shape: Option<EmissionShape>,
    #[serde(
        default,
        deserialize_with = "read_optional_vector",
        skip_serializing_if = "Option::is_none"
    )]
    pub axis: Option<Vec3>,
    #[serde(
        default,
        deserialize_with = "read_optional_vector",
        skip_serializing_if = "Option::is_none"
    )]
    pub direction: Option<Vec3>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spread_degrees: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<ParticleRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inherit_velocity: Option<f32>,
    #[serde(
        default,
        deserialize_with = "read_optional_vector",
        skip_serializing_if = "Option::is_none"
    )]
    pub gravity: Option<Vec3>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drag: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radial_acceleration: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tangential_acceleration: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<LifeValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation_degrees: Option<ParticleRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spin_degrees: Option<LifeValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<ParticleGradient>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alpha: Option<ParticleCurve>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emissive: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draw: Option<ParticleDrawKind>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<ImagePath>,
    /// The scene links `image` and sets this handle.
    #[serde(skip)]
    pub(crate) image_handle: Option<Handle<Image>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<ParticleShape>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<ImageFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flipbook: Option<ParticleFlipbook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blend: Option<ParticleBlend>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space: Option<ParticleSpace>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soft_distance: Option<f32>,
}
