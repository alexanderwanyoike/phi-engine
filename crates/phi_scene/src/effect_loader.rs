use phi_asset::{AssetError, AssetKind, AssetLoader, AssetPath, DependencyBytes, LoadContext};
use serde_json::Value;

use crate::ParticleEffect;

pub struct EffectLoader;

fn read_effect(bytes: &[u8], path: &AssetPath) -> Result<ParticleEffect, AssetError> {
    let error = |cause: String| AssetError::Parse {
        path: path.to_string(),
        kind: AssetKind::Effect,
        cause,
    };
    let value: Value = serde_json::from_slice(bytes).map_err(|cause| error(cause.to_string()))?;
    ParticleEffect::from_json(&value).map_err(|cause| error(cause.to_string()))
}

impl AssetLoader for EffectLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["vfx"]
    }

    fn load(
        &self,
        bytes: &[u8],
        _dependencies: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        let effect = read_effect(bytes, context.path())?;
        context.set_asset(effect);
        Ok(())
    }
}
