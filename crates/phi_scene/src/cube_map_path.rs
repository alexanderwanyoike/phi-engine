use phi_asset::AssetKind;

use crate::{file_path::FileAsset, CubeMap, FilePath, SceneError};

/// A `.ktx2` cube file in the assets folder.
pub type CubeMapPath = FilePath<CubeMap>;

impl FileAsset for CubeMap {
    const KIND: AssetKind = AssetKind::CubeMap;

    fn no_asset_store(path: String) -> SceneError {
        SceneError::CubeMapAssetStore(path)
    }

    fn unknown_handle(id: u32) -> SceneError {
        SceneError::UnknownCubeMapHandle(id)
    }
}
