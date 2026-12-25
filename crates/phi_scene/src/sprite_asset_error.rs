use phi_asset::AssetPathError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SpriteAssetError {
    #[error("a sprite region needs an image file, not a render texture")]
    RenderTextureRegion,
    #[error(transparent)]
    TextureLink(Box<crate::TextureLinkError>),
    #[error("a sprite with an image must have shape quad")]
    ImageShape,
    #[error("the sprite shape_half_size must be a finite number above 0, such as 1; got {0}")]
    ShapeHalfSize(f32),
    #[error("a sprite region needs an image")]
    RegionWithoutImage,
    #[error("the sprite region needs unsigned integer pixel coordinates and sizes; got {0}")]
    InvalidRegion(String),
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
    #[error("{field}: {source}")]
    Field {
        field: String,
        #[source]
        source: Box<SpriteAssetError>,
    },
    #[error("entity {entity}: {source}")]
    Entity {
        entity: u64,
        #[source]
        source: Box<SpriteAssetError>,
    },
    #[error("prepared image {0} does not belong to the target asset data")]
    PreparedImageMismatch(String),
    #[error(transparent)]
    Path(#[from] AssetPathError),
}

impl From<crate::TextureLinkError> for SpriteAssetError {
    fn from(error: crate::TextureLinkError) -> Self {
        match error {
            crate::TextureLinkError::Path(path) => Self::Path(path),
            other => Self::TextureLink(Box::new(other)),
        }
    }
}
