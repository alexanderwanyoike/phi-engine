use phi_asset::{AssetError, AssetLoader, DependencyBytes, LoadContext};

use crate::GameShaderSource;

pub struct GameShaderLoader;

impl AssetLoader for GameShaderLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["wesl"]
    }

    fn load(
        &self,
        bytes: &[u8],
        _: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        context.set_asset(GameShaderSource::from_bytes(context.path(), bytes)?);
        Ok(())
    }
}
