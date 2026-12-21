use std::collections::BTreeSet;

use phi_asset::{
    AssetDependencies, AssetError, AssetKind, AssetLoader, AssetPath, DependencyBytes, LoadContext,
};
use serde_json::Value;

use crate::{parse_json_file, ParticleEffect};

pub struct EffectLoader;

pub(crate) fn read_effect(bytes: &[u8], path: &AssetPath) -> Result<ParticleEffect, AssetError> {
    let error = |cause: String| AssetError::Parse {
        path: path.to_string(),
        kind: AssetKind::Effect,
        cause,
    };
    let value: Value = parse_json_file(bytes).map_err(|cause| error(cause.to_string()))?;
    ParticleEffect::from_json(&value).map_err(|cause| error(cause.to_string()))
}

impl AssetLoader for EffectLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["vfx"]
    }

    /// The images are links, not bytes. The image loader reads each image once for all the
    /// effects that use it.
    fn discover_dependencies(
        &self,
        bytes: &[u8],
        path: &AssetPath,
    ) -> Result<AssetDependencies, AssetError> {
        let effect = read_effect(bytes, path)?;
        let links: BTreeSet<_> = effect
            .emitters()
            .iter()
            .filter_map(|emitter| Some(emitter.image.as_ref()?.asset_path().clone()))
            .collect();
        Ok(AssetDependencies {
            bytes: Vec::new(),
            links: links.into_iter().collect(),
        })
    }

    fn load(
        &self,
        bytes: &[u8],
        _dependencies: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        let mut effect = read_effect(bytes, context.path())?;
        effect.link_images(|path| context.linked_asset(path))?;
        context.set_asset(effect);
        Ok(())
    }
}
