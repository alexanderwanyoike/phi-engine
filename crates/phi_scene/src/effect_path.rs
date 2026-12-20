use phi_asset::AssetKind;

use crate::{file_path::FileAsset, FilePath, ParticleEffect, SceneError};

/// A `.vfx` effect file in the assets folder.
pub type EffectPath = FilePath<ParticleEffect>;

impl FileAsset for ParticleEffect {
    const KIND: AssetKind = AssetKind::Effect;

    fn no_asset_store(path: String) -> SceneError {
        SceneError::EffectAssetStore(path)
    }

    fn unknown_handle(id: u32) -> SceneError {
        SceneError::UnknownEffectHandle(id)
    }
}
