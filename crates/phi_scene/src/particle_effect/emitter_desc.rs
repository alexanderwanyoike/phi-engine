use phi_asset::{AssetError, AssetPath, Handle};
use phi_core::{Color, Vec3};
use serde::Deserialize;

use super::effect_vector::read_vector;
use super::field_checks::{at_least, between, field, item, more_than, not_zero, Checked};
use super::{
    EffectFieldError, EmissionShape, LifeValue, ParticleBlend, ParticleBurst, ParticleCurve,
    ParticleDrawKind, ParticleFlipbook, ParticleGradient, ParticleRange, ParticleShape,
    ParticleSpace,
};
use crate::{Image, ImageFilter, ImagePath, ParticleLook, TextureLink};

/// One named emitter of an effect file. The Particles HLDD gives the meaning of each field.
/// The fields follow Godot 4 `CPUParticles3D` and `ParticleProcessMaterial` (MIT).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmitterDesc {
    pub name: String,
    #[serde(default = "default_emitting")]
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
    pub draw: ParticleDrawKind,
    #[serde(default)]
    pub image: Option<ImagePath>,
    /// The loader links `image` and sets this handle.
    #[serde(skip)]
    pub(crate) image_handle: Option<Handle<Image>>,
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

    pub fn image_handle(&self) -> Option<Handle<Image>> {
        self.image_handle
    }

    /// The loaded image, or else the shape.
    pub fn look(&self) -> ParticleLook {
        match self.image_handle {
            Some(image) => ParticleLook::Image(TextureLink::Image(image), self.filter()),
            None => ParticleLook::Shape(self.shape.unwrap_or_default().into()),
        }
    }

    pub(crate) fn link_image(
        &mut self,
        link: impl FnOnce(&AssetPath) -> Result<Handle<Image>, AssetError>,
    ) -> Result<(), AssetError> {
        self.image_handle = self
            .image
            .as_ref()
            .map(|image| link(image.asset_path()))
            .transpose()?;
        Ok(())
    }

    /// Checks each field in the order of the effect file schema in the Particles HLDD.
    pub(crate) fn check(&self, path: &str) -> Checked {
        let at = |name| field(path, name);
        check_name(&at("name"), &self.name)?;
        between(&at("max"), self.max, 1, MAX_PARTICLES)?;
        at_least(&at("rate"), self.rate, 0.0)?;
        at_least(&at("rate_per_unit"), self.rate_per_unit, 0.0)?;
        for (index, burst) in self.bursts.iter().enumerate() {
            burst.check(&item(&at("bursts"), index), self.max, self.duration)?;
        }
        if let Some(duration) = self.duration {
            more_than(&at("duration"), duration, 0.0)?;
        } else if self.looping {
            return Err(EffectFieldError::new(at("loop"), "needs a duration."));
        }
        between(&at("prewarm"), self.prewarm, 0.0, MAX_PREWARM)?;
        self.lifetime.check(&at("lifetime"))?;
        more_than(&at("lifetime"), self.lifetime.min, 0.0)?;
        self.emission_shape.check(&at("emission_shape"))?;
        not_zero(&at("axis"), self.axis)?;
        not_zero(&at("direction"), self.direction)?;
        between(&at("spread_degrees"), self.spread_degrees, 0.0, 180.0)?;
        self.speed.check(&at("speed"))?;
        at_least(&at("speed"), self.speed.min, 0.0)?;
        between(&at("inherit_velocity"), self.inherit_velocity, 0.0, 1.0)?;
        if self.inherit_velocity != 0.0 && self.space != ParticleSpace::World {
            return Err(EffectFieldError::new(
                at("inherit_velocity"),
                "needs space \"world\".",
            ));
        }
        at_least(&at("drag"), self.drag, 0.0)?;
        self.size.check(&at("size"))?;
        more_than(&at("size"), self.size.start.min, 0.0)?;
        self.rotation_degrees.check(&at("rotation_degrees"))?;
        self.spin_degrees.check(&at("spin_degrees"))?;
        self.color.check(&at("color"))?;
        if let Some(alpha) = &self.alpha {
            alpha.check(&at("alpha"))?;
            alpha.check_values(&at("alpha"), 0.0, 1.0)?;
        }
        at_least(&at("emissive"), self.emissive, 0.0)?;
        self.draw.check(&at("draw"))?;
        self.check_image(path)?;
        at_least(&at("soft_distance"), self.soft_distance, 0.0)
    }

    fn check_image(&self, path: &str) -> Checked {
        let refuse = |message| Err(EffectFieldError::new(path, message));
        if self.image.is_some() {
            if self.shape.is_some() {
                return refuse("give image or shape, not both.");
            }
        } else if self.filter.is_some() {
            return refuse("give filter only with image.");
        } else if self.flipbook.is_some() {
            return refuse("give flipbook only with image.");
        }
        match &self.flipbook {
            Some(flipbook) => flipbook.check(&field(path, "flipbook")),
            None => Ok(()),
        }
    }
}

/// The most particles in the store of one emitter, so its particle count fits in a `u32`.
const MAX_PARTICLES: u32 = 16_384;
const MAX_PREWARM: f32 = 10.0;

/// Names are `[A-Za-z][A-Za-z0-9_-]*`, so that scripts and typed names can use them.
fn check_name(path: &str, name: &str) -> Checked {
    let mut chars = name.chars();
    let valid = chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if !valid {
        return Err(EffectFieldError::new(
            path,
            format!(r#"needs a letter, then letters, digits, "_" or "-". It got "{name}"."#),
        ));
    }
    Ok(())
}

fn default_emitting() -> bool {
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
