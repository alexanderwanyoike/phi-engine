use phi_asset::AssetPathError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SpriteAssetError {
    #[error("a sprite with an image must have shape quad")]
    ImageShape,
    #[error("a sprite region needs an image")]
    RegionWithoutImage,
    #[error("the sprite region width and height must be positive")]
    EmptyRegion,
    #[error("the sprite region is outside image {path} ({width} x {height})")]
    RegionOutsideImage {
        path: String,
        width: u32,
        height: u32,
    },
    #[error("image {0} is not ready")]
    NotReady(String),
    #[error(transparent)]
    Path(#[from] AssetPathError),
}
