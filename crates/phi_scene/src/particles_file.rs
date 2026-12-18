use std::collections::BTreeMap;

use phi_asset::{AssetPath, AssetServer, Handle};
use phi_core::Color;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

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
    Ok(Color::rgba(r, g, b, a))
}
