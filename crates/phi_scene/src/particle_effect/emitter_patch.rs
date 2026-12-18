use phi_asset::Handle;
use phi_core::Vec3;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::effect_vector::read_optional_vector;
use super::{
    EmissionShape, EmitterDesc, LifeValue, ParticleBlend, ParticleBurst, ParticleCurve,
    ParticleDrawKind, ParticleFlipbook, ParticleGradient, ParticleRange, ParticleShape,
    ParticleSpace,
};
use crate::{Image, ImageFilter, ImagePath};

/// The values of one emitter for one entity. A value that is not given keeps the value of the
/// effect file. Each field is a field of `EmitterDesc`, except `name`.
///
/// Read a patch with `read_effect`, so that it gets the checks and messages of an effect file.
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

impl EmitterPatch {
    /// This patch with the given values of `other` in place of its values.
    pub fn merged(&self, other: &EmitterPatch) -> EmitterPatch {
        let (Value::Object(mut fields), Value::Object(given)) = (to_value(self), to_value(other))
        else {
            unreachable!("a patch writes a JSON object");
        };
        fields.extend(given);
        let mut merged: EmitterPatch = serde_json::from_value(Value::Object(fields))
            .expect("the fields of two read patches make a patch");
        merged.image_handle = if other.image.is_some() {
            other.image_handle
        } else {
            self.image_handle
        };
        merged
    }

    /// `desc` with the given values of this patch in place of its values.
    pub fn apply(&self, desc: &EmitterDesc) -> EmitterDesc {
        let mut desc = desc.clone();
        set(&mut desc.emitting, self.emitting);
        set(&mut desc.max, self.max);
        set(&mut desc.rate, self.rate);
        set(&mut desc.rate_per_unit, self.rate_per_unit);
        set(&mut desc.bursts, self.bursts.clone());
        set_given(&mut desc.duration, &self.duration);
        set(&mut desc.looping, self.looping);
        set(&mut desc.prewarm, self.prewarm);
        set(&mut desc.lifetime, self.lifetime);
        set(&mut desc.emission_shape, self.emission_shape);
        set(&mut desc.axis, self.axis);
        set(&mut desc.direction, self.direction);
        set(&mut desc.spread_degrees, self.spread_degrees);
        set(&mut desc.speed, self.speed);
        set(&mut desc.inherit_velocity, self.inherit_velocity);
        set(&mut desc.gravity, self.gravity);
        set(&mut desc.drag, self.drag);
        set(&mut desc.radial_acceleration, self.radial_acceleration);
        set(
            &mut desc.tangential_acceleration,
            self.tangential_acceleration,
        );
        set(&mut desc.size, self.size.clone());
        set(&mut desc.rotation_degrees, self.rotation_degrees);
        set(&mut desc.spin_degrees, self.spin_degrees.clone());
        set(&mut desc.color, self.color.clone());
        set_given(&mut desc.alpha, &self.alpha);
        set(&mut desc.emissive, self.emissive);
        set(&mut desc.draw, self.draw);
        if self.image.is_some() {
            set_given(&mut desc.image, &self.image);
            desc.image_handle = self.image_handle;
        }
        set_given(&mut desc.shape, &self.shape);
        set_given(&mut desc.filter, &self.filter);
        set_given(&mut desc.flipbook, &self.flipbook);
        set(&mut desc.blend, self.blend);
        set(&mut desc.space, self.space);
        set(&mut desc.soft_distance, self.soft_distance);
        desc
    }
}

fn set<T>(field: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *field = value;
    }
}

/// A patch cannot take away an optional value of the file. It can only give one.
fn set_given<T: Clone>(field: &mut Option<T>, value: &Option<T>) {
    if value.is_some() {
        field.clone_from(value);
    }
}

fn to_value(patch: &EmitterPatch) -> Value {
    serde_json::to_value(patch).expect("a patch writes JSON")
}
