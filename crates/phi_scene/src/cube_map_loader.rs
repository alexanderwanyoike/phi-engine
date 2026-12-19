use phi_asset::{AssetError, AssetKind, AssetLoader, DependencyBytes, LoadContext};

use crate::CubeMap;

pub struct CubeMapLoader;

impl AssetLoader for CubeMapLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["ktx2"]
    }

    fn load(
        &self,
        bytes: &[u8],
        _: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        let reader = ktx2::Reader::new(bytes).map_err(|error| AssetError::Parse {
            path: context.path().to_string(),
            kind: AssetKind::CubeMap,
            cause: error.to_string(),
        })?;
        let levels = reader.levels().map(|level| level.data.to_vec()).collect();
        context.set_asset(CubeMap::new(reader.header().pixel_width, levels));
        Ok(())
    }
}
