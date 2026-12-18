use std::collections::BTreeMap;

use phi_asset::{AssetPath, AssetServer, Handle};
use phi_core::Color;
use serde::{de, de::DeserializeOwned, Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use crate::particle_effect::{check_color, read_effect, EffectFieldError};
use crate::prefab_component_override::RootPropertyError;
use crate::prepared_images::PreparedImages;
use crate::{EffectPath, EmitterPatch, ParticleEffect, Particles, SceneError};

/// The `particles` field of an entity in a scene or prefab file. Export skips the default
/// values and the values that no patch gave, so the file keeps only what the scene gave.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParticlesFile {
    pub effect: EffectPath,
    #[serde(default = "default_playing", skip_serializing_if = "is_playing")]
    pub playing: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u32>,
    #[serde(
        default = "default_tint",
        skip_serializing_if = "is_default_tint",
        serialize_with = "write_rgba",
        deserialize_with = "read_rgba"
    )]
    pub tint: Color,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub despawn_when_done: bool,
    /// A patch for each emitter, by the name of the emitter.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub emitters: BTreeMap<String, EmitterPatch>,
}

impl ParticlesFile {
    /// The effect file and the images of the patches.
    pub(crate) fn asset_paths(&self) -> impl Iterator<Item = AssetPath> + '_ {
        std::iter::once(self.effect.asset_path().clone()).chain(
            self.emitters
                .values()
                .filter_map(|patch| patch.image.as_ref())
                .map(|image| image.asset_path().clone()),
        )
    }

    /// This file with the `props` of a prefab instance. A patch of `emitters` gives values
    /// for each emitter, over the values of the prefab.
    pub(crate) fn with_props(&self, props: &Map<String, Value>) -> Result<Self, RootPropertyError> {
        let mut file = self.clone();
        for (name, value) in props {
            match name.as_str() {
                "playing" => file.playing = read_prop(name, value)?,
                "seed" => file.seed = read_prop(name, value)?,
                "tint" => {
                    file.tint = read_tint(value).map_err(|error| effect_error(name, error))?
                }
                "emitters" => file.emitters = self.patched_emitters(value)?,
                _ => return Err(RootPropertyError::UnknownProperty(name.clone())),
            }
        }
        Ok(file)
    }

    fn patched_emitters(
        &self,
        value: &Value,
    ) -> Result<BTreeMap<String, EmitterPatch>, RootPropertyError> {
        let Value::Object(patches) = value else {
            return Err(RootPropertyError::ExpectedObject("emitters".to_owned()));
        };
        let Value::Object(mut emitters) =
            serde_json::to_value(&self.emitters).expect("emitter patches serialize to JSON")
        else {
            unreachable!("a map of patches serializes as an object");
        };
        for (name, patch) in patches {
            let Value::Object(fields) = patch else {
                return Err(RootPropertyError::ExpectedObject(format!(
                    "emitters.{name}"
                )));
            };
            let Value::Object(base) = emitters
                .entry(name.clone())
                .or_insert_with(|| Value::Object(Map::new()))
            else {
                unreachable!("an emitter patch serializes as an object");
            };
            base.extend(fields.clone());
        }
        read_effect(&Value::Object(emitters)).map_err(|error| effect_error("emitters", error))
    }

    /// Reads `value` with the checks and the messages of an effect file, so that a bad value
    /// gives its whole path.
    pub(crate) fn check_json(value: &Value) -> Result<(), EffectFieldError> {
        read_effect::<Self>(value).map(drop)
    }

    pub(crate) fn to_component(
        &self,
        effect: Handle<ParticleEffect>,
        images: &PreparedImages,
    ) -> Particles {
        let mut particles = Particles::new(effect);
        particles.playing = self.playing;
        particles.seed = self.seed;
        particles.tint = self.tint;
        particles.despawn_when_done = self.despawn_when_done;
        particles.emitters = self
            .emitters
            .iter()
            .map(|(name, patch)| {
                let mut patch = patch.clone();
                patch.image_handle = patch
                    .image
                    .as_ref()
                    .map(|image| images.handle(image.asset_path()));
                (name.clone(), patch)
            })
            .collect();
        particles
    }

    pub(crate) fn from_component(
        particles: &Particles,
        server: Option<&AssetServer>,
    ) -> Result<Self, SceneError> {
        Ok(Self {
            effect: EffectPath::from_runtime(particles.effect, server)?,
            playing: particles.playing,
            seed: particles.seed,
            tint: particles.tint,
            despawn_when_done: particles.despawn_when_done,
            emitters: particles.emitters.clone(),
        })
    }
}

fn default_playing() -> bool {
    true
}

fn is_playing(playing: &bool) -> bool {
    *playing
}

fn default_tint() -> Color {
    Color::WHITE
}

fn is_default_tint(tint: &Color) -> bool {
    *tint == Color::WHITE
}

// The effect files give colours as [r, g, b, a], so the tint of an effect uses that form too.
fn write_rgba<S: Serializer>(color: &Color, serializer: S) -> Result<S::Ok, S::Error> {
    [color.r, color.g, color.b, color.a].serialize(serializer)
}

fn read_rgba<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Color, D::Error> {
    let [r, g, b, a] = <[f32; 4]>::deserialize(deserializer)?;
    let color = Color::rgba(r, g, b, a);
    check_color(color).map_err(de::Error::custom)?;
    Ok(color)
}

fn read_tint(value: &Value) -> Result<Color, EffectFieldError> {
    let [r, g, b, a]: [f32; 4] = read_effect(value)?;
    let color = Color::rgba(r, g, b, a);
    check_color(color)?;
    Ok(color)
}

fn effect_error(name: &str, error: EffectFieldError) -> RootPropertyError {
    RootPropertyError::Effect(error.within(name).to_string())
}

fn read_prop<T: DeserializeOwned>(name: &str, value: &Value) -> Result<T, RootPropertyError> {
    T::deserialize(value).map_err(|source| invalid(name, source))
}

fn invalid(name: &str, source: serde_json::Error) -> RootPropertyError {
    RootPropertyError::InvalidProperty {
        path: name.to_owned(),
        source,
    }
}
